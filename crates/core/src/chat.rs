//! The side chat (P8, E8, E9, GP-11): what the SI says to a question. It
//! writes nothing new. A question is read in a fixed order, after M.A.T.H.
//! Happens' `turn.rs` `classify`: nothing typed, then a topic match, then
//! the best passage in the library, then "I don't know that one yet" with
//! the topics it does know. Each reply quotes a passage word for word and
//! names what it matched. Lines come from data, picked by a count, never by
//! chance (M.A.T.H. Happens' `tutor.rs` `pick`).

use crate::data::{Source, SourceTexts, Topic, Words};
use crate::embed::Vectors;
use crate::library::Passage;
use crate::retrieve::{self, Hit, Index, Mode};

/// What the chat found for a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// Nothing was typed.
    Empty,
    /// A topic matched: these passages (from the topic's sources first)
    /// answer it, and the reply offers to put the topic first (GP-Q46 A).
    Topic {
        topic: usize,
        words: i128,
        cosine: i64,
        hits: Vec<Hit>,
    },
    /// No topic matched, so the chat says it can't find an answer. A
    /// passage alone is never quoted: on the blind set and the off-topic
    /// questions no floor on its scores told answers from misses (R4.47).
    Nothing,
}

/// A reply that comes before any search (GP-Q49 A, GP-7): it quotes
/// nothing and never changes the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixed {
    /// Words of distress or harm: a parent, guardian or school counselor
    /// can help, and the SI can't (GP-Q49 A).
    Distress,
    /// A question asking which investment to buy: the SI doesn't pick one
    /// (GP-7 as GP-Q20 B rewrote it).
    Pick,
}

/// Whether a phrase's words come one after another in the question's
/// words. Whole words only, so "stress test" doesn't hold "stressed".
pub fn has_phrase(words: &[String], phrase: &str) -> bool {
    let p = crate::embed::tokens(phrase);
    !p.is_empty() && words.windows(p.len()).any(|w| w == p.as_slice())
}

/// Reads a question for a fixed reply. Distress comes first: a stressed
/// student asking about stocks gets the people who can help.
pub fn fixed(question: &str, distress: &[String], asks: &[String], things: &[String]) -> Option<Fixed> {
    let words = crate::embed::tokens(question);
    let any = |list: &[String]| list.iter().any(|p| has_phrase(&words, p));
    if any(distress) {
        Some(Fixed::Distress)
    } else if any(asks) && any(things) {
        Some(Fixed::Pick)
    } else {
        None
    }
}

/// The library places of the sources a topic's steps cite.
pub fn topic_sources(topic: &Topic, sources: &[Source]) -> Vec<usize> {
    let mut out = Vec::new();
    for s in &topic.steps {
        if let Some(k) = sources.iter().position(|x| x.id == s.cite) {
            if !out.contains(&k) {
                out.push(k);
            }
        }
    }
    out
}

/// Reads a question. The passages of a matched topic's sources rank first;
/// the rest of the library's hits follow them.
#[allow(clippy::too_many_arguments)]
pub fn ask(
    question: &str,
    topics: &[Topic],
    sources: &[Source],
    passages: &[Passage],
    index: &Index,
    words: &Words,
    v: &Vectors,
) -> Found {
    if question.trim().is_empty() {
        return Found::Empty;
    }
    if let Some((k, w, c)) = retrieve::topic(question, topics, words, v) {
        let all = retrieve::passages(question, index, words, v, Mode::Both, &[]);
        let own = topic_sources(&topics[k], sources);
        let allowed: Vec<usize> = (0..passages.len())
            .filter(|&p| own.contains(&passages[p].source))
            .collect();
        let mut hits = if allowed.is_empty() {
            Vec::new()
        } else {
            retrieve::passages(question, index, words, v, Mode::Both, &allowed)
        };
        for h in all {
            if !hits.iter().any(|x| x.passage == h.passage) {
                hits.push(h);
            }
        }
        return Found::Topic {
            topic: k,
            words: w,
            cosine: c,
            hits,
        };
    }
    Found::Nothing
}

/// The passage's own words, byte for byte from its saved copy.
pub fn quote<'a>(p: &Passage, sources: &[Source], texts: &'a SourceTexts) -> &'a str {
    texts
        .texts
        .get(&sources[p.source].id)
        .map(|t| &t[p.start..p.end])
        .unwrap_or("")
}

/// Picks one of a string's lines by how many replies came before, so the
/// same conversation gets the same lines (M.A.T.H. Happens' `pick`).
pub fn pick(lines: &[String], count: usize) -> &str {
    if lines.is_empty() {
        return "";
    }
    &lines[count % lines.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_picked_by_count_and_wrap() {
        let lines = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(pick(&lines, 0), "a");
        assert_eq!(pick(&lines, 4), "b");
        assert_eq!(pick(&[], 3), "");
    }

    #[test]
    fn a_phrase_matches_whole_words_in_order() {
        let w = crate::embed::tokens("I'm really stressed, my parents are fighting");
        assert!(has_phrase(&w, "stressed"));
        assert!(has_phrase(&w, "parents are fighting"));
        assert!(!has_phrase(&w, "stress"));
        assert!(!has_phrase(&w, "fighting parents"));
        assert!(!has_phrase(&w, ""));
    }
}
