// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `rustblender` command.
//!
//! ```text
//! rustblender info FILE                 what a .blend file holds
//! rustblender render FILE --out PNG     draw its 3D view without a window
//!              [--size WxH] [--camera]   (--camera: through the scene camera, as a render)
//! rustblender view FILE                 open it in a window
//! rustblender ui [FILE] --out PNG       draw the whole interface without a window
//!              [--size WxH] [--scale S] [--workspace NAME] [--no-load-ui] [--runs N]
//! rustblender bench FILE [--blender EXE] [--runs N] [--gpu] [--save]
//!                                        time start-up, opening and saving against the original
//! rustblender save IN OUT [--compress | --plain] [--upgrade [--no-versioning] [--force]]
//!                                        write an opened file again (--upgrade: in the current DNA)
//! rustblender check-files DIR|LIST [--out TSV]
//!                                        read, type, write again and read back every file
//! rustblender compare A.png B.png       pixel difference of two images
//! ```

mod bench;
mod check_files;
mod image;
mod memory;
mod program;
mod save;
mod scene_view;
mod ui;
mod viewer;

use std::path::PathBuf;
use std::process::ExitCode;

/// The program's name in one place (a working name).
pub const APP_NAME: &str = "RustBlender";

/// Where caches live (compiled GPU pipelines): `BLENDERCRAFT_CACHE_DIR` when set, else the
/// system's cache folder under the program's name.
#[must_use]
pub fn cache_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("BLENDERCRAFT_CACHE_DIR") {
        return Some(PathBuf::from(d));
    }
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library").join("Caches"))
    } else {
        std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| home().map(|h| h.join(".cache")))
    };
    Some(base?.join(APP_NAME).join("cache"))
}

/// Where NVIDIA's driver keeps its shader cache.
const DRIVER_CACHE: &str = "__GL_SHADER_DISK_CACHE_PATH";

/// Gives NVIDIA's driver a shader cache of our own, unless the user has set one.
///
/// When a program makes its first Vulkan instance, the driver opens every file of its cache, twice.
/// The usual one is shared by all programs: with the 3,834 files it had on a PC much used for
/// development that took 0.6 to 0.8 s of each start. Other drivers do not know the variable.
#[cfg(windows)]
#[allow(unsafe_code)]
fn use_own_driver_cache() {
    if std::env::var_os(DRIVER_CACHE).is_some() {
        return;
    }
    let Some(dir) = cache_dir().map(|d| d.join("driver")) else { return };
    if std::fs::create_dir_all(&dir).is_ok() {
        // SAFETY: changing the environment is always safe on Windows, whose own functions keep
        // threads from reading it half changed (`std::env::set_var`); there are none yet, besides.
        unsafe { std::env::set_var(DRIVER_CACHE, dir) };
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "{APP_NAME} {}\n\nusage:\n  rustblender info FILE\n  rustblender render FILE --out PNG [--size WxH] [--camera] [--frame N]\n  rustblender view [FILE]\n  rustblender ui [FILE] --out PNG [--size WxH] [--scale S] [--workspace NAME] [--no-load-ui] [--runs N] [--click X,Y;X,Y] [--events 'move X,Y;press KEY;type TEXT;show']\n  rustblender bench FILE [--blender EXE] [--runs N] [--gpu] [--save]\n  rustblender save IN OUT [--compress | --plain] [--upgrade [--no-versioning] [--force]]\n  rustblender check-files DIR|LIST [--out TSV]\n  rustblender compare A.png B.png",
        env!("CARGO_PKG_VERSION")
    );
    ExitCode::from(2)
}

/// Simple flag parsing: positional arguments and `--name [value]` options.
pub struct Args {
    pub positional: Vec<String>,
    pub options: Vec<(String, Option<String>)>,
}

impl Args {
    fn parse(raw: impl Iterator<Item = String>, flags_with_values: &[&str]) -> Args {
        let mut positional = Vec::new();
        let mut options = Vec::new();
        let mut it = raw;
        while let Some(a) = it.next() {
            if let Some(name) = a.strip_prefix("--") {
                let value = if flags_with_values.contains(&name) { it.next() } else { None };
                options.push((name.to_owned(), value));
            } else {
                positional.push(a);
            }
        }
        Args { positional, options }
    }

    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        self.options.iter().any(|(n, _)| n == name)
    }

    #[must_use]
    pub fn value(&self, name: &str) -> Option<&str> {
        self.options.iter().find(|(n, _)| n == name).and_then(|(_, v)| v.as_deref())
    }
}

fn main() -> ExitCode {
    let started = std::time::Instant::now();
    #[cfg(windows)]
    use_own_driver_cache();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let mut raw = std::env::args().skip(1);
    let Some(cmd) = raw.next() else { return usage() };
    let args = Args::parse(raw, &["out", "size", "blender", "runs", "scale", "workspace", "click", "events", "frame"]);
    let file = || args.positional.first().map(PathBuf::from);
    let result = match cmd.as_str() {
        "info" => match file() {
            Some(f) => scene_view::info(&f),
            None => return usage(),
        },
        "render" => match (file(), args.value("out")) {
            (Some(f), Some(out)) => {
                let frame = args.value("frame").and_then(|f| f.parse().ok());
                scene_view::render(&f, &PathBuf::from(out), args.value("size"), args.flag("camera"), frame)
            }
            _ => return usage(),
        },
        "view" => viewer::run(file().as_deref()),
        "ui" => ui::run(file().as_deref(), &args, started),
        "bench" => match file() {
            Some(f) => bench::run(&f, &args),
            None => return usage(),
        },
        "check-files" => match file() {
            Some(f) => check_files::run(&f, &args),
            None => return usage(),
        },
        "save" => match (args.positional.first(), args.positional.get(1)) {
            (Some(a), Some(b)) => save::run(&PathBuf::from(a), &PathBuf::from(b), &args),
            _ => return usage(),
        },
        "compare" => match (args.positional.first(), args.positional.get(1)) {
            (Some(a), Some(b)) => image::compare_files(&PathBuf::from(a), &PathBuf::from(b)),
            _ => return usage(),
        },
        // Used by `bench` to time start-up: bring up what a session needs, then quit.
        "startup-probe" => bench::startup_probe(file().as_deref(), args.flag("no-gpu"), started),
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
