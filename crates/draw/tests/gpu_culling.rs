// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The draw commands the GPU makes against the same worked out on the CPU: a thousand objects all
//! around a camera, mirrored, stretched and flattened ones among them. Skipped without a GPU.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenkernel::material::MaterialDisplay;
use blenlib::Float4x4;
use blenlib::rand::RandomNumberGenerator;
use draw::engine::{read_buffer, shader_source};
use draw::intern::draw_context::ObjectRef;
use draw::intern::draw_manager::Manager;
use draw::intern::draw_pass::Pass;
use draw::intern::draw_view::View;
use gpu::{Batch, BatchBuffers, Context, Gpu, PrimType};

fn object(i: u32, rng: &mut RandomNumberGenerator) -> ObjectRef {
    let mut r = |lo: f64, hi: f64| (lo + rng.get_f64() * (hi - lo)) as f32;
    let scale = match i % 10 {
        0 => [-1.0, 1.0, 1.0],
        1 => [1.0, 0.0, 1.0],
        2 => [r(0.1, 8.0), r(0.1, 8.0), r(0.1, 8.0)],
        3 => [1.0, -2.0, 0.5],
        _ => [1.0; 3],
    };
    let turn = blenlib::math_rotation::axis_angle_single_to_mat3('Z', r(0.0, 6.0)).to_4x4();
    let mut m = turn.0;
    for (axis, s) in m.iter_mut().zip(scale) {
        for v in axis.iter_mut() {
            *v *= s;
        }
    }
    m[3] = [r(-40.0, 40.0), r(-40.0, 40.0), r(-10.0, 10.0), 1.0];
    ObjectRef {
        object: i,
        data: None,
        id_name: format!("OB{i}"),
        library: None,
        ob_type: 1,
        object_to_world: Float4x4(m),
        color: [1.0; 4],
        dt: 5,
        dtx: 0,
        index: 0,
        is_selected: false,
        is_active: false,
        // Some have no bounds and are always drawn.
        bounds: (!i.is_multiple_of(17)).then_some(([-1.0; 3], [1.0; 3])),
        materials: vec![MaterialDisplay::DEFAULT],
        material_blocks: vec![None],
    }
}

/// Draws of `batches`, object by object, into two sets of state.
fn record(manager: &mut Manager, pass: &mut Pass, objects: &[ObjectRef], batches: &[Batch]) {
    manager.begin_sync();
    pass.use_custom_ids = true;
    pass.init();
    let subs = [pass.sub(Pass::ROOT, "a"), pass.sub(Pass::ROOT, "b")];
    for (i, ob) in objects.iter().enumerate() {
        let handle = manager.unique_handle(ob);
        pass.draw(subs[i % 2], &batches[i % batches.len()], handle, i as u32 + 100);
        if i % 5 == 0 {
            pass.draw(subs[0], &batches[0], handle, i as u32);
        }
    }
}

fn words(ctx: &mut Context, buffer: &wgpu::Buffer, n: usize) -> Vec<u32> {
    let copy = ctx.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (n.max(1) * 4) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    if n > 0 {
        ctx.encoder().copy_buffer_to_buffer(buffer, 0, &copy, 0, (n * 4) as u64);
    }
    ctx.flush();
    let bytes = read_buffer(&ctx.device, &copy).unwrap();
    bytemuck::pod_collect_to_vec::<u8, u32>(&bytes)[..n].to_vec()
}

#[test]
fn gpu_commands_equal_the_cpus() {
    let Ok(gpu) = Gpu::headless() else {
        eprintln!("no GPU: skipped");
        return;
    };
    let mut ctx = Context::new(&gpu, Box::new(shader_source));
    let mut rng = RandomNumberGenerator::new(7);
    let objects: Vec<ObjectRef> = (0..1000).map(|i| object(i, &mut rng)).collect();
    let shared = BatchBuffers::new(Vec::new(), None);
    let mut batches: Vec<Batch> =
        (0..5).map(|i| Batch::new(PrimType::Tris, shared.clone(), i * 30, 30 + i * 3)).collect();
    batches.push(Batch::new(PrimType::Tris, BatchBuffers::new(Vec::new(), None), 0, 9));

    let view_mat = Float4x4([[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -5.0, 1.0]]);
    for (name, win_mat) in [
        ("perspective", [[1.8, 0.0, 0.0, 0.0], [0.0, 3.2, 0.0, 0.0], [0.0, 0.0, -1.002, -1.0], [0.0, 0.0, -0.2, 0.0]]),
        ("shifted", [[1.8, 0.0, 0.0, 0.0], [0.0, 3.2, 0.0, 0.0], [0.3, -0.2, -1.002, -1.0], [0.0, 0.0, -0.2, 0.0]]),
        ("orthographic", [[0.1, 0.0, 0.0, 0.0], [0.0, 0.2, 0.0, 0.0], [0.0, 0.0, -0.02, 0.0], [0.0, 0.0, -1.0, 1.0]]),
    ] {
        let mut view = View::new(&ctx.device, "test", 1);
        view.sync(&view_mat, &Float4x4(win_mat), 0);

        let (mut manager, mut pass) = (Manager::new(), Pass::main("gpu"));
        record(&mut manager, &mut pass, &objects, &batches);
        manager.end_sync(&mut ctx);
        assert!(!manager.on_cpu(&ctx), "this device makes its draws on the CPU");
        manager.prepare(&mut ctx, &mut pass, &mut view);

        let (mut cpu, mut cpu_pass) = (Manager::new(), Pass::main("cpu"));
        cpu.force_cpu = true;
        record(&mut cpu, &mut cpu_pass, &objects, &batches);
        cpu.end_sync(&mut ctx);
        let bounds = cpu.bounds().to_vec();
        let visible = |i: u32| view.is_visible(&bounds[i as usize]);
        let shown = (1..cpu.resource_len()).filter(|i| visible(*i)).count();
        assert!((50..950).contains(&shown), "{name}: {shown} of 1000 visible, the test shows nothing");
        let multi = cpu_pass.multi_mut_for_tests();
        let (indexed, array, ids) = multi.debug_expected(&visible, true);
        assert!(indexed.is_empty());
        let groups = multi.debug_groups();

        let [_, commands, id_buf] = pass.multi().unwrap().debug_buffers().map(|b| b.cloned());
        assert_eq!(words(&mut ctx, &commands.unwrap(), array.len()), array, "{name}: commands");
        // The order of instances in a group is the GPU's own.
        let got = words(&mut ctx, &id_buf.unwrap(), ids.len());
        let pairs = |v: &[u32], range: std::ops::Range<u32>| {
            let mut p: Vec<[u32; 2]> = range.map(|i| [v[i as usize * 2], v[i as usize * 2 + 1]]).collect();
            p.sort_unstable();
            p
        };
        let mut at = 0;
        for (first, mirrored, others) in groups {
            for len in [mirrored, others] {
                // Only as many as the command draws are written.
                let drawn = array.chunks(4).find(|c| c[3] == first + if at % 2 == 0 { 0 } else { mirrored } && len > 0);
                let n = drawn.map_or(0, |c| c[1]);
                let start = first + if at % 2 == 0 { 0 } else { mirrored };
                assert_eq!(pairs(&got, start..start + n), pairs(&ids, start..start + n), "{name}: instances");
                at += 1;
            }
        }
        // Three buffer sets in each of two states: that many draw calls at most, per winding.
        eprintln!("{name}: {shown} of 1000 objects in view");
    }
}
