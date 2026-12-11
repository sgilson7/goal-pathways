//! Retrieval (P7, GP-11, GP-Q22 A): from a question to the passages that
//! answer it and the topic it's about. Two rankings, both in whole numbers:
//! the ported word match (`rank.rs`) and the embedding cosine (`embed.rs`).
//! Passages are ranked by fusing the two by rank (reciprocal rank fusion,
//! k = 60, in millionths); ties keep the library's order.

use std::collections::BTreeMap;

use crate::data::{Topic, Words};
use crate::embed::{cosine_micro, text_vector, Vectors};
use crate::rank::{self, Card};

/// The rank fusion constant, as in Cormack, Clarke and Buettcher (2009).
pub const FUSE_K: i64 = 60;
/// A topic needs at least this word-match score, in millionths, to rebuild
/// the path. Below it the reply quotes a passage and lists the topics.
pub const TOPIC_MIN_MICRO: i128 = 1_000_000;
/// Without a word match, the embedding's nearest topic needs at least this
/// cosine, in millionths.
pub const TOPIC_MIN_COSINE: i64 = 600_000;
/// How many ranked passages each ranking passes to the fusion.
pub const FUSE_DEPTH: usize = 50;

/// The passages worded once, with the counts the word match needs, and
/// their vectors.
#[derive(Debug, Clone, Default)]
pub struct Index {
    pub docs: Vec<Vec<String>>,
    pub df: BTreeMap<String, u128>,
    pub total: i128,
    pub vectors: Vec<Vec<i64>>,
}

impl Index {
    /// Words each passage's text (no title: passages have none) and sums its
    /// vector.
    pub fn new(texts: &[&str], words: &Words, v: &Vectors) -> Index {
        let docs: Vec<Vec<String>> = texts.iter().map(|t| rank::words(t, words)).collect();
        let mut df: BTreeMap<String, u128> = BTreeMap::new();
        for d in &docs {
            let mut seen: Vec<&String> = Vec::new();
            for w in d {
                if !seen.contains(&w) {
                    seen.push(w);
                    *df.entry(w.clone()).or_insert(0) += 1;
                }
            }
        }
        let total = docs.iter().map(|d| d.len() as i128).sum();
        let vectors = texts.iter().map(|t| text_vector(t, v)).collect();
        Index {
            docs,
            df,
            total,
            vectors,
        }
    }

    /// The word match over the passages: the same numbers `rank::rank_docs`
    /// gives, with each word's document count looked up, not counted.
    pub fn words_rank(&self, q: &[String]) -> Vec<(i128, usize)> {
        let n = self.docs.len() as i128;
        let total = self.total;
        if n == 0 || total == 0 {
            return Vec::new();
        }
        let mut scored = Vec::new();
        for (i, d) in self.docs.iter().enumerate() {
            let size = d.len() as i128;
            let mut s: i128 = 0;
            for w in q {
                let f = d.iter().filter(|x| *x == w).count() as i128;
                if f == 0 {
                    continue;
                }
                let df = self.df.get(w).copied().unwrap_or(0);
                let idf = rank::ln_micro(2 * n as u128 + 2, 2 * df + 1);
                s += idf * f * 22 * total / (10 * f * total + 3 * total + 9 * size * n);
            }
            if s > 0 {
                scored.push((s, i));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        scored
    }

    /// The embedding ranking: passages with a cosine above zero, best first.
    pub fn vector_rank(&self, query_vector: &[i64]) -> Vec<(i64, usize)> {
        let mut scored: Vec<(i64, usize)> = self
            .vectors
            .iter()
            .enumerate()
            .map(|(i, v)| (cosine_micro(query_vector, v), i))
            .filter(|(c, _)| *c > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        scored
    }
}

/// One passage's place in the fused ranking, with the scores that put it
/// there, so the page can show them (GP-11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub passage: usize,
    pub fused: i64,
    pub words: i128,
    pub cosine: i64,
}

/// Reciprocal rank fusion of two rankings (best first) over the same
/// items: each item scores 1,000,000 / (FUSE_K + rank) in each ranking it's
/// in, rank counted from one. Ties keep the items' order.
pub fn fuse(a: &[usize], b: &[usize]) -> Vec<(i64, usize)> {
    let mut score: BTreeMap<usize, i64> = BTreeMap::new();
    for list in [a, b] {
        for (r, &item) in list.iter().enumerate() {
            *score.entry(item).or_insert(0) += 1_000_000 / (FUSE_K + r as i64 + 1);
        }
    }
    let mut out: Vec<(i64, usize)> = score.into_iter().map(|(i, s)| (s, i)).collect();
    out.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    out
}

/// Which retrieval to use: the word match, the embeddings, or both fused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Words,
    Vectors,
    Both,
}

/// The passages for a question, best first, limited to `allowed` when it
/// isn't empty (a topic's sources).
pub fn passages(
    question: &str,
    index: &Index,
    words: &Words,
    v: &Vectors,
    mode: Mode,
    allowed: &[usize],
) -> Vec<Hit> {
    let ok = |i: &usize| allowed.is_empty() || allowed.contains(i);
    let q = rank::words(question, words);
    let w: Vec<(i128, usize)> = index.words_rank(&q).into_iter().filter(|(_, i)| ok(i)).collect();
    let qv = text_vector(question, v);
    let e: Vec<(i64, usize)> = index
        .vector_rank(&qv)
        .into_iter()
        .filter(|(_, i)| ok(i))
        .collect();
    let wscore = |i: usize| w.iter().find(|(_, k)| *k == i).map(|(s, _)| *s).unwrap_or(0);
    let escore = |i: usize| e.iter().find(|(_, k)| *k == i).map(|(s, _)| *s).unwrap_or(0);
    let order: Vec<(i64, usize)> = match mode {
        Mode::Words => w.iter().map(|(s, i)| (*s as i64, *i)).collect(),
        Mode::Vectors => e.clone(),
        Mode::Both => {
            let a: Vec<usize> = w.iter().take(FUSE_DEPTH).map(|(_, i)| *i).collect();
            let b: Vec<usize> = e.iter().take(FUSE_DEPTH).map(|(_, i)| *i).collect();
            fuse(&a, &b)
        }
    };
    order
        .into_iter()
        .map(|(f, i)| Hit {
            passage: i,
            fused: f,
            words: wscore(i),
            cosine: escore(i),
        })
        .collect()
}

/// The topics as cards for the word match: title, id and the words people
/// use for it.
pub fn topic_cards(topics: &[Topic]) -> Vec<Card> {
    topics
        .iter()
        .map(|t| Card {
            id: t.id.clone(),
            title: t.title.clone(),
            text: t.text.clone(),
        })
        .collect()
}

/// The topic a question is about, if one scores at least TOPIC_MIN_MICRO
/// by the word match, or failing that is the embedding's nearest topic with
/// a cosine of at least `TOPIC_MIN_COSINE`.
pub fn topic(question: &str, topics: &[Topic], words: &Words, v: &Vectors) -> Option<(usize, i128, i64)> {
    let cards = topic_cards(topics);
    let ranked = rank::rank(question, &cards, words);
    let qv = text_vector(question, v);
    let cos = |k: usize| {
        cosine_micro(
            &qv,
            &text_vector(&format!("{} {}", topics[k].title, topics[k].text), v),
        )
    };
    if let Some(&(s, k)) = ranked.first() {
        if s >= TOPIC_MIN_MICRO {
            return Some((k, s, cos(k)));
        }
    }
    let best = (0..topics.len())
        .map(|k| (cos(k), k))
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    match best {
        Some((c, k)) if c >= TOPIC_MIN_COSINE => {
            let s = ranked.iter().find(|(_, i)| *i == k).map(|(s, _)| *s).unwrap_or(0);
            Some((k, s, c))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::EmbedData;

    fn plain() -> Words {
        Words {
            about: String::new(),
            stop: vec![],
            same: BTreeMap::new(),
        }
    }

    fn vectors() -> Vectors {
        crate::embed::parse(&EmbedData {
            about: String::new(),
            model: "m".into(),
            licence: "MIT".into(),
            dims: 2,
            scale: 1,
            words: vec![
                ("fund".into(), "3 4".into()),
                ("etf".into(), "4 3".into()),
                ("job".into(), "-4 3".into()),
                ("work".into(), "-3 4".into()),
            ],
        })
        .unwrap()
    }

    #[test]
    fn the_index_gives_the_ported_scores() {
        let texts = ["jump back over", "share the block", "jump jump"];
        let idx = Index::new(&texts, &plain(), &vectors());
        let docs: Vec<Vec<String>> = texts.iter().map(|t| rank::words(t, &plain())).collect();
        for q in ["jump", "block jump", "share back"] {
            let qw = rank::words(q, &plain());
            assert_eq!(idx.words_rank(&qw), rank::rank_docs(&qw, &docs), "{q}");
        }
    }

    #[test]
    fn rank_fusion_worked_by_hand() {
        // a = [7, 3], b = [3, 9]. 3: 1e6/62 + 1e6/61 = 16129 + 16393 = 32522.
        // 7: 1e6/61 = 16393. 9: 1e6/62 = 16129.
        assert_eq!(
            fuse(&[7, 3], &[3, 9]),
            vec![(32_522, 3), (16_393, 7), (16_129, 9)]
        );
    }

    #[test]
    fn the_embedding_finds_a_passage_with_no_shared_word() {
        // "job" shares no word with "work here" but their vectors are close:
        // job (-4, 3), work (-3, 4): cos 24/25.
        let texts = ["fund here", "work here"];
        let idx = Index::new(&texts, &plain(), &vectors());
        let hits = passages("job", &idx, &plain(), &vectors(), Mode::Both, &[]);
        assert_eq!(hits[0].passage, 1);
        assert_eq!(hits[0].words, 0);
        assert_eq!(hits[0].cosine, 960_000);
        assert!(passages("job", &idx, &plain(), &vectors(), Mode::Words, &[]).is_empty());
    }

    #[test]
    fn the_same_question_gives_the_same_passage() {
        let texts = ["fund etf", "work job", "fund work"];
        let idx = Index::new(&texts, &plain(), &vectors());
        let a = passages("etf fund", &idx, &plain(), &vectors(), Mode::Both, &[]);
        let b = passages("etf fund", &idx, &plain(), &vectors(), Mode::Both, &[]);
        assert_eq!(a, b);
        assert_eq!(a[0].passage, 0);
    }

    #[test]
    fn allowed_passages_limit_the_ranking() {
        let texts = ["fund etf", "fund work"];
        let idx = Index::new(&texts, &plain(), &vectors());
        let hits = passages("fund", &idx, &plain(), &vectors(), Mode::Both, &[1]);
        assert!(hits.iter().all(|h| h.passage == 1));
    }
}
