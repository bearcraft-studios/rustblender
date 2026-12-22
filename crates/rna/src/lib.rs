// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! RNA: every property of every kind of data, by name, with its type, limits, default, texts and
//! how to read and write it. The interface, Python, animation paths, library overrides and
//! keymaps all go through it.
//!
//! - [`BlenderRna`]: the struct types, properties and functions, and how they are defined
//!   (`define*`), finished ([`BlenderRna::finish`]) and looked up.
//! - [`PointerRna`]: some data with its type; [`Rna`]: the context it is read and written in.
//! - The definitions themselves are the crate `makesrna`.

mod access;
mod callbacks;
mod collection;
mod context;
mod data;
mod define;
mod define_funcs;
mod define_sdna;
mod define_short;
mod dna_info;
mod dna_renames;
mod finish;
mod idprop;
mod internal_types;
pub mod lib_id;
mod native;
mod path;
mod state;
mod types;

pub use access::*;
pub use callbacks::*;
pub use collection::{register as register_iterators, rna_id_type_name};
pub use context::*;
pub use data::*;
pub use define::{BLT_I18NCONTEXT_DEFAULT_BPYRNA, ICON_DOT, identifier_sanitize, validate_identifier};
pub use dna_info::{DnaInfo, FoundMember};
pub use idprop::*;
pub use internal_types::*;
pub use path::*;
pub use types::*;
