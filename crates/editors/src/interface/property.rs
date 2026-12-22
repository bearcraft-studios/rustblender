// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Buttons for properties of data: their kind, limits, value and the text they show.
//!
//! Ported from editors/interface/interface.cc, interface_utils.cc and the parts of
//! makesrna/intern/rna_access.cc the interface asks (v5.3.1).

use super::button::{Button, ButtonType, Emboss, Extra, Scale, draw, flag};
use super::items::{Items, Link, MenuOf};
use super::units;
use blenfont::Icon;
use dna::rctf;
use rna::{
    PROP_ACCELERATION, PROP_ANIMATABLE, PROP_AXISANGLE, PROP_BOOLEAN, PROP_COLLECTION, PROP_COLOR, PROP_COLOR_GAMMA,
    PROP_COORDS, PROP_DIRECTION, PROP_EDITABLE, PROP_ENUM, PROP_ENUM_FLAG, PROP_EULER, PROP_FACTOR, PROP_FLOAT,
    PROP_FORCE_UNDO, PROP_ICONS_CONSECUTIVE, PROP_ICONS_REVERSE, PROP_INT, PROP_LIB_EXCEPTION, PROP_NEVER_NULL,
    PROP_NEVER_UNLINK, PROP_NONE, PROP_PERCENTAGE, PROP_PIXEL, PROP_PIXEL_DIAMETER, PROP_POINTER, PROP_QUATERNION,
    PROP_REGISTER, PROP_STRING, PROP_TEXTEDIT_UPDATE, PROP_TRANSLATION, PROP_UNIT_NONE, PROP_UNIT_ROTATION,
    PROP_UNIT_TIME, PROP_UNIT_TIME_ABSOLUTE, PROP_VELOCITY, PROP_XYZ, PROP_XYZ_LENGTH, PointerRna, PropId, PropRef,
    PropertyKind, PropertyRna, PropertyScaleType, PropertySubType, Res, Rna, STRUCT_UNDO, rna_subtype_unit,
};

/// `UI_PRECISION_FLOAT_MAX`.
const PRECISION_MAX: i32 = 6;
/// `UI_PRECISION_FLOAT_SCALE`.
const STEP_SCALE: f32 = 0.01;
/// `UI_FLOAT_VALUE_DISPLAY_MAX`: from here on it is infinite.
const SHOWN_MAX: f64 = 3.40282e38_f32 as f64;
/// `RNA_NO_INDEX`: the whole of an array.
pub const WHOLE: i32 = -1;

/// The two letters an ID's name begins with.
fn id_code(rna: &Rna<'_>, id: rna::DataPtr) -> Res<[u8; 2]> {
    let name = &rna.main()?.dna::<dna::ID>(id)?.name;
    Ok([name[0], name[1]])
}

/// What the interface asks of a property that the property system leaves to its users.
pub trait PropertyUi {
    /// The definition behind a property, a custom one's by its type.
    fn definition(&self, ptr: &PointerRna, prop: PropRef) -> Res<PropId>;
    /// `RNA_property_ui_name`.
    fn ui_name(&self, ptr: &PointerRna, prop: PropRef) -> Res<String>;
    /// `RNA_property_ui_description`.
    fn ui_description(&self, ptr: &PointerRna, prop: PropRef) -> Res<String>;
    /// `RNA_property_editable_info`: whether it can be changed, and why not.
    fn is_editable(&self, ptr: &PointerRna, prop: PropRef) -> Res<(bool, Option<&'static str>)>;
    /// `RNA_property_animateable`.
    fn is_animatable(&self, ptr: &PointerRna, prop: PropRef) -> Res<bool>;
    /// `RNA_struct_name_get_alloc`.
    fn struct_name(&self, ptr: &PointerRna) -> Res<Option<String>>;
}

/// `button_value_get`: 0 for what isn't a number.
pub fn button_value_get(rna: &Rna<'_>, link: &Link) -> Res<f64> {
    let p = rna.brna.prop(rna.definition(&link.ptr, link.prop)?);
    let (ptr, prop, i) = (&link.ptr, link.prop, link.index.max(0) as usize);
    let number = |v: bool| f64::from(u8::from(v));
    match (p.type_, p.is_array()) {
        (PROP_BOOLEAN, true) => rna.boolean_get_index(ptr, prop, i).map(number),
        (PROP_BOOLEAN, false) => rna.boolean_get(ptr, prop).map(number),
        (PROP_INT, true) => rna.int_get_index(ptr, prop, i).map(f64::from),
        (PROP_INT, false) => rna.int_get(ptr, prop).map(f64::from),
        (PROP_FLOAT, true) => rna.float_get_index(ptr, prop, i).map(f64::from),
        (PROP_FLOAT, false) => rna.float_get(ptr, prop).map(f64::from),
        (PROP_ENUM, _) => rna.enum_get(ptr, prop).map(f64::from),
        _ => Ok(0.0),
    }
}

/// `button_is_pushed_ex`; none for buttons that aren't on or off, and for tabs of data.
pub fn button_is_pushed(rna: &Rna<'_>, but: &Button, value: f64) -> Res<Option<bool>> {
    use ButtonType as B;
    let on = match but.kind {
        B::ButToggle | B::Toggle | B::IconToggle | B::Checkbox => value != f64::from(but.hardmin),
        B::IconToggleN | B::ToggleN | B::CheckboxN => value == 0.0,
        B::Row | B::ListRow | B::Tab => {
            let Some(link) = &but.link else { return Ok(None) };
            if rna.brna.prop(rna.definition(&link.ptr, link.prop)?).flag & PROP_ENUM_FLAG != 0 {
                (value as i32) & (but.hardmax as i32) != 0
            } else {
                value == f64::from(but.hardmax)
            }
        }
        _ => return Ok(None),
    };
    Ok(Some(on != but.draws(draw::CHECKBOX_INVERT)))
}

/// `button_is_bool`: it is on or off.
pub fn button_is_bool(rna: &Rna<'_>, but: &Button) -> Res<bool> {
    use ButtonType as B;
    if matches!(
        but.kind,
        B::Toggle | B::ToggleN | B::IconToggle | B::IconToggleN | B::Checkbox | B::CheckboxN | B::ButToggle | B::Tab
    ) {
        return Ok(true);
    }
    let Some(link) = &but.link else { return Ok(false) };
    let type_ = rna.brna.prop(rna.definition(&link.ptr, link.prop)?).type_;
    Ok(type_ == PROP_BOOLEAN || (type_ == PROP_ENUM && but.kind == B::Row))
}

impl PropertyUi for Rna<'_> {
    fn definition(&self, ptr: &PointerRna, prop: PropRef) -> Res<PropId> {
        match prop {
            PropRef::Rna(p) => Ok(p),
            PropRef::Id(_) => self.rna_or_id(ptr, prop).map(|r| r.prop),
        }
    }

    fn ui_name(&self, ptr: &PointerRna, prop: PropRef) -> Res<String> {
        match prop {
            PropRef::Rna(id) => {
                let p = self.brna.prop(id);
                match p.funcs.ui_name_func.get()? {
                    Some(f) if !ptr.is_null() => f(self, ptr, id, true).map(|s| s.into_owned()),
                    _ => Ok(p.name.to_string()),
                }
            }
            // A custom property's name is its key.
            PropRef::Id(at) => rna::IdProp::new(self.main()?, at).map(|p| p.name()),
        }
    }

    fn ui_description(&self, ptr: &PointerRna, prop: PropRef) -> Res<String> {
        let PropRef::Rna(id) = prop else { return Ok(String::new()) };
        let p = self.brna.prop(id);
        match p.funcs.ui_description_func.get()? {
            Some(f) if !ptr.is_null() => f(self, ptr, id, true).map(|s| s.into_owned()),
            _ => Ok(p.description.to_string()),
        }
    }

    fn is_editable(&self, ptr: &PointerRna, prop: PropRef) -> Res<(bool, Option<&'static str>)> {
        let p = self.brna.prop(self.definition(ptr, prop)?);
        let (flags, info) = match p.funcs.editable.get()? {
            Some(f) => f(self, ptr)?,
            None => (p.flag, None),
        };
        if flags & PROP_EDITABLE == 0 {
            return Ok((false, info));
        }
        if flags & PROP_REGISTER != 0 {
            let internal = "This property is for internal use only and cannot be edited";
            return Ok((false, info.or(Some(internal))));
        }
        let Some(id) = ptr.owner_id else { return Ok((true, None)) };
        // `ID_IS_EDITABLE`: not from another file. Overrides of linked data wait for library
        // overrides.
        let linked = !self.main()?.dna::<dna::ID>(id)?.lib.is_null();
        if linked && p.flag & PROP_LIB_EXCEPTION == 0 {
            return Ok((false, info.or(Some("Cannot edit this property from a linked data-block"))));
        }
        Ok((true, None))
    }

    fn is_animatable(&self, ptr: &PointerRna, prop: PropRef) -> Res<bool> {
        let Some(id) = ptr.owner_id else { return Ok(false) };
        // `id_can_have_animdata`: types without `IDTYPE_FLAGS_NO_ANIMDATA`.
        let can = !matches!(
            &id_code(self, id)?,
            b"AC" | b"BR" | b"GR" | b"IM" | b"LI" | b"PC" | b"PL" | b"SR" | b"SO" | b"TX" | b"VF" | b"WS" | b"WM"
        );
        Ok(can && self.brna.prop(self.definition(ptr, prop)?).flag & PROP_ANIMATABLE != 0)
    }

    fn struct_name(&self, ptr: &PointerRna) -> Res<Option<String>> {
        if ptr.is_null() {
            return Ok(None);
        }
        let name = ptr.type_.and_then(|t| self.brna.srna(t).nameproperty);
        name.map(|p| self.string_get(ptr, p)).transpose()
    }
}

/// `RNA_property_array_item_char`.
#[must_use]
pub fn array_letter(subtype: PropertySubType, index: usize) -> Option<char> {
    let letters = match subtype {
        PROP_QUATERNION | PROP_AXISANGLE => "WXYZ",
        PROP_TRANSLATION | PROP_DIRECTION | PROP_XYZ | PROP_XYZ_LENGTH | PROP_EULER | PROP_VELOCITY
        | PROP_ACCELERATION | PROP_COORDS | PROP_PIXEL => "XYZW",
        PROP_COLOR | PROP_COLOR_GAMMA => "RGBA",
        _ => return None,
    };
    letters.chars().nth(index)
}

/// `RNA_property_is_unlink`.
#[must_use]
pub fn can_be_cleared(p: &PropertyRna) -> bool {
    if p.type_ == PROP_STRING {
        p.flag & PROP_NEVER_UNLINK == 0
    } else {
        p.flag & (PROP_NEVER_UNLINK | PROP_NEVER_NULL) == 0
    }
}

/// `calc_float_precision`: enough places that a small value isn't shown as 0.
#[must_use]
pub fn precision_for(prec: i32, value: f64) -> i32 {
    const MAX_POW: f64 = 10_000_000.0;
    const PLACES: [f64; 7] = [1e0, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6];
    let v = value.abs();
    let mut prec = prec;
    let smallest = PLACES.get(prec.clamp(0, PRECISION_MAX) as usize).copied().unwrap_or(1e-6);
    if v < smallest && v > 1.0 / MAX_POW {
        // C's `lround`: halves away from zero.
        let mut left = (v * MAX_POW).round() as i32;
        if left != 0 {
            let (mut least, mut digits) = (-1, 0);
            let mut i = PRECISION_MAX;
            while i != 0 && left != 0 {
                if left % 10 != 0 {
                    digits |= 1 << i;
                    least = i;
                }
                left /= 10;
                i -= 1;
            }
            // Up to three digits after the first.
            digits = (digits >> (least + 1)) & 0b111;
            let mut test = least;
            while digits != 0 {
                test += 1;
                digits >>= 1;
            }
            prec = prec.max(test);
        }
    }
    prec.clamp(0, PRECISION_MAX)
}

/// `soft_range_round_up`: to 1, 2, 5, 10, 20, 50 and so on.
fn round_up(value: f64, max: f64) -> f64 {
    let top = if value == 0.0 { 0.0 } else { 10f64.powf((value.ln() / std::f64::consts::LN_10).ceil()) };
    [0.2, 0.5].iter().map(|s| top * s).find(|v| *v >= max && *v >= value).unwrap_or(top)
}

fn round_down(value: f64, max: f64) -> f64 {
    let top = if value == 0.0 { 0.0 } else { 10f64.powf((value.ln() / std::f64::consts::LN_10).floor()) };
    [5.0, 2.0].iter().map(|s| top * s).find(|v| *v <= max && *v <= value).unwrap_or(top)
}

/// The least and the greatest of some values, or `one` twice without any.
fn ends(values: Option<Vec<f64>>, one: f64) -> (f64, f64) {
    let v = values.unwrap_or_default();
    let least = v.iter().copied().reduce(f64::min);
    let most = v.iter().copied().reduce(f64::max);
    (least.unwrap_or(one), most.unwrap_or(one))
}

/// How a button for a property is wanted; what isn't given comes from the property.
#[derive(Clone, Copy, Debug)]
pub struct Want<'s> {
    pub text: Option<&'s str>,
    pub icon: Icon,
    pub at: [i32; 2],
    pub size: [i32; 2],
    pub kind: Option<ButtonType>,
}

impl Items<'_, '_> {
    /// `def_but_rna`: a button of a kind for a property. `value` is the item a row button stands
    /// for.
    pub fn define_property(
        &mut self,
        kind: ButtonType,
        text: Option<&str>,
        icon: Icon,
        place: rctf,
        link: Link,
        value: i32,
    ) -> Option<usize> {
        use ButtonType as B;
        let brna = self.rna.brna;
        let (ptr, prop) = (&link.ptr, link.prop);
        let id = self.ok(self.rna.definition(ptr, prop))?;
        let p = brna.prop(id);
        let mut own_icon = p.icon;
        let mut name = text.map(str::to_owned);
        if p.type_ == PROP_ENUM && matches!(kind, B::Menu | B::Row | B::ListRow) {
            let items = self.ok(self.rna.enum_items(ptr, id)).unwrap_or_default();
            let shown = if kind == B::Menu { self.ok(self.rna.enum_get(ptr, prop)).unwrap_or(0) } else { value };
            let found = rna::enum_from_value(&items, shown).and_then(|i| items.get(i));
            own_icon = found.map_or(0, |i| i.icon);
            name = name.or_else(|| found.map(|i| i.name.as_deref().unwrap_or_default().to_owned()));
            if name.is_none() && kind == B::Menu {
                name = Some(String::new());
            }
        }
        let name = name.or_else(|| self.ok(self.rna.ui_name(ptr, prop))).unwrap_or_default();

        let (mut min, mut max) = (0.0, value as f32);
        let mut slider = None;
        match &p.kind {
            PropertyKind::Int(k) => {
                if let Some(r) = self.ok(self.rna.int_range(ptr, id)) {
                    (min, max) = (r.min as f32, r.max as f32);
                }
                slider = Some((k.step as f32, 0.0, k.ui_scale_type));
            }
            PropertyKind::Float(k) => {
                if let Some(r) = self.ok(self.rna.float_range(ptr, id)) {
                    (min, max) = (r.min, r.max);
                }
                slider = Some((k.step, k.precision as f32, k.ui_scale_type));
            }
            PropertyKind::String(k) => max = k.maxlength as f32,
            _ => {}
        }
        let tip = if p.type_ == PROP_ENUM { None } else { self.ok(self.rna.ui_description(ptr, prop)) };
        let (editable, why) = self.ok(self.rna.is_editable(ptr, prop)).unwrap_or((true, None));
        let undo = undoes(kind) && self.makes_undo(ptr, p);
        let is_array = p.is_array();

        let index = self.add(kind, &name, Icon::NONE, place);
        let pulldown = self.b.block.emboss == Emboss::Pulldown;
        if kind == B::Menu && pulldown {
            self.b.block.contains_submenu = true;
        }
        let but = self.b.block.buttons.get_mut(index)?;
        (but.hardmin, but.hardmax) = (min, max);
        (but.softmin, but.softmax) = (min, max);
        but.tip = tip.filter(|t| !t.is_empty());
        if let Some((step_size, precision, scale)) = slider
            && matches!(kind, B::Num | B::NumSlider)
        {
            but.extra = Extra::Slider { step_size, precision, scale: scale_of(scale) };
        }
        let icon = if icon == Icon::NONE { Icon(own_icon as u16) } else { icon };
        if icon != Icon::NONE {
            but.set_icon(icon);
        }
        if kind == B::Menu {
            but.menu = MenuOf::Property;
            if pulldown {
                but.flag |= flag::ICON_SUBMENU;
            }
        }
        if undo {
            but.flag |= flag::UNDO;
        }
        if !editable {
            but.flag |= flag::DISABLED;
            but.disabled_info = why.map(str::to_owned);
        }
        if matches!(kind, B::IconToggle | B::IconToggleN) && p.flag & PROP_ICONS_REVERSE != 0 {
            but.drawflag |= draw::ICON_REVERSE;
        }
        let index_in = if is_array { link.index } else { 0 };
        but.link = Some(Box::new(Link { index: index_in, ..link }));
        // The step follows the unit it is shown in.
        if p.type_ == PROP_FLOAT
            && let Some(unit) = self.unit_of(index)
            && let Some(but) = self.b.block.buttons.get_mut(index)
            && let Extra::Slider { step_size, .. } = &mut but.extra
        {
            *step_size = step_in_unit(&self.unit, unit, *step_size);
        }
        self.update(index);
        Some(index)
    }

    /// `uiDefAutoButR`: the button a property has by its type.
    pub fn auto_button(&mut self, link: Link, want: Want<'_>) -> Option<usize> {
        use ButtonType as B;
        let id = self.ok(self.rna.definition(&link.ptr, link.prop))?;
        let brna = self.rna.brna;
        let p = brna.prop(id);
        let whole = p.is_array() && link.index == WHOLE;
        let place = rect_at(want.at, want.size);
        let mut icon = want.icon;
        // An icon with an empty text stands alone, at the middle.
        let alone = icon != Icon::NONE && want.text == Some("");
        let index = match p.type_ {
            PROP_BOOLEAN => {
                if whole {
                    return None;
                }
                let kind = if icon == Icon::NONE { B::Checkbox } else { B::IconToggle };
                self.define_property(kind, want.text, icon, place, link, 0)?
            }
            PROP_INT | PROP_FLOAT => {
                icon = Icon::NONE;
                let kind = match p.subtype {
                    PROP_COLOR | PROP_COLOR_GAMMA if whole => B::Color,
                    _ if whole => return None,
                    PROP_PERCENTAGE | PROP_FACTOR => B::NumSlider,
                    _ => want.kind.unwrap_or(B::Num),
                };
                self.define_property(kind, want.text, icon, place, link, 0)?
            }
            PROP_ENUM => {
                let text = if icon == Icon::NONE || alone { want.text } else { None };
                self.define_property(want.kind.unwrap_or(B::Menu), text, icon, place, link, 0)?
            }
            PROP_STRING => {
                let searches = matches!(&p.kind, PropertyKind::String(k) if k.search_flag != 0);
                let kind = if searches { B::SearchMenu } else { want.kind.unwrap_or(B::Text) };
                let i = self.define_property(kind, want.text, icon, place, link, 0)?;
                let but = self.b.block.buttons.get_mut(i)?;
                if searches {
                    but.make_search(can_be_cleared(p), true);
                }
                if p.flag & PROP_TEXTEDIT_UPDATE != 0 {
                    but.flag |= flag::TEXTEDIT_UPDATE | flag::VALUE_CLEAR;
                }
                i
            }
            PROP_POINTER => {
                if icon == Icon::NONE {
                    let to = self.ok(self.rna.pointer_get(&link.ptr, link.prop)).and_then(|p| p.type_);
                    let of = to.or_else(|| self.ok(self.rna.property_pointer_type(&link.ptr, id)).flatten());
                    icon = of.map_or(Icon::NONE, |t| Icon(brna.srna(t).icon as u16));
                }
                if icon == Icon::DOT {
                    icon = Icon::NONE;
                }
                // `search_id_collection`: all data of a type that can stand alone.
                let to = self.ok(self.rna.property_pointer_type(&link.ptr, id)).flatten();
                let found = to.is_some_and(|t| {
                    brna.struct_is_id(t)
                        && brna.srna(t).base.is_none_or(|b| !brna.struct_is_id(b) || &*brna.srna(b).identifier == "ID")
                });
                let i = self.define_property(B::SearchMenu, want.text, icon, place, link, 0)?;
                let but = self.b.block.buttons.get_mut(i)?;
                but.make_search(can_be_cleared(p), found);
                but.drawflag |= draw::ICON_LEFT;
                return Some(i);
            }
            PROP_COLLECTION => {
                let n = self.ok(self.rna.collection_length(&link.ptr, link.prop)).unwrap_or(0);
                let i = self.add(B::Label, &format!("{n} items"), Icon::NONE, place);
                self.b.block.buttons.get_mut(i)?.flag |= flag::DISABLED;
                i
            }
        };
        if icon != Icon::NONE && !alone {
            self.b.block.buttons.get_mut(index)?.drawflag |= draw::ICON_LEFT;
        }
        Some(index)
    }

    /// `but_is_rna_undo`.
    fn makes_undo(&self, ptr: &PointerRna, p: &PropertyRna) -> bool {
        let (Some(id), Some(t)) = (ptr.owner_id, ptr.type_) else { return false };
        // `ID_CHECK_UNDO`.
        let undone = |c: [u8; 2]| !matches!(&c, b"SR" | b"WM" | b"WS" | b"BR");
        self.ok(id_code(self.rna, id)).is_some_and(undone)
            && (self.rna.brna.srna(t).flag & STRUCT_UNDO != 0 || p.flag & PROP_FORCE_UNDO != 0)
    }

    /// The definition of a button's property.
    pub(super) fn property_of(&self, but: &Button) -> Option<&PropertyRna> {
        let link = but.link.as_ref()?;
        self.ok(self.rna.definition(&link.ptr, link.prop)).map(|id| self.rna.brna.prop(id))
    }

    fn subtype(&self, but: &Button) -> PropertySubType {
        self.property_of(but).map_or(PROP_NONE, |p| p.subtype)
    }

    /// `button_unit_type_get`.
    fn unit_type(&self, but: &Button) -> i32 {
        if but.unit_type != 0 { but.unit_type } else { rna_subtype_unit(self.subtype(but)) }
    }

    /// `button_is_unit`: the kind of unit a button's value is shown in.
    fn unit_of(&self, index: usize) -> Option<i32> {
        let unit = self.unit_type(self.b.block.buttons.get(index)?);
        let shows = match unit {
            PROP_UNIT_NONE | PROP_UNIT_TIME => false,
            PROP_UNIT_ROTATION => !self.in_radians(unit),
            PROP_UNIT_TIME_ABSOLUTE => true,
            _ => i32::from(self.unit.system) != units::system::NONE,
        };
        shows.then_some(unit >> 16)
    }

    /// `but_is_unit_radians_ex`.
    fn in_radians(&self, unit: i32) -> bool {
        const ROT_RADIANS: u8 = 2;
        self.unit.system_rotation == ROT_RADIANS && unit == PROP_UNIT_ROTATION
    }

    /// `button_value_get`.
    #[must_use]
    pub fn value(&self, link: &Link) -> f64 {
        self.ok(button_value_get(self.rna, link)).unwrap_or(0.0)
    }

    /// `button_range_set_soft`.
    fn soft_range(&self, but: &Button, value: f64) -> Option<(f32, f32)> {
        let link = but.link.as_ref()?;
        let (ptr, prop) = (&link.ptr, link.prop);
        let id = self.ok(self.rna.definition(ptr, prop))?;
        let p = self.rna.brna.prop(id);
        let (mut low, mut high, all);
        match p.type_ {
            PROP_INT => {
                let r = self.ok(self.rna.int_range(ptr, id))?;
                (low, high) = (f64::from(r.softmin), f64::from(r.softmax));
                let v = if p.is_array() { self.ok(self.rna.int_get_array(ptr, prop)) } else { None };
                all = v.map(|v| v.into_iter().map(f64::from).collect());
            }
            PROP_FLOAT => {
                let r = self.ok(self.rna.float_range(ptr, id))?;
                low = if r.softmin == -f32::MAX { -1e4 } else { f64::from(r.softmin) };
                high = if r.softmax == f32::MAX { 1e4 } else { f64::from(r.softmax) };
                let shared = p.is_array() && !(p.subtype == PROP_COLOR && link.index == 3);
                let v = if shared { self.ok(self.rna.float_get_array(ptr, prop)) } else { None };
                all = v.map(|v| v.into_iter().map(f64::from).collect());
            }
            _ => return None,
        }
        let (least, most) = ends(all, value);
        if least + 1e-10 < low {
            low = if least < 0.0 { -round_up(-least, -low) } else { round_down(least, low) };
            low = low.max(f64::from(but.hardmin));
        }
        if most - 1e-10 > high {
            high = if most < 0.0 { -round_down(-most, -high) } else { round_up(most, high) };
            high = high.min(f64::from(but.hardmax));
        }
        Some((low as f32, high as f32))
    }

    /// `but_calc_float_precision`.
    fn places(&self, but: &Button, value: f64) -> i32 {
        let (step, precision) = match but.extra {
            Extra::Slider { step_size, precision, .. } => (step_size, precision),
            _ => (1.0, 1.0),
        };
        let unit = self.unit_type(but);
        // `but_hide_fraction`.
        let step = step * STEP_SCALE;
        if value.floor() == value && step.floor() == step && matches!(unit, PROP_UNIT_NONE | PROP_UNIT_TIME) {
            return 0;
        }
        let prec = precision as i32;
        let prec = if self.in_radians(unit) && prec < 5 {
            5
        } else if prec == -1 {
            if but.hardmax < 10.001 { 3 } else { 2 }
        } else {
            prec.clamp(0, PRECISION_MAX)
        };
        precision_for(prec, value)
    }

    /// `but_build_drawstr_float`.
    fn float_text(&self, index: usize, but: &Button, value: f64) -> String {
        // Makes 0 of -0.
        let value = value + 0.0;
        if value >= SHOWN_MAX {
            return "inf".to_owned();
        }
        if value <= -SHOWN_MAX {
            return "-inf".to_owned();
        }
        let places = |v: f64| self.places(but, v).max(0) as usize;
        match self.subtype(but) {
            PROP_PERCENTAGE => format!("{value:.*}%", places(value)),
            PROP_PIXEL | PROP_PIXEL_DIAMETER => format!("{value:.*} px", places(value)),
            PROP_FACTOR => {
                let prec = places(value);
                // `USER_FACTOR_AS_FACTOR` is 0.
                if self.b.ui.user.factor_display_type == 0 {
                    format!("{value:.prec$}")
                } else {
                    format!("{:.*}", prec.saturating_sub(2), value * 100.0)
                }
            }
            _ => match self.unit_of(index) {
                Some(unit) => {
                    let precision = match but.extra {
                        Extra::Slider { precision, .. } => precision as i32,
                        _ => 1,
                    };
                    let prec = if precision == -1 { 2 } else { precision.min(PRECISION_MAX) };
                    units::text(units::scaled(&self.unit, unit, value), prec, unit, &self.unit, true)
                }
                None => format!("{value:.*}", places(value)),
            },
        }
    }

    /// `button_string_get_ex` for texts, choices and data.
    fn string_text(&self, link: &Link) -> Option<String> {
        let (ptr, prop) = (&link.ptr, link.prop);
        let id = self.ok(self.rna.definition(ptr, prop))?;
        match self.rna.brna.prop(id).type_ {
            PROP_STRING => self.ok(self.rna.string_get(ptr, prop)),
            PROP_ENUM => {
                let v = self.ok(self.rna.enum_get(ptr, prop))?;
                let items = self.ok(self.rna.enum_items(ptr, id))?;
                let item = rna::enum_from_value(&items, v).and_then(|i| items.get(i))?;
                item.name.as_deref().map(str::to_owned)
            }
            PROP_POINTER => {
                let to = self.ok(self.rna.pointer_get(ptr, prop))?;
                self.ok(self.rna.struct_name(&to)).flatten()
            }
            _ => None,
        }
    }

    /// `but_update_ex`: the state and the text a button shows now.
    pub fn update(&mut self, index: usize) {
        use ButtonType as B;
        let Some(but) = self.b.block.buttons.get(index) else { return };
        let value = but.link.as_ref().map_or(but.value, |l| self.value(l));
        let pushed = self.ok(button_is_pushed(self.rna, but, value)).flatten();
        let range = self.soft_range(but, value);
        let own = || but.link.as_ref().and_then(|l| self.string_text(l)).unwrap_or_default();
        let text = match but.kind {
            B::Num | B::NumSlider if self.property_of(but).is_some_and(|p| p.type_ == PROP_FLOAT) => {
                self.float_text(index, but, value)
            }
            B::Num | B::NumSlider => {
                let unit = match self.subtype(but) {
                    PROP_PERCENTAGE => "%",
                    PROP_PIXEL | PROP_PIXEL_DIAMETER => " px",
                    _ => "",
                };
                format!("{}{unit}", value as i32)
            }
            B::Text | B::SearchMenu | B::TextBox => own(),
            _ => String::new(),
        };
        let text = format!("{}{text}", but.str);
        let color = if but.kind == B::Color { but.link.as_ref().and_then(|l| self.color_of(l)) } else { None };
        let consecutive = self.property_of(but).is_none_or(|p| p.flag & PROP_ICONS_CONSECUTIVE != 0);

        let Some(but) = self.b.block.buttons.get_mut(index) else { return };
        but.value = value;
        match pushed {
            Some(true) => but.flag |= flag::SELECT,
            Some(false) => but.flag &= !flag::SELECT,
            None => {}
        }
        if let Some((low, high)) = range {
            (but.softmin, but.softmax) = (low, high);
        }
        if matches!(but.kind, B::IconToggle | B::IconToggleN) && consecutive {
            but.iconadd = i16::from(but.has(flag::SELECT));
        }
        if let Some(rgba) = color {
            but.extra = Extra::Color { rgba };
        }
        but.drawstr = text;
    }

    /// `button_v4_get`, in display values: colours of the scene are linear.
    fn color_of(&self, link: &Link) -> Option<[f32; 4]> {
        let id = self.ok(self.rna.definition(&link.ptr, link.prop))?;
        let gamma = self.rna.brna.prop(id).subtype == PROP_COLOR_GAMMA;
        let v = self.ok(self.rna.float_get_array(&link.ptr, link.prop))?;
        let mut rgba = [0.0, 0.0, 0.0, 1.0];
        for (d, s) in rgba.iter_mut().zip(v) {
            *d = s;
        }
        let [r, g, b, a] = rgba;
        if !gamma {
            // The standard view; others wait for the colour management.
            let [r, g, b] = blenlib::math_color::linearrgb_to_srgb_v3([r, g, b]);
            return Some([r, g, b, a]);
        }
        Some(rgba)
    }
}

/// Which kinds make an undo step (the list in `def_but`).
fn undoes(kind: ButtonType) -> bool {
    use ButtonType as B;
    !matches!(
        kind,
        B::Block
            | B::But
            | B::Decorator
            | B::Label
            | B::Pulldown
            | B::Roundbox
            | B::ListBox
            | B::ButMenu
            | B::Scroll
            | B::Grip
            | B::Sepr
            | B::SeprLine
            | B::SeprSpacer
    )
}

fn scale_of(s: PropertyScaleType) -> Scale {
    match s {
        PropertyScaleType::Linear => Scale::Linear,
        PropertyScaleType::Log => Scale::Logarithmic,
        PropertyScaleType::Cubic => Scale::Cubic,
    }
}

/// `get_but_step_unit`.
fn step_in_unit(unit: &dna::UnitSettings, kind: i32, default: f32) -> f32 {
    let system = i32::from(unit.system);
    let original = f64::from(default) * f64::from(STEP_SCALE);
    let scaled = |v: f64| units::scaled(unit, kind, v);
    let Some(step) = units::closest_scalar(scaled(original * 10.0), system, kind) else { return default };
    let one = scaled(1.0);
    let mut result = step / one / f64::from(STEP_SCALE);
    if Some(step) == units::closest_scalar(one, system, kind) {
        result *= original;
    }
    result as f32
}

pub(crate) fn rect_at(at: [i32; 2], size: [i32; 2]) -> rctf {
    rctf { xmin: at[0] as f32, xmax: (at[0] + size[0]) as f32, ymin: at[1] as f32, ymax: (at[1] + size[1]) as f32 }
}
