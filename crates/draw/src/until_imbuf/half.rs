// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! 16-bit floats.

#[must_use]
pub fn half_to_float(h: u16) -> f32 {
    let sign = u32::from(h & 0x8000) << 16;
    let exp = u32::from(h >> 10) & 0x1f;
    let man = u32::from(h) & 0x3ff;
    match (exp, man) {
        (0, 0) => f32::from_bits(sign),
        // Denormal: man * 2^-24.
        (0, _) => f32::from_bits(sign | (man as f32 * f32::from_bits(0x3380_0000)).to_bits()),
        (31, _) => f32::from_bits(sign | 0x7f80_0000 | (man << 13)),
        _ => f32::from_bits(sign | ((exp + 112) << 23) | (man << 13)),
    }
}

/// Rounds to nearest, ties to even, as the hardware does.
#[must_use]
pub fn float_to_half(f: f32) -> u16 {
    let bits = f.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let abs = bits & 0x7fff_ffff;
    if abs >= 0x7f80_0000 {
        return sign | 0x7c00 | if abs > 0x7f80_0000 { 0x200 | ((abs >> 13) & 0x3ff) as u16 } else { 0 };
    }
    if abs >= 0x477f_f000 {
        return sign | 0x7c00;
    }
    if abs < 0x3880_0000 {
        // Below the smallest normal half: a multiple of 2^-24.
        let scaled = f32::from_bits(abs) * 16_777_216.0;
        return sign | scaled.round_ties_even() as u16;
    }
    let base = (abs >> 13) - (112 << 10);
    let rest = abs & 0x1fff;
    let up = rest > 0x1000 || (rest == 0x1000 && base & 1 == 1);
    sign | (base + u32::from(up)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_half_survives_the_round_trip() {
        for h in 0..=u16::MAX {
            let f = half_to_float(h);
            if f.is_nan() {
                assert!(half_to_float(float_to_half(f)).is_nan());
            } else {
                assert_eq!(float_to_half(f), h, "{f}");
            }
        }
        assert_eq!(float_to_half(1.0), 0x3c00);
        assert_eq!(float_to_half(65_520.0), 0x7c00);
        assert_eq!(float_to_half(65_519.0), 0x7bff);
        // Halfway between two halves: to the even one.
        assert_eq!(float_to_half(1.0 + 1.0 / 2048.0), 0x3c00);
        assert_eq!(float_to_half(1.0 + 3.0 / 2048.0), 0x3c02);
    }
}
