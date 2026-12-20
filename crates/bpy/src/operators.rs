// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The names and texts of Blender's operators (`data/operators.txt`, taken from Blender 5.3.1 by
//! `tools/dump_operators.py`), for the buttons that run them.

use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Operator {
    pub name: &'static str,
    /// With `\n` for a new line.
    pub description: &'static str,
}

static ALL: LazyLock<HashMap<&'static str, Operator>> = LazyLock::new(|| {
    let line = |l: &'static str| {
        let mut parts = l.split('\t');
        let (id, name, description) = (parts.next()?, parts.next()?, parts.next()?);
        Some((id, Operator { name, description }))
    };
    include_str!("../data/operators.txt").lines().filter_map(line).collect()
});

/// An operator by its name in Python: `object.mode_set`.
#[must_use]
pub fn find(idname: &str) -> Option<Operator> {
    ALL.get(idname).copied()
}

#[cfg(test)]
mod tests {
    #[test]
    fn operators_have_names() {
        assert!(super::ALL.len() > 2000, "{}", super::ALL.len());
        assert_eq!(super::find("object.mode_set").map(|o| o.name), Some("Set Object Mode"));
        assert!(super::find("object.no_such_thing").is_none());
    }
}
