// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_ui_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_icon_items: &[EnumPropertyItem] = &[
    item(0, "NONE", 0, "NONE", ""),
    item(1, "CHAR_NOTDEF", 0, "CHAR_NOTDEF", ""),
    item(2, "CHAR_REPLACEMENT", 0, "CHAR_REPLACEMENT", ""),
    item(3, "NOT_FOUND", 0, "NOT_FOUND", ""),
    item(4, "BLANK1", 0, "BLANK1", ""),
    item(5, "AUTOMERGE_OFF", 0, "AUTOMERGE_OFF", ""),
    item(6, "AUTOMERGE_ON", 0, "AUTOMERGE_ON", ""),
    item(7, "CHECKBOX_DEHLT", 0, "CHECKBOX_DEHLT", ""),
    item(8, "CHECKBOX_HLT", 0, "CHECKBOX_HLT", ""),
    item(9, "CLIPUV_DEHLT", 0, "CLIPUV_DEHLT", ""),
    item(10, "CLIPUV_HLT", 0, "CLIPUV_HLT", ""),
    item(11, "DECORATE_UNLOCKED", 0, "DECORATE_UNLOCKED", ""),
    item(12, "DECORATE_LOCKED", 0, "DECORATE_LOCKED", ""),
    item(13, "FAKE_USER_OFF", 0, "FAKE_USER_OFF", ""),
    item(14, "FAKE_USER_ON", 0, "FAKE_USER_ON", ""),
    item(15, "HIDE_ON", 0, "HIDE_ON", ""),
    item(16, "HIDE_OFF", 0, "HIDE_OFF", ""),
    item(17, "INDIRECT_ONLY_OFF", 0, "INDIRECT_ONLY_OFF", ""),
    item(18, "INDIRECT_ONLY_ON", 0, "INDIRECT_ONLY_ON", ""),
    item(19, "ONIONSKIN_OFF", 0, "ONIONSKIN_OFF", ""),
    item(20, "ONIONSKIN_ON", 0, "ONIONSKIN_ON", ""),
    item(21, "UNPINNED", 0, "UNPINNED", ""),
    item(22, "PINNED", 0, "PINNED", ""),
    item(23, "RADIOBUT_OFF", 0, "RADIOBUT_OFF", ""),
    item(24, "RADIOBUT_ON", 0, "RADIOBUT_ON", ""),
    item(25, "RECORD_OFF", 0, "RECORD_OFF", ""),
    item(26, "RECORD_ON", 0, "RECORD_ON", ""),
    item(27, "RESTRICT_RENDER_ON", 0, "RESTRICT_RENDER_ON", ""),
    item(28, "RESTRICT_RENDER_OFF", 0, "RESTRICT_RENDER_OFF", ""),
    item(29, "RESTRICT_SELECT_ON", 0, "RESTRICT_SELECT_ON", ""),
    item(30, "RESTRICT_SELECT_OFF", 0, "RESTRICT_SELECT_OFF", ""),
    item(31, "RESTRICT_VIEW_ON", 0, "RESTRICT_VIEW_ON", ""),
    item(32, "RESTRICT_VIEW_OFF", 0, "RESTRICT_VIEW_OFF", ""),
    item(33, "RIGHTARROW", 0, "RIGHTARROW", ""),
    item(34, "DOWNARROW_HLT", 0, "DOWNARROW_HLT", ""),
    item(35, "SELECT_INTERSECT", 0, "SELECT_INTERSECT", ""),
    item(36, "SELECT_DIFFERENCE", 0, "SELECT_DIFFERENCE", ""),
    item(37, "SNAP_OFF", 0, "SNAP_OFF", ""),
    item(38, "SNAP_ON", 0, "SNAP_ON", ""),
    item(39, "PLAYHEAD_SNAP_OFF", 0, "PLAYHEAD_SNAP_OFF", ""),
    item(40, "PLAYHEAD_SNAP_ON", 0, "PLAYHEAD_SNAP_ON", ""),
    item(41, "UNLOCKED", 0, "UNLOCKED", ""),
    item(42, "LOCKED", 0, "LOCKED", ""),
    item(43, "VIS_SEL_11", 0, "VIS_SEL_11", ""),
    item(44, "VIS_SEL_10", 0, "VIS_SEL_10", ""),
    item(45, "VIS_SEL_01", 0, "VIS_SEL_01", ""),
    item(46, "VIS_SEL_00", 0, "VIS_SEL_00", ""),
    item(47, "CANCEL", 0, "CANCEL", ""),
    item(48, "ERROR", 0, "ERROR", ""),
    item(49, "QUESTION", 0, "QUESTION", ""),
    item(50, "STATUS_ERROR", 0, "STATUS_ERROR", ""),
    item(51, "STATUS_ERROR_FILLED", 0, "STATUS_ERROR_FILLED", ""),
    item(52, "STATUS_INFO", 0, "STATUS_INFO", ""),
    item(53, "STATUS_INFO_FILLED", 0, "STATUS_INFO_FILLED", ""),
    item(54, "STATUS_WARNING", 0, "STATUS_WARNING", ""),
    item(55, "STATUS_WARNING_FILLED", 0, "STATUS_WARNING_FILLED", ""),
    item(56, "ADD", 0, "ADD", ""),
    item(57, "ARROW_LEFTRIGHT", 0, "ARROW_LEFTRIGHT", ""),
    item(58, "AUTO", 0, "AUTO", ""),
    item(59, "BLENDER", 0, "BLENDER", ""),
    item(60, "BORDERMOVE", 0, "BORDERMOVE", ""),
    item(61, "BRUSHES_ALL", 0, "BRUSHES_ALL", ""),
    item(62, "CHECKMARK", 0, "CHECKMARK", ""),
    item(63, "COLLAPSEMENU", 0, "COLLAPSEMENU", ""),
    item(64, "COLLECTION_NEW", 0, "COLLECTION_NEW", ""),
    item(65, "COLOR", 0, "COLOR", ""),
    item(66, "COPY_ID", 0, "COPY_ID", ""),
    item(67, "DISCLOSURE_TRI_DOWN", 0, "DISCLOSURE_TRI_DOWN", ""),
    item(68, "DISCLOSURE_TRI_RIGHT", 0, "DISCLOSURE_TRI_RIGHT", ""),
    item(69, "DOT", 0, "DOT", ""),
    item(70, "DRIVER_DISTANCE", 0, "DRIVER_DISTANCE", ""),
    item(71, "DRIVER_ROTATIONAL_DIFFERENCE", 0, "DRIVER_ROTATIONAL_DIFFERENCE", ""),
    item(72, "DRIVER_TRANSFORM", 0, "DRIVER_TRANSFORM", ""),
    item(73, "DUPLICATE", 0, "DUPLICATE", ""),
    item(74, "EYEDROPPER", 0, "EYEDROPPER", ""),
    item(75, "FCURVE_SNAPSHOT", 0, "FCURVE_SNAPSHOT", ""),
    item(76, "FILE_NEW", 0, "FILE_NEW", ""),
    item(77, "FILE_TICK", 0, "FILE_TICK", ""),
    item(78, "FREEZE", 0, "FREEZE", ""),
    item(79, "FULLSCREEN_ENTER", 0, "FULLSCREEN_ENTER", ""),
    item(80, "FULLSCREEN_EXIT", 0, "FULLSCREEN_EXIT", ""),
    item(81, "GHOST_DISABLED", 0, "GHOST_DISABLED", ""),
    item(82, "GHOST_ENABLED", 0, "GHOST_ENABLED", ""),
    item(83, "GRIP", 0, "GRIP", ""),
    item(84, "GRIP_V", 0, "GRIP_V", ""),
    item(85, "GRIP_CORNER_BOTTOM_RIGHT", 0, "GRIP_CORNER_BOTTOM_RIGHT", ""),
    item(86, "HAND", 0, "HAND", ""),
    item(87, "HELP", 0, "HELP", ""),
    item(88, "LINKED", 0, "LINKED", ""),
    item(89, "MENU_PANEL", 0, "MENU_PANEL", ""),
    item(90, "NODE_SEL", 0, "NODE_SEL", ""),
    item(91, "NODE", 0, "NODE", ""),
    item(92, "OBJECT_HIDDEN", 0, "OBJECT_HIDDEN", ""),
    item(93, "OPTIONS", 0, "OPTIONS", ""),
    item(94, "PANEL_CLOSE", 0, "PANEL_CLOSE", ""),
    item(95, "PLUGIN", 0, "PLUGIN", ""),
    item(96, "PLUS", 0, "PLUS", ""),
    item(97, "PRESET_NEW", 0, "PRESET_NEW", ""),
    item(98, "PROJECT", 0, "PROJECT", ""),
    item(99, "QUIT", 0, "QUIT", ""),
    item(100, "RECOVER_LAST", 0, "RECOVER_LAST", ""),
    item(101, "REMOVE", 0, "REMOVE", ""),
    item(102, "RIGHTARROW_THIN", 0, "RIGHTARROW_THIN", ""),
    item(103, "SCREEN_BACK", 0, "SCREEN_BACK", ""),
    item(104, "STATUSBAR", 0, "STATUSBAR", ""),
    item(105, "STYLUS_PRESSURE", 0, "STYLUS_PRESSURE", ""),
    item(106, "THREE_DOTS", 0, "THREE_DOTS", ""),
    item(107, "TOPBAR", 0, "TOPBAR", ""),
    item(108, "TRASH", 0, "TRASH", ""),
    item(109, "TRIA_DOWN", 0, "TRIA_DOWN", ""),
    item(110, "TRIA_LEFT", 0, "TRIA_LEFT", ""),
    item(111, "TRIA_RIGHT", 0, "TRIA_RIGHT", ""),
    item(112, "TRIA_UP", 0, "TRIA_UP", ""),
    item(113, "UNLINKED", 0, "UNLINKED", ""),
    item(114, "URL", 0, "URL", ""),
    item(115, "VIEWZOOM", 0, "VIEWZOOM", ""),
    item(116, "WINDOW", 0, "WINDOW", ""),
    item(117, "WORKSPACE", 0, "WORKSPACE", ""),
    item(118, "X", 0, "X", ""),
    item(119, "ZOOM_ALL", 0, "ZOOM_ALL", ""),
    item(120, "ZOOM_IN", 0, "ZOOM_IN", ""),
    item(121, "ZOOM_OUT", 0, "ZOOM_OUT", ""),
    item(122, "ZOOM_PREVIOUS", 0, "ZOOM_PREVIOUS", ""),
    item(123, "ZOOM_SELECTED", 0, "ZOOM_SELECTED", ""),
    item(124, "MODIFIER", 0, "MODIFIER", ""),
    item(125, "PARTICLES", 0, "PARTICLES", ""),
    item(126, "PHYSICS", 0, "PHYSICS", ""),
    item(127, "SHADERFX", 0, "SHADERFX", ""),
    item(128, "SPEAKER", 0, "SPEAKER", ""),
    item(129, "OUTPUT", 0, "OUTPUT", ""),
    item(130, "SCENE", 0, "SCENE", ""),
    item(131, "TOOL_SETTINGS", 0, "TOOL_SETTINGS", ""),
    item(132, "LIGHT", 0, "LIGHT", ""),
    item(133, "MATERIAL", 0, "MATERIAL", ""),
    item(134, "TEXTURE", 0, "TEXTURE", ""),
    item(135, "WORLD", 0, "WORLD", ""),
    item(136, "ANIM", 0, "ANIM", ""),
    item(137, "SCRIPT", 0, "SCRIPT", ""),
    item(138, "GEOMETRY_NODES", 0, "GEOMETRY_NODES", ""),
    item(139, "TEXT", 0, "TEXT", ""),
    item(140, "ACTION", 0, "ACTION", ""),
    item(141, "ASSET_MANAGER", 0, "ASSET_MANAGER", ""),
    item(142, "CONSOLE", 0, "CONSOLE", ""),
    item(143, "FILEBROWSER", 0, "FILEBROWSER", ""),
    item(144, "GEOMETRY_SET", 0, "GEOMETRY_SET", ""),
    item(145, "GRAPH", 0, "GRAPH", ""),
    item(146, "IMAGE", 0, "IMAGE", ""),
    item(147, "INFO", 0, "INFO", ""),
    item(148, "NLA", 0, "NLA", ""),
    item(149, "NODE_COMPOSITING", 0, "NODE_COMPOSITING", ""),
    item(150, "NODE_MATERIAL", 0, "NODE_MATERIAL", ""),
    item(151, "NODE_TEXTURE", 0, "NODE_TEXTURE", ""),
    item(152, "NODETREE", 0, "NODETREE", ""),
    item(153, "OUTLINER", 0, "OUTLINER", ""),
    item(154, "PREFERENCES", 0, "PREFERENCES", ""),
    item(155, "PROPERTIES", 0, "PROPERTIES", ""),
    item(156, "SEQUENCE", 0, "SEQUENCE", ""),
    item(157, "SOUND", 0, "SOUND", ""),
    item(158, "SPREADSHEET", 0, "SPREADSHEET", ""),
    item(159, "TIME", 0, "TIME", ""),
    item(160, "TRACKER", 0, "TRACKER", ""),
    item(161, "UV", 0, "UV", ""),
    item(162, "VIEW3D", 0, "VIEW3D", ""),
    item(163, "EDITMODE_HLT", 0, "EDITMODE_HLT", ""),
    item(164, "OBJECT_DATAMODE", 0, "OBJECT_DATAMODE", ""),
    item(165, "PARTICLEMODE", 0, "PARTICLEMODE", ""),
    item(166, "POSE_HLT", 0, "POSE_HLT", ""),
    item(167, "SCULPTMODE_HLT", 0, "SCULPTMODE_HLT", ""),
    item(168, "TPAINT_HLT", 0, "TPAINT_HLT", ""),
    item(169, "UV_DATA", 0, "UV_DATA", ""),
    item(170, "VPAINT_HLT", 0, "VPAINT_HLT", ""),
    item(171, "WPAINT_HLT", 0, "WPAINT_HLT", ""),
    item(172, "TRACKER_DATA", 0, "TRACKER_DATA", ""),
    item(173, "TRACKING_BACKWARDS_SINGLE", 0, "TRACKING_BACKWARDS_SINGLE", ""),
    item(174, "TRACKING_BACKWARDS", 0, "TRACKING_BACKWARDS", ""),
    item(175, "TRACKING_CLEAR_BACKWARDS", 0, "TRACKING_CLEAR_BACKWARDS", ""),
    item(176, "TRACKING_CLEAR_FORWARDS", 0, "TRACKING_CLEAR_FORWARDS", ""),
    item(177, "TRACKING_FORWARDS_SINGLE", 0, "TRACKING_FORWARDS_SINGLE", ""),
    item(178, "TRACKING_FORWARDS", 0, "TRACKING_FORWARDS", ""),
    item(179, "TRACKING_REFINE_BACKWARDS", 0, "TRACKING_REFINE_BACKWARDS", ""),
    item(180, "TRACKING_REFINE_FORWARDS", 0, "TRACKING_REFINE_FORWARDS", ""),
    item(181, "TRACKING", 0, "TRACKING", ""),
    item(182, "GROUP", 0, "GROUP", ""),
    item(183, "CONSTRAINT_BONE", 0, "CONSTRAINT_BONE", ""),
    item(184, "CONSTRAINT", 0, "CONSTRAINT", ""),
    item(185, "ARMATURE_DATA", 0, "ARMATURE_DATA", ""),
    item(186, "BONE_DATA", 0, "BONE_DATA", ""),
    item(187, "CAMERA_DATA", 0, "CAMERA_DATA", ""),
    item(188, "CURVE_DATA", 0, "CURVE_DATA", ""),
    item(189, "EMPTY_DATA", 0, "EMPTY_DATA", ""),
    item(190, "FONT_DATA", 0, "FONT_DATA", ""),
    item(191, "LATTICE_DATA", 0, "LATTICE_DATA", ""),
    item(192, "LIGHT_DATA", 0, "LIGHT_DATA", ""),
    item(193, "MESH_DATA", 0, "MESH_DATA", ""),
    item(194, "META_DATA", 0, "META_DATA", ""),
    item(195, "PARTICLE_DATA", 0, "PARTICLE_DATA", ""),
    item(196, "SHAPEKEY_DATA", 0, "SHAPEKEY_DATA", ""),
    item(197, "SURFACE_DATA", 0, "SURFACE_DATA", ""),
    item(198, "OBJECT_DATA", 0, "OBJECT_DATA", ""),
    item(199, "RENDER_RESULT", 0, "RENDER_RESULT", ""),
    item(200, "RENDERLAYERS", 0, "RENDERLAYERS", ""),
    item(201, "SCENE_DATA", 0, "SCENE_DATA", ""),
    item(202, "BRUSH_DATA", 0, "BRUSH_DATA", ""),
    item(203, "IMAGE_DATA", 0, "IMAGE_DATA", ""),
    item(204, "LINE_DATA", 0, "LINE_DATA", ""),
    item(205, "MATERIAL_DATA", 0, "MATERIAL_DATA", ""),
    item(206, "TEXTURE_DATA", 0, "TEXTURE_DATA", ""),
    item(207, "WORLD_DATA", 0, "WORLD_DATA", ""),
    item(208, "ANIM_DATA", 0, "ANIM_DATA", ""),
    item(209, "BOIDS", 0, "BOIDS", ""),
    item(210, "CAMERA_STEREO", 0, "CAMERA_STEREO", ""),
    item(211, "COMMUNITY", 0, "COMMUNITY", ""),
    item(212, "FACE_MAPS", 0, "FACE_MAPS", ""),
    item(213, "FCURVE", 0, "FCURVE", ""),
    item(214, "FILE", 0, "FILE", ""),
    item(215, "GREASEPENCIL", 0, "GREASEPENCIL", ""),
    item(216, "GREASEPENCIL_LAYER_GROUP", 0, "GREASEPENCIL_LAYER_GROUP", ""),
    item(217, "GROUP_BONE", 0, "GROUP_BONE", ""),
    item(218, "GROUP_UVS", 0, "GROUP_UVS", ""),
    item(219, "GROUP_VCOL", 0, "GROUP_VCOL", ""),
    item(220, "GROUP_VERTEX", 0, "GROUP_VERTEX", ""),
    item(221, "LIBRARY_DATA_BROKEN", 0, "LIBRARY_DATA_BROKEN", ""),
    item(222, "LIBRARY_DATA_DIRECT", 0, "LIBRARY_DATA_DIRECT", ""),
    item(223, "LIBRARY_DATA_OVERRIDE", 0, "LIBRARY_DATA_OVERRIDE", ""),
    item(224, "ORPHAN_DATA", 0, "ORPHAN_DATA", ""),
    item(225, "PACKAGE", 0, "PACKAGE", ""),
    item(226, "PRESET", 0, "PRESET", ""),
    item(227, "RENDER_ANIMATION", 0, "RENDER_ANIMATION", ""),
    item(228, "RENDER_STILL", 0, "RENDER_STILL", ""),
    item(229, "RNA", 0, "RNA", ""),
    item(230, "STRANDS", 0, "STRANDS", ""),
    item(231, "UGLYPACKAGE", 0, "UGLYPACKAGE", ""),
    item(232, "GP_DRAW_STROKE", 0, "GP_DRAW_STROKE", ""),
    item(233, "GP_DRAW_FILL", 0, "GP_DRAW_FILL", ""),
    item(234, "GP_DRAW_BOTH", 0, "GP_DRAW_BOTH", ""),
    item(235, "GP_CYCLIC_STROKE", 0, "GP_CYCLIC_STROKE", ""),
    item(236, "MOUSE_LMB", 0, "MOUSE_LMB", ""),
    item(237, "MOUSE_MMB", 0, "MOUSE_MMB", ""),
    item(238, "MOUSE_RMB", 0, "MOUSE_RMB", ""),
    item(239, "MOUSE_MMB_SCROLL", 0, "MOUSE_MMB_SCROLL", ""),
    item(240, "MOUSE_LMB_2X", 0, "MOUSE_LMB_2X", ""),
    item(241, "MOUSE_MOVE", 0, "MOUSE_MOVE", ""),
    item(242, "MOUSE_LMB_DRAG", 0, "MOUSE_LMB_DRAG", ""),
    item(243, "MOUSE_MMB_DRAG", 0, "MOUSE_MMB_DRAG", ""),
    item(244, "MOUSE_RMB_DRAG", 0, "MOUSE_RMB_DRAG", ""),
    item(245, "DECORATE_ANIMATE", 0, "DECORATE_ANIMATE", ""),
    item(246, "DECORATE_DRIVER", 0, "DECORATE_DRIVER", ""),
    item(247, "DECORATE_KEYFRAME", 0, "DECORATE_KEYFRAME", ""),
    item(248, "DECORATE_LIBRARY_OVERRIDE", 0, "DECORATE_LIBRARY_OVERRIDE", ""),
    item(249, "DECORATE_LINKED", 0, "DECORATE_LINKED", ""),
    item(250, "DECORATE_OVERRIDE", 0, "DECORATE_OVERRIDE", ""),
    item(251, "DECORATE", 0, "DECORATE", ""),
    item(252, "OUTLINER_COLLECTION", 0, "OUTLINER_COLLECTION", ""),
    item(253, "COLLECTION_COLOR_01", 0, "COLLECTION_COLOR_01", ""),
    item(254, "COLLECTION_COLOR_02", 0, "COLLECTION_COLOR_02", ""),
    item(255, "COLLECTION_COLOR_03", 0, "COLLECTION_COLOR_03", ""),
    item(256, "COLLECTION_COLOR_04", 0, "COLLECTION_COLOR_04", ""),
    item(257, "COLLECTION_COLOR_05", 0, "COLLECTION_COLOR_05", ""),
    item(258, "COLLECTION_COLOR_06", 0, "COLLECTION_COLOR_06", ""),
    item(259, "COLLECTION_COLOR_07", 0, "COLLECTION_COLOR_07", ""),
    item(260, "COLLECTION_COLOR_08", 0, "COLLECTION_COLOR_08", ""),
    item(261, "CURVES_DATA", 0, "CURVES_DATA", ""),
    item(262, "OUTLINER_DATA_ARMATURE", 0, "OUTLINER_DATA_ARMATURE", ""),
    item(263, "OUTLINER_DATA_CAMERA", 0, "OUTLINER_DATA_CAMERA", ""),
    item(264, "OUTLINER_DATA_CURVE", 0, "OUTLINER_DATA_CURVE", ""),
    item(265, "OUTLINER_DATA_CURVES", 0, "OUTLINER_DATA_CURVES", ""),
    item(266, "OUTLINER_DATA_EMPTY", 0, "OUTLINER_DATA_EMPTY", ""),
    item(267, "OUTLINER_DATA_FONT", 0, "OUTLINER_DATA_FONT", ""),
    item(268, "OUTLINER_DATA_GP_LAYER", 0, "OUTLINER_DATA_GP_LAYER", ""),
    item(269, "OUTLINER_DATA_GREASEPENCIL", 0, "OUTLINER_DATA_GREASEPENCIL", ""),
    item(270, "OUTLINER_DATA_LATTICE", 0, "OUTLINER_DATA_LATTICE", ""),
    item(271, "OUTLINER_DATA_LIGHT", 0, "OUTLINER_DATA_LIGHT", ""),
    item(272, "OUTLINER_DATA_LIGHTPROBE", 0, "OUTLINER_DATA_LIGHTPROBE", ""),
    item(273, "OUTLINER_DATA_MESH", 0, "OUTLINER_DATA_MESH", ""),
    item(274, "OUTLINER_DATA_META", 0, "OUTLINER_DATA_META", ""),
    item(275, "OUTLINER_DATA_POINTCLOUD", 0, "OUTLINER_DATA_POINTCLOUD", ""),
    item(276, "OUTLINER_DATA_SPEAKER", 0, "OUTLINER_DATA_SPEAKER", ""),
    item(277, "OUTLINER_DATA_SURFACE", 0, "OUTLINER_DATA_SURFACE", ""),
    item(278, "OUTLINER_DATA_VOLUME", 0, "OUTLINER_DATA_VOLUME", ""),
    item(279, "POINTCLOUD_DATA", 0, "POINTCLOUD_DATA", ""),
    item(280, "POINTCLOUD_POINT", 0, "POINTCLOUD_POINT", ""),
    item(281, "VOLUME_DATA", 0, "VOLUME_DATA", ""),
    item(282, "OUTLINER_OB_ARMATURE", 0, "OUTLINER_OB_ARMATURE", ""),
    item(283, "OUTLINER_OB_CAMERA", 0, "OUTLINER_OB_CAMERA", ""),
    item(284, "OUTLINER_OB_CURVE", 0, "OUTLINER_OB_CURVE", ""),
    item(285, "OUTLINER_OB_CURVES", 0, "OUTLINER_OB_CURVES", ""),
    item(286, "OUTLINER_OB_EMPTY", 0, "OUTLINER_OB_EMPTY", ""),
    item(287, "OUTLINER_OB_FONT", 0, "OUTLINER_OB_FONT", ""),
    item(288, "OUTLINER_OB_FORCE_FIELD", 0, "OUTLINER_OB_FORCE_FIELD", ""),
    item(289, "OUTLINER_OB_GREASEPENCIL", 0, "OUTLINER_OB_GREASEPENCIL", ""),
    item(290, "OUTLINER_OB_GROUP_INSTANCE", 0, "OUTLINER_OB_GROUP_INSTANCE", ""),
    item(291, "OUTLINER_OB_IMAGE", 0, "OUTLINER_OB_IMAGE", ""),
    item(292, "OUTLINER_OB_LATTICE", 0, "OUTLINER_OB_LATTICE", ""),
    item(293, "OUTLINER_OB_LIGHT", 0, "OUTLINER_OB_LIGHT", ""),
    item(294, "OUTLINER_OB_LIGHTPROBE", 0, "OUTLINER_OB_LIGHTPROBE", ""),
    item(295, "OUTLINER_OB_MESH", 0, "OUTLINER_OB_MESH", ""),
    item(296, "OUTLINER_OB_META", 0, "OUTLINER_OB_META", ""),
    item(297, "OUTLINER_OB_POINTCLOUD", 0, "OUTLINER_OB_POINTCLOUD", ""),
    item(298, "OUTLINER_OB_SPEAKER", 0, "OUTLINER_OB_SPEAKER", ""),
    item(299, "OUTLINER_OB_SURFACE", 0, "OUTLINER_OB_SURFACE", ""),
    item(300, "OUTLINER_OB_VOLUME", 0, "OUTLINER_OB_VOLUME", ""),
    item(301, "GP_MULTIFRAME_EDITING", 0, "GP_MULTIFRAME_EDITING", ""),
    item(302, "GP_ONLY_SELECTED", 0, "GP_ONLY_SELECTED", ""),
    item(303, "GP_SELECT_BETWEEN_STROKES", 0, "GP_SELECT_BETWEEN_STROKES", ""),
    item(304, "GP_SELECT_POINTS", 0, "GP_SELECT_POINTS", ""),
    item(305, "GP_SELECT_STROKES", 0, "GP_SELECT_STROKES", ""),
    item(306, "HOLDOUT_OFF", 0, "HOLDOUT_OFF", ""),
    item(307, "HOLDOUT_ON", 0, "HOLDOUT_ON", ""),
    item(308, "MODIFIER_OFF", 0, "MODIFIER_OFF", ""),
    item(309, "MODIFIER_ON", 0, "MODIFIER_ON", ""),
    item(310, "RESTRICT_COLOR_OFF", 0, "RESTRICT_COLOR_OFF", ""),
    item(311, "RESTRICT_COLOR_ON", 0, "RESTRICT_COLOR_ON", ""),
    item(312, "RESTRICT_INSTANCED_OFF", 0, "RESTRICT_INSTANCED_OFF", ""),
    item(313, "RESTRICT_INSTANCED_ON", 0, "RESTRICT_INSTANCED_ON", ""),
    item(314, "LIGHT_AREA", 0, "LIGHT_AREA", ""),
    item(315, "LIGHT_HEMI", 0, "LIGHT_HEMI", ""),
    item(316, "LIGHT_POINT", 0, "LIGHT_POINT", ""),
    item(317, "LIGHT_SPOT", 0, "LIGHT_SPOT", ""),
    item(318, "LIGHT_SUN", 0, "LIGHT_SUN", ""),
    item(319, "LIGHTPROBE_PLANE", 0, "LIGHTPROBE_PLANE", ""),
    item(320, "LIGHTPROBE_SPHERE", 0, "LIGHTPROBE_SPHERE", ""),
    item(321, "LIGHTPROBE_VOLUME", 0, "LIGHTPROBE_VOLUME", ""),
    item(322, "COLOR_BLUE", 0, "COLOR_BLUE", ""),
    item(323, "COLOR_GREEN", 0, "COLOR_GREEN", ""),
    item(324, "COLOR_RED", 0, "COLOR_RED", ""),
    item(325, "CONE", 0, "CONE", ""),
    item(326, "CUBE", 0, "CUBE", ""),
    item(327, "CURVE_BEZCIRCLE", 0, "CURVE_BEZCIRCLE", ""),
    item(328, "CURVE_BEZCURVE", 0, "CURVE_BEZCURVE", ""),
    item(329, "CURVE_NCIRCLE", 0, "CURVE_NCIRCLE", ""),
    item(330, "CURVE_NCURVE", 0, "CURVE_NCURVE", ""),
    item(331, "CURVE_PATH", 0, "CURVE_PATH", ""),
    item(332, "CURVES", 0, "CURVES", ""),
    item(333, "EMPTY_ARROWS", 0, "EMPTY_ARROWS", ""),
    item(334, "EMPTY_AXIS", 0, "EMPTY_AXIS", ""),
    item(335, "EMPTY_SINGLE_ARROW", 0, "EMPTY_SINGLE_ARROW", ""),
    item(336, "MESH_CAPSULE", 0, "MESH_CAPSULE", ""),
    item(337, "MESH_CIRCLE", 0, "MESH_CIRCLE", ""),
    item(338, "MESH_CONE", 0, "MESH_CONE", ""),
    item(339, "MESH_CUBE", 0, "MESH_CUBE", ""),
    item(340, "MESH_CYLINDER", 0, "MESH_CYLINDER", ""),
    item(341, "MESH_GRID", 0, "MESH_GRID", ""),
    item(342, "MESH_ICOSPHERE", 0, "MESH_ICOSPHERE", ""),
    item(343, "MESH_MONKEY", 0, "MESH_MONKEY", ""),
    item(344, "MESH_PLANE", 0, "MESH_PLANE", ""),
    item(345, "MESH_TORUS", 0, "MESH_TORUS", ""),
    item(346, "MESH_UVSPHERE", 0, "MESH_UVSPHERE", ""),
    item(347, "MESH_QUADSPHERE", 0, "MESH_QUADSPHERE", ""),
    item(348, "META_BALL", 0, "META_BALL", ""),
    item(349, "META_CAPSULE", 0, "META_CAPSULE", ""),
    item(350, "META_CUBE", 0, "META_CUBE", ""),
    item(351, "META_ELLIPSOID", 0, "META_ELLIPSOID", ""),
    item(352, "META_PLANE", 0, "META_PLANE", ""),
    item(353, "MONKEY", 0, "MONKEY", ""),
    item(354, "SPHERE", 0, "SPHERE", ""),
    item(355, "STROKE", 0, "STROKE", ""),
    item(356, "SURFACE_NCIRCLE", 0, "SURFACE_NCIRCLE", ""),
    item(357, "SURFACE_NCURVE", 0, "SURFACE_NCURVE", ""),
    item(358, "SURFACE_NCYLINDER", 0, "SURFACE_NCYLINDER", ""),
    item(359, "SURFACE_NSPHERE", 0, "SURFACE_NSPHERE", ""),
    item(360, "SURFACE_NSURFACE", 0, "SURFACE_NSURFACE", ""),
    item(361, "SURFACE_NTORUS", 0, "SURFACE_NTORUS", ""),
    item(362, "TRIA_DOWN_BAR", 0, "TRIA_DOWN_BAR", ""),
    item(363, "TRIA_LEFT_BAR", 0, "TRIA_LEFT_BAR", ""),
    item(364, "TRIA_RIGHT_BAR", 0, "TRIA_RIGHT_BAR", ""),
    item(365, "TRIA_UP_BAR", 0, "TRIA_UP_BAR", ""),
    item(366, "AREA_DOCK", 0, "AREA_DOCK", ""),
    item(367, "AREA_JOIN_DOWN", 0, "AREA_JOIN_DOWN", ""),
    item(368, "AREA_JOIN_LEFT", 0, "AREA_JOIN_LEFT", ""),
    item(369, "AREA_JOIN_UP", 0, "AREA_JOIN_UP", ""),
    item(370, "AREA_JOIN", 0, "AREA_JOIN", ""),
    item(371, "AREA_SWAP", 0, "AREA_SWAP", ""),
    item(372, "FORCE_BOID", 0, "FORCE_BOID", ""),
    item(373, "FORCE_CHARGE", 0, "FORCE_CHARGE", ""),
    item(374, "FORCE_CURVE", 0, "FORCE_CURVE", ""),
    item(375, "FORCE_DRAG", 0, "FORCE_DRAG", ""),
    item(376, "FORCE_FLUIDFLOW", 0, "FORCE_FLUIDFLOW", ""),
    item(377, "FORCE_FORCE", 0, "FORCE_FORCE", ""),
    item(378, "FORCE_HARMONIC", 0, "FORCE_HARMONIC", ""),
    item(379, "FORCE_LENNARDJONES", 0, "FORCE_LENNARDJONES", ""),
    item(380, "FORCE_MAGNETIC", 0, "FORCE_MAGNETIC", ""),
    item(381, "FORCE_TEXTURE", 0, "FORCE_TEXTURE", ""),
    item(382, "FORCE_TURBULENCE", 0, "FORCE_TURBULENCE", ""),
    item(383, "FORCE_VORTEX", 0, "FORCE_VORTEX", ""),
    item(384, "FORCE_WIND", 0, "FORCE_WIND", ""),
    item(385, "IMAGE_BACKGROUND", 0, "IMAGE_BACKGROUND", ""),
    item(386, "IMAGE_PLANE", 0, "IMAGE_PLANE", ""),
    item(387, "IMAGE_REFERENCE", 0, "IMAGE_REFERENCE", ""),
    item(388, "RENDER_SWAP_DIMENSIONS", 0, "RENDER_SWAP_DIMENSIONS", ""),
    item(389, "RIGID_BODY_CONSTRAINT", 0, "RIGID_BODY_CONSTRAINT", ""),
    item(390, "RIGID_BODY", 0, "RIGID_BODY", ""),
    item(391, "SPLIT_HORIZONTAL", 0, "SPLIT_HORIZONTAL", ""),
    item(392, "SPLIT_VERTICAL", 0, "SPLIT_VERTICAL", ""),
    item(393, "ANCHOR_BOTTOM", 0, "ANCHOR_BOTTOM", ""),
    item(394, "ANCHOR_CENTER", 0, "ANCHOR_CENTER", ""),
    item(395, "ANCHOR_LEFT", 0, "ANCHOR_LEFT", ""),
    item(396, "ANCHOR_RIGHT", 0, "ANCHOR_RIGHT", ""),
    item(397, "ANCHOR_TOP", 0, "ANCHOR_TOP", ""),
    item(398, "NODE_CORNER", 0, "NODE_CORNER", ""),
    item(399, "NODE_INSERT_OFF", 0, "NODE_INSERT_OFF", ""),
    item(400, "NODE_INSERT_ON", 0, "NODE_INSERT_ON", ""),
    item(401, "NODE_SIDE", 0, "NODE_SIDE", ""),
    item(402, "NODE_TOP", 0, "NODE_TOP", ""),
    item(403, "SELECT_EXTEND", 0, "SELECT_EXTEND", ""),
    item(404, "SELECT_SET", 0, "SELECT_SET", ""),
    item(405, "SELECT_SUBTRACT", 0, "SELECT_SUBTRACT", ""),
    item(406, "ALIGN_BOTTOM", 0, "ALIGN_BOTTOM", ""),
    item(407, "ALIGN_CENTER", 0, "ALIGN_CENTER", ""),
    item(408, "ALIGN_FLUSH", 0, "ALIGN_FLUSH", ""),
    item(409, "ALIGN_JUSTIFY", 0, "ALIGN_JUSTIFY", ""),
    item(410, "ALIGN_LEFT", 0, "ALIGN_LEFT", ""),
    item(411, "ALIGN_MIDDLE", 0, "ALIGN_MIDDLE", ""),
    item(412, "ALIGN_RIGHT", 0, "ALIGN_RIGHT", ""),
    item(413, "ALIGN_TOP", 0, "ALIGN_TOP", ""),
    item(414, "BOLD", 0, "BOLD", ""),
    item(415, "ITALIC", 0, "ITALIC", ""),
    item(416, "LINENUMBERS_OFF", 0, "LINENUMBERS_OFF", ""),
    item(417, "LINENUMBERS_ON", 0, "LINENUMBERS_ON", ""),
    item(418, "SCRIPTPLUGINS", 0, "SCRIPTPLUGINS", ""),
    item(419, "SMALL_CAPS", 0, "SMALL_CAPS", ""),
    item(420, "SYNTAX_OFF", 0, "SYNTAX_OFF", ""),
    item(421, "SYNTAX_ON", 0, "SYNTAX_ON", ""),
    item(422, "UNDERLINE", 0, "UNDERLINE", ""),
    item(423, "WORDWRAP_OFF", 0, "WORDWRAP_OFF", ""),
    item(424, "WORDWRAP_ON", 0, "WORDWRAP_ON", ""),
    item(425, "CON_ACTION", 0, "CON_ACTION", ""),
    item(426, "CON_ARMATURE", 0, "CON_ARMATURE", ""),
    item(427, "CON_GEOMETRYATTRIBUTE", 0, "CON_GEOMETRYATTRIBUTE", ""),
    item(428, "CON_CAMERASOLVER", 0, "CON_CAMERASOLVER", ""),
    item(429, "CON_CHILDOF", 0, "CON_CHILDOF", ""),
    item(430, "CON_CLAMPTO", 0, "CON_CLAMPTO", ""),
    item(431, "CON_DISTLIMIT", 0, "CON_DISTLIMIT", ""),
    item(432, "CON_FLOOR", 0, "CON_FLOOR", ""),
    item(433, "CON_FOLLOWPATH", 0, "CON_FOLLOWPATH", ""),
    item(434, "CON_FOLLOWTRACK", 0, "CON_FOLLOWTRACK", ""),
    item(435, "CON_KINEMATIC", 0, "CON_KINEMATIC", ""),
    item(436, "CON_LOCKTRACK", 0, "CON_LOCKTRACK", ""),
    item(437, "CON_LOCLIKE", 0, "CON_LOCLIKE", ""),
    item(438, "CON_LOCLIMIT", 0, "CON_LOCLIMIT", ""),
    item(439, "CON_OBJECTSOLVER", 0, "CON_OBJECTSOLVER", ""),
    item(440, "CON_PIVOT", 0, "CON_PIVOT", ""),
    item(441, "CON_ROTLIKE", 0, "CON_ROTLIKE", ""),
    item(442, "CON_ROTLIMIT", 0, "CON_ROTLIMIT", ""),
    item(443, "CON_SAMEVOL", 0, "CON_SAMEVOL", ""),
    item(444, "CON_SHRINKWRAP", 0, "CON_SHRINKWRAP", ""),
    item(445, "CON_SIZELIKE", 0, "CON_SIZELIKE", ""),
    item(446, "CON_SIZELIMIT", 0, "CON_SIZELIMIT", ""),
    item(447, "CON_SPLINEIK", 0, "CON_SPLINEIK", ""),
    item(448, "CON_STRETCHTO", 0, "CON_STRETCHTO", ""),
    item(449, "CON_TRACKTO", 0, "CON_TRACKTO", ""),
    item(450, "CON_TRANSFORM_CACHE", 0, "CON_TRANSFORM_CACHE", ""),
    item(451, "CON_TRANSFORM", 0, "CON_TRANSFORM", ""),
    item(452, "CON_TRANSLIKE", 0, "CON_TRANSLIKE", ""),
    item(453, "HOOK", 0, "HOOK", ""),
    item(454, "MOD_ARMATURE", 0, "MOD_ARMATURE", ""),
    item(455, "MOD_ARRAY", 0, "MOD_ARRAY", ""),
    item(456, "MOD_BEVEL", 0, "MOD_BEVEL", ""),
    item(457, "MOD_BOOLEAN", 0, "MOD_BOOLEAN", ""),
    item(458, "MOD_BUILD", 0, "MOD_BUILD", ""),
    item(459, "MOD_CAST", 0, "MOD_CAST", ""),
    item(460, "MOD_CLOTH", 0, "MOD_CLOTH", ""),
    item(461, "MOD_CURVE", 0, "MOD_CURVE", ""),
    item(462, "MOD_CURVE_TO_TUBE", 0, "MOD_CURVE_TO_TUBE", ""),
    item(463, "MOD_DASH", 0, "MOD_DASH", ""),
    item(464, "MOD_DATA_TRANSFER", 0, "MOD_DATA_TRANSFER", ""),
    item(465, "MOD_DECIM", 0, "MOD_DECIM", ""),
    item(466, "MOD_DISPLACE", 0, "MOD_DISPLACE", ""),
    item(467, "MOD_DYNAMICPAINT", 0, "MOD_DYNAMICPAINT", ""),
    item(468, "MOD_EDGESPLIT", 0, "MOD_EDGESPLIT", ""),
    item(469, "MOD_ENVELOPE", 0, "MOD_ENVELOPE", ""),
    item(470, "MOD_EXPLODE", 0, "MOD_EXPLODE", ""),
    item(471, "MOD_FLUID", 0, "MOD_FLUID", ""),
    item(472, "MOD_FLUIDSIM", 0, "MOD_FLUIDSIM", ""),
    item(473, "MOD_HUE_SATURATION", 0, "MOD_HUE_SATURATION", ""),
    item(474, "MOD_INSTANCE", 0, "MOD_INSTANCE", ""),
    item(475, "MOD_LATTICE", 0, "MOD_LATTICE", ""),
    item(476, "MOD_LENGTH", 0, "MOD_LENGTH", ""),
    item(477, "MOD_LINEART", 0, "MOD_LINEART", ""),
    item(478, "MOD_MASK", 0, "MOD_MASK", ""),
    item(479, "MOD_MESHDEFORM", 0, "MOD_MESHDEFORM", ""),
    item(480, "MOD_MIRROR", 0, "MOD_MIRROR", ""),
    item(481, "MOD_MULTIRES", 0, "MOD_MULTIRES", ""),
    item(482, "MOD_NOISE", 0, "MOD_NOISE", ""),
    item(483, "MOD_NORMALEDIT", 0, "MOD_NORMALEDIT", ""),
    item(484, "MOD_OCEAN", 0, "MOD_OCEAN", ""),
    item(485, "MOD_OFFSET", 0, "MOD_OFFSET", ""),
    item(486, "MOD_OPACITY", 0, "MOD_OPACITY", ""),
    item(487, "MOD_OUTLINE", 0, "MOD_OUTLINE", ""),
    item(488, "MOD_PARTICLE_INSTANCE", 0, "MOD_PARTICLE_INSTANCE", ""),
    item(489, "MOD_PARTICLES", 0, "MOD_PARTICLES", ""),
    item(490, "MOD_PHYSICS", 0, "MOD_PHYSICS", ""),
    item(491, "MOD_REMESH", 0, "MOD_REMESH", ""),
    item(492, "MOD_SCATTER_ON_SURFACE", 0, "MOD_SCATTER_ON_SURFACE", ""),
    item(493, "MOD_SCREW", 0, "MOD_SCREW", ""),
    item(494, "MOD_SHRINKWRAP", 0, "MOD_SHRINKWRAP", ""),
    item(495, "MOD_SIMPLEDEFORM", 0, "MOD_SIMPLEDEFORM", ""),
    item(496, "MOD_SIMPLIFY", 0, "MOD_SIMPLIFY", ""),
    item(497, "MOD_SKIN", 0, "MOD_SKIN", ""),
    item(498, "MOD_SMOOTH", 0, "MOD_SMOOTH", ""),
    item(499, "MOD_SOFT", 0, "MOD_SOFT", ""),
    item(500, "MOD_SOLIDIFY", 0, "MOD_SOLIDIFY", ""),
    item(501, "MOD_SUBSURF", 0, "MOD_SUBSURF", ""),
    item(502, "MOD_THICKNESS", 0, "MOD_THICKNESS", ""),
    item(503, "MOD_TIME", 0, "MOD_TIME", ""),
    item(504, "MOD_TINT", 0, "MOD_TINT", ""),
    item(505, "MOD_TRIANGULATE", 0, "MOD_TRIANGULATE", ""),
    item(506, "MOD_UVPROJECT", 0, "MOD_UVPROJECT", ""),
    item(507, "MOD_VERTEX_WEIGHT", 0, "MOD_VERTEX_WEIGHT", ""),
    item(508, "MOD_WARP", 0, "MOD_WARP", ""),
    item(509, "MOD_WAVE", 0, "MOD_WAVE", ""),
    item(510, "MOD_WIREFRAME", 0, "MOD_WIREFRAME", ""),
    item(511, "MODIFIER_DATA", 0, "MODIFIER_DATA", ""),
    item(512, "ACTION_SLOT", 0, "ACTION_SLOT", ""),
    item(513, "ACTION_TWEAK", 0, "ACTION_TWEAK", ""),
    item(514, "DRIVER", 0, "DRIVER", ""),
    item(515, "FF", 0, "FF", ""),
    item(516, "FRAME_NEXT", 0, "FRAME_NEXT", ""),
    item(517, "FRAME_PREV", 0, "FRAME_PREV", ""),
    item(518, "HANDLE_ALIGNED", 0, "HANDLE_ALIGNED", ""),
    item(519, "HANDLE_AUTO", 0, "HANDLE_AUTO", ""),
    item(520, "HANDLE_AUTOCLAMPED", 0, "HANDLE_AUTOCLAMPED", ""),
    item(521, "HANDLE_FREE", 0, "HANDLE_FREE", ""),
    item(522, "HANDLE_VECTOR", 0, "HANDLE_VECTOR", ""),
    item(523, "IPO_BACK", 0, "IPO_BACK", ""),
    item(524, "IPO_BEZIER", 0, "IPO_BEZIER", ""),
    item(525, "IPO_BOUNCE", 0, "IPO_BOUNCE", ""),
    item(526, "IPO_CIRC", 0, "IPO_CIRC", ""),
    item(527, "IPO_CONSTANT", 0, "IPO_CONSTANT", ""),
    item(528, "IPO_CUBIC", 0, "IPO_CUBIC", ""),
    item(529, "IPO_EASE_IN_OUT", 0, "IPO_EASE_IN_OUT", ""),
    item(530, "IPO_EASE_IN", 0, "IPO_EASE_IN", ""),
    item(531, "IPO_EASE_OUT", 0, "IPO_EASE_OUT", ""),
    item(532, "IPO_ELASTIC", 0, "IPO_ELASTIC", ""),
    item(533, "IPO_EXPO", 0, "IPO_EXPO", ""),
    item(534, "IPO_LINEAR", 0, "IPO_LINEAR", ""),
    item(535, "IPO_QUAD", 0, "IPO_QUAD", ""),
    item(536, "IPO_QUART", 0, "IPO_QUART", ""),
    item(537, "IPO_QUINT", 0, "IPO_QUINT", ""),
    item(538, "IPO_SINE", 0, "IPO_SINE", ""),
    item(539, "KEY_DEHLT", 0, "KEY_DEHLT", ""),
    item(540, "KEY_HLT", 0, "KEY_HLT", ""),
    item(541, "KEYFRAME_HLT", 0, "KEYFRAME_HLT", ""),
    item(542, "KEYFRAME", 0, "KEYFRAME", ""),
    item(543, "KEYINGSET", 0, "KEYINGSET", ""),
    item(544, "MARKER_HLT", 0, "MARKER_HLT", ""),
    item(545, "MARKER", 0, "MARKER", ""),
    item(546, "MUTE_IPO_OFF", 0, "MUTE_IPO_OFF", ""),
    item(547, "MUTE_IPO_ON", 0, "MUTE_IPO_ON", ""),
    item(548, "NEXT_KEYFRAME", 0, "NEXT_KEYFRAME", ""),
    item(549, "NLA_PUSHDOWN", 0, "NLA_PUSHDOWN", ""),
    item(550, "NORMALIZE_FCURVES", 0, "NORMALIZE_FCURVES", ""),
    item(551, "ORIENTATION_PARENT", 0, "ORIENTATION_PARENT", ""),
    item(552, "PAUSE", 0, "PAUSE", ""),
    item(553, "PLAY_REVERSE", 0, "PLAY_REVERSE", ""),
    item(554, "PLAY_SOUND", 0, "PLAY_SOUND", ""),
    item(555, "PLAY", 0, "PLAY", ""),
    item(556, "PMARKER_ACT", 0, "PMARKER_ACT", ""),
    item(557, "PMARKER_SEL", 0, "PMARKER_SEL", ""),
    item(558, "PMARKER", 0, "PMARKER", ""),
    item(559, "PREV_KEYFRAME", 0, "PREV_KEYFRAME", ""),
    item(560, "PREVIEW_RANGE", 0, "PREVIEW_RANGE", ""),
    item(561, "REC", 0, "REC", ""),
    item(562, "REW", 0, "REW", ""),
    item(563, "SOLO_OFF", 0, "SOLO_OFF", ""),
    item(564, "SOLO_ON", 0, "SOLO_ON", ""),
    item(565, "CENTER_ONLY", 0, "CENTER_ONLY", ""),
    item(566, "CURSOR", 0, "CURSOR", ""),
    item(567, "EDGESEL", 0, "EDGESEL", ""),
    item(568, "EDGE_BEVEL", 0, "EDGE_BEVEL", ""),
    item(569, "EDGE_CREASE", 0, "EDGE_CREASE", ""),
    item(570, "EDGE_SEAM", 0, "EDGE_SEAM", ""),
    item(571, "EDGE_SHARP", 0, "EDGE_SHARP", ""),
    item(572, "FACE_CORNER", 0, "FACE_CORNER", ""),
    item(573, "FACESEL", 0, "FACESEL", ""),
    item(574, "INVERSESQUARECURVE", 0, "INVERSESQUARECURVE", ""),
    item(575, "LINCURVE", 0, "LINCURVE", ""),
    item(576, "NOCURVE", 0, "NOCURVE", ""),
    item(577, "PARTICLE_PATH", 0, "PARTICLE_PATH", ""),
    item(578, "PARTICLE_POINT", 0, "PARTICLE_POINT", ""),
    item(579, "PARTICLE_TIP", 0, "PARTICLE_TIP", ""),
    item(580, "PIVOT_ACTIVE", 0, "PIVOT_ACTIVE", ""),
    item(581, "PIVOT_BOUNDBOX", 0, "PIVOT_BOUNDBOX", ""),
    item(582, "PIVOT_CURSOR", 0, "PIVOT_CURSOR", ""),
    item(583, "PIVOT_INDIVIDUAL", 0, "PIVOT_INDIVIDUAL", ""),
    item(584, "PIVOT_MEDIAN", 0, "PIVOT_MEDIAN", ""),
    item(585, "PROP_CON", 0, "PROP_CON", ""),
    item(586, "PROP_OFF", 0, "PROP_OFF", ""),
    item(587, "PROP_ON", 0, "PROP_ON", ""),
    item(588, "PROP_PROJECTED", 0, "PROP_PROJECTED", ""),
    item(589, "RNDCURVE", 0, "RNDCURVE", ""),
    item(590, "ROOTCURVE", 0, "ROOTCURVE", ""),
    item(591, "SHARPCURVE", 0, "SHARPCURVE", ""),
    item(592, "SMOOTHCURVE", 0, "SMOOTHCURVE", ""),
    item(593, "SPHERECURVE", 0, "SPHERECURVE", ""),
    item(594, "VERTEXSEL", 0, "VERTEXSEL", ""),
    item(595, "VERTEX_CREASE", 0, "VERTEX_CREASE", ""),
    item(596, "SNAP_EDGE", 0, "SNAP_EDGE", ""),
    item(597, "SNAP_FACE_CENTER", 0, "SNAP_FACE_CENTER", ""),
    item(598, "SNAP_FACE_NEAREST", 0, "SNAP_FACE_NEAREST", ""),
    item(599, "SNAP_FACE", 0, "SNAP_FACE", ""),
    item(600, "SNAP_GRID", 0, "SNAP_GRID", ""),
    item(601, "SNAP_INCREMENT", 0, "SNAP_INCREMENT", ""),
    item(602, "SNAP_MIDPOINT", 0, "SNAP_MIDPOINT", ""),
    item(603, "SNAP_NORMAL", 0, "SNAP_NORMAL", ""),
    item(604, "SNAP_PEEL_OBJECT", 0, "SNAP_PEEL_OBJECT", ""),
    item(605, "SNAP_PERPENDICULAR", 0, "SNAP_PERPENDICULAR", ""),
    item(606, "SNAP_VERTEX", 0, "SNAP_VERTEX", ""),
    item(607, "SNAP_VOLUME", 0, "SNAP_VOLUME", ""),
    item(608, "STICKY_UVS_DISABLE", 0, "STICKY_UVS_DISABLE", ""),
    item(609, "STICKY_UVS_LOC", 0, "STICKY_UVS_LOC", ""),
    item(610, "STICKY_UVS_VERT", 0, "STICKY_UVS_VERT", ""),
    item(611, "ORIENTATION_GIMBAL", 0, "ORIENTATION_GIMBAL", ""),
    item(612, "ORIENTATION_GLOBAL", 0, "ORIENTATION_GLOBAL", ""),
    item(613, "ORIENTATION_LOCAL", 0, "ORIENTATION_LOCAL", ""),
    item(614, "ORIENTATION_NORMAL", 0, "ORIENTATION_NORMAL", ""),
    item(615, "ORIENTATION_VIEW", 0, "ORIENTATION_VIEW", ""),
    item(616, "COPYDOWN", 0, "COPYDOWN", ""),
    item(617, "FIXED_SIZE", 0, "FIXED_SIZE", ""),
    item(618, "GIZMO", 0, "GIZMO", ""),
    item(619, "GP_CAPS_FLAT", 0, "GP_CAPS_FLAT", ""),
    item(620, "GP_CAPS_ROUND", 0, "GP_CAPS_ROUND", ""),
    item(621, "NORMALS_FACE", 0, "NORMALS_FACE", ""),
    item(622, "NORMALS_VERTEX_FACE", 0, "NORMALS_VERTEX_FACE", ""),
    item(623, "NORMALS_VERTEX", 0, "NORMALS_VERTEX", ""),
    item(624, "OBJECT_ORIGIN", 0, "OBJECT_ORIGIN", ""),
    item(625, "ORIENTATION_CURSOR", 0, "ORIENTATION_CURSOR", ""),
    item(626, "PASTEDOWN", 0, "PASTEDOWN", ""),
    item(627, "PASTEFLIPDOWN", 0, "PASTEFLIPDOWN", ""),
    item(628, "PASTEFLIPUP", 0, "PASTEFLIPUP", ""),
    item(629, "TRANSFORM_ORIGINS", 0, "TRANSFORM_ORIGINS", ""),
    item(630, "UV_EDGESEL", 0, "UV_EDGESEL", ""),
    item(631, "UV_FACESEL", 0, "UV_FACESEL", ""),
    item(632, "UV_ISLANDSEL", 0, "UV_ISLANDSEL", ""),
    item(633, "UV_SYNC_SELECT", 0, "UV_SYNC_SELECT", ""),
    item(634, "UV_VERTEXSEL", 0, "UV_VERTEXSEL", ""),
    item(635, "AXIS_FRONT", 0, "AXIS_FRONT", ""),
    item(636, "AXIS_SIDE", 0, "AXIS_SIDE", ""),
    item(637, "AXIS_TOP", 0, "AXIS_TOP", ""),
    item(638, "GRID", 0, "GRID", ""),
    item(639, "LAYER_ACTIVE", 0, "LAYER_ACTIVE", ""),
    item(640, "LAYER_USED", 0, "LAYER_USED", ""),
    item(641, "LOCKVIEW_OFF", 0, "LOCKVIEW_OFF", ""),
    item(642, "LOCKVIEW_ON", 0, "LOCKVIEW_ON", ""),
    item(643, "OVERLAY", 0, "OVERLAY", ""),
    item(644, "SHADING_BBOX", 0, "SHADING_BBOX", ""),
    item(645, "SHADING_RENDERED", 0, "SHADING_RENDERED", ""),
    item(646, "SHADING_SOLID", 0, "SHADING_SOLID", ""),
    item(647, "SHADING_TEXTURE", 0, "SHADING_TEXTURE", ""),
    item(648, "SHADING_WIRE", 0, "SHADING_WIRE", ""),
    item(649, "XRAY", 0, "XRAY", ""),
    item(650, "VIEW_CAMERA_UNSELECTED", 0, "VIEW_CAMERA_UNSELECTED", ""),
    item(651, "VIEW_CAMERA", 0, "VIEW_CAMERA", ""),
    item(652, "VIEW_LOCKED", 0, "VIEW_LOCKED", ""),
    item(653, "VIEW_ORTHO", 0, "VIEW_ORTHO", ""),
    item(654, "VIEW_PAN", 0, "VIEW_PAN", ""),
    item(655, "VIEW_PERSPECTIVE", 0, "VIEW_PERSPECTIVE", ""),
    item(656, "VIEW_UNLOCKED", 0, "VIEW_UNLOCKED", ""),
    item(657, "VIEW_ZOOM", 0, "VIEW_ZOOM", ""),
    item(658, "FILE_ALIAS", 0, "FILE_ALIAS", ""),
    item(659, "FILE_FOLDER", 0, "FILE_FOLDER", ""),
    item(660, "FOLDER_REDIRECT", 0, "FOLDER_REDIRECT", ""),
    item(661, "APPEND_BLEND", 0, "APPEND_BLEND", ""),
    item(662, "BACK", 0, "BACK", ""),
    item(663, "BOOKMARKS", 0, "BOOKMARKS", ""),
    item(664, "CURRENT_FILE", 0, "CURRENT_FILE", ""),
    item(665, "DESKTOP", 0, "DESKTOP", ""),
    item(666, "DISC", 0, "DISC", ""),
    item(667, "DISK_DRIVE", 0, "DISK_DRIVE", ""),
    item(668, "DOCUMENTS", 0, "DOCUMENTS", ""),
    item(669, "DOWNLOAD", 0, "DOWNLOAD", ""),
    item(670, "DOWNLOAD_DONE", 0, "DOWNLOAD_DONE", ""),
    item(671, "EXPORT", 0, "EXPORT", ""),
    item(672, "EXTERNAL_DRIVE", 0, "EXTERNAL_DRIVE", ""),
    item(673, "USB_DRIVE", 0, "USB_DRIVE", ""),
    item(674, "FILE_3D", 0, "FILE_3D", ""),
    item(675, "FILE_ARCHIVE", 0, "FILE_ARCHIVE", ""),
    item(676, "FILE_BACKUP", 0, "FILE_BACKUP", ""),
    item(677, "FILE_BLANK", 0, "FILE_BLANK", ""),
    item(678, "FILE_BLEND", 0, "FILE_BLEND", ""),
    item(679, "FILE_CACHE", 0, "FILE_CACHE", ""),
    item(680, "FILE_FONT", 0, "FILE_FONT", ""),
    item(681, "FILE_HIDDEN", 0, "FILE_HIDDEN", ""),
    item(682, "FILE_IMAGE", 0, "FILE_IMAGE", ""),
    item(683, "FILE_MOVIE", 0, "FILE_MOVIE", ""),
    item(684, "FILE_PARENT", 0, "FILE_PARENT", ""),
    item(685, "FILE_REFRESH", 0, "FILE_REFRESH", ""),
    item(686, "FILE_SCRIPT", 0, "FILE_SCRIPT", ""),
    item(687, "FILE_SOUND", 0, "FILE_SOUND", ""),
    item(688, "FILE_TEXT", 0, "FILE_TEXT", ""),
    item(689, "FILE_VOLUME", 0, "FILE_VOLUME", ""),
    item(690, "FILTER", 0, "FILTER", ""),
    item(691, "FILTER_FILLED", 0, "FILTER_FILLED", ""),
    item(692, "FONTPREVIEW", 0, "FONTPREVIEW", ""),
    item(693, "FORWARD", 0, "FORWARD", ""),
    item(694, "HOME", 0, "HOME", ""),
    item(695, "IMGDISPLAY", 0, "IMGDISPLAY", ""),
    item(696, "IMPORT", 0, "IMPORT", ""),
    item(697, "IMPORT_EXPORT", 0, "IMPORT_EXPORT", ""),
    item(698, "LINK_BLEND", 0, "LINK_BLEND", ""),
    item(699, "LONGDISPLAY", 0, "LONGDISPLAY", ""),
    item(700, "LOOP_BACK", 0, "LOOP_BACK", ""),
    item(701, "LOOP_FORWARDS", 0, "LOOP_FORWARDS", ""),
    item(702, "NETWORK_DRIVE", 0, "NETWORK_DRIVE", ""),
    item(703, "NEWFOLDER", 0, "NEWFOLDER", ""),
    item(704, "PREVIEW_LOADING", 0, "PREVIEW_LOADING", ""),
    item(705, "SETTINGS", 0, "SETTINGS", ""),
    item(706, "SHORTDISPLAY", 0, "SHORTDISPLAY", ""),
    item(707, "SORT_ASC", 0, "SORT_ASC", ""),
    item(708, "SORT_DESC", 0, "SORT_DESC", ""),
    item(709, "SORTALPHA", 0, "SORTALPHA", ""),
    item(710, "SORTBYEXT", 0, "SORTBYEXT", ""),
    item(711, "SORTSIZE", 0, "SORTSIZE", ""),
    item(712, "SORTTIME", 0, "SORTTIME", ""),
    item(713, "SYSTEM", 0, "SYSTEM", ""),
    item(714, "TAG", 0, "TAG", ""),
    item(715, "TEMP", 0, "TEMP", ""),
    item(716, "ALIASED", 0, "ALIASED", ""),
    item(717, "ANTIALIASED", 0, "ANTIALIASED", ""),
    item(718, "MAT_SPHERE_SKY", 0, "MAT_SPHERE_SKY", ""),
    item(719, "MATCLOTH", 0, "MATCLOTH", ""),
    item(720, "MATCUBE", 0, "MATCUBE", ""),
    item(721, "MATFLUID", 0, "MATFLUID", ""),
    item(722, "MATPLANE", 0, "MATPLANE", ""),
    item(723, "MATSHADERBALL", 0, "MATSHADERBALL", ""),
    item(724, "MATSPHERE", 0, "MATSPHERE", ""),
    item(725, "SEQ_CHROMA_SCOPE", 0, "SEQ_CHROMA_SCOPE", ""),
    item(726, "SEQ_HISTOGRAM", 0, "SEQ_HISTOGRAM", ""),
    item(727, "SEQ_LUMA_WAVEFORM", 0, "SEQ_LUMA_WAVEFORM", ""),
    item(728, "SEQ_PREVIEW", 0, "SEQ_PREVIEW", ""),
    item(729, "SEQ_SEQUENCER", 0, "SEQ_SEQUENCER", ""),
    item(730, "SEQ_SPLITVIEW", 0, "SEQ_SPLITVIEW", ""),
    item(731, "SEQ_STRIP", 0, "SEQ_STRIP", ""),
    item(732, "SEQ_STRIP_DATA", 0, "SEQ_STRIP_DATA", ""),
    item(733, "SEQ_STRIP_DUPLICATE", 0, "SEQ_STRIP_DUPLICATE", ""),
    item(734, "SEQ_STRIP_META", 0, "SEQ_STRIP_META", ""),
    item(735, "SEQ_OVERLAP_OVERWRITE", 0, "SEQ_OVERLAP_OVERWRITE", ""),
    item(736, "SEQ_OVERLAP_RIPPLE", 0, "SEQ_OVERLAP_RIPPLE", ""),
    item(737, "SEQ_OVERLAP_SHUFFLE", 0, "SEQ_OVERLAP_SHUFFLE", ""),
    item(738, "SEQ_STRIP_MODIFIER", 0, "SEQ_STRIP_MODIFIER", ""),
    item(739, "MOD_BRIGHTNESS_CONTRAST", 0, "MOD_BRIGHTNESS_CONTRAST", ""),
    item(740, "MOD_COLOR_BALANCE", 0, "MOD_COLOR_BALANCE", ""),
    item(741, "MOD_CURVES", 0, "MOD_CURVES", ""),
    item(742, "MOD_HUE_CORRECT", 0, "MOD_HUE_CORRECT", ""),
    item(743, "MOD_TONEMAP", 0, "MOD_TONEMAP", ""),
    item(744, "MOD_WHITE_BALANCE", 0, "MOD_WHITE_BALANCE", ""),
    item(745, "IMAGE_ALPHA", 0, "IMAGE_ALPHA", ""),
    item(746, "IMAGE_RGB_ALPHA", 0, "IMAGE_RGB_ALPHA", ""),
    item(747, "IMAGE_RGB", 0, "IMAGE_RGB", ""),
    item(748, "IMAGE_ZDEPTH", 0, "IMAGE_ZDEPTH", ""),
    item(749, "BLENDER_LOGO_LARGE", 0, "BLENDER_LOGO_LARGE", ""),
    item(750, "CANCEL_LARGE", 0, "CANCEL_LARGE", ""),
    item(751, "DISC_LARGE", 0, "DISC_LARGE", ""),
    item(752, "DISK_DRIVE_LARGE", 0, "DISK_DRIVE_LARGE", ""),
    item(753, "EXTERNAL_DRIVE_LARGE", 0, "EXTERNAL_DRIVE_LARGE", ""),
    item(754, "USB_DRIVE_LARGE", 0, "USB_DRIVE_LARGE", ""),
    item(755, "FILE_FOLDER_LARGE", 0, "FILE_FOLDER_LARGE", ""),
    item(756, "FILE_LARGE", 0, "FILE_LARGE", ""),
    item(757, "FILE_PARENT_LARGE", 0, "FILE_PARENT_LARGE", ""),
    item(758, "INFO_LARGE", 0, "INFO_LARGE", ""),
    item(759, "NETWORK_DRIVE_LARGE", 0, "NETWORK_DRIVE_LARGE", ""),
    item(760, "QUESTION_LARGE", 0, "QUESTION_LARGE", ""),
    item(761, "WARNING_LARGE", 0, "WARNING_LARGE", ""),
    item(762, "KEY_BACKSPACE_FILLED", 0, "KEY_BACKSPACE_FILLED", ""),
    item(763, "KEY_BACKSPACE", 0, "KEY_BACKSPACE", ""),
    item(764, "KEY_COMMAND_FILLED", 0, "KEY_COMMAND_FILLED", ""),
    item(765, "KEY_COMMAND", 0, "KEY_COMMAND", ""),
    item(766, "KEY_CONTROL_FILLED", 0, "KEY_CONTROL_FILLED", ""),
    item(767, "KEY_CONTROL", 0, "KEY_CONTROL", ""),
    item(768, "KEY_EMPTY1_FILLED", 0, "KEY_EMPTY1_FILLED", ""),
    item(769, "KEY_EMPTY1", 0, "KEY_EMPTY1", ""),
    item(770, "KEY_EMPTY2_FILLED", 0, "KEY_EMPTY2_FILLED", ""),
    item(771, "KEY_EMPTY2", 0, "KEY_EMPTY2", ""),
    item(772, "KEY_EMPTY3_FILLED", 0, "KEY_EMPTY3_FILLED", ""),
    item(773, "KEY_EMPTY3", 0, "KEY_EMPTY3", ""),
    item(774, "KEY_MENU_FILLED", 0, "KEY_MENU_FILLED", ""),
    item(775, "KEY_MENU", 0, "KEY_MENU", ""),
    item(776, "KEY_OPTION_FILLED", 0, "KEY_OPTION_FILLED", ""),
    item(777, "KEY_OPTION", 0, "KEY_OPTION", ""),
    item(778, "KEY_RETURN_FILLED", 0, "KEY_RETURN_FILLED", ""),
    item(779, "KEY_RETURN", 0, "KEY_RETURN", ""),
    item(780, "KEY_RING_FILLED", 0, "KEY_RING_FILLED", ""),
    item(781, "KEY_RING", 0, "KEY_RING", ""),
    item(782, "KEY_SHIFT_FILLED", 0, "KEY_SHIFT_FILLED", ""),
    item(783, "KEY_SHIFT", 0, "KEY_SHIFT", ""),
    item(784, "KEY_TAB_FILLED", 0, "KEY_TAB_FILLED", ""),
    item(785, "KEY_TAB", 0, "KEY_TAB", ""),
    item(786, "KEY_WINDOWS_FILLED", 0, "KEY_WINDOWS_FILLED", ""),
    item(787, "KEY_WINDOWS", 0, "KEY_WINDOWS", ""),
    item(788, "GESTURE_PAN", 0, "GESTURE_PAN", ""),
    item(789, "GESTURE_ROTATE", 0, "GESTURE_ROTATE", ""),
    item(790, "GESTURE_ZOOM", 0, "GESTURE_ZOOM", ""),
    item(791, "FUND", 0, "FUND", ""),
    item(792, "HEART", 0, "HEART", ""),
    item(793, "INTERNET_OFFLINE", 0, "INTERNET_OFFLINE", ""),
    item(794, "INTERNET", 0, "INTERNET", ""),
    item(795, "EXTENSION", 0, "EXTENSION", ""),
    item(796, "USER", 0, "USER", ""),
    item(797, "EXPERIMENTAL", 0, "EXPERIMENTAL", ""),
    item(798, "MEMORY", 0, "MEMORY", ""),
    item(800, "RGB_RED", 0, "RGB_RED", ""),
    item(801, "RGB_GREEN", 0, "RGB_GREEN", ""),
    item(802, "RGB_BLUE", 0, "RGB_BLUE", ""),
    item(803, "KEYTYPE_KEYFRAME_VEC", 0, "KEYTYPE_KEYFRAME_VEC", ""),
    item(804, "KEYTYPE_BREAKDOWN_VEC", 0, "KEYTYPE_BREAKDOWN_VEC", ""),
    item(805, "KEYTYPE_EXTREME_VEC", 0, "KEYTYPE_EXTREME_VEC", ""),
    item(806, "KEYTYPE_JITTER_VEC", 0, "KEYTYPE_JITTER_VEC", ""),
    item(807, "KEYTYPE_MOVING_HOLD_VEC", 0, "KEYTYPE_MOVING_HOLD_VEC", ""),
    item(808, "KEYTYPE_GENERATED_VEC", 0, "KEYTYPE_GENERATED_VEC", ""),
    item(809, "HANDLETYPE_FREE_VEC", 0, "HANDLETYPE_FREE_VEC", ""),
    item(810, "HANDLETYPE_ALIGNED_VEC", 0, "HANDLETYPE_ALIGNED_VEC", ""),
    item(811, "HANDLETYPE_VECTOR_VEC", 0, "HANDLETYPE_VECTOR_VEC", ""),
    item(812, "HANDLETYPE_AUTO_VEC", 0, "HANDLETYPE_AUTO_VEC", ""),
    item(813, "HANDLETYPE_AUTO_CLAMP_VEC", 0, "HANDLETYPE_AUTO_CLAMP_VEC", ""),
    item(814, "COLORSET_01_VEC", 0, "COLORSET_01_VEC", ""),
    item(815, "COLORSET_02_VEC", 0, "COLORSET_02_VEC", ""),
    item(816, "COLORSET_03_VEC", 0, "COLORSET_03_VEC", ""),
    item(817, "COLORSET_04_VEC", 0, "COLORSET_04_VEC", ""),
    item(818, "COLORSET_05_VEC", 0, "COLORSET_05_VEC", ""),
    item(819, "COLORSET_06_VEC", 0, "COLORSET_06_VEC", ""),
    item(820, "COLORSET_07_VEC", 0, "COLORSET_07_VEC", ""),
    item(821, "COLORSET_08_VEC", 0, "COLORSET_08_VEC", ""),
    item(822, "COLORSET_09_VEC", 0, "COLORSET_09_VEC", ""),
    item(823, "COLORSET_10_VEC", 0, "COLORSET_10_VEC", ""),
    item(824, "COLORSET_11_VEC", 0, "COLORSET_11_VEC", ""),
    item(825, "COLORSET_12_VEC", 0, "COLORSET_12_VEC", ""),
    item(826, "COLORSET_13_VEC", 0, "COLORSET_13_VEC", ""),
    item(827, "COLORSET_14_VEC", 0, "COLORSET_14_VEC", ""),
    item(828, "COLORSET_15_VEC", 0, "COLORSET_15_VEC", ""),
    item(829, "COLORSET_16_VEC", 0, "COLORSET_16_VEC", ""),
    item(830, "COLORSET_17_VEC", 0, "COLORSET_17_VEC", ""),
    item(831, "COLORSET_18_VEC", 0, "COLORSET_18_VEC", ""),
    item(832, "COLORSET_19_VEC", 0, "COLORSET_19_VEC", ""),
    item(833, "COLORSET_20_VEC", 0, "COLORSET_20_VEC", ""),
    item(834, "STRIP_COLOR_01", 0, "STRIP_COLOR_01", ""),
    item(835, "STRIP_COLOR_02", 0, "STRIP_COLOR_02", ""),
    item(836, "STRIP_COLOR_03", 0, "STRIP_COLOR_03", ""),
    item(837, "STRIP_COLOR_04", 0, "STRIP_COLOR_04", ""),
    item(838, "STRIP_COLOR_05", 0, "STRIP_COLOR_05", ""),
    item(839, "STRIP_COLOR_06", 0, "STRIP_COLOR_06", ""),
    item(840, "STRIP_COLOR_07", 0, "STRIP_COLOR_07", ""),
    item(841, "STRIP_COLOR_08", 0, "STRIP_COLOR_08", ""),
    item(842, "STRIP_COLOR_09", 0, "STRIP_COLOR_09", ""),
    item(843, "LIBRARY_DATA_INDIRECT", 0, "LIBRARY_DATA_INDIRECT", ""),
    item(844, "LIBRARY_DATA_OVERRIDE_NONEDITABLE", 0, "LIBRARY_DATA_OVERRIDE_NONEDITABLE", ""),
    item(845, "PACKAGE_INDIRECT", 0, "PACKAGE_INDIRECT", ""),
    item(846, "LAYERGROUP_COLOR_01", 0, "LAYERGROUP_COLOR_01", ""),
    item(847, "LAYERGROUP_COLOR_02", 0, "LAYERGROUP_COLOR_02", ""),
    item(848, "LAYERGROUP_COLOR_03", 0, "LAYERGROUP_COLOR_03", ""),
    item(849, "LAYERGROUP_COLOR_04", 0, "LAYERGROUP_COLOR_04", ""),
    item(850, "LAYERGROUP_COLOR_05", 0, "LAYERGROUP_COLOR_05", ""),
    item(851, "LAYERGROUP_COLOR_06", 0, "LAYERGROUP_COLOR_06", ""),
    item(852, "LAYERGROUP_COLOR_07", 0, "LAYERGROUP_COLOR_07", ""),
    item(853, "LAYERGROUP_COLOR_08", 0, "LAYERGROUP_COLOR_08", ""),
    item(854, "EVENT_A", 0, "EVENT_A", ""),
    item(855, "EVENT_B", 0, "EVENT_B", ""),
    item(856, "EVENT_C", 0, "EVENT_C", ""),
    item(857, "EVENT_D", 0, "EVENT_D", ""),
    item(858, "EVENT_E", 0, "EVENT_E", ""),
    item(859, "EVENT_F", 0, "EVENT_F", ""),
    item(860, "EVENT_G", 0, "EVENT_G", ""),
    item(861, "EVENT_H", 0, "EVENT_H", ""),
    item(862, "EVENT_I", 0, "EVENT_I", ""),
    item(863, "EVENT_J", 0, "EVENT_J", ""),
    item(864, "EVENT_K", 0, "EVENT_K", ""),
    item(865, "EVENT_L", 0, "EVENT_L", ""),
    item(866, "EVENT_M", 0, "EVENT_M", ""),
    item(867, "EVENT_N", 0, "EVENT_N", ""),
    item(868, "EVENT_O", 0, "EVENT_O", ""),
    item(869, "EVENT_P", 0, "EVENT_P", ""),
    item(870, "EVENT_Q", 0, "EVENT_Q", ""),
    item(871, "EVENT_R", 0, "EVENT_R", ""),
    item(872, "EVENT_S", 0, "EVENT_S", ""),
    item(873, "EVENT_T", 0, "EVENT_T", ""),
    item(874, "EVENT_U", 0, "EVENT_U", ""),
    item(875, "EVENT_V", 0, "EVENT_V", ""),
    item(876, "EVENT_W", 0, "EVENT_W", ""),
    item(877, "EVENT_X", 0, "EVENT_X", ""),
    item(878, "EVENT_Y", 0, "EVENT_Y", ""),
    item(879, "EVENT_Z", 0, "EVENT_Z", ""),
    item(880, "EVENT_SHIFT", 0, "EVENT_SHIFT", ""),
    item(881, "EVENT_CTRL", 0, "EVENT_CTRL", ""),
    item(882, "EVENT_ALT", 0, "EVENT_ALT", ""),
    item(883, "EVENT_OS", 0, "EVENT_OS", ""),
    item(884, "EVENT_HYPER", 0, "EVENT_HYPER", ""),
    item(885, "EVENT_F1", 0, "EVENT_F1", ""),
    item(886, "EVENT_F2", 0, "EVENT_F2", ""),
    item(887, "EVENT_F3", 0, "EVENT_F3", ""),
    item(888, "EVENT_F4", 0, "EVENT_F4", ""),
    item(889, "EVENT_F5", 0, "EVENT_F5", ""),
    item(890, "EVENT_F6", 0, "EVENT_F6", ""),
    item(891, "EVENT_F7", 0, "EVENT_F7", ""),
    item(892, "EVENT_F8", 0, "EVENT_F8", ""),
    item(893, "EVENT_F9", 0, "EVENT_F9", ""),
    item(894, "EVENT_F10", 0, "EVENT_F10", ""),
    item(895, "EVENT_F11", 0, "EVENT_F11", ""),
    item(896, "EVENT_F12", 0, "EVENT_F12", ""),
    item(897, "EVENT_F13", 0, "EVENT_F13", ""),
    item(898, "EVENT_F14", 0, "EVENT_F14", ""),
    item(899, "EVENT_F15", 0, "EVENT_F15", ""),
    item(900, "EVENT_F16", 0, "EVENT_F16", ""),
    item(901, "EVENT_F17", 0, "EVENT_F17", ""),
    item(902, "EVENT_F18", 0, "EVENT_F18", ""),
    item(903, "EVENT_F19", 0, "EVENT_F19", ""),
    item(904, "EVENT_F20", 0, "EVENT_F20", ""),
    item(905, "EVENT_F21", 0, "EVENT_F21", ""),
    item(906, "EVENT_F22", 0, "EVENT_F22", ""),
    item(907, "EVENT_F23", 0, "EVENT_F23", ""),
    item(908, "EVENT_F24", 0, "EVENT_F24", ""),
    item(909, "EVENT_ESC", 0, "EVENT_ESC", ""),
    item(910, "EVENT_TAB", 0, "EVENT_TAB", ""),
    item(911, "EVENT_PAGEUP", 0, "EVENT_PAGEUP", ""),
    item(912, "EVENT_PAGEDOWN", 0, "EVENT_PAGEDOWN", ""),
    item(913, "EVENT_RETURN", 0, "EVENT_RETURN", ""),
    item(914, "EVENT_SPACEKEY", 0, "EVENT_SPACEKEY", ""),
    item(915, "EVENT_ZEROKEY", 0, "EVENT_ZEROKEY", ""),
    item(916, "EVENT_ONEKEY", 0, "EVENT_ONEKEY", ""),
    item(917, "EVENT_TWOKEY", 0, "EVENT_TWOKEY", ""),
    item(918, "EVENT_THREEKEY", 0, "EVENT_THREEKEY", ""),
    item(919, "EVENT_FOURKEY", 0, "EVENT_FOURKEY", ""),
    item(920, "EVENT_FIVEKEY", 0, "EVENT_FIVEKEY", ""),
    item(921, "EVENT_SIXKEY", 0, "EVENT_SIXKEY", ""),
    item(922, "EVENT_SEVENKEY", 0, "EVENT_SEVENKEY", ""),
    item(923, "EVENT_EIGHTKEY", 0, "EVENT_EIGHTKEY", ""),
    item(924, "EVENT_NINEKEY", 0, "EVENT_NINEKEY", ""),
    item(925, "EVENT_PAD0", 0, "EVENT_PAD0", ""),
    item(926, "EVENT_PAD1", 0, "EVENT_PAD1", ""),
    item(927, "EVENT_PAD2", 0, "EVENT_PAD2", ""),
    item(928, "EVENT_PAD3", 0, "EVENT_PAD3", ""),
    item(929, "EVENT_PAD4", 0, "EVENT_PAD4", ""),
    item(930, "EVENT_PAD5", 0, "EVENT_PAD5", ""),
    item(931, "EVENT_PAD6", 0, "EVENT_PAD6", ""),
    item(932, "EVENT_PAD7", 0, "EVENT_PAD7", ""),
    item(933, "EVENT_PAD8", 0, "EVENT_PAD8", ""),
    item(934, "EVENT_PAD9", 0, "EVENT_PAD9", ""),
    item(935, "EVENT_PADASTER", 0, "EVENT_PADASTER", ""),
    item(936, "EVENT_PADSLASH", 0, "EVENT_PADSLASH", ""),
    item(937, "EVENT_PADMINUS", 0, "EVENT_PADMINUS", ""),
    item(938, "EVENT_PADENTER", 0, "EVENT_PADENTER", ""),
    item(939, "EVENT_PADPLUS", 0, "EVENT_PADPLUS", ""),
    item(940, "EVENT_PADPERIOD", 0, "EVENT_PADPERIOD", ""),
    item(941, "EVENT_MOUSE_4", 0, "EVENT_MOUSE_4", ""),
    item(942, "EVENT_MOUSE_5", 0, "EVENT_MOUSE_5", ""),
    item(943, "EVENT_MOUSE_6", 0, "EVENT_MOUSE_6", ""),
    item(944, "EVENT_MOUSE_7", 0, "EVENT_MOUSE_7", ""),
    item(945, "EVENT_TABLET_STYLUS", 0, "EVENT_TABLET_STYLUS", ""),
    item(946, "EVENT_TABLET_ERASER", 0, "EVENT_TABLET_ERASER", ""),
    item(947, "EVENT_LEFT_ARROW", 0, "EVENT_LEFT_ARROW", ""),
    item(948, "EVENT_DOWN_ARROW", 0, "EVENT_DOWN_ARROW", ""),
    item(949, "EVENT_RIGHT_ARROW", 0, "EVENT_RIGHT_ARROW", ""),
    item(950, "EVENT_UP_ARROW", 0, "EVENT_UP_ARROW", ""),
    item(951, "EVENT_PAUSE", 0, "EVENT_PAUSE", ""),
    item(952, "EVENT_INSERT", 0, "EVENT_INSERT", ""),
    item(953, "EVENT_HOME", 0, "EVENT_HOME", ""),
    item(954, "EVENT_END", 0, "EVENT_END", ""),
    item(955, "EVENT_UNKNOWN", 0, "EVENT_UNKNOWN", ""),
    item(956, "EVENT_GRLESS", 0, "EVENT_GRLESS", ""),
    item(957, "EVENT_MEDIAPLAY", 0, "EVENT_MEDIAPLAY", ""),
    item(958, "EVENT_MEDIASTOP", 0, "EVENT_MEDIASTOP", ""),
    item(959, "EVENT_MEDIAFIRST", 0, "EVENT_MEDIAFIRST", ""),
    item(960, "EVENT_MEDIALAST", 0, "EVENT_MEDIALAST", ""),
    item(961, "EVENT_APP", 0, "EVENT_APP", ""),
    item(962, "EVENT_CAPSLOCK", 0, "EVENT_CAPSLOCK", ""),
    item(963, "EVENT_BACKSPACE", 0, "EVENT_BACKSPACE", ""),
    item(964, "EVENT_DEL", 0, "EVENT_DEL", ""),
    item(965, "EVENT_SEMICOLON", 0, "EVENT_SEMICOLON", ""),
    item(966, "EVENT_PERIOD", 0, "EVENT_PERIOD", ""),
    item(967, "EVENT_COMMA", 0, "EVENT_COMMA", ""),
    item(968, "EVENT_QUOTE", 0, "EVENT_QUOTE", ""),
    item(969, "EVENT_ACCENTGRAVE", 0, "EVENT_ACCENTGRAVE", ""),
    item(970, "EVENT_MINUS", 0, "EVENT_MINUS", ""),
    item(971, "EVENT_PLUS", 0, "EVENT_PLUS", ""),
    item(972, "EVENT_SLASH", 0, "EVENT_SLASH", ""),
    item(973, "EVENT_BACKSLASH", 0, "EVENT_BACKSLASH", ""),
    item(974, "EVENT_EQUAL", 0, "EVENT_EQUAL", ""),
    item(975, "EVENT_LEFTBRACKET", 0, "EVENT_LEFTBRACKET", ""),
    item(976, "EVENT_RIGHTBRACKET", 0, "EVENT_RIGHTBRACKET", ""),
    item(977, "EVENT_PAD_PAN", 0, "EVENT_PAD_PAN", ""),
    item(978, "EVENT_PAD_ROTATE", 0, "EVENT_PAD_ROTATE", ""),
    item(979, "EVENT_PAD_ZOOM", 0, "EVENT_PAD_ZOOM", ""),
    item(980, "EVENT_NDOF_BUTTON_V1", 0, "EVENT_NDOF_BUTTON_V1", ""),
    item(981, "EVENT_NDOF_BUTTON_V2", 0, "EVENT_NDOF_BUTTON_V2", ""),
    item(982, "EVENT_NDOF_BUTTON_V3", 0, "EVENT_NDOF_BUTTON_V3", ""),
    item(983, "EVENT_NDOF_BUTTON_SAVE_V1", 0, "EVENT_NDOF_BUTTON_SAVE_V1", ""),
    item(984, "EVENT_NDOF_BUTTON_SAVE_V2", 0, "EVENT_NDOF_BUTTON_SAVE_V2", ""),
    item(985, "EVENT_NDOF_BUTTON_SAVE_V3", 0, "EVENT_NDOF_BUTTON_SAVE_V3", ""),
    item(986, "EVENT_NDOF_BUTTON_1", 0, "EVENT_NDOF_BUTTON_1", ""),
    item(987, "EVENT_NDOF_BUTTON_2", 0, "EVENT_NDOF_BUTTON_2", ""),
    item(988, "EVENT_NDOF_BUTTON_3", 0, "EVENT_NDOF_BUTTON_3", ""),
    item(989, "EVENT_NDOF_BUTTON_4", 0, "EVENT_NDOF_BUTTON_4", ""),
    item(990, "EVENT_NDOF_BUTTON_5", 0, "EVENT_NDOF_BUTTON_5", ""),
    item(991, "EVENT_NDOF_BUTTON_6", 0, "EVENT_NDOF_BUTTON_6", ""),
    item(992, "EVENT_NDOF_BUTTON_7", 0, "EVENT_NDOF_BUTTON_7", ""),
    item(993, "EVENT_NDOF_BUTTON_8", 0, "EVENT_NDOF_BUTTON_8", ""),
    item(994, "EVENT_NDOF_BUTTON_9", 0, "EVENT_NDOF_BUTTON_9", ""),
    item(995, "EVENT_NDOF_BUTTON_10", 0, "EVENT_NDOF_BUTTON_10", ""),
    item(996, "EVENT_NDOF_BUTTON_11", 0, "EVENT_NDOF_BUTTON_11", ""),
    item(997, "EVENT_NDOF_BUTTON_12", 0, "EVENT_NDOF_BUTTON_12", ""),
    item(998, "EVENT_NDOF_BUTTON_MENU", 0, "EVENT_NDOF_BUTTON_MENU", ""),
    item(999, "EVENT_NDOF_BUTTON_FIT", 0, "EVENT_NDOF_BUTTON_FIT", ""),
    item(1000, "EVENT_NDOF_BUTTON_TOP", 0, "EVENT_NDOF_BUTTON_TOP", ""),
    item(1001, "EVENT_NDOF_BUTTON_BOTTOM", 0, "EVENT_NDOF_BUTTON_BOTTOM", ""),
    item(1002, "EVENT_NDOF_BUTTON_LEFT", 0, "EVENT_NDOF_BUTTON_LEFT", ""),
    item(1003, "EVENT_NDOF_BUTTON_RIGHT", 0, "EVENT_NDOF_BUTTON_RIGHT", ""),
    item(1004, "EVENT_NDOF_BUTTON_FRONT", 0, "EVENT_NDOF_BUTTON_FRONT", ""),
    item(1005, "EVENT_NDOF_BUTTON_BACK", 0, "EVENT_NDOF_BUTTON_BACK", ""),
    item(1006, "EVENT_NDOF_BUTTON_ISO1", 0, "EVENT_NDOF_BUTTON_ISO1", ""),
    item(1007, "EVENT_NDOF_BUTTON_ISO2", 0, "EVENT_NDOF_BUTTON_ISO2", ""),
    item(1008, "EVENT_NDOF_BUTTON_ROLL_CW", 0, "EVENT_NDOF_BUTTON_ROLL_CW", ""),
    item(1009, "EVENT_NDOF_BUTTON_ROLL_CCW", 0, "EVENT_NDOF_BUTTON_ROLL_CCW", ""),
    item(1010, "EVENT_NDOF_BUTTON_SPIN_CW", 0, "EVENT_NDOF_BUTTON_SPIN_CW", ""),
    item(1011, "EVENT_NDOF_BUTTON_SPIN_CCW", 0, "EVENT_NDOF_BUTTON_SPIN_CCW", ""),
    item(1012, "EVENT_NDOF_BUTTON_TILT_CW", 0, "EVENT_NDOF_BUTTON_TILT_CW", ""),
    item(1013, "EVENT_NDOF_BUTTON_TILT_CCW", 0, "EVENT_NDOF_BUTTON_TILT_CCW", ""),
    item(1014, "EVENT_NDOF_BUTTON_ROTATE", 0, "EVENT_NDOF_BUTTON_ROTATE", ""),
    item(1015, "EVENT_NDOF_BUTTON_PANZOOM", 0, "EVENT_NDOF_BUTTON_PANZOOM", ""),
    item(1016, "EVENT_NDOF_BUTTON_DOMINANT", 0, "EVENT_NDOF_BUTTON_DOMINANT", ""),
    item(1017, "EVENT_NDOF_BUTTON_PLUS", 0, "EVENT_NDOF_BUTTON_PLUS", ""),
    item(1018, "EVENT_NDOF_BUTTON_MINUS", 0, "EVENT_NDOF_BUTTON_MINUS", ""),
    item(1019, "NODE_SOCKET_FLOAT", 0, "NODE_SOCKET_FLOAT", ""),
    item(1020, "NODE_SOCKET_VECTOR", 0, "NODE_SOCKET_VECTOR", ""),
    item(1021, "NODE_SOCKET_RGBA", 0, "NODE_SOCKET_RGBA", ""),
    item(1022, "NODE_SOCKET_SHADER", 0, "NODE_SOCKET_SHADER", ""),
    item(1023, "NODE_SOCKET_BOOLEAN", 0, "NODE_SOCKET_BOOLEAN", ""),
    item(1024, "NODE_SOCKET_INT", 0, "NODE_SOCKET_INT", ""),
    item(1025, "NODE_SOCKET_STRING", 0, "NODE_SOCKET_STRING", ""),
    item(1026, "NODE_SOCKET_OBJECT", 0, "NODE_SOCKET_OBJECT", ""),
    item(1027, "NODE_SOCKET_IMAGE", 0, "NODE_SOCKET_IMAGE", ""),
    item(1028, "NODE_SOCKET_GEOMETRY", 0, "NODE_SOCKET_GEOMETRY", ""),
    item(1029, "NODE_SOCKET_COLLECTION", 0, "NODE_SOCKET_COLLECTION", ""),
    item(1030, "NODE_SOCKET_TEXTURE", 0, "NODE_SOCKET_TEXTURE", ""),
    item(1031, "NODE_SOCKET_MATERIAL", 0, "NODE_SOCKET_MATERIAL", ""),
    item(1032, "NODE_SOCKET_ROTATION", 0, "NODE_SOCKET_ROTATION", ""),
    item(1033, "NODE_SOCKET_MENU", 0, "NODE_SOCKET_MENU", ""),
    item(1034, "NODE_SOCKET_MATRIX", 0, "NODE_SOCKET_MATRIX", ""),
    item(1035, "NODE_SOCKET_BUNDLE", 0, "NODE_SOCKET_BUNDLE", ""),
    item(1036, "NODE_SOCKET_CLOSURE", 0, "NODE_SOCKET_CLOSURE", ""),
    item(1037, "NODE_SOCKET_FONT", 0, "NODE_SOCKET_FONT", ""),
    item(1038, "NODE_SOCKET_SCENE", 0, "NODE_SOCKET_SCENE", ""),
    item(1039, "NODE_SOCKET_TEXT", 0, "NODE_SOCKET_TEXT", ""),
    item(1040, "NODE_SOCKET_MASK", 0, "NODE_SOCKET_MASK", ""),
    item(1041, "NODE_SOCKET_SOUND", 0, "NODE_SOCKET_SOUND", ""),
    item(1042, "NODE_SOCKET_INT_VECTOR", 0, "NODE_SOCKET_INT_VECTOR", ""),
];

pub(crate) static popup_draw_direction_items: &[EnumPropertyItem] = &[
    item(ui::PopupAttachDirection::Vertical, "VERTICAL", 0, "Vertical", "Draw popup panel above or below the button"),
    item(ui::PopupAttachDirection::Horizontal, "HORIZONTAL", 0, "Horizontal", "Draw popup panel to the side of the button"),
];

pub(crate) static recent_files_filter_items: &[EnumPropertyItem] = &[
    item(ui::RecentFilesFilter::All, "ALL", 0, "All", "All recent files"),
    item(ui::RecentFilesFilter::Project, "PROJECT", 0, "Project", "Recent files in the active project"),
    item(ui::RecentFilesFilter::Other, "OTHER", 0, "Other", "Recent files not in the active project"),
];

fn api_ui_item_common_heading(brna: &mut BlenderRna, func: FuncId) {
    brna.def_string(func, "heading", None, UI_MAX_NAME_STR, "Heading", "Label to insert into the layout for this sub-layout");
    brna.def_string(func, "heading_ctxt", None, 0, "", "Override automatic translation context of the given heading");
    brna.def_boolean(func, "translate", true, "", "Translate the given heading, when UI translation is enabled");
}

pub fn api_ui_item_common_translation(brna: &mut BlenderRna, func: FuncId) {
    let mut prop: PropId = brna.def_string(func, "text_ctxt", None, 0, "", "Override automatic translation context of the given text");
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    brna.def_boolean(func, "translate", true, "", "Translate the given text, when UI translation is enabled");
}

fn api_ui_item_common_text(brna: &mut BlenderRna, func: FuncId) {
    let mut prop: PropId;
    prop = brna.def_string(func, "text", None, 0, "", "Override automatic text of the item");
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    api_ui_item_common_translation(brna, func);
}

fn api_ui_item_common(brna: &mut BlenderRna, func: FuncId) {
    let mut prop: PropId;
    api_ui_item_common_text(brna, func);
    prop = brna.def_property(func, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_icon_items);
    brna.def_property_ui_text(prop, "Icon", "Override automatic icon of the item");
}

fn api_ui_item_op(brna: &mut BlenderRna, func: FuncId) {
    let mut parm: PropId;
    parm = brna.def_string(func, "operator", None, 0, "", "Identifier of the operator");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn api_ui_item_op_common(brna: &mut BlenderRna, func: FuncId) {
    api_ui_item_op(brna, func);
    api_ui_item_common(brna, func);
}

fn api_ui_item_rna_common(brna: &mut BlenderRna, func: FuncId) {
    let mut parm: PropId;
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take property");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn api_ui_layout(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    static curve_type_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", ""),
        item(118, "VECTOR", 0, "Vector", ""),
        item(99, "COLOR", 0, "Color", ""),
        item(104, "HUE", 0, "Hue", ""),
    ];
    static id_template_filter_items: &[EnumPropertyItem] = &[
        item(ui::TEMPLATE_ID_FILTER_ALL, "ALL", 0, "All", ""),
        item(ui::TEMPLATE_ID_FILTER_AVAILABLE, "AVAILABLE", 0, "Available", ""),
    ];
    static progress_type_items: &[EnumPropertyItem] = &[
        item(ui::ButProgressType::Bar, "BAR", 0, "Bar", ""),
        item(ui::ButProgressType::Ring, "RING", 0, "Ring", ""),
    ];
    static rna_enum_separator_type_items: &[EnumPropertyItem] = &[
        item(ui::LayoutSeparatorType::Auto, "AUTO", 0, "Auto", "Best guess at what type of separator is needed."),
        item(ui::LayoutSeparatorType::Space, "SPACE", 0, "Empty space", "Horizontal or Vertical empty space, depending on layout direction."),
        item(ui::LayoutSeparatorType::Line, "LINE", 0, "Line", "Horizontal or Vertical line, depending on layout direction."),
    ];
    static rna_enum_template_node_operator_type: &[EnumPropertyItem] = &[
        item(ui::NodeAssetMenuOperatorType::Add, "ADD", 0, "Add Node", "Add a node to the active tree."),
        item(ui::NodeAssetMenuOperatorType::Swap, "SWAP", 0, "Swap Node", "Replace the selected nodes with the specified type."),
    ];
    static rna_enum_text_align: &[EnumPropertyItem] = &[
        item(ui::UI_STYLE_TEXT_LEFT, "LEFT", 0, "LEFT", ""),
        item(ui::UI_STYLE_TEXT_RIGHT, "RIGHT", 0, "RIGHT", ""),
        item(ui::UI_STYLE_TEXT_CENTER, "CENTER", 0, "CENTER", ""),
    ];
    static node_socket_color_default: &[f32] = &[0.0, 0.0, 0.0, 1.0];
    func = brna.def_function(srna, "row", Some("rna_uiLayoutRowWithHeading"));
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    brna.def_function_ui_description(func, "Sub-layout. Items placed in this sublayout are placed next to each other in a row.");
    brna.def_boolean(func, "align", false, "", "Align buttons to each other");
    api_ui_item_common_heading(brna, func);
    func = brna.def_function(srna, "column", Some("rna_uiLayoutColumnWithHeading"));
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    brna.def_function_ui_description(func, "Sub-layout. Items placed in this sublayout are placed under each other in a column.");
    brna.def_boolean(func, "align", false, "", "Align buttons to each other");
    api_ui_item_common_heading(brna, func);
    func = brna.def_function(srna, "panel", Some("rna_uiLayoutPanel"));
    brna.def_function_ui_description(func, "Creates a collapsible panel. Whether it is open or closed is stored in the region using the given idname. This can only be used when the panel has the full width of the panel region available to it. So it can't be used in e.g. in a box or columns.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "idname", None, 0, "", "Identifier of the panel");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_boolean(func, "default_closed", false, "Open by Default", "When true, the panel will be open the first time it is shown");
    parm = brna.def_pointer(func, "layout_header", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_output(func, parm);
    parm = brna.def_pointer(func, "layout_body", "UILayout", "", "Sub-layout to put items in. Will be none if the panel is collapsed.");
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "panel_prop", Some("rna_uiLayoutPanelProp"));
    brna.def_function_ui_description(func, "Similar to ``.panel(...)`` but instead of storing whether it is open or closed in the region, it is stored in the provided boolean property. This should be used when multiple instances of the same panel can exist. For example one for every item in a collection property or list. This can only be used when the panel has the full width of the panel region available to it. So it can't be used in e.g. in a box or columns.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take the open-state property");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of the boolean property that determines whether the panel is open or closed");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "layout_header", "UILayout", "", "Sub-layout to put items in. Will be none if the property does not exists.");
    brna.def_function_output(func, parm);
    parm = brna.def_pointer(func, "layout_body", "UILayout", "", "Sub-layout to put items in. Will be none if the panel is collapsed.");
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "column_flow", Some("rna_uiLayoutColumnFlow"));
    brna.def_int(func, "columns", 0, 0, INT_MAX, "", "Number of columns, 0 is automatic", 0, INT_MAX);
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    brna.def_boolean(func, "align", false, "", "Align buttons to each other");
    func = brna.def_function(srna, "grid_flow", Some("rna_uiLayoutGridFlow"));
    brna.def_boolean(func, "row_major", false, "", "Fill row by row, instead of column by column");
    brna.def_int(func, "columns", 0, INT_MIN, INT_MAX, "", "Number of columns, positive are absolute fixed numbers, 0 is automatic, negative are automatic multiple numbers along major axis (e.g. -2 will only produce 2, 4, 6 etc. columns for row major layout, and 2, 4, 6 etc. rows for column major layout).", INT_MIN, INT_MAX);
    brna.def_boolean(func, "even_columns", false, "", "All columns will have the same width");
    brna.def_boolean(func, "even_rows", false, "", "All rows will have the same height");
    brna.def_boolean(func, "align", false, "", "Align buttons to each other");
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "box", Some("rna_uiLayoutBox"));
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    brna.def_function_ui_description(func, "Sublayout (items placed in this sublayout are placed under each other in a column and are surrounded by a box)");
    func = brna.def_function(srna, "split", Some("rna_uiLayoutSplit"));
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    brna.def_float(func, "factor", 0.0, 0.0, 1.0, "Percentage", "Percentage of width to split at (leave unset for automatic calculation)", 0.0, 1.0);
    brna.def_boolean(func, "align", false, "", "Align buttons to each other");
    func = brna.def_function(srna, "menu_pie", Some("rna_uiLayoutMenuPie"));
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Sub-layout to put items in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    brna.def_function_ui_description(func, "Sublayout. Items placed in this sublayout are placed in a radial fashion around the menu center).");
    func = brna.def_function(srna, "icon", Some("rna_ui_get_rnaptr_icon"));
    parm = brna.def_int(func, "icon_value", ICON_NONE, 0, INT_MAX, "", "Icon identifier", 0, INT_MAX);
    brna.def_function_return(func, parm);
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take the icon");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_function_ui_description(func, "Return the custom icon for this data, use it e.g. to get materials or texture icons.");
    func = brna.def_function(srna, "enum_item_name", Some("rna_ui_get_enum_name"));
    parm = brna.def_string(func, "name", None, 0, "", "UI name of the enum item");
    brna.def_function_return(func, parm);
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_string(func, "identifier", None, 0, "", "Identifier of the enum item");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_ui_description(func, "Return the UI name for this enum item");
    func = brna.def_function(srna, "enum_item_description", Some("rna_ui_get_enum_description"));
    parm = brna.def_string(func, "description", None, 0, "", "UI description of the enum item");
    brna.def_function_return(func, parm);
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_string(func, "identifier", None, 0, "", "Identifier of the enum item");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_ui_description(func, "Return the UI description for this enum item");
    func = brna.def_function(srna, "enum_item_icon", Some("rna_ui_get_enum_icon"));
    parm = brna.def_int(func, "icon_value", ICON_NONE, 0, INT_MAX, "", "Icon identifier", 0, INT_MAX);
    brna.def_function_return(func, parm);
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_string(func, "identifier", None, 0, "", "Identifier of the enum item");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_ui_description(func, "Return the icon for this enum item");
    func = brna.def_function(srna, "textbox", Some("rna_uiItemTextBox"));
    brna.def_function_ui_description(func, "Exposes an RNA string property in the layout using a text-box widget with multi-line support. Text-box state will be stored in the current context region.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    api_ui_item_common_text(brna, func);
    parm = brna.def_int(func, "initial_visible_lines", 3, 1, INT_MAX, "Initial Visible Lines", "", 1, INT_MAX);
    parm = brna.def_string(func, "placeholder", None, 0, "", "Hint describing the expected value when empty");
    brna.def_property_clear_flag(parm, PROP_NEVER_NULL);
    func = brna.def_function(srna, "textbox_with_state", Some("rna_uiItemTextBoxWithState"));
    brna.def_function_ui_description(func, "Exposes an RNA string property in the layout using a text-box widget with multi-line support");
    api_ui_item_rna_common(brna, func);
    api_ui_item_common_text(brna, func);
    parm = brna.def_pointer(func, "textbox_state", "TextboxState", "", "Pointer to a pre-allocated text-box state storage (builtin)");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR | PARM_REQUIRED);
    parm = brna.def_string(func, "placeholder", None, 0, "", "Hint describing the expected value when empty");
    brna.def_property_clear_flag(parm, PROP_NEVER_NULL);
    func = brna.def_function(srna, "prop", Some("rna_uiItemR"));
    brna.def_function_ui_description(func, "Item. Exposes an RNA item and places it into the layout.");
    api_ui_item_rna_common(brna, func);
    api_ui_item_common(brna, func);
    let mut prop: PropId = brna.def_string(func, "placeholder", None, 0, "", "Hint describing the expected value when empty");
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    brna.def_boolean(func, "expand", false, "", "Expand button to show more detail");
    brna.def_boolean(func, "slider", false, "", "Use slider widget for numeric values");
    brna.def_int(func, "toggle", -1, -1, 1, "", "Use toggle widget for boolean values, or a checkbox when disabled (the default is -1 which uses toggle only when an icon is displayed)", -1, 1);
    brna.def_boolean(func, "icon_only", false, "", "Draw only icons in buttons, no text");
    brna.def_boolean(func, "event", false, "", "Use button to input key events");
    brna.def_boolean(func, "full_event", false, "", "Use button to input full events including modifiers");
    brna.def_boolean(func, "emboss", true, "", "Draw the button itself, not just the icon/text. When false, corresponds to the 'NONE_OR_STATUS' layout emboss type.");
    brna.def_int(func, "index", -1, -2, INT_MAX, "", "The index of this button, when set a single member of an array can be accessed, when set to -1 all array members are used", -2, INT_MAX);
    parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
    brna.def_boolean(func, "invert_checkbox", false, "", "Draw checkbox value inverted");
    static rna_enum_prop_align: &[EnumPropertyItem] = &[
        item(TextAlignAnchor::Left, "LEFT", 0, "", ""),
        item(TextAlignAnchor::Right, "RIGHT", 0, "", ""),
    ];
    parm = brna.def_enum(func, "text_align", rna_enum_prop_align, 0, "", "Text alignment");
    func = brna.def_function(srna, "props_enum", Some("rna_uiItemsEnumR"));
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "prop_menu_enum", Some("rna_uiItemMenuEnumR"));
    api_ui_item_rna_common(brna, func);
    api_ui_item_common(brna, func);
    func = brna.def_function(srna, "prop_with_popover", Some("rna_uiItemR_with_popover"));
    api_ui_item_rna_common(brna, func);
    api_ui_item_common(brna, func);
    brna.def_boolean(func, "icon_only", false, "", "Draw only icons in tabs, no text");
    parm = brna.def_string(func, "panel", None, 0, "", "Identifier of the panel");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "prop_with_menu", Some("rna_uiItemR_with_menu"));
    api_ui_item_rna_common(brna, func);
    api_ui_item_common(brna, func);
    brna.def_boolean(func, "icon_only", false, "", "Draw only icons in tabs, no text");
    parm = brna.def_string(func, "menu", None, 0, "", "Identifier of the menu");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "prop_tabs_enum", Some("rna_uiItemTabsEnumR"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "data_highlight", "AnyType", "", "Data from which to take highlight property");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    parm = brna.def_string(func, "property_highlight", None, 0, "", "Identifier of highlight property in data");
    brna.def_boolean(func, "icon_only", false, "", "Draw only icons in tabs, no text");
    static rna_enum_prop_tabs_enum_expand_as: &[EnumPropertyItem] = &[
        item(ui::EnumTabExpand::Default, "DEFAULT", 0, "", ""),
        item(ui::EnumTabExpand::Row, "ROW", 0, "", ""),
    ];
    parm = brna.def_enum(func, "expand_as", rna_enum_prop_tabs_enum_expand_as, ui::EnumTabExpand::Default, "", "");
    func = brna.def_function(srna, "prop_enum", Some("rna_uiItemEnumR_string"));
    api_ui_item_rna_common(brna, func);
    parm = brna.def_string(func, "value", None, 0, "", "Enum property value");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    api_ui_item_common(brna, func);
    func = brna.def_function(srna, "prop_search", Some("rna_uiItemPointerR"));
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "search_data", "AnyType", "", "Data from which to take collection to search in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "search_property", None, 0, "", "Identifier of search collection property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    api_ui_item_common(brna, func);
    brna.def_boolean(func, "results_are_suggestions", false, "", "Accept inputs that do not match any item");
    parm = brna.def_string(func, "item_search_property", None, 0, "", "Identifier of the string property in each collection's items to use for searching (defaults to the items' type 'name property')");
    func = brna.def_function(srna, "prop_decorator", Some("rna_uiLayoutDecorator"));
    api_ui_item_rna_common(brna, func);
    brna.def_int(func, "index", -1, -2, INT_MAX, "", "The index of this button, when set a single member of an array can be accessed, when set to -1 all array members are used", -2, INT_MAX);
    for is_menu_hold in 0..2 {
        func = if is_menu_hold != 0 { brna.def_function(srna, "operator_menu_hold", Some("rna_uiItemOMenuHold")) } else { brna.def_function(srna, "operator", Some("rna_uiItemO")) };
        api_ui_item_op_common(brna, func);
        brna.def_boolean(func, "emboss", true, "", "Draw the button itself, not just the icon/text");
        brna.def_boolean(func, "depress", false, "", "Draw pressed in");
        parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
        brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
        if is_menu_hold != 0 {
            parm = brna.def_string(func, "menu", None, 0, "", "Identifier of the menu");
            brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
        } else {
            brna.def_float(func, "search_weight", 0.0, -f32::MAX, f32::MAX, "Search Weight", "Influences the sorting when using menu-search", -f32::MAX, f32::MAX);
        }
        parm = brna.def_pointer(func, "properties", "OperatorProperties", "", "Operator properties to fill in");
        brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
        brna.def_function_return(func, parm);
        brna.def_function_ui_description(func, "Item. Places a button into the layout to call an Operator.");
    }
    func = brna.def_function(srna, "operator_enum", Some("rna_uiItemsEnumO"));
    parm = brna.def_string(func, "operator", None, 0, "", "Identifier of the operator");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in operator");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "icon_only", false, "", "Draw only icons in buttons, no text");
    func = brna.def_function(srna, "operator_menu_enum", Some("rna_uiItemMenuEnumO"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_op(brna, func);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in operator");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    api_ui_item_common(brna, func);
    parm = brna.def_pointer(func, "properties", "OperatorProperties", "", "Operator properties to fill in");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "label", Some("rna_uiItemL"));
    brna.def_function_ui_description(func, "Item. Displays text and/or icon in the layout.");
    api_ui_item_common(brna, func);
    parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
    func = brna.def_function(srna, "label_multiline", Some("rna_layout_label_multiline"));
    brna.def_function_ui_description(func, "Displays multiline text in the layout.");
    api_ui_item_common(brna, func);
    parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
    parm = brna.def_enum(func, "alignment", rna_enum_text_align, 0, "", "");
    parm = brna.def_property(func, "max_lines", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(parm, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(parm, "", "Maximum number of lines to display, 0 means all");
    func = brna.def_function(srna, "label_markdown", Some("rna_layout_label_markdown"));
    brna.def_function_ui_description(func, "Displays markdown-formatted text in the layout. Only a subset of markdown is supported including headers, lists, bold/italic/code text, links, quotes, horizontal rules.");
    api_ui_item_common_text(brna, func);
    func = brna.def_function(srna, "link", Some("rna_layout_link"));
    brna.def_function_ui_description(func, "Item. Displays a url that can be clicked in the layout.");
    prop = brna.def_string(func, "url", None, 0, "", "");
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    prop = brna.def_string(func, "text", None, 0, "", "Override automatic text of the item");
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    api_ui_item_common_translation(brna, func);
    prop = brna.def_property(func, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_icon_items);
    brna.def_property_ui_text(prop, "Icon", "Override automatic icon of the item");
    parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
    func = brna.def_function(srna, "menu", Some("rna_uiItemM"));
    parm = brna.def_string(func, "menu", None, 0, "", "Identifier of the menu");
    api_ui_item_common(brna, func);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
    func = brna.def_function(srna, "menu_contents", Some("rna_uiItemM_contents"));
    parm = brna.def_string(func, "menu", None, 0, "", "Identifier of the menu");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "popover", Some("rna_uiItemPopoverPanel"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "panel", None, 0, "", "Identifier of the panel");
    api_ui_item_common(brna, func);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
    parm = brna.def_enum(func, "direction", popup_draw_direction_items, 0, "Popup Direction", "The direction in which the popup panel is drawn relative to button position");
    func = brna.def_function(srna, "popover_group", Some("rna_uiItemPopoverPanelFromGroup"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_enum(func, "space_type", rna_enum_space_type_items, 0, "Space Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "region_type", rna_enum_region_type_items, RGN_TYPE_WINDOW, "Region Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "context", None, 0, "", "panel type context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "category", None, 0, "", "panel type category");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "separator", Some("rna_uiItemSeparator"));
    brna.def_function_ui_description(func, "Item. Inserts empty space into the layout between items.");
    brna.def_float(func, "factor", 1.0, 0.0, f32::MAX, "Percentage", "Percentage of width to space (leave unset for default space)", 0.0, f32::MAX);
    brna.def_enum(func, "type", rna_enum_separator_type_items, ui::LayoutSeparatorType::Auto, "Type", "The type of the separator");
    func = brna.def_function(srna, "separator_spacer", Some("rna_uiLayoutSeparatorSpacer"));
    brna.def_function_ui_description(func, "Item. Inserts horizontal spacing empty space into the layout between items.");
    func = brna.def_function(srna, "progress", Some("rna_uiItemProgress"));
    brna.def_function_ui_description(func, "Progress indicator");
    api_ui_item_common_text(brna, func);
    brna.def_float(func, "factor", 0.0, 0.0, 1.0, "Factor", "Amount of progress from 0.0f to 1.0f", 0.0, 1.0);
    brna.def_enum(func, "type", progress_type_items, ui::ButProgressType::Bar, "Type", "The type of progress indicator");
    func = brna.def_function(srna, "context_pointer_set", Some("rna_uiLayoutContextPointerSet"));
    parm = brna.def_string(func, "name", None, 0, "Name", "Name of entry in the context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "data", "AnyType", "", "Pointer to put in context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "context_string_set", Some("rna_uiLayoutContextStringSet"));
    parm = brna.def_string(func, "name", None, 0, "Name", "Name of entry in the context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "value", None, 0, "Value", "String to put in context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_header", Some("template_header"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Inserts common Space header UI (editor type selector)");
    func = brna.def_function(srna, "template_ID", Some("rna_uiTemplateID"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    brna.def_string(func, "new", None, 0, "", "Operator identifier to create a new ID block");
    brna.def_string(func, "open", None, 0, "", "Operator identifier to open a file for creating a new ID block");
    brna.def_string(func, "unlink", None, 0, "", "Operator identifier to unlink the ID block");
    brna.def_enum(func, "filter", id_template_filter_items, ui::TEMPLATE_ID_FILTER_ALL, "", "Optionally limit the items which can be selected");
    brna.def_boolean(func, "live_icon", false, "", "Show preview instead of fixed icon");
    api_ui_item_common_text(brna, func);
    func = brna.def_function(srna, "template_ID_session_uid", Some("rna_ui_template_ID_session_uid"));
    brna.def_function_ui_description(func, "Template ID search menu button for session_uid Int properties");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_enum(func, "id_type", rna_enum_id_type_items, 0, "", "Type of ID to display in the search list");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_ID_preview", Some("template_id_preview"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    brna.def_string(func, "new", None, 0, "", "Operator identifier to create a new ID block");
    brna.def_string(func, "open", None, 0, "", "Operator identifier to open a file for creating a new ID block");
    brna.def_string(func, "unlink", None, 0, "", "Operator identifier to unlink the ID block");
    brna.def_int(func, "rows", 0, 0, INT_MAX, "Number of thumbnail preview rows to display", "", 0, INT_MAX);
    brna.def_int(func, "cols", 0, 0, INT_MAX, "Number of thumbnail preview columns to display", "", 0, INT_MAX);
    brna.def_enum(func, "filter", id_template_filter_items, ui::TEMPLATE_ID_FILTER_ALL, "", "Optionally limit the items which can be selected");
    brna.def_boolean(func, "hide_buttons", false, "", "Show only list, no buttons");
    func = brna.def_function(srna, "template_matrix", Some("template_matrix"));
    brna.def_function_ui_description(func, "Insert a readonly Matrix UI. The UI displays the matrix components - translation, rotation and scale. The **property** argument must be the identifier of an existing 4x4 float vector property of subtype 'MATRIX'.");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_any_ID", Some("rna_uiTemplateAnyID"));
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take property");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "type_property", None, 0, "", "Identifier of property in data giving the type of the ID-blocks to use");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    api_ui_item_common_text(brna, func);
    func = brna.def_function(srna, "template_ID_tabs", Some("template_id_tabs"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    brna.def_string(func, "new", None, 0, "", "Operator identifier to create a new ID block");
    brna.def_string(func, "menu", None, 0, "", "Context menu identifier");
    brna.def_enum(func, "filter", id_template_filter_items, ui::TEMPLATE_ID_FILTER_ALL, "", "Optionally limit the items which can be selected");
    func = brna.def_function(srna, "template_action", Some("rna_uiTemplateAction"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "id", "ID", "", "The data-block for which to select an Action");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_string(func, "new", None, 0, "", "Operator identifier to create a new ID block");
    brna.def_string(func, "unlink", None, 0, "", "Operator identifier to unlink the ID block");
    api_ui_item_common_text(brna, func);
    func = brna.def_function(srna, "template_search", Some("rna_uiTemplateSearch"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "search_data", "AnyType", "", "Data from which to take collection to search in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "search_property", None, 0, "", "Identifier of search collection property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "new", None, 0, "", "Operator identifier to create a new item for the collection");
    brna.def_string(func, "unlink", None, 0, "", "Operator identifier to unlink or delete the active item from the collection");
    api_ui_item_common_text(brna, func);
    func = brna.def_function(srna, "template_search_preview", Some("rna_uiTemplateSearchPreview"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "search_data", "AnyType", "", "Data from which to take collection to search in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "search_property", None, 0, "", "Identifier of search collection property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "new", None, 0, "", "Operator identifier to create a new item for the collection");
    brna.def_string(func, "unlink", None, 0, "", "Operator identifier to unlink or delete the active item from the collection");
    api_ui_item_common_text(brna, func);
    brna.def_int(func, "rows", 0, 0, INT_MAX, "Number of thumbnail preview rows to display", "", 0, INT_MAX);
    brna.def_int(func, "cols", 0, 0, INT_MAX, "Number of thumbnail preview columns to display", "", 0, INT_MAX);
    func = brna.def_function(srna, "template_filepath", Some("rna_uiTemplateFilePath"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Define a file or directory path text widget, with a button to its right to open a filebrowser. Only for String properties with a Filepath or Dirpath subtype.");
    api_ui_item_rna_common(brna, func);
    prop = brna.def_string(func, "open", None, 0, "", "Operator identifier to select a filepath (if unset, the relevant generic path selection operator is used)");
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    prop = brna.def_string(func, "filter_glob", None, 0, "", "If set, controls which file extensions are shown in the filebrowser, for Filepath properties only (e.g. '*.glb;*.gltf')");
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    api_ui_item_common_text(brna, func);
    prop = brna.def_string(func, "placeholder", None, 0, "", "Placeholder text to display in the text widget when no path is set");
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    brna.def_boolean(func, "split_name", false, "", "Edit the parent directory and the file or directory name in separate text widgets");
    func = brna.def_function(srna, "template_path_builder", Some("rna_uiTemplatePathBuilder"));
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take property");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "root", "ID", "", "ID-block from which path is evaluated from");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    api_ui_item_common_text(brna, func);
    func = brna.def_function(srna, "template_modifiers", Some("template_modifiers"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Generates the UI layout for the modifier stack");
    func = brna.def_function(srna, "template_strip_modifiers", Some("template_strip_modifiers"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Generates the UI layout for the strip modifier stack");
    func = brna.def_function(srna, "template_scene_compositor_effects", Some("template_scene_compositor_effects"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Generates the UI layout for the scene compositor effects stack");
    func = brna.def_function(srna, "template_collection_importer", Some("template_collection_importer"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Generates the UI layout for the collection importer");
    func = brna.def_function(srna, "template_collection_exporters", Some("template_collection_exporters"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Generates the UI layout for collection exporters");
    func = brna.def_function(srna, "template_constraints", Some("template_constraints"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Generates the panels for the constraint stack");
    brna.def_boolean(func, "use_bone_constraints", true, "", "Add panels for bone constraints instead of object constraints");
    func = brna.def_function(srna, "template_shaderfx", Some("template_shader_fx"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Generates the panels for the shader effect stack");
    func = brna.def_function(srna, "template_greasepencil_color", Some("template_greasepencil_color_preview"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    brna.def_int(func, "rows", 0, 0, INT_MAX, "Number of thumbnail preview rows to display", "", 0, INT_MAX);
    brna.def_int(func, "cols", 0, 0, INT_MAX, "Number of thumbnail preview columns to display", "", 0, INT_MAX);
    brna.def_float(func, "scale", 1.0, 0.1, 1.5, "Scale of the image thumbnails", "", 0.5, 1.0);
    brna.def_enum(func, "filter", id_template_filter_items, ui::TEMPLATE_ID_FILTER_ALL, "", "Optionally limit the items which can be selected");
    func = brna.def_function(srna, "template_constraint_header", Some("template_constraint_header"));
    brna.def_function_ui_description(func, "Generates the header for constraint panels");
    parm = brna.def_pointer(func, "data", "Constraint", "", "Constraint data");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_preview", Some("template_preview"));
    brna.def_function_ui_description(func, "Item. A preview window for materials, textures, lights or worlds.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "id", "ID", "", "ID data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "show_buttons", true, "", "Show preview buttons?");
    brna.def_pointer(func, "parent", "ID", "", "ID data-block");
    brna.def_pointer(func, "slot", "TextureSlot", "", "Texture slot");
    brna.def_string(func, "preview_id", None, 0, "", "Identifier of this preview widget, if not set the ID type will be used (i.e. all previews of materials without explicit ID will have the same size...).");
    func = brna.def_function(srna, "template_curve_mapping", Some("template_curve_mapping"));
    brna.def_function_ui_description(func, "Item. A curve mapping widget used for e.g falloff curves for lights.");
    api_ui_item_rna_common(brna, func);
    brna.def_enum(func, "type", curve_type_items, 0, "Type", "Type of curves to display");
    brna.def_boolean(func, "levels", false, "", "Show black/white levels");
    brna.def_boolean(func, "brush", false, "", "Show brush options");
    brna.def_boolean(func, "use_negative_slope", false, "", "Use a negative slope by default");
    brna.def_boolean(func, "show_tone", false, "", "Show tone options");
    brna.def_boolean(func, "show_presets", false, "", "Show preset options");
    func = brna.def_function(srna, "template_curveprofile", Some("template_curve_profile"));
    brna.def_function_ui_description(func, "A profile path editor used for custom profiles");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_color_ramp", Some("template_color_ramp"));
    brna.def_function_ui_description(func, "Item. A color ramp widget.");
    api_ui_item_rna_common(brna, func);
    brna.def_boolean(func, "expand", false, "", "Expand button to show more detail");
    func = brna.def_function(srna, "template_icon", Some("template_icon"));
    brna.def_function_ui_description(func, "Display a large icon");
    parm = brna.def_int(func, "icon_value", 0, 0, INT_MAX, "Icon to display", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_float(func, "scale", 1.0, 1.0, 100.0, "Scale", "Scale the icon size (by the button size)", 1.0, 100.0);
    func = brna.def_function(srna, "template_icon_view", Some("template_icon_view"));
    brna.def_function_ui_description(func, "Enum. Large widget showing Icon previews.");
    api_ui_item_rna_common(brna, func);
    brna.def_boolean(func, "show_labels", false, "", "Show enum label in preview buttons");
    brna.def_float(func, "scale", 6.0, 1.0, 100.0, "UI Units", "Scale the button icon size (by the button size)", 1.0, 100.0);
    brna.def_float(func, "scale_popup", 5.0, 1.0, 100.0, "Scale", "Scale the popup icon size (by the button size)", 1.0, 100.0);
    func = brna.def_function(srna, "template_histogram", Some("template_histogram"));
    brna.def_function_ui_description(func, "Item. A histogram widget to analyze image data.");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_waveform", Some("template_waveform"));
    brna.def_function_ui_description(func, "Item. A waveform widget to analyze image data.");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_vectorscope", Some("template_vectorscope"));
    brna.def_function_ui_description(func, "Item. A vectorscope widget to analyze image data.");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_layers", Some("template_layers"));
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "used_layers_data", "AnyType", "", "Data from which to take property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "used_layers_property", None, 0, "", "Identifier of property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "active_layer", 0, 0, INT_MAX, "Active Layer", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "template_color_picker", Some("template_color_picker"));
    brna.def_function_ui_description(func, "Item. A color wheel widget to pick colors.");
    api_ui_item_rna_common(brna, func);
    brna.def_boolean(func, "value_slider", false, "", "Display the value slider to the right of the color wheel");
    brna.def_boolean(func, "lock", false, "", "Lock the color wheel display to value 1.0 regardless of actual color");
    brna.def_boolean(func, "lock_luminosity", false, "", "Keep the color at its original vector length");
    brna.def_boolean(func, "cubic", false, "", "Cubic saturation for picking values close to white");
    func = brna.def_function(srna, "template_palette", Some("template_palette"));
    brna.def_function_ui_description(func, "Item. A palette used to pick colors.");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_image_layers", Some("uiTemplateImageLayers"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "image", "Image", "", "Image data-block to display layers for");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "image_user", "ImageUser", "", "Image user reading from the image");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "template_image", Some("uiTemplateImage"));
    brna.def_function_ui_description(func, "Item(s). User interface for selecting images and their source paths.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "image_user", "ImageUser", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_boolean(func, "compact", false, "", "Use more compact layout");
    brna.def_boolean(func, "multiview", false, "", "Expose Multi-View options");
    func = brna.def_function(srna, "template_image_settings", Some("uiTemplateImageSettings"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "User interface for setting image format options");
    parm = brna.def_pointer(func, "image_settings", "ImageFormatSettings", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_boolean(func, "color_management", false, "", "Show color management settings");
    func = brna.def_function(srna, "template_image_stereo_3d", Some("uiTemplateImageStereo3d"));
    brna.def_function_ui_description(func, "User interface for setting image stereo 3d options");
    parm = brna.def_pointer(func, "stereo_3d_format", "Stereo3dFormat", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_image_views", Some("uiTemplateImageViews"));
    brna.def_function_ui_description(func, "User interface for setting image views output options");
    parm = brna.def_pointer(func, "image_settings", "ImageFormatSettings", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_movieclip", Some("uiTemplateMovieClip"));
    brna.def_function_ui_description(func, "Item(s). User interface for selecting movie clips and their source paths.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    brna.def_boolean(func, "compact", false, "", "Use more compact layout");
    func = brna.def_function(srna, "template_track", Some("uiTemplateTrack"));
    brna.def_function_ui_description(func, "Item. A movie-track widget to preview tracking image.");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_marker", Some("uiTemplateMarker"));
    brna.def_function_ui_description(func, "Item. A widget to control single marker settings.");
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "clip_user", "MovieClipUser", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_pointer(func, "track", "MovieTrackingTrack", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_boolean(func, "compact", false, "", "Use more compact layout");
    func = brna.def_function(srna, "template_movieclip_information", Some("uiTemplateMovieclipInformation"));
    brna.def_function_ui_description(func, "Item. Movie clip information data.");
    api_ui_item_rna_common(brna, func);
    parm = brna.def_pointer(func, "clip_user", "MovieClipUser", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_list", Some("rna_template_list"));
    brna.def_function_ui_description(func, "Item. A list widget to display data, e.g. vertexgroups.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "listtype_name", None, 0, "", "Identifier of the list type to use");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "list_id", None, 0, "", "Identifier of this list widget. Necessary to tell apart different list widgets. Mandatory when using default \"UI_UL_list\" class. If this not an empty string, the uilist gets a custom ID, otherwise it takes the name of the class used to define the uilist (for example, if the class name is \"OBJECT_UL_vgroups\", and list_id is not set by the script, then bl_idname = \"OBJECT_UL_vgroups\")");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "dataptr", "AnyType", "", "Data from which to take the Collection property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "propname", None, 0, "", "Identifier of the Collection property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "active_dataptr", "AnyType", "", "Data from which to take the integer property, index of the active item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "active_propname", None, 0, "", "Identifier of the integer property in active_data, index of the active item");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "item_dyntip_propname", None, 0, "", "Identifier of a string property in items, to use as tooltip content");
    brna.def_int(func, "rows", 5, 0, INT_MAX, "", "Default and minimum number of rows to display", 0, INT_MAX);
    brna.def_int(func, "maxrows", 5, 0, INT_MAX, "", "Default maximum number of rows to display", 0, INT_MAX);
    brna.def_enum(func, "type", rna_enum_uilist_layout_type_items, UILST_LAYOUT_DEFAULT, "Type", "Type of layout to use");
    parm = brna.def_int(func, "columns", 9, 0, INT_MAX, "", "Number of items to display per row, for GRID layout", 0, INT_MAX);
    brna.def_property_deprecated(parm, "Unused but kept for compatibility reasons. Setting the parameter has no effect, there will always be a single column.", 501, 600);
    brna.def_boolean(func, "sort_reverse", false, "", "Display items in reverse order by default");
    brna.def_boolean(func, "sort_lock", false, "", "Lock display order to default value");
    func = brna.def_function(srna, "template_running_jobs", Some("template_running_jobs"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function(srna, "template_operator_search", Some("uiTemplateOperatorSearch"));
    brna.def_function(srna, "template_menu_search", Some("uiTemplateMenuSearch"));
    func = brna.def_function(srna, "template_header_3D_mode", Some("template_header3D_mode"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "");
    func = brna.def_function(srna, "template_edit_mode_selection", Some("uiTemplateEditModeSelection"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Inserts common 3DView Edit modes header UI (selector for selection mode)");
    func = brna.def_function(srna, "template_reports_banner", Some("uiTemplateReportsBanner"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_input_status", Some("uiTemplateInputStatus"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_status_info", Some("uiTemplateStatusInfo"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_node_link", Some("uiTemplateNodeLink"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "ntree", "NodeTree", "", "Node tree containing the node");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "node", "Node", "", "Node owning the socket");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "socket", "NodeSocket", "", "Socket to display the link for");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "template_node_view", Some("uiTemplateNodeView"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "ntree", "NodeTree", "", "Node tree containing the node");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "node", "Node", "", "Node to display");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "socket", "NodeSocket", "", "Socket to display");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "template_node_operator_registration_errors", Some("rna_uiLayout_template_node_operator_registration_errors"));
    parm = brna.def_string(func, "idname", None, 0, "", "");
    func = brna.def_function(srna, "template_node_asset_menu_items", Some("rna_uiLayout_template_node_asset_menu_items"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "catalog_path", None, 0, "", "");
    parm = brna.def_enum(func, "operator", rna_enum_template_node_operator_type, ui::NodeAssetMenuOperatorType::Add, "Operator", "The operator the asset menu will use");
    func = brna.def_function(srna, "template_modifier_asset_menu_items", Some("rna_uiLayout_template_modifier_asset_menu_items"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "catalog_path", None, 0, "", "");
    parm = brna.def_boolean(func, "skip_essentials", false, "", "");
    func = brna.def_function(srna, "template_node_operator_asset_menu_items", Some("rna_uiLayout_template_node_operator_asset_menu_items"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "catalog_path", None, 0, "", "");
    func = brna.def_function(srna, "template_node_operator_asset_root_items", Some("rna_uiLayout_template_node_operator_root_items"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_texture_user", Some("uiTemplateTextureUser"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_keymap_item_properties", Some("uiTemplateKeymapItemProperties"));
    parm = brna.def_pointer(func, "item", "KeyMapItem", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_component_menu", Some("template_component_menu"));
    brna.def_function_ui_description(func, "Item. Display expanded property in a popup menu");
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "name", None, 0, "", "");
    func = brna.def_function(srna, "template_colorspace_settings", Some("template_colorspace_settings"));
    brna.def_function_ui_description(func, "Item. A widget to control input color space settings.");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_colormanaged_view_settings", Some("template_colormanaged_view_settings"));
    brna.def_function_ui_description(func, "Item. A widget to control color managed view settings.");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_node_socket", Some("template_node_socket"));
    brna.def_function_ui_description(func, "Node Socket Icon");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_float_array(func, "color", 4, node_socket_color_default, 0.0, 1.0, "Color", "", 0.0, 1.0);
    func = brna.def_function(srna, "template_cache_file", Some("rna_template_cache_file"));
    brna.def_function_ui_description(func, "Item(s). User interface for selecting cache files and their source paths");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_cache_file_velocity", Some("rna_template_cache_file_velocity"));
    brna.def_function_ui_description(func, "Show cache files velocity properties");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_cache_file_time_settings", Some("rna_template_cache_file_time_settings"));
    brna.def_function_ui_description(func, "Show cache files time settings");
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_cache_file_layers", Some("rna_template_uilist_flags"));
    brna.def_function_ui_description(func, "Show cache files override layers properties");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_recent_files", Some("rna_uiTemplateRecentFiles"));
    brna.def_function_ui_description(func, "Show list of recently saved .blend files, with active project files first");
    brna.def_int(func, "rows", 6, 1, INT_MAX, "", "Maximum number of items to show", 1, INT_MAX);
    brna.def_enum(func, "filter", recent_files_filter_items, ui::RecentFilesFilter::All, "", "Files to show, with rows distributed as if showing all files");
    brna.def_float_factor(func, "project_ratio", 0.5, 0.0, 1.0, "", "Ratio of rows reserved for project files, relative to other recent files", 0.0, 1.0);
    parm = brna.def_int(func, "found", 0, 0, INT_MAX, "", "Number of items drawn", 0, INT_MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "template_recent_projects", Some("template_recent_projects"));
    brna.def_function_ui_description(func, "Show list of recently opened projects");
    brna.def_int(func, "rows", 6, 1, INT_MAX, "", "Maximum number of items to show", 1, INT_MAX);
    parm = brna.def_int(func, "found", 0, 0, INT_MAX, "", "Number of items drawn", 0, INT_MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "template_project_splash", Some("template_project_splash"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Show the splash artwork of the active project, with buttons to set and clear it");
    func = brna.def_function(srna, "template_file_select_path", Some("template_file_select_path"));
    brna.def_function_ui_description(func, "Item. A text button to set the active file browser path.");
    parm = brna.def_pointer(func, "params", "FileSelectParams", "", "File browser parameters whose path is edited");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_event_from_keymap_item", Some("rna_template_event_from_keymap_item"));
    brna.def_function_ui_description(func, "Display keymap item as icons/text");
    parm = brna.def_property(func, "item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "KeyMapItem");
    brna.def_property_ui_text(parm, "Item", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    api_ui_item_common_text(brna, func);
    func = brna.def_function(srna, "template_light_linking_collection", Some("template_light_linking_collection"));
    brna.def_function_ui_description(func, "Visualization of a content of a light linking collection");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "context_layout", "UILayout", "", "Layout to set active list element as context properties");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    api_ui_item_rna_common(brna, func);
    func = brna.def_function(srna, "template_bone_collection_tree", Some("template_bone_collection_tree"));
    brna.def_function_ui_description(func, "Show bone collections tree");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_project_asset_libraries_tree", Some("template_project_asset_libraries_tree"));
    brna.def_function_ui_description(func, "Show current project's asset library tree");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_grease_pencil_layer_tree", Some("template_grease_pencil_layer_tree"));
    brna.def_function_ui_description(func, "View of the active Grease Pencil layer tree");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "template_node_tree_interface", Some("template_tree_interface"));
    brna.def_function_ui_description(func, "Show a node tree interface");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "interface", "NodeTreeInterface", "Node Tree Interface", "Interface of a node tree to display");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_node_inputs", Some("template_node_inputs"));
    brna.def_function_ui_description(func, "Show a node settings and input socket values");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "node", "Node", "Node", "Display inputs of this node");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_compositor_strip_inputs", Some("template_compositor_strip_inputs"));
    brna.def_function_ui_description(func, "Show the compositor node group input values for a compositor effect strip");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "strip", "Strip", "Strip", "Compositor effect strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "template_asset_shelf_popover", Some("rna_uiTemplateAssetShelfPopover"));
    brna.def_function_ui_description(func, "Create a button to open an asset shelf in a popover");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "asset_shelf", None, 0, "", "Identifier of the asset shelf to display (``bl_idname``)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "name", None, 0, "", "Optional name to indicate the active asset");
    brna.def_property_clear_flag(parm, PROP_NEVER_NULL);
    parm = brna.def_property(func, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_icon_items);
    brna.def_property_ui_text(parm, "Icon", "Override automatic icon of the item");
    parm = brna.def_property(func, "icon_value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Icon Value", "Override automatic icon of the item");
    func = brna.def_function(srna, "template_popup_confirm", Some("rna_uiTemplatePopupConfirm"));
    api_ui_item_op_common(brna, func);
    parm = brna.def_string(func, "cancel_text", None, 0, "", "Optional text to use for the cancel, not shown when an empty string");
    brna.def_boolean(func, "cancel_default", false, "", "Cancel button by default");
    brna.def_function_ui_description(func, "Add confirm & cancel buttons into a popup which will close the popup when pressed");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "properties", "OperatorProperties", "", "Operator properties to fill in");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "template_shape_key_tree", Some("ed::object::shapekey::template_tree"));
    brna.def_function_ui_description(func, "Shape Key tree view");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
}
