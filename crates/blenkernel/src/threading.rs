// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Parallel loops with the rule of the original's `threading::parallel_for`: work no bigger than
//! one grain runs on the calling thread. Waking the thread pool costs more than a small mesh's
//! whole calculation, and a file can hold ten thousand small meshes.

use rayon::prelude::*;

/// `f(0), f(1), ..., f(n - 1)` in order; in parallel, at least `grain` per task, when `n` is
/// bigger than `grain`.
pub fn parallel_map<T: Send>(n: usize, grain: usize, f: impl Fn(usize) -> T + Sync + Send) -> Vec<T> {
    if n <= grain { (0..n).map(f).collect() } else { (0..n).into_par_iter().with_min_len(grain).map(f).collect() }
}

/// Runs `f(0)`, ..., `f(n - 1)`; in parallel, at least `grain` per task, when `n` is bigger.
pub fn parallel_for(n: usize, grain: usize, f: impl Fn(usize) + Sync + Send) {
    if n <= grain {
        (0..n).for_each(f);
    } else {
        (0..n).into_par_iter().with_min_len(grain).for_each(f);
    }
}

/// Runs `f` on every block of work; in parallel when there is more than one.
pub fn parallel_blocks<B: Send>(blocks: Vec<B>, f: impl Fn(B) + Sync + Send) {
    if blocks.len() <= 1 {
        blocks.into_iter().for_each(f);
    } else {
        blocks.into_par_iter().for_each(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::current;

    #[test]
    fn small_work_stays_on_the_calling_thread() {
        let here = current().id();
        assert!(parallel_map(1024, 1024, |_| current().id()).iter().all(|&t| t == here));
        parallel_blocks(vec![0], |_| assert_eq!(current().id(), here));
        // Work of several grains goes to the pool, which this thread is not in. (Less than two
        // grains cannot be split, so it stays too.)
        assert!(parallel_map(64 * 1024, 1024, |_| current().id()).iter().all(|&t| t != here));
    }

    #[test]
    fn results_keep_their_order() {
        for n in [0, 1, 7, 1024, 1025, 50_000] {
            assert_eq!(parallel_map(n, 1024, |i| i * 3), (0..n).map(|i| i * 3).collect::<Vec<_>>());
        }
    }
}
