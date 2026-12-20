// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lists the scripts of `assets/scripts` with their module names, for `src/bundled.rs`.

use std::fmt::Write;
use std::path::Path;

fn collect(folder: &Path, prefix: &str, out: &mut Vec<(String, bool, String)>) {
    println!("cargo::rerun-if-changed={}", folder.display());
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for e in entries.flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if path.is_dir() {
            collect(&path, &format!("{prefix}{name}."), out);
        } else if let Some(module) = name.strip_suffix(".py") {
            let package = module == "__init__";
            let module = if package { prefix.trim_end_matches('.').to_owned() } else { format!("{prefix}{module}") };
            out.push((module, package, path.to_string_lossy().replace('\\', "/")));
        }
    }
}

fn main() -> std::io::Result<()> {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("../../assets/scripts");
    let mut all = Vec::new();
    for folder in ["startup", "modules"] {
        collect(&root.join(folder), "", &mut all);
    }
    // The default key configuration's items, imported as `blender_default` (Blender's
    // `Blender.py` puts this folder on the module path).
    collect(&root.join("presets/keyconfig/keymap_data"), "", &mut all);
    all.sort();
    let mut text = String::from("&[\n");
    for (module, package, path) in all {
        let _ = writeln!(text, "    ({module:?}, {package}, include_str!({path:?})),");
    }
    text.push_str("]\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap_or_default()).join("scripts.rs"), text)
}
