// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Peak memory of a process (the most of its memory that was ever resident), for `bench`:
//! measured the same way for both programs, on their whole process.

#![allow(unsafe_code)]

/// Peak resident memory of a child process, in bytes. Call after it exited, before `child` is
/// dropped (the handle keeps the finished process's counters).
#[cfg(windows)]
#[must_use]
pub fn peak_of_child(child: &std::process::Child) -> Option<u64> {
    use std::os::windows::io::AsRawHandle;
    peak_of_handle(child.as_raw_handle())
}

/// Peak resident memory of this process, in bytes.
#[cfg(windows)]
#[must_use]
pub fn peak_of_self() -> Option<u64> {
    // SAFETY: `GetCurrentProcess` takes no arguments and returns a pseudo-handle that is always
    // valid for the calling process and needs no closing.
    let handle = unsafe { windows_sys::Win32::System::Threading::GetCurrentProcess() };
    peak_of_handle(handle)
}

#[cfg(windows)]
fn peak_of_handle(handle: windows_sys::Win32::Foundation::HANDLE) -> Option<u64> {
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    let mut counters =
        PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    // SAFETY: `handle` is a process handle owned by the caller for the whole call (a child's
    // handle held by its `Child`, or the current-process pseudo-handle); `counters` is a live,
    // writable struct and `cb` is its exact size, as the function requires.
    let ok = unsafe { GetProcessMemoryInfo(handle, &mut counters, counters.cb) };
    (ok != 0).then_some(counters.PeakWorkingSetSize as u64)
}

#[cfg(not(windows))]
#[must_use]
pub fn peak_of_child(_child: &std::process::Child) -> Option<u64> {
    None
}

#[cfg(not(windows))]
#[must_use]
pub fn peak_of_self() -> Option<u64> {
    None
}
