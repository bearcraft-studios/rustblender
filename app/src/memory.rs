// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Peak memory of a process (the most of its memory that was ever resident), for `bench`:
//! measured the same way for both programs, on their whole process.

#![allow(unsafe_code)]

/// Peak resident memory of this process, in bytes.
#[cfg(windows)]
#[must_use]
pub fn peak_of_self() -> Option<u64> {
    // SAFETY: takes no arguments and returns a constant that stands for this process; it is not a
    // handle that has to be closed.
    peak_of_handle(unsafe { windows_sys::Win32::System::Threading::GetCurrentProcess() })
}

#[cfg(not(windows))]
#[must_use]
pub fn peak_of_self() -> Option<u64> {
    None
}

/// Peak resident memory of a child process, in bytes. Call after it exited, before `child` is
/// dropped (the handle keeps the finished process's counters).
#[cfg(windows)]
#[must_use]
pub fn peak_of_child(child: &std::process::Child) -> Option<u64> {
    use std::os::windows::io::AsRawHandle;
    peak_of_handle(child.as_raw_handle())
}

#[cfg(windows)]
fn peak_of_handle(handle: windows_sys::Win32::Foundation::HANDLE) -> Option<u64> {
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    let mut counters =
        PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    // SAFETY: `handle` is a child's process handle, held open by its `Child` for the whole call,
    // or stands for this process;
    // `counters` is a live, writable struct and `cb` is its exact size, as the function requires.
    let ok = unsafe { GetProcessMemoryInfo(handle, &mut counters, counters.cb) };
    (ok != 0).then_some(counters.PeakWorkingSetSize as u64)
}

#[cfg(not(windows))]
#[must_use]
pub fn peak_of_child(_child: &std::process::Child) -> Option<u64> {
    None
}
