// SPDX-FileCopyrightText: 2022-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/shaders/draw_command_generate.bsl.hh (v5.3.1): turns the
// draw prototypes of visible resources into instances of their group, and writes each group's two
// draw commands once all its prototypes have been seen.
#include "draw_command_shared.wgsl"

fn write_indexed(at: u32, group_id: u32, instances: u32, first_instance: u32) {
    let c = at * 5u;
    command_indexed_buf[c + 0u] = u32(group_buf[group_id].vertex_len);
    command_indexed_buf[c + 1u] = instances;
    command_indexed_buf[c + 2u] = u32(group_buf[group_id].vertex_first);
    command_indexed_buf[c + 3u] = u32(group_buf[group_id].base_index);
    command_indexed_buf[c + 4u] = first_instance;
}

fn write_array(at: u32, group_id: u32, instances: u32, first_instance: u32) {
    let c = at * 4u;
    command_array_buf[c + 0u] = u32(group_buf[group_id].vertex_len);
    command_array_buf[c + 1u] = instances;
    command_array_buf[c + 2u] = u32(group_buf[group_id].vertex_first);
    command_array_buf[c + 3u] = first_instance;
}

fn write_draw_call(group_id: u32) {
    let start = group_buf[group_id].start;
    let len = group_buf[group_id].len;
    let front_len = group_buf[group_id].front_facing_len;
    let back = atomicLoad(&group_buf[group_id].back_facing_counter);
    let front = atomicLoad(&group_buf[group_id].front_facing_counter);
    let back_start = start * u32(push.view_len);
    let front_start = (start + (len - front_len)) * u32(push.view_len);
    if (group_buf[group_id].base_index != -1) {
        write_indexed(group_buf[group_id].command_back, group_id, back, back_start);
        write_indexed(group_buf[group_id].command_front, group_id, front, front_start);
    } else {
        write_array(group_buf[group_id].command_back, group_id, back, back_start);
        write_array(group_buf[group_id].command_front, group_id, front, front_start);
    }
    // Ready for the next time these commands are generated.
    atomicStore(&group_buf[group_id].front_facing_counter, 0u);
    atomicStore(&group_buf[group_id].back_facing_counter, 0u);
    atomicStore(&group_buf[group_id].total_counter, 0u);
}

fn count_prototype(group_id: u32, instance_len: u32) {
    let before = atomicAdd(&group_buf[group_id].total_counter, instance_len);
    if (before + instance_len == group_buf[group_id].len) {
        write_draw_call(group_id);
    }
}

@compute @workgroup_size(64)
fn command_gen(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let proto_id = i32(global_id.x);
    if (proto_id >= push.prototype_len) {
        return;
    }
    let proto = prototype_buf[proto_id];
    let group_id = proto.group_id;
    let is_inverted = (proto.res_id & 0x80000000u) != 0u;
    let resource_id = proto.res_id & 0x7FFFFFFFu;
    let words = u32(push.visibility_word_per_draw);

    // Visibility test result.
    var visible_instance_len = 0u;
    if (words > 0u) {
        for (var i = 0u; i < words; i++) {
            visible_instance_len += countOneBits(visibility_buf[resource_id * words + i]);
        }
    } else if ((visibility_buf[resource_id / 32u] & (1u << (resource_id % 32u))) != 0u) {
        visible_instance_len = proto.instance_len;
    }
    if (visible_instance_len == 0u) {
        // Skipped, but the draw command has to be written when this is the last of its group.
        count_prototype(group_id, proto.instance_len);
        return;
    }

    let len = group_buf[group_id].len;
    let back_facing_len = (len - group_buf[group_id].front_facing_len) * u32(push.view_len);
    var dst_index = group_buf[group_id].start * u32(push.view_len);
    if (is_inverted) {
        dst_index += atomicAdd(&group_buf[group_id].back_facing_counter, visible_instance_len);
    } else {
        dst_index += back_facing_len + atomicAdd(&group_buf[group_id].front_facing_counter, visible_instance_len);
    }
    count_prototype(group_id, proto.instance_len);

    // The resource index of every visible instance.
    if (words > 0u) {
        for (var i = 0u; i < words; i++) {
            var word = visibility_buf[resource_id * words + i];
            var view_index = i * 32u;
            while (word != 0u) {
                if ((word & 1u) != 0u) {
                    let value = view_index | (resource_id << u32(push.view_shift));
                    if (push.use_custom_ids != 0) {
                        resource_id_buf[dst_index * 2u] = value;
                        resource_id_buf[dst_index * 2u + 1u] = proto.custom_id;
                    } else {
                        resource_id_buf[dst_index] = value;
                    }
                    dst_index++;
                }
                view_index++;
                word >>= 1u;
            }
        }
    } else {
        for (var i = dst_index; i < dst_index + visible_instance_len; i++) {
            if (push.use_custom_ids != 0) {
                resource_id_buf[i * 2u] = resource_id;
                resource_id_buf[i * 2u + 1u] = proto.custom_id;
            } else {
                resource_id_buf[i] = resource_id;
            }
        }
    }
}
