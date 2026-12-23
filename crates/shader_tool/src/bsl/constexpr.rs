// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/constexpr.hh (v5.3.1).

//! `ConstexprValue`: the value of a constant expression, its arithmetic, and its text in the lowered source.
//!
//! The components are kept as raw 32 bits, and the arithmetic is C++'s on `int`, `unsigned int` and `float`: an
//! operand of each kind makes the pair unsigned or float as there, and a bool counts as an int. What C++ leaves
//! undefined (overflow of an int, a float too large for an int) gives what the x86-64 build of the original gives,
//! except that an integer division by zero, which stops the original, gives 0.
//!
//! The operators work on references (`&a + &b`). The comparisons and `&&`, `||` give a `ConstexprValue` too, which
//! Rust's operators can't: they are `op_equal`, `op_less`, `op_logical_and` and so on.

use std::ops;

/// `ConstexprValue::CompType`. The order is the order of promotion.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
#[allow(clippy::upper_case_acronyms)]
pub enum CompType {
    BOOL = 0x00,
    UINT = 0x10,
    INT = 0x20,
    FLOAT = 0x30,
}

/// `ConstexprValue::Type`: the component type in the high four bits, the number of components in the low four.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
#[allow(clippy::upper_case_acronyms)]
pub enum Type {
    INVALID = 0,
    BOOL1 = 0x01,
    BOOL2 = 0x02,
    BOOL3 = 0x03,
    BOOL4 = 0x04,
    UINT1 = 0x11,
    UINT2 = 0x12,
    UINT3 = 0x13,
    UINT4 = 0x14,
    INT1 = 0x21,
    INT2 = 0x22,
    INT3 = 0x23,
    INT4 = 0x24,
    FLOAT1 = 0x31,
    FLOAT2 = 0x32,
    FLOAT3 = 0x33,
    FLOAT4 = 0x34,
}

impl Type {
    /// `Type(comp_type | comp_len)`; invalid unless `comp_len` is 1 to 4.
    pub fn from_parts(comp_type: CompType, comp_len: usize) -> Type {
        match (comp_type, comp_len) {
            (CompType::BOOL, 1) => Type::BOOL1,
            (CompType::BOOL, 2) => Type::BOOL2,
            (CompType::BOOL, 3) => Type::BOOL3,
            (CompType::BOOL, 4) => Type::BOOL4,
            (CompType::UINT, 1) => Type::UINT1,
            (CompType::UINT, 2) => Type::UINT2,
            (CompType::UINT, 3) => Type::UINT3,
            (CompType::UINT, 4) => Type::UINT4,
            (CompType::INT, 1) => Type::INT1,
            (CompType::INT, 2) => Type::INT2,
            (CompType::INT, 3) => Type::INT3,
            (CompType::INT, 4) => Type::INT4,
            (CompType::FLOAT, 1) => Type::FLOAT1,
            (CompType::FLOAT, 2) => Type::FLOAT2,
            (CompType::FLOAT, 3) => Type::FLOAT3,
            (CompType::FLOAT, 4) => Type::FLOAT4,
            _ => Type::INVALID,
        }
    }

    pub fn comp_len(self) -> usize {
        usize::from(self as u8 & 0x0F)
    }

    pub fn comp_type(self) -> CompType {
        match self as u8 & 0xF0 {
            0x10 => CompType::UINT,
            0x20 => CompType::INT,
            0x30 => CompType::FLOAT,
            _ => CompType::BOOL,
        }
    }
}

/// `int32_t(f)`.
fn float_to_i32(f: f32) -> i32 {
    // The bounds are exact as floats. Out of them (and for a NaN) the processor gives the smallest int.
    if (-2147483648.0..2147483648.0).contains(&f) { f as i32 } else { i32::MIN }
}

/// `int64_t(f)`.
fn float_to_i64(f: f32) -> i64 {
    if (-9223372036854775808.0..9223372036854775808.0).contains(&f) { f as i64 } else { i64::MIN }
}

/// `uint32_t(f)`, done through 64 bits.
fn float_to_u32(f: f32) -> u32 {
    float_to_i64(f) as u32
}

/// One component as its C++ type; a bool is an int.
#[derive(Clone, Copy, Debug)]
enum Comp {
    Uint(u32),
    Int(i32),
    Float(f32),
}

impl Comp {
    fn new(comp_type: CompType, raw: u32) -> Self {
        match comp_type {
            CompType::BOOL | CompType::INT => Comp::Int(raw as i32),
            CompType::UINT => Comp::Uint(raw),
            CompType::FLOAT => Comp::Float(f32::from_bits(raw)),
        }
    }

    /// The value in a condition.
    fn is_true(self) -> bool {
        match self {
            Comp::Uint(v) => v != 0,
            Comp::Int(v) => v != 0,
            Comp::Float(v) => v != 0.0,
        }
    }

    /// `int(v)`.
    fn to_int(self) -> i32 {
        match self {
            Comp::Uint(v) => v as i32,
            Comp::Int(v) => v,
            Comp::Float(v) => float_to_i32(v),
        }
    }

    fn to_float(self) -> f32 {
        match self {
            Comp::Uint(v) => v as f32,
            Comp::Int(v) => v as f32,
            Comp::Float(v) => v,
        }
    }

    /// `cast_to_int_if_not_uint`.
    fn cast_to_int_if_not_uint(self) -> Self {
        match self {
            Comp::Uint(_) => self,
            _ => Comp::Int(self.to_int()),
        }
    }
}

/// Two operands after C++'s usual arithmetic conversions.
enum Operands {
    Uint(u32, u32),
    Int(i32, i32),
    Float(f32, f32),
}

impl Operands {
    fn new(l: Comp, r: Comp) -> Self {
        match (l, r) {
            (Comp::Float(_), _) | (_, Comp::Float(_)) => Operands::Float(l.to_float(), r.to_float()),
            (Comp::Int(l), Comp::Int(r)) => Operands::Int(l, r),
            _ => Operands::Uint(l.to_int() as u32, r.to_int() as u32),
        }
    }
}

// The operators on a pair of components; the result as raw bits.

fn add(l: Comp, r: Comp) -> u32 {
    match Operands::new(l, r) {
        Operands::Uint(l, r) => l.wrapping_add(r),
        Operands::Int(l, r) => l.wrapping_add(r) as u32,
        Operands::Float(l, r) => (l + r).to_bits(),
    }
}

fn sub(l: Comp, r: Comp) -> u32 {
    match Operands::new(l, r) {
        Operands::Uint(l, r) => l.wrapping_sub(r),
        Operands::Int(l, r) => l.wrapping_sub(r) as u32,
        Operands::Float(l, r) => (l - r).to_bits(),
    }
}

fn mul(l: Comp, r: Comp) -> u32 {
    match Operands::new(l, r) {
        Operands::Uint(l, r) => l.wrapping_mul(r),
        Operands::Int(l, r) => l.wrapping_mul(r) as u32,
        Operands::Float(l, r) => (l * r).to_bits(),
    }
}

/// Integers divide towards zero.
fn div(l: Comp, r: Comp) -> u32 {
    match Operands::new(l, r) {
        Operands::Uint(l, r) => l.checked_div(r).unwrap_or(0),
        Operands::Int(_, 0) => 0,
        Operands::Int(l, r) => l.wrapping_div(r) as u32,
        Operands::Float(l, r) => (l / r).to_bits(),
    }
}

/// `apply_integral`: the operator needs integers. With a float the result is 0.
fn integral(l: Comp, r: Comp, uint_fn: fn(u32, u32) -> u32, int_fn: fn(i32, i32) -> i32) -> u32 {
    match Operands::new(l, r) {
        Operands::Uint(l, r) => uint_fn(l, r),
        Operands::Int(l, r) => int_fn(l, r) as u32,
        Operands::Float(..) => {
            // Invalid operands: operation require integral types.
            debug_assert!(false, "an integer operator on a float");
            0
        }
    }
}

/// The remainder has the sign of the left operand.
fn rem(l: Comp, r: Comp) -> u32 {
    integral(l, r, |l, r| l.checked_rem(r).unwrap_or(0), |l, r| if r == 0 { 0 } else { l.wrapping_rem(r) })
}

fn bit_and(l: Comp, r: Comp) -> u32 {
    integral(l, r, |l, r| l & r, |l, r| l & r)
}

fn bit_or(l: Comp, r: Comp) -> u32 {
    integral(l, r, |l, r| l | r, |l, r| l | r)
}

fn bit_xor(l: Comp, r: Comp) -> u32 {
    integral(l, r, |l, r| l ^ r, |l, r| l ^ r)
}

/// A shift: the type of the left operand decides, not the pair's.
fn shift(l: Comp, r: Comp, uint_fn: fn(u32, u32) -> u32, int_fn: fn(i32, u32) -> i32) -> u32 {
    match (l, r) {
        (Comp::Float(_), _) | (_, Comp::Float(_)) => {
            // Invalid operands: operation require integral types.
            debug_assert!(false, "a shift of or by a float");
            0
        }
        (Comp::Uint(l), r) => uint_fn(l, r.to_int() as u32),
        (Comp::Int(l), r) => int_fn(l, r.to_int() as u32) as u32,
    }
}

fn shl(l: Comp, r: Comp) -> u32 {
    shift(l, r, u32::wrapping_shl, i32::wrapping_shl)
}

/// Copies the sign of an int in, zeros of an unsigned one.
fn shr(l: Comp, r: Comp) -> u32 {
    shift(l, r, u32::wrapping_shr, i32::wrapping_shr)
}

/// A comparison: the same operator for each of the three types.
fn compare(
    l: Comp,
    r: Comp,
    uint_fn: fn(&u32, &u32) -> bool,
    int_fn: fn(&i32, &i32) -> bool,
    float_fn: fn(&f32, &f32) -> bool,
) -> u32 {
    u32::from(match Operands::new(l, r) {
        Operands::Uint(l, r) => uint_fn(&l, &r),
        Operands::Int(l, r) => int_fn(&l, &r),
        Operands::Float(l, r) => float_fn(&l, &r),
    })
}

/// A type `comp_as` and `set_as` read and write a component's bits as.
pub trait CompBits: Copy {
    fn from_raw(raw: u32) -> Self;
    fn to_raw(self) -> u32;
}

impl CompBits for u32 {
    fn from_raw(raw: u32) -> Self {
        raw
    }
    fn to_raw(self) -> u32 {
        self
    }
}

impl CompBits for i32 {
    fn from_raw(raw: u32) -> Self {
        raw as i32
    }
    fn to_raw(self) -> u32 {
        self as u32
    }
}

impl CompBits for f32 {
    fn from_raw(raw: u32) -> Self {
        f32::from_bits(raw)
    }
    fn to_raw(self) -> u32 {
        self.to_bits()
    }
}

/// A type `comp_cast` converts a component to.
pub trait CompCast: Copy {
    fn from_uint(v: u32) -> Self;
    fn from_int(v: i32) -> Self;
    fn from_float(v: f32) -> Self;
}

impl CompCast for u32 {
    fn from_uint(v: u32) -> Self {
        v
    }
    fn from_int(v: i32) -> Self {
        v as u32
    }
    fn from_float(v: f32) -> Self {
        float_to_u32(v)
    }
}

impl CompCast for i32 {
    fn from_uint(v: u32) -> Self {
        v as i32
    }
    fn from_int(v: i32) -> Self {
        v
    }
    fn from_float(v: f32) -> Self {
        float_to_i32(v)
    }
}

impl CompCast for i64 {
    fn from_uint(v: u32) -> Self {
        i64::from(v)
    }
    fn from_int(v: i32) -> Self {
        i64::from(v)
    }
    fn from_float(v: f32) -> Self {
        float_to_i64(v)
    }
}

impl CompCast for f32 {
    fn from_uint(v: u32) -> Self {
        v as f32
    }
    fn from_int(v: i32) -> Self {
        v as f32
    }
    fn from_float(v: f32) -> Self {
        v
    }
}

/// Container for the value of a constexpr.
///
/// Note that we do not support smaller types (e.g. char, ushort, ...) because they might not exist
/// in the target language. Supporting them would mean having potentially 2 different result for the
/// same expression depending on whether or not it is constexpr.
///
/// `ConstexprValue::from(x)` for an `i32`, `u32`, `bool` or `f32`; `convert` and `compose` for the constructors
/// that take a type. No `PartialEq`: the original's `==` is `op_equal`.
#[derive(Clone, Debug)]
pub struct ConstexprValue {
    pub type_: Type,
    /// The components' bits; at least one.
    pub values: Vec<u32>,
}

impl From<i32> for ConstexprValue {
    fn from(s: i32) -> Self {
        ConstexprValue { type_: Type::INT1, values: vec![s as u32] }
    }
}

impl From<u32> for ConstexprValue {
    fn from(s: u32) -> Self {
        ConstexprValue { type_: Type::UINT1, values: vec![s] }
    }
}

impl From<bool> for ConstexprValue {
    fn from(s: bool) -> Self {
        ConstexprValue { type_: Type::BOOL1, values: vec![u32::from(s)] }
    }
}

impl From<f32> for ConstexprValue {
    fn from(s: f32) -> Self {
        ConstexprValue { type_: Type::FLOAT1, values: vec![s.to_bits()] }
    }
}

impl ConstexprValue {
    pub fn is_array(&self) -> bool {
        self.values.len() > self.comp_len()
    }

    pub fn is_scalar(&self) -> bool {
        self.comp_len() == 1
    }

    pub fn comp_len(&self) -> usize {
        self.type_.comp_len()
    }

    pub fn comp_type(&self) -> CompType {
        self.type_.comp_type()
    }

    /// Bits of a component of type `from` to those of the same value in type `to`.
    pub fn cast_value(from: CompType, to: CompType, value: u32) -> u32 {
        if from == to {
            return value;
        }
        if to == CompType::BOOL {
            return u32::from(if from == CompType::FLOAT { f32::from_bits(value) != 0.0 } else { value != 0 });
        }
        if to == CompType::FLOAT {
            return (if from == CompType::INT { value as i32 as f32 } else { value as f32 }).to_bits();
        }
        if from == CompType::FLOAT {
            let f = f32::from_bits(value);
            return if to == CompType::UINT { float_to_u32(f) } else { float_to_i32(f) as u32 };
        }
        value
    }

    /// The components as type `dst`; zeros for an invalid cast.
    pub fn convert_or_broadcast(&self, dst: Type) -> Vec<u32> {
        let dst_len = dst.comp_len();
        let dst_comp = dst.comp_type();

        if self.is_array() {
            // Invalid cast.
            return vec![0; dst_len];
        }
        if self.is_scalar() {
            // Broadcast.
            return vec![Self::cast_value(self.comp_type(), dst_comp, self.comp_raw(0)); dst_len];
        }
        if self.comp_len() == dst_len {
            // Convert.
            return self.values.iter().map(|v| Self::cast_value(self.comp_type(), dst_comp, *v)).collect();
        }
        // Invalid cast.
        vec![0; dst_len]
    }

    /// Returning bytes of the target type.
    pub fn convert_scalar(&self, dst_comp: CompType) -> u32 {
        if self.is_array() {
            // Invalid cast.
            return 0;
        }
        if self.is_scalar() {
            // Convert.
            return Self::cast_value(self.comp_type(), dst_comp, self.comp_raw(0));
        }
        // Invalid cast. Trying to cast a non scalar into a scalar.
        debug_assert!(false, "a vector cast to a scalar");
        0
    }

    /// `ConstexprValue(t, x)`: a scalar fills every component, a vector of the same length is converted.
    pub fn convert(t: Type, x: &ConstexprValue) -> Self {
        ConstexprValue { type_: t, values: x.convert_or_broadcast(t) }
    }

    /// `ConstexprValue(t, x, y)`, `(t, x, y, z)` and `(t, x, y, z, w)`: a vector of scalars.
    pub fn compose(t: Type, comps: &[&ConstexprValue]) -> Self {
        debug_assert!(comps.len() == t.comp_len());
        ConstexprValue { type_: t, values: comps.iter().map(|x| x.convert_scalar(t.comp_type())).collect() }
    }

    // --- Unary Arithmetic & Bitwise Operators ---
    // `-&v` is `Neg`. `+v` is a copy: `v.clone()`.

    /// `~v`. (Not `Not`: Rust's `!` would read as the other operator.)
    pub fn op_bitwise_not(&self) -> ConstexprValue {
        constexpr_op(|l, _| !l.to_int() as u32, self, self, false, false)
    }

    /// `!v`. It keeps the type of `v`, and a float is cut to an int first.
    pub fn op_logical_not(&self) -> ConstexprValue {
        constexpr_op(|l, _| u32::from(l.to_int() == 0), self, self, false, false)
    }

    // --- Pre/Post Increment & Decrement ---
    // As in the original, these count the raw bits, for every type: of a float that is the next float, not `+ 1.0`.

    /// `++v`: then use `v` itself.
    pub fn pre_increment(&mut self) {
        for v in &mut self.values {
            *v = v.wrapping_add(1);
        }
    }

    /// `--v`: then use `v` itself.
    pub fn pre_decrement(&mut self) {
        for v in &mut self.values {
            *v = v.wrapping_sub(1);
        }
    }

    /// `v++`: the value before.
    pub fn post_increment(&mut self) -> ConstexprValue {
        let tmp = self.clone();
        self.pre_increment();
        tmp
    }

    /// `v--`: the value before.
    pub fn post_decrement(&mut self) -> ConstexprValue {
        let tmp = self.clone();
        self.pre_decrement();
        tmp
    }

    // --- Comparison and Logical Operators ---
    // The result is of type bool, with as many components as the larger operand.

    pub fn op_logical_and(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| u32::from(l.is_true() && r.is_true()), self, rhs, true, false)
    }

    pub fn op_logical_or(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| u32::from(l.is_true() || r.is_true()), self, rhs, true, false)
    }

    pub fn op_equal(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| compare(l, r, u32::eq, i32::eq, f32::eq), self, rhs, true, false)
    }

    pub fn op_not_equal(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| compare(l, r, u32::ne, i32::ne, f32::ne), self, rhs, true, false)
    }

    pub fn op_less(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| compare(l, r, u32::lt, i32::lt, f32::lt), self, rhs, true, false)
    }

    pub fn op_less_equal(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| compare(l, r, u32::le, i32::le, f32::le), self, rhs, true, false)
    }

    pub fn op_greater(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| compare(l, r, u32::gt, i32::gt, f32::gt), self, rhs, true, false)
    }

    pub fn op_greater_equal(&self, rhs: &ConstexprValue) -> ConstexprValue {
        constexpr_op(|l, r| compare(l, r, u32::ge, i32::ge, f32::ge), self, rhs, true, false)
    }

    // --- Access to the components. ---

    /// The bits of component `i`, of the last one where there are fewer.
    pub fn comp_raw(&self, i: usize) -> u32 {
        self.values.get(i).or(self.values.last()).copied().unwrap_or(0)
    }

    /// `comp_as<T>(i)`: the bits of component `i` taken as a `T`, whatever type the value has.
    pub fn comp_as<T: CompBits>(&self, i: usize) -> T {
        T::from_raw(self.comp_raw(i))
    }

    /// `set_as<T>(i, v)`: the bits of `v` into component `i`, into the last one where there are fewer.
    pub fn set_as<T: CompBits>(&mut self, i: usize, v: T) {
        let last = self.values.len().saturating_sub(1);
        if let Some(raw) = self.values.get_mut(i.min(last)) {
            *raw = v.to_raw();
        }
    }

    /// `comp_cast<T>(i)`: the value of component `i` converted to a `T`.
    pub fn comp_cast<T: CompCast>(&self, i: usize) -> T {
        let raw = self.comp_raw(i);
        match self.comp_type() {
            CompType::BOOL => T::from_int(i32::from(raw != 0)),
            CompType::UINT => T::from_uint(raw),
            CompType::INT => T::from_int(raw as i32),
            CompType::FLOAT => T::from_float(f32::from_bits(raw)),
        }
    }
}

/// `ConstexprValue::constexpr_op`: `op` on each pair of components, a scalar being used for every one of them.
/// The type of the result is bool, the left operand's, or the later of the two in the order of `CompType`.
/// (So the type of an int and an uint is int here, while the sum itself was made as uint.)
fn constexpr_op(
    op: impl Fn(Comp, Comp) -> u32,
    lhs: &ConstexprValue,
    rhs: &ConstexprValue,
    is_bool_result: bool,
    use_left_type: bool,
) -> ConstexprValue {
    let dst_len = lhs.comp_len().max(rhs.comp_len());
    let dst_comp = if is_bool_result {
        CompType::BOOL
    } else if use_left_type {
        lhs.comp_type()
    } else {
        // Type promotion.
        lhs.comp_type().max(rhs.comp_type())
    };
    let mut r = ConstexprValue { type_: Type::from_parts(dst_comp, dst_len), values: vec![0; dst_len] };

    if lhs.is_array() && rhs.is_array() {
        // Error.
        return r;
    }
    if lhs.comp_len() == rhs.comp_len() || lhs.is_scalar() || rhs.is_scalar() {
        for (i, value) in r.values.iter_mut().enumerate() {
            *value = op(Comp::new(lhs.comp_type(), lhs.comp_raw(i)), Comp::new(rhs.comp_type(), rhs.comp_raw(i)));
        }
    }
    // Else an error.
    r
}

impl ops::Neg for &ConstexprValue {
    type Output = ConstexprValue;
    fn neg(self) -> ConstexprValue {
        constexpr_op(
            |l, _| match l {
                Comp::Uint(v) => v.wrapping_neg(),
                Comp::Int(v) => v.wrapping_neg() as u32,
                Comp::Float(v) => (-v).to_bits(),
            },
            self,
            self,
            false,
            false,
        )
    }
}

/// A binary operator: its trait, its function on components, and whether the result has the left operand's type.
macro_rules! binary_operator {
    ($trait_:ident, $method:ident, $op:expr, $use_left_type:expr) => {
        impl ops::$trait_ for &ConstexprValue {
            type Output = ConstexprValue;
            fn $method(self, rhs: Self) -> ConstexprValue {
                constexpr_op($op, self, rhs, false, $use_left_type)
            }
        }
    };
}

binary_operator!(Add, add, add, false);
binary_operator!(Sub, sub, sub, false);
binary_operator!(Mul, mul, mul, false);
binary_operator!(Div, div, div, false);
binary_operator!(Rem, rem, rem, false);
binary_operator!(BitAnd, bitand, bit_and, false);
binary_operator!(BitOr, bitor, bit_or, false);
binary_operator!(BitXor, bitxor, bit_xor, false);
binary_operator!(Shl, shl, shl, true);
binary_operator!(Shr, shr, shr, true);

/// A compound assignment. The original's also gives a copy of the result: use the variable after it.
macro_rules! compound_assign {
    // Cast operands for int operations. Undefined operation are filtered upfront.
    ($trait_:ident, $method:ident, int $op:expr) => {
        compound_assign!($trait_, $method, |l: Comp, r: Comp| $op(
            l.cast_to_int_if_not_uint(),
            r.cast_to_int_if_not_uint()
        ));
    };
    ($trait_:ident, $method:ident, $op:expr) => {
        impl ops::$trait_<&ConstexprValue> for ConstexprValue {
            fn $method(&mut self, rhs: &ConstexprValue) {
                *self = constexpr_op($op, self, rhs, false, false);
            }
        }
    };
}

compound_assign!(AddAssign, add_assign, add);
compound_assign!(SubAssign, sub_assign, sub);
compound_assign!(MulAssign, mul_assign, mul);
compound_assign!(DivAssign, div_assign, div);
compound_assign!(RemAssign, rem_assign, int rem);
compound_assign!(BitAndAssign, bitand_assign, int bit_and);
compound_assign!(BitOrAssign, bitor_assign, int bit_or);
compound_assign!(BitXorAssign, bitxor_assign, int bit_xor);
// Unlike `<<` and `>>`, these give the promoted type.
compound_assign!(ShlAssign, shl_assign, int shl);
compound_assign!(ShrAssign, shr_assign, int shr);

/// Whether the bits of a component are all 0: true for `0.0`, but not for `-0.0`.
pub fn contains_zero(v: &ConstexprValue) -> bool {
    v.values.contains(&0)
}

/// `anyLessThan`.
pub fn any_less_than(lhs: &ConstexprValue, rhs: i32) -> bool {
    (0..lhs.values.len()).any(|i| lhs.comp_cast::<i64>(i) < i64::from(rhs))
}

/// `anyGreaterThanEqual`.
pub fn any_greater_than_equal(lhs: &ConstexprValue, rhs: i32) -> bool {
    (0..lhs.values.len()).any(|i| lhs.comp_cast::<i64>(i) >= i64::from(rhs))
}

// From symbol_variable.cc: how a value is written into the lowered text. Here beside the arithmetic whose results
// it writes; `symbol_variable.rs` uses these two.

/// `to_string_exact`: a stream's `<<` with a precision of 9 digits (C's `%.9g`), which gives every float back,
/// then `.0` where it looks like an integer, then `f`.
pub fn to_string_exact(val: f32) -> String {
    const PRECISION: i32 = 9;
    let val = f64::from(val);

    let mut str_ = if val.is_finite() {
        // Nine digits, rounded to the nearest (a tie to the even digit), and the exponent they have after rounding.
        let scientific = format!("{val:.8e}");
        let (mantissa, exponent) = scientific.split_once('e').unwrap_or((scientific.as_str(), "0"));
        let exponent: i32 = exponent.parse().unwrap_or(0);
        if (-4..PRECISION).contains(&exponent) {
            let decimals = usize::try_from(PRECISION - 1 - exponent).unwrap_or(0);
            trim_zeros(&format!("{val:.decimals$}")).to_string()
        } else {
            let sign = if exponent < 0 { '-' } else { '+' };
            format!("{}e{sign}{:02}", trim_zeros(mantissa), exponent.unsigned_abs())
        }
    } else if val.is_nan() {
        "nan".to_string()
    } else {
        // Kept from the original: an infinity becomes `inf.0f`, which no shader compiler takes.
        if val < 0.0 { "-inf".to_string() } else { "inf".to_string() }
    };

    // Add trailing zero if there is no decimal.
    if !str_.contains(['.', 'e', 'E']) {
        str_ += ".0";
    }
    str_ + "f"
}

/// Without the zeros at the end of the decimals, and without the point if nothing is left after it.
fn trim_zeros(number: &str) -> &str {
    if number.contains('.') { number.trim_end_matches('0').trim_end_matches('.') } else { number }
}

/// `constexpr_to_string`: a constant as GLSL source, `2u`, `true`, `0.5f` or `float3(1.0f, 2.0f, 3.0f)`.
pub fn constexpr_to_string(v: &ConstexprValue) -> String {
    let comp_type = v.comp_type();
    let comps: Vec<String> = v
        .values
        .iter()
        .map(|value| match comp_type {
            CompType::BOOL => (if *value != 0 { "true" } else { "false" }).to_string(),
            CompType::UINT => format!("{value}u"),
            CompType::INT => (*value as i32).to_string(),
            CompType::FLOAT => {
                let value = f32::from_bits(*value);
                if value.is_nan() { "uintBitsToFloat(0x7FC00000u)".to_string() } else { to_string_exact(value) }
            }
        })
        .collect();
    let text = comps.join(", ");

    if comps.len() > 1 {
        let type_name = match comp_type {
            CompType::BOOL => "bool",
            CompType::UINT => "uint",
            CompType::INT => "int",
            CompType::FLOAT => "float",
        };
        return format!("{type_name}{}({text})", comps.len());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn val<T>(v: T) -> ConstexprValue
    where
        ConstexprValue: From<T>,
    {
        ConstexprValue::from(v)
    }

    fn text(v: &ConstexprValue) -> String {
        constexpr_to_string(v)
    }

    #[test]
    fn integers() {
        assert_eq!(text(&(&val(7) / &val(-2))), "-3");
        assert_eq!(text(&(&val(-7) % &val(2))), "-1");
        assert_eq!(text(&(&val(i32::MAX) + &val(1))), "-2147483648");
        assert_eq!(text(&(&val(i32::MIN) / &val(-1))), "-2147483648");
        assert_eq!(text(&(&val(1u32) - &val(2u32))), "4294967295u");
        assert_eq!(text(&(&val(0xFFFF_FFFEu32) / &val(2u32))), "2147483647u");
        // An int with an uint: made as uint, of type int.
        let mixed = &val(-2) / &val(2u32);
        assert_eq!((mixed.type_, text(&mixed)), (Type::INT1, "2147483647".to_string()));
        assert_eq!(text(&val(-1).op_less(&val(1u32))), "false");
        // A bool counts as an int.
        assert_eq!(text(&(&val(true) + &val(2))), "3");
    }

    #[test]
    fn shifts() {
        assert_eq!(text(&(&val(-8) >> &val(1u32))), "-4");
        assert_eq!(text(&(&val(0x8000_0000u32) >> &val(4))), "134217728u");
        assert_eq!(text(&(&val(1) << &val(31u32))), "-2147483648");
        assert_eq!((&val(1u32) << &val(3)).type_, Type::UINT1);
        let mut v = val(1u32);
        v <<= &val(3);
        assert_eq!(v.type_, Type::INT1);
        assert!(any_less_than(&val(-1), 0) && !any_less_than(&val(u32::MAX), 0));
        assert!(any_greater_than_equal(&val(u32::MAX), 32) && !any_greater_than_equal(&val(31), 32));
    }

    #[test]
    fn unary() {
        assert_eq!(text(&-&val(2.5f32)), "-2.5f");
        assert_eq!(text(&-&val(1u32)), "4294967295u");
        assert_eq!(text(&val(5).op_bitwise_not()), "-6");
        assert_eq!(text(&val(true).op_logical_not()), "false");
        let mut v = val(3u32);
        assert_eq!((text(&v.post_increment()), text(&v)), ("3u".to_string(), "4u".to_string()));
        v.pre_decrement();
        assert_eq!(text(&v), "3u");
    }

    #[test]
    fn casts() {
        assert_eq!(text(&ConstexprValue::convert(Type::INT1, &val(-1.9f32))), "-1");
        assert_eq!(text(&ConstexprValue::convert(Type::UINT1, &val(-1.0f32))), "4294967295u");
        assert_eq!(text(&ConstexprValue::convert(Type::FLOAT1, &val(u32::MAX))), "4.2949673e+09f");
        assert_eq!(text(&ConstexprValue::convert(Type::BOOL1, &val(0.5f32))), "true");
        assert_eq!(val(1.0f32).comp_as::<u32>(0), 0x3F80_0000);
        assert_eq!(val(1.9f32).comp_cast::<u32>(0), 1);
    }

    #[test]
    fn vectors() {
        let v = ConstexprValue::compose(Type::FLOAT3, &[&val(1), &val(2u32), &val(0.5f32)]);
        assert_eq!(text(&v), "float3(1.0f, 2.0f, 0.5f)");
        assert_eq!(text(&(&v * &val(2))), "float3(2.0f, 4.0f, 1.0f)");
        assert_eq!(text(&v.op_greater(&val(0.75f32))), "bool3(true, true, false)");
        assert_eq!(text(&ConstexprValue::convert(Type::INT2, &val(4u32))), "int2(4, 4)");
        // Vectors of different lengths: zeros of the longer one's length.
        let pair = ConstexprValue::convert(Type::FLOAT2, &val(1));
        assert_eq!(text(&(&v + &pair)), "float3(0.0f, 0.0f, 0.0f)");
    }

    #[test]
    fn float_text() {
        // The values of C's `%.9g`.
        for (value, expected) in [
            (std::f32::consts::PI, "3.14159274f"),
            (0.1, "0.100000001f"),
            (1.0, "1.0f"),
            (-0.0, "-0.0f"),
            (100000000.0, "100000000.0f"),
            (1e9, "1e+09f"),
            (1e10, "1e+10f"),
            (1e-4, "9.99999975e-05f"),
            (0.001, "0.00100000005f"),
            (1e-10, "1.00000001e-10f"),
            (f32::MAX, "3.40282347e+38f"),
            // 0.0001220703125: a tie goes to the even digit.
            (1.0 / 8192.0, "0.000122070312f"),
            (f32::INFINITY, "inf.0f"),
        ] {
            assert_eq!(to_string_exact(value), expected);
        }
        assert_eq!(text(&val(f32::NAN)), "uintBitsToFloat(0x7FC00000u)");
        assert!(!contains_zero(&val(-0.0f32)) && contains_zero(&val(0.0f32)));
    }
}
