//! Retrieval's word match (P7, GP-11), ported whole from M.A.T.H. Happens'
//! `crates/core/src/rank.rs` (its P6, MH-11), with its constants and its four
//! tests (CLAUDE.md rule 20). Its header, unchanged:
//!
//! BM25 ported from Builder's `ask.py` on the branch fold-round-4-memory
//! (lines 86-115 for the words, 619-663 for the score): k1 = 1.2, b = 0.75,
//! title words counted three times, the same stemming. It is worked in whole
//! numbers here: the idf is a natural log in millionths, computed with an
//! integer base-two logarithm, and the length term is kept as a ratio.
//!
//! What changed in the port: a `Doc` (id, title, text) stands for M.A.T.H.
//! Happens' `Card`, and `Words` for its `KidWords` (only `stop` and `same`
//! rank). `rank_docs` takes documents already turned into words, so the
//! library's passages are worded once when the app starts, not per question;
//! `rank` keeps the original's signature and calls it.

use crate::data::Words as KidWords;

/// A document the word match ranks: M.A.T.H. Happens' card, cut to what ranks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub text: String,
}

/// The stemming rule of ask.py's `stem`, unchanged.
pub fn stem(w: &str) -> String {
    for (suf, rep) in [("ies", "y"), ("ing", ""), ("ed", ""), ("es", ""), ("s", "")] {
        if w.chars().count() > 4 && w.ends_with(suf) {
            return format!("{}{rep}", &w[..w.len() - suf.len()]);
        }
    }
    w.to_string()
}

/// The words a text is ranked on: lower case, letters and digits, stop words
/// and one-letter words left out, stemmed, and each word children use
/// followed by the word the cards use for it (ask.py's `words` and `SAME`).
pub fn words(text: &str, kw: &KidWords) -> Vec<String> {
    let lower = text.to_lowercase().replace(['\'', '’'], "");
    let mut out = Vec::new();
    for raw in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
        if raw.len() < 2 || kw.stop.iter().any(|s| s == raw) {
            continue;
        }
        let w = stem(raw);
        let mapped = kw.same.get(raw).or_else(|| kw.same.get(&w)).map(|m| stem(m));
        out.push(w.clone());
        if let Some(m) = mapped {
            if m != w {
                out.push(m);
            }
        }
    }
    out
}

/// Base-two logarithm of x, with 30 fractional bits. x must be above zero.
fn log2_fixed(x: u128) -> i128 {
    let ip = 127 - x.leading_zeros() as i128;
    const F: u32 = 60;
    let one: u128 = 1 << F;
    let mut y: u128 = if ip >= F as i128 {
        x >> (ip as u32 - F)
    } else {
        x << (F - ip as u32)
    };
    let mut frac: i128 = 0;
    for i in 1..=30 {
        y = (y * y) >> F;
        if y >= 2 * one {
            y >>= 1;
            frac |= 1 << (30 - i);
        }
    }
    (ip << 30) | frac
}

/// ln(p / q) in millionths, for p and q above zero.
pub fn ln_micro(p: u128, q: u128) -> i128 {
    let diff = log2_fixed(p) - log2_fixed(q);
    // ln 2 = 0.693147180559945...
    (diff * 693_147_180_560) / (1i128 << 30) / 1_000_000
}

/// Each card's ranked words: its title and id three times, then its text.
pub fn doc(card: &Card, kw: &KidWords) -> Vec<String> {
    let head = words(&format!("{} {}", card.title, card.id.replace('-', " ")), kw);
    let mut d = Vec::new();
    for _ in 0..3 {
        d.extend(head.iter().cloned());
    }
    d.extend(words(&card.text, kw));
    d
}

/// The cards that share a word with the query, best first, with their
/// scores in millionths. Ties keep the cards' order in the data.
pub fn rank(query: &str, cards: &[Card], kw: &KidWords) -> Vec<(i128, usize)> {
    let docs: Vec<Vec<String>> = cards.iter().map(|c| doc(c, kw)).collect();
    rank_docs(&words(query, kw), &docs)
}

/// The same ranking over documents already turned into words.
pub fn rank_docs(q: &[String], docs: &[Vec<String>]) -> Vec<(i128, usize)> {
    let n = docs.len() as i128;
    let total: i128 = docs.iter().map(|d| d.len() as i128).sum();
    if n == 0 || total == 0 {
        return Vec::new();
    }
    let mut scored = Vec::new();
    for (i, d) in docs.iter().enumerate() {
        let size = d.len() as i128;
        let mut s: i128 = 0;
        for w in q {
            let f = d.iter().filter(|x| *x == w).count() as i128;
            if f == 0 {
                continue;
            }
            let df = docs.iter().filter(|x| x.contains(w)).count() as u128;
            // idf = ln(1 + (n - df + 0.5) / (df + 0.5)) = ln((2n + 2) / (2df + 1))
            let idf = ln_micro(2 * n as u128 + 2, 2 * df + 1);
            // f * 2.2 / (f + 1.2 * (0.25 + 0.75 * size / avg)), avg = total / n,
            // with top and bottom multiplied by 10 * total.
            s += idf * f * 22 * total / (10 * f * total + 3 * total + 9 * size * n);
        }
        if s > 0 {
            scored.push((s, i));
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored
}

/// How the ranking does on a set of requests: (top-1, top-3, how many).
/// Each request is (what was typed, the card id meant).
pub fn score(requests: &[(String, String)], cards: &[Card], kw: &KidWords) -> (usize, usize, usize) {
    let (mut top1, mut top3) = (0, 0);
    for (q, best) in requests {
        let ids: Vec<&str> = rank(q, cards, kw)
            .iter()
            .take(3)
            .map(|(_, i)| cards[*i].id.as_str())
            .collect();
        if ids.first() == Some(&best.as_str()) {
            top1 += 1;
        }
        if ids.contains(&best.as_str()) {
            top3 += 1;
        }
    }
    (top1, top3, requests.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn plain() -> KidWords {
        KidWords {
            about: String::new(),
            stop: vec![],
            same: BTreeMap::new(),
        }
    }

    fn card(id: &str, title: &str, text: &str) -> Card {
        Card {
            id: id.into(),
            title: title.into(),
            text: text.into(),
        }
    }

    #[test]
    fn natural_logs_in_millionths_match_the_table() {
        // ln 2 = 0.693147..., ln(10/3) = 1.203972... (a log table, by hand)
        assert!((ln_micro(2, 1) - 693_147).abs() <= 1);
        assert!((ln_micro(10, 3) - 1_203_972).abs() <= 1);
        assert_eq!(ln_micro(7, 7), 0);
    }

    #[test]
    fn bm25_scores_a_hand_worked_case() {
        // Card A is "Jump" / "jump back"; card B is "Block" / "share block".
        // Ids are single letters, dropped as one-letter words.
        // A's words: jump x3 (title), jump, back: f = 4, size 5. B: size 5.
        // n = 2, total = 10, avg = 5, df(jump) = 1.
        // idf = ln(1 + 1.5 / 1.5) = ln 2 = 0.693147
        // score = 0.693147 * 4 * 2.2 / (4 + 1.2 * (0.25 + 0.75 * 5 / 5))
        //       = 6.099695 / 5.2 = 1.173018
        let cards = [card("a", "Jump", "jump back"), card("b", "Block", "share block")];
        let r = rank("jump", &cards, &plain());
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].1, 0);
        assert!((r[0].0 - 1_173_018).abs() <= 2, "{}", r[0].0);
    }

    #[test]
    fn a_childs_word_finds_the_cards_word() {
        let mut kw = plain();
        kw.same.insert("hop".into(), "jump".into());
        let cards = [card("a", "Jump", "jump back"), card("b", "Block", "share block")];
        assert_eq!(rank("hop", &cards, &kw)[0].1, 0);
    }

    #[test]
    fn stemming_is_ask_py_s() {
        assert_eq!(stem("jumps"), "jump");
        assert_eq!(stem("tens"), "tens");
        assert_eq!(stem("dividing"), "divid");
        assert_eq!(stem("berries"), "berry");
    }
}
