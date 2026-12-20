// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/string_search.cc and BLI_string_search.hh (v5.3.1), with
// the tests of tests/BLI_string_search_test.cc.

//! The search of menus and lists: finds items by the starts of their words, by initials, or with a few
//! letters wrong, and puts the best first.

use crate::threading::parallel_map;
use std::cmp::Ordering;
use std::collections::HashMap;

/// `UI_MENU_ARROW_SEP`: stands between a menu's name and what is in it.
pub const UI_MENU_ARROW_SEP: char = '\u{25b8}';

/// `damerau_levenshtein_distance`: how many letters to take away, put in, change or swap with the next one
/// to make `a` out of `b`.
#[must_use]
pub fn damerau_levenshtein_distance(a: &str, b: &str) -> i32 {
    let b: Vec<char> = b.chars().collect();
    distance(a.chars(), &b)
}

fn distance(a: impl Iterator<Item = char>, b: &[char]) -> i32 {
    // The rows for the letters of `a` before the last one, up to it, and with this one.
    let mut v0 = vec![0; b.len() + 1];
    let mut v1: Vec<i32> = (0..=b.len() as i32).collect();
    let mut prev_a = None;
    for (i, letter_a) in (1..).zip(a) {
        let mut v2 = Vec::with_capacity(b.len() + 1);
        v2.push(i);
        let (mut left, mut prev_b) = (i, None);
        let before = std::iter::once(None).chain(v0.iter().map(|&c| Some(c)));
        for ((&letter_b, above), before) in b.iter().zip(v1.windows(2)).zip(before) {
            let &[above_left, above] = above else { continue };
            let mut cost = (above + 1).min(left + 1).min(above_left + i32::from(letter_a != letter_b));
            if let Some(before) = before
                && prev_b == Some(letter_a)
                && prev_a == Some(letter_b)
            {
                cost = cost.min(before + 1);
            }
            v2.push(cost);
            (left, prev_b) = (cost, Some(letter_b));
        }
        (v0, v1) = (v1, v2);
        prev_a = Some(letter_a);
    }
    v1.last().copied().unwrap_or(0)
}

/// `get_fuzzy_match_errors`: how many letters of `query` are wrong where it fits `full` the best, or
/// `None` when it doesn't fit well.
#[must_use]
pub fn get_fuzzy_match_errors(query: &str, full: &str) -> Option<i32> {
    if full.contains(query) {
        return Some(0);
    }
    let (query, full): (Vec<char>, Vec<char>) = (query.chars().collect(), full.chars().collect());
    let &[first, second, ..] = query.as_slice() else { return None };
    // One in eight may be wrong, and at least one.
    let max_errors = query.len() / 8 + 1;
    if query.len() > full.len() + max_errors {
        return None;
    }
    let window_size = (query.len() + max_errors).min(full.len());
    let max_acceptable_distance = (max_errors + window_size.saturating_sub(query.len())) as i32;
    let mut start = 0;
    loop {
        let window = full.get(start..start + window_size)?;
        let mut d = 0;
        // Only look closer where the first letter could be right.
        if window.first().is_some_and(|&c| c == first || c == second) {
            d = distance(query.iter().copied(), window);
            if d <= max_acceptable_distance {
                return Some(d);
            }
        }
        if start + window_size == full.len() {
            return None;
        }
        start = (start + 1.max(d as usize / 2)).min(full.len() - window_size);
    }
}

/// `extract_normalized_words`: the words in small letters, and for each the part of the menu path it is in.
#[must_use]
pub fn extract_normalized_words(str: &str) -> Vec<(String, i32)> {
    let mut words = Vec::new();
    for (group, part) in (0..).zip(str.split(UI_MENU_ARROW_SEP)) {
        let in_part = part.split([' ', '-', '_', '/']).filter(|w| !w.is_empty());
        words.extend(in_part.map(|w| (w.to_ascii_lowercase(), group)));
    }
    words
}

/// `SearchItem`.
#[derive(Clone, Debug)]
struct SearchItem {
    words: Vec<(String, i32)>,
    /// The part of the menu path that counts more.
    main_group_id: i32,
    main_group_length: usize,
    total_length: usize,
    weight: f32,
    recent_time: i32,
    is_deprecated: bool,
}

/// Which word of the query a word of an item matched.
type WordMatches = [Option<usize>];

impl SearchItem {
    fn is_main(&self, word: usize) -> bool {
        self.words.get(word).is_some_and(|(_, group)| *group == self.main_group_id)
    }

    /// The words nothing matched yet.
    fn unused<'a>(&'a self, matches: &'a WordMatches) -> impl Iterator<Item = (usize, &'a str)> + 'a {
        let words = self.words.iter().zip(matches).enumerate();
        words.filter(|(_, (_, used))| used.is_none()).map(|(i, ((word, _), _))| (i, word.as_str()))
    }

    /// `InitialsMatch::count_main_group_matches`.
    fn main_matches(&self, matched: &[usize]) -> usize {
        matched.iter().filter(|&&i| self.is_main(i)).count()
    }

    /// `match_word_initials`: the words whose first letters, one or more of each, make `query`. Tries each word
    /// from `start` on as the first and takes those with the most in the main part.
    fn match_word_initials(&self, query: &str, matches: &WordMatches, mut start: usize) -> Option<Vec<usize>> {
        let mut best: Option<Vec<usize>> = None;
        while start < self.words.len() {
            let (found, first) = self.match_initials_from(query, matches, start);
            // When it doesn't work out from here, it may from after the first word.
            let Some(first) = first else { break };
            start = first + 1;
            if let Some(found) = found
                && best.as_ref().is_none_or(|b| self.main_matches(&found) > self.main_matches(b))
            {
                best = Some(found);
            }
        }
        best
    }

    /// One try of [`Self::match_word_initials`]: the words, if it worked out, and the first that matched.
    fn match_initials_from(
        &self,
        query: &str,
        matches: &WordMatches,
        start: usize,
    ) -> (Option<Vec<usize>>, Option<usize>) {
        let mut words = self.unused(matches).skip_while(|&(i, _)| i < start);
        let mut matched: Vec<usize> = Vec::new();
        let mut word = words.next().map(|(i, w)| (i, w.chars()));
        for letter in query.chars() {
            loop {
                let Some((i, letters)) = &mut word else { return (None, matched.first().copied()) };
                if letters.next() == Some(letter) {
                    matched.push(*i);
                    break;
                }
                word = words.next().map(|(i, w)| (i, w.chars()));
            }
        }
        let first = matched.first().copied();
        (Some(matched), first)
    }

    /// `get_best_word_index_that_startswith`.
    fn best_word_that_startswith(
        &self,
        query: &str,
        matches: &WordMatches,
        remaining: &[(String, i32)],
    ) -> Option<usize> {
        // Leave the longer ones for a longer word of the query.
        let use_shortest = remaining.iter().any(|(other, _)| other.starts_with(query));
        let mut best: Option<(usize, usize)> = None;
        for (i, word) in self.unused(matches).filter(|(_, word)| word.starts_with(query)) {
            let better = match best {
                None => true,
                Some((_, size)) if use_shortest => word.len() < size,
                Some((b, _)) => !self.is_main(b),
            };
            if better {
                best = Some((i, word.len()));
            }
        }
        best.map(|(i, _)| i)
    }

    /// `score_query_against_words`: higher is better, `None` is no match.
    fn score(&self, query_words: &[(String, i32)]) -> Option<f32> {
        let mut matches = vec![None; self.words.len()];
        let mut score = if self.is_deprecated { 500.0 } else { 1000.0 };
        for (q, (query, _)) in query_words.iter().enumerate() {
            let remaining = query_words.get(q + 1..).unwrap_or(&[]);
            let (found, points) = if let Some(i) = self.best_word_that_startswith(query, &matches, remaining) {
                (vec![i], if self.is_main(i) { 10.0 } else { 9.0 })
            } else if let Some(words) = self.match_word_initials(query, &matches, 0) {
                let all_main = self.main_matches(&words) == words.len();
                (words, if all_main { 4.0 } else { 3.0 })
            } else {
                let mut words = self.unused(&matches);
                let (i, errors) = words.find_map(|(i, word)| Some((i, get_fuzzy_match_errors(query, word)?)))?;
                (vec![i], (3 - errors) as f32)
            };
            score += points;
            for i in found {
                if let Some(m) = matches.get_mut(i) {
                    *m = Some(q);
                }
            }
        }
        // Better in the order they were typed.
        let order: Vec<usize> = matches.into_iter().flatten().collect();
        Some(score - order.windows(2).filter(|w| !w.is_sorted()).count() as f32)
    }
}

/// `RecentCache`: when each item was chosen last; the higher the later.
#[derive(Clone, Debug, Default)]
pub struct RecentCache {
    pub logical_time_by_str: HashMap<String, i32>,
}

/// `MainWordsHeuristic`: which part of a menu path counts more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainWordsHeuristic {
    FirstGroup,
    LastGroup,
    All,
}

/// `StringSearch`: add all items, then ask for what fits a text.
#[derive(Clone, Debug)]
pub struct StringSearch<'a, T> {
    items: Vec<(SearchItem, T)>,
    recent_cache: Option<&'a RecentCache>,
    main_words_heuristic: MainWordsHeuristic,
}

impl<'a, T> StringSearch<'a, T> {
    #[must_use]
    pub fn new(recent_cache: Option<&'a RecentCache>, main_words_heuristic: MainWordsHeuristic) -> Self {
        StringSearch { items: Vec::new(), recent_cache, main_words_heuristic }
    }

    /// `StringSearch::add`: of items that fit equally well those with more `weight` come first.
    pub fn add(&mut self, str: &str, user_data: T, weight: f32) {
        let mut words = extract_normalized_words(str);
        let main_group_id = match self.main_words_heuristic {
            MainWordsHeuristic::FirstGroup => 0,
            MainWordsHeuristic::LastGroup => words.last().map_or(0, |(_, group)| *group),
            MainWordsHeuristic::All => {
                words.iter_mut().for_each(|(_, group)| *group = 0);
                0
            }
        };
        let main = words.iter().filter(|(_, group)| *group == main_group_id);
        let item = SearchItem {
            main_group_length: main.map(|(word, _)| word.len()).sum(),
            words,
            main_group_id,
            total_length: str.len(),
            weight,
            recent_time: self.recent_cache.and_then(|c| c.logical_time_by_str.get(str)).copied().unwrap_or(-1),
            is_deprecated: str.contains("eprecated"),
        };
        self.items.push((item, user_data));
    }

    /// `StringSearch::query`: what fits, the best first.
    #[must_use]
    pub fn query(&self, query: &str) -> Vec<&T>
    where
        T: Sync,
    {
        let query_words = extract_normalized_words(query);
        let scores = parallel_map(self.items.len(), 256, |i| self.items.get(i)?.0.score(&query_words));
        let mut found: Vec<(f32, &(SearchItem, T))> =
            scores.into_iter().zip(&self.items).filter_map(|(score, item)| Some((score?, item))).collect();
        let descending = |a: f32, b: f32| b.partial_cmp(&a).unwrap_or(Ordering::Equal);
        found.sort_by(|a, b| descending(a.0, b.0));
        // The best ones are sorted further: the shortest, the heaviest, what was used last.
        let best = found.first().map(|&(score, _)| score);
        let count = found.iter().take_while(|&&(score, _)| Some(score) == best).count();
        if let Some(best) = found.get_mut(..count) {
            if !query.is_empty() {
                best.sort_by_key(|(_, (item, _))| (item.main_group_length, item.total_length));
                best.sort_by(|(_, (a, _)), (_, (b, _))| descending(a.weight, b.weight));
            }
            if query.len() <= 1 {
                best.sort_by_key(|(_, (item, _))| std::cmp::Reverse(item.recent_time));
            }
        }
        found.into_iter().map(|(_, (_, data))| data).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances() {
        for (a, b, want) in [
            ("test", "test", 0),
            ("hello", "ell", 2),
            ("hello", "hel", 2),
            ("ell", "hello", 2),
            ("hell", "hello", 1),
            ("hello", "hallo", 1),
            ("test", "", 4),
            ("", "hello", 5),
            ("Test", "test", 1),
            ("ab", "ba", 1),
            ("what", "waht", 1),
            ("what", "ahwt", 2),
        ] {
            assert_eq!(damerau_levenshtein_distance(a, b), want, "{a} {b}");
        }
    }

    #[test]
    fn fuzzy_errors() {
        assert_eq!(get_fuzzy_match_errors("a", "b"), None);
        assert_eq!(get_fuzzy_match_errors("", "abc"), Some(0));
        assert_eq!(get_fuzzy_match_errors("hello", "hallo"), Some(1));
        assert_eq!(get_fuzzy_match_errors("hap", "hello"), None);
        assert_eq!(get_fuzzy_match_errors("armature", "\u{25b8}restore"), None);
        assert_eq!(get_fuzzy_match_errors("bluir", "blur"), get_fuzzy_match_errors("blur", "bluir"));
        assert_eq!(get_fuzzy_match_errors("gl\u{e4}tt", "glatt"), Some(1));
    }

    #[test]
    fn words() {
        let words = extract_normalized_words("hello world\u{25b8}test   another test\u{25b8} 3");
        let want = [("hello", 0), ("world", 0), ("test", 1), ("another", 1), ("test", 1), ("3", 2)];
        assert!(words.iter().map(|(w, g)| (w.as_str(), *g)).eq(want));
    }

    #[test]
    fn the_best_come_first() {
        let recent = RecentCache { logical_time_by_str: [("Object\u{25b8}Delete".to_string(), 3)].into() };
        let mut search = StringSearch::new(Some(&recent), MainWordsHeuristic::LastGroup);
        for (i, name) in [
            "Object\u{25b8}Shade Smooth",
            "Object\u{25b8}Delete",
            "Mesh\u{25b8}Merge by Distance",
            "Mesh\u{25b8}Shade Flat",
            "Select\u{25b8}Select All",
            "Object\u{25b8}Shade Smooth by Angle",
        ]
        .into_iter()
        .enumerate()
        {
            search.add(name, i, 0.0);
        }
        let ask = |q: &str| search.query(q).into_iter().copied().collect::<Vec<_>>();
        assert_eq!(ask(""), [1, 0, 2, 3, 4, 5]);
        // The shorter of two that fit the same; the initials; a letter too many; nothing like it.
        assert_eq!(ask("shade smooth"), [0, 5]);
        assert_eq!(ask("ss")[..2], [0, 5]);
        assert_eq!(ask("delette"), [1]);
        assert_eq!(ask("mbd"), [2]);
        assert_eq!(ask("xyz"), [0; 0]);
        assert_eq!(ask("mesh"), [3, 2]);
        assert_eq!(ask("object delete"), [1]);
    }
}
