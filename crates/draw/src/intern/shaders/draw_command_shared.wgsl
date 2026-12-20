// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_command_shared.hh (v5.3.1). The commands themselves
// are tightly packed here (5 or 4 words), so that consecutive ones make one multi-draw; a group
// says where its two commands go instead of them being found at twice its own index.

struct DrawGroup {
    next: u32,
    start: u32,
    len: u32,
    front_facing_len: u32,
    vertex_len: i32,
    vertex_first: i32,
    // -1 for draws without an index buffer.
    base_index: i32,
    total_counter: atomic<u32>,
    front_facing_counter: atomic<u32>,
    back_facing_counter: atomic<u32>,
    command_back: u32,
    command_front: u32,
};

struct DrawPrototype {
    group_id: u32,
    res_id: u32,
    custom_id: u32,
    instance_len: u32,
};
