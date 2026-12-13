//! The library (P3, GP-4, GP-5): every source the app quotes, checked when
//! the app starts, and each saved copy cut into passages the side chat can
//! quote and the viewer can find.

use crate::data::{Library, Source, SourceTexts};

/// A source read more than this many days before the library's `checked`
/// date is too old to show (GP-Q15).
pub const MAX_AGE_DAYS: i64 = 365;
/// Papers older than this year are left out (GP-Q19).
pub const FIRST_PAPER_YEAR: u32 = 2016;
/// A passage has at least this many words.
pub const MIN_PASSAGE_WORDS: usize = 6;
/// The source kinds the library holds.
/// A company page is that company's own careers advice (R4.28).
pub const KINDS: &[&str] = &["federal", "state", "research", "company"];

/// One paragraph of a saved copy, by its byte place, so the viewer can show
/// the text around it and a test can check it is the source's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub source: usize,
    pub start: usize,
    pub end: usize,
}

/// Days since 1970-01-01 for a date written YYYY-MM-DD (Howard Hinnant's
/// days_from_civil, in whole numbers).
pub fn day_number(date: &str) -> Option<i64> {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return None;
    }
    let y: i64 = parts[0].parse().ok()?;
    let m: i64 = parts[1].parse().ok()?;
    let d: i64 = parts[2].parse().ok()?;
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let month_days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=12).contains(&m) || d < 1 || d > month_days[(m - 1) as usize] {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Every problem with the library, in the order of its entries. An empty
/// list means the library can be used.
pub fn problems(lib: &Library, texts: &SourceTexts, goals: &[String], decks: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let Some(checked) = day_number(&lib.checked) else {
        return vec![format!(
            "The library's checked date \"{}\" isn't a date.",
            lib.checked
        )];
    };
    let mut seen: Vec<&str> = Vec::new();
    for s in &lib.sources {
        let id = &s.id;
        if seen.contains(&id.as_str()) {
            out.push(format!("{id}: the id is used twice."));
        }
        seen.push(id);
        for (name, value) in [
            ("url", &s.url),
            ("publisher", &s.publisher),
            ("title", &s.title),
            ("licence", &s.licence),
            ("quote", &s.quote),
        ] {
            if value.trim().is_empty() {
                out.push(format!("{id}: no {name}."));
            }
        }
        if !s.url.starts_with("https://") {
            out.push(format!("{id}: the address isn't https."));
        }
        if !KINDS.contains(&s.kind.as_str()) {
            out.push(format!("{id}: unknown kind \"{}\".", s.kind));
        }
        match day_number(&s.read) {
            None => out.push(format!("{id}: the date read \"{}\" isn't a date.", s.read)),
            Some(r) if r > checked => out.push(format!("{id}: read after the library was checked.")),
            Some(r) if checked - r > MAX_AGE_DAYS => out.push(format!(
                "{id}: read {} days before the library was checked, more than {MAX_AGE_DAYS}.",
                checked - r
            )),
            _ => {}
        }
        if s.kind == "research" && s.year < FIRST_PAPER_YEAR {
            out.push(format!(
                "{id}: a paper from {}, before {FIRST_PAPER_YEAR}.",
                s.year
            ));
        }
        if s.goals.is_empty() || s.goals.iter().any(|g| !goals.contains(g)) {
            out.push(format!("{id}: its goals must be among the intake's goals."));
        }
        if !decks.contains(&s.deck) {
            out.push(format!("{id}: unknown deck \"{}\".", s.deck));
        }
        if s.ages.0 > s.ages.1 {
            out.push(format!("{id}: its ages run backwards."));
        }
        if s.experience.is_empty() {
            out.push(format!("{id}: no experience levels."));
        }
        match texts.texts.get(id) {
            None => out.push(format!("{id}: no saved copy.")),
            Some(t) if !t.contains(&s.quote) => out.push(format!("{id}: the quote isn't in the saved copy.")),
            _ => {}
        }
    }
    // The decks split evenly (R2.9, GP-Q21's note): within one of each other.
    let counts: Vec<usize> = decks
        .iter()
        .map(|d| lib.sources.iter().filter(|s| &s.deck == d).count())
        .collect();
    if let (Some(lo), Some(hi)) = (counts.iter().min(), counts.iter().max()) {
        if hi - lo > 1 {
            out.push(format!(
                "The decks hold {counts:?} sources; they must be within one of each other."
            ));
        }
    }
    out
}

/// True when a paragraph reads as prose: enough words and a sentence's end.
fn prose(p: &str) -> bool {
    let t = p.trim();
    t.split_whitespace().count() >= MIN_PASSAGE_WORDS
        && (t.ends_with('.') || t.ends_with('?') || t.ends_with(':') || t.contains(". "))
}

/// Every passage of every saved copy, in library order then text order.
pub fn passages(sources: &[Source], texts: &SourceTexts) -> Vec<Passage> {
    let mut out = Vec::new();
    for (k, s) in sources.iter().enumerate() {
        let Some(text) = texts.texts.get(&s.id) else {
            continue;
        };
        let mut at = 0;
        for para in text.split("\n\n") {
            let start = at;
            let end = at + para.len();
            at = end + 2;
            // Leave the paragraph's own blank edges out.
            let lead = para.len() - para.trim_start().len();
            let trail = para.len() - para.trim_end().len();
            if prose(para) {
                out.push(Passage {
                    source: k,
                    start: start + lead,
                    end: end - trail,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn source(id: &str, deck: &str, read: &str) -> Source {
        Source {
            id: id.into(),
            kind: "federal".into(),
            url: "https://example.gov/a".into(),
            publisher: "P".into(),
            title: "T".into(),
            year: 2024,
            read: read.into(),
            licence: "Public domain".into(),
            quote: "Save early.".into(),
            goals: vec!["money".into()],
            deck: deck.into(),
            ages: (13, 120),
            experience: vec!["new".into()],
            state: String::new(),
            draft: true,
            cut: vec![],
            drop: vec![],
        }
    }

    fn texts(ids: &[&str]) -> SourceTexts {
        let mut t = BTreeMap::new();
        for id in ids {
            t.insert(
                id.to_string(),
                "Intro line\n\nSave early. It helps you later on.\n\nMenu\n".to_string(),
            );
        }
        SourceTexts {
            about: String::new(),
            texts: t,
        }
    }

    fn lib(sources: Vec<Source>) -> Library {
        Library {
            about: String::new(),
            checked: "2026-12-11".into(),
            sources,
        }
    }

    fn goals() -> Vec<String> {
        vec!["money".into()]
    }

    #[test]
    fn day_numbers_match_a_calendar() {
        // 1970-01-01 is day 0; 2000-03-01 is day 11017 (a table, by hand:
        // 30 years of 365 days plus 7 leap days, plus Jan and Feb 2000).
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2000-03-01"), Some(11_017));
        assert_eq!(
            day_number("2026-12-11").unwrap() - day_number("2025-12-11").unwrap(),
            365
        );
        assert_eq!(day_number("2024-02-30"), None);
        assert_eq!(day_number("2024-2-3"), None);
    }

    #[test]
    fn a_complete_library_has_no_problems() {
        let l = lib(vec![source("a", "money", "2026-12-11")]);
        assert_eq!(
            problems(&l, &texts(&["a"]), &goals(), &["money".into()]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_source_read_more_than_a_year_before_the_check_fails() {
        let l = lib(vec![source("a", "money", "2025-12-10")]);
        let p = problems(&l, &texts(&["a"]), &goals(), &["money".into()]);
        assert_eq!(
            p,
            vec!["a: read 366 days before the library was checked, more than 365.".to_string()]
        );
        let l = lib(vec![source("a", "money", "2025-12-11")]);
        assert!(problems(&l, &texts(&["a"]), &goals(), &["money".into()]).is_empty());
    }

    #[test]
    fn a_paper_before_twenty_sixteen_fails() {
        let mut s = source("a", "money", "2026-12-11");
        s.kind = "research".into();
        s.year = 2015;
        let p = problems(&lib(vec![s]), &texts(&["a"]), &goals(), &["money".into()]);
        assert_eq!(p, vec!["a: a paper from 2015, before 2016.".to_string()]);
    }

    #[test]
    fn a_quote_missing_from_its_saved_copy_fails() {
        let mut s = source("a", "money", "2026-12-11");
        s.quote = "Spend it all.".into();
        let p = problems(&lib(vec![s]), &texts(&["a"]), &goals(), &["money".into()]);
        assert_eq!(p, vec!["a: the quote isn't in the saved copy.".to_string()]);
    }

    #[test]
    fn empty_fields_and_unknown_kinds_are_named() {
        let mut s = source("a", "money", "2026-12-11");
        s.licence = " ".into();
        s.kind = "blog".into();
        let p = problems(&lib(vec![s]), &texts(&["a"]), &goals(), &["money".into()]);
        assert_eq!(
            p,
            vec![
                "a: no licence.".to_string(),
                "a: unknown kind \"blog\".".to_string()
            ]
        );
    }

    #[test]
    fn decks_more_than_one_apart_fail() {
        let l = lib(vec![
            source("a", "money", "2026-12-11"),
            source("b", "money", "2026-12-11"),
        ]);
        let decks = vec!["money".to_string(), "jobs".to_string()];
        let p = problems(&l, &texts(&["a", "b"]), &goals(), &decks);
        assert_eq!(
            p,
            vec!["The decks hold [2, 0] sources; they must be within one of each other.".to_string()]
        );
    }

    #[test]
    fn passages_are_the_prose_paragraphs_by_place() {
        let t = texts(&["a"]);
        let srcs = vec![source("a", "money", "2026-12-11")];
        let ps = passages(&srcs, &t);
        // "Intro line" and "Menu" are not prose; "Save early. It helps you
        // later on." (34 bytes)
        // starts after "Intro line\n\n", at byte 12.
        assert_eq!(
            ps,
            vec![Passage {
                source: 0,
                start: 12,
                end: 46
            }]
        );
        assert_eq!(&t.texts["a"][12..46], "Save early. It helps you later on.");
    }
}
