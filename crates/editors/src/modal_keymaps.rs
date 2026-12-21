// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the `modal_items` arrays of the operators' `*_modal_keymap` functions (v5.3.1).
// The tables were written out from those arrays by a script that reads them from Blender's source.

//! The enum lists of the default configuration's modal key maps: the numbers and identifiers an
//! operator gives the items of its modal key map (`WM_modalkeymap_ensure`'s `items`).
//!
//! [`modal_items`] finds a map's list by its name; `rna_KeyMap_item_new_modal` looks an item's
//! identifier up in it.

use windowmanager::keymap::ModalItem;

const fn item(value: i32, identifier: &'static str, name: &'static str) -> ModalItem {
    ModalItem { value, identifier, name }
}

/// `modal_items` of "Bevel Modal Map", ported from `source/blender/editors/mesh/editmesh_bevel.cc`.
const BEVEL_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(3, "VALUE_OFFSET", "Change Offset"),
    item(4, "VALUE_PROFILE", "Change Profile"),
    item(5, "VALUE_SEGMENTS", "Change Segments"),
    item(6, "SEGMENTS_UP", "Increase Segments"),
    item(7, "SEGMENTS_DOWN", "Decrease Segments"),
    item(8, "OFFSET_MODE_CHANGE", "Change Offset Mode"),
    item(9, "CLAMP_OVERLAP_TOGGLE", "Toggle Clamp Overlap"),
    item(10, "AFFECT_CHANGE", "Change Affect Type"),
    item(11, "HARDEN_NORMALS_TOGGLE", "Toggle Harden Normals"),
    item(12, "MARK_SEAM_TOGGLE", "Toggle Mark Seam"),
    item(13, "MARK_SHARP_TOGGLE", "Toggle Mark Sharp"),
    item(14, "OUTER_MITER_CHANGE", "Change Outer Miter"),
    item(15, "INNER_MITER_CHANGE", "Change Inner Miter"),
    item(16, "PROFILE_TYPE_CHANGE", "Cycle through profile types"),
    item(17, "VERTEX_MESH_CHANGE", "Change Intersection Method"),
    item(18, "SNAP_ON", "Snap"),
    item(19, "SNAP_OFF", "Snap (OFF)"),
    item(20, "PRECISION_ON", "Precision"),
    item(21, "PRECISION_OFF", "Precision (OFF)"),
];

/// `modal_items` of "Curve Pen Modal Map", ported from `source/blender/editors/curve/editcurve_pen.cc`.
const CURVE_PEN_MODAL_MAP: &[ModalItem] = &[
    item(1, "FREE_ALIGN_TOGGLE", "Free-Align Toggle"),
    item(2, "MOVE_ADJACENT", "Move Adjacent Handle"),
    item(3, "MOVE_ENTIRE", "Move Entire Point"),
    item(4, "LINK_HANDLES", "Link Handles"),
    item(5, "LOCK_ANGLE", "Lock Angle"),
];

/// `modal_items` of "Custom Normals Modal Map", ported from `source/blender/editors/mesh/editmesh_tools.cc`.
const CUSTOM_NORMALS_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(101, "RESET", "Reset"),
    item(102, "INVERT", "Invert"),
    item(103, "SPHERIZE", "Spherize"),
    item(104, "ALIGN", "Align"),
    item(110, "USE_MOUSE", "Use Mouse"),
    item(111, "USE_PIVOT", "Use Pivot"),
    item(112, "USE_OBJECT", "Use Object"),
    item(113, "SET_USE_3DCURSOR", "Set and Use 3D Cursor"),
    item(114, "SET_USE_SELECTED", "Select and Use Mesh Item"),
];

/// `modal_items_point` of "Eyedropper ColorRamp PointSampling Map", ported from `source/blender/editors/interface/eyedroppers/interface_eyedropper.cc`.
const EYEDROPPER_COLORRAMP_POINTSAMPLING_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "SAMPLE_SAMPLE", "Sample a Point"),
    item(3, "SAMPLE_CONFIRM", "Confirm Sampling"),
    item(4, "SAMPLE_RESET", "Reset Sampling"),
];

/// `modal_items` of "Eyedropper Modal Map", ported from `source/blender/editors/interface/eyedroppers/interface_eyedropper.cc`.
const EYEDROPPER_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "SAMPLE_CONFIRM", "Confirm Sampling"),
    item(3, "SAMPLE_BEGIN", "Start Sampling"),
    item(4, "SAMPLE_RESET", "Reset Sampling"),
];

/// `modal_items` of "Fill Tool Modal Map", ported from `source/blender/editors/sculpt_paint/grease_pencil/draw_ops.cc`.
const FILL_TOOL_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(3, "EXTENSION_MODE_TOGGLE", "Toggle Extension Mode"),
    item(4, "EXTENSION_LENGTHEN", "Lengthen Extensions"),
    item(5, "EXTENSION_SHORTEN", "Shorten Extensions"),
    item(6, "EXTENSION_DRAG", "Drag Extensions"),
    item(7, "EXTENSION_COLLIDE", "Collide Extensions"),
    item(8, "INVERT", "Invert"),
    item(9, "PRECISION", "Precision"),
];

/// `modal_items` of "Generic Gizmo Tweak Modal Map", ported from `source/blender/windowmanager/gizmo/intern/wm_gizmo_group.cc`.
const GENERIC_GIZMO_TWEAK_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(3, "PRECISION_ON", "Enable Precision"),
    item(4, "PRECISION_OFF", "Disable Precision"),
    item(5, "SNAP_ON", "Enable Snap"),
    item(6, "SNAP_OFF", "Disable Snap"),
];

/// `modal_items` of "Gesture Box", ported from `source/blender/windowmanager/intern/wm_operators.cc`.
const GESTURE_BOX: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(3, "SELECT", "Select"),
    item(4, "DESELECT", "Deselect"),
    item(8, "BEGIN", "Begin"),
    item(12, "MOVE", "Move"),
];

/// `modal_items` of "Gesture Lasso", ported from `source/blender/windowmanager/intern/wm_operators.cc`.
const GESTURE_LASSO: &[ModalItem] = &[item(12, "MOVE", "Move")];

/// `modal_items` of "Gesture Polyline", ported from `source/blender/windowmanager/intern/wm_operators.cc`.
const GESTURE_POLYLINE: &[ModalItem] = &[
    item(2, "CONFIRM", "Confirm"),
    item(1, "CANCEL", "Cancel"),
    item(3, "SELECT", "Select"),
    item(12, "MOVE", "Move"),
];

/// `modal_items` of "Gesture Straight Line", ported from `source/blender/windowmanager/intern/wm_operators.cc`.
const GESTURE_STRAIGHT_LINE: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(3, "SELECT", "Select"),
    item(8, "BEGIN", "Begin"),
    item(12, "MOVE", "Move"),
    item(13, "SNAP", "Snap"),
    item(14, "FLIP", "Flip"),
];

/// `modal_items` of "Gesture Zoom Border", ported from `source/blender/windowmanager/intern/wm_operators.cc`.
const GESTURE_ZOOM_BORDER: &[ModalItem] =
    &[item(1, "CANCEL", "Cancel"), item(9, "IN", "In"), item(10, "OUT", "Out"), item(8, "BEGIN", "Begin")];

/// `modal_items` of "Interpolate Tool Modal Map", ported from `source/blender/editors/sculpt_paint/grease_pencil/interpolate.cc`.
const INTERPOLATE_TOOL_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(3, "INCREASE", "Increase"),
    item(4, "DECREASE", "Decrease"),
];

/// `modal_items` of "Knife Tool Modal Map", ported from `source/blender/editors/mesh/editmesh_knife.cc`.
const KNIFE_TOOL_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(3, "UNDO", "Undo"),
    item(4, "SNAP_MIDPOINTS_ON", "Snap to Midpoints On"),
    item(5, "SNAP_MIDPOINTS_OFF", "Snap to Midpoints Off"),
    item(7, "IGNORE_SNAP_ON", "Ignore Snapping On"),
    item(8, "IGNORE_SNAP_OFF", "Ignore Snapping Off"),
    item(10, "ANGLE_SNAP_TOGGLE", "Toggle Angle Snapping"),
    item(11, "CYCLE_ANGLE_SNAP_EDGE", "Cycle Angle Snapping Relative Edge"),
    item(12, "CUT_THROUGH_TOGGLE", "Toggle Cut Through"),
    item(13, "SHOW_DISTANCE_ANGLE_TOGGLE", "Toggle Distance and Angle Measurements"),
    item(14, "DEPTH_TEST_TOGGLE", "Toggle Depth Testing"),
    item(6, "NEW_CUT", "End Current Cut"),
    item(9, "ADD_CUT", "Add Cut"),
    item(19, "ADD_CUT_CLOSED", "Add Cut Closed"),
    item(15, "PANNING", "Panning"),
    item(16, "X_AXIS", "X Axis Locking"),
    item(17, "Y_AXIS", "Y Axis Locking"),
    item(18, "Z_AXIS", "Z Axis Locking"),
];

/// `modal_items` of "Mesh Filter Modal Map", ported from `source/blender/editors/sculpt_paint/mesh/sculpt_filter_mesh.cc`.
const MESH_FILTER_MODAL_MAP: &[ModalItem] = &[item(1, "CANCEL", "Cancel"), item(2, "CONFIRM", "Confirm")];

/// `modal_items` of "Node Link Modal Map", ported from `source/blender/editors/space_node/node_relationships.cc`.
const NODE_LINK_MODAL_MAP: &[ModalItem] = &[
    item(0, "BEGIN", "Drag Node-link"),
    item(3, "CONFIRM", "Confirm Link"),
    item(1, "CANCEL", "Cancel"),
    item(2, "SWAP", "Swap Links"),
];

/// `modal_items` of "Node Resize Modal Map", ported from `source/blender/editors/space_node/node_edit.cc`.
const NODE_RESIZE_MODAL_MAP: &[ModalItem] = &[
    item(0, "BEGIN", "Resize Node"),
    item(1, "CANCEL", "Cancel"),
    item(2, "SNAP_INVERT_ON", "Snap Invert"),
    item(3, "SNAP_INVERT_OFF", "Snap Invert"),
];

/// `modal_items` of "Paint Stroke Modal", ported from `source/blender/editors/sculpt_paint/paint_ops.cc`.
const PAINT_STROKE_MODAL: &[ModalItem] = &[item(1, "CANCEL", "Cancel")];

/// `modal_items` of "Pen Tool Modal Map", ported from `source/blender/editors/curves/intern/curves_pen.cc`.
const PEN_TOOL_MODAL_MAP: &[ModalItem] = &[
    item(0, "MOVE_HANDLE", "Move Current Handle"),
    item(1, "MOVE_ENTIRE", "Move Entire Point"),
    item(2, "SNAP_ANGLE", "Snap Angle"),
];

/// `modal_items` of "Primitive Tool Modal Map", ported from `source/blender/editors/grease_pencil/intern/grease_pencil_primitive.cc`.
const PRIMITIVE_TOOL_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(4, "PANNING", "Panning"),
    item(3, "EXTRUDE", "Extrude"),
    item(5, "GRAB", "Grab"),
    item(6, "ROTATE", "Rotate"),
    item(7, "SCALE", "Scale"),
    item(8, "INCREASE_SUBDIVISION", "Increase Subdivision"),
    item(9, "DECREASE_SUBDIVISION", "Decrease Subdivision"),
    item(10, "CHANGE_RADIUS", "Change Radius"),
    item(11, "CHANGE_OPACITY", "Change Opacity"),
];

/// `modal_items` of "Sculpt Expand Modal", ported from `source/blender/editors/sculpt_paint/mesh/sculpt_expand.cc`.
const SCULPT_EXPAND_MODAL: &[ModalItem] = &[
    item(1, "CONFIRM", "Confirm"),
    item(2, "CANCEL", "Cancel"),
    item(3, "INVERT", "Invert"),
    item(4, "PRESERVE", "Toggle Preserve State"),
    item(5, "GRADIENT", "Toggle Gradient"),
    item(7, "RECURSION_STEP_GEODESIC", "Geodesic recursion step"),
    item(8, "RECURSION_STEP_TOPOLOGY", "Topology recursion Step"),
    item(9, "MOVE_TOGGLE", "Move Origin"),
    item(10, "FALLOFF_GEODESICS", "Geodesic Falloff"),
    item(11, "FALLOFF_TOPOLOGY", "Topology Falloff"),
    item(12, "FALLOFF_TOPOLOGY_DIAGONALS", "Diagonals Falloff"),
    item(13, "FALLOFF_SPHERICAL", "Spherical Falloff"),
    item(14, "SNAP_TOGGLE", "Snap expand to Face Sets"),
    item(15, "LOOP_COUNT_INCREASE", "Loop Count Increase"),
    item(16, "LOOP_COUNT_DECREASE", "Loop Count Decrease"),
    item(17, "BRUSH_GRADIENT_TOGGLE", "Toggle Brush Gradient"),
    item(18, "TEXTURE_DISTORTION_INCREASE", "Texture Distortion Increase"),
    item(19, "TEXTURE_DISTORTION_DECREASE", "Texture Distortion Decrease"),
];

/// `modal_items` of "Slip Modal", ported from `source/blender/editors/space_sequencer/sequencer_edit.cc`.
const SLIP_MODAL: &[ModalItem] = &[
    item(2, "CONFIRM", "Confirm"),
    item(1, "CANCEL", "Cancel"),
    item(3, "PRECISION_ENABLE", "Precision Enable"),
    item(4, "PRECISION_DISABLE", "Precision Disable"),
    item(5, "CLAMP_TOGGLE", "Clamp Toggle"),
];

/// `modal_items` of "Standard Modal Map", ported from `source/blender/editors/screen/screen_ops.cc`.
const STANDARD_MODAL_MAP: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "APPLY", "Apply"),
    item(3, "SNAP", "Snap On"),
    item(4, "SNAP_OFF", "Snap Off"),
];

/// `modal_items` of "Transform Axis Target Modal Map", ported from `source/blender/editors/object/object_transform.cc`.
const TRANSFORM_AXIS_TARGET_MODAL_MAP: &[ModalItem] = &[
    item(1, "CONFIRM", "Confirm"),
    item(2, "CANCEL", "Cancel"),
    item(3, "TRANSLATE_ENABLE", "Translate On"),
    item(4, "TRANSLATE_DISABLE", "Translate Off"),
];

/// `modal_items` of "Transform Modal Map", ported from `source/blender/editors/transform/transform.cc`.
const TRANSFORM_MODAL_MAP: &[ModalItem] = &[
    item(2, "CONFIRM", "Confirm"),
    item(1, "CANCEL", "Cancel"),
    item(9, "AXIS_X", "X Axis"),
    item(10, "AXIS_Y", "Y Axis"),
    item(11, "AXIS_Z", "Z Axis"),
    item(12, "PLANE_X", "X Plane"),
    item(13, "PLANE_Y", "Y Plane"),
    item(14, "PLANE_Z", "Z Plane"),
    item(15, "CONS_OFF", "Clear Constraints"),
    item(34, "EDIT_SNAP_SOURCE_ON", "Set Snap Base"),
    item(35, "EDIT_SNAP_SOURCE_OFF", "Set Snap Base (Off)"),
    item(6, "SNAP_INV_ON", "Snap Invert"),
    item(7, "SNAP_INV_OFF", "Snap Invert (Off)"),
    item(8, "SNAP_TOGGLE", "Snap Toggle"),
    item(16, "ADD_SNAP", "Add Snap Point"),
    item(17, "REMOVE_SNAP", "Remove Last Snap Point"),
    item(18, "INCREMENT_UP", "Numinput Increment Up"),
    item(19, "INCREMENT_DOWN", "Numinput Increment Down"),
    item(20, "PROPORTIONAL_SIZE_UP", "Increase Proportional Influence"),
    item(21, "PROPORTIONAL_SIZE_DOWN", "Decrease Proportional Influence"),
    item(26, "PROPORTIONAL_SIZE", "Adjust Proportional Influence"),
    item(22, "AUTOIK_CHAIN_LEN_UP", "Increase Max AutoIK Chain Length"),
    item(23, "AUTOIK_CHAIN_LEN_DOWN", "Decrease Max AutoIK Chain Length"),
    item(27, "INSERTOFS_TOGGLE_DIR", "Toggle Direction for Node Auto-Offset"),
    item(24, "NODE_ATTACH_ON", "Node Attachment"),
    item(25, "NODE_ATTACH_OFF", "Node Attachment (Off)"),
    item(3, "TRANSLATE", "Move"),
    item(31, "VERT_EDGE_SLIDE", "Vert/Edge Slide"),
    item(4, "ROTATE", "Rotate"),
    item(32, "TRACKBALL", "Trackball"),
    item(5, "RESIZE", "Resize"),
    item(33, "ROTATE_NORMALS", "Rotate Normals"),
    item(28, "AUTOCONSTRAIN", "Automatic Constraint"),
    item(29, "AUTOCONSTRAINPLANE", "Automatic Constraint Plane"),
    item(30, "PRECISION", "Precision Mode"),
    item(36, "PASSTHROUGH_NAVIGATE", "Navigate"),
    item(37, "NODE_FRAME", "Attach/Detach Frame"),
    item(38, "STRIP_CLAMP_TOGGLE", "Clamp Strips"),
    item(39, "STRIP_OVERLAP_SHUFFLE", "Shuffle"),
    item(40, "STRIP_OVERLAP_RIPPLE", "Ripple"),
    item(41, "STRIP_OVERLAP_OVERWRITE", "Overwrite"),
    item(42, "STRIP_RIPPLE_INSERT", "Ripple Insert"),
];

/// `modal_items` of "View3D Dolly Modal", ported from `source/blender/editors/space_view3d/view3d_navigate_view_dolly.cc`.
const VIEW3D_DOLLY_MODAL: &[ModalItem] = &[
    item(0, "CANCEL", "Cancel"),
    item(1, "CONFIRM", "Confirm"),
    item(6, "SWITCH_TO_ROTATE", "Switch to Rotate"),
    item(5, "SWITCH_TO_MOVE", "Switch to Move"),
];

/// `modal_items` of "View3D Fly Modal", ported from `source/blender/editors/space_view3d/view3d_navigate_fly.cc`.
const VIEW3D_FLY_MODAL: &[ModalItem] = &[
    item(2, "CONFIRM", "Confirm"),
    item(1, "CANCEL", "Cancel"),
    item(7, "FORWARD", "Forward"),
    item(8, "BACKWARD", "Backward"),
    item(9, "LEFT", "Left"),
    item(10, "RIGHT", "Right"),
    item(11, "UP", "Up"),
    item(12, "DOWN", "Down"),
    item(5, "PAN_ENABLE", "Pan"),
    item(6, "PAN_DISABLE", "Pan (Off)"),
    item(3, "ACCELERATE", "Accelerate"),
    item(4, "DECELERATE", "Decelerate"),
    item(13, "AXIS_LOCK_X", "X Axis Correction"),
    item(14, "AXIS_LOCK_Z", "Z Axis Correction"),
    item(15, "PRECISION_ENABLE", "Precision"),
    item(16, "PRECISION_DISABLE", "Precision (Off)"),
    item(17, "FREELOOK_ENABLE", "Rotation"),
    item(18, "FREELOOK_DISABLE", "Rotation (Off)"),
];

/// `modal_items` of "View3D Gesture Circle", ported from `source/blender/windowmanager/intern/wm_operators.cc`.
const VIEW3D_GESTURE_CIRCLE: &[ModalItem] = &[
    item(1, "CANCEL", "Cancel"),
    item(2, "CONFIRM", "Confirm"),
    item(6, "ADD", "Add"),
    item(7, "SUBTRACT", "Subtract"),
    item(11, "SIZE", "Size"),
    item(3, "SELECT", "Select"),
    item(4, "DESELECT", "Deselect"),
    item(5, "NOP", "No Operation"),
];

/// `modal_items` of "View3D Move Modal", ported from `source/blender/editors/space_view3d/view3d_navigate_view_move.cc`.
const VIEW3D_MOVE_MODAL: &[ModalItem] = &[
    item(0, "CANCEL", "Cancel"),
    item(1, "CONFIRM", "Confirm"),
    item(4, "SWITCH_TO_ZOOM", "Switch to Zoom"),
    item(6, "SWITCH_TO_ROTATE", "Switch to Rotate"),
];

/// `modal_items` of "View3D Placement Modal", ported from `source/blender/editors/space_view3d/view3d_placement.cc`.
const VIEW3D_PLACEMENT_MODAL: &[ModalItem] = &[
    item(0, "SNAP_ON", "Snap On"),
    item(1, "SNAP_OFF", "Snap Off"),
    item(2, "FIXED_ASPECT_ON", "Fixed Aspect On"),
    item(3, "FIXED_ASPECT_OFF", "Fixed Aspect Off"),
    item(4, "PIVOT_CENTER_ON", "Center Pivot On"),
    item(5, "PIVOT_CENTER_OFF", "Center Pivot Off"),
];

/// `modal_items` of "View3D Rotate Modal", ported from `source/blender/editors/space_view3d/view3d_navigate_view_rotate.cc`.
const VIEW3D_ROTATE_MODAL: &[ModalItem] = &[
    item(0, "CANCEL", "Cancel"),
    item(1, "CONFIRM", "Confirm"),
    item(2, "AXIS_SNAP_ENABLE", "Axis Snap"),
    item(3, "AXIS_SNAP_DISABLE", "Axis Snap (Off)"),
    item(4, "SWITCH_TO_ZOOM", "Switch to Zoom"),
    item(5, "SWITCH_TO_MOVE", "Switch to Move"),
];

/// `modal_items` of "View3D VR Location Scouting Capture Review Modal", ported from `source/blender/editors/space_view3d/view3d_vr_location_scouting.cc`.
const VIEW3D_VR_LOCATION_SCOUTING_CAPTURE_REVIEW_MODAL: &[ModalItem] = &[
    item(1, "EXIT", "Exit"),
    item(2, "PREVIOUS", "Previous Capture"),
    item(3, "NEXT", "Next Capture"),
    item(4, "ADD_CAMERA", "Add Camera"),
    item(5, "ADD_MARKER", "Add Marker"),
];

/// `modal_items` of "View3D Walk Modal", ported from `source/blender/editors/space_view3d/view3d_navigate_walk.cc`.
const VIEW3D_WALK_MODAL: &[ModalItem] = &[
    item(2, "CONFIRM", "Confirm"),
    item(1, "CANCEL", "Cancel"),
    item(3, "FORWARD", "Forward"),
    item(5, "BACKWARD", "Backward"),
    item(7, "LEFT", "Left"),
    item(9, "RIGHT", "Right"),
    item(11, "UP", "Up"),
    item(13, "DOWN", "Down"),
    item(28, "LOCAL_UP", "Local Up"),
    item(30, "LOCAL_DOWN", "Local Down"),
    item(4, "FORWARD_STOP", "Stop Move Forward"),
    item(6, "BACKWARD_STOP", "Stop Move Backward"),
    item(8, "LEFT_STOP", "Stop Move Left"),
    item(10, "RIGHT_STOP", "Stop Move Right"),
    item(12, "UP_STOP", "Stop Move Global Up"),
    item(14, "DOWN_STOP", "Stop Move Global Down"),
    item(29, "LOCAL_UP_STOP", "Stop Move Local Up"),
    item(31, "LOCAL_DOWN_STOP", "Stop Move Local Down"),
    item(21, "TELEPORT", "Teleport"),
    item(23, "ACCELERATE", "Accelerate"),
    item(24, "DECELERATE", "Decelerate"),
    item(15, "FAST_ENABLE", "Fast"),
    item(16, "FAST_DISABLE", "Fast (Off)"),
    item(17, "SLOW_ENABLE", "Slow"),
    item(18, "SLOW_DISABLE", "Slow (Off)"),
    item(19, "JUMP", "Jump"),
    item(20, "JUMP_STOP", "Jump (Off)"),
    item(22, "GRAVITY_TOGGLE", "Toggle Gravity"),
    item(25, "AXIS_LOCK_Z", "Z Axis Correction"),
    item(26, "INCREASE_JUMP", "Increase Jump Height"),
    item(27, "DECREASE_JUMP", "Decrease Jump Height"),
];

/// `modal_items` of "View3D Zoom Modal", ported from `source/blender/editors/space_view3d/view3d_navigate_view_zoom.cc`.
const VIEW3D_ZOOM_MODAL: &[ModalItem] = &[
    item(0, "CANCEL", "Cancel"),
    item(1, "CONFIRM", "Confirm"),
    item(6, "SWITCH_TO_ROTATE", "Switch to Rotate"),
    item(5, "SWITCH_TO_MOVE", "Switch to Move"),
];

/// The enum list of a modal key map of the default configuration by its name, as the operator's
/// `*_modal_keymap` function gives it to `WM_modalkeymap_ensure`; `None` for a name without one.
#[must_use]
pub fn modal_items(name: &str) -> Option<&'static [ModalItem]> {
    Some(match name {
        "Bevel Modal Map" => BEVEL_MODAL_MAP,
        "Curve Pen Modal Map" => CURVE_PEN_MODAL_MAP,
        "Custom Normals Modal Map" => CUSTOM_NORMALS_MODAL_MAP,
        "Eyedropper ColorRamp PointSampling Map" => EYEDROPPER_COLORRAMP_POINTSAMPLING_MAP,
        "Eyedropper Modal Map" => EYEDROPPER_MODAL_MAP,
        "Fill Tool Modal Map" => FILL_TOOL_MODAL_MAP,
        "Generic Gizmo Tweak Modal Map" => GENERIC_GIZMO_TWEAK_MODAL_MAP,
        "Gesture Box" => GESTURE_BOX,
        "Gesture Lasso" => GESTURE_LASSO,
        "Gesture Polyline" => GESTURE_POLYLINE,
        "Gesture Straight Line" => GESTURE_STRAIGHT_LINE,
        "Gesture Zoom Border" => GESTURE_ZOOM_BORDER,
        "Interpolate Tool Modal Map" => INTERPOLATE_TOOL_MODAL_MAP,
        "Knife Tool Modal Map" => KNIFE_TOOL_MODAL_MAP,
        "Mesh Filter Modal Map" => MESH_FILTER_MODAL_MAP,
        "Node Link Modal Map" => NODE_LINK_MODAL_MAP,
        "Node Resize Modal Map" => NODE_RESIZE_MODAL_MAP,
        "Paint Stroke Modal" => PAINT_STROKE_MODAL,
        "Pen Tool Modal Map" => PEN_TOOL_MODAL_MAP,
        "Primitive Tool Modal Map" => PRIMITIVE_TOOL_MODAL_MAP,
        "Sculpt Expand Modal" => SCULPT_EXPAND_MODAL,
        "Slip Modal" => SLIP_MODAL,
        "Standard Modal Map" => STANDARD_MODAL_MAP,
        "Transform Axis Target Modal Map" => TRANSFORM_AXIS_TARGET_MODAL_MAP,
        "Transform Modal Map" => TRANSFORM_MODAL_MAP,
        "View3D Dolly Modal" => VIEW3D_DOLLY_MODAL,
        "View3D Fly Modal" => VIEW3D_FLY_MODAL,
        "View3D Gesture Circle" => VIEW3D_GESTURE_CIRCLE,
        "View3D Move Modal" => VIEW3D_MOVE_MODAL,
        "View3D Placement Modal" => VIEW3D_PLACEMENT_MODAL,
        "View3D Rotate Modal" => VIEW3D_ROTATE_MODAL,
        "View3D VR Location Scouting Capture Review Modal" => VIEW3D_VR_LOCATION_SCOUTING_CAPTURE_REVIEW_MODAL,
        "View3D Walk Modal" => VIEW3D_WALK_MODAL,
        "View3D Zoom Modal" => VIEW3D_ZOOM_MODAL,
        _ => return None,
    })
}

/// The names of the maps this table has a list for.
pub const MODAL_KEYMAP_NAMES: [&str; 34] = [
    "Bevel Modal Map",
    "Curve Pen Modal Map",
    "Custom Normals Modal Map",
    "Eyedropper ColorRamp PointSampling Map",
    "Eyedropper Modal Map",
    "Fill Tool Modal Map",
    "Generic Gizmo Tweak Modal Map",
    "Gesture Box",
    "Gesture Lasso",
    "Gesture Polyline",
    "Gesture Straight Line",
    "Gesture Zoom Border",
    "Interpolate Tool Modal Map",
    "Knife Tool Modal Map",
    "Mesh Filter Modal Map",
    "Node Link Modal Map",
    "Node Resize Modal Map",
    "Paint Stroke Modal",
    "Pen Tool Modal Map",
    "Primitive Tool Modal Map",
    "Sculpt Expand Modal",
    "Slip Modal",
    "Standard Modal Map",
    "Transform Axis Target Modal Map",
    "Transform Modal Map",
    "View3D Dolly Modal",
    "View3D Fly Modal",
    "View3D Gesture Circle",
    "View3D Move Modal",
    "View3D Placement Modal",
    "View3D Rotate Modal",
    "View3D VR Location Scouting Capture Review Modal",
    "View3D Walk Modal",
    "View3D Zoom Modal",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_keymap_names_all_have_their_list() {
        for name in MODAL_KEYMAP_NAMES {
            let items = modal_items(name);
            assert!(items.is_some_and(|i| !i.is_empty()), "{name}");
        }
        assert_eq!(modal_items("No Such Modal Map"), None);
    }

    #[test]
    fn modal_keymap_lists_have_unique_identifiers() {
        for name in MODAL_KEYMAP_NAMES {
            let items = modal_items(name).unwrap_or_default();
            for (i, a) in items.iter().enumerate() {
                assert!(!a.identifier.is_empty() && !a.name.is_empty(), "{name}");
                assert!(items.iter().skip(i + 1).all(|b| b.identifier != a.identifier), "{name}: {}", a.identifier);
            }
        }
    }
}
