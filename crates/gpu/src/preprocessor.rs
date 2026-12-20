// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The little of the original's shader preprocessor (`gpu_shader_dependency.cc`,
//! `gpu_shader_preprocessor.cc`) that WGSL needs: `#include "file"` (each file once),
//! `#ifdef NAME`, `#ifndef NAME`, `#else` and `#endif`. Everything else a create-info varies is a
//! WGSL `const`, so the shader compiler drops the branches not taken.

use std::collections::HashSet;

/// Puts `file` and everything it includes into one source, keeping what `defines` selects.
pub fn resolve<'a>(file: &str, defines: &[&str], sources: &dyn Fn(&str) -> Option<&'a str>) -> Result<String, String> {
    let mut out = String::new();
    let mut seen = HashSet::new();
    include(file, defines, sources, &mut seen, &mut out)?;
    Ok(out)
}

fn include<'a>(
    file: &str,
    defines: &[&str],
    sources: &dyn Fn(&str) -> Option<&'a str>,
    seen: &mut HashSet<String>,
    out: &mut String,
) -> Result<(), String> {
    if !seen.insert(file.to_owned()) {
        return Ok(());
    }
    let src = sources(file).ok_or_else(|| format!("shader source {file} is not registered"))?;
    // One entry per open `#ifdef`: whether its current branch is taken, and whether the ones
    // around it are.
    let mut stack: Vec<(bool, bool)> = Vec::new();
    for (n, line) in src.lines().enumerate() {
        let active = stack.last().is_none_or(|&(here, around)| here && around);
        let t = line.trim_start();
        let Some(directive) = t.strip_prefix('#') else {
            if active {
                out.push_str(line);
                out.push('\n');
            }
            continue;
        };
        let mut words = directive.split_whitespace();
        let (word, arg) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        let error = |what: &str| format!("{file}:{}: {what}", n + 1);
        match word {
            "ifdef" => stack.push((defines.contains(&arg), active)),
            "ifndef" => stack.push((!defines.contains(&arg), active)),
            "else" => {
                let top = stack.last_mut().ok_or_else(|| error("#else without #ifdef"))?;
                top.0 = !top.0;
            }
            "endif" => {
                stack.pop().ok_or_else(|| error("#endif without #ifdef"))?;
            }
            "include" if active => include(arg.trim_matches('"'), defines, sources, seen, out)?,
            "include" => {}
            other => return Err(error(&format!("unknown directive #{other}"))),
        }
    }
    if stack.is_empty() { Ok(()) } else { Err(format!("{file}: #ifdef without #endif")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(name: &str) -> Option<&'static str> {
        match name {
            "a" => Some("#include \"b\"\n#ifdef X\nx\n#ifndef Y\nno y\n#else\ny\n#endif\n#else\nno x\n#endif\n"),
            "b" => Some("#include \"c\"\nb\n"),
            "c" => Some("#include \"b\"\nc"),
            "open" => Some("#ifdef X\n"),
            _ => None,
        }
    }

    #[test]
    fn includes_once_and_selects_branches() {
        assert_eq!(resolve("a", &[], &files).unwrap(), "c\nb\nno x\n");
        assert_eq!(resolve("a", &["X"], &files).unwrap(), "c\nb\nx\nno y\n");
        assert_eq!(resolve("a", &["X", "Y"], &files).unwrap(), "c\nb\nx\ny\n");
        assert!(resolve("open", &[], &files).is_err());
        assert!(resolve("missing", &[], &files).is_err());
    }
}
