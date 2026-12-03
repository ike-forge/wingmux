//! Fuzzy matching for `/` search, after fzf's v1: every whitespace-separated
//! term must appear in the name, in any order; each term's letters in order,
//! not necessarily together. Tighter hits score higher. Linear in the name,
//! since it runs over every visible row on every keystroke.
//!
//! Ported from s3ek's `fuzzy.rs` (0BSD), plus vim smartcase.

use std::ops::Range;

const MATCH: i64 = 16;
const CONSECUTIVE: i64 = 8;
const BOUNDARY: i64 = 8;
const GAP_START: i64 = 3;
const GAP_EXTENSION: i64 = 1;

/// A parsed query. Smartcase: a capital anywhere in the query makes every
/// term case-sensitive, as vim's `smartcase` does for the whole pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fuzzy {
    terms: Vec<Vec<char>>,
    fold: bool,
}

/// Higher `score` is better; `ranges` are byte ranges into the name,
/// sorted and disjoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub score: i64,
    pub ranges: Vec<Range<usize>>,
}

impl Fuzzy {
    /// `None` for a query with no terms, so `Option<Fuzzy>` means "no search".
    pub fn new(query: &str) -> Option<Self> {
        let fold = !query.chars().any(char::is_uppercase);
        let terms: Vec<Vec<char>> = query
            .split_whitespace()
            .map(|term| term.chars().map(|c| fold_char(c, fold)).collect())
            .collect();
        (!terms.is_empty()).then_some(Self { terms, fold })
    }

    pub fn find(&self, name: &str) -> Option<Hit> {
        let chars: Vec<(usize, char)> = name
            .char_indices()
            .map(|(at, c)| (at, fold_char(c, self.fold)))
            .collect();
        let mut score = 0;
        let mut positions = Vec::new();
        for term in &self.terms {
            let (term_score, term_positions) = best(&chars, term)?;
            score += term_score;
            positions.extend(term_positions);
        }
        Some(Hit {
            score,
            ranges: ranges(name, &chars, positions),
        })
    }
}

/// One char: `İ` lowercases to two, and positions must stay one-to-one.
fn fold_char(c: char, fold: bool) -> char {
    if fold {
        c.to_lowercase().next().unwrap_or(c)
    } else {
        c
    }
}

/// The term as a substring when it is one, else the shortest subsequence
/// window ending at its first full match.
fn best(chars: &[(usize, char)], term: &[char]) -> Option<(i64, Vec<usize>)> {
    let positions = match substring(chars, term) {
        Some(start) => (start..start + term.len()).collect(),
        None => subsequence(chars, term)?,
    };
    Some((score(chars, &positions), positions))
}

/// The occurrence at a word start if any, else the first.
fn substring(chars: &[(usize, char)], term: &[char]) -> Option<usize> {
    if term.len() > chars.len() {
        return None;
    }
    let mut first = None;
    for start in 0..=chars.len() - term.len() {
        let matches = chars[start..start + term.len()]
            .iter()
            .zip(term)
            .all(|((_, c), wanted)| c == wanted);
        if matches {
            if boundary(chars, start) {
                return Some(start);
            }
            first.get_or_insert(start);
        }
    }
    first
}

/// Forward to the first full match, then back from its end: the backward
/// pass finds the latest start, so the window is as tight as greed allows.
fn subsequence(chars: &[(usize, char)], term: &[char]) -> Option<Vec<usize>> {
    let mut wanted = term.iter().peekable();
    let mut end = None;
    for (at, (_, c)) in chars.iter().enumerate() {
        if wanted.peek() == Some(&c) {
            wanted.next();
            if wanted.peek().is_none() {
                end = Some(at);
                break;
            }
        }
    }
    let end = end?;
    let mut positions = Vec::with_capacity(term.len());
    let mut wanted = term.iter().rev().peekable();
    for at in (0..=end).rev() {
        if wanted.peek() == Some(&&chars[at].1) {
            wanted.next();
            positions.push(at);
            if wanted.peek().is_none() {
                break;
            }
        }
    }
    positions.reverse();
    Some(positions)
}

fn score(chars: &[(usize, char)], positions: &[usize]) -> i64 {
    let mut total = 0;
    let mut previous: Option<usize> = None;
    for &at in positions {
        total += MATCH;
        if boundary(chars, at) {
            total += BOUNDARY;
        }
        match previous {
            Some(before) if before + 1 == at => total += CONSECUTIVE,
            Some(before) => {
                let gap = i64::try_from(at - before - 1).unwrap_or(i64::MAX);
                total -= GAP_START + GAP_EXTENSION * (gap - 1);
            }
            None => {}
        }
        previous = Some(at);
    }
    total
}

/// At the start, or after anything that is not part of a word.
fn boundary(chars: &[(usize, char)], at: usize) -> bool {
    at.checked_sub(1)
        .and_then(|before| chars.get(before))
        .is_none_or(|(_, before)| !before.is_alphanumeric() && *before != '_')
}

fn ranges(name: &str, chars: &[(usize, char)], mut positions: Vec<usize>) -> Vec<Range<usize>> {
    positions.sort_unstable();
    positions.dedup();
    let end_of = |at: usize| chars.get(at + 1).map_or(name.len(), |(offset, _)| *offset);
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for at in positions {
        let range = chars[at].0..end_of(at);
        match ranges.last_mut() {
            Some(last) if last.end == range.start => last.end = range.end,
            _ => ranges.push(range),
        }
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fuzzy(query: &str) -> Fuzzy {
        Fuzzy::new(query).expect("a term")
    }

    fn matched<'a>(query: &str, name: &'a str) -> Vec<&'a str> {
        fuzzy(query)
            .find(name)
            .expect("a match")
            .ranges
            .into_iter()
            .map(|r| &name[r])
            .collect()
    }

    fn score(query: &str, name: &str) -> i64 {
        fuzzy(query).find(name).expect("a match").score
    }

    #[test]
    fn a_blank_query_is_no_search() {
        assert_eq!(Fuzzy::new(""), None);
        assert_eq!(Fuzzy::new(" \t "), None);
    }

    #[test]
    fn terms_match_as_prefixes_of_words() {
        assert_eq!(
            matched("scor nvi", "scoring-nvidia-2026-08-11"),
            ["scor", "nvi"]
        );
        assert_eq!(
            matched("kube iot", "kubectl -n iot-geodata get pods"),
            ["kube", "iot"]
        );
    }

    #[test]
    fn letters_in_order_match_with_gaps() {
        assert_eq!(matched("wgmx", "wingmux"), ["w", "gm", "x"]);
    }

    #[test]
    fn letters_out_of_order_do_not_match() {
        assert_eq!(fuzzy("xumgniw").find("wingmux"), None);
    }

    #[test]
    fn every_term_must_match_in_any_order() {
        assert_eq!(matched("nvi scor", "scoring-nvidia"), ["scor", "nvi"]);
        assert_eq!(fuzzy("scor amd").find("scoring-nvidia"), None);
    }

    #[test]
    fn a_lowercase_query_ignores_case() {
        assert_eq!(matched("api", "API-docs"), ["API"]);
    }

    #[test]
    fn a_capital_makes_every_term_case_sensitive() {
        assert_eq!(fuzzy("API docs").find("api-docs"), None);
        assert_eq!(fuzzy("Api docs").find("api-Docs"), None);
        assert_eq!(matched("API docs", "API-docs"), ["API", "docs"]);
    }

    #[test]
    fn a_substring_is_found_even_where_a_scattered_match_comes_first() {
        assert_eq!(matched("nvi", "n-v-i nvidia"), ["nvi"]);
    }

    #[test]
    fn a_substring_at_a_word_start_beats_one_inside_a_word() {
        let hit = fuzzy("id").find("valid id").expect("a match");
        assert_eq!(hit.ranges.first(), Some(&(6..8)));
    }

    #[test]
    fn a_contiguous_hit_outranks_a_scattered_one() {
        assert!(score("nvi", "nvidia") > score("nvi", "n-v-i"));
    }

    #[test]
    fn a_hit_at_a_word_start_outranks_one_inside_a_word() {
        assert!(score("dev", "feat-dev") > score("dev", "undevelop"));
    }

    #[test]
    fn a_tighter_window_outranks_a_looser_one() {
        assert!(score("abc", "a_b_c") > score("abc", "a____b____c"));
    }

    #[test]
    fn ranges_are_byte_ranges_around_multibyte_characters() {
        assert_eq!(matched("é-b", "café-bar"), ["é-b"]);
        assert_eq!(matched("ÉT", "ÉTé"), ["ÉT"]);
    }

    #[test]
    fn a_character_matched_by_two_terms_is_one_range() {
        assert_eq!(matched("wing gmux", "wingmux"), ["wingmux"]);
    }
}
