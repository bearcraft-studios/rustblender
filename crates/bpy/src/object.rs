// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Blender's data as scripts see it: structs with their properties as attributes, collections,
//! arrays, functions.
//!
//! Ported in behaviour from python/intern/bpy_rna.cc, bpy_rna_array.cc and bpy_prop_array
//! (v5.3.1).

use crate::session::Session;
use editors::interface::property::PropertyUi;
use python::{Class, Interp, Key, Kwargs, Object, PyError, Res, Value, object};
use rna::{
    Data, EnumPropertyItem, FuncId, PARM_OUTPUT, PARM_REQUIRED, PARM_RNAPTR, PROP_BYTESTRING, PROP_ENUM_FLAG,
    ParameterList, PointerRna, PropId, PropRef, PropertyKind, Rna, RnaError, StructId,
};
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

/// The text of scripts' names.
type Text = Rc<str>;

/// `BPy_StructRNA`.
pub struct Struct {
    pub s: Rc<Session>,
    pub ptr: PointerRna,
}

/// `BPy_PropertyCollectionRNA`.
pub struct Collection {
    s: Rc<Session>,
    ptr: PointerRna,
    prop: PropRef,
    id: PropId,
}

/// `BPy_PropertyArrayRNA`, and the vectors and colours of `mathutils`.
pub struct Array {
    /// Where it comes from, if it can be written back.
    from: Option<(Rc<Session>, PointerRna, PropRef)>,
    values: RefCell<Vec<Value>>,
}

/// `BPy_FunctionRNA`.
struct Function {
    s: Rc<Session>,
    ptr: PointerRna,
    func: FuncId,
}

/// An error of the property system as an exception.
pub fn failed(py: &Interp, what: &str, e: &RnaError) -> Box<PyError> {
    let kind = match e {
        RnaError::NotPorted(_) | RnaError::NotInDna(_) => "NotImplementedError",
        RnaError::WrongType => "TypeError",
        RnaError::NoData => "ReferenceError",
        RnaError::ReadOnly => "AttributeError",
    };
    py.exception(kind, format!("{what}: {e}"))
}

/// A pointer as a value: `None` when it points at nothing.
pub fn pointer(s: &Rc<Session>, ptr: PointerRna) -> Value {
    if ptr.is_null() || ptr.type_.is_none() { Value::None } else { object(Struct { s: s.clone(), ptr }) }
}

/// The pointer in a value.
pub fn pointer_of(v: &Value) -> Option<&PointerRna> {
    v.downcast::<Struct>().map(|s| &s.ptr)
}

/// `RNA_property_collection_type_get`: a collection as data of its own type.
pub fn collection_pointer(v: &Value) -> Option<PointerRna> {
    let c = v.downcast::<Collection>()?;
    Some(PointerRna { type_: Some(c.s.brna.prop(c.id).srna?), ..c.ptr.clone() })
}

impl Array {
    pub fn new(values: Vec<Value>) -> Array {
        Array { from: None, values: RefCell::new(values) }
    }
}

/// An enum's value: its identifier, or a set of them.
fn enum_value(items: &[EnumPropertyItem], value: i32, several: bool) -> Value {
    if several {
        return Value::set_of(rna::enum_bitflag_identifiers(items, value));
    }
    let i = rna::enum_from_value(items, value).and_then(|i| items.get(i));
    Value::str(i.map_or("", |i| &*i.identifier))
}

/// The number of an enum's word or words.
pub fn enum_number(py: &mut Interp, items: &[EnumPropertyItem], value: &Value) -> Res<i32> {
    let one = |py: &Interp, word: &str| match rna::enum_from_identifier(items, word).and_then(|i| items.get(i)) {
        Some(i) => Ok(i.value),
        None => {
            let all: Vec<_> = items.iter().map(|i| &*i.identifier).filter(|i| !i.is_empty()).collect();
            py.error("TypeError", format!("enum \"{word}\" not found in ('{}')", all.join("', '")))
        }
    };
    if let Some(word) = value.as_str() {
        return one(py, word);
    }
    let mut bits = 0;
    for w in py.iterate(value)? {
        bits |= one(py, w.as_str().unwrap_or_default())?;
    }
    Ok(bits)
}

/// `pyrna_prop_to_py`: a property's value. Arrays and collections stay tied to the data.
pub fn get_property(py: &Interp, s: &Rc<Session>, ptr: &PointerRna, prop: PropRef) -> Res<Value> {
    let read = |r: &Rna<'_>| -> rna::Res<Value> {
        let id = r.definition(ptr, prop)?;
        let p = r.brna.prop(id);
        let text = |b: Vec<u8>| {
            if p.subtype == PROP_BYTESTRING { Value::Bytes(b.into()) } else { Value::str(&String::from_utf8_lossy(&b)) }
        };
        let array =
            |v: Vec<Value>| object(Array { from: Some((s.clone(), ptr.clone(), prop)), values: RefCell::new(v) });
        // A custom array has the definition of one element.
        let whole = p.is_array() || matches!(prop, PropRef::Id(_)) && r.rna_or_id(ptr, prop)?.array_len.is_some();
        Ok(match &p.kind {
            PropertyKind::Bool(_) if whole => {
                array(r.boolean_get_array(ptr, prop)?.into_iter().map(Value::Bool).collect())
            }
            PropertyKind::Bool(_) => Value::Bool(r.boolean_get(ptr, prop)?),
            PropertyKind::Int(_) if whole => {
                array(r.int_get_array(ptr, prop)?.into_iter().map(|v| Value::Int(v.into())).collect())
            }
            PropertyKind::Int(_) => Value::Int(r.int_get(ptr, prop)?.into()),
            PropertyKind::Float(_) if whole => {
                array(r.float_get_array(ptr, prop)?.into_iter().map(|v| Value::Float(v.into())).collect())
            }
            PropertyKind::Float(_) => Value::Float(r.float_get(ptr, prop)?.into()),
            PropertyKind::String(_) => text(r.string_get_bytes(ptr, prop)?),
            PropertyKind::Enum(_) => {
                let v = r.enum_get(ptr, prop)?;
                enum_value(&r.enum_items(ptr, id)?, v, p.flag & PROP_ENUM_FLAG != 0)
            }
            PropertyKind::Pointer(_) => pointer(s, r.pointer_get(ptr, prop)?),
            PropertyKind::Collection(_) => object(Collection { s: s.clone(), ptr: ptr.clone(), prop, id }),
        })
    };
    s.read(read).map_err(|e| {
        let name = s.read(|r| r.definition(ptr, prop).map(|id| r.brna.prop(id).identifier.to_string()));
        failed(py, &format!("{}.{}", s.type_name(ptr), name.unwrap_or_default()), &e)
    })
}

/// Stops a script that writes what can't be changed, as the original's assignments do. What Blender has a
/// function for that isn't here yet can be written.
fn check_editable(py: &mut Interp, s: &Session, ptr: &PointerRna, prop: PropRef, of: &str) -> Res<()> {
    match s.read(|r| r.property_editable_flag(ptr, prop)) {
        Ok(true) => Ok(()),
        Ok(false) => {
            let name = s.read(|r| r.definition(ptr, prop).map(|id| r.brna.prop(id).identifier.to_string()));
            let (name, t) = (name.unwrap_or_default(), s.type_name(ptr));
            py.error("AttributeError", format!("{of}: attribute \"{name}\" from \"{t}\" is read-only"))
        }
        Err(e) => {
            s.problem(e.to_string());
            Ok(())
        }
    }
}

/// `pyrna_py_to_prop`: writes a value, and asks for what has to happen after it.
pub fn set_property(py: &mut Interp, s: &Rc<Session>, ptr: &PointerRna, prop: PropRef, value: &Value) -> Res<()> {
    enum New {
        Bool(bool),
        Bools(Vec<bool>),
        Int(i32),
        Ints(Vec<i32>),
        Float(f32),
        Floats(Vec<f32>),
        Text(Vec<u8>),
        Enum(i32),
        Pointer(PointerRna),
    }
    let id = s.read(|r| r.definition(ptr, prop)).map_err(|e| failed(py, "property", &e))?;
    let p = s.brna.prop(id);
    let what = format!("{}.{}", s.type_name(ptr), p.identifier);
    let wrong = |py: &Interp| {
        py.exception("TypeError", format!("bpy_struct: item.attr = val: {what} can't take a '{}'", value.type_name()))
    };
    let whole = p.is_array();
    let many = if whole { py.iterate(value)? } else { Vec::new() };
    let new = match &p.kind {
        PropertyKind::Bool(_) if whole => New::Bools(many.iter().map(|v| v.as_int().unwrap_or(0) != 0).collect()),
        PropertyKind::Bool(_) => New::Bool(value.as_int().ok_or_else(|| wrong(py))? != 0),
        PropertyKind::Int(_) if whole => New::Ints(many.iter().map(|v| v.as_int().unwrap_or(0) as i32).collect()),
        PropertyKind::Int(_) => {
            let v = value.as_int().ok_or_else(|| wrong(py))?;
            New::Int(v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
        }
        PropertyKind::Float(_) if whole => {
            New::Floats(many.iter().map(|v| v.as_float().unwrap_or(0.0) as f32).collect())
        }
        PropertyKind::Float(_) => New::Float(value.as_float().ok_or_else(|| wrong(py))? as f32),
        PropertyKind::String(_) => match value {
            Value::Bytes(b) => New::Text(b.to_vec()),
            v => New::Text(v.as_str().ok_or_else(|| wrong(py))?.as_bytes().to_vec()),
        },
        PropertyKind::Enum(_) => {
            let items = s.read(|r| r.enum_items(ptr, id).map(|i| i.into_owned()));
            New::Enum(enum_number(py, &items.map_err(|e| failed(py, &what, &e))?, value)?)
        }
        PropertyKind::Pointer(_) => match value {
            Value::None => New::Pointer(PointerRna::default()),
            v => New::Pointer(pointer_of(v).ok_or_else(|| wrong(py))?.clone()),
        },
        PropertyKind::Collection(_) => return Err(wrong(py)),
    };
    let mut update = Ok(());
    let done = s.write(|r| {
        match new {
            New::Bool(v) => r.boolean_set(ptr, prop, v),
            New::Bools(v) => r.boolean_set_array(ptr, prop, &v),
            New::Int(v) => r.int_set(ptr, prop, v),
            New::Ints(v) => r.int_set_array(ptr, prop, &v),
            New::Float(v) => r.float_set(ptr, prop, v),
            New::Floats(v) => r.float_set_array(ptr, prop, &v),
            New::Text(v) => r.string_set(ptr, prop, &v),
            New::Enum(v) => r.enum_set(ptr, prop, v),
            New::Pointer(v) => r.pointer_set(ptr, prop, &v),
        }?;
        if r.property_update_check(ptr, prop)? {
            update = r.property_update(ptr, prop);
        }
        Ok(())
    });
    // The value is set, and Blender's updates raise nothing: the script goes on.
    if let (Ok(()), Err(e)) = (&done, update) {
        s.problem(format!("{what} was changed, but not all that follows from it is done: {e}"));
    }
    done.map_err(|e| failed(py, &what, &e))
}

/// `BPy_PropertyRNA`: a property of some data, not its value.
pub struct Property {
    s: Rc<Session>,
    pub ptr: PointerRna,
    pub prop: PropRef,
}

impl Object for Property {
    fn type_name(&self) -> Text {
        "bpy_prop".into()
    }

    fn get(&self, py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        if &**name == "data" {
            return Ok(Some(pointer(&self.s, self.ptr.clone())));
        }
        let _ = py;
        Ok(None)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Array {
    /// Which number a letter means (`BaseMathObject`'s `x` and so on); a quaternion's first is `w`.
    fn component(&self, name: &str) -> Option<usize> {
        let quaternion = self.from.as_ref().is_some_and(|(s, ptr, prop)| {
            let id = s.read(|r| r.definition(ptr, *prop));
            id.is_ok_and(|id| s.brna.prop(id).subtype == rna::PROP_QUATERNION)
        });
        let at = ["x", "y", "z", "w"].iter().position(|n| *n == name);
        match at {
            Some(at) if quaternion => Some((at + 1) % 4),
            _ => at.or_else(|| ["r", "g", "b", "a"].iter().position(|n| *n == name)),
        }
    }

    /// The property it is the value of (`BaseMathObject::cb_user`).
    pub fn owner(&self) -> Option<(&PointerRna, PropRef)> {
        self.from.as_ref().map(|(_, ptr, prop)| (ptr, *prop))
    }
}

impl Struct {
    fn type_(&self) -> StructId {
        self.ptr.type_.unwrap_or(StructId(u32::MAX))
    }

    /// `pyrna_struct_path_resolve`.
    pub fn resolve(&self, py: &mut Interp, path: &str) -> Res<Value> {
        match self.s.read(|r| r.path_resolve(&self.ptr, path)) {
            Ok(Some(found)) => match found.prop {
                Some(prop) => {
                    let all = get_property(py, &self.s, &found.ptr, prop)?;
                    found.index.map_or(Ok(all.clone()), |i| py.item(&all, &Value::Int(i as i64)))
                }
                None => Ok(pointer(&self.s, found.ptr)),
            },
            Ok(None) => py.error("ValueError", format!("path_resolve(\"{path}\") could not be resolved")),
            Err(e) => Err(failed(py, path, &e)),
        }
    }

    /// `path_resolve(path, False)`.
    pub fn resolve_property(&self, py: &mut Interp, path: &str) -> Res<Value> {
        match self.s.read(|r| r.path_resolve(&self.ptr, path)) {
            Ok(Some(found)) => match (found.prop, found.index) {
                (Some(prop), None) => Ok(object(Property { s: self.s.clone(), ptr: found.ptr, prop })),
                _ => self.resolve(py, path),
            },
            _ => self.resolve(py, path),
        }
    }

    /// What every struct has (`pyrna_struct_methods`).
    fn builtin(&self, py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        let (s, ptr) = (self.s.clone(), self.ptr.clone());
        let find = move |py: &Interp, args: &[Value]| -> Res<(Rc<Session>, PointerRna, PropRef, String)> {
            let name = args.first().and_then(Value::as_str).unwrap_or_default().to_owned();
            match s.read(|r| r.struct_find_property(&ptr, &name)) {
                Ok(Some(p)) => Ok((s.clone(), ptr.clone(), p, name)),
                _ => py.error("TypeError", format!("{}.property '{name}' not found", s.type_name(&ptr))),
            }
        };
        let (s, ptr) = (self.s.clone(), self.ptr.clone());
        Ok(Some(match &**name {
            "bl_rna" | "rna_type" => return Ok(Some(self.s.definition(self.type_()))),
            "id_data" => {
                let id = ptr.owner_id.map(|id| s.read(|r| r.id_pointer_create(id)));
                return match id.transpose() {
                    Ok(id) => Ok(Some(id.map_or(Value::None, |p| pointer(&s, p)))),
                    Err(e) => Err(failed(py, "id_data", &e)),
                };
            }
            "as_pointer" => Value::native(name, move |_, _, _| {
                Ok(Value::Int(if let Data::Dna(d) = ptr.data { d.addr.0 as i64 } else { 0 }))
            }),
            "is_property_set" => Value::native(name, move |py, args, _| {
                let (s, ptr, prop, name) = find(py, args)?;
                let set = s.read(|r| r.rna_or_id(&ptr, prop).map(|p| p.is_set));
                set.map(Value::Bool).map_err(|e| failed(py, &name, &e))
            }),
            "is_property_readonly" => Value::native(name, move |py, args, _| {
                let (s, ptr, prop, name) = find(py, args)?;
                let can = s.read(|r| r.is_editable(&ptr, prop));
                can.map(|c| Value::Bool(!c.0)).map_err(|e| failed(py, &name, &e))
            }),
            "is_property_hidden" => Value::native(name, move |py, args, _| {
                let (s, ptr, prop, name) = find(py, args)?;
                let id = s.read(|r| r.definition(&ptr, prop)).map_err(|e| failed(py, &name, &e))?;
                Ok(Value::Bool(s.brna.prop(id).flag & rna::PROP_HIDDEN != 0))
            }),
            "path_from_id" => Value::native(name, move |py, args, _| {
                let path = if args.first().is_some_and(|a| a.as_str().is_some()) {
                    let (s, ptr, prop, _) = find(py, args)?;
                    s.read(|r| r.path_from_id_to_property(&ptr, prop, None))
                } else {
                    s.read(|r| r.path_from_id_to_struct(&ptr))
                };
                match path {
                    Ok(Some(p)) => Ok(Value::str(&p)),
                    Ok(None) => py.error("ValueError", "path_from_id() does not support path creation for this type"),
                    Err(e) => Err(failed(py, "path_from_id", &e)),
                }
            }),
            // Custom properties.
            "get" => Value::native(name, move |py, args, _| {
                let other = args.get(1).cloned().unwrap_or(Value::None);
                let key = args.first().and_then(Value::as_str).unwrap_or_default();
                match s.read(|r| r.struct_find_property(&ptr, &format!("[\"{key}\"]"))) {
                    Ok(Some(p)) => get_property(py, &s, &ptr, p),
                    _ => Ok(other),
                }
            }),
            "keys" | "items" | "values" => {
                let what = name.clone();
                Value::native(name, move |py, _, _| {
                    let names = s.custom_names(&ptr);
                    let mut out = Vec::new();
                    for n in names {
                        let value = if &*what == "keys" {
                            Value::None
                        } else {
                            let p = s.read(|r| r.struct_find_property(&ptr, &format!("[\"{n}\"]")));
                            match p {
                                Ok(Some(p)) => get_property(py, &s, &ptr, p)?,
                                _ => Value::None,
                            }
                        };
                        out.push(match &*what {
                            "keys" => Value::str(&n),
                            "items" => Value::tuple(vec![Value::str(&n), value]),
                            _ => value,
                        });
                    }
                    Ok(Value::list(out))
                })
            }
            "__class__" => return Ok(Some(Value::Class(self.s.class_of(self.type_())))),
            _ => return Ok(None),
        }))
    }
}

impl Object for Struct {
    fn type_name(&self) -> Text {
        self.s.type_name(&self.ptr).into()
    }

    /// `pyrna_struct_getattro`.
    fn get(&self, py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        // The context's members depend on where the pointer is.
        if self.ptr.data == Data::Main && &*self.type_name() == "Context" {
            if let Some(v) = self.s.context_member(py, name)? {
                return Ok(Some(v));
            }
        } else if let Some(p) = self.s.brna.struct_find_property(self.type_(), name) {
            if let Some(v) = self.s.value_instead(&self.ptr, p, name) {
                return Ok(Some(v));
            }
            return get_property(py, &self.s, &self.ptr, PropRef::Rna(p)).map(Some);
        }
        if let Some(func) = self.s.brna.struct_find_function(self.type_(), name) {
            return Ok(Some(object(Function { s: self.s.clone(), ptr: self.ptr.clone(), func })));
        }
        if let Some(v) = self.builtin(py, name)? {
            return Ok(Some(v));
        }
        // What Python adds to the type.
        let class = self.s.class_of(self.type_());
        let me = object(Struct { s: self.s.clone(), ptr: self.ptr.clone() });
        let found = py.class_attribute(&me, &class, name)?;
        // A property a script added to the type: until it can hold a value, it has its default.
        if let Some(d) = found.as_ref().and_then(|v| v.downcast::<crate::modules::Deferred>()) {
            return Ok(d.keywords.iter().find(|k| &*k.0 == "default").map(|k| k.1.clone()).or(Some(Value::None)));
        }
        Ok(found)
    }

    fn set(&self, py: &mut Interp, name: &Text, value: Value) -> Res<()> {
        match self.s.read(|r| r.struct_find_property(&self.ptr, name)) {
            Ok(Some(p)) => {
                check_editable(py, &self.s, &self.ptr, p, "bpy_struct")?;
                set_property(py, &self.s, &self.ptr, p, &value)
            }
            _ => {
                let t = self.type_name();
                py.error("AttributeError", format!("bpy_struct: attribute \"{name}\" from \"{t}\" is not there"))
            }
        }
    }

    fn item(&self, py: &mut Interp, key: &Value) -> Res<Value> {
        let name = key.as_str().unwrap_or_default();
        match self.s.read(|r| r.struct_find_property(&self.ptr, &format!("[\"{name}\"]"))) {
            Ok(Some(p)) => get_property(py, &self.s, &self.ptr, p),
            _ => py.error("KeyError", format!("bpy_struct[key]: key \"{name}\" not found")),
        }
    }

    fn contains(&self, _py: &mut Interp, value: &Value) -> Res<bool> {
        let name = value.as_str().unwrap_or_default();
        Ok(self.s.custom_names(&self.ptr).iter().any(|n| n == name))
    }

    fn is_a(&self, class: &Class) -> bool {
        self.s.is_a(self.type_(), class)
    }

    fn class(&self, _py: &mut Interp) -> Option<Value> {
        Some(Value::Class(self.s.class_of(self.type_())))
    }

    fn same(&self, other: &dyn Object) -> bool {
        // As the original: the same data, whatever it was reached through.
        let other = other.as_any().downcast_ref::<Struct>();
        other.is_some_and(|o| o.ptr.data == self.ptr.data && (o.ptr.type_ == self.ptr.type_ || is_dna(&self.ptr)))
    }

    fn repr(&self) -> String {
        let name = self.s.read(|r| r.struct_name(&self.ptr)).ok().flatten();
        name.map_or_else(
            || format!("<bpy_struct, {}>", self.type_name()),
            |n| format!("<bpy_struct, {}(\"{n}\")>", self.type_name()),
        )
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn is_dna(ptr: &PointerRna) -> bool {
    matches!(ptr.data, Data::Dna(_))
}

impl Collection {
    fn error(&self, py: &Interp, e: &RnaError) -> Box<PyError> {
        failed(py, &format!("{}.{}", self.s.type_name(&self.ptr), self.s.brna.prop(self.id).identifier), e)
    }

    fn all(&self, py: &Interp) -> Res<Vec<PointerRna>> {
        self.s.read(|r| r.collection_items(&self.ptr, self.prop)).map_err(|e| self.error(py, &e))
    }

    fn name(&self, p: &PointerRna) -> String {
        self.s.read(|r| r.struct_name(p)).ok().flatten().unwrap_or_default()
    }

    fn by_name(&self, py: &Interp, key: &str) -> Res<Option<PointerRna>> {
        self.s.read(|r| r.collection_lookup_string(&self.ptr, self.prop, key)).map_err(|e| self.error(py, &e))
    }
}

impl Object for Collection {
    fn type_name(&self) -> Text {
        "bpy_prop_collection".into()
    }

    fn get(&self, py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        // The collection's own type: `objects.active`, `keymaps.new()`.
        if let Some(ptr) = self.s.brna.prop(self.id).srna.map(|t| PointerRna { type_: Some(t), ..self.ptr.clone() }) {
            let t = ptr.type_.unwrap_or(StructId(u32::MAX));
            if self.s.brna.struct_find_property_no_base(t, name).is_some()
                || self.s.brna.srna(t).functions.iter().any(|f| *self.s.brna.func(*f).identifier == **name)
            {
                return Struct { s: self.s.clone(), ptr }.get(py, name);
            }
        }
        let me = Collection { s: self.s.clone(), ptr: self.ptr.clone(), prop: self.prop, id: self.id };
        Ok(Some(match &**name {
            "get" => Value::native(name, move |py, args, _| {
                let key = args.first().and_then(Value::as_str).unwrap_or_default();
                let found = me.by_name(py, key)?;
                Ok(found.map_or_else(|| args.get(1).cloned().unwrap_or(Value::None), |p| pointer(&me.s, p)))
            }),
            "keys" => Value::native(name, move |py, _, _| {
                Ok(Value::list(me.all(py)?.iter().map(|p| Value::str(&me.name(p))).collect()))
            }),
            "values" => Value::native(name, move |py, _, _| {
                Ok(Value::list(me.all(py)?.into_iter().map(|p| pointer(&me.s, p)).collect()))
            }),
            "items" => Value::native(name, move |py, _, _| {
                let pair = |p: PointerRna| Value::tuple(vec![Value::str(&me.name(&p)), pointer(&me.s, p)]);
                Ok(Value::list(me.all(py)?.into_iter().map(pair).collect()))
            }),
            "find" => Value::native(name, move |py, args, _| {
                let key = args.first().and_then(Value::as_str).unwrap_or_default();
                let at = me.all(py)?.iter().position(|p| me.name(p) == key);
                Ok(Value::Int(at.map_or(-1, |i| i as i64)))
            }),
            "foreach_get" => Value::native(name, move |py, args, _| {
                let (Some(attribute), Some(into)) = (args.first().and_then(Value::as_str), args.get(1)) else {
                    return py.error("TypeError", "foreach_get() takes a name and a sequence");
                };
                let mut flat = Vec::new();
                for p in me.all(py)? {
                    let v = Struct { s: me.s.clone(), ptr: p }.get(py, &attribute.into())?.unwrap_or(Value::None);
                    match &v {
                        Value::Object(_) => flat.extend(py.iterate(&v)?),
                        _ => flat.push(v),
                    }
                }
                if let Value::List(l) = into {
                    *l.borrow_mut() = flat;
                }
                Ok(Value::None)
            }),
            _ => return Ok(None),
        }))
    }

    fn set(&self, py: &mut Interp, name: &Text, value: Value) -> Res<()> {
        match self.s.brna.prop(self.id).srna {
            Some(t) => {
                let ptr = PointerRna { type_: Some(t), ..self.ptr.clone() };
                Struct { s: self.s.clone(), ptr }.set(py, name, value)
            }
            None => py.error("AttributeError", format!("bpy_prop_collection: attribute \"{name}\" not found")),
        }
    }

    fn item(&self, py: &mut Interp, key: &Value) -> Res<Value> {
        if let Some(name) = key.as_str() {
            return match self.by_name(py, name)? {
                Some(p) => Ok(pointer(&self.s, p)),
                None => {
                    let id = &self.s.brna.prop(self.id).identifier;
                    py.error("KeyError", format!("'bpy_prop_collection[key]: key \"{name}\" not found' in {id}"))
                }
            };
        }
        if matches!(key, Value::Slice(_)) {
            let all = Value::list(self.all(py)?.into_iter().map(|p| pointer(&self.s, p)).collect());
            return py.item(&all, key);
        }
        let mut i = key.as_int().unwrap_or(0);
        if i < 0 {
            i += self.all(py)?.len() as i64;
        }
        let found = self.s.read(|r| r.collection_lookup_int(&self.ptr, self.prop, i as i32));
        match found.map_err(|e| self.error(py, &e))? {
            Some(p) => Ok(pointer(&self.s, p)),
            None => py.error("IndexError", format!("bpy_prop_collection[index]: index {i} out of range")),
        }
    }

    fn contains(&self, py: &mut Interp, value: &Value) -> Res<bool> {
        match value.as_str() {
            Some(name) => Ok(self.by_name(py, name)?.is_some()),
            None => {
                Ok(pointer_of(value).is_some_and(|v| self.all(py).is_ok_and(|a| a.iter().any(|p| p.data == v.data))))
            }
        }
    }

    fn items(&self, py: &mut Interp) -> Res<Option<Vec<Value>>> {
        Ok(Some(self.all(py)?.into_iter().map(|p| pointer(&self.s, p)).collect()))
    }

    fn truth(&self, py: &mut Interp) -> Res<bool> {
        let n = self.s.read(|r| r.collection_length(&self.ptr, self.prop));
        n.map(|n| n != 0).map_err(|e| self.error(py, &e))
    }

    fn repr(&self) -> String {
        format!("<bpy_collection, {}.{}>", self.s.type_name(&self.ptr), self.s.brna.prop(self.id).identifier)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Object for Array {
    fn type_name(&self) -> Text {
        "bpy_prop_array".into()
    }

    fn get(&self, _py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        let values = self.values.borrow();
        let numbers = || values.iter().map(|v| v.as_float().unwrap_or(0.0));
        if let Some(at) = self.component(name) {
            return Ok(values.get(at).cloned());
        }
        Ok(match &**name {
            "length" | "magnitude" => Some(Value::Float(numbers().map(|v| v * v).sum::<f64>().sqrt())),
            "length_squared" => Some(Value::Float(numbers().map(|v| v * v).sum())),
            "copy" | "to_tuple" => {
                let all = values.clone();
                let tuple = &**name == "to_tuple";
                Some(Value::native(name, move |_, _, _| {
                    Ok(if tuple { Value::tuple(all.clone()) } else { object(Array::new(all.clone())) })
                }))
            }
            _ => None,
        })
    }

    fn set(&self, py: &mut Interp, name: &Text, value: Value) -> Res<()> {
        match self.component(name).filter(|at| *at < self.values.borrow().len()) {
            Some(at) => self.set_item(py, &Value::Int(at as i64), value),
            None => py.error("AttributeError", format!("'bpy_prop_array' object attribute '{name}' is read-only")),
        }
    }

    fn item(&self, py: &mut Interp, key: &Value) -> Res<Value> {
        let all = Value::tuple(self.values.borrow().clone());
        py.item(&all, key)
    }

    fn set_item(&self, py: &mut Interp, key: &Value, value: Value) -> Res<()> {
        if let Some((s, ptr, prop)) = &self.from {
            check_editable(py, s, ptr, *prop, "bpy_prop_collection")?;
        }
        let list = Value::list(self.values.borrow().clone());
        py.set_item(&list, key, value)?;
        let new = py.iterate(&list)?;
        if let Some((s, ptr, prop)) = &self.from {
            set_property(py, s, ptr, *prop, &Value::list(new.clone()))?;
        }
        *self.values.borrow_mut() = new;
        Ok(())
    }

    fn items(&self, _py: &mut Interp) -> Res<Option<Vec<Value>>> {
        Ok(Some(self.values.borrow().clone()))
    }

    fn truth(&self, _py: &mut Interp) -> Res<bool> {
        Ok(!self.values.borrow().is_empty())
    }

    fn same(&self, other: &dyn Object) -> bool {
        let Some(o) = other.as_any().downcast_ref::<Array>() else { return false };
        let (a, b) = (self.values.borrow(), o.values.borrow());
        a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| a.equals(b))
    }

    fn repr(&self) -> String {
        Value::tuple(self.values.borrow().clone()).repr()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `pyrna_func_call`.
impl Object for Function {
    fn type_name(&self) -> Text {
        "bpy_func".into()
    }

    fn get(&self, _py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        let f = self.s.brna.func(self.func);
        Ok(match &**name {
            "__name__" => Some(Value::str(&f.identifier)),
            "__doc__" => Some(Value::str(&f.description)),
            _ => None,
        })
    }

    fn call(&self, py: &mut Interp, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
        let f = self.s.brna.func(self.func);
        let what = format!("{}.{}", self.s.type_name(&self.ptr), f.identifier);
        if let Some(v) = self.s.call_instead(py, &self.ptr, &f.identifier, args, kwargs)? {
            return Ok(v);
        }
        let call = match f.call.get() {
            Ok(Some(c)) => c,
            Ok(None) => return py.error("NotImplementedError", format!("{what}() has no function")),
            Err(e) => return Err(failed(py, &what, &e)),
        };
        let mut list = ParameterList { func: self.func, values: Vec::new() };
        let mut given = args.iter();
        for &id in &f.properties {
            let p = self.s.brna.prop(id);
            if p.flag_parameter & PARM_OUTPUT != 0 {
                list.values.push((id, rna::Value::None));
                continue;
            }
            let named = kwargs.iter().find(|k| *k.0 == *p.identifier).map(|k| &k.1);
            let value = match named.or_else(|| given.next()) {
                Some(v) => self.parameter(py, id, v)?,
                None if p.flag_parameter & PARM_REQUIRED != 0 => {
                    return py.error(
                        "TypeError",
                        format!("{what}(): required parameter \"{}\" not specified", p.identifier),
                    );
                }
                None => default_of(p),
            };
            list.values.push((id, value));
        }
        self.s.write(|r| call(r, &self.ptr, &mut list)).map_err(|e| failed(py, &what, &e))?;
        let mut out = Vec::new();
        for (id, v) in list.values {
            if self.s.brna.prop(id).flag_parameter & PARM_OUTPUT != 0 {
                out.push(self.result(v));
            }
        }
        Ok(if out.len() == 1 {
            out.remove(0)
        } else if out.is_empty() {
            Value::None
        } else {
            Value::tuple(out)
        })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Function {
    fn parameter(&self, py: &mut Interp, id: PropId, v: &Value) -> Res<rna::Value> {
        let p = self.s.brna.prop(id);
        let many = if p.is_array() { py.iterate(v)? } else { Vec::new() };
        Ok(match &p.kind {
            PropertyKind::Bool(_) if p.is_array() => {
                rna::Value::BoolArray(many.iter().map(|v| v.as_int().unwrap_or(0) != 0).collect())
            }
            PropertyKind::Bool(_) => rna::Value::Bool(v.as_int().unwrap_or(0) != 0),
            PropertyKind::Int(_) if p.is_array() => {
                rna::Value::IntArray(many.iter().map(|v| v.as_int().unwrap_or(0) as i32).collect())
            }
            PropertyKind::Int(_) => rna::Value::Int(v.as_int().unwrap_or(0) as i32),
            PropertyKind::Float(_) if p.is_array() => {
                rna::Value::FloatArray(many.iter().map(|v| v.as_float().unwrap_or(0.0) as f32).collect())
            }
            PropertyKind::Float(_) => rna::Value::Float(v.as_float().unwrap_or(0.0) as f32),
            PropertyKind::String(_) => rna::Value::String(v.as_str().unwrap_or_default().as_bytes().to_vec()),
            PropertyKind::Enum(k) => rna::Value::Int(enum_number(py, k.items(), v)?),
            PropertyKind::Pointer(_) => rna::Value::Pointer(pointer_of(v).cloned().unwrap_or_default()),
            PropertyKind::Collection(_) => {
                let all = py.iterate(v)?;
                rna::Value::Collection(all.iter().filter_map(pointer_of).cloned().collect())
            }
        })
    }

    fn result(&self, v: rna::Value) -> Value {
        let list = |v: Vec<Value>| object(Array::new(v));
        match v {
            rna::Value::None => Value::None,
            rna::Value::Bool(v) => Value::Bool(v),
            rna::Value::Int(v) => Value::Int(v.into()),
            rna::Value::Float(v) => Value::Float(v.into()),
            rna::Value::String(v) => Value::str(&String::from_utf8_lossy(&v)),
            rna::Value::Pointer(p) => pointer(&self.s, p),
            rna::Value::Collection(v) => Value::list(v.into_iter().map(|p| pointer(&self.s, p)).collect()),
            rna::Value::BoolArray(v) => list(v.into_iter().map(Value::Bool).collect()),
            rna::Value::IntArray(v) => list(v.into_iter().map(|v| Value::Int(v.into())).collect()),
            rna::Value::FloatArray(v) => list(v.into_iter().map(|v| Value::Float(v.into())).collect()),
        }
    }
}

fn default_of(p: &rna::PropertyRna) -> rna::Value {
    let _ = PARM_RNAPTR;
    match &p.kind {
        PropertyKind::Bool(k) if p.is_array() => rna::Value::BoolArray(k.defaultarray.to_vec()),
        PropertyKind::Bool(k) => rna::Value::Bool(k.defaultvalue),
        PropertyKind::Int(k) if p.is_array() => rna::Value::IntArray(k.defaultarray.to_vec()),
        PropertyKind::Int(k) => rna::Value::Int(k.defaultvalue),
        PropertyKind::Float(k) if p.is_array() => rna::Value::FloatArray(k.defaultarray.to_vec()),
        PropertyKind::Float(k) => rna::Value::Float(k.defaultvalue),
        PropertyKind::String(k) => rna::Value::String(k.defaultvalue.as_bytes().to_vec()),
        PropertyKind::Enum(k) => rna::Value::Int(k.defaultvalue),
        PropertyKind::Pointer(_) => rna::Value::Pointer(PointerRna::default()),
        PropertyKind::Collection(_) => rna::Value::Collection(Vec::new()),
    }
}

/// Keys for what is kept by type or data.
pub fn key_of(v: &Value) -> Option<Key> {
    v.key()
}
