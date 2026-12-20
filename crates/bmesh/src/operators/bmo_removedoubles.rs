// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_removedoubles.cc and `kdtree_calc_duplicates_cb` of
// blenlib/BLI_kdtree.hh (v5.3.1).

//! Merging vertices: by a map, by distance, at a point, and by collapsing edges.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_TAG, BM_VERT, BMesh, EdgeId, Elem, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_core::NOP;
use crate::bmesh_delete::{DeleteContext, Mark};
use crate::bmesh_operators::{BMOperator, SlotMap};
use crate::bmesh_walkers::{LoopDataIslandWalker, VertShellWalker, WalkMask};
use crate::customdata::LayerData;
use crate::math_extra::Float3;
use blenlib::kdtree::KDTree;
use blenlib::math_vector::{add_v3, len_squared_v3v3, mul_v3_fl};
use rustc_hash::FxHashMap;

const ELE_DEL: i16 = 1;
const EDGE_COL: i16 = 2;
const VERT_IN_FACE: i16 = 4;

/// `BM_elem_flag_merge_ex` with `BM_ELEM_HIDDEN`: both elements get the flags of both, but are hidden
/// only if both were.
fn flag_merge_hidden(bm: &mut BMesh, a: Elem, b: Elem) {
    let (fa, fb) = (bm.head(a).hflag, bm.head(b).hflag);
    let flags = if fa & fb & BM_ELEM_HIDDEN == 0 { (fa | fb) & !BM_ELEM_HIDDEN } else { fa | fb };
    bm.head_mut(a).hflag = flags;
    bm.head_mut(b).hflag = flags;
}

fn target_vert(map: &SlotMap, v: VertId) -> Option<VertId> {
    map.elem(v).and_then(Elem::vert)
}

/// `remdoubles_splitface`: splits a face two vertices of which are merged without being neighbours.
fn splitface(bm: &mut BMesh, f: FaceId, map: &SlotMap) {
    let split = bm.loops_of_face(f).find_map(|l| {
        let l_tar = bm.face_vert_share_loop(f, target_vert(map, bm.loops[l].v)?)?;
        (l_tar != l && !bm.loop_is_adjacent(l_tar, l)).then_some((l, l_tar))
    });
    if let Some((l_double, l_tar)) = split
        && let Some((f_new, _)) = bm.face_split(f, l_double, l_tar, None, false)
    {
        splitface(bm, f, map);
        splitface(bm, f_new, map);
    }
}

/// `remdoubles_createface`: the face `f` becomes when its vertices are merged, and whether it is new;
/// `None` when nothing is left or it meets a vertex twice.
fn createface(bm: &mut BMesh, f: FaceId, map: &SlotMap) -> Option<(FaceId, bool)> {
    let merged = |bm: &BMesh, l: LoopId| {
        let v = bm.loops[l].v;
        if bm.oflag_test(v, ELE_DEL) { (target_vert(map, v).unwrap_or(v), true) } else { (v, false) }
    };
    let (mut edges, mut loops, mut verts): (Vec<EdgeId>, Vec<LoopId>, Vec<VertId>) = Default::default();
    let all: Vec<LoopId> = bm.loops_of_face(f).collect();
    for l in all {
        let (v_curr, del_curr) = merged(bm, l);
        let (v_next, del_next) = merged(bm, bm.loops[l].next);
        let e_new = if !del_curr && !del_next {
            Some(bm.loops[l].e)
        } else if v_curr == v_next {
            None
        } else {
            bm.edge_exists(v_curr, v_next)
        };
        if let Some(e) = e_new {
            if bm.oflag_test(v_curr, VERT_IN_FACE) {
                edges.clear();
                break;
            }
            bm.oflag_enable(v_curr, VERT_IN_FACE);
            edges.push(e);
            loops.push(l);
            verts.push(v_curr);
        }
    }
    for &v in &verts {
        bm.oflag_disable(v, VERT_IN_FACE);
    }
    if edges.len() < 3 {
        return None;
    }
    if let Some(f) = bm.face_exists(&verts) {
        return Some((f, false));
    }
    let f_new = bm.face_create(&verts, &edges, Some(f), NOP);
    let new_loops: Vec<LoopId> = bm.loops_of_face(f_new).collect();
    for (from, to) in loops.into_iter().zip(new_loops) {
        bm.loop_attrs_copy(from, to);
    }
    Some((f_new, true))
}

pub(crate) fn bmo_weld_verts_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let map = op.slots_in.map("targetmap");
    let use_centroid = op.slots_in.bool("use_centroid");
    let average_vert_data = op.slots_in.bool("average_vert_data") || use_centroid;
    // Followed only for the selection history.
    let has_selected = !bm.selected.is_empty();
    let mut targetmap_all: FxHashMap<Elem, Elem> = FxHashMap::default();
    let mut clusters: Vec<(VertId, Vec<VertId>)> = Vec::new();
    let mut cluster_of: FxHashMap<VertId, usize> = FxHashMap::default();

    let verts: Vec<VertId> = bm.verts.ids().collect();
    for v in verts {
        let Some(v_dst) = target_vert(map, v) else { continue };
        bm.oflag_enable(v, ELE_DEL);
        // The kept vertex gets the flags of those merged into it.
        flag_merge_hidden(bm, Elem::Vert(v), Elem::Vert(v_dst));
        if has_selected {
            targetmap_all.insert(v.into(), v_dst.into());
        }
        if average_vert_data && v_dst != v {
            let i = *cluster_of.entry(v_dst).or_insert_with(|| {
                clusters.push((v_dst, Vec::new()));
                clusters.len() - 1
            });
            if let Some(c) = clusters.get_mut(i) {
                c.1.push(v);
            }
        }
    }
    for (v_dst, merged) in &clusters {
        if use_centroid {
            let sum = merged.iter().fold(bm.verts[*v_dst].co, |sum, &v| add_v3(sum, bm.verts[v].co));
            bm.verts[*v_dst].co = mul_v3_fl(sum, 1.0 / (merged.len() + 1) as f32);
        }
        let src: Vec<usize> = std::iter::once(v_dst).chain(merged).map(|v| v.slot()).collect();
        bm.vdata.interp(&src, None, v_dst.slot());
    }

    // Faces that would meet a vertex twice are split first; new ones are looked at too.
    let mut at = 0;
    while let Some(f) = bm.faces.step(&mut at) {
        splitface(bm, f, map);
    }

    let mut at = 0;
    while let Some(e) = bm.edges.step(&mut at) {
        let ends = bm.verts_of_edge(e);
        if !ends.iter().any(|&v| bm.oflag_test(v, ELE_DEL)) {
            continue;
        }
        let [v1, v2] =
            ends.map(|v| if bm.oflag_test(v, ELE_DEL) { target_vert(map, v).unwrap_or_default() } else { v });
        if v1 == v2 {
            bm.oflag_enable(e, EDGE_COL);
        } else {
            let e_new = bm.edge_exists(v1, v2).unwrap_or_else(|| bm.edge_create(v1, v2, Some(e), NOP));
            flag_merge_hidden(bm, Elem::Edge(e_new), Elem::Edge(e));
            if has_selected {
                targetmap_all.insert(e.into(), e_new.into());
            }
        }
        bm.oflag_enable(e, ELE_DEL);
    }

    // Faces are made anew with the vertices left.
    let mut at = 0;
    while let Some(f) = bm.faces.step(&mut at) {
        if !bm.verts_of_face(f).any(|v| bm.oflag_test(v, ELE_DEL)) {
            continue;
        }
        let edge_collapse = bm.edges_of_face(f).filter(|&e| bm.oflag_test(e, EDGE_COL)).count();
        bm.oflag_enable(f, ELE_DEL);
        if bm.faces[f].len < edge_collapse + 3 {
            continue;
        }
        match createface(bm, f, map) {
            Some((f_new, true)) => {
                // The old face stays with the loops of the new one, so it keeps its place.
                bm.face_swap_data(f_new, f);
                bm.faces_swap_oflags(f, f_new);
                bm.oflag_disable(f, ELE_DEL);
                bm.face_kill(f_new);
            }
            Some((f_new, false)) => {
                flag_merge_hidden(bm, Elem::Face(f_new), Elem::Face(f));
                if has_selected {
                    targetmap_all.insert(f.into(), f_new.into());
                }
                if bm.act_face == f {
                    bm.act_face = f_new;
                }
            }
            None => {}
        }
    }
    if has_selected {
        bm.select_history_merge_from_targetmap(&targetmap_all, true);
    }
    bm.delete_context(Mark::Tool(ELE_DEL), DeleteContext::OnlyTagged);
}

const VERT_KEEP: i16 = 8;
const EDGE_MARK: i16 = 1;

/// The types whose values can be added and scaled (`LayerTypeInfo::multiply` and `add`).
fn math_layers(bm: &BMesh) -> Vec<usize> {
    bm.ldata.layers.iter().enumerate().filter(|(_, l)| l.data.has_math()).map(|(i, _)| i).collect()
}

pub(crate) fn bmo_pointmerge_facedata_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let Some(vert_target) = op.slots_in.verts("vert_target").first().copied() else { return };
    let loops: Vec<LoopId> = bm.loops_of_vert(vert_target).collect();
    let Some(&l_first) = loops.first() else { return };
    let fac = 1.0 / loops.len() as f32;
    // As the original: the other corners keep their scaled values, until the copy below.
    for layer in math_layers(bm) {
        let Some(l) = bm.ldata.layers.get_mut(layer) else { continue };
        for &l_iter in &loops {
            data_multiply(&mut l.data, l_iter.slot(), fac);
            if l_iter != l_first {
                data_add(&mut l.data, l_first.slot(), l_iter.slot());
            }
        }
    }
    for v in op.slots_in.verts("verts") {
        let loops: Vec<LoopId> = bm.loops_of_vert(v).filter(|&l| l != l_first).collect();
        for l in loops {
            bm.ldata.copy_block(l_first.slot(), l.slot());
        }
    }
}

/// `CustomData_data_multiply`.
fn data_multiply(data: &mut LayerData, i: usize, fac: f32) {
    match data {
        LayerData::Float2(v) => v.get_mut(i).into_iter().flatten().for_each(|x| *x *= fac),
        LayerData::Color(v) => v.get_mut(i).into_iter().flatten().for_each(|x| *x *= fac),
        LayerData::ColorByte(v) => {
            v.get_mut(i).into_iter().flatten().for_each(|x| *x = (f32::from(*x) * fac) as u8);
        }
        _ => {}
    }
}

/// `CustomData_data_add`.
fn data_add(data: &mut LayerData, to: usize, from: usize) {
    macro_rules! add {
        ($v:ident, $f:expr) => {
            if let Some(b) = $v.get(from).copied() {
                $v.get_mut(to).into_iter().flatten().zip(b).for_each($f);
            }
        };
    }
    match data {
        LayerData::Float2(v) => add!(v, |(a, b)| *a += b),
        LayerData::Color(v) => add!(v, |(a, b)| *a += b),
        LayerData::ColorByte(v) => add!(v, |(a, b)| *a = a.wrapping_add(b)),
        _ => {}
    }
}

/// Gives some corners the middle between the smallest and greatest of their values
/// (`CustomData_data_initminmax` and on).
fn data_set_middle(data: &mut LayerData, places: &[usize]) {
    macro_rules! middle {
        ($v:ident, $min:expr, $max:expr) => {{
            let (mut min, mut max) = ($min, $max);
            for x in places.iter().filter_map(|&i| $v.get(i)) {
                for ((lo, hi), &x) in min.iter_mut().zip(max.iter_mut()).zip(x) {
                    if x < *lo {
                        *lo = x;
                    }
                    if x > *hi {
                        *hi = x;
                    }
                }
            }
            (min, max)
        }};
    }
    match data {
        LayerData::Float2(v) => {
            let (min, max) = middle!(v, [1.0e30f32; 2], [-1.0e30f32; 2]);
            let mid = [min[0] * 0.5 + max[0] * 0.5, min[1] * 0.5 + max[1] * 0.5];
            places.iter().for_each(|&i| v.get_mut(i).into_iter().for_each(|x| *x = mid));
        }
        LayerData::Color(v) => {
            // `FLT_MIN`, the smallest positive number, as the original has it.
            let (min, max) = middle!(v, [f32::MAX; 4], [f32::MIN_POSITIVE; 4]);
            let mut mid = min.map(|x| x * 0.5);
            mid.iter_mut().zip(max).for_each(|(m, x)| *m += x * 0.5);
            places.iter().for_each(|&i| v.get_mut(i).into_iter().for_each(|x| *x = mid));
        }
        LayerData::ColorByte(v) => {
            let (min, max) = middle!(v, [255u8; 4], [0u8; 4]);
            let half = |x: u8| (f32::from(x) * 0.5) as u8;
            let mut mid = min.map(half);
            mid.iter_mut().zip(max).for_each(|(m, x)| *m = m.wrapping_add(half(x)));
            places.iter().for_each(|&i| v.get_mut(i).into_iter().for_each(|x| *x = mid));
        }
        _ => {}
    }
}

pub(crate) fn bmo_average_vert_facedata_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let places: Vec<usize> =
        op.slots_in.verts("verts").into_iter().flat_map(|v| bm.loops_of_vert(v)).map(|l| l.slot()).collect();
    for layer in math_layers(bm) {
        if let Some(l) = bm.ldata.layers.get_mut(layer) {
            data_set_middle(&mut l.data, &places);
        }
    }
}

pub(crate) fn bmo_pointmerge_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let merge_co = op.slots_in.vec("merge_co");
    let explicit = op.slots_in.verts("vert_target").first().copied();
    let mut vert_target = explicit;
    let mut map = SlotMap::default();
    for v in op.slots_in.verts("verts") {
        match vert_target {
            None => {
                vert_target = Some(v);
                bm.verts[v].co = merge_co;
            }
            Some(target) if target != v => map.insert_elem(v, target),
            Some(_) => {}
        }
    }
    bm.op_call("weld_verts", |s| {
        s.set_map("targetmap", map);
        s.set_bool("average_vert_data", explicit.is_none());
    });
}

pub(crate) fn bmo_collapse_exec(bm: &mut BMesh, op: &mut BMOperator) {
    if op.slots_in.bool("uvs") {
        bm.op_call("collapse_uvs", |s| s.copy_from("edges", &op.slots_in, "edges"));
    }
    bm.oflag_enable_all(op.slots_in.elems("edges"), BM_EDGE, EDGE_MARK);
    let mut walker = VertShellWalker::new(WalkMask { edge: EDGE_MARK, ..WalkMask::default() });
    let mut map = SlotMap::default();
    let edges: Vec<EdgeId> = bm.edges.ids().filter(|&e| bm.oflag_test(e, EDGE_MARK)).collect();
    for e in edges {
        let shell = walker.walk(bm, bm.edges[e].v1);
        let Some(&last) = shell.last() else { continue };
        let mut center = [0.0; 3];
        for &e in &shell {
            for v in bm.verts_of_edge(e) {
                center = add_v3(center, bm.verts[v].co);
                bm.verts[v].disable(BM_ELEM_TAG);
            }
        }
        center = mul_v3_fl(center, 1.0 / (shell.len() * 2) as f32);
        // Any of them will do to merge into.
        let v_tar = bm.edges[last].v1;
        for e in shell.into_iter().rev() {
            for v_src in bm.verts_of_edge(e) {
                bm.verts[v_src].co = center;
                if v_src != v_tar && !bm.verts[v_src].test(BM_ELEM_TAG) {
                    bm.verts[v_src].enable(BM_ELEM_TAG);
                    map.insert_elem(v_src, v_tar);
                }
            }
        }
    }
    bm.op_call("weld_verts", |s| s.set_map("targetmap", map));
}

pub(crate) fn bmo_collapse_uvs_exec(bm: &mut BMesh, op: &mut BMOperator) {
    bm.oflag_enable_all(op.slots_in.elems("edges"), BM_EDGE, EDGE_MARK);
    for layer in math_layers(bm) {
        // `bmo_collapsecon_do_layer`.
        let mask = WalkMask { edge: EDGE_MARK, ..WalkMask::default() };
        let mut walker = LoopDataIslandWalker::new(mask, layer);
        for l in bm.loops_in_order() {
            if bm.oflag_test(bm.loops[l].e, EDGE_MARK) {
                let island: Vec<usize> = walker.walk(bm, l).into_iter().map(|l| l.slot()).collect();
                if !island.is_empty()
                    && let Some(layer) = bm.ldata.layers.get_mut(layer)
                {
                    data_set_middle(&mut layer.data, &island);
                }
            }
        }
    }
}

/// `kdtree_calc_duplicates_cb`: for each vertex the one it is merged into, -1 for none. `duplicates`
/// holds a vertex's own number where it is to be kept. `pick` chooses among a cluster.
fn calc_duplicates(
    tree: &KDTree<3>,
    cos: &[Float3],
    range: f32,
    duplicates: &mut Array<i32>,
    has_self_index: bool,
    pick: impl Fn(&[i32]) -> i32,
) -> usize {
    let at = |i: i32| usize::try_from(i).unwrap_or(usize::MAX);
    let co = |i: i32| cos.get(at(i)).copied().unwrap_or_default();
    let mut found = 0;
    if has_self_index {
        // Each point goes to the nearest of those kept.
        let mut dist_best: Array<f32> = Array::new(cos.len());
        for node in tree.node_indices() {
            if duplicates[at(node)] != node {
                continue;
            }
            tree.range_search_cb(co(node), range, |neighbor, _, dist_sq| {
                let target = duplicates[at(neighbor)];
                if target == -1 {
                    duplicates[at(neighbor)] = node;
                    dist_best[at(neighbor)] = dist_sq;
                    found += 1;
                } else if target != neighbor {
                    let best = &mut dist_best[at(neighbor)];
                    if dist_sq < *best || (dist_sq == *best && node < target) {
                        *best = dist_sq;
                        duplicates[at(neighbor)] = node;
                    }
                }
                true
            });
        }
    }
    let mut cluster: Vec<i32> = Vec::new();
    for node in tree.node_indices() {
        if duplicates[at(node)] != -1 {
            continue;
        }
        cluster.clear();
        tree.range_search_cb(co(node), range, |neighbor, _, _| {
            if duplicates[at(neighbor)] == -1 {
                cluster.push(neighbor);
            }
            true
        });
        if cluster.is_empty() {
            continue;
        }
        found += cluster.len();
        cluster.push(node);
        let target = pick(&cluster);
        for &i in &cluster {
            duplicates[at(i)] = target;
        }
    }
    found
}

/// `bmesh_find_doubles_by_distance_impl`.
fn find_doubles_by_distance(bm: &BMesh, verts: &[VertId], dist: f32, has_keep_vert: bool) -> Option<Array<i32>> {
    let cos: Vec<Float3> = verts.iter().map(|&v| bm.verts[v].co).collect();
    let mut tree: KDTree<3> = KDTree::new(verts.len());
    let mut duplicates: Array<i32> = Array::filled(verts.len(), -1);
    let mut has_self_index = false;
    for (i, &v) in verts.iter().enumerate() {
        let index = i32::try_from(i).unwrap_or(-1);
        tree.insert(index, bm.verts[v].co);
        if has_keep_vert && bm.oflag_test(v, VERT_KEEP) {
            duplicates[i] = index;
            has_self_index = true;
        }
    }
    tree.balance();
    let co = |i: i32| usize::try_from(i).ok().and_then(|i| cos.get(i)).copied().unwrap_or_default();
    // `deduplicate_target_calc_fn`: the vertex nearest to the middle of the cluster, the first of equals.
    let pick = |cluster: &[i32]| {
        if let [a, b] = cluster {
            return *a.min(b);
        }
        let sum = cluster.iter().fold([0.0; 3], |sum, &i| add_v3(sum, co(i)));
        let centroid = sum.map(|x| x / cluster.len() as f32);
        let Some((&last, others)) = cluster.split_last() else { return -1 };
        let (mut best, mut best_dist) = (last, len_squared_v3v3(centroid, co(last)));
        for &i in others {
            let dist = len_squared_v3v3(centroid, co(i));
            if dist > best_dist || (dist == best_dist && i > best) {
                continue;
            }
            (best, best_dist) = (i, dist);
        }
        best
    };
    (calc_duplicates(&tree, &cos, dist, &mut duplicates, has_self_index, pick) != 0).then_some(duplicates)
}

/// `bmesh_find_doubles_by_distance_connected_impl`: only vertices connected by an edge or a face.
fn find_doubles_connected(bm: &BMesh, verts: &[VertId], dist: f32, has_keep_vert: bool) -> Option<Array<i32>> {
    let index_of: FxHashMap<VertId, usize> = verts.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let mut duplicates: Array<i32> = verts
        .iter()
        .enumerate()
        .map(|(i, &v)| if has_keep_vert && bm.oflag_test(v, VERT_KEEP) { i as i32 } else { -1 })
        .collect();
    let dist_sq = dist * dist;
    let mut found = false;
    for (i, &v) in verts.iter().enumerate() {
        let index = i as i32;
        if duplicates[i] != -1 && duplicates[i] != index {
            continue;
        }
        let co_check = bm.verts[v].co;
        let mut stack = vec![v];
        while let Some(v_check) = stack.pop() {
            let mut check = |v_other: VertId, stack: &mut Vec<VertId>| {
                if len_squared_v3v3(bm.verts[v_other].co, co_check) < dist_sq
                    && let Some(&i_other) = index_of.get(&v_other)
                    && duplicates[i_other] == -1
                {
                    duplicates[i_other] = index;
                    stack.push(v_other);
                    found = true;
                }
            };
            for e in bm.edges_of_vert(v_check) {
                check(bm.edges[e].other_vert(v_check), &mut stack);
                for l in bm.loops_of_edge(e) {
                    if bm.loops[l].v != v_check || bm.faces[bm.loops[l].f].len <= 3 {
                        continue;
                    }
                    // The corners that aren't neighbours.
                    let l_end = bm.loops[l].prev;
                    for l_iter in bm.loops_from(l).skip(2).take_while(|&l| l != l_end) {
                        check(bm.loops[l_iter].v, &mut stack);
                    }
                }
            }
        }
    }
    found.then_some(duplicates)
}

/// `bmesh_find_doubles_common`: the map from vertices to those they are merged into.
fn find_doubles(bm: &mut BMesh, op: &BMOperator) -> SlotMap {
    let verts = op.slots_in.verts("verts");
    let dist = op.slots_in.float("dist");
    let has_keep_vert = op.slots_in.exists("keep_verts") && !op.slots_in.verts("keep_verts").is_empty();
    if has_keep_vert {
        bm.oflag_enable_all(op.slots_in.elems("keep_verts"), BM_VERT, VERT_KEEP);
    }
    let duplicates = if op.slots_in.bool("use_connected") {
        find_doubles_connected(bm, &verts, dist, has_keep_vert)
    } else {
        find_doubles_by_distance(bm, &verts, dist, has_keep_vert)
    };
    let mut map = SlotMap::default();
    for (i, d) in duplicates.into_iter().flatten().enumerate() {
        // -1 for a vertex without one, its own number for one others are merged into.
        if let Some(d) = usize::try_from(d).ok().filter(|&d| d != i)
            && let (Some(&v), Some(&v_other)) = (verts.get(i), verts.get(d))
        {
            map.insert_elem(v, v_other);
        }
    }
    map
}

pub(crate) fn bmo_remove_doubles_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let map = find_doubles(bm, op);
    bm.op_call("weld_verts", |s| s.set_map("targetmap", map));
}

pub(crate) fn bmo_find_doubles_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let map = find_doubles(bm, op);
    op.slots_out.set_map("targetmap.out", map);
}
