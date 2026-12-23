// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/shader_tool.cc (v5.3.1).

//! The tool's `main`: one shader source file in, its lowered text, its metadata, its create infos and its list of
//! visited files out. The original is a program run once per file by the build; here `lower_file` gives the four
//! texts and `write_outputs` writes them where the program's arguments say.

use std::fs;
use std::path::Path;

use crate::enums::Language;
use crate::metadata;
use crate::processor::{SourceProcessor, language_from_filename};
use crate::utils;

/// The files of `dir` that may be included: header files and shader files.
///
/// The original takes them in the order the folder is listed, which the file system decides; the reference builds
/// list them as NTFS does, by name without regard to case, and so do we on every system.
pub fn list_files(dir: &str) -> Vec<String> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(Path::new(dir)) else { return files };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_file()) {
            // Forward slashes on every system: the include scan looks for the name after the last one.
            let filename = format!("{}/{}", dir.trim_end_matches('/'), entry.file_name().to_string_lossy());
            // We only allow including header files or shader files.
            if filename.contains(".hh") || filename.contains(".msl") || filename.contains(".glsl") {
                files.push(filename);
            }
        }
    }
    files.sort_by_cached_key(|f| f.to_ascii_uppercase());
    files
}

/// `scan_external_symbols`: the symbols and templates of every file `file_buffer` includes, each file read once.
/// The original prints what is missing and exits; here the messages come back as the error.
pub fn scan_external_symbols(
    file_list: &[String],
    visited_files: &mut Vec<String>,
    file_buffer: &str,
    file_name: &str,
) -> Result<metadata::Source, String> {
    let language = language_from_filename(file_name);
    let processor = SourceProcessor::new(file_buffer, file_name, language, file_list);
    let mut include_data = processor.parse_include_and_symbols();

    let mut errors = String::new();
    for dep in include_data.dependencies.clone() {
        // The last file of the list whose path holds the name is taken.
        let file = file_list.iter().rfind(|filename| filename.contains(dep.as_str()));
        let Some(file) = file else {
            errors.push_str(&format!("Error: Included file not found {dep}\n"));
            continue;
        };
        if !visited_files.contains(file) {
            visited_files.push(file.clone());
            match fs::read(file) {
                Err(_) => errors.push_str(&format!("Error: Could not open file {file}\n")),
                Ok(bytes) => {
                    let buffer = utils::text_mode(&bytes);
                    let source = scan_external_symbols(file_list, visited_files, &buffer, file)?;
                    // Extend list.
                    include_data.symbol_table.extend(source.symbol_table);
                    include_data.template_definitions.extend(source.template_definitions);
                }
            }
        }
    }
    if errors.is_empty() { Ok(include_data) } else { Err(errors) }
}

/// What the tool writes for one file.
#[derive(Clone, Debug, Default)]
pub struct Lowered {
    /// The lowered source (`data_file_to`).
    pub result: String,
    /// The metadata as the C++ function the original's build compiles in (`metadata_file_to`).
    pub metadata_text: String,
    /// The create infos (`infos_file_to`); empty unless the file is an info or a `.bsl.hh` file.
    pub infos_text: String,
    /// The files read, for the build's dependency file (`dep_file_to`).
    pub visited_files: Vec<String>,
    /// The metadata itself.
    pub metadata: metadata::Source,
    /// The report of what went wrong; the original prints it and returns 1.
    pub error: Option<String>,
}

/// The original's choice of compiler for a file, by its name and folder.
pub fn language_for_file(filename: &str) -> Language {
    // The original's build names files with forward slashes on every system.
    let filename = filename.replace('\\', "/");
    let mut language = language_from_filename(&filename);
    if language == Language::GLSL {
        // All build-time GLSL files should be considered blender-GLSL.
        language = Language::BLENDER_GLSL;
    }
    if language == Language::BSL {
        // Until the new BSL compiler is fully working, use the legacy one.
        if
        /* Add non-ported files here. */
        filename.ends_with("gpu_shader_material_radial_tiling.bsl.hh")
            || filename.ends_with("gpu_shader_material_tex_voronoi.bsl.hh")
            /* Need new compiler. */
            || (!filename.contains("gpu/shaders/")
                && !filename.contains("draw/intern/shaders/")
                && !filename.contains("workbench/shaders/")
                && !filename.contains("overlay/shaders/")
                && !filename.contains("select/shaders/")
                && !filename.contains("eevee/shaders/")
                && !filename.contains("gpencil/shaders/"))
        {
            language = Language::BLENDER_GLSL;
        }
    }
    language
}

/// `main` without its files: lowers the text of `input_file_name`, with `file_list` the files it may include
/// (`list_files` of each include folder, in the order of the folders). Paths with forward slashes, as the
/// original's build gives them on every system: the choice of compiler and the metadata's name read them.
pub fn lower_source(source: &str, input_file_name: &str, file_list: &[String]) -> Lowered {
    let filename = input_file_name;
    let is_info = filename.ends_with("infos.hh") || filename.ends_with(".bsl.hh");
    let language = language_for_file(filename);

    let mut external_symbols = metadata::Source::default();
    let mut visited_files = vec![input_file_name.to_owned()];
    if language == Language::BLENDER_GLSL {
        match scan_external_symbols(file_list, &mut visited_files, source, filename) {
            Ok(symbols) => external_symbols = symbols,
            Err(errors) => return Lowered { visited_files, error: Some(errors), ..Default::default() },
        }
    }

    let processor = SourceProcessor::new(source, input_file_name, language, file_list);
    let (result, metadata, error) = processor.convert(external_symbols);

    let name = filename.rfind('/').and_then(|last_slash| filename.get(last_slash + 1..)).unwrap_or(filename);
    let metadata_function_name = format!("metadata_{name}_tmp").replace('.', "_");

    let metadata_text = metadata.serialize(&metadata_function_name);
    let infos_text = if is_info { metadata.serialize_infos() } else { String::new() };
    if !metadata.visited_files.is_empty() {
        visited_files = metadata.visited_files.clone();
    }
    Lowered { result, metadata_text, infos_text, visited_files, metadata, error: error.map(|e| e.full_report) }
}

/// Reads `input_file_name` and lowers it; `include_dirs` are the build's include folders, in its order.
pub fn lower_file(input_file_name: &str, include_dirs: &[String]) -> Result<Lowered, String> {
    lower_file_with(input_file_name, &list_include_files(include_dirs))
}

/// List of files available for include. The files of one build target share it: `lower_file_with`.
pub fn list_include_files(include_dirs: &[String]) -> Vec<String> {
    include_dirs.iter().flat_map(|dir| list_files(dir)).collect()
}

/// `lower_file` with the files its include folders hold.
pub fn lower_file_with(input_file_name: &str, file_list: &[String]) -> Result<Lowered, String> {
    let bytes = fs::read(input_file_name).map_err(|_| format!("Error: Could not open input file {input_file_name}"))?;
    Ok(lower_source(&utils::text_mode(&bytes), input_file_name, file_list))
}

/// The line of the build's dependency file: the output, then every file read, paths escaped as depfiles want.
pub fn dep_file_text(output_file_name: &str, visited_files: &[String]) -> String {
    let mut text = format!("{output_file_name} : ");
    for file in visited_files {
        text.push_str(&file.replace(' ', "\\ "));
        text.push(' ');
    }
    text.push('\n');
    text
}

/// `main`: `shader_tool <data_file_from> <data_file_to> <metadata_file_to> <infos_file_to> <dep_file_to>
/// <include_dir1> <include_dir2> ...` (`args` without the program's name). Returns the exit code; what the
/// original prints is returned beside it.
pub fn write_outputs(args: &[String]) -> (i32, String) {
    let [input_file_name, output_file_name, metadata_file_name, infos_file_name, dep_file_name, include_dirs @ ..] =
        args
    else {
        let usage = "Usage: shader_tool <data_file_from> <data_file_to> <metadata_file_to> <infos_file_to> \
                     <dep_file_to> <include_dir1> <include_dir2> ...";
        return (1, usage.to_owned());
    };
    let lowered = match lower_file(input_file_name, include_dirs) {
        Ok(lowered) => lowered,
        Err(message) => return (1, message),
    };
    // The original makes the output's folder itself rather than leave it to the build system.
    if let Some(parent_dir) = Path::new(output_file_name).parent()
        && let Err(error) = fs::create_dir_all(parent_dir)
    {
        return (1, format!("Unable to create {} : {error}", parent_dir.display()));
    }
    let dep_text = dep_file_text(output_file_name, &lowered.visited_files);
    let outputs = [
        (output_file_name, lowered.result.as_str()),
        (metadata_file_name, lowered.metadata_text.as_str()),
        (infos_file_name, lowered.infos_text.as_str()),
        (dep_file_name, dep_text.as_str()),
    ];
    for (path, text) in outputs {
        if fs::write(path, text).is_err() {
            return (1, format!("Error: Could not open output file {path}"));
        }
    }
    match lowered.error {
        Some(report) => (1, report),
        None => (0, String::new()),
    }
}
