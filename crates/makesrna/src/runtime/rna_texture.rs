// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_texture.cc (v5.3.1): the updates that write data.

//! Textures.

use crate::consts;
use dna::Tex;
use rna::{Func, Registry, RnaError};

static FUNCS: &[(&str, Func)] = &[(
    "rna_Texture_use_nodes_update",
    Func::Update(|r, p, _| {
        let tex: &mut Tex = r.dna_mut(p)?;
        let mut without_tree = false;
        if tex.use_nodes != 0 {
            tex.r#type = 0;
            without_tree = tex.nodetree.is_null();
        }
        // `rna_Texture_nodes_update`.
        let id = p.owner_id.ok_or(RnaError::NoData)?;
        r.id_tag_update(id, 0);
        r.id_tag_update(id, consts::ID_RECALC_EDITORS);
        r.add_notifier(consts::NC_TEXTURE | consts::ND_NODES, p.owner_id);
        // The nodes a texture without any gets are made by the node editor's module.
        if without_tree { Err(RnaError::NotPorted("ED_node_texture_default".into())) } else { Ok(()) }
    }),
)];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
