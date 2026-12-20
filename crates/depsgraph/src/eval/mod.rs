// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/eval/deg_eval.cc and intern/depsgraph_eval.cc (v5.3.1).

//! Evaluating the graph: every operation that needs it, after those it depends on, on all threads.
//!
//! The stages are the original's: copies of IDs, then what visibility depends on when that can change,
//! then everything else that is seen, and last what can't run beside others.
//!
//! **Design, where it is not the original's:** the original gives every operation to a task of its own.
//! Most of them take a fraction of a microsecond here, less than a task costs. A thread takes a batch of
//! operations that are ready and goes on with what each one sets free, the object at hand first; it only
//! gives work away when it has a lot or comes to something heavy. And only tagged operations are looked
//! at, not the whole graph once per stage.

mod copy_on_eval;
mod flush;
mod operations;
mod visibility;

use crate::depsgraph::Depsgraph;
use crate::node::*;
use crate::parts::EvalContext;
use blenkernel::bmain::Main;
use blenkernel::scene_time::{scene_ctime_get, scene_frame_get, scene_frame_to_ctime};
use std::sync::atomic::Ordering::{AcqRel, Relaxed};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize};

/// With fewer operations than this to run, one thread is done before others have started.
const SERIAL: usize = 512;
/// How many ready operations a thread keeps before it gives half of them away.
const KEEP: usize = 128;

/// `EvaluationStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    CopyOnEval,
    DynamicVisibility,
    Threaded,
    SingleThreaded,
}

/// `DepsgraphEvalState`.
struct State<'g> {
    cx: EvalContext<'g>,
    stage: Stage,
    /// How many operations each one waits for still (`num_links_pending`).
    pending: &'g [AtomicU32],
    scheduled: &'g [AtomicBool],
    need_single_thread_pass: AtomicBool,
    evaluated: AtomicUsize,
}

/// What the last evaluation did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EvalStats {
    /// Operations that ran, without those that do nothing.
    pub evaluated: usize,
}

impl<'g> State<'g> {
    fn graph(&self) -> &'g Depsgraph {
        self.cx.graph
    }

    /// `check_operation_node_visible`.
    fn is_visible(&self, op: u32) -> bool {
        let graph = self.graph();
        let Some(c) = graph.component_of(op) else { return false };
        // Copies are made of everything, so that pointers lead somewhere.
        if c.kind == NodeType::CopyOnEval {
            return true;
        }
        if self.stage == Stage::DynamicVisibility {
            return graph.op_flag(op) & op_flag::AFFECTS_VISIBILITY != 0;
        }
        c.affects_visible_id
    }

    fn needs_update(&self, op: u32) -> bool {
        self.graph().op_flag(op) & op_flag::NEEDS_UPDATE != 0
    }

    /// `need_evaluate_operation_at_stage`.
    fn is_of_stage(&self, op: u32) -> bool {
        let graph = self.graph();
        match self.stage {
            Stage::CopyOnEval => graph.component_of(op).is_some_and(|c| c.kind == NodeType::CopyOnEval),
            Stage::DynamicVisibility => graph.op_flag(op) & op_flag::AFFECTS_VISIBILITY != 0,
            Stage::Threaded => {
                let node = graph.id_node_of(op).and_then(|n| graph.id_nodes.get(n as usize));
                if node.is_some_and(|n| n.is_single_threaded) {
                    self.need_single_thread_pass.store(true, Relaxed);
                    return false;
                }
                true
            }
            Stage::SingleThreaded => true,
        }
    }

    /// `schedule_node`: whether an operation can run now; from then on it is taken.
    fn is_ready(&self, op: u32, dec_parents: bool) -> bool {
        if !self.is_visible(op) || !self.needs_update(op) {
            return false;
        }
        let Some(pending) = self.pending.get(op as usize) else { return false };
        let left = if dec_parents { pending.fetch_sub(1, AcqRel).wrapping_sub(1) } else { pending.load(Relaxed) };
        if left != 0 || !self.is_of_stage(op) {
            return false;
        }
        self.scheduled.get(op as usize).is_some_and(|s| !s.swap(true, AcqRel))
    }

    /// Runs an operation and puts what it sets free on the stack.
    fn run(&self, op: u32, stack: &mut Vec<u32>) {
        let graph = self.graph();
        if let Some(o) = graph.operation(op)
            && o.evaluate != EvalOp::Noop
        {
            graph.evaluate_operation(&self.cx, op, o);
            self.evaluated.fetch_add(1, Relaxed);
        }
        if let Some(f) = graph.op_flags.get(op as usize) {
            f.fetch_and(!op_flag::CLEAR_ON_EVAL, Relaxed);
        }
        // `schedule_children`.
        for (_, r) in graph.outlinks(op) {
            if self.scheduled.get(r.to as usize).is_none_or(|s| s.load(Relaxed)) {
                // Happens when having cyclic dependencies.
                continue;
            }
            if self.is_ready(r.to, r.flag & relation_flag::CYCLIC == 0) {
                stack.push(r.to);
            }
        }
    }

    /// Works through operations that are ready and all that they set free.
    fn work<'s>(&'s self, scope: &rayon::Scope<'s>, mut stack: Vec<u32>) {
        while let Some(op) = stack.pop() {
            let is_heavy = self.graph().operation(op).is_some_and(|o| is_heavy(o.evaluate));
            // Others don't wait for something heavy.
            if is_heavy && !stack.is_empty() {
                let rest = std::mem::take(&mut stack);
                scope.spawn(move |s| self.work(s, rest));
            }
            self.run(op, &mut stack);
            if stack.len() > KEEP {
                let rest = stack.drain(..stack.len() / 2).collect::<Vec<u32>>();
                scope.spawn(move |s| self.work(s, rest));
            }
        }
    }
}

/// Operations that take long enough for others to go to another thread meanwhile.
fn is_heavy(op: EvalOp) -> bool {
    matches!(
        op,
        EvalOp::ObjectGeometry
            | EvalOp::MeshGeometry
            | EvalOp::CurveGeometry
            | EvalOp::LatticeGeometry
            | EvalOp::VolumeGeometry
            | EvalOp::GreasePencilGeometry
            | EvalOp::PoseIk(_)
            | EvalOp::PoseSplineIk(_)
            | EvalOp::RigidBodySimulation
            | EvalOp::NodeTreeGeometryPreprocess
            | EvalOp::SequencerStrips
    )
}

impl Depsgraph {
    /// `calculate_pending_parents_if_needed`, for the operations that are to be updated.
    fn calculate_pending(&self, stage: Stage, todo: &[u32], pending: &[AtomicU32], scheduled: &[AtomicBool]) {
        let is_visible = |op: u32| {
            let Some(c) = self.component_of(op) else { return false };
            match c.kind {
                NodeType::CopyOnEval => true,
                _ if stage == Stage::DynamicVisibility => self.op_flag(op) & op_flag::AFFECTS_VISIBILITY != 0,
                _ => c.affects_visible_id,
            }
        };
        let is_to_run = |op: u32| is_visible(op) && self.op_flag(op) & op_flag::NEEDS_UPDATE != 0;
        for op in todo {
            let mut count = 0;
            if is_to_run(*op) {
                count = self
                    .inlinks(*op)
                    .filter(|(_, r)| r.from != NONE && r.flag & relation_flag::CYCLIC == 0 && is_to_run(r.from))
                    .count();
            }
            if let (Some(p), Some(s)) = (pending.get(*op as usize), scheduled.get(*op as usize)) {
                p.store(count as u32, Relaxed);
                s.store(false, Relaxed);
            }
        }
    }

    /// `evaluate_graph_threaded_stage`, or the last one on this thread. Returns how many operations ran
    /// and whether some are left for the last stage.
    fn run_stage(
        &self,
        main: &Main,
        stage: Stage,
        todo: &[u32],
        pending: &[AtomicU32],
        scheduled: &[AtomicBool],
    ) -> (usize, bool) {
        let state = State {
            cx: EvalContext { graph: self, main },
            stage,
            pending,
            scheduled,
            need_single_thread_pass: AtomicBool::new(false),
            evaluated: AtomicUsize::new(0),
        };
        let ready: Vec<u32> = todo.iter().copied().filter(|op| state.is_ready(*op, false)).collect();
        if stage == Stage::SingleThreaded || todo.len() < SERIAL || rayon::current_num_threads() == 1 {
            // In the order they were added, each followed by what it sets free.
            let mut stack = ready;
            stack.reverse();
            while let Some(op) = stack.pop() {
                state.run(op, &mut stack);
            }
        } else {
            let share = ready.len().div_ceil(rayon::current_num_threads() * 4).clamp(16, KEEP);
            rayon::scope(|s| {
                for part in ready.chunks(share) {
                    let part: Vec<u32> = part.iter().rev().copied().collect();
                    let state = &state;
                    s.spawn(move |s| state.work(s, part));
                }
            });
        }
        (state.evaluated.load(Relaxed), state.need_single_thread_pass.load(Relaxed))
    }

    /// `deg_evaluate_on_refresh`.
    fn evaluate(&mut self, main: &mut Main) -> EvalStats {
        let mut stats = EvalStats::default();
        // Nothing to update, early out.
        if self.entry_tags.is_empty() {
            return stats;
        }
        static UPDATE_COUNT: AtomicU64 = AtomicU64::new(0);
        self.update_count = UPDATE_COUNT.fetch_add(1, Relaxed) + 1;
        self.is_evaluating = true;
        self.ensure_view_layer(main);

        let mut todo = std::mem::take(&mut self.dirty);
        todo.sort_unstable();
        todo.dedup();
        todo.retain(|op| self.op_flag(*op) & op_flag::NEEDS_UPDATE != 0);
        let pending: Vec<AtomicU32> = std::iter::repeat_with(AtomicU32::default).take(self.operations.len()).collect();
        let scheduled: Vec<AtomicBool> =
            std::iter::repeat_with(AtomicBool::default).take(self.operations.len()).collect();

        // Copies first: some steps look at IDs without a relation to them.
        self.calculate_pending(Stage::CopyOnEval, &todo, &pending, &scheduled);
        stats.evaluated += self.run_stage(main, Stage::CopyOnEval, &todo, &pending, &scheduled).0;
        if self.has_animated_visibility || self.need_update_nodes_visibility.load(Relaxed) {
            // What hides and shows things, then what is needed for what is seen now.
            self.calculate_pending(Stage::DynamicVisibility, &todo, &pending, &scheduled);
            stats.evaluated += self.run_stage(main, Stage::DynamicVisibility, &todo, &pending, &scheduled).0;
            if self.need_update_nodes_visibility.load(Relaxed) {
                self.flush_visibility_flags();
            }
            self.calculate_pending(Stage::Threaded, &todo, &pending, &scheduled);
        }
        let (ran, has_rest) = self.run_stage(main, Stage::Threaded, &todo, &pending, &scheduled);
        stats.evaluated += ran;
        if has_rest {
            stats.evaluated += self.run_stage(main, Stage::SingleThreaded, &todo, &pending, &scheduled).0;
        }
        if self.is_active {
            self.write_back(main, &todo);
        }
        self.dirty = todo;
        self.clear_tags();
        self.is_evaluating = false;
        stats
    }

    /// `deg_flush_updates_and_refresh`.
    fn flush_and_refresh(&mut self, main: &mut Main) -> EvalStats {
        self.set_evaluated_frame();
        self.tag_ids_for_visible_update(main);
        self.flush_updates();
        self.evaluate(main)
    }

    /// `DEG_evaluate_on_refresh`: brings everything that was tagged up to date, at the scene's frame.
    pub fn evaluate_on_refresh(&mut self, main: &mut Main) -> EvalStats {
        self.relations_update(main);
        let Some(scene) = main.own::<dna::Scene>(self.scene) else { return EvalStats::default() };
        let (frame, ctime) = (scene_frame_get(scene), scene_ctime_get(scene));
        if self.frame != frame || self.ctime != ctime {
            self.time_tag_update();
            (self.frame, self.ctime) = (frame, ctime);
        } else if main.id(self.scene).is_some_and(|s| s.recalc & blenkernel::dna_enums::ID_RECALC_FRAME_CHANGE != 0) {
            // Going to the frame it is on already evaluates it again, for values that were set by hand.
            self.time_tag_update();
        }
        self.flush_and_refresh(main)
    }

    /// `DEG_evaluate_on_framechange`: evaluates at another frame than the scene's.
    pub fn evaluate_on_framechange(&mut self, main: &mut Main, frame: f32) -> EvalStats {
        self.relations_update(main);
        self.time_tag_update();
        self.frame = frame;
        if let Some(scene) = main.own::<dna::Scene>(self.scene) {
            self.ctime = scene_frame_to_ctime(scene, frame as i32);
        }
        self.flush_and_refresh(main)
    }
}
