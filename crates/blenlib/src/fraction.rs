// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// In the place of the original's `mpq_class` (GMP, through source/blender/blenlib/BLI_math_mpq.hh),
// with the `mpq2` and `mpq3` sides of math_boolean.cc, math_vec.cc and delaunay_2d.cc (v5.3.1).

//! Exact fractions, for geometry that must not round: crossing points of triangles that other
//! triangles are then measured against.

use crate::delaunay_2d::{Co, Number, SegSeg};
use num_bigint::{BigInt, BigUint, Sign};
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// A fraction of whole numbers of any size. Every float that is a number is one exactly.
///
/// It isn't kept in lowest terms, which would cost more than it saves here: only factors of two are
/// taken out each time, the rest when the numbers get long.
#[derive(Clone)]
pub struct Fraction {
    num: BigInt,
    /// Never zero.
    den: BigUint,
}

/// With more bits than this below the line a fraction is brought to lowest terms.
const LONG: u64 = 1024;

impl Fraction {
    fn new(num: BigInt, den: BigUint) -> Self {
        let mut f = Fraction { num, den };
        let twos = f.den.trailing_zeros().unwrap_or(0);
        let shift = twos.min(f.num.trailing_zeros().unwrap_or(twos));
        if shift > 0 {
            f.num >>= shift;
            f.den >>= shift;
        }
        if f.num.sign() == Sign::NoSign {
            f.den = BigUint::from(1_u32);
        } else if f.den.bits() > LONG {
            f.reduce();
        }
        f
    }

    /// To lowest terms.
    fn reduce(&mut self) {
        // Euclid's way.
        let (mut a, mut b) = (self.num.magnitude().clone(), self.den.clone());
        while b != BigUint::ZERO {
            let rest = &a % &b;
            a = std::mem::replace(&mut b, rest);
        }
        self.num = &self.num / BigInt::from(a.clone());
        self.den = &self.den / a;
    }

    /// The float as a fraction; 0 for what is no number.
    #[must_use]
    pub fn from_f64(x: f64) -> Self {
        if x == 0.0 || !x.is_finite() {
            return Self::default();
        }
        let bits = x.to_bits();
        let exponent = (bits >> 52 & 0x7ff) as i32;
        let fraction = bits & ((1 << 52) - 1);
        // Below the smallest exponent the leading one isn't there.
        let (mantissa, exponent) =
            if exponent == 0 { (fraction, -1074) } else { (fraction | 1 << 52, exponent - 1075) };
        let num = BigInt::from_biguint(if x < 0.0 { Sign::Minus } else { Sign::Plus }, mantissa.into());
        if exponent >= 0 {
            Self::new(num << exponent.unsigned_abs(), BigUint::from(1_u32))
        } else {
            Self::new(num, BigUint::from(1_u32) << exponent.unsigned_abs())
        }
    }

    /// `mpq_class::get_d`: the float next to it on the side of zero (not the nearest one).
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        let num = self.num.magnitude();
        if num.bits() == 0 {
            return 0.0;
        }
        // At least 54 bits of the quotient, of which 53 stay.
        let shift = 54 - (num.bits() as i64 - self.den.bits() as i64);
        let quotient = if shift >= 0 {
            (num << shift.unsigned_abs()) / &self.den
        } else {
            num / (&self.den << shift.unsigned_abs())
        };
        let quotient = u64::try_from(&quotient).unwrap_or(u64::MAX);
        let extra = 11_u32.saturating_sub(quotient.leading_zeros());
        let mantissa = quotient >> extra << extra;
        // Two steps, as a tiny one may not be a float.
        let exponent = -shift;
        let half = exponent / 2;
        let scaled = mantissa as f64 * power_of_2(half) * power_of_2(exponent - half);
        if self.num.sign() == Sign::Minus { -scaled } else { scaled }
    }

    /// `sgn`: whether it is above, at or below zero.
    #[must_use]
    pub fn sign(&self) -> Ordering {
        match self.num.sign() {
            Sign::Minus => Ordering::Less,
            Sign::NoSign => Ordering::Equal,
            Sign::Plus => Ordering::Greater,
        }
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.num.sign() == Sign::NoSign
    }

    /// `abs`.
    #[must_use]
    pub fn abs(&self) -> Self {
        Fraction { num: self.num.magnitude().clone().into(), den: self.den.clone() }
    }

    fn signed_den(&self) -> BigInt {
        BigInt::from_biguint(Sign::Plus, self.den.clone())
    }
}

fn power_of_2(exponent: i64) -> f64 {
    2.0_f64.powi(exponent.clamp(-2000, 2000) as i32)
}

impl Default for Fraction {
    fn default() -> Self {
        Fraction { num: BigInt::ZERO, den: BigUint::from(1_u32) }
    }
}

impl From<i32> for Fraction {
    fn from(x: i32) -> Self {
        Fraction { num: x.into(), den: BigUint::from(1_u32) }
    }
}

impl std::fmt::Debug for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

impl PartialEq for Fraction {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Fraction {}

/// `hash_mpq_class`: of the float.
impl Hash for Fraction {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.to_f64().to_bits().hash(state);
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Fraction {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.den == other.den || self.num.sign() != other.num.sign() {
            return self.num.cmp(&other.num);
        }
        (&self.num * other.signed_den()).cmp(&(&other.num * self.signed_den()))
    }
}

impl Add for &Fraction {
    type Output = Fraction;

    fn add(self, o: &Fraction) -> Fraction {
        if self.den == o.den {
            return Fraction::new(&self.num + &o.num, self.den.clone());
        }
        Fraction::new(&self.num * o.signed_den() + &o.num * self.signed_den(), &self.den * &o.den)
    }
}

impl Neg for &Fraction {
    type Output = Fraction;

    fn neg(self) -> Fraction {
        Fraction { num: -&self.num, den: self.den.clone() }
    }
}

impl Sub for &Fraction {
    type Output = Fraction;

    fn sub(self, o: &Fraction) -> Fraction {
        self + &-o
    }
}

impl Mul for &Fraction {
    type Output = Fraction;

    fn mul(self, o: &Fraction) -> Fraction {
        Fraction::new(&self.num * &o.num, &self.den * &o.den)
    }
}

/// By zero it gives 0 (the original's library stops the program; callers check first).
impl Div for &Fraction {
    type Output = Fraction;

    fn div(self, o: &Fraction) -> Fraction {
        if o.is_zero() {
            return Fraction::default();
        }
        let num = &self.num * o.signed_den();
        let num = if o.num.sign() == Sign::Minus { -num } else { num };
        Fraction::new(num, &self.den * o.num.magnitude())
    }
}

/// The same operators on values.
macro_rules! by_value {
    ($($op:ident $f:ident)*) => {
        $(impl $op for Fraction {
            type Output = Fraction;

            fn $f(self, o: Fraction) -> Fraction {
                $op::$f(&self, &o)
            }
        })*
    };
}

by_value!(Add add Sub sub Mul mul Div div);

/// `mpq2`.
pub type Fraction2 = [Fraction; 2];
/// `mpq3`.
pub type Fraction3 = [Fraction; 3];

/// A place made of floats.
#[must_use]
pub fn fractions<const N: usize>(co: [f64; N]) -> [Fraction; N] {
    co.map(Fraction::from_f64)
}

/// `a - b`.
#[must_use]
pub fn sub3([ax, ay, az]: &Fraction3, [bx, by, bz]: &Fraction3) -> Fraction3 {
    [ax - bx, ay - by, az - bz]
}

/// `math::dot`.
#[must_use]
pub fn dot3([ax, ay, az]: &Fraction3, [bx, by, bz]: &Fraction3) -> Fraction {
    &(&(ax * bx) + &(ay * by)) + &(az * bz)
}

/// `math::cross`.
#[must_use]
pub fn cross3([ax, ay, az]: &Fraction3, [bx, by, bz]: &Fraction3) -> Fraction3 {
    [&(ay * bz) - &(az * by), &(az * bx) - &(ax * bz), &(ax * by) - &(ay * bx)]
}

/// `orient2d` of `mpq2`: greater when the three go counter-clockwise.
#[must_use]
pub fn orient2d([ax, ay]: &Fraction2, [bx, by]: &Fraction2, [cx, cy]: &Fraction2) -> Ordering {
    (&(ax - cx) * &(by - cy)).cmp(&(&(ay - cy) * &(bx - cx)))
}

/// `incircle` of `mpq2`.
#[must_use]
pub fn incircle(a: &Fraction2, b: &Fraction2, c: &Fraction2, [dx, dy]: &Fraction2) -> Ordering {
    let from_d = |[x, y]: &Fraction2| (x - dx, y - dy);
    let ((adx, ady), (bdx, bdy), (cdx, cdy)) = (from_d(a), from_d(b), from_d(c));
    let lift = |x: &Fraction, y: &Fraction| &(x * x) + &(y * y);
    let cross = |ax: &Fraction, ay: &Fraction, bx: &Fraction, by: &Fraction| &(ax * by) - &(bx * ay);
    let det = &lift(&adx, &ady) * &cross(&bdx, &bdy, &cdx, &cdy);
    let det = &det + &(&lift(&bdx, &bdy) * &cross(&cdx, &cdy, &adx, &ady));
    (&det + &(&lift(&cdx, &cdy) * &cross(&adx, &ady, &bdx, &bdy))).sign()
}

/// `orient3d` of `mpq3`: greater when `d` is below the plane through the others, which go counter-clockwise
/// seen from above.
#[must_use]
pub fn orient3d(a: &Fraction3, b: &Fraction3, c: &Fraction3, d: &Fraction3) -> Ordering {
    dot3(&sub3(a, d), &cross3(&sub3(b, d), &sub3(c, d))).sign()
}

/// How far off a float result may be, as a multiple of the largest the parts could have added up to
/// (`index * DBL_EPSILON` in the original's filters).
fn filtered(value: f64, supremum: f64, index: f64) -> Option<Ordering> {
    let sure = value.abs() > supremum * index * f64::EPSILON;
    sure.then(|| value.partial_cmp(&0.0).unwrap_or(Ordering::Equal))
}

// In floats first, exactly only where these can't tell.
impl Number for Fraction {
    const EXACT: bool = true;

    fn from_f64(x: f64) -> Self {
        Fraction::from_f64(x)
    }

    fn to_f64(&self) -> f64 {
        Fraction::to_f64(self)
    }

    fn orient2d(a: &Co<Self>, b: &Co<Self>, c: &Co<Self>) -> Ordering {
        let ([ax, ay], [bx, by], [cx, cy]) = (a.approx, b.approx, c.approx);
        let det = (ax - cx) * (by - cy) - (ay - cy) * (bx - cx);
        let sum = |a: f64, b: f64| a.abs() + b.abs();
        let supremum = sum(ax, cx) * sum(by, cy) + sum(ay, cy) * sum(bx, cx);
        filtered(det, supremum, 6.0).unwrap_or_else(|| orient2d(&a.exact, &b.exact, &c.exact))
    }

    fn incircle(a: &Co<Self>, b: &Co<Self>, c: &Co<Self>, d: &Co<Self>) -> Ordering {
        let det = |from_d: &dyn Fn(f64, f64) -> f64, minus: f64| {
            let [(adx, ady), (bdx, bdy), (cdx, cdy)] = [a, b, c].map(|p| {
                let ([x, y], [dx, dy]) = (p.approx, d.approx);
                (from_d(x, dx), from_d(y, dy))
            });
            let alift = adx * adx + ady * ady;
            let blift = bdx * bdx + bdy * bdy;
            let clift = cdx * cdx + cdy * cdy;
            alift * (bdx * cdy + minus * (cdx * bdy))
                + blift * (cdx * ady + minus * (adx * cdy))
                + clift * (adx * bdy + minus * (bdx * ady))
        };
        let value = det(&|x, d| x - d, -1.0);
        let supremum = det(&|x, d| x.abs() + d.abs(), 1.0);
        filtered(value, supremum, 14.0).unwrap_or_else(|| incircle(&a.exact, &b.exact, &c.exact, &d.exact))
    }

    fn in_line(a: &Co<Self>, b: &Co<Self>, c: &Co<Self>) -> bool {
        let dot = |from: &Co<Self>, to: &Co<Self>| {
            let part = |i: usize| {
                let at = |p: &Co<Self>| p.approx.get(i).copied().unwrap_or(0.0);
                let value = (at(to) - at(from)) * (at(c) - at(a));
                (value, (at(to).abs() + at(from).abs()) * (at(c).abs() + at(a).abs()))
            };
            let ((x, sup_x), (y, sup_y)) = (part(0), part(1));
            if filtered(x + y, sup_x + sup_y, 6.0) == Some(Ordering::Less) {
                return Ordering::Less;
            }
            let ([ax, ay], [cx, cy]) = (&a.exact, &c.exact);
            let ([fx, fy], [tx, ty]) = (&from.exact, &to.exact);
            (&(&(tx - fx) * &(cx - ax)) + &(&(ty - fy) * &(cy - ay))).sign()
        };
        dot(a, b) != Ordering::Less && dot(b, c) != Ordering::Less
    }

    fn interpolate([ax, ay]: &[Self; 2], [bx, by]: &[Self; 2], t: &Self) -> [Self; 2] {
        let s = &Fraction::from(1) - t;
        [&(ax * &s) + &(bx * t), &(ay * &s) + &(by * t)]
    }

    fn isect_seg_seg(
        [x1, y1]: &[Self; 2],
        [x2, y2]: &[Self; 2],
        [x3, y3]: &[Self; 2],
        [x4, y4]: &[Self; 2],
    ) -> (SegSeg, Self) {
        let cross = |ax: &Self, ay: &Self, bx: &Self, by: &Self| &(ax * by) - &(ay * bx);
        let (dx, dy) = (x2 - x1, y2 - y1);
        let (ex, ey) = (x4 - x3, y4 - y3);
        let div = cross(&dx, &dy, &ex, &ey);
        if div.is_zero() {
            return (SegSeg::Colinear, Self::default());
        }
        let (fx, fy) = (x1 - x3, y1 - y3);
        let lambda = &(&(&fy * &ex) - &(&fx * &ey)) / &div;
        let mu = &(&(&fy * &dx) - &(&fx * &dy)) / &div;
        let (zero, one) = (Self::default(), Fraction::from(1));
        let within = |x: &Self| *x >= zero && *x <= one;
        let end = |x: &Self| *x == zero || *x == one;
        let kind = if !(within(&lambda) && within(&mu)) {
            SegSeg::None
        } else if end(&lambda) || end(&mu) {
            SegSeg::Exact
        } else {
            SegSeg::Cross
        };
        (kind, lambda)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delaunay_2d::{CDT_NO_ORIG_IDS, CdtInput, CdtOutput, delaunay_2d_calc};
    use crate::offset_indices::OffsetIndices;

    const FLOATS: [f64; 12] =
        [0.0, 1.0, -1.0, 0.1, -3.75, 1e300, -1e300, 5e-324, 2.2250738585072014e-308, 1e-310, 123_456_789.125, f64::MAX];

    #[test]
    fn floats_go_there_and_back() {
        for x in FLOATS {
            assert_eq!(Fraction::from_f64(x).to_f64(), x, "{x}");
            for y in FLOATS {
                let (a, b) = (Fraction::from_f64(x), Fraction::from_f64(y));
                assert_eq!(a.cmp(&b), x.partial_cmp(&y).unwrap(), "{x} {y}");
                assert_eq!(&(&a + &b) - &b, a);
                if y != 0.0 {
                    assert_eq!(&(&a / &b) * &b, a);
                    assert_eq!((&a / &b).sign(), (x * y.signum()).partial_cmp(&0.0).unwrap());
                }
            }
        }
        assert!(Fraction::from_f64(f64::NAN).is_zero() && Fraction::from_f64(f64::INFINITY).is_zero());
        assert!((&Fraction::from(1) / &Fraction::from(0)).is_zero());
    }

    /// Cut off, not rounded: a third is the same in both, a tenth is rounded up by the processor.
    #[test]
    fn floats_are_cut_off() {
        let part = |a: i32, b: i32| (&Fraction::from(a) / &Fraction::from(b)).to_f64();
        assert_eq!(part(1, 3), 1.0 / 3.0);
        assert_eq!(part(1, 10), 0.1_f64.next_down());
        assert_eq!(part(-1, 10), -(0.1_f64.next_down()));
        for (a, b) in (1..60).flat_map(|a| (1..60).map(move |b| (a, b))) {
            let (cut, rounded) = (part(a, b), f64::from(a) / f64::from(b));
            assert!(cut == rounded || cut == rounded.next_down(), "{a}/{b}");
            assert!(Fraction::from_f64(cut) <= &Fraction::from(a) / &Fraction::from(b));
        }
    }

    #[test]
    fn long_fractions_are_shortened() {
        let third = &Fraction::from(1) / &Fraction::from(3);
        let mut x = third.clone();
        for _ in 0..3000 {
            x = &(&x * &third) * &Fraction::from(3);
        }
        assert_eq!(x, third);
        assert!(x.den.bits() <= LONG);
    }

    /// The predicates agree with the robust ones on floats, also where rounding would be wrong.
    #[test]
    fn predicates_are_exact() {
        let mut seed = 9_u32;
        let mut number = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            // Many on a grid or next to it.
            let off = if seed >> 20 & 7 == 0 { f64::EPSILON } else { 0.0 };
            f64::from(seed >> 8 & 7) + off
        };
        let mut straight = 0;
        for _ in 0..6000 {
            let p: [Co<Fraction>; 4] = std::array::from_fn(|_| {
                let approx = [number(), number()];
                Co { exact: fractions(approx), approx }
            });
            let q = p.clone().map(|p| Co { exact: p.approx, approx: p.approx });
            let [a, b, c, d] = &p;
            let [e, f, g, h] = &q;
            let turn = Fraction::orient2d(a, b, c);
            assert_eq!(turn, f64::orient2d(e, f, g));
            assert_eq!(turn, orient2d(&a.exact, &b.exact, &c.exact));
            assert_eq!(Fraction::incircle(a, b, c, d), f64::incircle(e, f, g, h));
            if turn == Ordering::Equal {
                straight += 1;
                assert_eq!(Fraction::in_line(a, b, c), f64::in_line(e, f, g));
            }
        }
        assert!(straight > 100);
        let at = |x: f64, y: f64, z: f64| fractions([x, y, z]);
        let (a, b, c) = (at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0), at(0.0, 1.0, 0.0));
        assert_eq!(orient3d(&a, &b, &c, &at(0.3, 0.3, -1e-300)), Ordering::Greater);
        assert_eq!(orient3d(&a, &b, &c, &at(0.3, 0.3, 1e-300)), Ordering::Less);
        assert_eq!(orient3d(&a, &b, &c, &at(0.3, 0.3, 0.0)), Ordering::Equal);
        let up = cross3(&sub3(&b, &a), &sub3(&c, &a));
        assert_eq!((dot3(&up, &up), up), (1.into(), at(0.0, 0.0, 1.0)));
    }

    /// Lines that cross at a third, which no float is.
    #[test]
    fn exact_triangulation() {
        let co = [[0.0, 0.0], [3.0, 1.0], [0.0, 1.0], [3.0, 0.0], [1.0, -1.0], [1.0, 2.0]].map(fractions);
        let input = CdtInput {
            verts: &co,
            edges: &[[0, 1], [2, 3], [4, 5]],
            faces: OffsetIndices::new(&[0]),
            face_verts: &[],
            epsilon: Fraction::default(),
            needed_ids: CDT_NO_ORIG_IDS,
        };
        let r = delaunay_2d_calc(&input, CdtOutput::Full);
        let third = |n: i32| &Fraction::from(n) / &Fraction::from(3);
        assert_eq!(r.verts.len(), 9);
        for want in [[1.into(), third(1)], [1.into(), third(2)], [(&third(9) / &2.into()), (&third(3) / &2.into())]] {
            assert!(r.verts.contains(&want), "{want:?}");
        }
    }
}
