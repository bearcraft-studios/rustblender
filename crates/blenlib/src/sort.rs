// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/sort.cc (v5.3.1).

//! The original's quick sort. It doesn't keep the order of equal values, and some results depend
//! on where it leaves them.

use std::cmp::Ordering;

/// Straight insertion.
fn insertion<T>(a: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    for m in 1..a.len() {
        let mut l = m;
        while l > 0 && at(a, l - 1, l, cmp) == Ordering::Greater {
            a.swap(l, l - 1);
            l -= 1;
        }
    }
}

/// Compares the values at `i` and `j`.
fn at<T>(a: &[T], i: usize, j: usize, cmp: &mut impl FnMut(&T, &T) -> Ordering) -> Ordering {
    match (a.get(i), a.get(j)) {
        (Some(x), Some(y)) => cmp(x, y),
        _ => Ordering::Equal,
    }
}

/// `med3`: the place of the middle one of three.
fn med3<T>(v: &[T], a: usize, b: usize, c: usize, cmp: &mut impl FnMut(&T, &T) -> Ordering) -> usize {
    if at(v, a, b, cmp) == Ordering::Less {
        if at(v, b, c, cmp) == Ordering::Less {
            b
        } else if at(v, a, c, cmp) == Ordering::Less {
            c
        } else {
            a
        }
    } else if at(v, b, c, cmp) == Ordering::Greater {
        b
    } else if at(v, a, c, cmp) == Ordering::Less {
        a
    } else {
        c
    }
}

/// `BLI_qsort_r` (Bentley and McIlroy's, as in the BSD C library).
pub fn qsort_r<T>(mut a: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    loop {
        let n = a.len();
        if n < 7 {
            return insertion(a, cmp);
        }
        let mut m = n / 2;
        if n > 7 {
            let (mut l, mut h) = (0, n - 1);
            if n > 40 {
                let d = n / 8;
                l = med3(a, l, l + d, l + 2 * d, cmp);
                m = med3(a, m - d, m, m + d, cmp);
                h = med3(a, h - 2 * d, h - d, h, cmp);
            }
            m = med3(a, l, m, h, cmp);
        }
        a.swap(0, m);
        // Equal ones go to both ends: `..pa` and `pd + 1..`.
        let (mut pa, mut pb, mut pc, mut pd) = (1, 1, n - 1, n - 1);
        let mut swapped = false;
        loop {
            while pb <= pc {
                match at(a, pb, 0, cmp) {
                    Ordering::Greater => break,
                    Ordering::Equal => {
                        swapped = true;
                        a.swap(pa, pb);
                        pa += 1;
                    }
                    Ordering::Less => {}
                }
                pb += 1;
            }
            while pb <= pc {
                match at(a, pc, 0, cmp) {
                    Ordering::Less => break,
                    Ordering::Equal => {
                        swapped = true;
                        a.swap(pc, pd);
                        pd -= 1;
                    }
                    Ordering::Greater => {}
                }
                pc -= 1;
            }
            if pb > pc {
                break;
            }
            a.swap(pb, pc);
            swapped = true;
            pb += 1;
            pc -= 1;
        }
        if !swapped {
            return insertion(a, cmp);
        }
        // The equal ones to the middle.
        let r = pa.min(pb - pa);
        (0..r).for_each(|i| a.swap(i, pb - r + i));
        let r = (pd - pc).min(n - 1 - pd);
        (0..r).for_each(|i| a.swap(pb + i, n - r + i));
        let (below, above) = (pb - pa, pd - pc);
        if below > 1
            && let Some(part) = a.get_mut(..below)
        {
            qsort_r(part, cmp);
        }
        if above <= 1 {
            return;
        }
        a = a.get_mut(n - above..).unwrap_or_default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_sorts() {
        let mut seed = 1_u32;
        for n in 0..300_usize {
            for spread in [3, 50, 1 << 20] {
                let mut v: Vec<(u32, usize)> = (0..n)
                    .map(|i| {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        ((seed >> 8) % spread, i)
                    })
                    .collect();
                let mut want = v.clone();
                qsort_r(&mut v, &mut |a, b| a.0.cmp(&b.0));
                assert!(v.is_sorted_by_key(|x| x.0), "{n} {spread}");
                want.sort_unstable();
                v.sort_unstable();
                assert_eq!(v, want);
            }
        }
    }
}
