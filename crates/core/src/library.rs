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
/// How many sources may sit outside the decks' balance (GP-Q55 B: the debt
/// pathway's minimum payments and debt collectors sources).
pub const MAX_AHEAD: usize = 2;
/// A line of at most this many words that doesn't end like a sentence is a
/// page's menu item, link label or table cell: it ends a passage (R4.48).
pub const CHROME_WORDS: usize = 4;
/// One line of fewer words than this, with no sentence inside it and no
/// period at its end, is a heading, not an answer (R4.48).
pub const HEADING_WORDS: usize = 10;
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
    // The decks split evenly (R2.9, GP-Q21's note): within one of each other,
    // leaving out at most MAX_AHEAD sources the person let run ahead (GP-Q55 B).
    if lib.ahead.len() > MAX_AHEAD {
        out.push(format!(
            "{} sources are let run ahead; at most {MAX_AHEAD} may be.",
            lib.ahead.len()
        ));
    }
    for id in &lib.ahead {
        if !lib.sources.iter().any(|s| &s.id == id) {
            out.push(format!("{id} is let run ahead but isn't a source."));
        }
    }
    let counts: Vec<usize> = decks
        .iter()
        .map(|d| {
            lib.sources
                .iter()
                .filter(|s| &s.deck == d && !lib.ahead.contains(&s.id))
                .count()
        })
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

fn ends_sentence(t: &str) -> bool {
    t.ends_with('.') || t.ends_with('?') || t.ends_with('!') || t.ends_with(':')
}

/// A menu item, link label or table cell (R4.48).
fn chrome(line: &str) -> bool {
    let t = line.trim();
    t.split_whitespace().count() <= CHROME_WORDS && !ends_sentence(t)
}

/// A lone heading: one short line with no sentence inside it, not ending
/// with a period ("How are ETFs similar to mutual funds?"). A short line
/// that ends with one is a definition, and one ending with a colon is a
/// lead-in that takes its list: both stay (R4.48).
fn heading(t: &str) -> bool {
    !t.contains('\n')
        && t.split_whitespace().count() < HEADING_WORDS
        && !t.contains(". ")
        && !t.ends_with('.')
        && !t.ends_with(':')
}

/// Trims a byte span of `text` to its first and last non-blank byte.
fn trim(text: &str, start: usize, end: usize) -> Option<(usize, usize)> {
    let s = &text[start..end];
    let lead = s.len() - s.trim_start().len();
    let trail = s.len() - s.trim_end().len();
    (lead < s.len()).then(|| (start + lead, end - trail))
}

/// The paragraphs of a saved copy, as trimmed byte spans.
fn paragraphs(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = 0;
    for para in text.split("\n\n") {
        if let Some(span) = trim(text, at, at + para.len()) {
            out.push(span);
        }
        at += para.len() + 2;
    }
    out
}

/// A paragraph's runs of lines between its menu items and table cells.
fn blocks(text: &str, (start, end): (usize, usize)) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut run: Option<usize> = None;
    let mut at = start;
    for line in text[start..end].split('\n') {
        let line_end = at + line.len();
        if chrome(line) {
            if let Some(r) = run.take() {
                out.extend(trim(text, r, at));
            }
        } else if run.is_none() {
            run = Some(at);
        }
        at = line_end + 1;
    }
    if let Some(r) = run {
        out.extend(trim(text, r, end));
    }
    out
}

/// Every passage of every saved copy, in library order then text order. A
/// passage is a run of a paragraph's lines that reads as prose, cut at menu
/// items and table cells; a lone heading isn't one; and one that ends a
/// paragraph on a colon takes the next paragraph, the list it introduces
/// (R4.48).
pub fn passages(sources: &[Source], texts: &SourceTexts) -> Vec<Passage> {
    let mut out = Vec::new();
    for (k, s) in sources.iter().enumerate() {
        let Some(text) = texts.texts.get(&s.id) else {
            continue;
        };
        let paras = paragraphs(text);
        for (i, &para) in paras.iter().enumerate() {
            let bs = blocks(text, para);
            for (j, &(start, mut end)) in bs.iter().enumerate() {
                let b = &text[start..end];
                if !prose(b) || heading(b) {
                    continue;
                }
                if b.ends_with(':') && j + 1 == bs.len() {
                    if let Some(&(_, next_end)) = paras.get(i + 1) {
                        end = next_end;
                    }
                }
                out.push(Passage {
                    source: k,
                    start,
                    end,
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
            licence_note: String::new(),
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
            ahead: Vec::new(),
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
    fn at_most_two_sources_may_run_ahead_of_the_balance() {
        // GP-Q55 B: two money sources past the balance pass when let run
        // ahead; a third, or a name that isn't a source, fails.
        let mut l = lib(vec![
            source("a", "money", "2026-12-11"),
            source("b", "money", "2026-12-11"),
            source("c", "money", "2026-12-11"),
        ]);
        let decks = vec!["money".to_string(), "jobs".to_string()];
        let t = texts(&["a", "b", "c"]);
        l.ahead = vec!["b".into(), "c".into()];
        assert_eq!(problems(&l, &t, &goals(), &decks), Vec::<String>::new());
        l.ahead = vec!["b".into()];
        assert_eq!(
            problems(&l, &t, &goals(), &decks),
            vec!["The decks hold [2, 0] sources; they must be within one of each other.".to_string()]
        );
        l.ahead = vec!["a".into(), "b".into(), "c".into()];
        assert_eq!(
            problems(&l, &t, &goals(), &decks),
            vec!["3 sources are let run ahead; at most 2 may be.".to_string()]
        );
        l.ahead = vec!["b".into(), "z".into()];
        assert_eq!(
            problems(&l, &t, &goals(), &decks),
            vec![
                "z is let run ahead but isn't a source.".to_string(),
                "The decks hold [2, 0] sources; they must be within one of each other.".to_string()
            ]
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

    #[test]
    fn menus_and_headings_are_not_passages_and_a_lead_in_takes_its_list() {
        // R4.48. Offsets by hand: the menu is bytes 0-63, the heading 65-102,
        // the definition 104-159, the lead-in 161-206 and its list 208-251.
        let text = "Law\nThe Fair Labor Standards Act\nRegulations\n29 C.F.R. Part 531\n\n\
                    How are ETFs similar to mutual funds?\n\n\
                    Interest paid on principal and on accumulated interest.\n\n\
                    Examples of transaction fees you pay include:\n\n\
                    Sales loads and commissions on every trade.";
        let mut m = BTreeMap::new();
        m.insert("a".to_string(), text.to_string());
        let t = SourceTexts {
            about: String::new(),
            texts: m,
        };
        let srcs = vec![source("a", "money", "2026-12-11")];
        let spans: Vec<(usize, usize)> = passages(&srcs, &t).iter().map(|p| (p.start, p.end)).collect();
        assert_eq!(spans, vec![(104, 159), (161, 251), (208, 251)]);
        assert_eq!(
            &text[161..251],
            "Examples of transaction fees you pay include:\n\nSales loads and commissions on every trade."
        );
    }
}
