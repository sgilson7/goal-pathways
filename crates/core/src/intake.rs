//! The intake (P4, E1, GP-1, GP-3): the six answers, each read and checked
//! here. The zip code becomes a state and is then dropped (GP-Q7): only the
//! state code leaves this module.

use serde::{Deserialize, Serialize};

use crate::data::{IntakeData, Zip3};

/// The youngest age the app is for (R1.10) and the oldest it accepts.
pub const MIN_AGE: u32 = 13;
/// The youngest age the app is made for (GP-Q4 A: high school, 14 to 18).
/// Younger is accepted with a note (P26).
pub const AUDIENCE_AGE: u32 = 14;
pub const MAX_AGE: u32 = 120;
/// Under this age a step that needs an adult names its helper (GP-6).
pub const ADULT_AGE: u32 = 18;
/// The most money the intake reads, in cents (a billion dollars).
pub const MAX_CENTS: u64 = 100_000_000_000;

/// The answers as typed, kept until the intake is done.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Typed {
    pub age: String,
    pub money: String,
    pub zip: String,
    pub goals: Vec<String>,
    pub time_frame: String,
    pub experience: String,
    /// The seventh question's picks, at most one per goal (T27).
    #[serde(default)]
    pub prefs: Vec<String>,
    /// The optional questions' picks (P44): one each for grade and plans,
    /// any number for what you like to do.
    #[serde(default)]
    pub more: Vec<String>,
}

/// The answers once read. No zip code: only the state it gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answers {
    pub age: u32,
    pub cents: u64,
    pub state: String,
    pub goals: Vec<String>,
    pub time_frame: String,
    pub experience: String,
    /// The seventh question's picks for the goals chosen (T27).
    #[serde(default)]
    pub prefs: Vec<String>,
    /// The optional questions' picks (P44).
    #[serde(default)]
    pub more: Vec<String>,
    /// The optional questions answered, by id: a step that follows one
    /// shows in full to someone who skipped it.
    #[serde(default)]
    pub answered: Vec<String>,
}

/// Why an answer can't be read: a key into strings.json and the values the
/// string's placeholders take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub field: &'static str,
    pub key: &'static str,
}

fn digits_only(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// An age in whole years, MIN_AGE to MAX_AGE.
pub fn age(text: &str) -> Result<u32, Problem> {
    let t = text.trim();
    let p = |key| Problem { field: "age", key };
    if t.is_empty() {
        return Err(p("intake.age.missing"));
    }
    if !digits_only(t) || t.len() > 3 {
        return Err(p("intake.age.not_number"));
    }
    let n: u32 = t.parse().map_err(|_| p("intake.age.not_number"))?;
    if n < MIN_AGE {
        return Err(p("intake.age.too_young"));
    }
    if n > MAX_AGE {
        return Err(p("intake.age.too_old"));
    }
    Ok(n)
}

/// Money as typed ("$1,250.50", "1250", "40.5") to whole cents. Commas
/// must group thousands; at most two digits after the point.
pub fn cents(text: &str) -> Result<u64, Problem> {
    let p = |key| Problem { field: "money", key };
    let mut t = text.trim();
    if t.is_empty() {
        return Err(p("intake.money.missing"));
    }
    if t.starts_with('-') {
        return Err(p("intake.money.negative"));
    }
    t = t.strip_prefix('$').unwrap_or(t).trim();
    let (whole, frac) = match t.split_once('.') {
        Some((w, f)) => (w, f),
        None => (t, ""),
    };
    let whole = if whole.is_empty() && !frac.is_empty() {
        "0"
    } else {
        whole
    };
    let groups: Vec<&str> = whole.split(',').collect();
    let grouped_ok = groups.len() == 1
        || (!groups[0].is_empty() && groups[0].len() <= 3 && groups[1..].iter().all(|g| g.len() == 3));
    let joined: String = groups.concat();
    if !grouped_ok || !digits_only(&joined) || (!frac.is_empty() && !digits_only(frac)) {
        return Err(p("intake.money.not_number"));
    }
    if frac.len() > 2 {
        return Err(p("intake.money.too_precise"));
    }
    if joined.len() > 12 {
        return Err(p("intake.money.too_much"));
    }
    let dollars: u64 = joined.parse().map_err(|_| p("intake.money.not_number"))?;
    let mut c: u64 = 0;
    for (k, b) in frac.bytes().enumerate() {
        let d = (b - b'0') as u64;
        c += if k == 0 { d * 10 } else { d };
    }
    let total = dollars * 100 + c;
    if total > MAX_CENTS {
        return Err(p("intake.money.too_much"));
    }
    Ok(total)
}

/// A zip code ("27601" or "27601-1234") to a state code by its first three
/// digits. The zip itself is not returned.
pub fn state(text: &str, zip3: &Zip3) -> Result<String, Problem> {
    let p = |key| Problem { field: "zip", key };
    let t = text.trim();
    if t.is_empty() {
        return Err(p("intake.zip.missing"));
    }
    let five = match t.split_once('-') {
        Some((a, b)) if b.len() == 4 && digits_only(b) => a,
        Some(_) => return Err(p("intake.zip.not_zip")),
        None => t,
    };
    if five.len() != 5 || !digits_only(five) {
        return Err(p("intake.zip.not_zip"));
    }
    let first3: u32 = five[..3].parse().map_err(|_| p("intake.zip.not_zip"))?;
    zip3.ranges
        .iter()
        .find(|(lo, hi, _)| *lo <= first3 && first3 <= *hi)
        .map(|(_, _, s)| s.clone())
        .ok_or(p("intake.zip.unknown"))
}

fn known(id: &str, choices: &[crate::data::Choice]) -> bool {
    choices.iter().any(|c| c.id == id)
}

/// Reads every answer. All problems come back at once, in the form's order.
/// `kept_state` is the state an earlier ZIP code gave (GP-Q7 keeps it and drops
/// the ZIP code): with the ZIP box left empty, dealing again uses it (T26).
pub fn read(
    typed: &Typed,
    data: &IntakeData,
    zip3: &Zip3,
    kept_state: Option<&str>,
) -> Result<Answers, Vec<Problem>> {
    let mut problems = Vec::new();
    let a = age(&typed.age).map_err(|e| problems.push(e)).ok();
    let c = cents(&typed.money).map_err(|e| problems.push(e)).ok();
    let s = match kept_state {
        Some(k) if typed.zip.trim().is_empty() => Some(k.to_string()),
        _ => state(&typed.zip, zip3).map_err(|e| problems.push(e)).ok(),
    };
    let mut goals: Vec<String> = Vec::new();
    for g in &data.goals {
        if typed.goals.contains(&g.id) {
            goals.push(g.id.clone());
        }
    }
    if goals.is_empty() {
        problems.push(Problem {
            field: "goals",
            key: "intake.goals.missing",
        });
    }
    if !known(&typed.time_frame, &data.time_frames) {
        problems.push(Problem {
            field: "time_frame",
            key: "intake.time_frame.missing",
        });
    }
    if !known(&typed.experience, &data.experience) {
        problems.push(Problem {
            field: "experience",
            key: "intake.experience.missing",
        });
    }
    match (a, c, s) {
        (Some(age), Some(cents), Some(state)) if problems.is_empty() => Ok(Answers {
            age,
            cents,
            state,
            goals: goals.clone(),
            time_frame: typed.time_frame.clone(),
            experience: typed.experience.clone(),
            // A pick only counts for a goal that's still chosen.
            prefs: data
                .prefs
                .iter()
                .filter(|g| goals.contains(&g.goal))
                .flat_map(|g| g.choices.iter())
                .filter(|c| typed.prefs.contains(&c.id))
                .map(|c| c.id.clone())
                .collect(),
            more: data
                .more
                .iter()
                .flat_map(|g| g.choices.iter())
                .filter(|c| typed.more.contains(&c.id))
                .map(|c| c.id.clone())
                .collect(),
            answered: data
                .more
                .iter()
                .filter(|g| g.choices.iter().any(|c| typed.more.contains(&c.id)))
                .map(|g| g.id.clone())
                .collect(),
        }),
        _ => Err(problems),
    }
}

/// Whole cents as dollars for a reader: 125050 -> "$1,250.50", 500 -> "$5".
pub fn dollars(cents: u64) -> String {
    let whole = cents / 100;
    let part = cents % 100;
    let digits = whole.to_string();
    let mut grouped = String::new();
    for (k, ch) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    if part == 0 {
        format!("${grouped}")
    } else {
        format!("${grouped}.{part:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn zips() -> Zip3 {
        Zip3 {
            about: String::new(),
            ranges: vec![(270, 289, "NC".into()), (290, 299, "SC".into())],
            names: BTreeMap::new(),
        }
    }

    #[test]
    fn ages_from_thirteen_to_one_hundred_twenty_are_read() {
        assert_eq!(age("13"), Ok(13));
        assert_eq!(age(" 16 "), Ok(16));
        assert_eq!(age("120"), Ok(120));
        assert_eq!(age("12").unwrap_err().key, "intake.age.too_young");
        assert_eq!(age("121").unwrap_err().key, "intake.age.too_old");
        assert_eq!(age("sixteen").unwrap_err().key, "intake.age.not_number");
        assert_eq!(age("16.5").unwrap_err().key, "intake.age.not_number");
        assert_eq!(age("").unwrap_err().key, "intake.age.missing");
    }

    #[test]
    fn money_is_read_to_whole_cents() {
        // Worked by hand: $1,250.50 is 1250 dollars and 50 cents.
        assert_eq!(cents("$1,250.50"), Ok(125_050));
        assert_eq!(cents("1250"), Ok(125_000));
        assert_eq!(cents("40.5"), Ok(4_050));
        assert_eq!(cents(".75"), Ok(75));
        assert_eq!(cents("0"), Ok(0));
        assert_eq!(cents("12,34").unwrap_err().key, "intake.money.not_number");
        assert_eq!(cents("1.234").unwrap_err().key, "intake.money.too_precise");
        assert_eq!(cents("-5").unwrap_err().key, "intake.money.negative");
        assert_eq!(cents("lots").unwrap_err().key, "intake.money.not_number");
        assert_eq!(cents("2,000,000,000").unwrap_err().key, "intake.money.too_much");
    }

    #[test]
    fn a_zip_code_becomes_a_state_by_its_first_three_digits() {
        assert_eq!(state("27601", &zips()), Ok("NC".into()));
        assert_eq!(state("28999-1234", &zips()), Ok("NC".into()));
        assert_eq!(state("29201", &zips()), Ok("SC".into()));
        assert_eq!(state("10001", &zips()).unwrap_err().key, "intake.zip.unknown");
        assert_eq!(state("2760", &zips()).unwrap_err().key, "intake.zip.not_zip");
        assert_eq!(state("27601-12", &zips()).unwrap_err().key, "intake.zip.not_zip");
    }

    #[test]
    fn dollars_are_written_with_commas_and_cents() {
        assert_eq!(dollars(125_050), "$1,250.50");
        assert_eq!(dollars(500), "$5");
        assert_eq!(dollars(100_000_000), "$1,000,000");
        assert_eq!(dollars(7), "$0.07");
    }
}
