// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! `bench`: start-up, opening, saving and memory, ours against the original's, measured the same
//! way on the same machine in the same run, with all cores and with one.
//!
//! - Start-up: wall time of a whole process from launch to exit (ours: `startup-probe`, the
//!   original: background mode with the factory settings).
//! - Start-up to a file: a process that opens the file and exits (ours also makes it draw-ready;
//!   the original: `-b FILE`), with its peak memory; and ours to the first frame drawn, the GPU
//!   coming up on a thread beside the file.
//! - Open: inside one process, the median of several opens (ours: read, decompress, index, the
//!   scene, every mesh; the original: `wm.open_mainfile`).
//! - Normals + triangles: of every mesh, one mesh after another (the original:
//!   `calc_loop_triangles` and vertex normals on the evaluated meshes). Draw-ready, ours only:
//!   the meshes read and their vertex and index arrays built too.
//! - Save (`--save`): ours writes the open file again; the original `wm.save_as_mainfile`.
//! - One thread: ours in a one-thread pool, the original with `-t 1`.

use crate::Args;
use crate::memory;
use crate::scene_view::{choose_view, frame_settings};
use blenkernel::mesh_geometry::mesh_geometry;
use blenkernel::{DisplayScene, Mesh};
use blenloader::BlendFile;
use blenloader::writefile::{file_blocks, write_blocks};
use draw::engine::{GpuStart, Offscreen, extract_scene, wait_idle};
use draw::{Gpu, GpuScene, Renderer};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// `startup-probe [FILE] [--no-gpu]`: what a session needs before it can show anything, then
/// quit. With a file: the GPU starts on a thread while the file opens; the first frame is drawn.
pub fn startup_probe(file: Option<&Path>, no_gpu: bool, started: Instant) -> Result<(), String> {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    match (file, no_gpu) {
        (None, true) => {}
        (None, false) => {
            let gpu = Gpu::headless_cached(crate::cache_dir().as_deref())?;
            let t = Instant::now();
            let _renderer = Renderer::new(&gpu, format);
            let pipelines = t.elapsed();
            gpu.save_pipeline_cache();
            wait_idle(&gpu)?;
            let s = gpu.start;
            println!(
                "BCPHASE instance {:.1} adapter {:.1} device {:.1} cache {:.1} pipelines {:.1} cached {}",
                ms(s.instance),
                ms(s.adapter),
                ms(s.device),
                ms(s.cache),
                ms(pipelines),
                gpu.pipeline_cache.as_ref().is_some_and(|c| c.was_loaded())
            );
        }
        (Some(path), true) => {
            let file = BlendFile::open(path).map_err(|e| e.to_string())?;
            let scene = DisplayScene::read(&file);
            let (batches, _) = extract_scene(&file, &scene);
            drop(batches);
        }
        (Some(path), false) => {
            let start = GpuStart::headless(format, crate::cache_dir());
            let file = BlendFile::open(path).map_err(|e| e.to_string())?;
            let scene = DisplayScene::read(&file);
            let view = choose_view(&file, &scene, false);
            let (gpu, mut renderer) = start.wait()?;
            let gpu_scene = GpuScene::build(&gpu, &file, &scene)?;
            let (w, h) = (view.size[0].max(64), view.size[1].max(64));
            let target = Offscreen::new(&gpu, w, h, format);
            renderer.render(&gpu, &gpu_scene, &frame_settings(&view, &scene, false, w, h), &target.view, w, h);
            wait_idle(&gpu)?;
        }
    }
    println!("BCPROBE {:.3}", started.elapsed().as_secs_f64() * 1e3);
    Ok(())
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn mb(bytes: Option<u64>) -> f64 {
    bytes.map_or(f64::NAN, |b| b as f64 / (1024.0 * 1024.0))
}

/// Wall time of running a command to its end in ms, its peak memory, and its output.
fn time_process(cmd: &mut Command) -> Result<(f64, Option<u64>, String), String> {
    let t = Instant::now();
    use std::io::Read;
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    // Standard error is drained on its own thread so neither pipe can fill up and stall the child.
    let err_reader = child.stderr.take().map(|mut s| {
        std::thread::spawn(move || {
            let mut e = String::new();
            let _ = s.read_to_string(&mut e);
            e
        })
    });
    let mut out = String::new();
    if let Some(mut s) = child.stdout.take() {
        s.read_to_string(&mut out).map_err(|e| e.to_string())?;
    }
    let err = err_reader.and_then(|h| h.join().ok()).unwrap_or_default();
    let status = child.wait().map_err(|e| e.to_string())?;
    let elapsed = ms(t.elapsed());
    let peak = memory::peak_of_child(&child);
    if !status.success() {
        return Err(format!("{:?} failed: {err}", cmd.get_program()));
    }
    Ok((elapsed, peak, out))
}

/// Keeps the original's user configuration out of the user's profile while it is timed.
fn original_command(exe: &Path, threads: Option<u32>) -> Command {
    let mut c = Command::new(exe);
    c.env_remove(crate::DRIVER_CACHE);
    let user = std::env::temp_dir().join("blendercraft-bench-user");
    for (var, sub) in [
        ("BLENDER_USER_RESOURCES", ""),
        ("BLENDER_USER_CONFIG", "config"),
        ("BLENDER_USER_SCRIPTS", "scripts"),
        ("BLENDER_USER_DATAFILES", "datafiles"),
        ("BLENDER_USER_EXTENSIONS", "extensions"),
    ] {
        c.env(var, user.join(sub));
    }
    c.args(["-b", "--factory-startup", "-noaudio"]);
    if let Some(t) = threads {
        c.args(["-t", &t.to_string()]);
    }
    c
}

const ORIGINAL_SCRIPT: &str = r#"
import bpy, os, sys, time
argv = sys.argv[sys.argv.index("--") + 1:]
path, runs, save_dir = argv[0], int(argv[1]), argv[2]
opens, evals, preps, plain, zstd = [], [], [], [], []
for i in range(runs):
    t0 = time.perf_counter()
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=True)
    t1 = time.perf_counter()
    dg = bpy.context.evaluated_depsgraph_get()
    t2 = time.perf_counter()
    seen = set()
    for inst in dg.object_instances:
        ob = inst.object
        if ob.type != 'MESH' or ob.data.name in seen:
            continue
        seen.add(ob.data.name)
        me = ob.data
        me.calc_loop_triangles()
        if len(me.vertices):
            me.vertex_normals[0].vector
    t3 = time.perf_counter()
    opens.append(t1 - t0); evals.append(t2 - t1); preps.append(t3 - t2)
if save_dir != "-":
    for i in range(runs):
        for compress, out in ((False, plain), (True, zstd)):
            target = os.path.join(save_dir, "original_save.blend")
            t0 = time.perf_counter()
            bpy.ops.wm.save_as_mainfile(filepath=target, compress=compress, copy=True)
            out.append(time.perf_counter() - t0)
            os.remove(target)
print("BCBENCH open " + ",".join("%.6f" % x for x in opens))
print("BCBENCH eval " + ",".join("%.6f" % x for x in evals))
print("BCBENCH prep " + ",".join("%.6f" % x for x in preps))
print("BCBENCH plain " + ",".join("%.6f" % x for x in plain))
print("BCBENCH zstd " + ",".join("%.6f" % x for x in zstd))
print("BCBENCH version " + bpy.app.version_string)
"#;

struct Original {
    version: String,
    open: f64,
    eval: f64,
    prep: f64,
    plain: f64,
    zstd: f64,
}

fn run_original(
    exe: &Path,
    file: &Path,
    runs: usize,
    threads: Option<u32>,
    save_dir: Option<&Path>,
) -> Result<Original, String> {
    let script = std::env::temp_dir().join("blendercraft_bench_original.py");
    std::fs::write(&script, ORIGINAL_SCRIPT).map_err(|e| e.to_string())?;
    let save = save_dir.map_or_else(|| "-".to_owned(), |d| d.display().to_string());
    let (_, _, text) = time_process(
        original_command(exe, threads)
            .arg("--python-exit-code")
            .arg("1")
            .arg("--python")
            .arg(&script)
            .arg("--")
            .arg(file)
            .arg(runs.to_string())
            .arg(save),
    )?;
    let series = |key: &str| -> Vec<f64> {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("BCBENCH {key} ")))
            .map(|v| v.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).map(|s| s * 1e3).collect())
            .unwrap_or_default()
    };
    let version = text.lines().find_map(|l| l.strip_prefix("BCBENCH version ")).unwrap_or("?").to_owned();
    if series("open").is_empty() {
        return Err("the original's timing script printed no times".into());
    }
    Ok(Original {
        version,
        open: median(series("open")),
        eval: median(series("eval")),
        prep: median(series("prep")),
        plain: median(series("plain")),
        zstd: median(series("zstd")),
    })
}

/// Ours, in this process: open, draw-ready and (optionally) save, medians over `runs`.
struct Ours {
    open: f64,
    prep: f64,
    /// Face and vertex normals and triangles only: the work the original's `prep` times.
    geometry: f64,
    plain: f64,
    zstd: f64,
    /// The same saves without their wait for the disk, as the original saves.
    plain_unsynced: f64,
    zstd_unsynced: f64,
    parts: blenloader::OpenTimings,
    mesh_ms: f64,
    tris: usize,
    verts: usize,
}

fn run_ours(path: &Path, runs: usize, save_dir: Option<&Path>) -> Result<Ours, String> {
    let (mut opens, mut preps, mut plain, mut zstd) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut plain_unsynced, mut zstd_unsynced, mut geometry) = (Vec::new(), Vec::new(), Vec::new());
    let mut parts = blenloader::OpenTimings::default();
    let (mut mesh_ms, mut tris, mut verts) = (0.0, 0, 0);
    for _ in 0..runs {
        let t0 = Instant::now();
        let file = BlendFile::open(path).map_err(|e| e.to_string())?;
        let scene = DisplayScene::read(&file);
        let t_scene = Instant::now();
        verts = file.ids(*b"ME").filter_map(|b| Mesh::read(b).ok()).map(|m| m.verts_num()).sum();
        opens.push(ms(t0.elapsed()));
        mesh_ms = ms(t_scene.elapsed());
        let t1 = Instant::now();
        let (batches, stats) = extract_scene(&file, &scene);
        preps.push(ms(t1.elapsed()));
        drop(batches);
        let meshes: Vec<Mesh<'_>> = file.ids(*b"ME").filter_map(|b| Mesh::read(b).ok()).collect();
        let t2 = Instant::now();
        for m in &meshes {
            std::hint::black_box(mesh_geometry(m, true));
        }
        geometry.push(ms(t2.elapsed()));
        drop(meshes);
        parts = file.timings;
        tris = stats.triangles;
        if let Some(dir) = save_dir {
            for (compress, out, unsynced) in
                [(false, &mut plain, &mut plain_unsynced), (true, &mut zstd, &mut zstd_unsynced)]
            {
                let target = dir.join("ours_save.blend");
                let t = Instant::now();
                let pieces = write_blocks(&file.header, file_blocks(&file, &|_| None));
                let stats = blenloader::writefile::save(&pieces, &target, compress).map_err(|e| e.to_string())?;
                let total = t.elapsed();
                out.push(ms(total));
                unsynced.push(ms(total.saturating_sub(stats.sync)));
                let _ = std::fs::remove_file(&target);
            }
        }
    }
    Ok(Ours {
        open: median(opens),
        prep: median(preps),
        geometry: median(geometry),
        plain: median(plain),
        zstd: median(zstd),
        plain_unsynced: median(plain_unsynced),
        zstd_unsynced: median(zstd_unsynced),
        parts,
        mesh_ms,
        tris,
        verts,
    })
}

fn in_one_thread<T: Send>(f: impl FnOnce() -> T + Send) -> Result<T, String> {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build().map_err(|e| e.to_string())?;
    Ok(pool.install(f))
}

/// A fresh, empty folder under the system temporary folder.
fn temp_dir(name: &str) -> Result<PathBuf, String> {
    let d = std::env::temp_dir().join(format!("blendercraft-bench-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

fn probe(exe: &Path, args: &[&str], cache: &Path) -> Result<(f64, Option<u64>, String), String> {
    let mut probe = Command::new(exe);
    // This process has set the driver's cache folder; the one measured sets its own.
    probe.args(args).env("BLENDERCRAFT_CACHE_DIR", cache).env_remove(crate::DRIVER_CACHE);
    time_process(&mut probe)
}

pub fn run(path: &Path, args: &Args) -> Result<(), String> {
    let runs: usize = args.value("runs").and_then(|r| r.parse().ok()).unwrap_or(5).max(1);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let file_arg = path.to_string_lossy().to_string();
    let save_dir = if args.flag("save") { Some(temp_dir("save")?) } else { None };

    // Start-up, as whole processes. The GPU start is timed with an empty pipeline cache (cold)
    // and with the cache the previous start left (warm).
    let cache = temp_dir("cache")?;
    let (mut s_cpu, mut s_cold, mut s_warm, mut s_frame, mut s_file, mut p_file) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut phases_cold = String::new();
    let mut phases_warm = String::new();
    for _ in 0..runs {
        s_cpu.push(probe(&exe, &["startup-probe", "--no-gpu"], &cache)?.0);
        let _ = std::fs::remove_dir_all(&cache);
        let (t, _, out) = probe(&exe, &["startup-probe"], &cache)?;
        s_cold.push(t);
        phases_cold = out.lines().find_map(|l| l.strip_prefix("BCPHASE ")).unwrap_or("").to_owned();
        let (t, _, out) = probe(&exe, &["startup-probe"], &cache)?;
        s_warm.push(t);
        phases_warm = out.lines().find_map(|l| l.strip_prefix("BCPHASE ")).unwrap_or("").to_owned();
        let (t, _, _) = probe(&exe, &["startup-probe", &file_arg], &cache)?;
        s_frame.push(t);
        let (t, peak, _) = probe(&exe, &["startup-probe", &file_arg, "--no-gpu"], &cache)?;
        s_file.push(t);
        p_file.push(mb(peak));
    }

    // Opening, draw-ready and saving, in this process: all threads, then one.
    let all = run_ours(path, runs, save_dir.as_deref())?;
    let one = in_one_thread(|| run_ours(path, runs, save_dir.as_deref()))??;

    let mut gpu_line = None;
    if args.flag("gpu") {
        let gpu = Gpu::headless()?;
        let file = BlendFile::open(path).map_err(|e| e.to_string())?;
        let scene = DisplayScene::read(&file);
        let t = Instant::now();
        let gpu_scene = GpuScene::build(&gpu, &file, &scene)?;
        let upload = ms(t.elapsed());
        let view = choose_view(&file, &scene, false);
        let (w, h) = (view.size[0].max(64), view.size[1].max(64));
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let mut renderer = Renderer::new(&gpu, format);
        let target = Offscreen::new(&gpu, w, h, format);
        let frame = frame_settings(&view, &scene, false, w, h);
        renderer.render(&gpu, &gpu_scene, &frame, &target.view, w, h);
        wait_idle(&gpu)?;
        renderer.is_navigating = true;
        let mut frames = Vec::new();
        for _ in 0..30 {
            let t = Instant::now();
            renderer.render(&gpu, &gpu_scene, &frame, &target.view, w, h);
            wait_idle(&gpu)?;
            frames.push(ms(t.elapsed()));
        }
        gpu_line = Some(format!(
            "GPU {}: scene build (read + extract + upload) {:.1} ms; frame at {}x{}: median {:.2} ms",
            gpu.describe(),
            upload,
            w,
            h,
            median(frames)
        ));
    }

    struct OriginalRuns {
        all: Original,
        one: Original,
        startup: f64,
        file: f64,
        file_peak: f64,
    }
    let original = match args.value("blender") {
        Some(b) => {
            let b = Path::new(b);
            let (mut st, mut sf, mut pf) = (Vec::new(), Vec::new(), Vec::new());
            for _ in 0..runs {
                st.push(time_process(original_command(b, None).args(["--python-expr", "pass"]))?.0);
                let (t, peak, _) = time_process(original_command(b, None).arg(path).args(["--python-expr", "pass"]))?;
                sf.push(t);
                pf.push(mb(peak));
            }
            Some(OriginalRuns {
                all: run_original(b, path, runs, None, save_dir.as_deref())?,
                one: run_original(b, path, runs, Some(1), save_dir.as_deref())?,
                startup: median(st),
                file: median(sf),
                file_peak: median(pf),
            })
        }
        None => None,
    };
    if let Some(d) = &save_dir {
        let _ = std::fs::remove_dir_all(d);
    }
    let _ = std::fs::remove_dir_all(&cache);

    println!(
        "{}: {} vertices in meshes, {} triangles drawn; medians of {runs} runs; {} cores",
        path.display(),
        all.verts,
        all.tris,
        std::thread::available_parallelism().map_or(0, |n| n.get())
    );
    let p = all.parts;
    println!(
        "ours, open split (all threads): read {:.1}, decompress {:.1}, block headers {:.1}, aligned copy {:.1}, SDNA {:.1}, address lookups {:.1}, meshes {:.1} ms",
        ms(p.read),
        ms(p.decompress),
        ms(p.bheads),
        ms(p.copy),
        ms(p.sdna),
        ms(p.lookup),
        all.mesh_ms
    );
    println!("ours, GPU start phases in ms, cold pipeline cache: {phases_cold}");
    println!("ours, GPU start phases in ms, warm pipeline cache: {phases_warm}");
    let (sc, cold, warm, frame, sfile, pfile) =
        (median(s_cpu), median(s_cold), median(s_warm), median(s_frame), median(s_file), median(p_file));
    let name = crate::APP_NAME;
    match &original {
        Some(o) => {
            println!(
                "\n{:<52} {:>12} {:>12} {:>12} {:>12} {:>9} {:>9}",
                "",
                name,
                "1 thread",
                format!("orig {}", o.all.version),
                "orig -t 1",
                "faster",
                "1 thread"
            );
            let row = |label: &str, a: f64, a1: f64, b: f64, b1: f64, unit: &str| {
                let f = |x: f64| if x.is_nan() { "-".to_owned() } else { format!("{x:.1} {unit}") };
                let r =
                    |x: f64, y: f64| if x.is_nan() || y.is_nan() { "-".to_owned() } else { format!("{:.1}x", y / x) };
                println!(
                    "{label:<52} {:>12} {:>12} {:>12} {:>12} {:>9} {:>9}",
                    f(a),
                    f(a1),
                    f(b),
                    f(b1),
                    r(a, b),
                    r(a1, b1)
                );
            };
            let n = f64::NAN;
            row("start-up, process launch to exit (no GPU)", sc, n, o.startup, n, "ms");
            row("start-up with GPU and pipelines, cold cache", cold, n, o.startup, n, "ms");
            row("start-up with GPU and pipelines, warm cache", warm, n, o.startup, n, "ms");
            row("start-up + open FILE, draw-ready (no GPU)", sfile, n, o.file, n, "ms");
            row("  peak memory of that process", pfile, n, o.file_peak, n, "MB");
            row("start-up to first frame of FILE (GPU on a thread)", frame, n, o.file, n, "ms");
            row("open file (to scene and meshes in memory)", all.open, one.open, o.all.open, o.one.open, "ms");
            row("normals + triangles", all.geometry, one.geometry, o.all.prep, o.one.prep, "ms");
            row("draw-ready: also vertex, index arrays (ours only)", all.prep, one.prep, n, n, "ms");
            if save_dir.is_some() {
                let (op, oz) = ((o.all.plain, o.one.plain), (o.all.zstd, o.one.zstd));
                row("save, uncompressed", all.plain_unsynced, one.plain_unsynced, op.0, op.1, "ms");
                row("save, zstd", all.zstd_unsynced, one.zstd_unsynced, oz.0, oz.1, "ms");
                row("save, uncompressed, waiting for the disk (ours only)", all.plain, one.plain, n, n, "ms");
                row("save, zstd, waiting for the disk (ours only)", all.zstd, one.zstd, n, n, "ms");
            }
            println!("(the original's depsgraph evaluation after open: {:.1} ms, not counted above)", o.all.eval);
        }
        None => {
            println!(
                "start-up: {sc:.1} ms without GPU, {cold:.1} / {warm:.1} ms with GPU (cold / warm cache); start-up + open {sfile:.1} ms ({pfile:.0} MB peak), to first frame {frame:.1} ms"
            );
            println!(
                "open {:.1} ms (1 thread {:.1}); normals + triangles {:.1} ms (1 thread {:.1}); draw-ready {:.1} ms (1 thread {:.1}); save plain {:.1} / zstd {:.1} ms",
                all.open, one.open, all.geometry, one.geometry, all.prep, one.prep, all.plain, all.zstd
            );
            println!("(pass --blender PATH to time the original the same way)");
        }
    }
    if let Some(l) = gpu_line {
        println!("{l}");
    }
    Ok(())
}
