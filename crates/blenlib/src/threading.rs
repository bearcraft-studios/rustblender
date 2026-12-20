// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Parallel loops with the rule of the original's `threading::parallel_for`: work no bigger than
//! one grain runs on the calling thread. Waking the thread pool costs more than a small mesh's
//! whole calculation, and a file can hold ten thousand small meshes.

use rayon::prelude::*;
use std::ops::Range;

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

/// `threading::parallel_for` over ranges: `f` gets pieces of `0..n` of at most `grain` each; in
/// parallel when there is more than one.
pub fn parallel_for_range(n: usize, grain: usize, f: impl Fn(Range<usize>) + Sync + Send) {
    let grain = grain.max(1);
    parallel_for(n.div_ceil(grain), 1, |i| f(i * grain..((i + 1) * grain).min(n)));
}

/// `threading::parallel_reduce`: `f` folds a piece of `0..n` into a value that starts as
/// `identity`, `reduce` joins two of them, in order.
pub fn parallel_reduce<T: Send + Sync + Clone>(
    n: usize,
    grain: usize,
    identity: T,
    f: impl Fn(Range<usize>, T) -> T + Sync + Send,
    reduce: impl Fn(T, T) -> T + Sync + Send,
) -> T {
    if n <= grain {
        return if n == 0 { identity } else { f(0..n, identity) };
    }
    let grain = grain.max(1);
    (0..n.div_ceil(grain))
        .into_par_iter()
        .map(|i| f(i * grain..((i + 1) * grain).min(n), identity.clone()))
        .reduce(|| identity.clone(), reduce)
}

/// `threading::parallel_invoke`.
pub fn parallel_invoke<A: Send, B: Send>(a: impl FnOnce() -> A + Send, b: impl FnOnce() -> B + Send) -> (A, B) {
    rayon::join(a, b)
}

/// `parallel_sort`: not stable, on the calling thread for short lists.
pub fn parallel_sort<T: Ord + Send>(values: &mut [T]) {
    if values.len() <= 4096 { values.sort_unstable() } else { values.par_sort_unstable() }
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

    #[test]
    fn ranges_cover_everything_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        for n in [0, 1, 100, 1000, 12_345] {
            let seen = AtomicUsize::new(0);
            parallel_for_range(n, 100, |r| {
                assert!(r.len() <= 100);
                seen.fetch_add(r.sum::<usize>() + 1, Ordering::Relaxed);
            });
            assert_eq!(seen.into_inner(), n * n.saturating_sub(1) / 2 + n.div_ceil(100));
            let sum = parallel_reduce(n, 100, 0, |r, s| s + r.sum::<usize>(), |a, b| a + b);
            assert_eq!(sum, n * n.saturating_sub(1) / 2);
            let mut v: Vec<usize> = (0..n).rev().collect();
            parallel_sort(&mut v);
            assert!(v.into_iter().eq(0..n));
        }
        assert_eq!(parallel_invoke(|| 1, || "b"), (1, "b"));
    }
}
