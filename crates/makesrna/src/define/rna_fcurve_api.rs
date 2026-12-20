// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_fcurve_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static channel_bake_remove_options: &[EnumPropertyItem] = &[
    item(animrig::BakeCurveRemove::NONE, "NONE", 0, "None", "Keep all keys"),
    item(animrig::BakeCurveRemove::IN_RANGE, "IN_RANGE", 0, "In Range", "Remove all keys within the defined range"),
    item(animrig::BakeCurveRemove::OUT_RANGE, "OUT_RANGE", 0, "Outside Range", "Remove all keys outside the defined range"),
    item(animrig::BakeCurveRemove::ALL, "ALL", 0, "All", "Remove all existing keys"),
];

pub fn api_fcurves(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "convert_to_samples", Some("rna_FCurve_convert_to_samples"));
    brna.def_function_ui_description(func, "Convert current FCurve from keyframes to sample points, if necessary");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "start", 0, MINAFRAME, MAXFRAME, "Start Frame", "", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "end", 0, MINAFRAME, MAXFRAME, "End Frame", "", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "convert_to_keyframes", Some("rna_FCurve_convert_to_keyframes"));
    brna.def_function_ui_description(func, "Convert current FCurve from sample points to keyframes (linear interpolation), if necessary");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "start", 0, MINAFRAME, MAXFRAME, "Start Frame", "", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "end", 0, MINAFRAME, MAXFRAME, "End Frame", "", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "bake", Some("rna_FCurve_bake"));
    brna.def_function_ui_description(func, "Place keys at even intervals on the existing curve.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "start", 0, MINAFRAME, MAXFRAME, "Start Frame", "Frame at which to start baking", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "end", 0, MINAFRAME, MAXFRAME, "End Frame", "Frame at which to end baking (inclusive)", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "step", 1.0, 0.01, f32::MAX, "Step", "At which interval to add keys", 1.0, 16.0);
    brna.def_enum(func, "remove", channel_bake_remove_options, animrig::BakeCurveRemove::IN_RANGE, "Remove Options", "Choose which keys should be automatically removed by the bake");
}

pub fn api_drivers(brna: &mut BlenderRna, _: StructId) {
}
