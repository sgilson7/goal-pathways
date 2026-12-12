//! The goal box (P21, T18, GP-Q28 A): goals in a user's own words, matched on
//! the device to the five goals the intake offers. The same two rankings the
//! side chat uses to find a topic (`retrieve::topic`): the word match first,
//! and only when no goal passes it, the embedding's nearest goal. A goal is
//! matched by its `words` alone, not its label or id: "Starting a business",
//! "Finding a job" and the id "money" made "start", "find" and "money" tick
//! them (R4.11). The words are
//! matched and dropped; nothing here keeps them.

use crate::data::{Choice, GoalBar, GoalLine, GoalSet, Words};
use crate::embed::{cosine_micro, text_vector, Vectors};
use crate::rank::{self, Card};
use crate::retrieve::{TOPIC_MIN_COSINE, TOPIC_MIN_MICRO};

/// A goal needs at least this word-match score, in millionths: the side
/// chat's bar for a topic, unchanged.
pub const GOAL_MIN_MICRO: i128 = TOPIC_MIN_MICRO;
/// Without a word match, the nearest goal needs at least this cosine, in
/// millionths: the side chat's bar for a topic, unchanged.
pub const GOAL_MIN_COSINE: i64 = TOPIC_MIN_COSINE;

/// The goals some words match, in the intake's order.
pub fn matches(text: &str, goals: &[Choice], words: &Words, v: &Vectors) -> Vec<String> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let cards: Vec<Card> = goals
        .iter()
        .map(|g| Card {
            // The word match counts a card's id and title three times; a
            // goal is matched by its words alone (R4.11).
            id: String::new(),
            title: String::new(),
            text: g.words.clone(),
        })
        .collect();
    let ranked = rank::rank(text, &cards, words);
    let by_words: Vec<usize> = ranked
        .iter()
        .filter(|(s, _)| *s >= GOAL_MIN_MICRO)
        .map(|(_, k)| *k)
        .collect();
    if !by_words.is_empty() {
        return goals
            .iter()
            .enumerate()
            .filter(|(k, _)| by_words.contains(k))
            .map(|(_, g)| g.id.clone())
            .collect();
    }
    let qv = text_vector(text, v);
    let best = goals
        .iter()
        .enumerate()
        .map(|(k, g)| (cosine_micro(&qv, &text_vector(&g.words, v)), k))
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    match best {
        Some((c, k)) if c >= GOAL_MIN_COSINE => vec![goals[k].id.clone()],
        _ => Vec::new(),
    }
}

/// The goal box's scores on the written goals, and whether they meet the bar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GoalScores {
    pub lines: usize,
    /// Lines that mean a goal, and of those, the ones that ticked one they mean.
    pub with: usize,
    pub hits: usize,
    /// Every tick, and the ticks of a goal the line doesn't mean.
    pub ticks: usize,
    pub wrong: usize,
    /// Lines that mean no goal, and of those, the ones that ticked nothing.
    pub without: usize,
    pub quiet: usize,
    pub shown: bool,
}

/// A whole percent, rounded down; 0 of 0 is 0.
pub fn pct(part: usize, whole: usize) -> usize {
    (part * 100).checked_div(whole).unwrap_or(0)
}

/// Scores some written goals against the set's bar: `set.held_out`, which
/// decides whether the box shows, or `set.lines`, for the probe.
pub fn score(set: &GoalSet, lines: &[GoalLine], goals: &[Choice], words: &Words, v: &Vectors) -> GoalScores {
    let mut s = GoalScores {
        lines: lines.len(),
        ..GoalScores::default()
    };
    for line in lines {
        let got = matches(&line.q, goals, words, v);
        s.ticks += got.len();
        s.wrong += got.iter().filter(|g| !line.goals.contains(g)).count();
        if line.goals.is_empty() {
            s.without += 1;
            if got.is_empty() {
                s.quiet += 1;
            }
        } else {
            s.with += 1;
            if got.iter().any(|g| line.goals.contains(g)) {
                s.hits += 1;
            }
        }
    }
    s.shown = meets(&s, &set.bar);
    s
}

/// Whether scores meet a bar. Compared as whole numbers, so a share exactly
/// at the bar passes.
pub fn meets(s: &GoalScores, b: &GoalBar) -> bool {
    s.hits * 100 >= b.hit_pct as usize * s.with
        && s.wrong * 100 <= b.wrong_pct_max as usize * s.ticks
        && s.quiet * 100 >= b.none_pct as usize * s.without
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scores(
        hits: usize,
        with: usize,
        wrong: usize,
        ticks: usize,
        quiet: usize,
        without: usize,
    ) -> GoalScores {
        GoalScores {
            lines: with + without,
            with,
            hits,
            ticks,
            wrong,
            without,
            quiet,
            shown: false,
        }
    }

    /// Worked by hand against the set's bar: 80% hit, at most 10% wrong, 80% quiet.
    #[test]
    fn the_bar_is_met_at_its_edges_and_missed_past_them() {
        let bar = GoalBar {
            hit_pct: 80,
            wrong_pct_max: 10,
            none_pct: 80,
        };
        assert!(meets(&scores(8, 10, 1, 10, 4, 5), &bar), "80%, 10%, 80% exactly");
        assert!(!meets(&scores(7, 10, 1, 10, 4, 5), &bar), "70% hit");
        assert!(!meets(&scores(8, 10, 2, 10, 4, 5), &bar), "20% wrong");
        assert!(!meets(&scores(8, 10, 1, 10, 3, 5), &bar), "60% quiet");
        // The held-out lines' first score: 20 of 28, 8 wrong of 30, 2 of 2.
        assert!(!meets(&scores(20, 28, 8, 30, 2, 2), &bar));
        assert_eq!((pct(20, 28), pct(8, 30), pct(0, 0)), (71, 26, 0));
    }
}
