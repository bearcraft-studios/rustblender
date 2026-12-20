// SPDX-FileCopyrightText: 2001 Robert Penner. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: BSD-3-Clause
//
// Ported from source/blender/blenlib/intern/easing.cc (v5.3.1).

//! Easing equations: a value at `time` of a move from `begin` by `change` that takes `duration`.

use std::f32::consts::{FRAC_PI_2, PI};

/// `powf(2, x)`. The base is hidden from the compiler, which would call `exp2f` instead: that one
/// rounds differently in the last bit.
#[inline]
fn pow2(x: f32) -> f32 {
    std::hint::black_box(2.0f32).powf(x)
}

#[must_use]
pub fn back_ease_in(mut time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    time /= duration;
    change * time * time * ((overshoot + 1.0) * time - overshoot) + begin
}

#[must_use]
pub fn back_ease_out(mut time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    time = time / duration - 1.0;
    change * (time * time * ((overshoot + 1.0) * time + overshoot) + 1.0) + begin
}

#[must_use]
pub fn back_ease_in_out(mut time: f32, begin: f32, change: f32, duration: f32, mut overshoot: f32) -> f32 {
    overshoot *= 1.525;
    time /= duration / 2.0;
    if time < 1.0 {
        return change / 2.0 * (time * time * ((overshoot + 1.0) * time - overshoot)) + begin;
    }
    time -= 2.0;
    change / 2.0 * (time * time * ((overshoot + 1.0) * time + overshoot) + 2.0) + begin
}

#[must_use]
pub fn bounce_ease_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration;
    if time < 1.0 / 2.75 {
        return change * (7.5625 * time * time) + begin;
    }
    if time < 2.0 / 2.75 {
        time -= 1.5 / 2.75;
        return change * ((7.5625 * time) * time + 0.75) + begin;
    }
    if time < 2.5 / 2.75 {
        time -= 2.25 / 2.75;
        return change * ((7.5625 * time) * time + 0.9375) + begin;
    }
    time -= 2.625 / 2.75;
    change * ((7.5625 * time) * time + 0.984_375) + begin
}

#[must_use]
pub fn bounce_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change - bounce_ease_out(duration - time, 0.0, change, duration) + begin
}

#[must_use]
pub fn bounce_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time < duration / 2.0 {
        return bounce_ease_in(time * 2.0, 0.0, change, duration) * 0.5 + begin;
    }
    bounce_ease_out(time * 2.0 - duration, 0.0, change, duration) * 0.5 + change * 0.5 + begin
}

#[must_use]
pub fn circ_ease_in(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration;
    -change * ((1.0 - time * time).sqrt() - 1.0) + begin
}

#[must_use]
pub fn circ_ease_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time = time / duration - 1.0;
    change * (1.0 - time * time).sqrt() + begin
}

#[must_use]
pub fn circ_ease_in_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration / 2.0;
    if time < 1.0 {
        return -change / 2.0 * ((1.0 - time * time).sqrt() - 1.0) + begin;
    }
    time -= 2.0;
    change / 2.0 * ((1.0 - time * time).sqrt() + 1.0) + begin
}

#[must_use]
pub fn cubic_ease_in(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration;
    change * time * time * time + begin
}

#[must_use]
pub fn cubic_ease_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time = time / duration - 1.0;
    change * (time * time * time + 1.0) + begin
}

#[must_use]
pub fn cubic_ease_in_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration / 2.0;
    if time < 1.0 {
        return change / 2.0 * time * time * time + begin;
    }
    time -= 2.0;
    change / 2.0 * (time * time * time + 2.0) + begin
}

/// When the amplitude is less than the change, `f` needs to be blended when we're close to the
/// crossing point (in time), else we get an ugly sharp falloff.
fn elastic_blend(time: f32, change: f32, duration: f32, amplitude: f32, s: f32, mut f: f32) -> f32 {
    if change != 0.0 {
        // Looks like a magic number, but this is a part of the sine curve we need to blend from.
        let t = s.abs();
        if amplitude != 0.0 {
            f *= amplitude / change.abs();
        } else {
            f = 0.0;
        }

        if (time * duration).abs() < t {
            let l = (time * duration).abs() / t;
            f = (f * l) + (1.0 - l);
        }
    }
    f
}

/// What the three elastic curves share: the phase `s`, the factor `f` and the amplitude to use.
fn elastic_setup(time: f32, change: f32, duration: f32, amplitude: f32, period: f32) -> (f32, f32, f32) {
    if amplitude == 0.0 || amplitude < change.abs() {
        let s = period / 4.0;
        (s, elastic_blend(time, change, duration, amplitude, s, 1.0), change)
    } else {
        (period / (2.0 * PI) * (change / amplitude).asin(), 1.0, amplitude)
    }
}

fn elastic_wave(time: f32, duration: f32, s: f32, amplitude: f32, period: f32) -> f32 {
    amplitude * pow2(10.0 * time) * ((time * duration - s) * (2.0 * PI) / period).sin()
}

#[must_use]
pub fn elastic_ease_in(mut time: f32, begin: f32, change: f32, duration: f32, amplitude: f32, mut period: f32) -> f32 {
    if time == 0.0 {
        return begin;
    }
    time /= duration;
    if time == 1.0 {
        return begin + change;
    }
    time -= 1.0;
    if period == 0.0 {
        period = duration * 0.3;
    }
    let (s, f, amplitude) = elastic_setup(time, change, duration, amplitude, period);
    (-f * elastic_wave(time, duration, s, amplitude, period)) + begin
}

#[must_use]
pub fn elastic_ease_out(mut time: f32, begin: f32, change: f32, duration: f32, amplitude: f32, mut period: f32) -> f32 {
    if time == 0.0 {
        return begin;
    }
    time /= duration;
    if time == 1.0 {
        return begin + change;
    }
    time = -time;
    if period == 0.0 {
        period = duration * 0.3;
    }
    let (s, f, amplitude) = elastic_setup(time, change, duration, amplitude, period);
    (f * elastic_wave(time, duration, s, amplitude, period)) + change + begin
}

#[must_use]
pub fn elastic_ease_in_out(
    mut time: f32,
    begin: f32,
    change: f32,
    duration: f32,
    amplitude: f32,
    mut period: f32,
) -> f32 {
    if time == 0.0 {
        return begin;
    }
    time /= duration / 2.0;
    if time == 2.0 {
        return begin + change;
    }
    time -= 1.0;
    if period == 0.0 {
        period = duration * (0.3 * 1.5);
    }
    let (s, mut f, amplitude) = elastic_setup(time, change, duration, amplitude, period);
    if time < 0.0 {
        f *= -0.5;
        return (f * elastic_wave(time, duration, s, amplitude, period)) + begin;
    }
    time = -time;
    f *= 0.5;
    (f * elastic_wave(time, duration, s, amplitude, period)) + change + begin
}

/// 2^(-10).
const POW_MIN: f32 = 0.000_976_562_5;
const POW_SCALE: f32 = 1.0 / (1.0 - 0.000_976_562_5);

#[must_use]
pub fn expo_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time == 0.0 {
        return begin;
    }
    change * (pow2(10.0 * (time / duration - 1.0)) - POW_MIN) * POW_SCALE + begin
}

#[must_use]
pub fn expo_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time == 0.0 {
        return begin;
    }
    change * (1.0 - (pow2(-10.0 * time / duration) - POW_MIN) * POW_SCALE) + begin
}

#[must_use]
pub fn expo_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let duration_half = duration / 2.0;
    let change_half = change / 2.0;
    if time <= duration_half {
        return expo_ease_in(time, begin, change_half, duration_half);
    }
    expo_ease_out(time - duration_half, begin + change_half, change_half, duration_half)
}

#[must_use]
pub fn linear_ease(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change * time / duration + begin
}

#[must_use]
pub fn quad_ease_in(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration;
    change * time * time + begin
}

#[must_use]
pub fn quad_ease_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration;
    -change * time * (time - 2.0) + begin
}

#[must_use]
pub fn quad_ease_in_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration / 2.0;
    if time < 1.0 {
        return change / 2.0 * time * time + begin;
    }
    time -= 1.0;
    -change / 2.0 * (time * (time - 2.0) - 1.0) + begin
}

#[must_use]
pub fn quart_ease_in(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration;
    change * time * time * time * time + begin
}

#[must_use]
pub fn quart_ease_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time = time / duration - 1.0;
    -change * (time * time * time * time - 1.0) + begin
}

#[must_use]
pub fn quart_ease_in_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration / 2.0;
    if time < 1.0 {
        return change / 2.0 * time * time * time * time + begin;
    }
    time -= 2.0;
    -change / 2.0 * (time * time * time * time - 2.0) + begin
}

#[must_use]
pub fn quint_ease_in(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration;
    change * time * time * time * time * time + begin
}

#[must_use]
pub fn quint_ease_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time = time / duration - 1.0;
    change * (time * time * time * time * time + 1.0) + begin
}

#[must_use]
pub fn quint_ease_in_out(mut time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    time /= duration / 2.0;
    if time < 1.0 {
        return change / 2.0 * time * time * time * time * time + begin;
    }
    time -= 2.0;
    change / 2.0 * (time * time * time * time * time + 2.0) + begin
}

#[must_use]
pub fn sine_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    -change * (time / duration * FRAC_PI_2).cos() + change + begin
}

#[must_use]
pub fn sine_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change * (time / duration * FRAC_PI_2).sin() + begin
}

#[must_use]
pub fn sine_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    -change / 2.0 * ((PI * time / duration).cos() - 1.0) + begin
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every curve starts at `begin` and ends at `begin + change`.
    #[test]
    fn ends() {
        type Ease = fn(f32, f32, f32, f32) -> f32;
        let curves: &[(&str, Ease)] = &[
            ("back in", |t, b, c, d| back_ease_in(t, b, c, d, 1.7)),
            ("back out", |t, b, c, d| back_ease_out(t, b, c, d, 1.7)),
            ("back in out", |t, b, c, d| back_ease_in_out(t, b, c, d, 1.7)),
            ("bounce in", bounce_ease_in),
            ("bounce out", bounce_ease_out),
            ("bounce in out", bounce_ease_in_out),
            ("circ in", circ_ease_in),
            ("circ out", circ_ease_out),
            ("circ in out", circ_ease_in_out),
            ("cubic in", cubic_ease_in),
            ("cubic out", cubic_ease_out),
            ("cubic in out", cubic_ease_in_out),
            ("elastic in", |t, b, c, d| elastic_ease_in(t, b, c, d, 4.0, 3.0)),
            ("elastic out", |t, b, c, d| elastic_ease_out(t, b, c, d, 0.5, 0.0)),
            ("elastic in out", |t, b, c, d| elastic_ease_in_out(t, b, c, d, 0.0, 3.0)),
            ("expo in", expo_ease_in),
            ("expo out", expo_ease_out),
            ("expo in out", expo_ease_in_out),
            ("linear", linear_ease),
            ("quad in", quad_ease_in),
            ("quad out", quad_ease_out),
            ("quad in out", quad_ease_in_out),
            ("quart in", quart_ease_in),
            ("quart out", quart_ease_out),
            ("quart in out", quart_ease_in_out),
            ("quint in", quint_ease_in),
            ("quint out", quint_ease_out),
            ("quint in out", quint_ease_in_out),
            ("sine in", sine_ease_in),
            ("sine out", sine_ease_out),
            ("sine in out", sine_ease_in_out),
        ];
        for (name, f) in curves {
            assert!((f(0.0, 2.0, 3.0, 10.0) - 2.0).abs() < 1e-5, "{name} at its start");
            assert!((f(10.0, 2.0, 3.0, 10.0) - 5.0).abs() < 1e-5, "{name} at its end");
        }
    }
}
