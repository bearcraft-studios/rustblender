// SPDX-FileCopyrightText: 2009 by Janne Karhu. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_boid.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_boidrule_type_items: &[EnumPropertyItem] = &[
    item(eBoidRuleType_Goal, "GOAL", 0, "Goal", "Go to assigned object or loudest assigned signal source"),
    item(eBoidRuleType_Avoid, "AVOID", 0, "Avoid", "Get away from assigned object or loudest assigned signal source"),
    item(eBoidRuleType_AvoidCollision, "AVOID_COLLISION", 0, "Avoid Collision", "Maneuver to avoid collisions with other boids and deflector objects in near future"),
    item(eBoidRuleType_Separate, "SEPARATE", 0, "Separate", "Keep from going through other boids"),
    item(eBoidRuleType_Flock, "FLOCK", 0, "Flock", "Move to center of neighbors and match their velocity"),
    item(eBoidRuleType_FollowLeader, "FOLLOW_LEADER", 0, "Follow Leader", "Follow a boid or assigned object"),
    item(eBoidRuleType_AverageSpeed, "AVERAGE_SPEED", 0, "Average Speed", "Maintain speed, flight level or wander"),
    item(eBoidRuleType_Fight, "FIGHT", 0, "Fight", "Go to closest enemy and attack when in range"),
];

pub(crate) static boidruleset_type_items: &[EnumPropertyItem] = &[
    item(eBoidRulesetType_Fuzzy, "FUZZY", 0, "Fuzzy", "Rules are gone through top to bottom (only the first rule which effect is above fuzziness threshold is evaluated)"),
    item(eBoidRulesetType_Random, "RANDOM", 0, "Random", "A random rule is selected for each boid"),
    item(eBoidRulesetType_Average, "AVERAGE", 0, "Average", "All rules are averaged"),
];

fn rna_def_boidrule_goal(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidRuleGoal", Some("BoidRule"));
    brna.def_struct_ui_text(srna, "Goal", "");
    brna.def_struct_sdna(srna, "BoidRuleGoalAvoid");
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ob"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Object", "Goal object");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset_deps"));
    prop = brna.def_property(srna, "use_predict", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BRULE_GOAL_AVOID_PREDICT as i64);
    brna.def_property_ui_text(prop, "Predict", "Predict target movement");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

fn rna_def_boidrule_avoid(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidRuleAvoid", Some("BoidRule"));
    brna.def_struct_ui_text(srna, "Avoid", "");
    brna.def_struct_sdna(srna, "BoidRuleGoalAvoid");
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ob"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Object", "Object to avoid");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset_deps"));
    prop = brna.def_property(srna, "use_predict", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BRULE_GOAL_AVOID_PREDICT as i64);
    brna.def_property_ui_text(prop, "Predict", "Predict target movement");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "fear_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Fear Factor", "Avoid object if danger from it is above this threshold");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

fn rna_def_boidrule_avoid_collision(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidRuleAvoidCollision", Some("BoidRule"));
    brna.def_struct_ui_text(srna, "Avoid Collision", "");
    prop = brna.def_property(srna, "use_avoid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BRULE_ACOLL_WITH_BOIDS as i64);
    brna.def_property_ui_text(prop, "Boids", "Avoid collision with other boids");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "use_avoid_collision", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BRULE_ACOLL_WITH_DEFLECTORS as i64);
    brna.def_property_ui_text(prop, "Deflectors", "Avoid collision with deflector objects");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "look_ahead", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Look Ahead", "Time to look ahead in seconds");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

fn rna_def_boidrule_follow_leader(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidRuleFollowLeader", Some("BoidRule"));
    brna.def_struct_ui_text(srna, "Follow Leader", "");
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ob"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Object", "Follow this object instead of a boid");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset_deps"));
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Distance", "Distance behind leader to follow");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "queue_count", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("queue_size"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Queue Size", "How many boids in a line");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "use_line", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BRULE_LEADER_IN_LINE as i64);
    brna.def_property_ui_text(prop, "Line", "Follow leader in a line");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

fn rna_def_boidrule_average_speed(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidRuleAverageSpeed", Some("BoidRule"));
    brna.def_struct_ui_text(srna, "Average Speed", "");
    prop = brna.def_property(srna, "wander", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Wander", "How fast velocity's direction is randomized");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "level", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Level", "How much velocity's z-component is kept constant");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "speed", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Speed", "Percentage of maximum speed");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

fn rna_def_boidrule_fight(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidRuleFight", Some("BoidRule"));
    brna.def_struct_ui_text(srna, "Fight", "");
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Fight Distance", "Attack boids at max this distance");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "flee_distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Flee Distance", "Flee to this distance");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

fn rna_def_boidrule(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidRule", None);
    brna.def_struct_ui_text(srna, "Boid Rule", "");
    brna.def_struct_refine_func(srna, Some("rna_BoidRule_refine"));
    brna.def_struct_path_func(srna, Some("rna_BoidRule_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Boid rule name");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_boidrule_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    prop = brna.def_property(srna, "use_in_air", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BOIDRULE_IN_AIR as i64);
    brna.def_property_ui_text(prop, "In Air", "Use rule when boid is flying");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "use_on_land", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BOIDRULE_ON_LAND as i64);
    brna.def_property_ui_text(prop, "On Land", "Use rule when boid is on land");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    rna_def_boidrule_goal(brna);
    rna_def_boidrule_avoid(brna);
    rna_def_boidrule_avoid_collision(brna);
    rna_def_boidrule_follow_leader(brna);
    rna_def_boidrule_average_speed(brna);
    rna_def_boidrule_fight(brna);
}

fn rna_def_boidstate(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidState", None);
    brna.def_struct_ui_text(srna, "Boid State", "Boid state for boid physics");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Boid state name");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "ruleset_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, boidruleset_type_items);
    brna.def_property_ui_text(prop, "Rule Evaluation", "How the rules in the list are evaluated");
    prop = brna.def_property(srna, "rules", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoidRule");
    brna.def_property_ui_text(prop, "Boid Rules", "");
    prop = brna.def_property(srna, "active_boid_rule", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BoidRule");
    brna.def_property_pointer_funcs(prop, Some("rna_BoidState_active_boid_rule_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active Boid Rule", "");
    prop = brna.def_property(srna, "active_boid_rule_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_BoidState_active_boid_rule_index_get"), Some("rna_BoidState_active_boid_rule_index_set"), Some("rna_BoidState_active_boid_rule_index_range"));
    brna.def_property_ui_text(prop, "Active Boid Rule Index", "");
    prop = brna.def_property(srna, "rule_fuzzy", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rule_fuzziness"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Rule Fuzziness", "");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "volume", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Volume", "");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "falloff", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Falloff", "");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

fn rna_def_boid_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoidSettings", None);
    brna.def_struct_path_func(srna, Some("rna_BoidSettings_path"));
    brna.def_struct_ui_text(srna, "Boid Settings", "Settings for boid physics");
    prop = brna.def_property(srna, "land_smooth", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("landing_smoothness"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Landing Smoothness", "How smoothly the boids land");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "bank", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("banking"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_text(prop, "Banking", "Amount of rotation around velocity vector on turns");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "pitch", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("pitch"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_text(prop, "Pitch", "Amount of rotation around side vector");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "height", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_text(prop, "Height", "Boid height relative to particle size");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "states", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoidState");
    brna.def_property_ui_text(prop, "Boid States", "");
    prop = brna.def_property(srna, "active_boid_state", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BoidRule");
    brna.def_property_pointer_funcs(prop, Some("rna_BoidSettings_active_boid_state_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active Boid Rule", "");
    prop = brna.def_property(srna, "active_boid_state_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_BoidSettings_active_boid_state_index_get"), Some("rna_BoidSettings_active_boid_state_index_set"), Some("rna_BoidSettings_active_boid_state_index_range"));
    brna.def_property_ui_text(prop, "Active Boid State Index", "");
    prop = brna.def_property(srna, "health", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Health", "Initial boid health when born");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Strength", "Maximum caused damage on attack per second");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "aggression", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Aggression", "Boid will fight this times stronger enemy");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "accuracy", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Accuracy", "Accuracy of attack");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "range", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Range", "Maximum distance from which a boid can attack");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "air_speed_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("air_min_speed"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Min Air Speed", "Minimum speed in air (relative to maximum speed)");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "air_speed_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("air_max_speed"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Max Air Speed", "Maximum speed in air");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "air_acc_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("air_max_acc"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Max Air Acceleration", "Maximum acceleration in air (relative to maximum speed)");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "air_ave_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("air_max_ave"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Max Air Angular Velocity", "Maximum angular velocity in air (relative to 180 degrees)");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "air_personal_space", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Air Personal Space", "Radius of boids personal space in air (% of particle size)");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "land_jump_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Jump Speed", "Maximum speed for jumping");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "land_speed_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("land_max_speed"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Max Land Speed", "Maximum speed on land");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "land_acc_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("land_max_acc"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Max Land Acceleration", "Maximum acceleration on land (relative to maximum speed)");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "land_ave_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("land_max_ave"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Max Land Angular Velocity", "Maximum angular velocity on land (relative to 180 degrees)");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "land_personal_space", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Land Personal Space", "Radius of boids personal space on land (% of particle size)");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "land_stick_force", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Land Stick Force", "How strong a force must be to start effecting a boid on land");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "use_flight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BOID_ALLOW_FLIGHT as i64);
    brna.def_property_ui_text(prop, "Allow Flight", "Allow boids to move in air");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "use_land", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BOID_ALLOW_LAND as i64);
    brna.def_property_ui_text(prop, "Allow Land", "Allow boids to move on land");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
    prop = brna.def_property(srna, "use_climb", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), BOID_ALLOW_CLIMB as i64);
    brna.def_property_ui_text(prop, "Allow Climbing", "Allow boids to climb goal objects");
    brna.def_property_update(prop, 0, Some("rna_Boids_reset"));
}

pub fn def_boid(brna: &mut BlenderRna) {
    rna_def_boidrule(brna);
    rna_def_boidstate(brna);
    rna_def_boid_settings(brna);
}
