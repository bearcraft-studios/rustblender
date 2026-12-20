// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/timecode.cc (v5.3.1).

//! Times as text, in the styles the preferences offer.

use crate::math_base::round_fl_to_int;

/// `eTimecodeStyles`, with the numbers files have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimecodeStyle {
    /// As short as it can be: `MM:SS+FF`, with hours when there are any.
    #[default]
    Minimal = 0,
    /// `(HH:)MM:SS:FF`.
    SmpteMsf = 1,
    /// `HH:MM:SS:FF`.
    SmpteFull = 2,
    /// `(HH:)MM:SS.sss`.
    Milliseconds = 3,
    SecondsOnly = 4,
    /// `HH:MM:SS,sss`, for subtitle files.
    SubRip = 100,
}

impl TimecodeStyle {
    /// From the number in a file; ones that don't exist count as [`Self::SmpteFull`].
    #[must_use]
    pub fn from_dna(v: i64) -> Self {
        match v {
            0 => Self::Minimal,
            1 => Self::SmpteMsf,
            3 => Self::Milliseconds,
            4 => Self::SecondsOnly,
            100 => Self::SubRip,
            _ => Self::SmpteFull,
        }
    }
}

/// `BLI_timecode_string_from_time`. `brevity_level` is how much to leave out: 0 and below have frames or
/// parts of a second (the lower the more digits), above only seconds.
#[must_use]
pub fn timecode_string_from_time(brevity_level: i32, time_seconds: f32, fps: f64, style: TimecodeStyle) -> String {
    let neg = if time_seconds < 0.0 { "-" } else { "" };
    let mut time = time_seconds.abs();
    let (mut hours, mut minutes) = (0, 0);
    if time >= 3600.0 {
        hours = time as i32 / 3600;
        time %= 3600.0;
    }
    if time >= 60.0 {
        minutes = time as i32 / 60;
        time %= 60.0;
    }
    let (seconds, frames) = if brevity_level <= 0 {
        let seconds = time as i32;
        (seconds, round_fl_to_int(((f64::from(time) - f64::from(seconds)) * fps) as f32))
    } else {
        // (May give a 60th second.)
        (round_fl_to_int(time), 0)
    };
    let digits = if brevity_level <= 0 { 1 - brevity_level } else { 1 }.unsigned_abs() as usize;
    match style {
        TimecodeStyle::Minimal => match (brevity_level <= 0, hours != 0, minutes != 0) {
            (true, true, _) => format!("{neg}{hours:02}:{minutes:02}:{seconds:02}+{frames:02}"),
            (true, false, true) => format!("{neg}{minutes:02}:{seconds:02}+{frames:02}"),
            (true, false, false) => format!("{neg}00:{seconds:02}+{frames:02}"),
            (false, true, _) => format!("{neg}{hours:02}:{minutes:02}:{seconds:02}"),
            (false, false, _) => format!("{neg}{minutes:02}:{seconds:02}"),
        },
        TimecodeStyle::SmpteMsf if hours == 0 => format!("{neg}{minutes:02}:{seconds:02}:{frames:02}"),
        TimecodeStyle::SmpteMsf | TimecodeStyle::SmpteFull => {
            format!("{neg}{hours:02}:{minutes:02}:{seconds:02}:{frames:02}")
        }
        TimecodeStyle::Milliseconds => {
            let hours = if hours == 0 { String::new() } else { format!("{hours:02}:") };
            format!("{neg}{hours}{minutes:02}:{time:0width$.digits$}", width = digits + 3)
        }
        TimecodeStyle::SubRip => {
            let ms = round_fl_to_int((time - seconds as f32) * 1000.0);
            format!("{neg}{hours:02}:{minutes:02}:{seconds:02},{ms:0digits$}")
        }
        TimecodeStyle::SecondsOnly => timecode_string_from_time_seconds(brevity_level, time_seconds),
    }
}

/// `BLI_timecode_string_from_time_simple`: `(HH:)MM:SS.hh`, for how long a render took.
#[must_use]
pub fn timecode_string_from_time_simple(time_seconds: f64) -> String {
    let whole = time_seconds as i32;
    let (hr, min, sec) = (whole / 3600, whole / 60 % 60, whole % 60);
    let hun = (time_seconds % 1.0 * 100.0) as i32;
    if hr == 0 { format!("{min:02}:{sec:02}.{hun:02}") } else { format!("{hr:02}:{min:02}:{sec:02}.{hun:02}") }
}

/// `BLI_timecode_string_from_time_seconds`.
#[must_use]
pub fn timecode_string_from_time_seconds(brevity_level: i32, time_seconds: f32) -> String {
    if brevity_level <= 0 {
        let digits = (1 - brevity_level).unsigned_abs() as usize;
        format!("{time_seconds:.digits$}")
    } else {
        round_fl_to_int(time_seconds).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles() {
        use TimecodeStyle::{Milliseconds, Minimal, SecondsOnly, SmpteFull, SmpteMsf, SubRip};
        for (style, brevity, time, want) in [
            (Minimal, 0, 5.5, "00:05+12"),
            (Minimal, 0, 65.0, "01:05+00"),
            (Minimal, 0, 3665.25, "01:01:05+06"),
            (Minimal, 1, 3665.25, "01:01:05"),
            (Minimal, 1, -65.0, "-01:05"),
            (SmpteMsf, 0, 65.5, "01:05:12"),
            (SmpteMsf, 0, 3600.0, "01:00:00:00"),
            (SmpteFull, 0, -1.5, "-00:00:01:12"),
            (Milliseconds, 0, 65.25, "01:05.2"),
            (Milliseconds, -2, 3665.25, "01:01:05.250"),
            (SubRip, -2, 65.25, "00:01:05,250"),
            (SubRip, -2, 1.004, "00:00:01,004"),
            (SecondsOnly, 0, 12.34, "12.3"),
            (SecondsOnly, -1, -12.34, "-12.34"),
            (SecondsOnly, 1, 12.6, "13"),
        ] {
            assert_eq!(timecode_string_from_time(brevity, time, 24.0, style), want, "{style:?} {brevity} {time}");
        }
        assert_eq!(timecode_string_from_time_simple(3725.129), "01:02:05.12");
        assert_eq!(timecode_string_from_time_simple(65.999), "01:05.99");
        for v in [0, 1, 2, 3, 4, 100] {
            assert_eq!(TimecodeStyle::from_dna(v) as i64, v);
        }
    }
}
