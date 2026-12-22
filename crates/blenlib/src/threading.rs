// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Parallel loops with the rule of the original's `threading::parallel_for`: work no bigger than
//! one grain runs on the calling thread. Waking the thread pool costs more than a small mesh's
//! whole calculation, and a file can hold ten thousand small meshes.

use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::cell::Cell;
use std::ops::Range;
use std::sync::OnceLock;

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

thread_local! {
    /// This thread belongs to the pool of [`isolate_task`].
    static IS_ISOLATED: Cell<bool> = const { Cell::new(false) };
}

/// `threading::isolate_task`: runs `f` so that this thread takes up no other task while `f` waits for its
/// own. Whoever holds a lock, or fills a value that others wait for (a `OnceLock`), runs what is parallel
/// in there through this: a thread of rayon's pool that waits for a part of its work takes any other
/// task meanwhile, and that one can want the same lock, which the thread then waits for forever. The same
/// goes for the threads that help with `f`, so it isn't enough to look at the one that holds the lock.
///
/// `f` runs in a pool that nothing else runs in, and this thread sleeps until it is done. That
/// costs the start of a thread (some 0.1 ms): work of one grain goes without.
pub fn isolate_task<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    static POOL: OnceLock<Option<ThreadPool>> = OnceLock::new();
    // Alone in its pool a thread only ever does its own tasks, the newest first.
    if rayon::current_thread_index().is_some() && rayon::current_num_threads() == 1 {
        return f();
    }
    let start = || {
        let builder = ThreadPoolBuilder::new().thread_name(|i| format!("isolated {i}"));
        builder.start_handler(|_| IS_ISOLATED.set(true)).build().ok()
    };
    // One inside another: on one thread, else the threads of this pool could wait for each other in turn.
    let own = if IS_ISOLATED.get() { ThreadPoolBuilder::new().num_threads(1).build().ok() } else { None };
    let Some(pool) = own.as_ref().or_else(|| POOL.get_or_init(start).as_ref()) else { return f() };
    // Another thread asks the pool: rayon lets one of its own take other tasks while it waits for a pool.
    let mut task = Some(f);
    let done = std::thread::scope(|s| {
        let run = || task.take().map(|f| pool.install(f));
        std::thread::Builder::new().spawn_scoped(s, run).ok().map(|t| t.join())
    });
    match (done, task) {
        (Some(Ok(Some(r))), _) => r,
        (Some(Err(panic)), _) => std::panic::resume_unwind(panic),
        // No thread could be started.
        (_, Some(f)) => f(),
        // Can't be: whoever took the task gave its result.
        (_, None) => std::panic::resume_unwind(Box::new("a task without a result")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::mpsc::channel;
    use std::thread::current;
    use std::time::Duration;

    /// Fails when `f` isn't done in a minute.
    fn in_time(f: impl FnOnce() + Send + 'static) {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            f();
            tx.send(()).unwrap();
        });
        rx.recv_timeout(Duration::from_secs(60)).expect("it hangs");
    }

    #[test]
    fn locks_can_be_held_over_isolated_tasks() {
        in_time(|| {
            for threads in [1, 2, 4] {
                let pool = ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
                let sum = Mutex::new(0);
                pool.scope(|s| {
                    for _ in 0..200 {
                        s.spawn(|_| {
                            let mut sum = sum.lock().unwrap();
                            *sum += isolate_task(|| parallel_reduce(4096, 64, 0, |r, s| s + r.len(), |a, b| a + b));
                        });
                    }
                });
                assert_eq!(sum.into_inner().unwrap(), 200 * 4096);
            }
        });
    }

    #[test]
    fn isolated_tasks_in_each_other_end() {
        in_time(|| {
            let inner = OnceLock::new();
            let get = || *inner.get_or_init(|| isolate_task(|| parallel_map(4096, 64, |i| i).len()));
            let sums = parallel_map(64, 1, |_| isolate_task(|| parallel_map(64, 1, |_| get()).len()));
            assert_eq!((sums, get()), (vec![64; 64], 4096));
        });
    }

    #[test]
    fn panics_come_out_of_isolated_tasks() {
        let caught = std::panic::catch_unwind(|| isolate_task(|| assert_eq!(1, 2)));
        assert!(caught.is_err());
    }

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
