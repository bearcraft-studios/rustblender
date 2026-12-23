// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The program behind a window: the file's interface laid out, its regions filled with what the
//! interface's scripts ask for, drawn, and answering the pointer. The same for the command that
//! makes pictures (`ui`) and for the real window (`view`).

mod drag_toggle;
mod handlers;
mod list_ops;
mod listen;
mod navigate;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod notify_tests;
mod outliner_ops;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod overlay_tests;
mod popups;
mod screen_ops;
mod tree_ops;
mod updates;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod upload_tests;
mod view2d_ops;

use crate::scene_view::frame_settings;
use blenkernel::DisplayScene;
use blenkernel::camera::{CameraParams, ZOOM_INIT_PERSP, sensor_size};
use blenkernel::view3d::{self, RV3D_CAMOB, RV3D_ORTHO, RV3D_PERSP, Shading, ViewSetup};
use blenloader::BlendFile;
use bpy::layout::replay;
use bpy::{PanelSteps, PanelsOf, Scripts, Shared};
use depsgraph::display::EvaluatedScene;
use draw::engines::overlay::OverlaySettings;
use draw::engines::workbench::ViewShading;
use draw::{Gpu, GpuScene, Renderer};
use editors::context::Context as Place;
use editors::interface::button::{Block, ButtonType, Emboss, flag};
use editors::interface::panel::{self, Panel, Surroundings};
use editors::interface::property::button_value_get;
use editors::interface::style::{Ui, style_default};
use editors::interface::view2d;
use editors::interface::widgets::draw_block;
use editors::outliner::tree::Store;
use editors::outliner::{self, Outliner};
use editors::regions;
use editors::screen::draw::{RegionPaint, WindowPaint, window_drawn, window_paint};
use interface::list::DrawList;
use interface::window::{clear_color, clear_picture, color};
use interface::{Frame, ListPainter, Placed, Shape, Target, WindowPainter};
use rna::{Data, DataPtr, FileData, PointerRna, RnaData};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windowmanager::handlers::Handlers;
use windowmanager::keymap::KeyConfig;
use windowmanager::operator::OperatorTypes;
use windowmanager::rct;
use windowmanager::screen::{RegionData, region_draw, region_type};
use windowmanager::space::{SpaceData, space_type};
use windowmanager::{AreaRef, Context, RegionId, WindowId};

use drag_toggle::to_block;

/// The default start-up file, as Blender 5.3.1 has it.
pub static STARTUP: &[u8] = include_bytes!("../../assets/startup.blend");

/// Window pictures hold display values, so writing them converts nothing.
pub const WINDOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub type RegionKey = (AreaRef, RegionId);

/// A picture of the window: a region's, or an open popup's by its place among them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PictureKey {
    Region(RegionKey),
    Popup(usize),
}

/// What a region shows besides its background.
enum Content {
    Header(Block),
    Panels(Vec<Panel>, Surroundings),
    Tree(Box<Outliner>),
}

/// A region as it was laid out last.
struct Shown {
    content: Content,
    /// Where the view's origin is in the region.
    offset: [f32; 2],
    /// How much further its view is moved, for the middles of pixels not to be on edges
    /// (`view2d_view_ortho`).
    eps: [f32; 2],
    size: [i32; 2],
}

/// A button of a region: its block's place among the panels, and its own.
type ButtonAt = (RegionKey, usize, usize);

pub struct Program {
    pub ctx: Context,
    pub win: WindowId,
    file: Arc<BlendFile>,
    /// The scene as the depsgraph evaluated it; `display` is what it shows.
    evaluated: Option<EvaluatedScene>,
    display: DisplayScene,
    data: Rc<RefCell<FileData>>,
    scripts: Scripts,
    fonts: blenfont::Fonts,
    style: dna::uiStyle,
    shown: HashMap<RegionKey, Shown>,
    /// What is open in each Outliner.
    trees: HashMap<RegionKey, Store>,
    /// The file was read without its interface (`G_FILE_NO_UI`): the Outliners' marks are taken
    /// from the scene's selection when they are first laid out (`ED_outliner_select_sync_from_all_tag`).
    sync_outliners: bool,
    list: DrawList,
    hover: Option<ButtonAt>,
    /// The button being dragged or typed into.
    active: Option<handlers::Active>,
    /// A press on a button that is on or off, which others can follow.
    toggling: Option<drag_toggle::Toggling>,
    /// A list's scroll bar or grip that is held.
    list_drag: Option<list_ops::ListDrag>,
    /// The same of a tree view, and a press on one of its items.
    view_hold: Option<tree_ops::ViewHold>,
    item_press: Option<tree_ops::ItemPress>,
    /// Where the pointer is (`eventstate->xy`).
    pointer: [i32; 2],
    /// The window's events so far, for clicks and drags.
    pub events: windowmanager::event::EventState,
    /// `win->runtime->eventstate->modifier` as the event being handled left it.
    eventstate_modifier: u8,
    /// The menus and pop-overs that are open, each from the one before it.
    pub popups: Vec<popups::Open>,
    /// Something was closed, so that what was under it has to be put together again.
    popups_changed: bool,
    /// What went wrong in the interface's scripts, each once.
    pub problems: Vec<String>,
    /// How long scripts and layouts took for the last frame.
    pub layout_time: Duration,
    /// What the scripts took of it in the last region.
    script_time: Duration,
    /// The key maps (`wmWindowManager::defaultconf`) and the operators they call.
    keyconf: Rc<KeyConfig>,
    ops: Rc<OperatorTypes<Program>>,
    /// The window's modal handlers and its own (`wmWindow::modalhandlers`, `handlers`).
    modal: Handlers,
    window_handlers: Handlers,
    /// What events reached that isn't ported, each said once.
    not_ported: Vec<String>,
    /// `screen.animation_play` toggled it: the window plays the timeline.
    pub animation_play: bool,
    /// The objects' selection in `display` changed; the painter takes them again as it draws.
    display_changed: bool,
    /// Who hears of changed properties: the regions, about what they showed when last drawn.
    bus: listen::Bus,
    /// The 3D cursor until the scene's is read (`Scene.cursor.location`).
    cursor: [f32; 3],
    /// What the 3D view's navigation keeps between calls.
    nav: editors::space_view3d::view3d_navigate::NavState,
    /// Each 3D view region's running smooth view and its timer (`RegionView3D::sms`,
    /// `smooth_timer`).
    smooth: std::collections::HashMap<
        RegionKey,
        (
            Option<Box<editors::space_view3d::view3d_navigate_smoothview::SmoothView3DStore>>,
            Option<windowmanager::timer::TimerId>,
        ),
    >,
    /// The timers' clock (`BLI_time_now_seconds` counts from here).
    pub clock: std::time::Instant,
}

/// What draws a program's window.
pub struct Painter {
    pub gpu: Gpu,
    renderer: Renderer,
    scene: GpuScene,
    window: WindowPainter<PictureKey>,
    lists: ListPainter,
}

/// The device the solid view draws with, as the interface's drawing takes it.
fn target(gpu: &Gpu) -> Target<'_> {
    Target { device: &gpu.device, queue: &gpu.queue, pipeline_cache: gpu.pipeline_cache.as_ref().map(|c| &c.cache) }
}

/// The blocks of a file as the interface's scripts see and change them: shared with the file until they are
/// written to. A file without an interface gets the
/// windows, workspaces and screens of `windows`.
fn visible_data(file: &Arc<BlendFile>, windows: Option<&Arc<BlendFile>>) -> Result<FileData, String> {
    let blocks = |f| blenloader::versioning::read_file(f).map(|main| main.into_blocks()).map_err(|e| e.to_string());
    let mut all = blocks(file)?;
    if let Some(w) = windows {
        let of_window = |code: &[u8; 4]| matches!(code, b"WM\0\0" | b"WS\0\0" | b"SN\0\0" | b"SR\0\0");
        let mut inside = false;
        all.extend(blocks(w)?.into_iter().filter(|b| {
            if &b.code != b"DATA" {
                inside = of_window(&b.code);
            }
            inside
        }));
    }
    let files: Vec<&Arc<BlendFile>> = std::iter::once(file).chain(windows).collect();
    Ok(FileData::of_files(&all, &files))
}

/// What a 3D view region shows, from its view.
fn region_view(file: &BlendFile, display: &DisplayScene, v3d: &dna::View3D, rv3d: &dna::RegionView3D) -> ViewSetup {
    let s = &v3d.shading;
    let shading = Shading {
        light: i64::from(s.light),
        color_type: i64::from(s.color_type),
        flag: i64::from(s.flag),
        single_color: s.single_color,
        background_type: i64::from(s.background_type),
        background_color: s.background_color,
        object_outline_color: s.object_outline_color,
        studio_light: dna::str_of(&s.studio_light).into_owned(),
        studiolight_rot_z: s.studiolight_rot_z,
    };
    let persp = i64::from(rv3d.persp);
    let scene = display.scene.and_then(|b| file.block(b));
    if persp == RV3D_CAMOB
        && let (Some(scene), Some((world, data))) = (scene, display.camera)
    {
        let mut view = view3d::camera_view(file, scene, world, data);
        if let Some(cam) = display.camera_eval() {
            view.params.from_camera(cam);
        }
        return ViewSetup { shading, ..view };
    }
    let persp = if persp == RV3D_CAMOB { RV3D_PERSP } else { persp };
    let mut params = CameraParams {
        lens: v3d.lens,
        clip_start: v3d.clip_start,
        clip_end: v3d.clip_end,
        zoom: ZOOM_INIT_PERSP,
        ..Default::default()
    };
    if persp == RV3D_ORTHO {
        params.clip_end *= 0.5;
        params.clip_start = -params.clip_end;
        params.is_ortho = true;
        params.ortho_scale = rv3d.dist * sensor_size(params.sensor_fit, params.sensor_x, params.sensor_y) / params.lens;
    }
    params.clamp();
    let viewmat = view3d::viewmatrix_from_rv3d(rv3d.viewquat, rv3d.dist, rv3d.ofs, persp);
    ViewSetup { viewmat, params, size: [1, 1], shading, persp }
}

/// The view, shading and overlays of a 3D view region.
fn view_settings(p: &Program, (area, region): RegionKey) -> Option<(ViewSetup, ViewShading, OverlaySettings)> {
    let area = p.ctx.area(p.win, area)?;
    let (SpaceData::View3D(v3d), RegionData::View3D(rv3d)) =
        (&area.spacedata.first()?.data, &area.regionbase.get(region)?.data)
    else {
        return None;
    };
    let tools = p.evaluated.as_ref().and_then(|e| {
        let scene = &e.main.id(e.graph.scene)?.data;
        scene.one::<dna::ToolSettings>(scene.own::<dna::Scene>()?.toolsettings)
    });
    let overlays = OverlaySettings::of(v3d, rv3d, &p.display, tools);
    Some((region_view(&p.file, &p.display, v3d, rv3d), ViewShading::of(&v3d.shading), overlays))
}

fn placed(r: &RegionPaint) -> Placed<PictureKey> {
    Placed {
        key: PictureKey::Region((r.area, r.region)),
        x: r.rect.xmin,
        y: r.rect.ymin,
        width: (rct::size_x(&r.rect) + 1).max(1) as u32,
        height: (rct::size_y(&r.rect) + 1).max(1) as u32,
        blend: r.overlap,
    }
}

fn popup_placed(p: &Program, n: usize) -> Option<Placed<PictureKey>> {
    let r = p.popups.get(n)?.popup.region;
    Some(Placed {
        key: PictureKey::Popup(n),
        x: r.xmin,
        y: r.ymin,
        width: (rct::size_x(&r) + 1).max(1) as u32,
        height: (rct::size_y(&r) + 1).max(1) as u32,
        blend: true,
    })
}

fn frame_shapes(paint: &WindowPaint) -> Frame {
    Frame {
        borders: paint
            .borders
            .iter()
            .map(|b| Shape { rect: b.rect, color: color(b.color), params: [b.scale, b.width, 0.0, 0.0] })
            .collect(),
        outlines: paint
            .outlines
            .iter()
            .map(|o| Shape { rect: o.rect, color: color(o.color), params: [o.line_width, o.radius, 0.0, 0.0] })
            .collect(),
    }
}

/// The smallest rectangle around all: first pixel and size, y up.
fn union_of<'a>(list: impl Iterator<Item = &'a Placed<PictureKey>>) -> Option<[u32; 4]> {
    let mut all: Option<[i32; 4]> = None;
    for p in list {
        let (x2, y2) = (p.x + p.width as i32, p.y + p.height as i32);
        all = Some(match all {
            Some([a, b, c, d]) => [a.min(p.x), b.min(p.y), c.max(x2), d.max(y2)],
            None => [p.x, p.y, x2, y2],
        });
    }
    let [x1, y1, x2, y2] = all?.map(|v| v.max(0) as u32);
    Some([x1, y1, x2.saturating_sub(x1), y2.saturating_sub(y1)])
}

/// The bytes of an editor's own DNA struct, and which struct it is.
fn space_bytes(s: &SpaceData) -> Option<(usize, &[u8])> {
    use dna::DnaStruct;
    macro_rules! all {
        ($($v:ident),+) => {
            match s {
                SpaceData::Unknown => None,
                $(SpaceData::$v(d) => Some((sdna_index(&**d), bytemuck::bytes_of(&**d))),)+
            }
        };
    }
    fn sdna_index<T: DnaStruct>(_: &T) -> usize {
        T::SDNA_INDEX
    }
    all!(
        View3D,
        Graph,
        Outliner,
        Properties,
        File,
        Image,
        Info,
        Seq,
        Text,
        Action,
        Nla,
        Script,
        Node,
        Console,
        UserPref,
        Clip,
        TopBar,
        StatusBar,
        Spreadsheet,
        Project
    )
}

/// Takes an editor's settings back from the data scripts and buttons change.
fn space_from(s: &mut SpaceData, bytes: &[u8]) {
    macro_rules! all {
        ($($v:ident),+) => {
            match s {
                SpaceData::Unknown => {}
                $(SpaceData::$v(d) => {
                    let into = bytemuck::bytes_of_mut(&mut **d);
                    if let Some(b) = bytes.get(..into.len()) {
                        into.copy_from_slice(b);
                    }
                })+
            }
        };
    }
    all!(
        View3D,
        Graph,
        Outliner,
        Properties,
        File,
        Image,
        Info,
        Seq,
        Text,
        Action,
        Nla,
        Script,
        Node,
        Console,
        UserPref,
        Clip,
        TopBar,
        StatusBar,
        Spreadsheet,
        Project
    );
}

/// The button of a block at a place (in the block's units), that does something.
fn find_button(block: &Block, at: [f32; 2]) -> Option<usize> {
    block.buttons.iter().rposition(|b| {
        let inside = windowmanager::rct::isect_ptf(&b.rect, at);
        let passive = matches!(
            b.kind,
            ButtonType::Label
                | ButtonType::Sepr
                | ButtonType::SeprLine
                | ButtonType::SeprSpacer
                | ButtonType::Roundbox
                | ButtonType::ListBox
        ) || (b.kind == ButtonType::Text && matches!(b.emboss, Emboss::None | Emboss::NoneOrStatus));
        inside && !passive && !b.has(flag::DISABLED | flag::HIDDEN | flag::SCROLLED)
    })
}

impl Program {
    pub fn new(file: BlendFile, ctx: Context, win: WindowId, own_window: bool) -> Result<Program, String> {
        let startup = if own_window {
            None
        } else {
            Some(Arc::new(BlendFile::from_bytes(STARTUP.to_vec()).map_err(|e| e.to_string())?))
        };
        let file = Arc::new(file);
        let (mut evaluated, display) = crate::scene_view::evaluated_scene(&file, false, None)?;
        let mut data = visible_data(&file, startup.as_ref())?;
        let preferences = editors::context::after_reading(&mut data, &ctx.user);
        if let Some(e) = &mut evaluated {
            // Reading ends with `BKE_main_collection_sync_remap`.
            data.keep_changes(e.main.highest_address());
            updates::write_layers(&mut data, &e.main);
            updates::carry(&mut e.main, &data.take_changes());
        }
        let data = Rc::new(RefCell::new(data));
        let shared: Shared = data.clone();
        let mut scripts = Scripts::new(makesrna::blender_rna(), shared, bpy::bundled::find)?;
        scripts.s.preferences.set(preferences);
        scripts.load_interface()?;
        let keyconf = bpy::keymaps::default_keyconfig(scripts.s.brna, &bpy::keymaps::KeyConfigPrefs::default())
            .unwrap_or_else(|e| {
                log::warn!("the default key configuration: {e}");
                KeyConfig::default()
            });
        let (window_handlers, modal) = windowmanager::handlers::window_handlers();
        scripts.file_was_read("");
        Ok(Program {
            ctx,
            win,
            file,
            evaluated,
            display,
            data,
            scripts,
            fonts: blenfont::Fonts::bundled(),
            style: style_default(),
            shown: HashMap::new(),
            trees: HashMap::new(),
            sync_outliners: !own_window,
            list: DrawList::default(),
            hover: None,
            active: None,
            toggling: None,
            list_drag: None,
            view_hold: None,
            item_press: None,
            pointer: [0; 2],
            events: windowmanager::event::EventState::default(),
            popups: Vec::new(),
            popups_changed: false,
            eventstate_modifier: 0,
            problems: Vec::new(),
            layout_time: Duration::ZERO,
            script_time: Duration::ZERO,
            keyconf: Rc::new(keyconf),
            ops: Rc::new(handlers::operator_types()),
            modal,
            window_handlers,
            not_ported: Vec::new(),
            animation_play: false,
            display_changed: false,
            bus: Default::default(),
            cursor: [0.0; 3],
            nav: Default::default(),
            smooth: Default::default(),
            clock: std::time::Instant::now(),
        })
    }

    fn note(&mut self, all: impl IntoIterator<Item = (String, usize)>) {
        for (p, _) in all {
            if !self.problems.contains(&p) {
                log::warn!("{p}");
                self.problems.push(p);
            }
        }
    }

    /// Where a region is among the data scripts see. What is new since the file was read gets its
    /// data here, and the sizes scripts ask for are brought up to date.
    fn place(&mut self, (aref, id): RegionKey) -> Place {
        let win = self.win;
        let window_address = self.ctx.windows.get(win).map(|w| w.address).unwrap_or_default();
        let screen_address = self.ctx.active_screen(win).map(|s| s.address).unwrap_or_default();
        let mut data = self.data.borrow_mut();
        let data: &mut dyn RnaData = &mut *data;
        let manager = data.ids(*b"WM").first().copied();
        let window = manager.and_then(|m| data.find(m, window_address));
        let screen = manager.and_then(|m| data.find(m, screen_address));
        let mut place = Place { manager, window, screen, ..Place::default() };
        let owner = if matches!(aref, AreaRef::Global(_)) { manager } else { screen.or(manager) };
        let (Some(owner), Some(area)) = (owner, self.ctx.area_mut(win, aref)) else { return place };

        if let Some(s) = area.spacedata.iter_mut().next()
            && let Some((index, bytes)) = space_bytes(&s.data)
        {
            let at = data.find(owner, s.address).filter(|a| !s.address.is_null() && data.sdna_index(*a) == index);
            let at = at.unwrap_or_else(|| data.alloc(owner, index, bytes));
            s.address = at.addr;
            place.space = Some(at);
        }
        place.area = data.find(owner, area.address).filter(|_| !area.address.is_null());
        if let Some(d) = place.area.and_then(|a| data.dna_mut::<dna::ScrArea>(a).ok()) {
            (d.spacetype, d.winx, d.winy, d.totrct) = (area.spacetype, area.winx, area.winy, area.totrct);
            d.spacedata.first_ = place.space.map(|s| s.addr).unwrap_or_default();
        }
        if let Some(r) = area.regionbase.get_mut(id) {
            place.region = data.find(owner, r.address).filter(|_| !r.address.is_null());
            if let Some(d) = place.region.and_then(|a| data.dna_mut::<dna::ARegion>(a).ok()) {
                (d.winx, d.winy, d.winrct, d.regiontype) = (r.winx, r.winy, r.winrct, r.regiontype);
                (d.alignment, d.flag) = (r.alignment, r.flag);
                (d.v2d.cur, d.v2d.mask, d.v2d.tot) = (r.v2d.cur, r.v2d.mask, r.v2d.tot);
            }
        }
        place
    }

    /// Takes over what buttons and scripts changed in the editors' settings.
    fn pull_spaces(&mut self) {
        let data = self.data.borrow();
        let data: &dyn RnaData = &*data;
        let Some(manager) = data.ids(*b"WM").first().copied() else { return };
        let screen = self.ctx.active_screen(self.win).and_then(|s| data.find(manager, s.address));
        for aref in self.ctx.area_refs(self.win) {
            let owner = if matches!(aref, AreaRef::Global(_)) { manager } else { screen.unwrap_or(manager) };
            let Some(area) = self.ctx.area_mut(self.win, aref) else { continue };
            for s in area.spacedata.iter_mut().filter(|s| !s.address.is_null()) {
                if let Some(bytes) = data.find(owner, s.address).and_then(|at| data.bytes(at)) {
                    space_from(&mut s.data, bytes);
                }
            }
        }
    }

    /// The name scripts have for a number of an enum every panel has.
    fn word(&self, property: &str, value: i32) -> String {
        let brna = self.scripts.s.brna;
        let prop = brna.struct_find("Panel").and_then(|p| brna.struct_find_property(p, property));
        let items = match prop.map(|p| &brna.prop(p).kind) {
            Some(rna::PropertyKind::Enum(k)) => k.items(),
            _ => &[],
        };
        rna::enum_from_value(items, value)
            .and_then(|i| items.get(i))
            .map_or_else(String::new, |i| i.identifier.to_string())
    }

    /// What the panels of a region's tab ask for.
    fn panels(&mut self, place: Place, space: &str, region: &str) -> Vec<PanelSteps> {
        let saved = self.scripts.s.read(|rna| Ok(place.region.map(|r| bpy::session::saved_panels(rna, r))));
        let saved = saved.ok().flatten().unwrap_or_default();
        let find = |name: &str| saved.iter().find(|s| s.0 == name).map(|s| (s.1, s.2));
        self.scripts.panels(place, PanelsOf { space, region, category: None }, &find)
    }

    /// Runs something with what a region's contents are laid out with.
    fn with_place<T>(
        &self,
        place: &Place,
        spacetype: u8,
        regiontype: i16,
        size: [i32; 2],
        f: impl FnOnce(&regions::Place<'_, '_>) -> T,
    ) -> T {
        let brna = self.scripts.s.brna;
        let data = self.data.borrow();
        // What some properties offer depends on where they are shown.
        let mut rna = rna::Rna::new(brna, &*data);
        let place = &Place { preferences: place.preferences.or(self.scripts.s.preferences.get()), ..*place };
        rna.context = Some(editors::context::Reader { c: place, rna: &rna }.pointers());
        let scene = editors::context::Reader { c: place, rna: &rna }.scene();
        let unit = scene.and_then(|s| rna.main().ok()?.dna::<dna::Scene>(s).ok().map(|s| s.unit));
        let area = place.area.zip(brna.struct_find("Area"));
        f(&regions::Place {
            ui: self.ui(spacetype, regiontype),
            rna: &rna,
            unit: unit.unwrap_or_else(bytemuck::Zeroable::zeroed),
            area: area.map(|(a, t)| PointerRna::new(place.screen, t, Data::Dna(a))),
            size,
            lie: place.region.map_or_else(regions::Lie::default, |r| regions::Lie::of(&*data, r)),
            views: Rc::default(),
        })
    }

    fn ui(&self, spacetype: u8, regiontype: i16) -> Ui<'_> {
        Ui {
            user: &self.ctx.user,
            theme: &self.ctx.theme,
            style: &self.style,
            fonts: &self.fonts,
            spacetype,
            regiontype,
        }
    }

    /// Lays out what a region shows, if it is one the scripts fill.
    fn lay_out(&mut self, r: &RegionPaint) -> Option<Shown> {
        let started = Instant::now();
        let key = (r.area, r.region);
        let size = [rct::size_x(&r.rect) + 1, rct::size_y(&r.rect) + 1];
        let place = self.place(key);
        let (space, region) =
            (self.word("bl_space_type", i32::from(r.spacetype)), self.word("bl_region_type", i32::from(r.regiontype)));
        enum Asked {
            Header(String, Vec<bpy::layout::Step>),
            Panels(Vec<PanelSteps>),
            Tree,
        }
        let asked = match r.regiontype {
            region_type::HEADER | region_type::TOOL_HEADER => {
                *self.scripts.s.place.borrow_mut() = place;
                let class = self.scripts.header_class(&space, &region)?;
                let name = self.scripts.s.word(&class, "bl_idname").unwrap_or_default();
                let steps = self.scripts.s.clone().steps(&mut self.scripts.py, &class, "draw", &[]);
                Asked::Header(name, steps)
            }
            region_type::WINDOW | region_type::NAV_BAR
                if matches!(r.spacetype, space_type::PROPERTIES | space_type::USERPREF) =>
            {
                Asked::Panels(self.panels(place, &space, &region))
            }
            region_type::TOOLS => Asked::Panels(self.panels(place, &space, &region)),
            region_type::WINDOW if r.spacetype == space_type::OUTLINER => Asked::Tree,
            _ => return None,
        };

        self.script_time = started.elapsed();

        let v2d = self.ctx.region(self.win, r.area, r.region)?.v2d;
        let mut store = matches!(asked, Asked::Tree).then(|| self.trees.remove(&key)).flatten();
        let sync_outliners = self.sync_outliners;
        let views = self.views_before(key, place.region);
        let laid = self.with_place(&place, r.spacetype, r.regiontype, size, |at| match asked {
            Asked::Header(name, steps) => {
                let global = matches!(r.spacetype, space_type::TOPBAR | space_type::STATUSBAR);
                let laid = regions::header(at, &name, global, |i, root| replay(i, root, &steps));
                Some((Content::Header(laid.block), [laid.width, size[1]], laid.problems))
            }
            Asked::Panels(steps) => {
                let tools = r.regiontype == region_type::TOOLS;
                let around = Surroundings { overlap: r.overlap, floating: false, tools, tabs: 0 };
                let mut problems = Vec::new();
                let width = (v2d.cur.xmax - v2d.cur.xmin).round() as i32;
                let contents = steps.into_iter().map(PanelSteps::contents).collect();
                let narrow = r.regiontype == region_type::NAV_BAR;
                let at = &regions::Place { views, ..at.clone() };
                let (panels, reach) = panel::lay_out_all(at, &around, contents, width, narrow, &mut problems);
                Some((Content::Panels(panels, around), [reach[0], -reach[1]], problems))
            }
            Asked::Tree => {
                let read = || Some(Store::read(at.rna.main().ok()?, place.space?));
                let store = store.get_or_insert_with(|| {
                    let mut s = read().unwrap_or_default();
                    if sync_outliners {
                        s.tag_sync();
                    }
                    s
                });
                let mut t = outliner::lay_out(at, &place, store, &v2d)?;
                let (reach, problems) = (t.reach, std::mem::take(&mut t.problems));
                Some((Content::Tree(Box::new(t)), reach, problems))
            }
        });
        if let Some(s) = store {
            self.trees.insert(key, s);
        }
        let Some((mut content, reach, problems)) = laid else {
            self.note([("the Outliner shows only view layers yet".to_owned(), 1)]);
            return None;
        };
        if let Content::Tree(t) = &mut content {
            let numbers = std::mem::take(&mut t.tree.sort_numbers);
            outliner::tree::write_sort_numbers(&mut *self.data.borrow_mut(), &numbers);
        }
        let script_problems = self.scripts.s.problems.take();
        self.note(script_problems.into_iter().chain(problems));
        let user = self.ctx.user;
        let v2d = &mut self.ctx.region_mut(self.win, r.area, r.region)?.v2d;
        view2d::tot_rect_set(&user, v2d, reach[0], reach[1]);
        let mut lie = place.region.map(|r| regions::Lie::of(&*self.data.borrow(), r)).unwrap_or_default();
        if matches!(content, Content::Tree(_)) {
            // `draw_outliner` turns `V2D_PIXELOFS_X` and `V2D_PIXELOFS_Y` on, also in a new area.
            lie.shift = [1.0; 2];
        }
        let offset = [lie.shift[0] - v2d.cur.xmin, lie.shift[1] - v2d.cur.ymin];
        if let Content::Header(b) = &content {
            let reached = b.buttons.iter().filter(|b| b.is_interactive(true));
            let rects = reached.map(|but| b.pixel_rect(&but.rect, offset)).collect();
            if let Some(region) = self.ctx.region_mut(self.win, r.area, r.region) {
                region.runtime.buttons = rects;
            }
        }
        let eps = lie.shift.map(|s| (1.0 + s) * 0.001);
        Some(Shown { content, offset, eps, size })
    }

    /// What to draw in a region, on a background that is clear or the region's own.
    fn region_list(&mut self, r: &RegionPaint) -> bool {
        let key = (r.area, r.region);
        let rebuild = r.do_draw & region_draw::NO_REBUILD == 0 || !self.shown.contains_key(&key);
        if rebuild {
            let t = Instant::now();
            self.script_time = Duration::ZERO;
            match self.lay_out(r) {
                Some(s) => self.shown.insert(key, s),
                None => self.shown.remove(&key),
            };
            self.views_laid_out(key);
            self.show_typed();
            self.layout_time += t.elapsed();
        }
        let top =
            self.ctx.region(self.win, r.area, r.region).is_some_and(|r| r.side() == windowmanager::screen::align::TOP);
        let Some(shown) = self.shown.get(&key) else { return false };
        // Apart from the rest while it is filled.
        let mut list = std::mem::take(&mut self.list);
        let ui = self.ui(r.spacetype, r.regiontype);
        list.clear();
        match &shown.content {
            Content::Header(b) => {
                if r.regiontype == region_type::TOOL_HEADER && r.overlap {
                    regions::draw_sections(&ui, &mut list, b, shown.offset, shown.size, top);
                }
                draw_block(&ui, &mut list, b, shown.offset, shown.size);
            }
            Content::Panels(p, around) => panel::draw(&ui, &mut list, around, p, shown.offset, shown.size),
            Content::Tree(t) => t.draw(&ui, &mut list, shown.offset, shown.size),
        }
        self.list = list;
        self.subscribe(key);
        true
    }

    // The pointer.

    fn region_at(&self, xy: [i32; 2]) -> Option<(RegionKey, [f32; 2])> {
        let t = editors::screen::query::event_target(&self.ctx, self.win, xy)?;
        Some(((t.area, t.region?), [t.mval[0] as f32, t.mval[1] as f32]))
    }

    /// The button at a place of the window.
    fn button_at(&self, xy: [i32; 2]) -> Option<ButtonAt> {
        let (key, at) = self.region_at(xy)?;
        let shown = self.shown.get(&key)?;
        let find = |block: &Block, offset: [f32; 2]| find_button(block, to_block(block, offset, shown.eps, at));
        match &shown.content {
            Content::Header(b) => find(b, shown.offset).map(|i| (key, 0, i)),
            Content::Tree(t) => find(&t.block, shown.offset).map(|i| (key, 0, i)),
            Content::Panels(all, _) => panel::flat(all).iter().enumerate().find_map(|(n, p)| {
                let offset = [shown.offset[0] + p.at[0] as f32, shown.offset[1] + p.at[1] as f32];
                find(&p.block, offset).map(|i| (key, n, i))
            }),
        }
    }

    fn block_mut(&mut self, (key, n, _): ButtonAt) -> Option<&mut Block> {
        match &mut self.shown.get_mut(&key)?.content {
            Content::Header(b) => Some(b),
            Content::Tree(t) => Some(&mut t.block),
            Content::Panels(all, _) => panel::flat_mut(all, n),
        }
    }

    fn redraw_region(&mut self, (area, region): RegionKey, rebuild: bool) {
        if let Some(r) = self.ctx.region_mut(self.win, area, region) {
            if rebuild { r.tag_redraw() } else { r.tag_redraw_no_rebuild() }
        }
    }

    /// The pointer moved: the button under it lights up. Whether anything has to be drawn.
    pub fn pointer_moved(&mut self, xy: [i32; 2]) -> bool {
        if let Some(changed) = self.popup_pointer(xy) {
            self.popups_changed |= changed;
            return changed;
        }
        // The Outliner's lines light up through `outliner.highlight_update`.
        let now = self.button_at(xy);
        let left = self.hover.map(|h| h.0);
        let changed = now != self.hover;
        if changed {
            self.unhover();
            if let Some(at) = now {
                self.light(at, true);
            }
            self.hover = now;
        }
        let here = now.map(|n| n.0);
        let mut rows = false;
        for key in left.into_iter().filter(|k| Some(*k) != here).chain(here) {
            rows |= self.light_rows(key, xy);
        }
        changed || rows
    }

    /// Whether a button is lit by the pointer.
    fn light(&mut self, at: ButtonAt, on: bool) {
        if let Some(b) = self.block_mut(at).and_then(|b| b.buttons.get_mut(at.2)) {
            b.active = on;
            b.flag = if on { b.flag | flag::HOVER } else { b.flag & !flag::HOVER };
        }
        self.redraw_region(at.0, false);
    }

    /// Lets go of the button that is lit.
    fn unhover(&mut self) {
        if let Some(at) = self.hover.take() {
            self.light(at, false);
        }
    }

    /// Presses what is at a place: properties that are on or off, choices, tabs and panels' headers.
    /// Fields and operators wait for the event system; what would run is logged.
    pub fn click(&mut self, xy: [i32; 2]) -> bool {
        if let Some(done) = self.popup_click(xy) {
            self.popups_changed = true;
            return done;
        }
        let Some(at) = self.button_at(xy) else { return self.click_panel(xy) };
        let Some(b) = self.block_mut(at).and_then(|b| b.buttons.get(at.2)).cloned() else { return false };
        if drag_toggle::is_workspace_tab(&b) {
            return self.workspace_tab(&b);
        }
        if self.open_from(at) {
            self.popups_changed = true;
            return true;
        }
        let done = self.press(&b);
        if done {
            self.redraw_region(at.0, true);
        }
        done
    }

    /// Goes to the workspace of a tab.
    fn workspace_tab(&mut self, b: &editors::interface::button::Button) -> bool {
        let found = self.ctx.workspaces.iter_ids().find(|(_, w)| w.name == b.str).map(|(id, _)| id);
        let Some(ws) = found else { return false };
        editors::screen::edit::workspace_change(&mut self.ctx, self.win, ws);
        editors::screen::edit::screen_refresh(&mut self.ctx, self.win);
        // The bars stay, for the pointer to go on over the tabs before they are drawn again.
        self.shown.retain(|(area, _), _| matches!(area, AreaRef::Global(_)));
        for key in self.shown.keys().copied().collect::<Vec<_>>() {
            self.redraw_region(key, true);
        }
        self.hover = None;
        true
    }

    /// Sets the value a press on a button gives its property (`apply_but`), without what follows a
    /// change. None for buttons a press does something else with.
    fn value_set(&self, b: &editors::interface::button::Button) -> Option<rna::Res<()>> {
        let l = b.link.as_deref()?;
        match b.kind {
            ButtonType::Checkbox
            | ButtonType::CheckboxN
            | ButtonType::Toggle
            | ButtonType::ToggleN
            | ButtonType::IconToggle
            | ButtonType::IconToggleN => Some(self.scripts.s.write(|r| {
                // `apply_but_TOG`: the value as it is now, which may have changed since it was drawn.
                let on = button_value_get(r, l)? != 0.0;
                if l.index > 0 || matches!(r.rna_or_id(&l.ptr, l.prop)?.array_len, Some(n) if n > 0) {
                    r.boolean_set_index(&l.ptr, l.prop, l.index.max(0) as usize, !on)
                } else {
                    r.boolean_set(&l.ptr, l.prop, !on)
                }
            })),
            ButtonType::Row | ButtonType::Tab | ButtonType::ButMenu => {
                Some(self.scripts.s.write(|r| r.enum_set(&l.ptr, l.prop, b.hardmax as i32)))
            }
            // The row's item becomes the active one (`apply_but_ROW`).
            ButtonType::ListRow => Some(self.scripts.s.write(|r| r.int_set(&l.ptr, l.prop, b.hardmax as i32))),
            _ => None,
        }
    }

    /// `apply_but_funcs_after` for one button: the property's update, then the button's function.
    fn funcs_after(&mut self, b: &editors::interface::button::Button) -> rna::Res<()> {
        let Some(l) = b.link.as_deref() else { return Ok(()) };
        self.scripts.s.write(|r| r.property_update(&l.ptr, l.prop))?;
        let Some(f) = &b.func else { return Ok(()) };
        let (modifier, mut missing) = (self.eventstate_modifier, Vec::new());
        let called = self.scripts.s.write(|r| f.call(r, modifier, &mut missing));
        for m in missing {
            windowmanager::handlers::HandlerContext::not_ported(self, m);
        }
        called
    }

    /// Does what a button stands for; whether it did.
    fn press(&mut self, b: &editors::interface::button::Button) -> bool {
        if let Some(o) = &b.operation {
            log::info!("{}: operators aren't there yet", o.name);
            return false;
        }
        let Some(done) = self.value_set(b) else { return false };
        let done = done.and_then(|()| self.funcs_after(b));
        if let Err(e) = done {
            self.note([(e.to_string(), 1)]);
        }
        self.pull_spaces();
        self.do_notifiers();
        true
    }

    /// Opens or closes the panel whose header is there.
    fn click_panel(&mut self, xy: [i32; 2]) -> bool {
        let Some((key, at)) = self.region_at(xy) else { return false };
        let unit = windowmanager::userdef::unit(&self.ctx.user) as f32;
        let Some(Shown { content: Content::Panels(all, _), offset, .. }) = self.shown.get(&key) else { return false };
        let hit = panel::flat(all).into_iter().find(|p| {
            let top = offset[1] + (p.at[1] + p.size[1]) as f32;
            let left = offset[0] + p.at[0] as f32;
            !p.kind.no_header
                && at[1] >= top
                && at[1] < top + unit * 1.25
                && at[0] >= left
                && at[0] < left + p.size[0] as f32
        });
        let Some((name, open)) = hit.map(|p| (p.kind.idname.clone(), p.open)) else { return false };
        self.save_panel(key, &name, !open);
        self.redraw_region(key, true);
        true
    }

    /// Keeps whether a panel is open with its region, as files have it.
    fn save_panel(&mut self, key: RegionKey, name: &str, open: bool) {
        const CLOSED: i16 = 1 << 2;
        let place = self.place(key);
        let Some(region) = place.region else { return };
        let mut data = self.data.borrow_mut();
        let data: &mut dyn RnaData = &mut *data;
        let Ok(list) = data.dna::<dna::ARegion>(region).map(|r| r.panels) else { return };
        let mut lists = vec![list];
        let mut found: Option<DataPtr> = None;
        let mut last = None;
        while let Some(list) = lists.pop() {
            for p in editors::context::list_items(data, region, &list) {
                let Ok(d) = data.dna::<dna::Panel>(p) else { continue };
                if dna::str_of(&d.panelname) == name {
                    found = Some(p);
                }
                lists.push(d.children);
                last = Some((p, d.sortorder));
            }
        }
        if found.is_none() {
            // `BKE_panel_new`, at the end of the region's list.
            let mut new: dna::Panel = bytemuck::Zeroable::zeroed();
            for (d, s) in new.panelname.iter_mut().zip(name.bytes().take(63)) {
                *d = s;
            }
            new.sortorder = last.map_or(0, |l| l.1 + 1);
            let at = data.alloc(region, <dna::Panel as dna::DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&new));
            let Ok(r) = data.dna_mut::<dna::ARegion>(region) else { return };
            let before = r.panels.last_;
            r.panels.last_ = at.addr;
            if r.panels.first_.is_null() {
                r.panels.first_ = at.addr;
            } else if let Some(b) = data.find(region, before)
                && let Ok(p) = data.dna_mut::<dna::Panel>(b)
            {
                p.next = at.addr;
            }
            found = Some(at);
        }
        if let Some(p) = found.and_then(|p| data.dna_mut::<dna::Panel>(p).ok()) {
            p.flag = if open { p.flag & !CLOSED } else { p.flag | CLOSED };
        }
    }

    /// Playback (`screen.animation_play`'s step): the scene's next frame, evaluated; `None` when
    /// there is no scene. The painter draws it after [`Painter::frame_changed`].
    pub fn frame_step(&mut self) -> Option<i32> {
        let e = self.evaluated.as_mut()?;
        let frame = e.frame_step();
        self.display = e.display_scene();
        Some(frame)
    }

    /// Frames a second of the scene (`FPS`).
    #[must_use]
    pub fn fps(&self) -> f64 {
        let r = self
            .evaluated
            .as_ref()
            .and_then(|e| e.main.own::<dna::Scene>(e.graph.scene))
            .map(|s| (s.r.frs_sec, s.r.frs_sec_base));
        r.map_or(24.0, |(n, base)| f64::from(n) / f64::from(base).max(1e-6))
    }

    /// Whether something has to be drawn.
    pub fn is_tagged(&self) -> bool {
        let region = |a: AreaRef| {
            self.ctx.area(self.win, a).is_some_and(|a| a.regionbase.iter().any(|r| r.runtime.do_draw != 0))
        };
        self.popups_changed
            || self.ctx.active_screen(self.win).is_some_and(|s| s.do_draw)
            || self.ctx.area_refs(self.win).into_iter().any(region)
    }

    /// Has a region drawn again.
    pub fn tag(&mut self, key: RegionKey) {
        self.redraw_region(key, true);
    }
}

impl Painter {
    pub fn new(
        gpu: Gpu,
        renderer: Renderer,
        program: &Program,
        format: wgpu::TextureFormat,
    ) -> Result<Painter, String> {
        let scene = GpuScene::build(&gpu, &program.file, &program.display)?;
        let window = WindowPainter::new(target(&gpu), format);
        let lists = ListPainter::new(target(&gpu), interface::window::PICTURE_FORMAT);
        gpu.save_pipeline_cache();
        Ok(Painter { gpu, renderer, scene, window, lists })
    }

    pub fn picture_bytes(&self) -> u64 {
        self.window.picture_bytes()
    }

    /// Draws the regions that are tagged and puts the window together: only the pixels of those
    /// regions, unless the frame itself changed or `all` is asked for. Returns how many regions were
    /// drawn.
    pub fn draw(&mut self, p: &mut Program, view: &wgpu::TextureView, size: (u32, u32), all: bool) -> usize {
        let started = Instant::now();
        p.layout_time = Duration::ZERO;
        p.do_notifiers();
        if std::mem::take(&mut p.display_changed)
            && let Err(e) = self.frame_changed(p)
        {
            log::warn!("{e}");
        }
        p.update_view_matrices();
        let paint = window_paint(&p.ctx, p.win);
        let mut places: Vec<Placed<PictureKey>> = paint.regions.iter().map(placed).collect();
        // Where a popup closed, what is under it shows again.
        let popups_changed = std::mem::take(&mut p.popups_changed);
        let whole = all || popups_changed || p.ctx.active_screen(p.win).is_some_and(|s| s.do_draw);
        let mut dirty: Vec<(&RegionPaint, Placed<PictureKey>)> = Vec::new();
        for (r, at) in paint.regions.iter().zip(&places) {
            let (_, fresh) = self.window.picture(target(&self.gpu), at.key, at.width, at.height);
            if fresh || r.do_draw != 0 {
                dirty.push((r, *at));
            }
        }
        log::debug!("window: what to draw was found in {:?}", started.elapsed());
        let mut again = Vec::new();
        // The regions go to the GPU together.
        let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        for (r, at) in &dirty {
            let started = Instant::now();
            if r.spacetype == space_type::VIEW3D && r.regiontype == region_type::WINDOW && self.draw_view(p, r, at) {
                p.subscribe((r.area, r.region));
                log::debug!("window: 3D view drawn in {:?}", started.elapsed());
                if self.renderer.needs_redraw() {
                    again.push((r.area, r.region));
                }
                continue;
            }
            let laid_before = p.layout_time;
            let filled = p.region_list(r);
            let listed = started.elapsed();
            let (picture, _) = self.window.picture(target(&self.gpu), at.key, at.width, at.height);
            // What a tool header lies over shows between its parts.
            let clear =
                if filled && r.overlap && r.regiontype == region_type::TOOL_HEADER { [0; 4] } else { r.background };
            let clear = clear_color(clear, r.overlap);
            if filled {
                let (gpu, size) = (target(&self.gpu), (at.width, at.height));
                self.lists.draw(gpu, &mut encoder, &picture.view, size, Some(clear), &p.list, &p.fonts);
            } else {
                clear_picture(&mut encoder, picture, clear);
            }
            let laid = p.layout_time - laid_before;
            log::debug!(
                "window: region {}/{} drawn in {:?}: scripts {:?}, layout {:?}, shapes {:?}, recorded {:?}",
                r.spacetype,
                r.regiontype,
                started.elapsed(),
                if laid.is_zero() { laid } else { p.script_time },
                laid.saturating_sub(p.script_time),
                listed.saturating_sub(laid),
                started.elapsed().saturating_sub(listed),
            );
        }
        if !dirty.is_empty() {
            self.gpu.queue.submit([encoder.finish()]);
        } else if !whole {
            return 0;
        }
        let drawn = dirty.len();
        if popups_changed {
            for n in 0..p.popups.len() {
                places.extend(self.draw_popup(p, n));
            }
        } else {
            places.extend((0..p.popups.len()).filter_map(|n| popup_placed(p, n)));
        }
        let damage = if whole { None } else { union_of(dirty.iter().map(|(_, at)| at)) };
        let frame = frame_shapes(&paint);
        let composing = Instant::now();
        self.window.compose(target(&self.gpu), view, size, &places, &frame, damage);
        window_drawn(&mut p.ctx, p.win);
        log::debug!("window: composed in {:?}, {drawn} regions in {:?}", composing.elapsed(), started.elapsed());
        // A view still gathers samples of its edges.
        for (area, region) in again {
            if let Some(r) = p.ctx.region_mut(p.win, area, region) {
                r.tag_redraw();
            }
        }
        drawn
    }

    /// Draws an open popup; where its picture goes.
    fn draw_popup(&mut self, p: &mut Program, n: usize) -> Option<Placed<PictureKey>> {
        let at = popup_placed(p, n)?;
        let mut list = std::mem::take(&mut p.list);
        list.clear();
        p.popups.get(n)?.popup.draw(&p.ui(0, region_type::TEMPORARY), &mut list);
        p.list = list;
        let (picture, _) = self.window.picture(target(&self.gpu), at.key, at.width, at.height);
        let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let size = (at.width, at.height);
        self.lists.draw(
            target(&self.gpu),
            &mut encoder,
            &picture.view,
            size,
            Some(wgpu::Color::TRANSPARENT),
            &p.list,
            &p.fonts,
        );
        self.gpu.queue.submit([encoder.finish()]);
        Some(at)
    }

    /// Draws what the program shows after its frame changed.
    pub fn frame_changed(&mut self, p: &Program) -> Result<(), String> {
        let started = std::time::Instant::now();
        self.scene.set_objects(&self.gpu, &p.file, &p.display)?;
        log::debug!("3D views: the changed scene was taken in {:?}", started.elapsed());
        Ok(())
    }

    /// While a view moves it is drawn with fewer samples.
    pub fn set_navigating(&mut self, on: bool) {
        self.renderer.is_navigating = on;
    }

    /// The solid view of a 3D view region. `false` when it has none.
    fn draw_view(&mut self, p: &Program, r: &RegionPaint, at: &Placed<PictureKey>) -> bool {
        let Some((view, shading, overlays)) = view_settings(p, (r.area, r.region)) else { return false };
        let mut settings = frame_settings(&view, &p.display, false, at.width, at.height);
        if let Err(e) = self.scene.ensure_view(&self.gpu, &p.file, &p.display, &shading, &overlays) {
            log::warn!("{e}");
        }
        settings.view_shading = Some(shading);
        settings.view_overlays = Some(overlays);
        let (picture, _) = self.window.picture(target(&self.gpu), at.key, at.width, at.height);
        // Each view keeps its own samples.
        let key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            at.key.hash(&mut h);
            h.finish()
        };
        self.renderer.render_view(key, &self.gpu, &self.scene, &settings, &picture.linear, at.width, at.height);
        true
    }
}
