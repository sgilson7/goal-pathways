//! The embedding search (P7, GP-Q22 A): word vectors made offline by
//! `tools/embed/build.py` from a static embedding model, stored as whole
//! numbers in `data/embed.json`. A text's vector is the sum of its words'
//! vectors; two texts are compared by cosine, in millionths, with an integer
//! square root. No floats: the same words give the same numbers everywhere.

use std::collections::BTreeMap;

use crate::data::EmbedData;

/// The vectors, by word.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Vectors {
    pub dims: usize,
    pub by_word: BTreeMap<String, Vec<i32>>,
}

/// Reads embed.json's words. Every vector must have `dims` whole numbers.
pub fn parse(data: &EmbedData) -> Result<Vectors, String> {
    let mut by_word = BTreeMap::new();
    for (word, text) in &data.words {
        let v: Result<Vec<i32>, _> = text.split(' ').map(|n| n.parse::<i32>()).collect();
        let v = v.map_err(|_| format!("The embedding for \"{word}\" isn't whole numbers."))?;
        if v.len() != data.dims {
            return Err(format!(
                "The embedding for \"{word}\" has {} numbers, not {}.",
                v.len(),
                data.dims
            ));
        }
        by_word.insert(word.clone(), v);
    }
    Ok(Vectors {
        dims: data.dims,
        by_word,
    })
}

/// The words of a text as the embedding sees them: lower case, letters and
/// digits, apostrophes dropped. Not stemmed: the model has its own words.
pub fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(['\'', '’'], "")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_string())
        .collect()
}

/// The sum of the vectors of a text's words that the model knows. All zero
/// when it knows none.
pub fn text_vector(text: &str, v: &Vectors) -> Vec<i64> {
    let mut sum = vec![0i64; v.dims];
    for w in tokens(text) {
        if let Some(x) = v.by_word.get(&w) {
            for (s, &n) in sum.iter_mut().zip(x.iter()) {
                *s += n as i64;
            }
        }
    }
    sum
}

/// The largest whole number whose square is at most n.
pub fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    // Newton's method from above, in whole numbers.
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// The cosine of two vectors in millionths, from -1,000,000 to 1,000,000.
/// Zero when either vector is all zero.
pub fn cosine_micro(a: &[i64], b: &[i64]) -> i64 {
    let dot: i128 = a.iter().zip(b).map(|(x, y)| *x as i128 * *y as i128).sum();
    let na: u128 = a.iter().map(|x| (*x as i128 * *x as i128) as u128).sum();
    let nb: u128 = b.iter().map(|x| (*x as i128 * *x as i128) as u128).sum();
    let den = isqrt(na) * isqrt(nb);
    if den == 0 {
        return 0;
    }
    (dot * 1_000_000 / den as i128) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vectors() -> Vectors {
        let data = EmbedData {
            about: String::new(),
            model: "m".into(),
            licence: "MIT".into(),
            dims: 2,
            scale: 1000,
            words: vec![
                ("fund".into(), "3 4".into()),
                ("etf".into(), "4 3".into()),
                ("job".into(), "-4 3".into()),
            ],
        };
        parse(&data).unwrap()
    }

    #[test]
    fn square_roots_are_whole_and_round_down() {
        assert_eq!(isqrt(0), 0);
        assert_eq!(isqrt(1), 1);
        assert_eq!(isqrt(24), 4);
        assert_eq!(isqrt(25), 5);
        assert_eq!(isqrt(1_000_000_000_000), 1_000_000);
    }

    #[test]
    fn integer_cosine_worked_by_hand() {
        // fund = (3, 4), etf = (4, 3): dot 24, lengths 5 and 5, cos = 24/25
        // = 0.96. job = (-4, 3): dot with fund = 0, cos = 0.
        let v = vectors();
        let fund = text_vector("fund", &v);
        let etf = text_vector("ETF", &v);
        let job = text_vector("job", &v);
        assert_eq!(cosine_micro(&fund, &etf), 960_000);
        assert_eq!(cosine_micro(&fund, &job), 0);
        assert_eq!(cosine_micro(&fund, &[0, 0]), 0);
    }

    #[test]
    fn a_texts_vector_is_the_sum_of_its_known_words() {
        // "Fund an ETF" = fund + etf = (7, 7); "an" is unknown.
        assert_eq!(text_vector("Fund an ETF", &vectors()), vec![7, 7]);
        assert_eq!(text_vector("nothing known", &vectors()), vec![0, 0]);
    }

    #[test]
    fn a_vector_of_the_wrong_length_is_refused_by_word() {
        let data = EmbedData {
            about: String::new(),
            model: "m".into(),
            licence: "MIT".into(),
            dims: 3,
            scale: 1000,
            words: vec![("fund".into(), "3 4".into())],
        };
        assert_eq!(
            parse(&data).unwrap_err(),
            "The embedding for \"fund\" has 2 numbers, not 3."
        );
    }
}
