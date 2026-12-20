// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Every icon's name, kind and picture (from editors/include/UI_icons.hh and
//! release/datafiles/icons_svg, v5.3.1). Written by tools/make_icons.py; don't edit.

use crate::icons::{Icon, Kind};

/// Every icon by its name.
#[rustfmt::skip]
#[allow(missing_docs)]
impl Icon {
    pub const NONE: Icon = Icon(0);
    pub const CHAR_NOTDEF: Icon = Icon(1);
    pub const CHAR_REPLACEMENT: Icon = Icon(2);
    pub const NOT_FOUND: Icon = Icon(3);
    pub const BLANK1: Icon = Icon(4);
    pub const AUTOMERGE_OFF: Icon = Icon(5);
    pub const AUTOMERGE_ON: Icon = Icon(6);
    pub const CHECKBOX_DEHLT: Icon = Icon(7);
    pub const CHECKBOX_HLT: Icon = Icon(8);
    pub const CLIPUV_DEHLT: Icon = Icon(9);
    pub const CLIPUV_HLT: Icon = Icon(10);
    pub const DECORATE_UNLOCKED: Icon = Icon(11);
    pub const DECORATE_LOCKED: Icon = Icon(12);
    pub const FAKE_USER_OFF: Icon = Icon(13);
    pub const FAKE_USER_ON: Icon = Icon(14);
    pub const HIDE_ON: Icon = Icon(15);
    pub const HIDE_OFF: Icon = Icon(16);
    pub const INDIRECT_ONLY_OFF: Icon = Icon(17);
    pub const INDIRECT_ONLY_ON: Icon = Icon(18);
    pub const ONIONSKIN_OFF: Icon = Icon(19);
    pub const ONIONSKIN_ON: Icon = Icon(20);
    pub const UNPINNED: Icon = Icon(21);
    pub const PINNED: Icon = Icon(22);
    pub const RADIOBUT_OFF: Icon = Icon(23);
    pub const RADIOBUT_ON: Icon = Icon(24);
    pub const RECORD_OFF: Icon = Icon(25);
    pub const RECORD_ON: Icon = Icon(26);
    pub const RESTRICT_RENDER_ON: Icon = Icon(27);
    pub const RESTRICT_RENDER_OFF: Icon = Icon(28);
    pub const RESTRICT_SELECT_ON: Icon = Icon(29);
    pub const RESTRICT_SELECT_OFF: Icon = Icon(30);
    pub const RESTRICT_VIEW_ON: Icon = Icon(31);
    pub const RESTRICT_VIEW_OFF: Icon = Icon(32);
    pub const RIGHTARROW: Icon = Icon(33);
    pub const DOWNARROW_HLT: Icon = Icon(34);
    pub const SELECT_INTERSECT: Icon = Icon(35);
    pub const SELECT_DIFFERENCE: Icon = Icon(36);
    pub const SNAP_OFF: Icon = Icon(37);
    pub const SNAP_ON: Icon = Icon(38);
    pub const PLAYHEAD_SNAP_OFF: Icon = Icon(39);
    pub const PLAYHEAD_SNAP_ON: Icon = Icon(40);
    pub const UNLOCKED: Icon = Icon(41);
    pub const LOCKED: Icon = Icon(42);
    pub const VIS_SEL_11: Icon = Icon(43);
    pub const VIS_SEL_10: Icon = Icon(44);
    pub const VIS_SEL_01: Icon = Icon(45);
    pub const VIS_SEL_00: Icon = Icon(46);
    pub const CANCEL: Icon = Icon(47);
    pub const ERROR: Icon = Icon(48);
    pub const QUESTION: Icon = Icon(49);
    pub const STATUS_ERROR: Icon = Icon(50);
    pub const STATUS_ERROR_FILLED: Icon = Icon(51);
    pub const STATUS_INFO: Icon = Icon(52);
    pub const STATUS_INFO_FILLED: Icon = Icon(53);
    pub const STATUS_WARNING: Icon = Icon(54);
    pub const STATUS_WARNING_FILLED: Icon = Icon(55);
    pub const ADD: Icon = Icon(56);
    pub const ARROW_LEFTRIGHT: Icon = Icon(57);
    pub const AUTO: Icon = Icon(58);
    pub const BLENDER: Icon = Icon(59);
    pub const BORDERMOVE: Icon = Icon(60);
    pub const BRUSHES_ALL: Icon = Icon(61);
    pub const CHECKMARK: Icon = Icon(62);
    pub const COLLAPSEMENU: Icon = Icon(63);
    pub const COLLECTION_NEW: Icon = Icon(64);
    pub const COLOR: Icon = Icon(65);
    pub const COPY_ID: Icon = Icon(66);
    pub const DISCLOSURE_TRI_DOWN: Icon = Icon(67);
    pub const DISCLOSURE_TRI_RIGHT: Icon = Icon(68);
    pub const DOT: Icon = Icon(69);
    pub const DRIVER_DISTANCE: Icon = Icon(70);
    pub const DRIVER_ROTATIONAL_DIFFERENCE: Icon = Icon(71);
    pub const DRIVER_TRANSFORM: Icon = Icon(72);
    pub const DUPLICATE: Icon = Icon(73);
    pub const EYEDROPPER: Icon = Icon(74);
    pub const FCURVE_SNAPSHOT: Icon = Icon(75);
    pub const FILE_NEW: Icon = Icon(76);
    pub const FILE_TICK: Icon = Icon(77);
    pub const FREEZE: Icon = Icon(78);
    pub const FULLSCREEN_ENTER: Icon = Icon(79);
    pub const FULLSCREEN_EXIT: Icon = Icon(80);
    pub const GHOST_DISABLED: Icon = Icon(81);
    pub const GHOST_ENABLED: Icon = Icon(82);
    pub const GRIP: Icon = Icon(83);
    pub const GRIP_V: Icon = Icon(84);
    pub const GRIP_CORNER_BOTTOM_RIGHT: Icon = Icon(85);
    pub const HAND: Icon = Icon(86);
    pub const HELP: Icon = Icon(87);
    pub const LINKED: Icon = Icon(88);
    pub const MENU_PANEL: Icon = Icon(89);
    pub const NODE_SEL: Icon = Icon(90);
    pub const NODE: Icon = Icon(91);
    pub const OBJECT_HIDDEN: Icon = Icon(92);
    pub const OPTIONS: Icon = Icon(93);
    pub const PANEL_CLOSE: Icon = Icon(94);
    pub const PLUGIN: Icon = Icon(95);
    pub const PLUS: Icon = Icon(96);
    pub const PRESET_NEW: Icon = Icon(97);
    pub const PROJECT: Icon = Icon(98);
    pub const QUIT: Icon = Icon(99);
    pub const RECOVER_LAST: Icon = Icon(100);
    pub const REMOVE: Icon = Icon(101);
    pub const RIGHTARROW_THIN: Icon = Icon(102);
    pub const SCREEN_BACK: Icon = Icon(103);
    pub const STATUSBAR: Icon = Icon(104);
    pub const STYLUS_PRESSURE: Icon = Icon(105);
    pub const THREE_DOTS: Icon = Icon(106);
    pub const TOPBAR: Icon = Icon(107);
    pub const TRASH: Icon = Icon(108);
    pub const TRIA_DOWN: Icon = Icon(109);
    pub const TRIA_LEFT: Icon = Icon(110);
    pub const TRIA_RIGHT: Icon = Icon(111);
    pub const TRIA_UP: Icon = Icon(112);
    pub const UNLINKED: Icon = Icon(113);
    pub const URL: Icon = Icon(114);
    pub const VIEWZOOM: Icon = Icon(115);
    pub const WINDOW: Icon = Icon(116);
    pub const WORKSPACE: Icon = Icon(117);
    pub const X: Icon = Icon(118);
    pub const ZOOM_ALL: Icon = Icon(119);
    pub const ZOOM_IN: Icon = Icon(120);
    pub const ZOOM_OUT: Icon = Icon(121);
    pub const ZOOM_PREVIOUS: Icon = Icon(122);
    pub const ZOOM_SELECTED: Icon = Icon(123);
    pub const MODIFIER: Icon = Icon(124);
    pub const PARTICLES: Icon = Icon(125);
    pub const PHYSICS: Icon = Icon(126);
    pub const SHADERFX: Icon = Icon(127);
    pub const SPEAKER: Icon = Icon(128);
    pub const OUTPUT: Icon = Icon(129);
    pub const SCENE: Icon = Icon(130);
    pub const TOOL_SETTINGS: Icon = Icon(131);
    pub const LIGHT: Icon = Icon(132);
    pub const MATERIAL: Icon = Icon(133);
    pub const TEXTURE: Icon = Icon(134);
    pub const WORLD: Icon = Icon(135);
    pub const ANIM: Icon = Icon(136);
    pub const SCRIPT: Icon = Icon(137);
    pub const GEOMETRY_NODES: Icon = Icon(138);
    pub const TEXT: Icon = Icon(139);
    pub const ACTION: Icon = Icon(140);
    pub const ASSET_MANAGER: Icon = Icon(141);
    pub const CONSOLE: Icon = Icon(142);
    pub const FILEBROWSER: Icon = Icon(143);
    pub const GEOMETRY_SET: Icon = Icon(144);
    pub const GRAPH: Icon = Icon(145);
    pub const IMAGE: Icon = Icon(146);
    pub const INFO: Icon = Icon(147);
    pub const NLA: Icon = Icon(148);
    pub const NODE_COMPOSITING: Icon = Icon(149);
    pub const NODE_MATERIAL: Icon = Icon(150);
    pub const NODE_TEXTURE: Icon = Icon(151);
    pub const NODETREE: Icon = Icon(152);
    pub const OUTLINER: Icon = Icon(153);
    pub const PREFERENCES: Icon = Icon(154);
    pub const PROPERTIES: Icon = Icon(155);
    pub const SEQUENCE: Icon = Icon(156);
    pub const SOUND: Icon = Icon(157);
    pub const SPREADSHEET: Icon = Icon(158);
    pub const TIME: Icon = Icon(159);
    pub const TRACKER: Icon = Icon(160);
    pub const UV: Icon = Icon(161);
    pub const VIEW3D: Icon = Icon(162);
    pub const EDITMODE_HLT: Icon = Icon(163);
    pub const OBJECT_DATAMODE: Icon = Icon(164);
    pub const PARTICLEMODE: Icon = Icon(165);
    pub const POSE_HLT: Icon = Icon(166);
    pub const SCULPTMODE_HLT: Icon = Icon(167);
    pub const TPAINT_HLT: Icon = Icon(168);
    pub const UV_DATA: Icon = Icon(169);
    pub const VPAINT_HLT: Icon = Icon(170);
    pub const WPAINT_HLT: Icon = Icon(171);
    pub const TRACKER_DATA: Icon = Icon(172);
    pub const TRACKING_BACKWARDS_SINGLE: Icon = Icon(173);
    pub const TRACKING_BACKWARDS: Icon = Icon(174);
    pub const TRACKING_CLEAR_BACKWARDS: Icon = Icon(175);
    pub const TRACKING_CLEAR_FORWARDS: Icon = Icon(176);
    pub const TRACKING_FORWARDS_SINGLE: Icon = Icon(177);
    pub const TRACKING_FORWARDS: Icon = Icon(178);
    pub const TRACKING_REFINE_BACKWARDS: Icon = Icon(179);
    pub const TRACKING_REFINE_FORWARDS: Icon = Icon(180);
    pub const TRACKING: Icon = Icon(181);
    pub const GROUP: Icon = Icon(182);
    pub const CONSTRAINT_BONE: Icon = Icon(183);
    pub const CONSTRAINT: Icon = Icon(184);
    pub const ARMATURE_DATA: Icon = Icon(185);
    pub const BONE_DATA: Icon = Icon(186);
    pub const CAMERA_DATA: Icon = Icon(187);
    pub const CURVE_DATA: Icon = Icon(188);
    pub const EMPTY_DATA: Icon = Icon(189);
    pub const FONT_DATA: Icon = Icon(190);
    pub const LATTICE_DATA: Icon = Icon(191);
    pub const LIGHT_DATA: Icon = Icon(192);
    pub const MESH_DATA: Icon = Icon(193);
    pub const META_DATA: Icon = Icon(194);
    pub const PARTICLE_DATA: Icon = Icon(195);
    pub const SHAPEKEY_DATA: Icon = Icon(196);
    pub const SURFACE_DATA: Icon = Icon(197);
    pub const OBJECT_DATA: Icon = Icon(198);
    pub const RENDER_RESULT: Icon = Icon(199);
    pub const RENDERLAYERS: Icon = Icon(200);
    pub const SCENE_DATA: Icon = Icon(201);
    pub const BRUSH_DATA: Icon = Icon(202);
    pub const IMAGE_DATA: Icon = Icon(203);
    pub const LINE_DATA: Icon = Icon(204);
    pub const MATERIAL_DATA: Icon = Icon(205);
    pub const TEXTURE_DATA: Icon = Icon(206);
    pub const WORLD_DATA: Icon = Icon(207);
    pub const ANIM_DATA: Icon = Icon(208);
    pub const BOIDS: Icon = Icon(209);
    pub const CAMERA_STEREO: Icon = Icon(210);
    pub const COMMUNITY: Icon = Icon(211);
    pub const FACE_MAPS: Icon = Icon(212);
    pub const FCURVE: Icon = Icon(213);
    pub const FILE: Icon = Icon(214);
    pub const GREASEPENCIL: Icon = Icon(215);
    pub const GREASEPENCIL_LAYER_GROUP: Icon = Icon(216);
    pub const GROUP_BONE: Icon = Icon(217);
    pub const GROUP_UVS: Icon = Icon(218);
    pub const GROUP_VCOL: Icon = Icon(219);
    pub const GROUP_VERTEX: Icon = Icon(220);
    pub const LIBRARY_DATA_BROKEN: Icon = Icon(221);
    pub const LIBRARY_DATA_DIRECT: Icon = Icon(222);
    pub const LIBRARY_DATA_OVERRIDE: Icon = Icon(223);
    pub const ORPHAN_DATA: Icon = Icon(224);
    pub const PACKAGE: Icon = Icon(225);
    pub const PRESET: Icon = Icon(226);
    pub const RENDER_ANIMATION: Icon = Icon(227);
    pub const RENDER_STILL: Icon = Icon(228);
    pub const RNA: Icon = Icon(229);
    pub const STRANDS: Icon = Icon(230);
    pub const UGLYPACKAGE: Icon = Icon(231);
    pub const GP_DRAW_STROKE: Icon = Icon(232);
    pub const GP_DRAW_FILL: Icon = Icon(233);
    pub const GP_DRAW_BOTH: Icon = Icon(234);
    pub const GP_CYCLIC_STROKE: Icon = Icon(235);
    pub const MOUSE_LMB: Icon = Icon(236);
    pub const MOUSE_MMB: Icon = Icon(237);
    pub const MOUSE_RMB: Icon = Icon(238);
    pub const MOUSE_MMB_SCROLL: Icon = Icon(239);
    pub const MOUSE_LMB_2X: Icon = Icon(240);
    pub const MOUSE_MOVE: Icon = Icon(241);
    pub const MOUSE_LMB_DRAG: Icon = Icon(242);
    pub const MOUSE_MMB_DRAG: Icon = Icon(243);
    pub const MOUSE_RMB_DRAG: Icon = Icon(244);
    pub const DECORATE_ANIMATE: Icon = Icon(245);
    pub const DECORATE_DRIVER: Icon = Icon(246);
    pub const DECORATE_KEYFRAME: Icon = Icon(247);
    pub const DECORATE_LIBRARY_OVERRIDE: Icon = Icon(248);
    pub const DECORATE_LINKED: Icon = Icon(249);
    pub const DECORATE_OVERRIDE: Icon = Icon(250);
    pub const DECORATE: Icon = Icon(251);
    pub const OUTLINER_COLLECTION: Icon = Icon(252);
    pub const COLLECTION_COLOR_01: Icon = Icon(253);
    pub const COLLECTION_COLOR_02: Icon = Icon(254);
    pub const COLLECTION_COLOR_03: Icon = Icon(255);
    pub const COLLECTION_COLOR_04: Icon = Icon(256);
    pub const COLLECTION_COLOR_05: Icon = Icon(257);
    pub const COLLECTION_COLOR_06: Icon = Icon(258);
    pub const COLLECTION_COLOR_07: Icon = Icon(259);
    pub const COLLECTION_COLOR_08: Icon = Icon(260);
    pub const CURVES_DATA: Icon = Icon(261);
    pub const OUTLINER_DATA_ARMATURE: Icon = Icon(262);
    pub const OUTLINER_DATA_CAMERA: Icon = Icon(263);
    pub const OUTLINER_DATA_CURVE: Icon = Icon(264);
    pub const OUTLINER_DATA_CURVES: Icon = Icon(265);
    pub const OUTLINER_DATA_EMPTY: Icon = Icon(266);
    pub const OUTLINER_DATA_FONT: Icon = Icon(267);
    pub const OUTLINER_DATA_GP_LAYER: Icon = Icon(268);
    pub const OUTLINER_DATA_GREASEPENCIL: Icon = Icon(269);
    pub const OUTLINER_DATA_LATTICE: Icon = Icon(270);
    pub const OUTLINER_DATA_LIGHT: Icon = Icon(271);
    pub const OUTLINER_DATA_LIGHTPROBE: Icon = Icon(272);
    pub const OUTLINER_DATA_MESH: Icon = Icon(273);
    pub const OUTLINER_DATA_META: Icon = Icon(274);
    pub const OUTLINER_DATA_POINTCLOUD: Icon = Icon(275);
    pub const OUTLINER_DATA_SPEAKER: Icon = Icon(276);
    pub const OUTLINER_DATA_SURFACE: Icon = Icon(277);
    pub const OUTLINER_DATA_VOLUME: Icon = Icon(278);
    pub const POINTCLOUD_DATA: Icon = Icon(279);
    pub const POINTCLOUD_POINT: Icon = Icon(280);
    pub const VOLUME_DATA: Icon = Icon(281);
    pub const OUTLINER_OB_ARMATURE: Icon = Icon(282);
    pub const OUTLINER_OB_CAMERA: Icon = Icon(283);
    pub const OUTLINER_OB_CURVE: Icon = Icon(284);
    pub const OUTLINER_OB_CURVES: Icon = Icon(285);
    pub const OUTLINER_OB_EMPTY: Icon = Icon(286);
    pub const OUTLINER_OB_FONT: Icon = Icon(287);
    pub const OUTLINER_OB_FORCE_FIELD: Icon = Icon(288);
    pub const OUTLINER_OB_GREASEPENCIL: Icon = Icon(289);
    pub const OUTLINER_OB_GROUP_INSTANCE: Icon = Icon(290);
    pub const OUTLINER_OB_IMAGE: Icon = Icon(291);
    pub const OUTLINER_OB_LATTICE: Icon = Icon(292);
    pub const OUTLINER_OB_LIGHT: Icon = Icon(293);
    pub const OUTLINER_OB_LIGHTPROBE: Icon = Icon(294);
    pub const OUTLINER_OB_MESH: Icon = Icon(295);
    pub const OUTLINER_OB_META: Icon = Icon(296);
    pub const OUTLINER_OB_POINTCLOUD: Icon = Icon(297);
    pub const OUTLINER_OB_SPEAKER: Icon = Icon(298);
    pub const OUTLINER_OB_SURFACE: Icon = Icon(299);
    pub const OUTLINER_OB_VOLUME: Icon = Icon(300);
    pub const GP_MULTIFRAME_EDITING: Icon = Icon(301);
    pub const GP_ONLY_SELECTED: Icon = Icon(302);
    pub const GP_SELECT_BETWEEN_STROKES: Icon = Icon(303);
    pub const GP_SELECT_POINTS: Icon = Icon(304);
    pub const GP_SELECT_STROKES: Icon = Icon(305);
    pub const HOLDOUT_OFF: Icon = Icon(306);
    pub const HOLDOUT_ON: Icon = Icon(307);
    pub const MODIFIER_OFF: Icon = Icon(308);
    pub const MODIFIER_ON: Icon = Icon(309);
    pub const RESTRICT_COLOR_OFF: Icon = Icon(310);
    pub const RESTRICT_COLOR_ON: Icon = Icon(311);
    pub const RESTRICT_INSTANCED_OFF: Icon = Icon(312);
    pub const RESTRICT_INSTANCED_ON: Icon = Icon(313);
    pub const LIGHT_AREA: Icon = Icon(314);
    pub const LIGHT_HEMI: Icon = Icon(315);
    pub const LIGHT_POINT: Icon = Icon(316);
    pub const LIGHT_SPOT: Icon = Icon(317);
    pub const LIGHT_SUN: Icon = Icon(318);
    pub const LIGHTPROBE_PLANE: Icon = Icon(319);
    pub const LIGHTPROBE_SPHERE: Icon = Icon(320);
    pub const LIGHTPROBE_VOLUME: Icon = Icon(321);
    pub const COLOR_BLUE: Icon = Icon(322);
    pub const COLOR_GREEN: Icon = Icon(323);
    pub const COLOR_RED: Icon = Icon(324);
    pub const CONE: Icon = Icon(325);
    pub const CUBE: Icon = Icon(326);
    pub const CURVE_BEZCIRCLE: Icon = Icon(327);
    pub const CURVE_BEZCURVE: Icon = Icon(328);
    pub const CURVE_NCIRCLE: Icon = Icon(329);
    pub const CURVE_NCURVE: Icon = Icon(330);
    pub const CURVE_PATH: Icon = Icon(331);
    pub const CURVES: Icon = Icon(332);
    pub const EMPTY_ARROWS: Icon = Icon(333);
    pub const EMPTY_AXIS: Icon = Icon(334);
    pub const EMPTY_SINGLE_ARROW: Icon = Icon(335);
    pub const MESH_CAPSULE: Icon = Icon(336);
    pub const MESH_CIRCLE: Icon = Icon(337);
    pub const MESH_CONE: Icon = Icon(338);
    pub const MESH_CUBE: Icon = Icon(339);
    pub const MESH_CYLINDER: Icon = Icon(340);
    pub const MESH_GRID: Icon = Icon(341);
    pub const MESH_ICOSPHERE: Icon = Icon(342);
    pub const MESH_MONKEY: Icon = Icon(343);
    pub const MESH_PLANE: Icon = Icon(344);
    pub const MESH_TORUS: Icon = Icon(345);
    pub const MESH_UVSPHERE: Icon = Icon(346);
    pub const MESH_QUADSPHERE: Icon = Icon(347);
    pub const META_BALL: Icon = Icon(348);
    pub const META_CAPSULE: Icon = Icon(349);
    pub const META_CUBE: Icon = Icon(350);
    pub const META_ELLIPSOID: Icon = Icon(351);
    pub const META_PLANE: Icon = Icon(352);
    pub const MONKEY: Icon = Icon(353);
    pub const SPHERE: Icon = Icon(354);
    pub const STROKE: Icon = Icon(355);
    pub const SURFACE_NCIRCLE: Icon = Icon(356);
    pub const SURFACE_NCURVE: Icon = Icon(357);
    pub const SURFACE_NCYLINDER: Icon = Icon(358);
    pub const SURFACE_NSPHERE: Icon = Icon(359);
    pub const SURFACE_NSURFACE: Icon = Icon(360);
    pub const SURFACE_NTORUS: Icon = Icon(361);
    pub const TRIA_DOWN_BAR: Icon = Icon(362);
    pub const TRIA_LEFT_BAR: Icon = Icon(363);
    pub const TRIA_RIGHT_BAR: Icon = Icon(364);
    pub const TRIA_UP_BAR: Icon = Icon(365);
    pub const AREA_DOCK: Icon = Icon(366);
    pub const AREA_JOIN_DOWN: Icon = Icon(367);
    pub const AREA_JOIN_LEFT: Icon = Icon(368);
    pub const AREA_JOIN_UP: Icon = Icon(369);
    pub const AREA_JOIN: Icon = Icon(370);
    pub const AREA_SWAP: Icon = Icon(371);
    pub const FORCE_BOID: Icon = Icon(372);
    pub const FORCE_CHARGE: Icon = Icon(373);
    pub const FORCE_CURVE: Icon = Icon(374);
    pub const FORCE_DRAG: Icon = Icon(375);
    pub const FORCE_FLUIDFLOW: Icon = Icon(376);
    pub const FORCE_FORCE: Icon = Icon(377);
    pub const FORCE_HARMONIC: Icon = Icon(378);
    pub const FORCE_LENNARDJONES: Icon = Icon(379);
    pub const FORCE_MAGNETIC: Icon = Icon(380);
    pub const FORCE_TEXTURE: Icon = Icon(381);
    pub const FORCE_TURBULENCE: Icon = Icon(382);
    pub const FORCE_VORTEX: Icon = Icon(383);
    pub const FORCE_WIND: Icon = Icon(384);
    pub const IMAGE_BACKGROUND: Icon = Icon(385);
    pub const IMAGE_PLANE: Icon = Icon(386);
    pub const IMAGE_REFERENCE: Icon = Icon(387);
    pub const RENDER_SWAP_DIMENSIONS: Icon = Icon(388);
    pub const RIGID_BODY_CONSTRAINT: Icon = Icon(389);
    pub const RIGID_BODY: Icon = Icon(390);
    pub const SPLIT_HORIZONTAL: Icon = Icon(391);
    pub const SPLIT_VERTICAL: Icon = Icon(392);
    pub const ANCHOR_BOTTOM: Icon = Icon(393);
    pub const ANCHOR_CENTER: Icon = Icon(394);
    pub const ANCHOR_LEFT: Icon = Icon(395);
    pub const ANCHOR_RIGHT: Icon = Icon(396);
    pub const ANCHOR_TOP: Icon = Icon(397);
    pub const NODE_CORNER: Icon = Icon(398);
    pub const NODE_INSERT_OFF: Icon = Icon(399);
    pub const NODE_INSERT_ON: Icon = Icon(400);
    pub const NODE_SIDE: Icon = Icon(401);
    pub const NODE_TOP: Icon = Icon(402);
    pub const SELECT_EXTEND: Icon = Icon(403);
    pub const SELECT_SET: Icon = Icon(404);
    pub const SELECT_SUBTRACT: Icon = Icon(405);
    pub const ALIGN_BOTTOM: Icon = Icon(406);
    pub const ALIGN_CENTER: Icon = Icon(407);
    pub const ALIGN_FLUSH: Icon = Icon(408);
    pub const ALIGN_JUSTIFY: Icon = Icon(409);
    pub const ALIGN_LEFT: Icon = Icon(410);
    pub const ALIGN_MIDDLE: Icon = Icon(411);
    pub const ALIGN_RIGHT: Icon = Icon(412);
    pub const ALIGN_TOP: Icon = Icon(413);
    pub const BOLD: Icon = Icon(414);
    pub const ITALIC: Icon = Icon(415);
    pub const LINENUMBERS_OFF: Icon = Icon(416);
    pub const LINENUMBERS_ON: Icon = Icon(417);
    pub const SCRIPTPLUGINS: Icon = Icon(418);
    pub const SMALL_CAPS: Icon = Icon(419);
    pub const SYNTAX_OFF: Icon = Icon(420);
    pub const SYNTAX_ON: Icon = Icon(421);
    pub const UNDERLINE: Icon = Icon(422);
    pub const WORDWRAP_OFF: Icon = Icon(423);
    pub const WORDWRAP_ON: Icon = Icon(424);
    pub const CON_ACTION: Icon = Icon(425);
    pub const CON_ARMATURE: Icon = Icon(426);
    pub const CON_GEOMETRYATTRIBUTE: Icon = Icon(427);
    pub const CON_CAMERASOLVER: Icon = Icon(428);
    pub const CON_CHILDOF: Icon = Icon(429);
    pub const CON_CLAMPTO: Icon = Icon(430);
    pub const CON_DISTLIMIT: Icon = Icon(431);
    pub const CON_FLOOR: Icon = Icon(432);
    pub const CON_FOLLOWPATH: Icon = Icon(433);
    pub const CON_FOLLOWTRACK: Icon = Icon(434);
    pub const CON_KINEMATIC: Icon = Icon(435);
    pub const CON_LOCKTRACK: Icon = Icon(436);
    pub const CON_LOCLIKE: Icon = Icon(437);
    pub const CON_LOCLIMIT: Icon = Icon(438);
    pub const CON_OBJECTSOLVER: Icon = Icon(439);
    pub const CON_PIVOT: Icon = Icon(440);
    pub const CON_ROTLIKE: Icon = Icon(441);
    pub const CON_ROTLIMIT: Icon = Icon(442);
    pub const CON_SAMEVOL: Icon = Icon(443);
    pub const CON_SHRINKWRAP: Icon = Icon(444);
    pub const CON_SIZELIKE: Icon = Icon(445);
    pub const CON_SIZELIMIT: Icon = Icon(446);
    pub const CON_SPLINEIK: Icon = Icon(447);
    pub const CON_STRETCHTO: Icon = Icon(448);
    pub const CON_TRACKTO: Icon = Icon(449);
    pub const CON_TRANSFORM_CACHE: Icon = Icon(450);
    pub const CON_TRANSFORM: Icon = Icon(451);
    pub const CON_TRANSLIKE: Icon = Icon(452);
    pub const HOOK: Icon = Icon(453);
    pub const MOD_ARMATURE: Icon = Icon(454);
    pub const MOD_ARRAY: Icon = Icon(455);
    pub const MOD_BEVEL: Icon = Icon(456);
    pub const MOD_BOOLEAN: Icon = Icon(457);
    pub const MOD_BUILD: Icon = Icon(458);
    pub const MOD_CAST: Icon = Icon(459);
    pub const MOD_CLOTH: Icon = Icon(460);
    pub const MOD_CURVE: Icon = Icon(461);
    pub const MOD_CURVE_TO_TUBE: Icon = Icon(462);
    pub const MOD_DASH: Icon = Icon(463);
    pub const MOD_DATA_TRANSFER: Icon = Icon(464);
    pub const MOD_DECIM: Icon = Icon(465);
    pub const MOD_DISPLACE: Icon = Icon(466);
    pub const MOD_DYNAMICPAINT: Icon = Icon(467);
    pub const MOD_EDGESPLIT: Icon = Icon(468);
    pub const MOD_ENVELOPE: Icon = Icon(469);
    pub const MOD_EXPLODE: Icon = Icon(470);
    pub const MOD_FLUID: Icon = Icon(471);
    pub const MOD_FLUIDSIM: Icon = Icon(472);
    pub const MOD_HUE_SATURATION: Icon = Icon(473);
    pub const MOD_INSTANCE: Icon = Icon(474);
    pub const MOD_LATTICE: Icon = Icon(475);
    pub const MOD_LENGTH: Icon = Icon(476);
    pub const MOD_LINEART: Icon = Icon(477);
    pub const MOD_MASK: Icon = Icon(478);
    pub const MOD_MESHDEFORM: Icon = Icon(479);
    pub const MOD_MIRROR: Icon = Icon(480);
    pub const MOD_MULTIRES: Icon = Icon(481);
    pub const MOD_NOISE: Icon = Icon(482);
    pub const MOD_NORMALEDIT: Icon = Icon(483);
    pub const MOD_OCEAN: Icon = Icon(484);
    pub const MOD_OFFSET: Icon = Icon(485);
    pub const MOD_OPACITY: Icon = Icon(486);
    pub const MOD_OUTLINE: Icon = Icon(487);
    pub const MOD_PARTICLE_INSTANCE: Icon = Icon(488);
    pub const MOD_PARTICLES: Icon = Icon(489);
    pub const MOD_PHYSICS: Icon = Icon(490);
    pub const MOD_REMESH: Icon = Icon(491);
    pub const MOD_SCATTER_ON_SURFACE: Icon = Icon(492);
    pub const MOD_SCREW: Icon = Icon(493);
    pub const MOD_SHRINKWRAP: Icon = Icon(494);
    pub const MOD_SIMPLEDEFORM: Icon = Icon(495);
    pub const MOD_SIMPLIFY: Icon = Icon(496);
    pub const MOD_SKIN: Icon = Icon(497);
    pub const MOD_SMOOTH: Icon = Icon(498);
    pub const MOD_SOFT: Icon = Icon(499);
    pub const MOD_SOLIDIFY: Icon = Icon(500);
    pub const MOD_SUBSURF: Icon = Icon(501);
    pub const MOD_THICKNESS: Icon = Icon(502);
    pub const MOD_TIME: Icon = Icon(503);
    pub const MOD_TINT: Icon = Icon(504);
    pub const MOD_TRIANGULATE: Icon = Icon(505);
    pub const MOD_UVPROJECT: Icon = Icon(506);
    pub const MOD_VERTEX_WEIGHT: Icon = Icon(507);
    pub const MOD_WARP: Icon = Icon(508);
    pub const MOD_WAVE: Icon = Icon(509);
    pub const MOD_WIREFRAME: Icon = Icon(510);
    pub const MODIFIER_DATA: Icon = Icon(511);
    pub const ACTION_SLOT: Icon = Icon(512);
    pub const ACTION_TWEAK: Icon = Icon(513);
    pub const DRIVER: Icon = Icon(514);
    pub const FF: Icon = Icon(515);
    pub const FRAME_NEXT: Icon = Icon(516);
    pub const FRAME_PREV: Icon = Icon(517);
    pub const HANDLE_ALIGNED: Icon = Icon(518);
    pub const HANDLE_AUTO: Icon = Icon(519);
    pub const HANDLE_AUTOCLAMPED: Icon = Icon(520);
    pub const HANDLE_FREE: Icon = Icon(521);
    pub const HANDLE_VECTOR: Icon = Icon(522);
    pub const IPO_BACK: Icon = Icon(523);
    pub const IPO_BEZIER: Icon = Icon(524);
    pub const IPO_BOUNCE: Icon = Icon(525);
    pub const IPO_CIRC: Icon = Icon(526);
    pub const IPO_CONSTANT: Icon = Icon(527);
    pub const IPO_CUBIC: Icon = Icon(528);
    pub const IPO_EASE_IN_OUT: Icon = Icon(529);
    pub const IPO_EASE_IN: Icon = Icon(530);
    pub const IPO_EASE_OUT: Icon = Icon(531);
    pub const IPO_ELASTIC: Icon = Icon(532);
    pub const IPO_EXPO: Icon = Icon(533);
    pub const IPO_LINEAR: Icon = Icon(534);
    pub const IPO_QUAD: Icon = Icon(535);
    pub const IPO_QUART: Icon = Icon(536);
    pub const IPO_QUINT: Icon = Icon(537);
    pub const IPO_SINE: Icon = Icon(538);
    pub const KEY_DEHLT: Icon = Icon(539);
    pub const KEY_HLT: Icon = Icon(540);
    pub const KEYFRAME_HLT: Icon = Icon(541);
    pub const KEYFRAME: Icon = Icon(542);
    pub const KEYINGSET: Icon = Icon(543);
    pub const MARKER_HLT: Icon = Icon(544);
    pub const MARKER: Icon = Icon(545);
    pub const MUTE_IPO_OFF: Icon = Icon(546);
    pub const MUTE_IPO_ON: Icon = Icon(547);
    pub const NEXT_KEYFRAME: Icon = Icon(548);
    pub const NLA_PUSHDOWN: Icon = Icon(549);
    pub const NORMALIZE_FCURVES: Icon = Icon(550);
    pub const ORIENTATION_PARENT: Icon = Icon(551);
    pub const PAUSE: Icon = Icon(552);
    pub const PLAY_REVERSE: Icon = Icon(553);
    pub const PLAY_SOUND: Icon = Icon(554);
    pub const PLAY: Icon = Icon(555);
    pub const PMARKER_ACT: Icon = Icon(556);
    pub const PMARKER_SEL: Icon = Icon(557);
    pub const PMARKER: Icon = Icon(558);
    pub const PREV_KEYFRAME: Icon = Icon(559);
    pub const PREVIEW_RANGE: Icon = Icon(560);
    pub const REC: Icon = Icon(561);
    pub const REW: Icon = Icon(562);
    pub const SOLO_OFF: Icon = Icon(563);
    pub const SOLO_ON: Icon = Icon(564);
    pub const CENTER_ONLY: Icon = Icon(565);
    pub const CURSOR: Icon = Icon(566);
    pub const EDGESEL: Icon = Icon(567);
    pub const EDGE_BEVEL: Icon = Icon(568);
    pub const EDGE_CREASE: Icon = Icon(569);
    pub const EDGE_SEAM: Icon = Icon(570);
    pub const EDGE_SHARP: Icon = Icon(571);
    pub const FACE_CORNER: Icon = Icon(572);
    pub const FACESEL: Icon = Icon(573);
    pub const INVERSESQUARECURVE: Icon = Icon(574);
    pub const LINCURVE: Icon = Icon(575);
    pub const NOCURVE: Icon = Icon(576);
    pub const PARTICLE_PATH: Icon = Icon(577);
    pub const PARTICLE_POINT: Icon = Icon(578);
    pub const PARTICLE_TIP: Icon = Icon(579);
    pub const PIVOT_ACTIVE: Icon = Icon(580);
    pub const PIVOT_BOUNDBOX: Icon = Icon(581);
    pub const PIVOT_CURSOR: Icon = Icon(582);
    pub const PIVOT_INDIVIDUAL: Icon = Icon(583);
    pub const PIVOT_MEDIAN: Icon = Icon(584);
    pub const PROP_CON: Icon = Icon(585);
    pub const PROP_OFF: Icon = Icon(586);
    pub const PROP_ON: Icon = Icon(587);
    pub const PROP_PROJECTED: Icon = Icon(588);
    pub const RNDCURVE: Icon = Icon(589);
    pub const ROOTCURVE: Icon = Icon(590);
    pub const SHARPCURVE: Icon = Icon(591);
    pub const SMOOTHCURVE: Icon = Icon(592);
    pub const SPHERECURVE: Icon = Icon(593);
    pub const VERTEXSEL: Icon = Icon(594);
    pub const VERTEX_CREASE: Icon = Icon(595);
    pub const SNAP_EDGE: Icon = Icon(596);
    pub const SNAP_FACE_CENTER: Icon = Icon(597);
    pub const SNAP_FACE_NEAREST: Icon = Icon(598);
    pub const SNAP_FACE: Icon = Icon(599);
    pub const SNAP_GRID: Icon = Icon(600);
    pub const SNAP_INCREMENT: Icon = Icon(601);
    pub const SNAP_MIDPOINT: Icon = Icon(602);
    pub const SNAP_NORMAL: Icon = Icon(603);
    pub const SNAP_PEEL_OBJECT: Icon = Icon(604);
    pub const SNAP_PERPENDICULAR: Icon = Icon(605);
    pub const SNAP_VERTEX: Icon = Icon(606);
    pub const SNAP_VOLUME: Icon = Icon(607);
    pub const STICKY_UVS_DISABLE: Icon = Icon(608);
    pub const STICKY_UVS_LOC: Icon = Icon(609);
    pub const STICKY_UVS_VERT: Icon = Icon(610);
    pub const ORIENTATION_GIMBAL: Icon = Icon(611);
    pub const ORIENTATION_GLOBAL: Icon = Icon(612);
    pub const ORIENTATION_LOCAL: Icon = Icon(613);
    pub const ORIENTATION_NORMAL: Icon = Icon(614);
    pub const ORIENTATION_VIEW: Icon = Icon(615);
    pub const COPYDOWN: Icon = Icon(616);
    pub const FIXED_SIZE: Icon = Icon(617);
    pub const GIZMO: Icon = Icon(618);
    pub const GP_CAPS_FLAT: Icon = Icon(619);
    pub const GP_CAPS_ROUND: Icon = Icon(620);
    pub const NORMALS_FACE: Icon = Icon(621);
    pub const NORMALS_VERTEX_FACE: Icon = Icon(622);
    pub const NORMALS_VERTEX: Icon = Icon(623);
    pub const OBJECT_ORIGIN: Icon = Icon(624);
    pub const ORIENTATION_CURSOR: Icon = Icon(625);
    pub const PASTEDOWN: Icon = Icon(626);
    pub const PASTEFLIPDOWN: Icon = Icon(627);
    pub const PASTEFLIPUP: Icon = Icon(628);
    pub const TRANSFORM_ORIGINS: Icon = Icon(629);
    pub const UV_EDGESEL: Icon = Icon(630);
    pub const UV_FACESEL: Icon = Icon(631);
    pub const UV_ISLANDSEL: Icon = Icon(632);
    pub const UV_SYNC_SELECT: Icon = Icon(633);
    pub const UV_VERTEXSEL: Icon = Icon(634);
    pub const AXIS_FRONT: Icon = Icon(635);
    pub const AXIS_SIDE: Icon = Icon(636);
    pub const AXIS_TOP: Icon = Icon(637);
    pub const GRID: Icon = Icon(638);
    pub const LAYER_ACTIVE: Icon = Icon(639);
    pub const LAYER_USED: Icon = Icon(640);
    pub const LOCKVIEW_OFF: Icon = Icon(641);
    pub const LOCKVIEW_ON: Icon = Icon(642);
    pub const OVERLAY: Icon = Icon(643);
    pub const SHADING_BBOX: Icon = Icon(644);
    pub const SHADING_RENDERED: Icon = Icon(645);
    pub const SHADING_SOLID: Icon = Icon(646);
    pub const SHADING_TEXTURE: Icon = Icon(647);
    pub const SHADING_WIRE: Icon = Icon(648);
    pub const XRAY: Icon = Icon(649);
    pub const VIEW_CAMERA_UNSELECTED: Icon = Icon(650);
    pub const VIEW_CAMERA: Icon = Icon(651);
    pub const VIEW_LOCKED: Icon = Icon(652);
    pub const VIEW_ORTHO: Icon = Icon(653);
    pub const VIEW_PAN: Icon = Icon(654);
    pub const VIEW_PERSPECTIVE: Icon = Icon(655);
    pub const VIEW_UNLOCKED: Icon = Icon(656);
    pub const VIEW_ZOOM: Icon = Icon(657);
    pub const FILE_ALIAS: Icon = Icon(658);
    pub const FILE_FOLDER: Icon = Icon(659);
    pub const FOLDER_REDIRECT: Icon = Icon(660);
    pub const APPEND_BLEND: Icon = Icon(661);
    pub const BACK: Icon = Icon(662);
    pub const BOOKMARKS: Icon = Icon(663);
    pub const CURRENT_FILE: Icon = Icon(664);
    pub const DESKTOP: Icon = Icon(665);
    pub const DISC: Icon = Icon(666);
    pub const DISK_DRIVE: Icon = Icon(667);
    pub const DOCUMENTS: Icon = Icon(668);
    pub const DOWNLOAD: Icon = Icon(669);
    pub const DOWNLOAD_DONE: Icon = Icon(670);
    pub const EXPORT: Icon = Icon(671);
    pub const EXTERNAL_DRIVE: Icon = Icon(672);
    pub const USB_DRIVE: Icon = Icon(673);
    pub const FILE_3D: Icon = Icon(674);
    pub const FILE_ARCHIVE: Icon = Icon(675);
    pub const FILE_BACKUP: Icon = Icon(676);
    pub const FILE_BLANK: Icon = Icon(677);
    pub const FILE_BLEND: Icon = Icon(678);
    pub const FILE_CACHE: Icon = Icon(679);
    pub const FILE_FONT: Icon = Icon(680);
    pub const FILE_HIDDEN: Icon = Icon(681);
    pub const FILE_IMAGE: Icon = Icon(682);
    pub const FILE_MOVIE: Icon = Icon(683);
    pub const FILE_PARENT: Icon = Icon(684);
    pub const FILE_REFRESH: Icon = Icon(685);
    pub const FILE_SCRIPT: Icon = Icon(686);
    pub const FILE_SOUND: Icon = Icon(687);
    pub const FILE_TEXT: Icon = Icon(688);
    pub const FILE_VOLUME: Icon = Icon(689);
    pub const FILTER: Icon = Icon(690);
    pub const FILTER_FILLED: Icon = Icon(691);
    pub const FONTPREVIEW: Icon = Icon(692);
    pub const FORWARD: Icon = Icon(693);
    pub const HOME: Icon = Icon(694);
    pub const IMGDISPLAY: Icon = Icon(695);
    pub const IMPORT: Icon = Icon(696);
    pub const IMPORT_EXPORT: Icon = Icon(697);
    pub const LINK_BLEND: Icon = Icon(698);
    pub const LONGDISPLAY: Icon = Icon(699);
    pub const LOOP_BACK: Icon = Icon(700);
    pub const LOOP_FORWARDS: Icon = Icon(701);
    pub const NETWORK_DRIVE: Icon = Icon(702);
    pub const NEWFOLDER: Icon = Icon(703);
    pub const PREVIEW_LOADING: Icon = Icon(704);
    pub const SETTINGS: Icon = Icon(705);
    pub const SHORTDISPLAY: Icon = Icon(706);
    pub const SORT_ASC: Icon = Icon(707);
    pub const SORT_DESC: Icon = Icon(708);
    pub const SORTALPHA: Icon = Icon(709);
    pub const SORTBYEXT: Icon = Icon(710);
    pub const SORTSIZE: Icon = Icon(711);
    pub const SORTTIME: Icon = Icon(712);
    pub const SYSTEM: Icon = Icon(713);
    pub const TAG: Icon = Icon(714);
    pub const TEMP: Icon = Icon(715);
    pub const ALIASED: Icon = Icon(716);
    pub const ANTIALIASED: Icon = Icon(717);
    pub const MAT_SPHERE_SKY: Icon = Icon(718);
    pub const MATCLOTH: Icon = Icon(719);
    pub const MATCUBE: Icon = Icon(720);
    pub const MATFLUID: Icon = Icon(721);
    pub const MATPLANE: Icon = Icon(722);
    pub const MATSHADERBALL: Icon = Icon(723);
    pub const MATSPHERE: Icon = Icon(724);
    pub const SEQ_CHROMA_SCOPE: Icon = Icon(725);
    pub const SEQ_HISTOGRAM: Icon = Icon(726);
    pub const SEQ_LUMA_WAVEFORM: Icon = Icon(727);
    pub const SEQ_PREVIEW: Icon = Icon(728);
    pub const SEQ_SEQUENCER: Icon = Icon(729);
    pub const SEQ_SPLITVIEW: Icon = Icon(730);
    pub const SEQ_STRIP: Icon = Icon(731);
    pub const SEQ_STRIP_DATA: Icon = Icon(732);
    pub const SEQ_STRIP_DUPLICATE: Icon = Icon(733);
    pub const SEQ_STRIP_META: Icon = Icon(734);
    pub const SEQ_OVERLAP_OVERWRITE: Icon = Icon(735);
    pub const SEQ_OVERLAP_RIPPLE: Icon = Icon(736);
    pub const SEQ_OVERLAP_SHUFFLE: Icon = Icon(737);
    pub const SEQ_STRIP_MODIFIER: Icon = Icon(738);
    pub const MOD_BRIGHTNESS_CONTRAST: Icon = Icon(739);
    pub const MOD_COLOR_BALANCE: Icon = Icon(740);
    pub const MOD_CURVES: Icon = Icon(741);
    pub const MOD_HUE_CORRECT: Icon = Icon(742);
    pub const MOD_TONEMAP: Icon = Icon(743);
    pub const MOD_WHITE_BALANCE: Icon = Icon(744);
    pub const IMAGE_ALPHA: Icon = Icon(745);
    pub const IMAGE_RGB_ALPHA: Icon = Icon(746);
    pub const IMAGE_RGB: Icon = Icon(747);
    pub const IMAGE_ZDEPTH: Icon = Icon(748);
    pub const BLENDER_LOGO_LARGE: Icon = Icon(749);
    pub const CANCEL_LARGE: Icon = Icon(750);
    pub const DISC_LARGE: Icon = Icon(751);
    pub const DISK_DRIVE_LARGE: Icon = Icon(752);
    pub const EXTERNAL_DRIVE_LARGE: Icon = Icon(753);
    pub const USB_DRIVE_LARGE: Icon = Icon(754);
    pub const FILE_FOLDER_LARGE: Icon = Icon(755);
    pub const FILE_LARGE: Icon = Icon(756);
    pub const FILE_PARENT_LARGE: Icon = Icon(757);
    pub const INFO_LARGE: Icon = Icon(758);
    pub const NETWORK_DRIVE_LARGE: Icon = Icon(759);
    pub const QUESTION_LARGE: Icon = Icon(760);
    pub const WARNING_LARGE: Icon = Icon(761);
    pub const KEY_BACKSPACE_FILLED: Icon = Icon(762);
    pub const KEY_BACKSPACE: Icon = Icon(763);
    pub const KEY_COMMAND_FILLED: Icon = Icon(764);
    pub const KEY_COMMAND: Icon = Icon(765);
    pub const KEY_CONTROL_FILLED: Icon = Icon(766);
    pub const KEY_CONTROL: Icon = Icon(767);
    pub const KEY_EMPTY1_FILLED: Icon = Icon(768);
    pub const KEY_EMPTY1: Icon = Icon(769);
    pub const KEY_EMPTY2_FILLED: Icon = Icon(770);
    pub const KEY_EMPTY2: Icon = Icon(771);
    pub const KEY_EMPTY3_FILLED: Icon = Icon(772);
    pub const KEY_EMPTY3: Icon = Icon(773);
    pub const KEY_MENU_FILLED: Icon = Icon(774);
    pub const KEY_MENU: Icon = Icon(775);
    pub const KEY_OPTION_FILLED: Icon = Icon(776);
    pub const KEY_OPTION: Icon = Icon(777);
    pub const KEY_RETURN_FILLED: Icon = Icon(778);
    pub const KEY_RETURN: Icon = Icon(779);
    pub const KEY_RING_FILLED: Icon = Icon(780);
    pub const KEY_RING: Icon = Icon(781);
    pub const KEY_SHIFT_FILLED: Icon = Icon(782);
    pub const KEY_SHIFT: Icon = Icon(783);
    pub const KEY_TAB_FILLED: Icon = Icon(784);
    pub const KEY_TAB: Icon = Icon(785);
    pub const KEY_WINDOWS_FILLED: Icon = Icon(786);
    pub const KEY_WINDOWS: Icon = Icon(787);
    pub const GESTURE_PAN: Icon = Icon(788);
    pub const GESTURE_ROTATE: Icon = Icon(789);
    pub const GESTURE_ZOOM: Icon = Icon(790);
    pub const FUND: Icon = Icon(791);
    pub const HEART: Icon = Icon(792);
    pub const INTERNET_OFFLINE: Icon = Icon(793);
    pub const INTERNET: Icon = Icon(794);
    pub const EXTENSION: Icon = Icon(795);
    pub const USER: Icon = Icon(796);
    pub const EXPERIMENTAL: Icon = Icon(797);
    pub const MEMORY: Icon = Icon(798);
    pub const LAST_SVG_ITEM: Icon = Icon(799);
    pub const RGB_RED: Icon = Icon(800);
    pub const RGB_GREEN: Icon = Icon(801);
    pub const RGB_BLUE: Icon = Icon(802);
    pub const KEYTYPE_KEYFRAME_VEC: Icon = Icon(803);
    pub const KEYTYPE_BREAKDOWN_VEC: Icon = Icon(804);
    pub const KEYTYPE_EXTREME_VEC: Icon = Icon(805);
    pub const KEYTYPE_JITTER_VEC: Icon = Icon(806);
    pub const KEYTYPE_MOVING_HOLD_VEC: Icon = Icon(807);
    pub const KEYTYPE_GENERATED_VEC: Icon = Icon(808);
    pub const HANDLETYPE_FREE_VEC: Icon = Icon(809);
    pub const HANDLETYPE_ALIGNED_VEC: Icon = Icon(810);
    pub const HANDLETYPE_VECTOR_VEC: Icon = Icon(811);
    pub const HANDLETYPE_AUTO_VEC: Icon = Icon(812);
    pub const HANDLETYPE_AUTO_CLAMP_VEC: Icon = Icon(813);
    pub const COLORSET_01_VEC: Icon = Icon(814);
    pub const COLORSET_02_VEC: Icon = Icon(815);
    pub const COLORSET_03_VEC: Icon = Icon(816);
    pub const COLORSET_04_VEC: Icon = Icon(817);
    pub const COLORSET_05_VEC: Icon = Icon(818);
    pub const COLORSET_06_VEC: Icon = Icon(819);
    pub const COLORSET_07_VEC: Icon = Icon(820);
    pub const COLORSET_08_VEC: Icon = Icon(821);
    pub const COLORSET_09_VEC: Icon = Icon(822);
    pub const COLORSET_10_VEC: Icon = Icon(823);
    pub const COLORSET_11_VEC: Icon = Icon(824);
    pub const COLORSET_12_VEC: Icon = Icon(825);
    pub const COLORSET_13_VEC: Icon = Icon(826);
    pub const COLORSET_14_VEC: Icon = Icon(827);
    pub const COLORSET_15_VEC: Icon = Icon(828);
    pub const COLORSET_16_VEC: Icon = Icon(829);
    pub const COLORSET_17_VEC: Icon = Icon(830);
    pub const COLORSET_18_VEC: Icon = Icon(831);
    pub const COLORSET_19_VEC: Icon = Icon(832);
    pub const COLORSET_20_VEC: Icon = Icon(833);
    pub const STRIP_COLOR_01: Icon = Icon(834);
    pub const STRIP_COLOR_02: Icon = Icon(835);
    pub const STRIP_COLOR_03: Icon = Icon(836);
    pub const STRIP_COLOR_04: Icon = Icon(837);
    pub const STRIP_COLOR_05: Icon = Icon(838);
    pub const STRIP_COLOR_06: Icon = Icon(839);
    pub const STRIP_COLOR_07: Icon = Icon(840);
    pub const STRIP_COLOR_08: Icon = Icon(841);
    pub const STRIP_COLOR_09: Icon = Icon(842);
    pub const LIBRARY_DATA_INDIRECT: Icon = Icon(843);
    pub const LIBRARY_DATA_OVERRIDE_NONEDITABLE: Icon = Icon(844);
    pub const PACKAGE_INDIRECT: Icon = Icon(845);
    pub const LAYERGROUP_COLOR_01: Icon = Icon(846);
    pub const LAYERGROUP_COLOR_02: Icon = Icon(847);
    pub const LAYERGROUP_COLOR_03: Icon = Icon(848);
    pub const LAYERGROUP_COLOR_04: Icon = Icon(849);
    pub const LAYERGROUP_COLOR_05: Icon = Icon(850);
    pub const LAYERGROUP_COLOR_06: Icon = Icon(851);
    pub const LAYERGROUP_COLOR_07: Icon = Icon(852);
    pub const LAYERGROUP_COLOR_08: Icon = Icon(853);
    pub const EVENT_A: Icon = Icon(854);
    pub const EVENT_B: Icon = Icon(855);
    pub const EVENT_C: Icon = Icon(856);
    pub const EVENT_D: Icon = Icon(857);
    pub const EVENT_E: Icon = Icon(858);
    pub const EVENT_F: Icon = Icon(859);
    pub const EVENT_G: Icon = Icon(860);
    pub const EVENT_H: Icon = Icon(861);
    pub const EVENT_I: Icon = Icon(862);
    pub const EVENT_J: Icon = Icon(863);
    pub const EVENT_K: Icon = Icon(864);
    pub const EVENT_L: Icon = Icon(865);
    pub const EVENT_M: Icon = Icon(866);
    pub const EVENT_N: Icon = Icon(867);
    pub const EVENT_O: Icon = Icon(868);
    pub const EVENT_P: Icon = Icon(869);
    pub const EVENT_Q: Icon = Icon(870);
    pub const EVENT_R: Icon = Icon(871);
    pub const EVENT_S: Icon = Icon(872);
    pub const EVENT_T: Icon = Icon(873);
    pub const EVENT_U: Icon = Icon(874);
    pub const EVENT_V: Icon = Icon(875);
    pub const EVENT_W: Icon = Icon(876);
    pub const EVENT_X: Icon = Icon(877);
    pub const EVENT_Y: Icon = Icon(878);
    pub const EVENT_Z: Icon = Icon(879);
    pub const EVENT_SHIFT: Icon = Icon(880);
    pub const EVENT_CTRL: Icon = Icon(881);
    pub const EVENT_ALT: Icon = Icon(882);
    pub const EVENT_OS: Icon = Icon(883);
    pub const EVENT_HYPER: Icon = Icon(884);
    pub const EVENT_F1: Icon = Icon(885);
    pub const EVENT_F2: Icon = Icon(886);
    pub const EVENT_F3: Icon = Icon(887);
    pub const EVENT_F4: Icon = Icon(888);
    pub const EVENT_F5: Icon = Icon(889);
    pub const EVENT_F6: Icon = Icon(890);
    pub const EVENT_F7: Icon = Icon(891);
    pub const EVENT_F8: Icon = Icon(892);
    pub const EVENT_F9: Icon = Icon(893);
    pub const EVENT_F10: Icon = Icon(894);
    pub const EVENT_F11: Icon = Icon(895);
    pub const EVENT_F12: Icon = Icon(896);
    pub const EVENT_F13: Icon = Icon(897);
    pub const EVENT_F14: Icon = Icon(898);
    pub const EVENT_F15: Icon = Icon(899);
    pub const EVENT_F16: Icon = Icon(900);
    pub const EVENT_F17: Icon = Icon(901);
    pub const EVENT_F18: Icon = Icon(902);
    pub const EVENT_F19: Icon = Icon(903);
    pub const EVENT_F20: Icon = Icon(904);
    pub const EVENT_F21: Icon = Icon(905);
    pub const EVENT_F22: Icon = Icon(906);
    pub const EVENT_F23: Icon = Icon(907);
    pub const EVENT_F24: Icon = Icon(908);
    pub const EVENT_ESC: Icon = Icon(909);
    pub const EVENT_TAB: Icon = Icon(910);
    pub const EVENT_PAGEUP: Icon = Icon(911);
    pub const EVENT_PAGEDOWN: Icon = Icon(912);
    pub const EVENT_RETURN: Icon = Icon(913);
    pub const EVENT_SPACEKEY: Icon = Icon(914);
    pub const EVENT_ZEROKEY: Icon = Icon(915);
    pub const EVENT_ONEKEY: Icon = Icon(916);
    pub const EVENT_TWOKEY: Icon = Icon(917);
    pub const EVENT_THREEKEY: Icon = Icon(918);
    pub const EVENT_FOURKEY: Icon = Icon(919);
    pub const EVENT_FIVEKEY: Icon = Icon(920);
    pub const EVENT_SIXKEY: Icon = Icon(921);
    pub const EVENT_SEVENKEY: Icon = Icon(922);
    pub const EVENT_EIGHTKEY: Icon = Icon(923);
    pub const EVENT_NINEKEY: Icon = Icon(924);
    pub const EVENT_PAD0: Icon = Icon(925);
    pub const EVENT_PAD1: Icon = Icon(926);
    pub const EVENT_PAD2: Icon = Icon(927);
    pub const EVENT_PAD3: Icon = Icon(928);
    pub const EVENT_PAD4: Icon = Icon(929);
    pub const EVENT_PAD5: Icon = Icon(930);
    pub const EVENT_PAD6: Icon = Icon(931);
    pub const EVENT_PAD7: Icon = Icon(932);
    pub const EVENT_PAD8: Icon = Icon(933);
    pub const EVENT_PAD9: Icon = Icon(934);
    pub const EVENT_PADASTER: Icon = Icon(935);
    pub const EVENT_PADSLASH: Icon = Icon(936);
    pub const EVENT_PADMINUS: Icon = Icon(937);
    pub const EVENT_PADENTER: Icon = Icon(938);
    pub const EVENT_PADPLUS: Icon = Icon(939);
    pub const EVENT_PADPERIOD: Icon = Icon(940);
    pub const EVENT_MOUSE_4: Icon = Icon(941);
    pub const EVENT_MOUSE_5: Icon = Icon(942);
    pub const EVENT_MOUSE_6: Icon = Icon(943);
    pub const EVENT_MOUSE_7: Icon = Icon(944);
    pub const EVENT_TABLET_STYLUS: Icon = Icon(945);
    pub const EVENT_TABLET_ERASER: Icon = Icon(946);
    pub const EVENT_LEFT_ARROW: Icon = Icon(947);
    pub const EVENT_DOWN_ARROW: Icon = Icon(948);
    pub const EVENT_RIGHT_ARROW: Icon = Icon(949);
    pub const EVENT_UP_ARROW: Icon = Icon(950);
    pub const EVENT_PAUSE: Icon = Icon(951);
    pub const EVENT_INSERT: Icon = Icon(952);
    pub const EVENT_HOME: Icon = Icon(953);
    pub const EVENT_END: Icon = Icon(954);
    pub const EVENT_UNKNOWN: Icon = Icon(955);
    pub const EVENT_GRLESS: Icon = Icon(956);
    pub const EVENT_MEDIAPLAY: Icon = Icon(957);
    pub const EVENT_MEDIASTOP: Icon = Icon(958);
    pub const EVENT_MEDIAFIRST: Icon = Icon(959);
    pub const EVENT_MEDIALAST: Icon = Icon(960);
    pub const EVENT_APP: Icon = Icon(961);
    pub const EVENT_CAPSLOCK: Icon = Icon(962);
    pub const EVENT_BACKSPACE: Icon = Icon(963);
    pub const EVENT_DEL: Icon = Icon(964);
    pub const EVENT_SEMICOLON: Icon = Icon(965);
    pub const EVENT_PERIOD: Icon = Icon(966);
    pub const EVENT_COMMA: Icon = Icon(967);
    pub const EVENT_QUOTE: Icon = Icon(968);
    pub const EVENT_ACCENTGRAVE: Icon = Icon(969);
    pub const EVENT_MINUS: Icon = Icon(970);
    pub const EVENT_PLUS: Icon = Icon(971);
    pub const EVENT_SLASH: Icon = Icon(972);
    pub const EVENT_BACKSLASH: Icon = Icon(973);
    pub const EVENT_EQUAL: Icon = Icon(974);
    pub const EVENT_LEFTBRACKET: Icon = Icon(975);
    pub const EVENT_RIGHTBRACKET: Icon = Icon(976);
    pub const EVENT_PAD_PAN: Icon = Icon(977);
    pub const EVENT_PAD_ROTATE: Icon = Icon(978);
    pub const EVENT_PAD_ZOOM: Icon = Icon(979);
    pub const EVENT_NDOF_BUTTON_V1: Icon = Icon(980);
    pub const EVENT_NDOF_BUTTON_V2: Icon = Icon(981);
    pub const EVENT_NDOF_BUTTON_V3: Icon = Icon(982);
    pub const EVENT_NDOF_BUTTON_SAVE_V1: Icon = Icon(983);
    pub const EVENT_NDOF_BUTTON_SAVE_V2: Icon = Icon(984);
    pub const EVENT_NDOF_BUTTON_SAVE_V3: Icon = Icon(985);
    pub const EVENT_NDOF_BUTTON_1: Icon = Icon(986);
    pub const EVENT_NDOF_BUTTON_2: Icon = Icon(987);
    pub const EVENT_NDOF_BUTTON_3: Icon = Icon(988);
    pub const EVENT_NDOF_BUTTON_4: Icon = Icon(989);
    pub const EVENT_NDOF_BUTTON_5: Icon = Icon(990);
    pub const EVENT_NDOF_BUTTON_6: Icon = Icon(991);
    pub const EVENT_NDOF_BUTTON_7: Icon = Icon(992);
    pub const EVENT_NDOF_BUTTON_8: Icon = Icon(993);
    pub const EVENT_NDOF_BUTTON_9: Icon = Icon(994);
    pub const EVENT_NDOF_BUTTON_10: Icon = Icon(995);
    pub const EVENT_NDOF_BUTTON_11: Icon = Icon(996);
    pub const EVENT_NDOF_BUTTON_12: Icon = Icon(997);
    pub const EVENT_NDOF_BUTTON_MENU: Icon = Icon(998);
    pub const EVENT_NDOF_BUTTON_FIT: Icon = Icon(999);
    pub const EVENT_NDOF_BUTTON_TOP: Icon = Icon(1000);
    pub const EVENT_NDOF_BUTTON_BOTTOM: Icon = Icon(1001);
    pub const EVENT_NDOF_BUTTON_LEFT: Icon = Icon(1002);
    pub const EVENT_NDOF_BUTTON_RIGHT: Icon = Icon(1003);
    pub const EVENT_NDOF_BUTTON_FRONT: Icon = Icon(1004);
    pub const EVENT_NDOF_BUTTON_BACK: Icon = Icon(1005);
    pub const EVENT_NDOF_BUTTON_ISO1: Icon = Icon(1006);
    pub const EVENT_NDOF_BUTTON_ISO2: Icon = Icon(1007);
    pub const EVENT_NDOF_BUTTON_ROLL_CW: Icon = Icon(1008);
    pub const EVENT_NDOF_BUTTON_ROLL_CCW: Icon = Icon(1009);
    pub const EVENT_NDOF_BUTTON_SPIN_CW: Icon = Icon(1010);
    pub const EVENT_NDOF_BUTTON_SPIN_CCW: Icon = Icon(1011);
    pub const EVENT_NDOF_BUTTON_TILT_CW: Icon = Icon(1012);
    pub const EVENT_NDOF_BUTTON_TILT_CCW: Icon = Icon(1013);
    pub const EVENT_NDOF_BUTTON_ROTATE: Icon = Icon(1014);
    pub const EVENT_NDOF_BUTTON_PANZOOM: Icon = Icon(1015);
    pub const EVENT_NDOF_BUTTON_DOMINANT: Icon = Icon(1016);
    pub const EVENT_NDOF_BUTTON_PLUS: Icon = Icon(1017);
    pub const EVENT_NDOF_BUTTON_MINUS: Icon = Icon(1018);
    pub const NODE_SOCKET_FLOAT: Icon = Icon(1019);
    pub const NODE_SOCKET_VECTOR: Icon = Icon(1020);
    pub const NODE_SOCKET_RGBA: Icon = Icon(1021);
    pub const NODE_SOCKET_SHADER: Icon = Icon(1022);
    pub const NODE_SOCKET_BOOLEAN: Icon = Icon(1023);
    pub const NODE_SOCKET_INT: Icon = Icon(1024);
    pub const NODE_SOCKET_STRING: Icon = Icon(1025);
    pub const NODE_SOCKET_OBJECT: Icon = Icon(1026);
    pub const NODE_SOCKET_IMAGE: Icon = Icon(1027);
    pub const NODE_SOCKET_GEOMETRY: Icon = Icon(1028);
    pub const NODE_SOCKET_COLLECTION: Icon = Icon(1029);
    pub const NODE_SOCKET_TEXTURE: Icon = Icon(1030);
    pub const NODE_SOCKET_MATERIAL: Icon = Icon(1031);
    pub const NODE_SOCKET_ROTATION: Icon = Icon(1032);
    pub const NODE_SOCKET_MENU: Icon = Icon(1033);
    pub const NODE_SOCKET_MATRIX: Icon = Icon(1034);
    pub const NODE_SOCKET_BUNDLE: Icon = Icon(1035);
    pub const NODE_SOCKET_CLOSURE: Icon = Icon(1036);
    pub const NODE_SOCKET_FONT: Icon = Icon(1037);
    pub const NODE_SOCKET_SCENE: Icon = Icon(1038);
    pub const NODE_SOCKET_TEXT: Icon = Icon(1039);
    pub const NODE_SOCKET_MASK: Icon = Icon(1040);
    pub const NODE_SOCKET_SOUND: Icon = Icon(1041);
    pub const NODE_SOCKET_INT_VECTOR: Icon = Icon(1042);
}

#[rustfmt::skip]
pub(crate) const ICONS: &[(&str, Kind, &str)] = &[
    ("NONE", Kind::Plain, include_str!("../../../assets/icons/none.svg")),
    ("CHAR_NOTDEF", Kind::Plain, include_str!("../../../assets/icons/char_notdef.svg")),
    ("CHAR_REPLACEMENT", Kind::Plain, include_str!("../../../assets/icons/char_replacement.svg")),
    ("NOT_FOUND", Kind::Plain, include_str!("../../../assets/icons/not_found.svg")),
    ("BLANK1", Kind::Plain, include_str!("../../../assets/icons/blank1.svg")),
    ("AUTOMERGE_OFF", Kind::Plain, include_str!("../../../assets/icons/automerge_off.svg")),
    ("AUTOMERGE_ON", Kind::Plain, include_str!("../../../assets/icons/automerge_on.svg")),
    ("CHECKBOX_DEHLT", Kind::Plain, include_str!("../../../assets/icons/checkbox_dehlt.svg")),
    ("CHECKBOX_HLT", Kind::Plain, include_str!("../../../assets/icons/checkbox_hlt.svg")),
    ("CLIPUV_DEHLT", Kind::Plain, include_str!("../../../assets/icons/clipuv_dehlt.svg")),
    ("CLIPUV_HLT", Kind::Plain, include_str!("../../../assets/icons/clipuv_hlt.svg")),
    ("DECORATE_UNLOCKED", Kind::Plain, include_str!("../../../assets/icons/decorate_unlocked.svg")),
    ("DECORATE_LOCKED", Kind::Plain, include_str!("../../../assets/icons/decorate_locked.svg")),
    ("FAKE_USER_OFF", Kind::Plain, include_str!("../../../assets/icons/fake_user_off.svg")),
    ("FAKE_USER_ON", Kind::Plain, include_str!("../../../assets/icons/fake_user_on.svg")),
    ("HIDE_ON", Kind::Plain, include_str!("../../../assets/icons/hide_on.svg")),
    ("HIDE_OFF", Kind::Plain, include_str!("../../../assets/icons/hide_off.svg")),
    ("INDIRECT_ONLY_OFF", Kind::Plain, include_str!("../../../assets/icons/indirect_only_off.svg")),
    ("INDIRECT_ONLY_ON", Kind::Plain, include_str!("../../../assets/icons/indirect_only_on.svg")),
    ("ONIONSKIN_OFF", Kind::Plain, include_str!("../../../assets/icons/onionskin_off.svg")),
    ("ONIONSKIN_ON", Kind::Plain, include_str!("../../../assets/icons/onionskin_on.svg")),
    ("UNPINNED", Kind::Plain, include_str!("../../../assets/icons/unpinned.svg")),
    ("PINNED", Kind::Plain, include_str!("../../../assets/icons/pinned.svg")),
    ("RADIOBUT_OFF", Kind::Plain, include_str!("../../../assets/icons/radiobut_off.svg")),
    ("RADIOBUT_ON", Kind::Plain, include_str!("../../../assets/icons/radiobut_on.svg")),
    ("RECORD_OFF", Kind::Plain, include_str!("../../../assets/icons/record_off.svg")),
    ("RECORD_ON", Kind::Color, include_str!("../../../assets/icons/record_on.svg")),
    ("RESTRICT_RENDER_ON", Kind::Plain, include_str!("../../../assets/icons/restrict_render_on.svg")),
    ("RESTRICT_RENDER_OFF", Kind::Plain, include_str!("../../../assets/icons/restrict_render_off.svg")),
    ("RESTRICT_SELECT_ON", Kind::Plain, include_str!("../../../assets/icons/restrict_select_on.svg")),
    ("RESTRICT_SELECT_OFF", Kind::Plain, include_str!("../../../assets/icons/restrict_select_off.svg")),
    ("RESTRICT_VIEW_ON", Kind::Plain, include_str!("../../../assets/icons/restrict_view_on.svg")),
    ("RESTRICT_VIEW_OFF", Kind::Plain, include_str!("../../../assets/icons/restrict_view_off.svg")),
    ("RIGHTARROW", Kind::Plain, include_str!("../../../assets/icons/rightarrow.svg")),
    ("DOWNARROW_HLT", Kind::Plain, include_str!("../../../assets/icons/downarrow_hlt.svg")),
    ("SELECT_INTERSECT", Kind::Plain, include_str!("../../../assets/icons/select_intersect.svg")),
    ("SELECT_DIFFERENCE", Kind::Plain, include_str!("../../../assets/icons/select_difference.svg")),
    ("SNAP_OFF", Kind::Plain, include_str!("../../../assets/icons/snap_off.svg")),
    ("SNAP_ON", Kind::Plain, include_str!("../../../assets/icons/snap_on.svg")),
    ("PLAYHEAD_SNAP_OFF", Kind::Plain, include_str!("../../../assets/icons/playhead_snap_off.svg")),
    ("PLAYHEAD_SNAP_ON", Kind::Plain, include_str!("../../../assets/icons/playhead_snap_on.svg")),
    ("UNLOCKED", Kind::Plain, include_str!("../../../assets/icons/unlocked.svg")),
    ("LOCKED", Kind::Plain, include_str!("../../../assets/icons/locked.svg")),
    ("VIS_SEL_11", Kind::Plain, include_str!("../../../assets/icons/vis_sel_11.svg")),
    ("VIS_SEL_10", Kind::Plain, include_str!("../../../assets/icons/vis_sel_10.svg")),
    ("VIS_SEL_01", Kind::Plain, include_str!("../../../assets/icons/vis_sel_01.svg")),
    ("VIS_SEL_00", Kind::Plain, include_str!("../../../assets/icons/vis_sel_00.svg")),
    ("CANCEL", Kind::Plain, include_str!("../../../assets/icons/cancel.svg")),
    ("ERROR", Kind::Plain, include_str!("../../../assets/icons/error.svg")),
    ("QUESTION", Kind::Plain, include_str!("../../../assets/icons/question.svg")),
    ("STATUS_ERROR", Kind::Plain, include_str!("../../../assets/icons/status_error.svg")),
    ("STATUS_ERROR_FILLED", Kind::Plain, include_str!("../../../assets/icons/status_error_filled.svg")),
    ("STATUS_INFO", Kind::Plain, include_str!("../../../assets/icons/status_info.svg")),
    ("STATUS_INFO_FILLED", Kind::Plain, include_str!("../../../assets/icons/status_info_filled.svg")),
    ("STATUS_WARNING", Kind::Plain, include_str!("../../../assets/icons/status_warning.svg")),
    ("STATUS_WARNING_FILLED", Kind::Plain, include_str!("../../../assets/icons/status_warning_filled.svg")),
    ("ADD", Kind::Plain, include_str!("../../../assets/icons/add.svg")),
    ("ARROW_LEFTRIGHT", Kind::Plain, include_str!("../../../assets/icons/arrow_leftright.svg")),
    ("AUTO", Kind::Plain, include_str!("../../../assets/icons/auto.svg")),
    ("BLENDER", Kind::Plain, include_str!("../../../assets/icons/blender.svg")),
    ("BORDERMOVE", Kind::Plain, include_str!("../../../assets/icons/bordermove.svg")),
    ("BRUSHES_ALL", Kind::Plain, include_str!("../../../assets/icons/brushes_all.svg")),
    ("CHECKMARK", Kind::Plain, include_str!("../../../assets/icons/checkmark.svg")),
    ("COLLAPSEMENU", Kind::Plain, include_str!("../../../assets/icons/collapsemenu.svg")),
    ("COLLECTION_NEW", Kind::Plain, include_str!("../../../assets/icons/collection_new.svg")),
    ("COLOR", Kind::Plain, include_str!("../../../assets/icons/color.svg")),
    ("COPY_ID", Kind::Plain, include_str!("../../../assets/icons/copy_id.svg")),
    ("DISCLOSURE_TRI_DOWN", Kind::Plain, include_str!("../../../assets/icons/disclosure_tri_down.svg")),
    ("DISCLOSURE_TRI_RIGHT", Kind::Plain, include_str!("../../../assets/icons/disclosure_tri_right.svg")),
    ("DOT", Kind::Plain, include_str!("../../../assets/icons/dot.svg")),
    ("DRIVER_DISTANCE", Kind::Plain, include_str!("../../../assets/icons/driver_distance.svg")),
    ("DRIVER_ROTATIONAL_DIFFERENCE", Kind::Plain, include_str!("../../../assets/icons/driver_rotational_difference.svg")),
    ("DRIVER_TRANSFORM", Kind::Plain, include_str!("../../../assets/icons/driver_transform.svg")),
    ("DUPLICATE", Kind::Plain, include_str!("../../../assets/icons/duplicate.svg")),
    ("EYEDROPPER", Kind::Plain, include_str!("../../../assets/icons/eyedropper.svg")),
    ("FCURVE_SNAPSHOT", Kind::Plain, include_str!("../../../assets/icons/fcurve_snapshot.svg")),
    ("FILE_NEW", Kind::Plain, include_str!("../../../assets/icons/file_new.svg")),
    ("FILE_TICK", Kind::Plain, include_str!("../../../assets/icons/file_tick.svg")),
    ("FREEZE", Kind::Plain, include_str!("../../../assets/icons/freeze.svg")),
    ("FULLSCREEN_ENTER", Kind::Plain, include_str!("../../../assets/icons/fullscreen_enter.svg")),
    ("FULLSCREEN_EXIT", Kind::Plain, include_str!("../../../assets/icons/fullscreen_exit.svg")),
    ("GHOST_DISABLED", Kind::Plain, include_str!("../../../assets/icons/ghost_disabled.svg")),
    ("GHOST_ENABLED", Kind::Plain, include_str!("../../../assets/icons/ghost_enabled.svg")),
    ("GRIP", Kind::Plain, include_str!("../../../assets/icons/grip.svg")),
    ("GRIP_V", Kind::Plain, include_str!("../../../assets/icons/grip_v.svg")),
    ("GRIP_CORNER_BOTTOM_RIGHT", Kind::Plain, include_str!("../../../assets/icons/grip_corner_bottom_right.svg")),
    ("HAND", Kind::Plain, include_str!("../../../assets/icons/hand.svg")),
    ("HELP", Kind::Plain, include_str!("../../../assets/icons/help.svg")),
    ("LINKED", Kind::Plain, include_str!("../../../assets/icons/linked.svg")),
    ("MENU_PANEL", Kind::Plain, include_str!("../../../assets/icons/menu_panel.svg")),
    ("NODE_SEL", Kind::Plain, include_str!("../../../assets/icons/node_sel.svg")),
    ("NODE", Kind::Plain, include_str!("../../../assets/icons/node.svg")),
    ("OBJECT_HIDDEN", Kind::Plain, include_str!("../../../assets/icons/object_hidden.svg")),
    ("OPTIONS", Kind::Plain, include_str!("../../../assets/icons/options.svg")),
    ("PANEL_CLOSE", Kind::Plain, include_str!("../../../assets/icons/panel_close.svg")),
    ("PLUGIN", Kind::Plain, include_str!("../../../assets/icons/plugin.svg")),
    ("PLUS", Kind::Plain, include_str!("../../../assets/icons/plus.svg")),
    ("PRESET_NEW", Kind::Plain, include_str!("../../../assets/icons/preset_new.svg")),
    ("PROJECT", Kind::Plain, include_str!("../../../assets/icons/project.svg")),
    ("QUIT", Kind::Plain, include_str!("../../../assets/icons/quit.svg")),
    ("RECOVER_LAST", Kind::Plain, include_str!("../../../assets/icons/recover_last.svg")),
    ("REMOVE", Kind::Plain, include_str!("../../../assets/icons/remove.svg")),
    ("RIGHTARROW_THIN", Kind::Plain, include_str!("../../../assets/icons/rightarrow_thin.svg")),
    ("SCREEN_BACK", Kind::Plain, include_str!("../../../assets/icons/screen_back.svg")),
    ("STATUSBAR", Kind::Plain, include_str!("../../../assets/icons/statusbar.svg")),
    ("STYLUS_PRESSURE", Kind::Plain, include_str!("../../../assets/icons/stylus_pressure.svg")),
    ("THREE_DOTS", Kind::Plain, include_str!("../../../assets/icons/three_dots.svg")),
    ("TOPBAR", Kind::Plain, include_str!("../../../assets/icons/topbar.svg")),
    ("TRASH", Kind::Plain, include_str!("../../../assets/icons/trash.svg")),
    ("TRIA_DOWN", Kind::Plain, include_str!("../../../assets/icons/tria_down.svg")),
    ("TRIA_LEFT", Kind::Plain, include_str!("../../../assets/icons/tria_left.svg")),
    ("TRIA_RIGHT", Kind::Plain, include_str!("../../../assets/icons/tria_right.svg")),
    ("TRIA_UP", Kind::Plain, include_str!("../../../assets/icons/tria_up.svg")),
    ("UNLINKED", Kind::Plain, include_str!("../../../assets/icons/unlinked.svg")),
    ("URL", Kind::Plain, include_str!("../../../assets/icons/url.svg")),
    ("VIEWZOOM", Kind::Plain, include_str!("../../../assets/icons/viewzoom.svg")),
    ("WINDOW", Kind::Plain, include_str!("../../../assets/icons/window.svg")),
    ("WORKSPACE", Kind::Plain, include_str!("../../../assets/icons/workspace.svg")),
    ("X", Kind::Plain, include_str!("../../../assets/icons/x.svg")),
    ("ZOOM_ALL", Kind::Plain, include_str!("../../../assets/icons/zoom_all.svg")),
    ("ZOOM_IN", Kind::Plain, include_str!("../../../assets/icons/zoom_in.svg")),
    ("ZOOM_OUT", Kind::Plain, include_str!("../../../assets/icons/zoom_out.svg")),
    ("ZOOM_PREVIOUS", Kind::Plain, include_str!("../../../assets/icons/zoom_previous.svg")),
    ("ZOOM_SELECTED", Kind::Plain, include_str!("../../../assets/icons/zoom_selected.svg")),
    ("MODIFIER", Kind::Modifier, include_str!("../../../assets/icons/modifier.svg")),
    ("PARTICLES", Kind::Modifier, include_str!("../../../assets/icons/particles.svg")),
    ("PHYSICS", Kind::Modifier, include_str!("../../../assets/icons/physics.svg")),
    ("SHADERFX", Kind::Modifier, include_str!("../../../assets/icons/shaderfx.svg")),
    ("SPEAKER", Kind::ObjectData, include_str!("../../../assets/icons/speaker.svg")),
    ("OUTPUT", Kind::Scene, include_str!("../../../assets/icons/output.svg")),
    ("SCENE", Kind::Scene, include_str!("../../../assets/icons/scene.svg")),
    ("TOOL_SETTINGS", Kind::Scene, include_str!("../../../assets/icons/tool_settings.svg")),
    ("LIGHT", Kind::Shading, include_str!("../../../assets/icons/light.svg")),
    ("MATERIAL", Kind::Shading, include_str!("../../../assets/icons/material.svg")),
    ("TEXTURE", Kind::Shading, include_str!("../../../assets/icons/texture.svg")),
    ("WORLD", Kind::Shading, include_str!("../../../assets/icons/world.svg")),
    ("ANIM", Kind::Plain, include_str!("../../../assets/icons/anim.svg")),
    ("SCRIPT", Kind::Plain, include_str!("../../../assets/icons/script.svg")),
    ("GEOMETRY_NODES", Kind::Modifier, include_str!("../../../assets/icons/geometry_nodes.svg")),
    ("TEXT", Kind::ObjectData, include_str!("../../../assets/icons/text.svg")),
    ("ACTION", Kind::Plain, include_str!("../../../assets/icons/action.svg")),
    ("ASSET_MANAGER", Kind::Plain, include_str!("../../../assets/icons/asset_manager.svg")),
    ("CONSOLE", Kind::Plain, include_str!("../../../assets/icons/console.svg")),
    ("FILEBROWSER", Kind::Plain, include_str!("../../../assets/icons/filebrowser.svg")),
    ("GEOMETRY_SET", Kind::Plain, include_str!("../../../assets/icons/geometry_set.svg")),
    ("GRAPH", Kind::Plain, include_str!("../../../assets/icons/graph.svg")),
    ("IMAGE", Kind::Plain, include_str!("../../../assets/icons/image.svg")),
    ("INFO", Kind::Plain, include_str!("../../../assets/icons/info.svg")),
    ("NLA", Kind::Plain, include_str!("../../../assets/icons/nla.svg")),
    ("NODE_COMPOSITING", Kind::Plain, include_str!("../../../assets/icons/node_compositing.svg")),
    ("NODE_MATERIAL", Kind::Plain, include_str!("../../../assets/icons/node_material.svg")),
    ("NODE_TEXTURE", Kind::Plain, include_str!("../../../assets/icons/node_texture.svg")),
    ("NODETREE", Kind::Plain, include_str!("../../../assets/icons/nodetree.svg")),
    ("OUTLINER", Kind::Plain, include_str!("../../../assets/icons/outliner.svg")),
    ("PREFERENCES", Kind::Plain, include_str!("../../../assets/icons/preferences.svg")),
    ("PROPERTIES", Kind::Plain, include_str!("../../../assets/icons/properties.svg")),
    ("SEQUENCE", Kind::Plain, include_str!("../../../assets/icons/sequence.svg")),
    ("SOUND", Kind::Plain, include_str!("../../../assets/icons/sound.svg")),
    ("SPREADSHEET", Kind::Plain, include_str!("../../../assets/icons/spreadsheet.svg")),
    ("TIME", Kind::Plain, include_str!("../../../assets/icons/time.svg")),
    ("TRACKER", Kind::Plain, include_str!("../../../assets/icons/tracker.svg")),
    ("UV", Kind::Plain, include_str!("../../../assets/icons/uv.svg")),
    ("VIEW3D", Kind::Plain, include_str!("../../../assets/icons/view3d.svg")),
    ("EDITMODE_HLT", Kind::Plain, include_str!("../../../assets/icons/editmode_hlt.svg")),
    ("OBJECT_DATAMODE", Kind::Plain, include_str!("../../../assets/icons/object_datamode.svg")),
    ("PARTICLEMODE", Kind::Plain, include_str!("../../../assets/icons/particlemode.svg")),
    ("POSE_HLT", Kind::Plain, include_str!("../../../assets/icons/pose_hlt.svg")),
    ("SCULPTMODE_HLT", Kind::Plain, include_str!("../../../assets/icons/sculptmode_hlt.svg")),
    ("TPAINT_HLT", Kind::Plain, include_str!("../../../assets/icons/tpaint_hlt.svg")),
    ("UV_DATA", Kind::Plain, include_str!("../../../assets/icons/uv_data.svg")),
    ("VPAINT_HLT", Kind::Plain, include_str!("../../../assets/icons/vpaint_hlt.svg")),
    ("WPAINT_HLT", Kind::Plain, include_str!("../../../assets/icons/wpaint_hlt.svg")),
    ("TRACKER_DATA", Kind::Plain, include_str!("../../../assets/icons/tracker_data.svg")),
    ("TRACKING_BACKWARDS_SINGLE", Kind::Plain, include_str!("../../../assets/icons/tracking_backwards_single.svg")),
    ("TRACKING_BACKWARDS", Kind::Plain, include_str!("../../../assets/icons/tracking_backwards.svg")),
    ("TRACKING_CLEAR_BACKWARDS", Kind::Plain, include_str!("../../../assets/icons/tracking_clear_backwards.svg")),
    ("TRACKING_CLEAR_FORWARDS", Kind::Plain, include_str!("../../../assets/icons/tracking_clear_forwards.svg")),
    ("TRACKING_FORWARDS_SINGLE", Kind::Plain, include_str!("../../../assets/icons/tracking_forwards_single.svg")),
    ("TRACKING_FORWARDS", Kind::Plain, include_str!("../../../assets/icons/tracking_forwards.svg")),
    ("TRACKING_REFINE_BACKWARDS", Kind::Plain, include_str!("../../../assets/icons/tracking_refine_backwards.svg")),
    ("TRACKING_REFINE_FORWARDS", Kind::Plain, include_str!("../../../assets/icons/tracking_refine_forwards.svg")),
    ("TRACKING", Kind::Plain, include_str!("../../../assets/icons/tracking.svg")),
    ("GROUP", Kind::Collection, include_str!("../../../assets/icons/group.svg")),
    ("CONSTRAINT_BONE", Kind::Modifier, include_str!("../../../assets/icons/constraint_bone.svg")),
    ("CONSTRAINT", Kind::Modifier, include_str!("../../../assets/icons/constraint.svg")),
    ("ARMATURE_DATA", Kind::ObjectData, include_str!("../../../assets/icons/armature_data.svg")),
    ("BONE_DATA", Kind::ObjectData, include_str!("../../../assets/icons/bone_data.svg")),
    ("CAMERA_DATA", Kind::ObjectData, include_str!("../../../assets/icons/camera_data.svg")),
    ("CURVE_DATA", Kind::ObjectData, include_str!("../../../assets/icons/curve_data.svg")),
    ("EMPTY_DATA", Kind::ObjectData, include_str!("../../../assets/icons/empty_data.svg")),
    ("FONT_DATA", Kind::ObjectData, include_str!("../../../assets/icons/font_data.svg")),
    ("LATTICE_DATA", Kind::ObjectData, include_str!("../../../assets/icons/lattice_data.svg")),
    ("LIGHT_DATA", Kind::ObjectData, include_str!("../../../assets/icons/light_data.svg")),
    ("MESH_DATA", Kind::ObjectData, include_str!("../../../assets/icons/mesh_data.svg")),
    ("META_DATA", Kind::ObjectData, include_str!("../../../assets/icons/meta_data.svg")),
    ("PARTICLE_DATA", Kind::ObjectData, include_str!("../../../assets/icons/particle_data.svg")),
    ("SHAPEKEY_DATA", Kind::ObjectData, include_str!("../../../assets/icons/shapekey_data.svg")),
    ("SURFACE_DATA", Kind::ObjectData, include_str!("../../../assets/icons/surface_data.svg")),
    ("OBJECT_DATA", Kind::Object, include_str!("../../../assets/icons/object_data.svg")),
    ("RENDER_RESULT", Kind::Scene, include_str!("../../../assets/icons/render_result.svg")),
    ("RENDERLAYERS", Kind::Scene, include_str!("../../../assets/icons/renderlayers.svg")),
    ("SCENE_DATA", Kind::Scene, include_str!("../../../assets/icons/scene_data.svg")),
    ("BRUSH_DATA", Kind::Shading, include_str!("../../../assets/icons/brush_data.svg")),
    ("IMAGE_DATA", Kind::Shading, include_str!("../../../assets/icons/image_data.svg")),
    ("LINE_DATA", Kind::Shading, include_str!("../../../assets/icons/line_data.svg")),
    ("MATERIAL_DATA", Kind::Shading, include_str!("../../../assets/icons/material_data.svg")),
    ("TEXTURE_DATA", Kind::Shading, include_str!("../../../assets/icons/texture_data.svg")),
    ("WORLD_DATA", Kind::Shading, include_str!("../../../assets/icons/world_data.svg")),
    ("ANIM_DATA", Kind::Plain, include_str!("../../../assets/icons/anim_data.svg")),
    ("BOIDS", Kind::Plain, include_str!("../../../assets/icons/boids.svg")),
    ("CAMERA_STEREO", Kind::Plain, include_str!("../../../assets/icons/camera_stereo.svg")),
    ("COMMUNITY", Kind::Plain, include_str!("../../../assets/icons/community.svg")),
    ("FACE_MAPS", Kind::Plain, include_str!("../../../assets/icons/face_maps.svg")),
    ("FCURVE", Kind::Plain, include_str!("../../../assets/icons/fcurve.svg")),
    ("FILE", Kind::Plain, include_str!("../../../assets/icons/file.svg")),
    ("GREASEPENCIL", Kind::Plain, include_str!("../../../assets/icons/greasepencil.svg")),
    ("GREASEPENCIL_LAYER_GROUP", Kind::Plain, include_str!("../../../assets/icons/greasepencil_layer_group.svg")),
    ("GROUP_BONE", Kind::Plain, include_str!("../../../assets/icons/group_bone.svg")),
    ("GROUP_UVS", Kind::Plain, include_str!("../../../assets/icons/group_uvs.svg")),
    ("GROUP_VCOL", Kind::Plain, include_str!("../../../assets/icons/group_vcol.svg")),
    ("GROUP_VERTEX", Kind::Plain, include_str!("../../../assets/icons/group_vertex.svg")),
    ("LIBRARY_DATA_BROKEN", Kind::Plain, include_str!("../../../assets/icons/library_data_broken.svg")),
    ("LIBRARY_DATA_DIRECT", Kind::Plain, include_str!("../../../assets/icons/library_data_direct.svg")),
    ("LIBRARY_DATA_OVERRIDE", Kind::Plain, include_str!("../../../assets/icons/library_data_override.svg")),
    ("ORPHAN_DATA", Kind::Plain, include_str!("../../../assets/icons/orphan_data.svg")),
    ("PACKAGE", Kind::Plain, include_str!("../../../assets/icons/package.svg")),
    ("PRESET", Kind::Plain, include_str!("../../../assets/icons/preset.svg")),
    ("RENDER_ANIMATION", Kind::Plain, include_str!("../../../assets/icons/render_animation.svg")),
    ("RENDER_STILL", Kind::Plain, include_str!("../../../assets/icons/render_still.svg")),
    ("RNA", Kind::Plain, include_str!("../../../assets/icons/rna.svg")),
    ("STRANDS", Kind::Plain, include_str!("../../../assets/icons/strands.svg")),
    ("UGLYPACKAGE", Kind::Plain, include_str!("../../../assets/icons/uglypackage.svg")),
    ("GP_DRAW_STROKE", Kind::Plain, include_str!("../../../assets/icons/gp_draw_stroke.svg")),
    ("GP_DRAW_FILL", Kind::Plain, include_str!("../../../assets/icons/gp_draw_fill.svg")),
    ("GP_DRAW_BOTH", Kind::Plain, include_str!("../../../assets/icons/gp_draw_both.svg")),
    ("GP_CYCLIC_STROKE", Kind::Plain, include_str!("../../../assets/icons/gp_cyclic_stroke.svg")),
    ("MOUSE_LMB", Kind::Plain, include_str!("../../../assets/icons/mouse_lmb.svg")),
    ("MOUSE_MMB", Kind::Plain, include_str!("../../../assets/icons/mouse_mmb.svg")),
    ("MOUSE_RMB", Kind::Plain, include_str!("../../../assets/icons/mouse_rmb.svg")),
    ("MOUSE_MMB_SCROLL", Kind::Plain, include_str!("../../../assets/icons/mouse_mmb_scroll.svg")),
    ("MOUSE_LMB_2X", Kind::Plain, include_str!("../../../assets/icons/mouse_lmb_2x.svg")),
    ("MOUSE_MOVE", Kind::Plain, include_str!("../../../assets/icons/mouse_move.svg")),
    ("MOUSE_LMB_DRAG", Kind::Plain, include_str!("../../../assets/icons/mouse_lmb_drag.svg")),
    ("MOUSE_MMB_DRAG", Kind::Plain, include_str!("../../../assets/icons/mouse_mmb_drag.svg")),
    ("MOUSE_RMB_DRAG", Kind::Plain, include_str!("../../../assets/icons/mouse_rmb_drag.svg")),
    ("DECORATE_ANIMATE", Kind::Plain, include_str!("../../../assets/icons/decorate_animate.svg")),
    ("DECORATE_DRIVER", Kind::Plain, include_str!("../../../assets/icons/decorate_driver.svg")),
    ("DECORATE_KEYFRAME", Kind::Plain, include_str!("../../../assets/icons/decorate_keyframe.svg")),
    ("DECORATE_LIBRARY_OVERRIDE", Kind::Plain, include_str!("../../../assets/icons/decorate_library_override.svg")),
    ("DECORATE_LINKED", Kind::Plain, include_str!("../../../assets/icons/decorate_linked.svg")),
    ("DECORATE_OVERRIDE", Kind::Plain, include_str!("../../../assets/icons/decorate_override.svg")),
    ("DECORATE", Kind::Plain, include_str!("../../../assets/icons/decorate.svg")),
    ("OUTLINER_COLLECTION", Kind::Color, include_str!("../../../assets/icons/outliner_collection.svg")),
    ("COLLECTION_COLOR_01", Kind::Color, include_str!("../../../assets/icons/collection_color_01.svg")),
    ("COLLECTION_COLOR_02", Kind::Color, include_str!("../../../assets/icons/collection_color_02.svg")),
    ("COLLECTION_COLOR_03", Kind::Color, include_str!("../../../assets/icons/collection_color_03.svg")),
    ("COLLECTION_COLOR_04", Kind::Color, include_str!("../../../assets/icons/collection_color_04.svg")),
    ("COLLECTION_COLOR_05", Kind::Color, include_str!("../../../assets/icons/collection_color_05.svg")),
    ("COLLECTION_COLOR_06", Kind::Color, include_str!("../../../assets/icons/collection_color_06.svg")),
    ("COLLECTION_COLOR_07", Kind::Color, include_str!("../../../assets/icons/collection_color_07.svg")),
    ("COLLECTION_COLOR_08", Kind::Color, include_str!("../../../assets/icons/collection_color_08.svg")),
    ("CURVES_DATA", Kind::ObjectData, include_str!("../../../assets/icons/curves_data.svg")),
    ("OUTLINER_DATA_ARMATURE", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_armature.svg")),
    ("OUTLINER_DATA_CAMERA", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_camera.svg")),
    ("OUTLINER_DATA_CURVE", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_curve.svg")),
    ("OUTLINER_DATA_CURVES", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_curves.svg")),
    ("OUTLINER_DATA_EMPTY", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_empty.svg")),
    ("OUTLINER_DATA_FONT", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_font.svg")),
    ("OUTLINER_DATA_GP_LAYER", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_gp_layer.svg")),
    ("OUTLINER_DATA_GREASEPENCIL", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_greasepencil.svg")),
    ("OUTLINER_DATA_LATTICE", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_lattice.svg")),
    ("OUTLINER_DATA_LIGHT", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_light.svg")),
    ("OUTLINER_DATA_LIGHTPROBE", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_lightprobe.svg")),
    ("OUTLINER_DATA_MESH", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_mesh.svg")),
    ("OUTLINER_DATA_META", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_meta.svg")),
    ("OUTLINER_DATA_POINTCLOUD", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_pointcloud.svg")),
    ("OUTLINER_DATA_SPEAKER", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_speaker.svg")),
    ("OUTLINER_DATA_SURFACE", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_surface.svg")),
    ("OUTLINER_DATA_VOLUME", Kind::ObjectData, include_str!("../../../assets/icons/outliner_data_volume.svg")),
    ("POINTCLOUD_DATA", Kind::ObjectData, include_str!("../../../assets/icons/pointcloud_data.svg")),
    ("POINTCLOUD_POINT", Kind::ObjectData, include_str!("../../../assets/icons/pointcloud_point.svg")),
    ("VOLUME_DATA", Kind::ObjectData, include_str!("../../../assets/icons/volume_data.svg")),
    ("OUTLINER_OB_ARMATURE", Kind::Object, include_str!("../../../assets/icons/outliner_ob_armature.svg")),
    ("OUTLINER_OB_CAMERA", Kind::Object, include_str!("../../../assets/icons/outliner_ob_camera.svg")),
    ("OUTLINER_OB_CURVE", Kind::Object, include_str!("../../../assets/icons/outliner_ob_curve.svg")),
    ("OUTLINER_OB_CURVES", Kind::Object, include_str!("../../../assets/icons/outliner_ob_curves.svg")),
    ("OUTLINER_OB_EMPTY", Kind::Object, include_str!("../../../assets/icons/outliner_ob_empty.svg")),
    ("OUTLINER_OB_FONT", Kind::Object, include_str!("../../../assets/icons/outliner_ob_font.svg")),
    ("OUTLINER_OB_FORCE_FIELD", Kind::Object, include_str!("../../../assets/icons/outliner_ob_force_field.svg")),
    ("OUTLINER_OB_GREASEPENCIL", Kind::Object, include_str!("../../../assets/icons/outliner_ob_greasepencil.svg")),
    ("OUTLINER_OB_GROUP_INSTANCE", Kind::Object, include_str!("../../../assets/icons/outliner_ob_group_instance.svg")),
    ("OUTLINER_OB_IMAGE", Kind::Object, include_str!("../../../assets/icons/outliner_ob_image.svg")),
    ("OUTLINER_OB_LATTICE", Kind::Object, include_str!("../../../assets/icons/outliner_ob_lattice.svg")),
    ("OUTLINER_OB_LIGHT", Kind::Object, include_str!("../../../assets/icons/outliner_ob_light.svg")),
    ("OUTLINER_OB_LIGHTPROBE", Kind::Object, include_str!("../../../assets/icons/outliner_ob_lightprobe.svg")),
    ("OUTLINER_OB_MESH", Kind::Object, include_str!("../../../assets/icons/outliner_ob_mesh.svg")),
    ("OUTLINER_OB_META", Kind::Object, include_str!("../../../assets/icons/outliner_ob_meta.svg")),
    ("OUTLINER_OB_POINTCLOUD", Kind::Object, include_str!("../../../assets/icons/outliner_ob_pointcloud.svg")),
    ("OUTLINER_OB_SPEAKER", Kind::Object, include_str!("../../../assets/icons/outliner_ob_speaker.svg")),
    ("OUTLINER_OB_SURFACE", Kind::Object, include_str!("../../../assets/icons/outliner_ob_surface.svg")),
    ("OUTLINER_OB_VOLUME", Kind::Object, include_str!("../../../assets/icons/outliner_ob_volume.svg")),
    ("GP_MULTIFRAME_EDITING", Kind::Plain, include_str!("../../../assets/icons/gp_multiframe_editing.svg")),
    ("GP_ONLY_SELECTED", Kind::Plain, include_str!("../../../assets/icons/gp_only_selected.svg")),
    ("GP_SELECT_BETWEEN_STROKES", Kind::Plain, include_str!("../../../assets/icons/gp_select_between_strokes.svg")),
    ("GP_SELECT_POINTS", Kind::Plain, include_str!("../../../assets/icons/gp_select_points.svg")),
    ("GP_SELECT_STROKES", Kind::Plain, include_str!("../../../assets/icons/gp_select_strokes.svg")),
    ("HOLDOUT_OFF", Kind::Plain, include_str!("../../../assets/icons/holdout_off.svg")),
    ("HOLDOUT_ON", Kind::Plain, include_str!("../../../assets/icons/holdout_on.svg")),
    ("MODIFIER_OFF", Kind::Plain, include_str!("../../../assets/icons/modifier_off.svg")),
    ("MODIFIER_ON", Kind::Plain, include_str!("../../../assets/icons/modifier_on.svg")),
    ("RESTRICT_COLOR_OFF", Kind::Plain, include_str!("../../../assets/icons/restrict_color_off.svg")),
    ("RESTRICT_COLOR_ON", Kind::Plain, include_str!("../../../assets/icons/restrict_color_on.svg")),
    ("RESTRICT_INSTANCED_OFF", Kind::Plain, include_str!("../../../assets/icons/restrict_instanced_off.svg")),
    ("RESTRICT_INSTANCED_ON", Kind::Plain, include_str!("../../../assets/icons/restrict_instanced_on.svg")),
    ("LIGHT_AREA", Kind::ObjectData, include_str!("../../../assets/icons/light_area.svg")),
    ("LIGHT_HEMI", Kind::ObjectData, include_str!("../../../assets/icons/light_hemi.svg")),
    ("LIGHT_POINT", Kind::ObjectData, include_str!("../../../assets/icons/light_point.svg")),
    ("LIGHT_SPOT", Kind::ObjectData, include_str!("../../../assets/icons/light_spot.svg")),
    ("LIGHT_SUN", Kind::ObjectData, include_str!("../../../assets/icons/light_sun.svg")),
    ("LIGHTPROBE_PLANE", Kind::ObjectData, include_str!("../../../assets/icons/lightprobe_plane.svg")),
    ("LIGHTPROBE_SPHERE", Kind::ObjectData, include_str!("../../../assets/icons/lightprobe_sphere.svg")),
    ("LIGHTPROBE_VOLUME", Kind::ObjectData, include_str!("../../../assets/icons/lightprobe_volume.svg")),
    ("COLOR_BLUE", Kind::Plain, include_str!("../../../assets/icons/color_blue.svg")),
    ("COLOR_GREEN", Kind::Plain, include_str!("../../../assets/icons/color_green.svg")),
    ("COLOR_RED", Kind::Plain, include_str!("../../../assets/icons/color_red.svg")),
    ("CONE", Kind::Plain, include_str!("../../../assets/icons/cone.svg")),
    ("CUBE", Kind::Plain, include_str!("../../../assets/icons/cube.svg")),
    ("CURVE_BEZCIRCLE", Kind::Plain, include_str!("../../../assets/icons/curve_bezcircle.svg")),
    ("CURVE_BEZCURVE", Kind::Plain, include_str!("../../../assets/icons/curve_bezcurve.svg")),
    ("CURVE_NCIRCLE", Kind::Plain, include_str!("../../../assets/icons/curve_ncircle.svg")),
    ("CURVE_NCURVE", Kind::Plain, include_str!("../../../assets/icons/curve_ncurve.svg")),
    ("CURVE_PATH", Kind::Plain, include_str!("../../../assets/icons/curve_path.svg")),
    ("CURVES", Kind::Plain, include_str!("../../../assets/icons/curves.svg")),
    ("EMPTY_ARROWS", Kind::Plain, include_str!("../../../assets/icons/empty_arrows.svg")),
    ("EMPTY_AXIS", Kind::Plain, include_str!("../../../assets/icons/empty_axis.svg")),
    ("EMPTY_SINGLE_ARROW", Kind::Plain, include_str!("../../../assets/icons/empty_single_arrow.svg")),
    ("MESH_CAPSULE", Kind::Plain, include_str!("../../../assets/icons/mesh_capsule.svg")),
    ("MESH_CIRCLE", Kind::Plain, include_str!("../../../assets/icons/mesh_circle.svg")),
    ("MESH_CONE", Kind::Plain, include_str!("../../../assets/icons/mesh_cone.svg")),
    ("MESH_CUBE", Kind::Plain, include_str!("../../../assets/icons/mesh_cube.svg")),
    ("MESH_CYLINDER", Kind::Plain, include_str!("../../../assets/icons/mesh_cylinder.svg")),
    ("MESH_GRID", Kind::Plain, include_str!("../../../assets/icons/mesh_grid.svg")),
    ("MESH_ICOSPHERE", Kind::Plain, include_str!("../../../assets/icons/mesh_icosphere.svg")),
    ("MESH_MONKEY", Kind::Plain, include_str!("../../../assets/icons/mesh_monkey.svg")),
    ("MESH_PLANE", Kind::Plain, include_str!("../../../assets/icons/mesh_plane.svg")),
    ("MESH_TORUS", Kind::Plain, include_str!("../../../assets/icons/mesh_torus.svg")),
    ("MESH_UVSPHERE", Kind::Plain, include_str!("../../../assets/icons/mesh_uvsphere.svg")),
    ("MESH_QUADSPHERE", Kind::Plain, include_str!("../../../assets/icons/mesh_quadsphere.svg")),
    ("META_BALL", Kind::Plain, include_str!("../../../assets/icons/meta_ball.svg")),
    ("META_CAPSULE", Kind::Plain, include_str!("../../../assets/icons/meta_capsule.svg")),
    ("META_CUBE", Kind::Plain, include_str!("../../../assets/icons/meta_cube.svg")),
    ("META_ELLIPSOID", Kind::Plain, include_str!("../../../assets/icons/meta_ellipsoid.svg")),
    ("META_PLANE", Kind::Plain, include_str!("../../../assets/icons/meta_plane.svg")),
    ("MONKEY", Kind::Plain, include_str!("../../../assets/icons/monkey.svg")),
    ("SPHERE", Kind::Plain, include_str!("../../../assets/icons/sphere.svg")),
    ("STROKE", Kind::Plain, include_str!("../../../assets/icons/stroke.svg")),
    ("SURFACE_NCIRCLE", Kind::Plain, include_str!("../../../assets/icons/surface_ncircle.svg")),
    ("SURFACE_NCURVE", Kind::Plain, include_str!("../../../assets/icons/surface_ncurve.svg")),
    ("SURFACE_NCYLINDER", Kind::Plain, include_str!("../../../assets/icons/surface_ncylinder.svg")),
    ("SURFACE_NSPHERE", Kind::Plain, include_str!("../../../assets/icons/surface_nsphere.svg")),
    ("SURFACE_NSURFACE", Kind::Plain, include_str!("../../../assets/icons/surface_nsurface.svg")),
    ("SURFACE_NTORUS", Kind::Plain, include_str!("../../../assets/icons/surface_ntorus.svg")),
    ("TRIA_DOWN_BAR", Kind::Plain, include_str!("../../../assets/icons/tria_down_bar.svg")),
    ("TRIA_LEFT_BAR", Kind::Plain, include_str!("../../../assets/icons/tria_left_bar.svg")),
    ("TRIA_RIGHT_BAR", Kind::Plain, include_str!("../../../assets/icons/tria_right_bar.svg")),
    ("TRIA_UP_BAR", Kind::Plain, include_str!("../../../assets/icons/tria_up_bar.svg")),
    ("AREA_DOCK", Kind::Plain, include_str!("../../../assets/icons/area_dock.svg")),
    ("AREA_JOIN_DOWN", Kind::Plain, include_str!("../../../assets/icons/area_join_down.svg")),
    ("AREA_JOIN_LEFT", Kind::Plain, include_str!("../../../assets/icons/area_join_left.svg")),
    ("AREA_JOIN_UP", Kind::Plain, include_str!("../../../assets/icons/area_join_up.svg")),
    ("AREA_JOIN", Kind::Plain, include_str!("../../../assets/icons/area_join.svg")),
    ("AREA_SWAP", Kind::Plain, include_str!("../../../assets/icons/area_swap.svg")),
    ("FORCE_BOID", Kind::Plain, include_str!("../../../assets/icons/force_boid.svg")),
    ("FORCE_CHARGE", Kind::Plain, include_str!("../../../assets/icons/force_charge.svg")),
    ("FORCE_CURVE", Kind::Plain, include_str!("../../../assets/icons/force_curve.svg")),
    ("FORCE_DRAG", Kind::Plain, include_str!("../../../assets/icons/force_drag.svg")),
    ("FORCE_FLUIDFLOW", Kind::Plain, include_str!("../../../assets/icons/force_fluidflow.svg")),
    ("FORCE_FORCE", Kind::Plain, include_str!("../../../assets/icons/force_force.svg")),
    ("FORCE_HARMONIC", Kind::Plain, include_str!("../../../assets/icons/force_harmonic.svg")),
    ("FORCE_LENNARDJONES", Kind::Plain, include_str!("../../../assets/icons/force_lennardjones.svg")),
    ("FORCE_MAGNETIC", Kind::Plain, include_str!("../../../assets/icons/force_magnetic.svg")),
    ("FORCE_TEXTURE", Kind::Plain, include_str!("../../../assets/icons/force_texture.svg")),
    ("FORCE_TURBULENCE", Kind::Plain, include_str!("../../../assets/icons/force_turbulence.svg")),
    ("FORCE_VORTEX", Kind::Plain, include_str!("../../../assets/icons/force_vortex.svg")),
    ("FORCE_WIND", Kind::Plain, include_str!("../../../assets/icons/force_wind.svg")),
    ("IMAGE_BACKGROUND", Kind::Plain, include_str!("../../../assets/icons/image_background.svg")),
    ("IMAGE_PLANE", Kind::Plain, include_str!("../../../assets/icons/image_plane.svg")),
    ("IMAGE_REFERENCE", Kind::Plain, include_str!("../../../assets/icons/image_reference.svg")),
    ("RENDER_SWAP_DIMENSIONS", Kind::Plain, include_str!("../../../assets/icons/render_swap_dimensions.svg")),
    ("RIGID_BODY_CONSTRAINT", Kind::Plain, include_str!("../../../assets/icons/rigid_body_constraint.svg")),
    ("RIGID_BODY", Kind::Plain, include_str!("../../../assets/icons/rigid_body.svg")),
    ("SPLIT_HORIZONTAL", Kind::Plain, include_str!("../../../assets/icons/split_horizontal.svg")),
    ("SPLIT_VERTICAL", Kind::Plain, include_str!("../../../assets/icons/split_vertical.svg")),
    ("ANCHOR_BOTTOM", Kind::Plain, include_str!("../../../assets/icons/anchor_bottom.svg")),
    ("ANCHOR_CENTER", Kind::Plain, include_str!("../../../assets/icons/anchor_center.svg")),
    ("ANCHOR_LEFT", Kind::Plain, include_str!("../../../assets/icons/anchor_left.svg")),
    ("ANCHOR_RIGHT", Kind::Plain, include_str!("../../../assets/icons/anchor_right.svg")),
    ("ANCHOR_TOP", Kind::Plain, include_str!("../../../assets/icons/anchor_top.svg")),
    ("NODE_CORNER", Kind::Plain, include_str!("../../../assets/icons/node_corner.svg")),
    ("NODE_INSERT_OFF", Kind::Plain, include_str!("../../../assets/icons/node_insert_off.svg")),
    ("NODE_INSERT_ON", Kind::Plain, include_str!("../../../assets/icons/node_insert_on.svg")),
    ("NODE_SIDE", Kind::Plain, include_str!("../../../assets/icons/node_side.svg")),
    ("NODE_TOP", Kind::Plain, include_str!("../../../assets/icons/node_top.svg")),
    ("SELECT_EXTEND", Kind::Plain, include_str!("../../../assets/icons/select_extend.svg")),
    ("SELECT_SET", Kind::Plain, include_str!("../../../assets/icons/select_set.svg")),
    ("SELECT_SUBTRACT", Kind::Plain, include_str!("../../../assets/icons/select_subtract.svg")),
    ("ALIGN_BOTTOM", Kind::Plain, include_str!("../../../assets/icons/align_bottom.svg")),
    ("ALIGN_CENTER", Kind::Plain, include_str!("../../../assets/icons/align_center.svg")),
    ("ALIGN_FLUSH", Kind::Plain, include_str!("../../../assets/icons/align_flush.svg")),
    ("ALIGN_JUSTIFY", Kind::Plain, include_str!("../../../assets/icons/align_justify.svg")),
    ("ALIGN_LEFT", Kind::Plain, include_str!("../../../assets/icons/align_left.svg")),
    ("ALIGN_MIDDLE", Kind::Plain, include_str!("../../../assets/icons/align_middle.svg")),
    ("ALIGN_RIGHT", Kind::Plain, include_str!("../../../assets/icons/align_right.svg")),
    ("ALIGN_TOP", Kind::Plain, include_str!("../../../assets/icons/align_top.svg")),
    ("BOLD", Kind::Plain, include_str!("../../../assets/icons/bold.svg")),
    ("ITALIC", Kind::Plain, include_str!("../../../assets/icons/italic.svg")),
    ("LINENUMBERS_OFF", Kind::Plain, include_str!("../../../assets/icons/linenumbers_off.svg")),
    ("LINENUMBERS_ON", Kind::Plain, include_str!("../../../assets/icons/linenumbers_on.svg")),
    ("SCRIPTPLUGINS", Kind::Plain, include_str!("../../../assets/icons/scriptplugins.svg")),
    ("SMALL_CAPS", Kind::Plain, include_str!("../../../assets/icons/small_caps.svg")),
    ("SYNTAX_OFF", Kind::Plain, include_str!("../../../assets/icons/syntax_off.svg")),
    ("SYNTAX_ON", Kind::Plain, include_str!("../../../assets/icons/syntax_on.svg")),
    ("UNDERLINE", Kind::Plain, include_str!("../../../assets/icons/underline.svg")),
    ("WORDWRAP_OFF", Kind::Plain, include_str!("../../../assets/icons/wordwrap_off.svg")),
    ("WORDWRAP_ON", Kind::Plain, include_str!("../../../assets/icons/wordwrap_on.svg")),
    ("CON_ACTION", Kind::Modifier, include_str!("../../../assets/icons/con_action.svg")),
    ("CON_ARMATURE", Kind::Modifier, include_str!("../../../assets/icons/con_armature.svg")),
    ("CON_GEOMETRYATTRIBUTE", Kind::Modifier, include_str!("../../../assets/icons/con_geometryattribute.svg")),
    ("CON_CAMERASOLVER", Kind::Modifier, include_str!("../../../assets/icons/con_camerasolver.svg")),
    ("CON_CHILDOF", Kind::Modifier, include_str!("../../../assets/icons/con_childof.svg")),
    ("CON_CLAMPTO", Kind::Modifier, include_str!("../../../assets/icons/con_clampto.svg")),
    ("CON_DISTLIMIT", Kind::Modifier, include_str!("../../../assets/icons/con_distlimit.svg")),
    ("CON_FLOOR", Kind::Modifier, include_str!("../../../assets/icons/con_floor.svg")),
    ("CON_FOLLOWPATH", Kind::Modifier, include_str!("../../../assets/icons/con_followpath.svg")),
    ("CON_FOLLOWTRACK", Kind::Modifier, include_str!("../../../assets/icons/con_followtrack.svg")),
    ("CON_KINEMATIC", Kind::Modifier, include_str!("../../../assets/icons/con_kinematic.svg")),
    ("CON_LOCKTRACK", Kind::Modifier, include_str!("../../../assets/icons/con_locktrack.svg")),
    ("CON_LOCLIKE", Kind::Modifier, include_str!("../../../assets/icons/con_loclike.svg")),
    ("CON_LOCLIMIT", Kind::Modifier, include_str!("../../../assets/icons/con_loclimit.svg")),
    ("CON_OBJECTSOLVER", Kind::Modifier, include_str!("../../../assets/icons/con_objectsolver.svg")),
    ("CON_PIVOT", Kind::Modifier, include_str!("../../../assets/icons/con_pivot.svg")),
    ("CON_ROTLIKE", Kind::Modifier, include_str!("../../../assets/icons/con_rotlike.svg")),
    ("CON_ROTLIMIT", Kind::Modifier, include_str!("../../../assets/icons/con_rotlimit.svg")),
    ("CON_SAMEVOL", Kind::Modifier, include_str!("../../../assets/icons/con_samevol.svg")),
    ("CON_SHRINKWRAP", Kind::Modifier, include_str!("../../../assets/icons/con_shrinkwrap.svg")),
    ("CON_SIZELIKE", Kind::Modifier, include_str!("../../../assets/icons/con_sizelike.svg")),
    ("CON_SIZELIMIT", Kind::Modifier, include_str!("../../../assets/icons/con_sizelimit.svg")),
    ("CON_SPLINEIK", Kind::Modifier, include_str!("../../../assets/icons/con_splineik.svg")),
    ("CON_STRETCHTO", Kind::Modifier, include_str!("../../../assets/icons/con_stretchto.svg")),
    ("CON_TRACKTO", Kind::Modifier, include_str!("../../../assets/icons/con_trackto.svg")),
    ("CON_TRANSFORM_CACHE", Kind::Modifier, include_str!("../../../assets/icons/con_transform_cache.svg")),
    ("CON_TRANSFORM", Kind::Modifier, include_str!("../../../assets/icons/con_transform.svg")),
    ("CON_TRANSLIKE", Kind::Modifier, include_str!("../../../assets/icons/con_translike.svg")),
    ("HOOK", Kind::Modifier, include_str!("../../../assets/icons/hook.svg")),
    ("MOD_ARMATURE", Kind::Modifier, include_str!("../../../assets/icons/mod_armature.svg")),
    ("MOD_ARRAY", Kind::Modifier, include_str!("../../../assets/icons/mod_array.svg")),
    ("MOD_BEVEL", Kind::Modifier, include_str!("../../../assets/icons/mod_bevel.svg")),
    ("MOD_BOOLEAN", Kind::Modifier, include_str!("../../../assets/icons/mod_boolean.svg")),
    ("MOD_BUILD", Kind::Modifier, include_str!("../../../assets/icons/mod_build.svg")),
    ("MOD_CAST", Kind::Modifier, include_str!("../../../assets/icons/mod_cast.svg")),
    ("MOD_CLOTH", Kind::Modifier, include_str!("../../../assets/icons/mod_cloth.svg")),
    ("MOD_CURVE", Kind::Modifier, include_str!("../../../assets/icons/mod_curve.svg")),
    ("MOD_CURVE_TO_TUBE", Kind::Modifier, include_str!("../../../assets/icons/mod_curve_to_tube.svg")),
    ("MOD_DASH", Kind::Modifier, include_str!("../../../assets/icons/mod_dash.svg")),
    ("MOD_DATA_TRANSFER", Kind::Modifier, include_str!("../../../assets/icons/mod_data_transfer.svg")),
    ("MOD_DECIM", Kind::Modifier, include_str!("../../../assets/icons/mod_decim.svg")),
    ("MOD_DISPLACE", Kind::Modifier, include_str!("../../../assets/icons/mod_displace.svg")),
    ("MOD_DYNAMICPAINT", Kind::Modifier, include_str!("../../../assets/icons/mod_dynamicpaint.svg")),
    ("MOD_EDGESPLIT", Kind::Modifier, include_str!("../../../assets/icons/mod_edgesplit.svg")),
    ("MOD_ENVELOPE", Kind::Modifier, include_str!("../../../assets/icons/mod_envelope.svg")),
    ("MOD_EXPLODE", Kind::Modifier, include_str!("../../../assets/icons/mod_explode.svg")),
    ("MOD_FLUID", Kind::Modifier, include_str!("../../../assets/icons/mod_fluid.svg")),
    ("MOD_FLUIDSIM", Kind::Modifier, include_str!("../../../assets/icons/mod_fluidsim.svg")),
    ("MOD_HUE_SATURATION", Kind::Modifier, include_str!("../../../assets/icons/mod_hue_saturation.svg")),
    ("MOD_INSTANCE", Kind::Modifier, include_str!("../../../assets/icons/mod_instance.svg")),
    ("MOD_LATTICE", Kind::Modifier, include_str!("../../../assets/icons/mod_lattice.svg")),
    ("MOD_LENGTH", Kind::Modifier, include_str!("../../../assets/icons/mod_length.svg")),
    ("MOD_LINEART", Kind::Modifier, include_str!("../../../assets/icons/mod_lineart.svg")),
    ("MOD_MASK", Kind::Modifier, include_str!("../../../assets/icons/mod_mask.svg")),
    ("MOD_MESHDEFORM", Kind::Modifier, include_str!("../../../assets/icons/mod_meshdeform.svg")),
    ("MOD_MIRROR", Kind::Modifier, include_str!("../../../assets/icons/mod_mirror.svg")),
    ("MOD_MULTIRES", Kind::Modifier, include_str!("../../../assets/icons/mod_multires.svg")),
    ("MOD_NOISE", Kind::Modifier, include_str!("../../../assets/icons/mod_noise.svg")),
    ("MOD_NORMALEDIT", Kind::Modifier, include_str!("../../../assets/icons/mod_normaledit.svg")),
    ("MOD_OCEAN", Kind::Modifier, include_str!("../../../assets/icons/mod_ocean.svg")),
    ("MOD_OFFSET", Kind::Modifier, include_str!("../../../assets/icons/mod_offset.svg")),
    ("MOD_OPACITY", Kind::Modifier, include_str!("../../../assets/icons/mod_opacity.svg")),
    ("MOD_OUTLINE", Kind::Modifier, include_str!("../../../assets/icons/mod_outline.svg")),
    ("MOD_PARTICLE_INSTANCE", Kind::Modifier, include_str!("../../../assets/icons/mod_particle_instance.svg")),
    ("MOD_PARTICLES", Kind::Modifier, include_str!("../../../assets/icons/mod_particles.svg")),
    ("MOD_PHYSICS", Kind::Modifier, include_str!("../../../assets/icons/mod_physics.svg")),
    ("MOD_REMESH", Kind::Modifier, include_str!("../../../assets/icons/mod_remesh.svg")),
    ("MOD_SCATTER_ON_SURFACE", Kind::Modifier, include_str!("../../../assets/icons/mod_scatter_on_surface.svg")),
    ("MOD_SCREW", Kind::Modifier, include_str!("../../../assets/icons/mod_screw.svg")),
    ("MOD_SHRINKWRAP", Kind::Modifier, include_str!("../../../assets/icons/mod_shrinkwrap.svg")),
    ("MOD_SIMPLEDEFORM", Kind::Modifier, include_str!("../../../assets/icons/mod_simpledeform.svg")),
    ("MOD_SIMPLIFY", Kind::Modifier, include_str!("../../../assets/icons/mod_simplify.svg")),
    ("MOD_SKIN", Kind::Modifier, include_str!("../../../assets/icons/mod_skin.svg")),
    ("MOD_SMOOTH", Kind::Modifier, include_str!("../../../assets/icons/mod_smooth.svg")),
    ("MOD_SOFT", Kind::Modifier, include_str!("../../../assets/icons/mod_soft.svg")),
    ("MOD_SOLIDIFY", Kind::Modifier, include_str!("../../../assets/icons/mod_solidify.svg")),
    ("MOD_SUBSURF", Kind::Modifier, include_str!("../../../assets/icons/mod_subsurf.svg")),
    ("MOD_THICKNESS", Kind::Modifier, include_str!("../../../assets/icons/mod_thickness.svg")),
    ("MOD_TIME", Kind::Modifier, include_str!("../../../assets/icons/mod_time.svg")),
    ("MOD_TINT", Kind::Modifier, include_str!("../../../assets/icons/mod_tint.svg")),
    ("MOD_TRIANGULATE", Kind::Modifier, include_str!("../../../assets/icons/mod_triangulate.svg")),
    ("MOD_UVPROJECT", Kind::Modifier, include_str!("../../../assets/icons/mod_uvproject.svg")),
    ("MOD_VERTEX_WEIGHT", Kind::Modifier, include_str!("../../../assets/icons/mod_vertex_weight.svg")),
    ("MOD_WARP", Kind::Modifier, include_str!("../../../assets/icons/mod_warp.svg")),
    ("MOD_WAVE", Kind::Modifier, include_str!("../../../assets/icons/mod_wave.svg")),
    ("MOD_WIREFRAME", Kind::Modifier, include_str!("../../../assets/icons/mod_wireframe.svg")),
    ("MODIFIER_DATA", Kind::Modifier, include_str!("../../../assets/icons/modifier_data.svg")),
    ("ACTION_SLOT", Kind::Plain, include_str!("../../../assets/icons/action_slot.svg")),
    ("ACTION_TWEAK", Kind::Plain, include_str!("../../../assets/icons/action_tweak.svg")),
    ("DRIVER", Kind::Plain, include_str!("../../../assets/icons/driver.svg")),
    ("FF", Kind::Plain, include_str!("../../../assets/icons/ff.svg")),
    ("FRAME_NEXT", Kind::Plain, include_str!("../../../assets/icons/frame_next.svg")),
    ("FRAME_PREV", Kind::Plain, include_str!("../../../assets/icons/frame_prev.svg")),
    ("HANDLE_ALIGNED", Kind::Plain, include_str!("../../../assets/icons/handle_aligned.svg")),
    ("HANDLE_AUTO", Kind::Plain, include_str!("../../../assets/icons/handle_auto.svg")),
    ("HANDLE_AUTOCLAMPED", Kind::Plain, include_str!("../../../assets/icons/handle_autoclamped.svg")),
    ("HANDLE_FREE", Kind::Plain, include_str!("../../../assets/icons/handle_free.svg")),
    ("HANDLE_VECTOR", Kind::Plain, include_str!("../../../assets/icons/handle_vector.svg")),
    ("IPO_BACK", Kind::Color, include_str!("../../../assets/icons/ipo_back.svg")),
    ("IPO_BEZIER", Kind::Plain, include_str!("../../../assets/icons/ipo_bezier.svg")),
    ("IPO_BOUNCE", Kind::Color, include_str!("../../../assets/icons/ipo_bounce.svg")),
    ("IPO_CIRC", Kind::Color, include_str!("../../../assets/icons/ipo_circ.svg")),
    ("IPO_CONSTANT", Kind::Color, include_str!("../../../assets/icons/ipo_constant.svg")),
    ("IPO_CUBIC", Kind::Color, include_str!("../../../assets/icons/ipo_cubic.svg")),
    ("IPO_EASE_IN_OUT", Kind::Plain, include_str!("../../../assets/icons/ipo_ease_in_out.svg")),
    ("IPO_EASE_IN", Kind::Plain, include_str!("../../../assets/icons/ipo_ease_in.svg")),
    ("IPO_EASE_OUT", Kind::Plain, include_str!("../../../assets/icons/ipo_ease_out.svg")),
    ("IPO_ELASTIC", Kind::Color, include_str!("../../../assets/icons/ipo_elastic.svg")),
    ("IPO_EXPO", Kind::Color, include_str!("../../../assets/icons/ipo_expo.svg")),
    ("IPO_LINEAR", Kind::Color, include_str!("../../../assets/icons/ipo_linear.svg")),
    ("IPO_QUAD", Kind::Color, include_str!("../../../assets/icons/ipo_quad.svg")),
    ("IPO_QUART", Kind::Color, include_str!("../../../assets/icons/ipo_quart.svg")),
    ("IPO_QUINT", Kind::Color, include_str!("../../../assets/icons/ipo_quint.svg")),
    ("IPO_SINE", Kind::Color, include_str!("../../../assets/icons/ipo_sine.svg")),
    ("KEY_DEHLT", Kind::Plain, include_str!("../../../assets/icons/key_dehlt.svg")),
    ("KEY_HLT", Kind::Plain, include_str!("../../../assets/icons/key_hlt.svg")),
    ("KEYFRAME_HLT", Kind::Plain, include_str!("../../../assets/icons/keyframe_hlt.svg")),
    ("KEYFRAME", Kind::Plain, include_str!("../../../assets/icons/keyframe.svg")),
    ("KEYINGSET", Kind::Plain, include_str!("../../../assets/icons/keyingset.svg")),
    ("MARKER_HLT", Kind::Plain, include_str!("../../../assets/icons/marker_hlt.svg")),
    ("MARKER", Kind::Plain, include_str!("../../../assets/icons/marker.svg")),
    ("MUTE_IPO_OFF", Kind::Plain, include_str!("../../../assets/icons/mute_ipo_off.svg")),
    ("MUTE_IPO_ON", Kind::Plain, include_str!("../../../assets/icons/mute_ipo_on.svg")),
    ("NEXT_KEYFRAME", Kind::Plain, include_str!("../../../assets/icons/next_keyframe.svg")),
    ("NLA_PUSHDOWN", Kind::Plain, include_str!("../../../assets/icons/nla_pushdown.svg")),
    ("NORMALIZE_FCURVES", Kind::Plain, include_str!("../../../assets/icons/normalize_fcurves.svg")),
    ("ORIENTATION_PARENT", Kind::Plain, include_str!("../../../assets/icons/orientation_parent.svg")),
    ("PAUSE", Kind::Plain, include_str!("../../../assets/icons/pause.svg")),
    ("PLAY_REVERSE", Kind::Plain, include_str!("../../../assets/icons/play_reverse.svg")),
    ("PLAY_SOUND", Kind::Plain, include_str!("../../../assets/icons/play_sound.svg")),
    ("PLAY", Kind::Plain, include_str!("../../../assets/icons/play.svg")),
    ("PMARKER_ACT", Kind::Plain, include_str!("../../../assets/icons/pmarker_act.svg")),
    ("PMARKER_SEL", Kind::Plain, include_str!("../../../assets/icons/pmarker_sel.svg")),
    ("PMARKER", Kind::Plain, include_str!("../../../assets/icons/pmarker.svg")),
    ("PREV_KEYFRAME", Kind::Plain, include_str!("../../../assets/icons/prev_keyframe.svg")),
    ("PREVIEW_RANGE", Kind::Plain, include_str!("../../../assets/icons/preview_range.svg")),
    ("REC", Kind::Plain, include_str!("../../../assets/icons/rec.svg")),
    ("REW", Kind::Plain, include_str!("../../../assets/icons/rew.svg")),
    ("SOLO_OFF", Kind::Plain, include_str!("../../../assets/icons/solo_off.svg")),
    ("SOLO_ON", Kind::Plain, include_str!("../../../assets/icons/solo_on.svg")),
    ("CENTER_ONLY", Kind::Plain, include_str!("../../../assets/icons/center_only.svg")),
    ("CURSOR", Kind::Plain, include_str!("../../../assets/icons/cursor.svg")),
    ("EDGESEL", Kind::Plain, include_str!("../../../assets/icons/edgesel.svg")),
    ("EDGE_BEVEL", Kind::Color, include_str!("../../../assets/icons/edge_bevel.svg")),
    ("EDGE_CREASE", Kind::Color, include_str!("../../../assets/icons/edge_crease.svg")),
    ("EDGE_SEAM", Kind::Color, include_str!("../../../assets/icons/edge_seam.svg")),
    ("EDGE_SHARP", Kind::Color, include_str!("../../../assets/icons/edge_sharp.svg")),
    ("FACE_CORNER", Kind::Plain, include_str!("../../../assets/icons/face_corner.svg")),
    ("FACESEL", Kind::Plain, include_str!("../../../assets/icons/facesel.svg")),
    ("INVERSESQUARECURVE", Kind::Plain, include_str!("../../../assets/icons/inversesquarecurve.svg")),
    ("LINCURVE", Kind::Plain, include_str!("../../../assets/icons/lincurve.svg")),
    ("NOCURVE", Kind::Plain, include_str!("../../../assets/icons/nocurve.svg")),
    ("PARTICLE_PATH", Kind::Plain, include_str!("../../../assets/icons/particle_path.svg")),
    ("PARTICLE_POINT", Kind::Plain, include_str!("../../../assets/icons/particle_point.svg")),
    ("PARTICLE_TIP", Kind::Plain, include_str!("../../../assets/icons/particle_tip.svg")),
    ("PIVOT_ACTIVE", Kind::Plain, include_str!("../../../assets/icons/pivot_active.svg")),
    ("PIVOT_BOUNDBOX", Kind::Plain, include_str!("../../../assets/icons/pivot_boundbox.svg")),
    ("PIVOT_CURSOR", Kind::Plain, include_str!("../../../assets/icons/pivot_cursor.svg")),
    ("PIVOT_INDIVIDUAL", Kind::Plain, include_str!("../../../assets/icons/pivot_individual.svg")),
    ("PIVOT_MEDIAN", Kind::Plain, include_str!("../../../assets/icons/pivot_median.svg")),
    ("PROP_CON", Kind::Plain, include_str!("../../../assets/icons/prop_con.svg")),
    ("PROP_OFF", Kind::Plain, include_str!("../../../assets/icons/prop_off.svg")),
    ("PROP_ON", Kind::Plain, include_str!("../../../assets/icons/prop_on.svg")),
    ("PROP_PROJECTED", Kind::Plain, include_str!("../../../assets/icons/prop_projected.svg")),
    ("RNDCURVE", Kind::Plain, include_str!("../../../assets/icons/rndcurve.svg")),
    ("ROOTCURVE", Kind::Plain, include_str!("../../../assets/icons/rootcurve.svg")),
    ("SHARPCURVE", Kind::Plain, include_str!("../../../assets/icons/sharpcurve.svg")),
    ("SMOOTHCURVE", Kind::Plain, include_str!("../../../assets/icons/smoothcurve.svg")),
    ("SPHERECURVE", Kind::Plain, include_str!("../../../assets/icons/spherecurve.svg")),
    ("VERTEXSEL", Kind::Plain, include_str!("../../../assets/icons/vertexsel.svg")),
    ("VERTEX_CREASE", Kind::Color, include_str!("../../../assets/icons/vertex_crease.svg")),
    ("SNAP_EDGE", Kind::Plain, include_str!("../../../assets/icons/snap_edge.svg")),
    ("SNAP_FACE_CENTER", Kind::Plain, include_str!("../../../assets/icons/snap_face_center.svg")),
    ("SNAP_FACE_NEAREST", Kind::Plain, include_str!("../../../assets/icons/snap_face_nearest.svg")),
    ("SNAP_FACE", Kind::Plain, include_str!("../../../assets/icons/snap_face.svg")),
    ("SNAP_GRID", Kind::Plain, include_str!("../../../assets/icons/snap_grid.svg")),
    ("SNAP_INCREMENT", Kind::Plain, include_str!("../../../assets/icons/snap_increment.svg")),
    ("SNAP_MIDPOINT", Kind::Plain, include_str!("../../../assets/icons/snap_midpoint.svg")),
    ("SNAP_NORMAL", Kind::Plain, include_str!("../../../assets/icons/snap_normal.svg")),
    ("SNAP_PEEL_OBJECT", Kind::Plain, include_str!("../../../assets/icons/snap_peel_object.svg")),
    ("SNAP_PERPENDICULAR", Kind::Plain, include_str!("../../../assets/icons/snap_perpendicular.svg")),
    ("SNAP_VERTEX", Kind::Plain, include_str!("../../../assets/icons/snap_vertex.svg")),
    ("SNAP_VOLUME", Kind::Plain, include_str!("../../../assets/icons/snap_volume.svg")),
    ("STICKY_UVS_DISABLE", Kind::Plain, include_str!("../../../assets/icons/sticky_uvs_disable.svg")),
    ("STICKY_UVS_LOC", Kind::Plain, include_str!("../../../assets/icons/sticky_uvs_loc.svg")),
    ("STICKY_UVS_VERT", Kind::Plain, include_str!("../../../assets/icons/sticky_uvs_vert.svg")),
    ("ORIENTATION_GIMBAL", Kind::Plain, include_str!("../../../assets/icons/orientation_gimbal.svg")),
    ("ORIENTATION_GLOBAL", Kind::Plain, include_str!("../../../assets/icons/orientation_global.svg")),
    ("ORIENTATION_LOCAL", Kind::Plain, include_str!("../../../assets/icons/orientation_local.svg")),
    ("ORIENTATION_NORMAL", Kind::Plain, include_str!("../../../assets/icons/orientation_normal.svg")),
    ("ORIENTATION_VIEW", Kind::Plain, include_str!("../../../assets/icons/orientation_view.svg")),
    ("COPYDOWN", Kind::Plain, include_str!("../../../assets/icons/copydown.svg")),
    ("FIXED_SIZE", Kind::Plain, include_str!("../../../assets/icons/fixed_size.svg")),
    ("GIZMO", Kind::Plain, include_str!("../../../assets/icons/gizmo.svg")),
    ("GP_CAPS_FLAT", Kind::Plain, include_str!("../../../assets/icons/gp_caps_flat.svg")),
    ("GP_CAPS_ROUND", Kind::Plain, include_str!("../../../assets/icons/gp_caps_round.svg")),
    ("NORMALS_FACE", Kind::Plain, include_str!("../../../assets/icons/normals_face.svg")),
    ("NORMALS_VERTEX_FACE", Kind::Plain, include_str!("../../../assets/icons/normals_vertex_face.svg")),
    ("NORMALS_VERTEX", Kind::Plain, include_str!("../../../assets/icons/normals_vertex.svg")),
    ("OBJECT_ORIGIN", Kind::Plain, include_str!("../../../assets/icons/object_origin.svg")),
    ("ORIENTATION_CURSOR", Kind::Plain, include_str!("../../../assets/icons/orientation_cursor.svg")),
    ("PASTEDOWN", Kind::Plain, include_str!("../../../assets/icons/pastedown.svg")),
    ("PASTEFLIPDOWN", Kind::Plain, include_str!("../../../assets/icons/pasteflipdown.svg")),
    ("PASTEFLIPUP", Kind::Plain, include_str!("../../../assets/icons/pasteflipup.svg")),
    ("TRANSFORM_ORIGINS", Kind::Plain, include_str!("../../../assets/icons/transform_origins.svg")),
    ("UV_EDGESEL", Kind::Plain, include_str!("../../../assets/icons/uv_edgesel.svg")),
    ("UV_FACESEL", Kind::Plain, include_str!("../../../assets/icons/uv_facesel.svg")),
    ("UV_ISLANDSEL", Kind::Plain, include_str!("../../../assets/icons/uv_islandsel.svg")),
    ("UV_SYNC_SELECT", Kind::Plain, include_str!("../../../assets/icons/uv_sync_select.svg")),
    ("UV_VERTEXSEL", Kind::Plain, include_str!("../../../assets/icons/uv_vertexsel.svg")),
    ("AXIS_FRONT", Kind::Plain, include_str!("../../../assets/icons/axis_front.svg")),
    ("AXIS_SIDE", Kind::Plain, include_str!("../../../assets/icons/axis_side.svg")),
    ("AXIS_TOP", Kind::Plain, include_str!("../../../assets/icons/axis_top.svg")),
    ("GRID", Kind::Plain, include_str!("../../../assets/icons/grid.svg")),
    ("LAYER_ACTIVE", Kind::Plain, include_str!("../../../assets/icons/layer_active.svg")),
    ("LAYER_USED", Kind::Plain, include_str!("../../../assets/icons/layer_used.svg")),
    ("LOCKVIEW_OFF", Kind::Plain, include_str!("../../../assets/icons/lockview_off.svg")),
    ("LOCKVIEW_ON", Kind::Plain, include_str!("../../../assets/icons/lockview_on.svg")),
    ("OVERLAY", Kind::Plain, include_str!("../../../assets/icons/overlay.svg")),
    ("SHADING_BBOX", Kind::Plain, include_str!("../../../assets/icons/shading_bbox.svg")),
    ("SHADING_RENDERED", Kind::Plain, include_str!("../../../assets/icons/shading_rendered.svg")),
    ("SHADING_SOLID", Kind::Plain, include_str!("../../../assets/icons/shading_solid.svg")),
    ("SHADING_TEXTURE", Kind::Plain, include_str!("../../../assets/icons/shading_texture.svg")),
    ("SHADING_WIRE", Kind::Plain, include_str!("../../../assets/icons/shading_wire.svg")),
    ("XRAY", Kind::Plain, include_str!("../../../assets/icons/xray.svg")),
    ("VIEW_CAMERA_UNSELECTED", Kind::Plain, include_str!("../../../assets/icons/view_camera_unselected.svg")),
    ("VIEW_CAMERA", Kind::Plain, include_str!("../../../assets/icons/view_camera.svg")),
    ("VIEW_LOCKED", Kind::Plain, include_str!("../../../assets/icons/view_locked.svg")),
    ("VIEW_ORTHO", Kind::Plain, include_str!("../../../assets/icons/view_ortho.svg")),
    ("VIEW_PAN", Kind::Plain, include_str!("../../../assets/icons/view_pan.svg")),
    ("VIEW_PERSPECTIVE", Kind::Plain, include_str!("../../../assets/icons/view_perspective.svg")),
    ("VIEW_UNLOCKED", Kind::Plain, include_str!("../../../assets/icons/view_unlocked.svg")),
    ("VIEW_ZOOM", Kind::Plain, include_str!("../../../assets/icons/view_zoom.svg")),
    ("FILE_ALIAS", Kind::Color, include_str!("../../../assets/icons/file_alias.svg")),
    ("FILE_FOLDER", Kind::Folder, include_str!("../../../assets/icons/file_folder.svg")),
    ("FOLDER_REDIRECT", Kind::Folder, include_str!("../../../assets/icons/folder_redirect.svg")),
    ("APPEND_BLEND", Kind::Plain, include_str!("../../../assets/icons/append_blend.svg")),
    ("BACK", Kind::Plain, include_str!("../../../assets/icons/back.svg")),
    ("BOOKMARKS", Kind::Plain, include_str!("../../../assets/icons/bookmarks.svg")),
    ("CURRENT_FILE", Kind::Plain, include_str!("../../../assets/icons/current_file.svg")),
    ("DESKTOP", Kind::Plain, include_str!("../../../assets/icons/desktop.svg")),
    ("DISC", Kind::Plain, include_str!("../../../assets/icons/disc.svg")),
    ("DISK_DRIVE", Kind::Plain, include_str!("../../../assets/icons/disk_drive.svg")),
    ("DOCUMENTS", Kind::Plain, include_str!("../../../assets/icons/documents.svg")),
    ("DOWNLOAD", Kind::Plain, include_str!("../../../assets/icons/download.svg")),
    ("DOWNLOAD_DONE", Kind::Plain, include_str!("../../../assets/icons/download_done.svg")),
    ("EXPORT", Kind::Plain, include_str!("../../../assets/icons/export.svg")),
    ("EXTERNAL_DRIVE", Kind::Plain, include_str!("../../../assets/icons/external_drive.svg")),
    ("USB_DRIVE", Kind::Plain, include_str!("../../../assets/icons/usb_drive.svg")),
    ("FILE_3D", Kind::Plain, include_str!("../../../assets/icons/file_3d.svg")),
    ("FILE_ARCHIVE", Kind::Plain, include_str!("../../../assets/icons/file_archive.svg")),
    ("FILE_BACKUP", Kind::Plain, include_str!("../../../assets/icons/file_backup.svg")),
    ("FILE_BLANK", Kind::Plain, include_str!("../../../assets/icons/file_blank.svg")),
    ("FILE_BLEND", Kind::Plain, include_str!("../../../assets/icons/file_blend.svg")),
    ("FILE_CACHE", Kind::Plain, include_str!("../../../assets/icons/file_cache.svg")),
    ("FILE_FONT", Kind::Plain, include_str!("../../../assets/icons/file_font.svg")),
    ("FILE_HIDDEN", Kind::Plain, include_str!("../../../assets/icons/file_hidden.svg")),
    ("FILE_IMAGE", Kind::Plain, include_str!("../../../assets/icons/file_image.svg")),
    ("FILE_MOVIE", Kind::Plain, include_str!("../../../assets/icons/file_movie.svg")),
    ("FILE_PARENT", Kind::Plain, include_str!("../../../assets/icons/file_parent.svg")),
    ("FILE_REFRESH", Kind::Plain, include_str!("../../../assets/icons/file_refresh.svg")),
    ("FILE_SCRIPT", Kind::Plain, include_str!("../../../assets/icons/file_script.svg")),
    ("FILE_SOUND", Kind::Plain, include_str!("../../../assets/icons/file_sound.svg")),
    ("FILE_TEXT", Kind::Plain, include_str!("../../../assets/icons/file_text.svg")),
    ("FILE_VOLUME", Kind::Plain, include_str!("../../../assets/icons/file_volume.svg")),
    ("FILTER", Kind::Plain, include_str!("../../../assets/icons/filter.svg")),
    ("FILTER_FILLED", Kind::Plain, include_str!("../../../assets/icons/filter_filled.svg")),
    ("FONTPREVIEW", Kind::Plain, include_str!("../../../assets/icons/fontpreview.svg")),
    ("FORWARD", Kind::Plain, include_str!("../../../assets/icons/forward.svg")),
    ("HOME", Kind::Plain, include_str!("../../../assets/icons/home.svg")),
    ("IMGDISPLAY", Kind::Plain, include_str!("../../../assets/icons/imgdisplay.svg")),
    ("IMPORT", Kind::Plain, include_str!("../../../assets/icons/import.svg")),
    ("IMPORT_EXPORT", Kind::Plain, include_str!("../../../assets/icons/import_export.svg")),
    ("LINK_BLEND", Kind::Plain, include_str!("../../../assets/icons/link_blend.svg")),
    ("LONGDISPLAY", Kind::Plain, include_str!("../../../assets/icons/longdisplay.svg")),
    ("LOOP_BACK", Kind::Plain, include_str!("../../../assets/icons/loop_back.svg")),
    ("LOOP_FORWARDS", Kind::Plain, include_str!("../../../assets/icons/loop_forwards.svg")),
    ("NETWORK_DRIVE", Kind::Plain, include_str!("../../../assets/icons/network_drive.svg")),
    ("NEWFOLDER", Kind::Plain, include_str!("../../../assets/icons/newfolder.svg")),
    ("PREVIEW_LOADING", Kind::Plain, include_str!("../../../assets/icons/preview_loading.svg")),
    ("SETTINGS", Kind::Plain, include_str!("../../../assets/icons/settings.svg")),
    ("SHORTDISPLAY", Kind::Plain, include_str!("../../../assets/icons/shortdisplay.svg")),
    ("SORT_ASC", Kind::Plain, include_str!("../../../assets/icons/sort_asc.svg")),
    ("SORT_DESC", Kind::Plain, include_str!("../../../assets/icons/sort_desc.svg")),
    ("SORTALPHA", Kind::Plain, include_str!("../../../assets/icons/sortalpha.svg")),
    ("SORTBYEXT", Kind::Plain, include_str!("../../../assets/icons/sortbyext.svg")),
    ("SORTSIZE", Kind::Plain, include_str!("../../../assets/icons/sortsize.svg")),
    ("SORTTIME", Kind::Plain, include_str!("../../../assets/icons/sorttime.svg")),
    ("SYSTEM", Kind::Plain, include_str!("../../../assets/icons/system.svg")),
    ("TAG", Kind::Plain, include_str!("../../../assets/icons/tag.svg")),
    ("TEMP", Kind::Plain, include_str!("../../../assets/icons/temp.svg")),
    ("ALIASED", Kind::Plain, include_str!("../../../assets/icons/aliased.svg")),
    ("ANTIALIASED", Kind::Plain, include_str!("../../../assets/icons/antialiased.svg")),
    ("MAT_SPHERE_SKY", Kind::Plain, include_str!("../../../assets/icons/mat_sphere_sky.svg")),
    ("MATCLOTH", Kind::Plain, include_str!("../../../assets/icons/matcloth.svg")),
    ("MATCUBE", Kind::Plain, include_str!("../../../assets/icons/matcube.svg")),
    ("MATFLUID", Kind::Plain, include_str!("../../../assets/icons/matfluid.svg")),
    ("MATPLANE", Kind::Plain, include_str!("../../../assets/icons/matplane.svg")),
    ("MATSHADERBALL", Kind::Plain, include_str!("../../../assets/icons/matshaderball.svg")),
    ("MATSPHERE", Kind::Plain, include_str!("../../../assets/icons/matsphere.svg")),
    ("SEQ_CHROMA_SCOPE", Kind::Plain, include_str!("../../../assets/icons/seq_chroma_scope.svg")),
    ("SEQ_HISTOGRAM", Kind::Plain, include_str!("../../../assets/icons/seq_histogram.svg")),
    ("SEQ_LUMA_WAVEFORM", Kind::Plain, include_str!("../../../assets/icons/seq_luma_waveform.svg")),
    ("SEQ_PREVIEW", Kind::Plain, include_str!("../../../assets/icons/seq_preview.svg")),
    ("SEQ_SEQUENCER", Kind::Plain, include_str!("../../../assets/icons/seq_sequencer.svg")),
    ("SEQ_SPLITVIEW", Kind::Plain, include_str!("../../../assets/icons/seq_splitview.svg")),
    ("SEQ_STRIP", Kind::Object, include_str!("../../../assets/icons/seq_strip.svg")),
    ("SEQ_STRIP_DATA", Kind::Plain, include_str!("../../../assets/icons/seq_strip_data.svg")),
    ("SEQ_STRIP_DUPLICATE", Kind::Plain, include_str!("../../../assets/icons/seq_strip_duplicate.svg")),
    ("SEQ_STRIP_META", Kind::Plain, include_str!("../../../assets/icons/seq_strip_meta.svg")),
    ("SEQ_OVERLAP_OVERWRITE", Kind::Plain, include_str!("../../../assets/icons/seq_overlap_overwrite.svg")),
    ("SEQ_OVERLAP_RIPPLE", Kind::Plain, include_str!("../../../assets/icons/seq_overlap_ripple.svg")),
    ("SEQ_OVERLAP_SHUFFLE", Kind::Plain, include_str!("../../../assets/icons/seq_overlap_shuffle.svg")),
    ("SEQ_STRIP_MODIFIER", Kind::Modifier, include_str!("../../../assets/icons/seq_strip_modifier.svg")),
    ("MOD_BRIGHTNESS_CONTRAST", Kind::Modifier, include_str!("../../../assets/icons/mod_brightness_contrast.svg")),
    ("MOD_COLOR_BALANCE", Kind::Modifier, include_str!("../../../assets/icons/mod_color_balance.svg")),
    ("MOD_CURVES", Kind::Modifier, include_str!("../../../assets/icons/mod_curves.svg")),
    ("MOD_HUE_CORRECT", Kind::Modifier, include_str!("../../../assets/icons/mod_hue_correct.svg")),
    ("MOD_TONEMAP", Kind::Modifier, include_str!("../../../assets/icons/mod_tonemap.svg")),
    ("MOD_WHITE_BALANCE", Kind::Modifier, include_str!("../../../assets/icons/mod_white_balance.svg")),
    ("IMAGE_ALPHA", Kind::Plain, include_str!("../../../assets/icons/image_alpha.svg")),
    ("IMAGE_RGB_ALPHA", Kind::Plain, include_str!("../../../assets/icons/image_rgb_alpha.svg")),
    ("IMAGE_RGB", Kind::Plain, include_str!("../../../assets/icons/image_rgb.svg")),
    ("IMAGE_ZDEPTH", Kind::Plain, include_str!("../../../assets/icons/image_zdepth.svg")),
    ("BLENDER_LOGO_LARGE", Kind::Plain, include_str!("../../../assets/icons/blender_logo_large.svg")),
    ("CANCEL_LARGE", Kind::Plain, include_str!("../../../assets/icons/cancel_large.svg")),
    ("DISC_LARGE", Kind::Plain, include_str!("../../../assets/icons/disc_large.svg")),
    ("DISK_DRIVE_LARGE", Kind::Plain, include_str!("../../../assets/icons/disk_drive_large.svg")),
    ("EXTERNAL_DRIVE_LARGE", Kind::Plain, include_str!("../../../assets/icons/external_drive_large.svg")),
    ("USB_DRIVE_LARGE", Kind::Plain, include_str!("../../../assets/icons/usb_drive_large.svg")),
    ("FILE_FOLDER_LARGE", Kind::Plain, include_str!("../../../assets/icons/file_folder_large.svg")),
    ("FILE_LARGE", Kind::Plain, include_str!("../../../assets/icons/file_large.svg")),
    ("FILE_PARENT_LARGE", Kind::Plain, include_str!("../../../assets/icons/file_parent_large.svg")),
    ("INFO_LARGE", Kind::Plain, include_str!("../../../assets/icons/info_large.svg")),
    ("NETWORK_DRIVE_LARGE", Kind::Plain, include_str!("../../../assets/icons/network_drive_large.svg")),
    ("QUESTION_LARGE", Kind::Plain, include_str!("../../../assets/icons/question_large.svg")),
    ("WARNING_LARGE", Kind::Plain, include_str!("../../../assets/icons/warning_large.svg")),
    ("KEY_BACKSPACE_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_backspace_filled.svg")),
    ("KEY_BACKSPACE", Kind::Plain, include_str!("../../../assets/icons/key_backspace.svg")),
    ("KEY_COMMAND_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_command_filled.svg")),
    ("KEY_COMMAND", Kind::Plain, include_str!("../../../assets/icons/key_command.svg")),
    ("KEY_CONTROL_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_control_filled.svg")),
    ("KEY_CONTROL", Kind::Plain, include_str!("../../../assets/icons/key_control.svg")),
    ("KEY_EMPTY1_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_empty1_filled.svg")),
    ("KEY_EMPTY1", Kind::Plain, include_str!("../../../assets/icons/key_empty1.svg")),
    ("KEY_EMPTY2_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_empty2_filled.svg")),
    ("KEY_EMPTY2", Kind::Plain, include_str!("../../../assets/icons/key_empty2.svg")),
    ("KEY_EMPTY3_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_empty3_filled.svg")),
    ("KEY_EMPTY3", Kind::Plain, include_str!("../../../assets/icons/key_empty3.svg")),
    ("KEY_MENU_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_menu_filled.svg")),
    ("KEY_MENU", Kind::Plain, include_str!("../../../assets/icons/key_menu.svg")),
    ("KEY_OPTION_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_option_filled.svg")),
    ("KEY_OPTION", Kind::Plain, include_str!("../../../assets/icons/key_option.svg")),
    ("KEY_RETURN_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_return_filled.svg")),
    ("KEY_RETURN", Kind::Plain, include_str!("../../../assets/icons/key_return.svg")),
    ("KEY_RING_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_ring_filled.svg")),
    ("KEY_RING", Kind::Plain, include_str!("../../../assets/icons/key_ring.svg")),
    ("KEY_SHIFT_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_shift_filled.svg")),
    ("KEY_SHIFT", Kind::Plain, include_str!("../../../assets/icons/key_shift.svg")),
    ("KEY_TAB_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_tab_filled.svg")),
    ("KEY_TAB", Kind::Plain, include_str!("../../../assets/icons/key_tab.svg")),
    ("KEY_WINDOWS_FILLED", Kind::Plain, include_str!("../../../assets/icons/key_windows_filled.svg")),
    ("KEY_WINDOWS", Kind::Plain, include_str!("../../../assets/icons/key_windows.svg")),
    ("GESTURE_PAN", Kind::Plain, include_str!("../../../assets/icons/gesture_pan.svg")),
    ("GESTURE_ROTATE", Kind::Plain, include_str!("../../../assets/icons/gesture_rotate.svg")),
    ("GESTURE_ZOOM", Kind::Plain, include_str!("../../../assets/icons/gesture_zoom.svg")),
    ("FUND", Kind::Fund, include_str!("../../../assets/icons/fund.svg")),
    ("HEART", Kind::Plain, include_str!("../../../assets/icons/heart.svg")),
    ("INTERNET_OFFLINE", Kind::Plain, include_str!("../../../assets/icons/internet_offline.svg")),
    ("INTERNET", Kind::Plain, include_str!("../../../assets/icons/internet.svg")),
    ("EXTENSION", Kind::Plain, include_str!("../../../assets/icons/extension.svg")),
    ("USER", Kind::Plain, include_str!("../../../assets/icons/user.svg")),
    ("EXPERIMENTAL", Kind::Plain, include_str!("../../../assets/icons/experimental.svg")),
    ("MEMORY", Kind::Plain, include_str!("../../../assets/icons/memory.svg")),
    ("LAST_SVG_ITEM", Kind::Blank, ""),
    ("RGB_RED", Kind::Vector, ""),
    ("RGB_GREEN", Kind::Vector, ""),
    ("RGB_BLUE", Kind::Vector, ""),
    ("KEYTYPE_KEYFRAME_VEC", Kind::Vector, ""),
    ("KEYTYPE_BREAKDOWN_VEC", Kind::Vector, ""),
    ("KEYTYPE_EXTREME_VEC", Kind::Vector, ""),
    ("KEYTYPE_JITTER_VEC", Kind::Vector, ""),
    ("KEYTYPE_MOVING_HOLD_VEC", Kind::Vector, ""),
    ("KEYTYPE_GENERATED_VEC", Kind::Vector, ""),
    ("HANDLETYPE_FREE_VEC", Kind::Vector, ""),
    ("HANDLETYPE_ALIGNED_VEC", Kind::Vector, ""),
    ("HANDLETYPE_VECTOR_VEC", Kind::Vector, ""),
    ("HANDLETYPE_AUTO_VEC", Kind::Vector, ""),
    ("HANDLETYPE_AUTO_CLAMP_VEC", Kind::Vector, ""),
    ("COLORSET_01_VEC", Kind::Vector, ""),
    ("COLORSET_02_VEC", Kind::Vector, ""),
    ("COLORSET_03_VEC", Kind::Vector, ""),
    ("COLORSET_04_VEC", Kind::Vector, ""),
    ("COLORSET_05_VEC", Kind::Vector, ""),
    ("COLORSET_06_VEC", Kind::Vector, ""),
    ("COLORSET_07_VEC", Kind::Vector, ""),
    ("COLORSET_08_VEC", Kind::Vector, ""),
    ("COLORSET_09_VEC", Kind::Vector, ""),
    ("COLORSET_10_VEC", Kind::Vector, ""),
    ("COLORSET_11_VEC", Kind::Vector, ""),
    ("COLORSET_12_VEC", Kind::Vector, ""),
    ("COLORSET_13_VEC", Kind::Vector, ""),
    ("COLORSET_14_VEC", Kind::Vector, ""),
    ("COLORSET_15_VEC", Kind::Vector, ""),
    ("COLORSET_16_VEC", Kind::Vector, ""),
    ("COLORSET_17_VEC", Kind::Vector, ""),
    ("COLORSET_18_VEC", Kind::Vector, ""),
    ("COLORSET_19_VEC", Kind::Vector, ""),
    ("COLORSET_20_VEC", Kind::Vector, ""),
    ("STRIP_COLOR_01", Kind::Vector, ""),
    ("STRIP_COLOR_02", Kind::Vector, ""),
    ("STRIP_COLOR_03", Kind::Vector, ""),
    ("STRIP_COLOR_04", Kind::Vector, ""),
    ("STRIP_COLOR_05", Kind::Vector, ""),
    ("STRIP_COLOR_06", Kind::Vector, ""),
    ("STRIP_COLOR_07", Kind::Vector, ""),
    ("STRIP_COLOR_08", Kind::Vector, ""),
    ("STRIP_COLOR_09", Kind::Vector, ""),
    ("LIBRARY_DATA_INDIRECT", Kind::Vector, ""),
    ("LIBRARY_DATA_OVERRIDE_NONEDITABLE", Kind::Vector, ""),
    ("PACKAGE_INDIRECT", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_01", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_02", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_03", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_04", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_05", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_06", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_07", Kind::Vector, ""),
    ("LAYERGROUP_COLOR_08", Kind::Vector, ""),
    ("EVENT_A", Kind::Color, ""),
    ("EVENT_B", Kind::Color, ""),
    ("EVENT_C", Kind::Color, ""),
    ("EVENT_D", Kind::Color, ""),
    ("EVENT_E", Kind::Color, ""),
    ("EVENT_F", Kind::Color, ""),
    ("EVENT_G", Kind::Color, ""),
    ("EVENT_H", Kind::Color, ""),
    ("EVENT_I", Kind::Color, ""),
    ("EVENT_J", Kind::Color, ""),
    ("EVENT_K", Kind::Color, ""),
    ("EVENT_L", Kind::Color, ""),
    ("EVENT_M", Kind::Color, ""),
    ("EVENT_N", Kind::Color, ""),
    ("EVENT_O", Kind::Color, ""),
    ("EVENT_P", Kind::Color, ""),
    ("EVENT_Q", Kind::Color, ""),
    ("EVENT_R", Kind::Color, ""),
    ("EVENT_S", Kind::Color, ""),
    ("EVENT_T", Kind::Color, ""),
    ("EVENT_U", Kind::Color, ""),
    ("EVENT_V", Kind::Color, ""),
    ("EVENT_W", Kind::Color, ""),
    ("EVENT_X", Kind::Color, ""),
    ("EVENT_Y", Kind::Color, ""),
    ("EVENT_Z", Kind::Color, ""),
    ("EVENT_SHIFT", Kind::Color, ""),
    ("EVENT_CTRL", Kind::Color, ""),
    ("EVENT_ALT", Kind::Color, ""),
    ("EVENT_OS", Kind::Color, ""),
    ("EVENT_HYPER", Kind::Color, ""),
    ("EVENT_F1", Kind::Color, ""),
    ("EVENT_F2", Kind::Color, ""),
    ("EVENT_F3", Kind::Color, ""),
    ("EVENT_F4", Kind::Color, ""),
    ("EVENT_F5", Kind::Color, ""),
    ("EVENT_F6", Kind::Color, ""),
    ("EVENT_F7", Kind::Color, ""),
    ("EVENT_F8", Kind::Color, ""),
    ("EVENT_F9", Kind::Color, ""),
    ("EVENT_F10", Kind::Color, ""),
    ("EVENT_F11", Kind::Color, ""),
    ("EVENT_F12", Kind::Color, ""),
    ("EVENT_F13", Kind::Color, ""),
    ("EVENT_F14", Kind::Color, ""),
    ("EVENT_F15", Kind::Color, ""),
    ("EVENT_F16", Kind::Color, ""),
    ("EVENT_F17", Kind::Color, ""),
    ("EVENT_F18", Kind::Color, ""),
    ("EVENT_F19", Kind::Color, ""),
    ("EVENT_F20", Kind::Color, ""),
    ("EVENT_F21", Kind::Color, ""),
    ("EVENT_F22", Kind::Color, ""),
    ("EVENT_F23", Kind::Color, ""),
    ("EVENT_F24", Kind::Color, ""),
    ("EVENT_ESC", Kind::Color, ""),
    ("EVENT_TAB", Kind::Color, ""),
    ("EVENT_PAGEUP", Kind::Color, ""),
    ("EVENT_PAGEDOWN", Kind::Color, ""),
    ("EVENT_RETURN", Kind::Color, ""),
    ("EVENT_SPACEKEY", Kind::Color, ""),
    ("EVENT_ZEROKEY", Kind::Color, ""),
    ("EVENT_ONEKEY", Kind::Color, ""),
    ("EVENT_TWOKEY", Kind::Color, ""),
    ("EVENT_THREEKEY", Kind::Color, ""),
    ("EVENT_FOURKEY", Kind::Color, ""),
    ("EVENT_FIVEKEY", Kind::Color, ""),
    ("EVENT_SIXKEY", Kind::Color, ""),
    ("EVENT_SEVENKEY", Kind::Color, ""),
    ("EVENT_EIGHTKEY", Kind::Color, ""),
    ("EVENT_NINEKEY", Kind::Color, ""),
    ("EVENT_PAD0", Kind::Color, ""),
    ("EVENT_PAD1", Kind::Color, ""),
    ("EVENT_PAD2", Kind::Color, ""),
    ("EVENT_PAD3", Kind::Color, ""),
    ("EVENT_PAD4", Kind::Color, ""),
    ("EVENT_PAD5", Kind::Color, ""),
    ("EVENT_PAD6", Kind::Color, ""),
    ("EVENT_PAD7", Kind::Color, ""),
    ("EVENT_PAD8", Kind::Color, ""),
    ("EVENT_PAD9", Kind::Color, ""),
    ("EVENT_PADASTER", Kind::Color, ""),
    ("EVENT_PADSLASH", Kind::Color, ""),
    ("EVENT_PADMINUS", Kind::Color, ""),
    ("EVENT_PADENTER", Kind::Color, ""),
    ("EVENT_PADPLUS", Kind::Color, ""),
    ("EVENT_PADPERIOD", Kind::Color, ""),
    ("EVENT_MOUSE_4", Kind::Color, ""),
    ("EVENT_MOUSE_5", Kind::Color, ""),
    ("EVENT_MOUSE_6", Kind::Color, ""),
    ("EVENT_MOUSE_7", Kind::Color, ""),
    ("EVENT_TABLET_STYLUS", Kind::Color, ""),
    ("EVENT_TABLET_ERASER", Kind::Color, ""),
    ("EVENT_LEFT_ARROW", Kind::Color, ""),
    ("EVENT_DOWN_ARROW", Kind::Color, ""),
    ("EVENT_RIGHT_ARROW", Kind::Color, ""),
    ("EVENT_UP_ARROW", Kind::Color, ""),
    ("EVENT_PAUSE", Kind::Color, ""),
    ("EVENT_INSERT", Kind::Color, ""),
    ("EVENT_HOME", Kind::Color, ""),
    ("EVENT_END", Kind::Color, ""),
    ("EVENT_UNKNOWN", Kind::Color, ""),
    ("EVENT_GRLESS", Kind::Color, ""),
    ("EVENT_MEDIAPLAY", Kind::Color, ""),
    ("EVENT_MEDIASTOP", Kind::Color, ""),
    ("EVENT_MEDIAFIRST", Kind::Color, ""),
    ("EVENT_MEDIALAST", Kind::Color, ""),
    ("EVENT_APP", Kind::Color, ""),
    ("EVENT_CAPSLOCK", Kind::Color, ""),
    ("EVENT_BACKSPACE", Kind::Color, ""),
    ("EVENT_DEL", Kind::Color, ""),
    ("EVENT_SEMICOLON", Kind::Color, ""),
    ("EVENT_PERIOD", Kind::Color, ""),
    ("EVENT_COMMA", Kind::Color, ""),
    ("EVENT_QUOTE", Kind::Color, ""),
    ("EVENT_ACCENTGRAVE", Kind::Color, ""),
    ("EVENT_MINUS", Kind::Color, ""),
    ("EVENT_PLUS", Kind::Color, ""),
    ("EVENT_SLASH", Kind::Color, ""),
    ("EVENT_BACKSLASH", Kind::Color, ""),
    ("EVENT_EQUAL", Kind::Color, ""),
    ("EVENT_LEFTBRACKET", Kind::Color, ""),
    ("EVENT_RIGHTBRACKET", Kind::Color, ""),
    ("EVENT_PAD_PAN", Kind::Color, ""),
    ("EVENT_PAD_ROTATE", Kind::Color, ""),
    ("EVENT_PAD_ZOOM", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_V1", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_V2", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_V3", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_SAVE_V1", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_SAVE_V2", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_SAVE_V3", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_1", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_2", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_3", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_4", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_5", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_6", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_7", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_8", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_9", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_10", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_11", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_12", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_MENU", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_FIT", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_TOP", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_BOTTOM", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_LEFT", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_RIGHT", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_FRONT", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_BACK", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_ISO1", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_ISO2", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_ROLL_CW", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_ROLL_CCW", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_SPIN_CW", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_SPIN_CCW", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_TILT_CW", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_TILT_CCW", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_ROTATE", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_PANZOOM", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_DOMINANT", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_PLUS", Kind::Color, ""),
    ("EVENT_NDOF_BUTTON_MINUS", Kind::Color, ""),
    ("NODE_SOCKET_FLOAT", Kind::Vector, ""),
    ("NODE_SOCKET_VECTOR", Kind::Vector, ""),
    ("NODE_SOCKET_RGBA", Kind::Vector, ""),
    ("NODE_SOCKET_SHADER", Kind::Vector, ""),
    ("NODE_SOCKET_BOOLEAN", Kind::Vector, ""),
    ("NODE_SOCKET_INT", Kind::Vector, ""),
    ("NODE_SOCKET_STRING", Kind::Vector, ""),
    ("NODE_SOCKET_OBJECT", Kind::Vector, ""),
    ("NODE_SOCKET_IMAGE", Kind::Vector, ""),
    ("NODE_SOCKET_GEOMETRY", Kind::Vector, ""),
    ("NODE_SOCKET_COLLECTION", Kind::Vector, ""),
    ("NODE_SOCKET_TEXTURE", Kind::Vector, ""),
    ("NODE_SOCKET_MATERIAL", Kind::Vector, ""),
    ("NODE_SOCKET_ROTATION", Kind::Vector, ""),
    ("NODE_SOCKET_MENU", Kind::Vector, ""),
    ("NODE_SOCKET_MATRIX", Kind::Vector, ""),
    ("NODE_SOCKET_BUNDLE", Kind::Vector, ""),
    ("NODE_SOCKET_CLOSURE", Kind::Vector, ""),
    ("NODE_SOCKET_FONT", Kind::Vector, ""),
    ("NODE_SOCKET_SCENE", Kind::Vector, ""),
    ("NODE_SOCKET_TEXT", Kind::Vector, ""),
    ("NODE_SOCKET_MASK", Kind::Vector, ""),
    ("NODE_SOCKET_SOUND", Kind::Vector, ""),
    ("NODE_SOCKET_INT_VECTOR", Kind::Vector, ""),
];
