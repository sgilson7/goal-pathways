//! The data files the core reads, as types. The page fetches each file and
//! hands the texts to the core in one bundle (`Bundle`); the core parses and
//! checks them before the first screen. Nothing here decides anything.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The texts of every data file, keyed by name, as the page fetched them.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bundle {
    pub strings: String,
    pub intake: String,
    pub zip3: String,
    pub library: String,
    pub sources: String,
    pub pathways: String,
    pub topics: String,
    pub words: String,
    pub embed: String,
    pub about: String,
    pub blind: String,
    pub clips: String,
    pub criteria: String,
    pub look: String,
    pub goal_set: String,
    pub offtopic: String,
    pub pictures: String,
}

// ---- intake.json ----

/// One choice in a question: the value the core keeps and the label shown.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub label: String,
    /// A line icon from look.json drawn on the choice's tile, or empty (GP-Q35 A).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// What people type for a goal, matched by the goal box and never shown
    /// (P21, GP-Q28 A). Empty for every other choice.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntakeData {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub goals: Vec<Choice>,
    pub time_frames: Vec<Choice>,
    pub experience: Vec<Choice>,
    pub decks: Vec<Choice>,
    pub when: Vec<Choice>,
    /// The seventh question (T27, GP-Q40 A): for each goal, one optional
    /// pick of what would help most. A pick puts the pathways that name it
    /// first in their deck.
    #[serde(default)]
    pub prefs: Vec<PrefGroup>,
    /// Three optional questions (P44, GP-Q61 A): grade, what you like to
    /// do, and the plan after high school. A pick puts the pathways that
    /// name it in `more` nearer the front of their deck.
    #[serde(default)]
    pub more: Vec<MoreGroup>,
    /// A line icon from look.json for each of the six questions, by field
    /// id (P46: the team's mockup puts one beside each question).
    #[serde(default)]
    pub icons: std::collections::BTreeMap<String, String>,
}

/// One optional question: its id, its words, whether it takes several
/// picks, and its picks.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoreGroup {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub multi: bool,
    pub choices: Vec<Choice>,
}

/// One goal's follow-up: its question and its picks.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefGroup {
    pub goal: String,
    pub label: String,
    pub choices: Vec<Choice>,
}

// ---- zip3.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zip3 {
    #[serde(rename = "_about", default)]
    pub about: String,
    /// [first, last, state]: zip codes whose first three digits fall in
    /// first..=last belong to the state.
    pub ranges: Vec<(u32, u32, String)>,
    /// State code to the state's name.
    pub names: BTreeMap<String, String>,
}

// ---- library.json and sources.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub kind: String,
    pub url: String,
    pub publisher: String,
    pub title: String,
    pub year: u32,
    pub read: String,
    pub licence: String,
    /// A note for the person about the licence; never drawn (P30).
    #[serde(default)]
    pub licence_note: String,
    pub quote: String,
    pub goals: Vec<String>,
    pub deck: String,
    pub ages: (u32, u32),
    pub experience: Vec<String>,
    pub state: String,
    pub draft: bool,
    #[serde(default)]
    pub cut: Vec<(String, Option<String>)>,
    #[serde(default)]
    pub drop: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub checked: String,
    /// Sources left out of the decks' balance (GP-Q55 B: the two extra debt
    /// sources), at most `library::MAX_AHEAD`.
    #[serde(default)]
    pub ahead: Vec<String>,
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceTexts {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub texts: BTreeMap<String, String>,
}

// ---- pathways.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    /// The full step, shown when More is open and on paper.
    pub text: String,
    /// The step in a few words, on the card and the plan (GP-Q33 A).
    pub headline: String,
    /// The step in one short line under the headline on the plan.
    pub line: String,
    /// The library id the step cites (GP-4).
    pub cite: String,
    /// The source's own words the step rests on, found in its saved copy;
    /// empty means the source's `quote` (R4.49).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quote: String,
    /// When in the path the step comes: an id from intake.json's `when`.
    pub when: String,
    /// Who has to help someone under the adult age, or empty (GP-6).
    #[serde(default)]
    pub helper: String,
    /// A step that teaches an idea rather than asks for an act.
    #[serde(default)]
    pub explainer: bool,
    /// Shown only to someone whose zip code is in this state.
    #[serde(default)]
    pub state: String,
    /// The ages a step is for, youngest and oldest; none means every age
    /// its pathway takes (P26: the 14-and-15 work rule isn't for a 16-year-old).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ages: Option<(u32, u32)>,
    /// An explainer clip from clips.json drawn beside the step, or empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub clip: String,
    /// The line icon from look.json drawn beside the step (GP-Q34 A).
    pub icon: String,
    /// Shown only for these picks of one optional question, or to someone
    /// who skipped that question (P43: the job fields you said you like).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<Only>,
}

/// The optional question a step follows and the picks it's for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Only {
    pub question: String,
    pub picks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pathway {
    pub id: String,
    pub deck: String,
    pub title: String,
    pub blurb: String,
    pub goals: Vec<String>,
    pub ages: (u32, u32),
    pub time_frames: Vec<String>,
    pub experience: Vec<String>,
    #[serde(default)]
    pub state: String,
    /// The pathway fits only someone with at least this much money, in cents.
    #[serde(default)]
    pub min_cents: u64,
    /// ...and at most this much, in cents (0: no ceiling).
    #[serde(default)]
    pub max_cents: u64,
    pub steps: Vec<Step>,
    /// A clip id from clips.json shown as the card arrives, or empty.
    #[serde(default)]
    pub clip: String,
    /// The line icon from look.json drawn large on the card (GP-Q34 A).
    pub icon: String,
    /// The seventh question's picks this pathway answers (T27): picked, it
    /// comes first in its deck.
    #[serde(default)]
    pub prefs: Vec<String>,
    /// The optional questions' picks this pathway answers (P44): each one
    /// picked moves it nearer the front of its deck.
    #[serde(default)]
    pub more: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pathways {
    #[serde(rename = "_about", default)]
    pub about: String,
    /// Named ETF examples (GP-7 as GP-Q20 B rewrote it): the same for every
    /// user. Empty until Sam chooses them (R2.7, GP-Q27).
    pub examples: Vec<Example>,
    pub pathways: Vec<Pathway>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Example {
    pub name: String,
    pub what: String,
    pub cite: String,
}

// ---- topics.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    pub id: String,
    pub deck: String,
    pub title: String,
    /// The words people use for the topic, ranked with the title.
    pub text: String,
    /// The explainer steps that go first when the path is rebuilt.
    pub steps: Vec<Step>,
    #[serde(default)]
    pub clip: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topics {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub topics: Vec<Topic>,
}

// ---- words.json (M.A.T.H. Happens' kidwords.json, cut to what ranks) ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub stop: Vec<String>,
    pub same: BTreeMap<String, String>,
}

// ---- embed.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmbedData {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub model: String,
    pub licence: String,
    pub dims: usize,
    pub scale: i64,
    /// Each word, then its vector as whole numbers separated by spaces.
    pub words: Vec<(String, String)>,
}

// ---- blind.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlindRequest {
    pub q: String,
    /// The topic id the writer meant.
    pub best: String,
    /// The deck the writer meant.
    pub deck: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blind {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub requests: Vec<BlindRequest>,
}

/// Questions the library has no answer for (R4.47): the side chat should
/// quote nothing for them. About counts how many it turns away (P33).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OffTopic {
    #[serde(rename = "_about", default)]
    pub about: String,
    #[serde(rename = "_about_2", default)]
    pub about_2: String,
    pub questions: Vec<String>,
}

// ---- goal_set.json ----

/// One written goal and the goals it means ([] for none of them).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalLine {
    pub q: String,
    pub goals: Vec<String>,
}

/// What the goal box must score on the written goals to be shown, in whole percents.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalBar {
    pub hit_pct: u32,
    pub wrong_pct_max: u32,
    pub none_pct: u32,
}

/// The written goals the goal box is scored on (P21), never edited to raise a score.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalSet {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub bar: GoalBar,
    /// The lines the matcher was built with in view.
    pub lines: Vec<GoalLine>,
    /// Lines written after the matcher was changed, which decide whether the box shows.
    pub held_out: Vec<GoalLine>,
}

// ---- about.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AboutSection {
    pub heading: String,
    pub text: Vec<String>,
    /// An explainer clip drawn under the section, or empty.
    #[serde(default)]
    pub clip: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct About {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub sections: Vec<AboutSection>,
}

// ---- clips.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    pub id: String,
    /// The words shown beside the clip, and alone under reduced motion.
    pub words: String,
    /// The rendered file under media/, or empty until it is rendered.
    pub file: String,
    /// The still shown under reduced motion.
    pub still: String,
    /// The rendered file and still in the dark scheme.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub file_dark: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub still_dark: String,
    /// The worked example an explainer draws, its numbers from `explain.rs`.
    #[serde(default, skip_serializing)]
    pub figure: Option<Figure>,
    /// The words drawn inside the picture, with {name} for the numbers
    /// `explain.rs` fills in.
    #[serde(default, skip_serializing)]
    pub labels: BTreeMap<String, String>,
}

/// A worked example from a library source: whole cents, basis points
/// (hundredths of a percent) and whole years.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    /// fees, compound or split.
    pub kind: String,
    /// The library id the example's numbers come from.
    pub cite: String,
    #[serde(default)]
    pub start_cents: u64,
    #[serde(default)]
    pub growth_bp: u64,
    #[serde(default)]
    pub fees_bp: Vec<u64>,
    #[serde(default)]
    pub years: u32,
    #[serde(default)]
    pub parts_pct: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clips {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub clips: Vec<Clip>,
}

// ---- look.json's fling ----

/// How a kept or skipped card leaves the screen (T56), from look.json: `x`
/// in percent of the screen's width, `deg` in degrees, `ms` in milliseconds.
/// The page only moves the card by these numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fling {
    pub x: i32,
    pub deg: i32,
    pub ms: i32,
}

impl Fling {
    /// Kept goes right, skipped goes left: the same way as the swipe.
    pub fn toward(self, keep: bool) -> Fling {
        let way = if keep { 1 } else { -1 };
        Fling {
            x: way * self.x.abs(),
            deg: way * self.deg.abs(),
            ms: self.ms,
        }
    }
}

// ---- pictures.json ----

/// A picture Astra drew (T55), as tools/astra/art.py wrote it after every
/// check passed: its file under web/ and its size in CSS pixels. It says
/// nothing a reader needs, so the page gives it no words (alt="").
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    pub id: String,
    pub file: String,
    pub w: i32,
    pub h: i32,
}

/// One panel of a step's diagram and its caption, taken from the step's
/// own words (tools/astra/art.py refuses any other).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub file: String,
    pub caption: String,
}

/// A step's small diagram: its panels in reading order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Diagram {
    pub id: String,
    pub step: String,
    pub w: i32,
    pub h: i32,
    pub panels: Vec<Frame>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pictures {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub pictures: Vec<Picture>,
    pub diagrams: Vec<Diagram>,
}

// ---- criteria.json ----

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub id: String,
    pub name: String,
    pub points: u32,
    /// Where the description sits in the 2027 guidebook's text (P34).
    pub lines: [u32; 2],
    pub rubric: String,
    pub evidence: Vec<String>,
    pub gap: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criteria {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub track: String,
    pub criteria: Vec<Criterion>,
}
