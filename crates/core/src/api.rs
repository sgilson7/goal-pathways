//! The door into the core. The page creates one `App` with the texts of the
//! data files, then calls `act(name, value)` for every button, key, swipe and
//! keystroke, and draws the JSON that comes back: `{"ok": Ui}` or
//! `{"error": "..."}`. Settings, screens and flags all go through `act`, with
//! a dotted name such as `screen.show` (after Peter's Mandible).
//!
//! Unlike the template, the page holds an `App` (through the shim's handle)
//! instead of a state string: the library's passages and the embedding table
//! are parsed once at start, and sending them back on every call would cost
//! more than the rest of the app (SECOND-ORDER.md R3.2). The page still
//! decides nothing: what it draws, stores, downloads and plays is in `Ui`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::chat::{self, Found};
use crate::data::*;
use crate::embed::{self, Vectors};
use crate::intake::{self, Answers, Typed, ADULT_AGE, AUDIENCE_AGE, MAX_AGE, MAX_CENTS, MIN_AGE};
use crate::library::{self, Passage};
use crate::pathways::{self, Deck, PathStep};
use crate::retrieve::{self, Hit, Index, Mode};
use crate::{glossary, goals, rank, save};

fn ok<T: Serialize>(value: &T) -> String {
    serde_json::json!({ "ok": value }).to_string()
}

fn error(message: String) -> String {
    serde_json::json!({ "error": message }).to_string()
}

// ---------------------------------------------------------------- strings

/// A string in strings.json: one line, or several picked by a count.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Lines {
    One(String),
    Many(Vec<String>),
}

impl Lines {
    fn all(&self) -> Vec<String> {
        match self {
            Lines::One(s) => vec![s.clone()],
            Lines::Many(v) => v.clone(),
        }
    }
}

/// Every key the core reads from strings.json. `start` refuses a file that
/// lacks one, so a missing string is found before a reader meets it.
pub const REQUIRED: &[&str] = &[
    "deck.done",
    "deck.confirm",
    "deck.confirm_text",
    "deck.confirm_none",
    "deck.keep_swiping",
    "deck.make_plan",
    "path.more",
    "path.first_one",
    "path.first_many",
    "path.first_from",
    "path.and",
    "path.chart",
    "path.chart_done",
    "path.less",
    "path.step_of",
    "path.back",
    "path.next",
    "path.done_next",
    "path.done_last",
    "path.see_all",
    "path.one_at_a_time",
    "path.keys",
    "path.finished",
    "path.still_help",
    "path.again_text",
    "path.again_yes",
    "path.again_no",
    "path.again_none",
    "deck.again",
    "path.cite_short",
    "chat.simpler_asks",
    "chat.distress_asks",
    "intake.young",
    "chat.pick_asks",
    "chat.pick_things",
    "chat.distress",
    "chat.pick",
    "chat.more_asks",
    "chat.simpler",
    "chat.more_detail",
    "app.title",
    "app.tagline",
    "app.data_error",
    "nav.intake",
    "nav.deck",
    "nav.path",
    "nav.sources",
    "nav.about",
    "nav.criteria",
    "intake.heading",
    "intake.intro",
    "intake.age.label",
    "intake.age.hint",
    "intake.money.label",
    "intake.money.hint",
    "intake.zip.label",
    "intake.zip.hint",
    "intake.goals.label",
    "intake.time_frame.label",
    "intake.experience.label",
    "intake.done",
    "intake.fix",
    "intake.age.missing",
    "intake.age.not_number",
    "intake.age.too_young",
    "intake.age.too_old",
    "intake.money.missing",
    "intake.money.not_number",
    "intake.money.too_precise",
    "intake.money.negative",
    "intake.money.too_much",
    "intake.zip.missing",
    "intake.zip.not_zip",
    "intake.zip.unknown",
    "intake.goals.missing",
    "intake.time_frame.missing",
    "intake.experience.missing",
    "intake.state",
    "intake.state.nc",
    "intake.changed",
    "intake.prefs.label",
    "intake.prefs.hint",
    "intake.more.label",
    "intake.more.hint",
    "intake.progress",
    "intake.words.label",
    "intake.words.hint",
    "intake.words.match",
    "intake.words.matched",
    "intake.words.none",
    "deck.for",
    "deck.progress",
    "deck.keep",
    "deck.skip",
    "deck.keys",
    "deck.empty",
    "deck.steps",
    "deck.explainer",
    "deck.finished",
    "deck.see_path",
    "deck.kept_count",
    "deck.next_deck",
    "path.heading",
    "path.intro",
    "path.intro_one",
    "path.empty",
    "path.topic",
    "path.topic_clear",
    "path.helper",
    "path.cite",
    "path.draft",
    "path.print",
    "path.file",
    "path.keep",
    "path.forget",
    "path.kept",
    "path.forgotten",
    "path.restored",
    "path.examples",
    "path.lose",
    "path.done",
    "path.undone",
    "path.file_head",
    "path.file_foot",
    "path.view",
    "path.start_over",
    "chat.heading",
    "chat.intro",
    "chat.placeholder",
    "chat.send",
    "chat.you",
    "chat.si",
    "chat.empty",
    "chat.found_topic",
    "chat.found_passage",
    "chat.nothing",
    "chat.view",
    "chat.next",
    "chat.no_more",
    "chat.matched",
    "chat.lose",
    "chat.try_heading",
    "chat.try",
    "deck.draft",
    "viewer.mark",
    "chat.rebuilt",
    "chat.add",
    "viewer.step",
    "source.step",
    "chat.cite",
    "sources.heading",
    "sources.intro",
    "sources.open",
    "kind.federal",
    "kind.state",
    "kind.research",
    "kind.company",
    "source.read",
    "source.licence",
    "source.address",
    "source.original",
    "source.back",
    "source.passage",
    "source.draft",
    "about.heading",
    "about.sources",
    "about.scores_heading",
    "about.scores_row",
    "about.scores_means",
    "about.floor",
    "about.fixed",
    "about.mode.words",
    "about.mode.vectors",
    "about.mode.both",
    "criteria.heading",
    "criteria.intro",
    "criteria.row",
    "criteria.gap",
    "save.unreadable",
    "save.newer",
    "save.no_step",
    "clip.label",
];

// ---------------------------------------------------------------- view model

/// One button: the action name and value the page sends back through `act`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Action {
    pub name: String,
    pub value: String,
    pub label: String,
    pub enabled: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub current: bool,
    /// A line icon drawn on the button: path data from look.json.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub icon: Vec<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn action(name: &str, value: &str, label: &str) -> Action {
    Action {
        name: name.into(),
        value: value.into(),
        label: label.into(),
        enabled: true,
        current: false,
        icon: Vec::new(),
    }
}

/// One choice in a form field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Opt {
    pub value: String,
    pub label: String,
    pub on: bool,
    /// A line icon for the choice's tile, or none (GP-Q35 A).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub icon: Vec<String>,
}

/// One form field. `kind` is text, choice (one of) or multi (any of).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Field {
    pub id: String,
    pub kind: String,
    pub label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hint: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub value: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub error: String,
    pub action: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub inputmode: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<Opt>,
    /// A button that acts on what's typed (the goal box's match).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<Action>,
    /// A line under the field saying what that button found.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// A line icon beside the question (P46), or none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub icon: Vec<String>,
}

/// One item in a panel: a step, a chat message, a source, a criterion.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Item {
    pub id: String,
    pub kind: String,
    /// A step's place in its list, counted by the core.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub number: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub badge: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub heading: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub quote: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub helper: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cite: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// The line that any investment can lose value, beside a quote about investing (GP-7).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caution: String,
    #[serde(skip_serializing_if = "is_false")]
    pub done: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    /// An explainer clip drawn beside the step, once it is rendered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip: Option<Clip>,
    /// The step's line icon (GP-Q34 A).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub icon: Vec<String>,
    /// The step's full text, when its More is open (GP-Q33 A).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub more: String,
    /// A chart's bars (T29), every number counted by the core.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<Bar>,
    /// A picture beside a plan group's heading (T55).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<Picture>,
    /// The step's diagram, when its More is open (T55).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagram: Option<Diagram>,
}

/// One bar of the plan's chart (T29): a when group, how long its bar is and
/// how much of it is filled, both in whole percent, and the words beside it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Bar {
    pub label: String,
    pub text: String,
    pub width: u32,
    pub filled: u32,
}

/// A source's saved copy cut around the passage to highlight.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Viewer {
    pub before: String,
    pub mark: String,
    pub after: String,
    /// What the highlighted passage is, when there is one.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// A text box with a button (the side chat's question).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Input {
    pub name: String,
    pub label: String,
    pub placeholder: String,
    pub button: String,
}

/// One block of the screen. Empty fields are left out of the JSON.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Panel {
    pub id: String,
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub heading: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<Item>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    /// A heading over the actions (the chat's suggestions).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub actions_label: String,
    /// Tabs shown above the panel, the current one marked; nothing to press.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<Action>,
    /// A large line icon at the top of the panel (a card's pathway).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub icon: Vec<String>,
    /// A line under the actions.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub foot: String,
    /// How far through the questions you are (P46), counted by the core.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<Bar>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<Input>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<Viewer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip: Option<Clip>,
    /// On a phone the side chat is a sheet at the foot of the screen (GP-Q16
    /// A): this button opens and closes it, and `open` says which it is. A
    /// wide screen shows the chat beside the path and hides the button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toggle: Option<Action>,
    #[serde(skip_serializing_if = "is_false")]
    pub open: bool,
    /// A picture at the top of the panel (T55): a scene or a deck's cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<Picture>,
    /// A small picture beside the heading (T55).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aside: Option<Picture>,
    /// A strip along the panel's foot, under its buttons (T55).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foot_picture: Option<Picture>,
}

/// A term and its definition, for the page's hover hints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hint {
    pub term: String,
    pub definition: String,
}

/// A key the page listens for and the action it sends (E6: every swipe has
/// a key and a button that do the same).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Key {
    pub key: String,
    pub name: String,
    pub value: String,
}

/// What a swipe sends, and how far it must travel, from data/look.json.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Swipe {
    pub left: String,
    pub right: String,
    pub px: i32,
}

/// A file the page offers as a download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Download {
    pub name: String,
    pub text: String,
    pub kind: String,
}

/// Everything the page draws and does after a call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ui {
    pub screen: String,
    pub title: String,
    pub tagline: String,
    pub nav: Vec<Action>,
    pub panels: Vec<Panel>,
    pub hints: Vec<Hint>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<Key>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swipe: Option<Swipe>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// The element the page focuses or scrolls to.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub focus: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download: Option<Download>,
    #[serde(skip_serializing_if = "is_false", rename = "print")]
    pub to_paper: bool,
    /// Text for the saves kit's store, or "" to leave it alone.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub store: String,
    #[serde(skip_serializing_if = "is_false")]
    pub forget: bool,
    /// A save the core refused, for the store to keep beside the new one.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub keep_refused: String,
    /// A clip to play once, over the screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip: Option<Clip>,
    /// Confetti to draw once: the plan was just finished (P47, T52).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub confetti: Vec<[i32; 4]>,
    /// The card just kept or skipped leaves the screen this way, once
    /// (T56): to the right when kept, to the left when skipped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fling: Option<Fling>,
    /// Leaving the page now would lose answers, which are never stored
    /// (GP-Q6 B), so the page asks first (R4.27).
    #[serde(skip_serializing_if = "is_false")]
    pub guard: bool,
}

// ---------------------------------------------------------------- the data

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub swipe_px: i32,
    /// The smallest touch target, in CSS pixels (the mobile kit, D3). The
    /// stylesheet's --touch draws it; a test keeps the two the same.
    pub touch_px: i32,
    /// How many of Start here's steps open with their full text (R4.27).
    pub start_open: usize,
    /// How many pathways Start here's line names before it counts them (R4.27).
    pub start_names: usize,
    /// The confetti when a plan is finished (P47, T52): each piece's left
    /// edge and resting height in percent of the screen, its delay in
    /// milliseconds and its colour (0 to 3). The page only draws them.
    #[serde(default)]
    pub confetti: Vec<[i32; 4]>,
    /// How a kept or skipped card leaves (T56): how far it travels, in
    /// percent of the screen's width, how far it turns, in degrees, and how
    /// long it takes, in milliseconds.
    pub fling: Fling,
    /// Line icons by name (GP-Q34 A): path data on a 24 by 24 grid, drawn
    /// with one stroke. Written by tools/icons/icons.py.
    pub icons: BTreeMap<String, Vec<String>>,
}

/// Everything parsed and derived once at start.
pub struct Data {
    pub strings: BTreeMap<String, Lines>,
    pub intake: IntakeData,
    pub zip3: Zip3,
    pub library: Library,
    pub texts: SourceTexts,
    pub pathways: Pathways,
    pub topics: Topics,
    pub words: Words,
    pub vectors: Vectors,
    pub embed_model: String,
    pub about: About,
    pub blind: Blind,
    pub offtopic: OffTopic,
    pub clips: Clips,
    pub criteria: Criteria,
    pub look: Look,
    pub pictures: Pictures,
    /// The goal box's scores on the written goals (P21); the box shows only
    /// when they meet the set's bar.
    pub goal_scores: goals::GoalScores,
    pub hints: Vec<Hint>,
    pub passages: Vec<Passage>,
    pub index: Index,
}

// Where each picture goes (T55). The page draws what `ui` names and places
// nothing itself. A deck's cover is "deck-" and the deck's id.
const WELCOME: &str = "welcome-signpost";
const QUESTIONS_FOOT: &str = "questions-foot";
const DECK_EMPTY: &str = "deck-empty";
const STILL_HELP: &str = "plan-help";
const FINISHED: &str = "plan-finish";
/// A plan group's picture, by its when id: "Start here" and "Up next".
const WHEN_PICTURES: &[(&str, &str)] = &[("first", "plan-start"), ("soon", "plan-next")];

fn deck_cover(deck: &str) -> String {
    format!("deck-{deck}")
}

/// What's wrong with pictures.json: a picture no place names, a place's
/// group that doesn't exist, or a diagram for a step that doesn't (T55).
fn picture_problems(p: &Pictures, intake: &IntakeData, steps: &[&str]) -> Vec<String> {
    let mut placed: Vec<String> = [WELCOME, QUESTIONS_FOOT, DECK_EMPTY, STILL_HELP, FINISHED]
        .iter()
        .map(|s| s.to_string())
        .collect();
    placed.extend(intake.decks.iter().map(|d| deck_cover(&d.id)));
    placed.extend(WHEN_PICTURES.iter().map(|(_, pic)| pic.to_string()));
    let mut out = Vec::new();
    for (when, _) in WHEN_PICTURES {
        if !intake.when.iter().any(|w| w.id == *when) {
            out.push(format!(
                "A plan picture is placed by group \"{when}\", which intake.json doesn't have."
            ));
        }
    }
    for pic in &p.pictures {
        if !placed.contains(&pic.id) {
            out.push(format!("Picture \"{}\" has no place on the page.", pic.id));
        }
    }
    for (k, dg) in p.diagrams.iter().enumerate() {
        if !steps.contains(&dg.step.as_str()) {
            out.push(format!(
                "Diagram \"{}\" is for step \"{}\", which doesn't exist.",
                dg.id, dg.step
            ));
        }
        if p.diagrams[..k].iter().any(|e| e.step == dg.step) {
            out.push(format!("Step \"{}\" has two diagrams.", dg.step));
        }
        if dg.panels.is_empty() {
            out.push(format!("Diagram \"{}\" has no panels.", dg.id));
        }
    }
    out
}

fn parse<T: for<'de> Deserialize<'de>>(name: &str, text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|e| format!("data/{name}.json: {e}"))
}

/// The numbers a rule decides, by placeholder name, for strings and the
/// glossary (TONE.md rule 4).
fn rule_values() -> Vec<(&'static str, String)> {
    vec![
        ("intake.adult_age", ADULT_AGE.to_string()),
        ("intake.min_age", MIN_AGE.to_string()),
        ("intake.audience_age", AUDIENCE_AGE.to_string()),
        ("intake.max_age", MAX_AGE.to_string()),
        ("intake.max_money", intake::dollars(MAX_CENTS)),
        ("library.max_age_days", library::MAX_AGE_DAYS.to_string()),
        ("library.first_paper_year", library::FIRST_PAPER_YEAR.to_string()),
    ]
}

/// Fills each {name} in a template from the values given. A name with no
/// value is left as it is, so a test can find it.
pub fn fill(template: &str, values: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (k, v) in values {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

impl Data {
    pub fn load(bundle_json: &str, glossary_md: &str) -> Result<Data, String> {
        let b: Bundle = serde_json::from_str(bundle_json).map_err(|e| format!("The bundle: {e}"))?;
        let strings: BTreeMap<String, Lines> = parse("strings", &b.strings)?;
        for k in REQUIRED {
            if !strings.contains_key(*k) {
                return Err(format!("data/strings.json has no \"{k}\"."));
            }
        }
        let intake: IntakeData = parse("intake", &b.intake)?;
        let zip3: Zip3 = parse("zip3", &b.zip3)?;
        let library: Library = parse("library", &b.library)?;
        let texts: SourceTexts = parse("sources", &b.sources)?;
        let pathways: Pathways = parse("pathways", &b.pathways)?;
        let topics: Topics = parse("topics", &b.topics)?;
        let words: Words = parse("words", &b.words)?;
        let embed_data: EmbedData = parse("embed", &b.embed)?;
        let vectors = embed::parse(&embed_data)?;
        let about: About = parse("about", &b.about)?;
        let blind: Blind = parse("blind", &b.blind)?;
        let offtopic: OffTopic = parse("offtopic", &b.offtopic)?;
        let clips: Clips = parse("clips", &b.clips)?;
        let criteria: Criteria = parse("criteria", &b.criteria)?;
        let look: Look = parse("look", &b.look)?;
        let goal_set: GoalSet = parse("goal_set", &b.goal_set)?;
        let pictures: Pictures = parse("pictures", &b.pictures)?;
        let goals: Vec<String> = intake.goals.iter().map(|g| g.id.clone()).collect();
        let decks: Vec<String> = intake.decks.iter().map(|d| d.id.clone()).collect();
        if let Some(p) = library::problems(&library, &texts, &goals, &decks).first() {
            return Err(p.clone());
        }
        let has_icon = |i: &str| look.icons.contains_key(i);
        if let Some(p) = pathways::short_problems(&pathways, &has_icon).first() {
            return Err(p.clone());
        }
        let choices = [
            &intake.goals,
            &intake.decks,
            &intake.when,
            &intake.time_frames,
            &intake.experience,
        ];
        for c in choices.iter().flat_map(|c| c.iter()) {
            if !c.icon.is_empty() && !has_icon(&c.icon) {
                return Err(format!(
                    "Choice \"{}\" names icon \"{}\", which look.json doesn't have.",
                    c.id, c.icon
                ));
            }
        }
        let values = rule_values();
        let hints = glossary::parse(glossary_md)
            .map_err(|e| e.message())?
            .into_iter()
            .map(|e| Hint {
                term: e.term,
                definition: fill(&e.definition, &values),
            })
            .collect();
        let step_ids: Vec<&str> = pathways
            .pathways
            .iter()
            .flat_map(|p| p.steps.iter())
            .chain(topics.topics.iter().flat_map(|t| t.steps.iter()))
            .map(|s| s.id.as_str())
            .collect();
        if let Some(p) = picture_problems(&pictures, &intake, &step_ids).first() {
            return Err(p.clone());
        }
        let passages = library::passages(&library.sources, &texts);
        let passage_texts: Vec<&str> = passages
            .iter()
            .map(|p| &texts.texts[&library.sources[p.source].id][p.start..p.end])
            .collect();
        let index = Index::new(&passage_texts, &words, &vectors);
        let goal_scores = goals::score(&goal_set, &goal_set.held_out, &intake.goals, &words, &vectors);
        Ok(Data {
            strings,
            intake,
            zip3,
            library,
            texts,
            pathways,
            topics,
            words,
            vectors,
            embed_model: embed_data.model,
            about,
            blind,
            offtopic,
            clips,
            criteria,
            look,
            pictures,
            goal_scores,
            hints,
            passages,
            index,
        })
    }

    /// A line icon's path data by name; none for an empty or unknown name
    /// (load refuses a step, pathway or choice naming an unknown one).
    pub fn icon(&self, name: &str) -> Vec<String> {
        self.look.icons.get(name).cloned().unwrap_or_default()
    }

    /// A picture by id, or none when it isn't drawn yet (T55).
    fn picture(&self, id: &str) -> Option<Picture> {
        self.pictures.pictures.iter().find(|p| p.id == id).cloned()
    }

    /// A step's diagram, or none.
    fn diagram(&self, step: &str) -> Option<Diagram> {
        self.pictures.diagrams.iter().find(|g| g.step == step).cloned()
    }

    /// A plan group's picture, by its when id.
    fn when_picture(&self, when: &str) -> Option<Picture> {
        WHEN_PICTURES
            .iter()
            .find(|(w, _)| *w == when)
            .and_then(|(_, pic)| self.picture(pic))
    }

    /// The phrases a string holds, every line of it (the chat's asks).
    pub fn phrases(&self, key: &str) -> Vec<String> {
        self.strings.get(key).map(|l| l.all()).unwrap_or_default()
    }

    /// A string, with the rule values and the given values filled in.
    pub fn s(&self, key: &str, values: &[(&str, String)]) -> String {
        self.pick(key, 0, values)
    }

    /// One of a string's lines, picked by a count.
    pub fn pick(&self, key: &str, count: usize, values: &[(&str, String)]) -> String {
        let lines = self.strings.get(key).map(|l| l.all()).unwrap_or_default();
        let line = chat::pick(&lines, count).to_string();
        fill(&fill(&line, values), &rule_values())
    }

    pub fn source(&self, id: &str) -> Option<(usize, &Source)> {
        self.library.sources.iter().enumerate().find(|(_, s)| s.id == id)
    }

    fn label(&self, choices: &[Choice], id: &str) -> String {
        choices
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.label.clone())
            .unwrap_or_default()
    }

    /// A clip to show, only once it is rendered: its words caption a picture,
    /// and with no picture there is nothing to caption (the step's own text
    /// already says it).
    fn clip(&self, id: &str) -> Option<Clip> {
        self.clips
            .clips
            .iter()
            .find(|c| c.id == id && !c.file.is_empty())
            .cloned()
    }

    /// Every step in the data by id: pathways' and topics'.
    fn step(&self, id: &str) -> Option<&Step> {
        self.pathways
            .pathways
            .iter()
            .flat_map(|p| p.steps.iter())
            .chain(self.topics.topics.iter().flat_map(|t| t.steps.iter()))
            .find(|s| s.id == id)
    }

    /// The source by its publisher only, under a closed step (GP-Q33 A);
    /// More shows the whole cite line.
    fn cite_short(&self, id: &str) -> String {
        match self.source(id) {
            Some((_, s)) => self.s("path.cite_short", &[("publisher", s.publisher.clone())]),
            None => String::new(),
        }
    }

    fn cite_line(&self, id: &str) -> String {
        match self.source(id) {
            Some((_, s)) => self.s(
                "path.cite",
                &[
                    ("publisher", s.publisher.clone()),
                    ("title", s.title.clone()),
                    ("read", s.read.clone()),
                ],
            ),
            None => String::new(),
        }
    }
}

// ---------------------------------------------------------------- the state

/// One line of the side chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Msg {
    pub from_you: bool,
    pub text: String,
    pub hit: Option<Hit>,
    pub topic: Option<usize>,
}

/// What the source viewer marks (R4.49).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Nothing: the source opens at its top.
    Top,
    /// A passage the side chat quoted.
    Passage(usize),
    /// The line a step cites, by byte place in the saved copy.
    Step(usize, usize),
}

/// Where the app is.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub screen: String,
    pub typed: Typed,
    pub problems: Vec<intake::Problem>,
    pub answers: Option<Answers>,
    pub decks: Vec<Deck>,
    /// The answers as they stood when the decks were dealt. Any change
    /// after that and the decks are out of date until dealt again (T26).
    pub dealt: Option<Typed>,
    pub deck_at: usize,
    pub card_at: usize,
    pub kept: Vec<usize>,
    pub swiped: usize,
    pub topic: Option<usize>,
    pub chat: Vec<Msg>,
    pub hits: Vec<Hit>,
    pub hit_at: usize,
    pub replies: usize,
    /// The source open in the viewer, and what it marks.
    pub viewing: Option<(usize, Mark)>,
    pub restored: Option<save::Save>,
    pub done: Vec<String>,
    pub stored: bool,
    pub message: String,
    pub scores: Option<Scores>,
    /// Whether the side chat's sheet is open on a phone (GP-Q16 A).
    pub chat_open: bool,
    /// Whether the card's place shows "Done swiping?" (GP-Q32 A).
    pub confirm: bool,
    /// The plan's steps whose More is open (GP-Q33 A).
    pub more: Vec<String>,
    /// The goal box's words (P21, GP-Q28 A). Held only while the intake
    /// shows, never saved, printed or put in the file; cleared when it's done.
    pub goal_words: String,
    /// Goals the user unticked, which a match doesn't tick again.
    pub declined: Vec<String>,
    /// What the last match found, said under the box.
    pub goal_note: String,
    /// The plan shows every step at once; false shows one at a time, as it
    /// opens (GP-Q52 A, T43).
    pub plan_all: bool,
    /// Which step the plan shows one at a time: its place in the plan's
    /// order. Never saved; what's done already is (GP-Q6 B).
    pub plan_at: usize,
    /// The last step was just marked done: the plan shows "Still need
    /// help?" until Yes or No (P47, T52, GP-Q63 A).
    pub finished: bool,
    /// The decks are the second deal, of pathways not kept yet from every
    /// goal (GP-Q63 A), so a card says that instead of naming your goals.
    pub again: bool,
}

/// The blind set's scores (GP-12, GP-Q14): top-1 and top-3 for the topic,
/// and top-1 for a passage from the topic's sources, for each retrieval.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scores {
    pub count: usize,
    pub rows: Vec<(String, usize, usize, usize)>,
    /// The blind questions the side chat quotes a passage for (P33).
    pub quoted: usize,
    /// The off-topic questions, and how many get no quote (P33).
    pub off: usize,
    pub declined: usize,
}

/// Whether the side chat answers a question with a quote: no fixed reply
/// comes first, and a topic matches (R4.47, GP-Q49 A).
pub fn quotes(d: &Data, q: &str) -> bool {
    chat::fixed(
        q,
        &d.phrases("chat.distress_asks"),
        &d.phrases("chat.pick_asks"),
        &d.phrases("chat.pick_things"),
    )
    .is_none()
        && matches!(
            chat::ask(q, &d.topics.topics, &d.library.sources, &d.passages, &d.index, &d.words, &d.vectors),
            Found::Topic { ref hits, .. } if !hits.is_empty()
        )
}

/// What `act` hands back besides the screen: one-shot things.
#[derive(Default)]
struct Once {
    focus: String,
    download: Option<Download>,
    to_paper: bool,
    store: String,
    forget: bool,
    keep_refused: String,
    clip: Option<Clip>,
    confetti: bool,
    fling: Option<Fling>,
}

pub struct Session {
    pub data: Data,
    pub state: State,
}

/// The app the page holds.
pub struct App {
    session: Result<Session, String>,
}

impl App {
    /// Parses and checks every data file. A problem is kept and reported by
    /// every call, so the page shows it instead of a broken screen.
    pub fn start(bundle_json: &str, glossary_md: &str) -> App {
        let session = Data::load(bundle_json, glossary_md).map(|data| Session {
            data,
            state: State {
                screen: "intake".into(),
                ..State::default()
            },
        });
        App { session }
    }

    pub fn ui(&mut self) -> String {
        self.act("screen.same", "")
    }

    pub fn act(&mut self, name: &str, value: &str) -> String {
        match &mut self.session {
            Err(e) => error(e.clone()),
            Ok(s) => match s.act(name, value) {
                Ok(ui) => ok(&ui),
                Err(e) => error(e),
            },
        }
    }
}

// ---------------------------------------------------------------- actions

impl Session {
    pub fn act(&mut self, name: &str, value: &str) -> Result<Ui, String> {
        let mut once = Once::default();
        self.state.message.clear();
        match name {
            "screen.same" => {}
            "screen.show" => {
                // Going to another screen or opening a source puts the
                // phone's chat sheet away, so what was asked for is in view.
                self.state.chat_open = false;
                self.show(value)?;
            }
            "intake.age" => self.state.typed.age = value.to_string(),
            "intake.money" => self.state.typed.money = value.to_string(),
            "intake.zip" => self.state.typed.zip = value.to_string(),
            "intake.goals" => {
                self.known(&self.data.intake.goals, value)?;
                let g = &mut self.state.typed.goals;
                let d = &mut self.state.declined;
                match g.iter().position(|x| x == value) {
                    Some(k) => {
                        g.remove(k);
                        d.push(value.to_string());
                    }
                    None => {
                        g.push(value.to_string());
                        d.retain(|x| x != value);
                    }
                }
            }
            "intake.words" if self.data.goal_scores.shown => self.state.goal_words = value.to_string(),
            "intake.match" if self.data.goal_scores.shown => self.match_goals(),
            "intake.pref" => {
                // One pick per goal (T27): a second pick in the same group
                // replaces the first, and picking it again clears it.
                let group = self
                    .data
                    .intake
                    .prefs
                    .iter()
                    .find(|g| g.choices.iter().any(|c| c.id == value))
                    .ok_or_else(|| format!("There is no choice \"{value}\"."))?;
                let had = self.state.typed.prefs.iter().any(|p| p == value);
                self.state
                    .typed
                    .prefs
                    .retain(|p| !group.choices.iter().any(|c| &c.id == p));
                if !had {
                    self.state.typed.prefs.push(value.to_string());
                }
            }
            "intake.more" => {
                // The optional questions (P44): a pick toggles; in a question
                // that takes one pick, it replaces the one before.
                let group = self
                    .data
                    .intake
                    .more
                    .iter()
                    .find(|g| g.choices.iter().any(|c| c.id == value))
                    .ok_or_else(|| format!("There is no choice \"{value}\"."))?;
                let more = &mut self.state.typed.more;
                let had = more.iter().any(|p| p == value);
                if had {
                    more.retain(|p| p != value);
                } else {
                    if !group.multi {
                        more.retain(|p| !group.choices.iter().any(|c| &c.id == p));
                    }
                    more.push(value.to_string());
                }
            }
            "intake.time_frame" => {
                self.known(&self.data.intake.time_frames, value)?;
                self.state.typed.time_frame = value.to_string();
            }
            "intake.experience" => {
                self.known(&self.data.intake.experience, value)?;
                self.state.typed.experience = value.to_string();
            }
            "intake.done" => self.intake_done(&mut once),
            "deck.keep" | "deck.skip" => self.swipe(name == "deck.keep", &mut once),
            "deck.done" => {
                self.state.confirm = true;
                once.focus = "card".into();
            }
            "deck.back" => {
                self.state.confirm = false;
                once.focus = "card".into();
            }
            "plan.make" => {
                if self.state.kept.is_empty() {
                    return Err("Nothing is kept, so there's no plan to make.".into());
                }
                self.state.confirm = false;
                self.state.screen = "path".into();
                self.state.plan_at = 0;
                once.clip = self.data.clip("path-built");
                once.focus = "path".into();
            }
            "step.more" => {
                if let Some(k) = self.state.more.iter().position(|m| m == value) {
                    self.state.more.remove(k);
                } else {
                    self.state.more.push(value.to_string());
                }
            }
            "deck.next" => {
                self.next_deck();
            }
            "chat.ask" => {
                self.state.chat_open = true;
                if !self.fixed_reply(value, &mut once) && !self.plan_request(value) {
                    self.ask(value, &mut once);
                }
            }
            "chat.toggle" => {
                self.state.chat_open = !self.state.chat_open;
                if self.state.chat_open {
                    once.focus = "ask".into();
                }
            }
            "chat.next" => self.next_passage(&mut once),
            "topic.clear" => self.state.topic = None,
            // GP-Q46 A: only this button puts a topic's steps first.
            "chat.add" => {
                let t = self.data.topics.topics.iter().position(|t| t.id == value);
                let Some(t) = t else {
                    return Err(format!("No topic \"{value}\"."));
                };
                self.state.topic = Some(t);
                // The topic's steps come first, so one at a time starts there.
                self.state.plan_at = 0;
                // On a phone the sheet covers the plan: put it away so the
                // change the button made is in view.
                if self.state.screen == "path" {
                    self.state.chat_open = false;
                    once.focus = "path".into();
                }
            }
            "source.open" => {
                self.state.chat_open = false;
                self.open_source(value, &mut once)?;
            }
            "plan.print" => {
                // Paper holds every step's full text (P18): More opens on all.
                self.open_all(true);
                once.to_paper = true;
            }
            "plan.file" => once.download = Some(self.plan_file()),
            "plan.keep" => {
                once.store = save::store(&self.save());
                self.state.stored = true;
                self.state.message = self.data.s("path.kept", &[]);
            }
            "plan.forget" => {
                once.forget = true;
                self.state.stored = false;
                self.state.message = self.data.s("path.forgotten", &[]);
            }
            // One step at a time (GP-Q52 A, T43): Back and Next move through
            // the plan in its order; "Done, next step" ticks the step it
            // shows and moves on. Each has a key as well as a button.
            "plan.next" | "plan.back" | "plan.done_next" => {
                let order = self.plan_order();
                let Some(last) = order.len().checked_sub(1) else {
                    return Err("The plan has no steps.".into());
                };
                let at = self.state.plan_at.min(last);
                let before = self.all_done();
                if name == "plan.done_next" {
                    let id = &order[at].step.id;
                    if !self.state.done.contains(id) {
                        self.state.done.push(id.clone());
                    }
                    if self.state.stored {
                        once.store = save::store(&self.save());
                    }
                }
                self.state.plan_at = match name {
                    "plan.back" => at.saturating_sub(1),
                    _ => (at + 1).min(last),
                };
                once.focus = "step-now".into();
                if name == "plan.done_next" {
                    self.finish_if_done(before, &mut once);
                }
            }
            "plan.all" => self.state.plan_all = true,
            "plan.one" => {
                self.state.plan_all = false;
                once.focus = "step-now".into();
            }
            "plan.done" => {
                let before = self.all_done();
                let d = &mut self.state.done;
                match d.iter().position(|x| x == value) {
                    Some(k) => {
                        d.remove(k);
                    }
                    None => d.push(value.to_string()),
                }
                if self.state.stored {
                    once.store = save::store(&self.save());
                }
                self.finish_if_done(before, &mut once);
            }
            // "Still need help?" (P47, T52, GP-Q63 A): Yes deals the
            // pathways not kept yet, from every goal; what's kept there
            // joins this plan. No puts the question away.
            "plan.again" => {
                let decks = self.again_decks();
                if decks.is_empty() {
                    return Err("Every pathway that fits is kept already.".into());
                }
                self.state.decks = decks;
                self.state.again = true;
                self.state.finished = false;
                self.state.deck_at = 0;
                self.state.card_at = 0;
                self.state.confirm = false;
                self.state.screen = "deck".into();
                once.focus = "card".into();
            }
            "plan.finish_close" => {
                self.state.finished = false;
                once.focus = "path".into();
            }
            "plan.start_over" => {
                self.state = State {
                    screen: "intake".into(),
                    ..State::default()
                };
                once.forget = true;
            }
            "save.load" => self.load_save(value, &mut once),
            other => return Err(format!("Unknown action \"{other}\".")),
        }
        Ok(self.ui(once))
    }

    /// Whether an answer changed after the decks were dealt (T26).
    fn answers_changed(&self) -> bool {
        !self.state.decks.is_empty() && self.state.dealt.as_ref() != Some(&self.state.typed)
    }

    /// The Swipe tab opens only on decks dealt from the answers as they are.
    fn can_swipe(&self) -> bool {
        !self.state.decks.is_empty() && !self.answers_changed()
    }

    /// The steps that start open: the first few of Start here, so the
    /// first group says the most (T28, GP-Q40 A) without a long scroll when
    /// many pathways are kept (R4.27). The rest open on More.
    fn opens_first(&self) -> Vec<String> {
        let first = self
            .data
            .intake
            .when
            .first()
            .map(|w| w.id.clone())
            .unwrap_or_default();
        self.path()
            .into_iter()
            .filter(|p| p.step.when == first)
            .map(|p| p.step.id)
            .take(self.data.look.start_open)
            .collect()
    }

    /// Whether a step's More is open. `more` holds the steps flipped from
    /// how they start.
    fn is_open(&self, id: &str, first: &[String]) -> bool {
        first.iter().any(|f| f == id) != self.state.more.iter().any(|m| m == id)
    }

    /// Every step open, or every step closed (the chat's "more detail" and
    /// "simpler", and paper).
    fn open_all(&mut self, open: bool) {
        let first = self.opens_first();
        self.state.more = self
            .path()
            .into_iter()
            .map(|p| p.step.id)
            .filter(|id| first.contains(id) != open)
            .collect();
    }

    fn known(&self, choices: &[Choice], value: &str) -> Result<(), String> {
        if choices.iter().any(|c| c.id == value) {
            Ok(())
        } else {
            Err(format!("There is no choice \"{value}\"."))
        }
    }

    fn show(&mut self, screen: &str) -> Result<(), String> {
        let can = match screen {
            "intake" | "sources" | "about" | "criteria" => true,
            "deck" => self.can_swipe(),
            "path" => self.state.answers.is_some() || self.state.restored.is_some(),
            _ => return Err(format!("There is no screen \"{screen}\".")),
        };
        if can {
            self.state.screen = screen.to_string();
        }
        if screen == "about" && self.state.scores.is_none() {
            self.state.scores = Some(blind_scores(&self.data));
        }
        Ok(())
    }

    /// Ticks the goals the box's words match, except any the user unticked,
    /// and says which matched (GP-Q28 A).
    fn match_goals(&mut self) {
        let d = &self.data;
        let found = goals::matches(&self.state.goal_words, &d.intake.goals, &d.words, &d.vectors);
        for g in &found {
            if !self.state.typed.goals.contains(g) && !self.state.declined.contains(g) {
                self.state.typed.goals.push(g.clone());
            }
        }
        self.state.goal_note = if found.is_empty() {
            d.s("intake.words.none", &[])
        } else {
            let names: Vec<String> = found.iter().map(|g| d.label(&d.intake.goals, g)).collect();
            d.s("intake.words.matched", &[("goals", names.join(", "))])
        };
    }

    fn intake_done(&mut self, once: &mut Once) {
        let known = self.state.answers.as_ref().map(|a| a.state.clone());
        match intake::read(
            &self.state.typed,
            &self.data.intake,
            &self.data.zip3,
            known.as_deref(),
        ) {
            Ok(a) => {
                let ids: Vec<String> = self.data.intake.decks.iter().map(|d| d.id.clone()).collect();
                self.state.decks = pathways::decks(&self.data.pathways.pathways, &ids, &a);
                self.state.answers = Some(a);
                self.state.problems.clear();
                // GP-Q7: the zip code is dropped once it has given a state;
                // GP-Q28 A: the goal box's words once they've ticked goals.
                self.state.typed.zip.clear();
                self.state.goal_words.clear();
                self.state.goal_note.clear();
                self.state.deck_at = 0;
                self.state.card_at = 0;
                self.state.kept.clear();
                self.state.swiped = 0;
                self.state.confirm = false;
                self.state.more.clear();
                self.state.finished = false;
                self.state.again = false;
                self.state.dealt = Some(self.state.typed.clone());
                self.state.screen = "deck".into();
                once.focus = "card".into();
            }
            Err(p) => {
                once.focus = format!("field-{}", p[0].field);
                self.state.problems = p;
                self.state.message = self.data.s("intake.fix", &[]);
            }
        }
    }

    /// Whether every step of the plan is marked done.
    fn all_done(&self) -> bool {
        let order = self.plan_order();
        !order.is_empty() && order.iter().all(|p| self.state.done.contains(&p.step.id))
    }

    /// The plan was just finished: confetti once, and "Still need help?"
    /// (P47, T52). Marking an already finished plan again does neither.
    fn finish_if_done(&mut self, before: bool, once: &mut Once) {
        if !before && self.all_done() {
            self.state.finished = true;
            once.confetti = true;
            once.focus = "finish".into();
        }
    }

    /// The second deal (GP-Q63 A): every pathway that fits the answers for
    /// any goal, less those kept already, in the usual deck order.
    pub fn again_decks(&self) -> Vec<Deck> {
        let Some(a) = &self.state.answers else {
            return Vec::new();
        };
        let mut every = a.clone();
        every.goals = self.data.intake.goals.iter().map(|g| g.id.clone()).collect();
        let ids: Vec<String> = self.data.intake.decks.iter().map(|d| d.id.clone()).collect();
        pathways::decks(&self.data.pathways.pathways, &ids, &every)
            .into_iter()
            .map(|mut dk| {
                dk.pathways.retain(|k| !self.state.kept.contains(k));
                dk
            })
            .filter(|dk| !dk.pathways.is_empty())
            .collect()
    }

    fn swipe(&mut self, keep: bool, once: &mut Once) {
        if self.state.confirm {
            return;
        }
        let Some(deck) = self.state.decks.get(self.state.deck_at) else {
            return;
        };
        let Some(&p) = deck.pathways.get(self.state.card_at) else {
            return;
        };
        if keep && !self.state.kept.contains(&p) {
            self.state.kept.push(p);
        }
        self.state.swiped += 1;
        self.state.card_at += 1;
        // The card leaves the way it was swiped (T56), in place of a clip
        // over the screen.
        once.fling = Some(self.data.look.fling.toward(keep));
        if self.state.card_at >= deck.pathways.len() {
            self.next_deck();
        }
        once.focus = "card".into();
    }

    fn next_deck(&mut self) {
        if self.state.deck_at + 1 < self.state.decks.len() {
            self.state.deck_at += 1;
            self.state.card_at = 0;
        } else {
            // After the last card the question shows in place of a jump to
            // the plan (GP-Q32 A); Make my plan goes there.
            self.state.deck_at = self.state.decks.len();
            self.state.confirm = true;
        }
    }

    /// A question that gets a fixed reply before any search (GP-Q49 A,
    /// GP-7): no quote, no Next passage, and the plan stays as it is.
    fn fixed_reply(&mut self, question: &str, once: &mut Once) -> bool {
        let d = &self.data;
        let key = match chat::fixed(
            question,
            &d.phrases("chat.distress_asks"),
            &d.phrases("chat.pick_asks"),
            &d.phrases("chat.pick_things"),
        ) {
            Some(chat::Fixed::Distress) => "chat.distress",
            Some(chat::Fixed::Pick) => "chat.pick",
            None => return false,
        };
        let text = d.s(key, &[]);
        self.state.hits = Vec::new();
        self.state.hit_at = 0;
        for (from_you, text) in [(true, question.trim().to_string()), (false, text)] {
            self.state.chat.push(Msg {
                from_you,
                text,
                hit: None,
                topic: None,
            });
        }
        once.focus = "chat-last".into();
        true
    }

    /// "Make it simpler" and "more detail" asked in the chat close or open
    /// every step's More, and the chat says so (GP-Q33 A). The headings,
    /// order and sources don't move. Anything else goes to the library.
    fn plan_request(&mut self, question: &str) -> bool {
        let q = question.to_lowercase();
        let asks = |key: &str| self.data.phrases(key).iter().any(|p| q.contains(p.as_str()));
        let reply = if asks("chat.more_asks") {
            self.open_all(true);
            "chat.more_detail"
        } else if asks("chat.simpler_asks") {
            self.open_all(false);
            "chat.simpler"
        } else {
            return false;
        };
        self.state.chat.push(Msg {
            from_you: true,
            text: question.trim().to_string(),
            hit: None,
            topic: None,
        });
        self.state.chat.push(Msg {
            from_you: false,
            text: self.data.s(reply, &[]),
            hit: None,
            topic: None,
        });
        true
    }

    fn ask(&mut self, question: &str, once: &mut Once) {
        let d = &self.data;
        let found = chat::ask(
            question,
            &d.topics.topics,
            &d.library.sources,
            &d.passages,
            &d.index,
            &d.words,
            &d.vectors,
        );
        if found == Found::Empty {
            self.state.message = d.s("chat.empty", &[]);
            return;
        }
        self.state.chat.push(Msg {
            from_you: true,
            text: question.trim().to_string(),
            hit: None,
            topic: None,
        });
        let count = self.state.replies;
        self.state.replies += 1;
        let (hits, topic) = match found {
            Found::Topic { topic, hits, .. } => (hits, Some(topic)),
            _ => (Vec::new(), None),
        };
        if let Some(t) = topic {
            once.clip = d.clip(&d.topics.topics[t].clip);
        }
        self.state.hits = hits;
        self.state.hit_at = 0;
        let msg = match self.state.hits.first() {
            None => {
                let names: Vec<String> = d.topics.topics.iter().map(|t| t.title.clone()).collect();
                Msg {
                    from_you: false,
                    text: d.pick("chat.nothing", count, &[("topics", names.join(", "))]),
                    hit: None,
                    topic: None,
                }
            }
            Some(h) => self.reply(h.clone(), topic, count),
        };
        self.state.chat.push(msg);
        once.focus = "chat-last".into();
    }

    fn reply(&self, h: Hit, topic: Option<usize>, count: usize) -> Msg {
        let d = &self.data;
        let src = &d.library.sources[d.passages[h.passage].source];
        let text = match topic {
            Some(t) => d.pick(
                "chat.found_topic",
                count,
                &[
                    ("topic", d.topics.topics[t].title.clone()),
                    ("publisher", src.publisher.clone()),
                ],
            ),
            None => d.pick(
                "chat.found_passage",
                count,
                &[("publisher", src.publisher.clone())],
            ),
        };
        Msg {
            from_you: false,
            text,
            hit: Some(h),
            topic,
        }
    }

    fn next_passage(&mut self, once: &mut Once) {
        if self.state.hit_at + 1 < self.state.hits.len() {
            self.state.hit_at += 1;
            let h = self.state.hits[self.state.hit_at].clone();
            let count = self.state.replies;
            self.state.replies += 1;
            let m = self.reply(h, None, count);
            self.state.chat.push(m);
        } else {
            let text = self.data.s("chat.no_more", &[]);
            self.state.chat.push(Msg {
                from_you: false,
                text,
                hit: None,
                topic: None,
            });
        }
        once.focus = "chat-last".into();
    }

    /// "ID" opens a source at its top; "ID#N" opens it at passage N;
    /// "ID@STEP" opens it at the line that step cites (R4.49).
    fn open_source(&mut self, value: &str, once: &mut Once) -> Result<(), String> {
        if value.is_empty() {
            self.state.viewing = None;
            self.state.screen = "sources".into();
            return Ok(());
        }
        let (id, passage, step) = match (value.split_once('#'), value.split_once('@')) {
            (Some((id, n)), _) => (
                id,
                Some(n.parse::<usize>().map_err(|_| format!("No passage \"{n}\"."))?),
                None,
            ),
            (None, Some((id, step))) => (id, None, Some(step)),
            (None, None) => (value, None, None),
        };
        let (k, src) = self
            .data
            .source(id)
            .ok_or(format!("There is no source \"{id}\"."))?;
        let mark = match (passage, step) {
            (Some(n), _) => {
                if self.data.passages.get(n).map(|p| p.source) != Some(k) {
                    return Err(format!("Passage {n} isn't in \"{id}\"."));
                }
                Mark::Passage(n)
            }
            (None, Some(step)) => {
                let s = self
                    .data
                    .step(step)
                    .filter(|s| s.cite == id)
                    .ok_or(format!("No step \"{step}\" cites \"{id}\"."))?;
                let quote = if s.quote.is_empty() { &src.quote } else { &s.quote };
                let text = self.data.texts.texts.get(id).map(String::as_str).unwrap_or("");
                let start = text
                    .find(quote.as_str())
                    .ok_or(format!("Step \"{step}\"'s quote isn't in \"{id}\"."))?;
                Mark::Step(start, start + quote.len())
            }
            (None, None) => Mark::Top,
        };
        self.state.viewing = Some((k, mark));
        self.state.screen = "source".into();
        once.focus = if mark != Mark::Top {
            "mark".into()
        } else {
            "viewer".into()
        };
        once.clip = self.data.clip("source-open");
        Ok(())
    }

    /// Your path: from the kept pathways, or the save it was restored from.
    /// The plan's steps in the order the plan shows them: by when they
    /// come, then as `path` gives them. One at a time walks this order.
    pub fn plan_order(&self) -> Vec<PathStep> {
        let path = self.path();
        self.data
            .intake
            .when
            .iter()
            .flat_map(|w| path.iter().filter(move |p| p.step.when == w.id).cloned())
            .collect()
    }

    pub fn path(&self) -> Vec<PathStep> {
        let d = &self.data;
        let topic_steps: Vec<Step> = self
            .state
            .topic
            .map(|t| d.topics.topics[t].steps.clone())
            .unwrap_or_default();
        match &self.state.answers {
            Some(a) => {
                let when: Vec<String> = d.intake.when.iter().map(|w| w.id.clone()).collect();
                let topic_steps: Vec<Step> = topic_steps
                    .into_iter()
                    .filter(|s| pathways::shows(s, a))
                    .collect();
                pathways::combine(
                    &d.pathways.pathways,
                    &self.state.decks,
                    &self.state.kept,
                    &when,
                    &topic_steps,
                    a,
                )
            }
            None => self
                .state
                .restored
                .as_ref()
                .map(|s| {
                    s.steps
                        .iter()
                        .filter_map(|id| d.step(id))
                        .map(|step| PathStep {
                            step: step.clone(),
                            from: None,
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    fn save(&self) -> save::Save {
        let path = self.path();
        let mut sources: Vec<String> = Vec::new();
        for p in &path {
            if !sources.contains(&p.step.cite) {
                sources.push(p.step.cite.clone());
            }
        }
        save::Save {
            version: save::VERSION,
            steps: path.iter().map(|p| p.step.id.clone()).collect(),
            sources,
            topic: self
                .state
                .topic
                .map(|t| self.data.topics.topics[t].id.clone())
                .unwrap_or_default(),
            done: self.state.done.clone(),
        }
    }

    fn load_save(&mut self, text: &str, once: &mut Once) {
        match save::load(text) {
            save::Loaded::Fresh => {}
            save::Loaded::Ready(s) => {
                self.state.topic = self.data.topics.topics.iter().position(|t| t.id == s.topic);
                self.state.done = s.done.clone();
                self.state.restored = Some(s);
                self.state.stored = true;
                self.state.screen = "path".into();
                self.state.message = self.data.s("path.restored", &[]);
            }
            save::Loaded::Refused { why, kept } => {
                once.keep_refused = kept;
                self.state.message = self.data.s(why, &[]);
            }
        }
    }

    /// The plan as a text file: steps, who helps, sources with addresses.
    /// No zip code, age or money (GP-Q6 B, GP-Q7).
    /// The title of the pathway a plan step came from, or of the topic that
    /// put it first.
    fn pathway_title(&self, p: &PathStep) -> String {
        let d = &self.data;
        match p.from {
            Some(i) => d.pathways.pathways[i].title.clone(),
            None => self
                .state
                .topic
                .map(|t| d.topics.topics[t].title.clone())
                .unwrap_or_default(),
        }
    }

    pub fn plan_file(&self) -> Download {
        let d = &self.data;
        let mut text = d.s("path.file_head", &[]);
        text.push_str("\n\n");
        let path = self.path();
        let mut last: Option<String> = None;
        for (k, p) in path.iter().enumerate() {
            let from = self.pathway_title(p);
            if last.as_ref() != Some(&from) {
                text.push_str(&format!("{from}\n\n"));
                last = Some(from);
            }
            let when = d.label(&d.intake.when, &p.step.when);
            text.push_str(&format!("{}. [{when}] {}\n", k + 1, p.step.text));
            if self
                .state
                .answers
                .as_ref()
                .is_some_and(|a| pathways::shows_helper(&p.step, a))
            {
                text.push_str(&format!(
                    "   {}\n",
                    d.s("path.helper", &[("helper", fill(&p.step.helper, &rule_values()))])
                ));
            }
            if let Some((_, s)) = d.source(&p.step.cite) {
                text.push_str(&format!("   {}\n   {}\n", d.cite_line(&s.id), s.url));
            }
            text.push('\n');
        }
        text.push_str(&d.s("path.file_foot", &[]));
        text.push('\n');
        Download {
            name: "your-path.txt".into(),
            text,
            kind: "text/plain".into(),
        }
    }

    // ------------------------------------------------------------ screens

    fn ui(&self, once: Once) -> Ui {
        let d = &self.data;
        let st = &self.state;
        let tab = |id: &str, enabled: bool| Action {
            name: "screen.show".into(),
            value: id.into(),
            label: d.s(&format!("nav.{id}"), &[]),
            enabled,
            current: st.screen == id || (id == "sources" && st.screen == "source"),
            icon: Vec::new(),
        };
        let has_path = st.answers.is_some() || st.restored.is_some();
        let nav = vec![
            tab("intake", true),
            tab("deck", self.can_swipe()),
            tab("path", has_path),
            tab("sources", true),
            tab("about", true),
            tab("criteria", true),
        ];
        let mut keys = Vec::new();
        let mut swipe = None;
        let mut panels = match st.screen.as_str() {
            "deck" => {
                if st.deck_at < st.decks.len() && !st.confirm {
                    keys = vec![
                        Key {
                            key: "ArrowRight".into(),
                            name: "deck.keep".into(),
                            value: String::new(),
                        },
                        Key {
                            key: "ArrowLeft".into(),
                            name: "deck.skip".into(),
                            value: String::new(),
                        },
                    ];
                    swipe = Some(Swipe {
                        left: "deck.skip".into(),
                        right: "deck.keep".into(),
                        px: d.look.swipe_px,
                    });
                }
                self.deck_panels()
            }
            "path" => {
                if !st.plan_all && !self.path().is_empty() {
                    let key = |key: &str, name: &str| Key {
                        key: key.into(),
                        name: name.into(),
                        value: String::new(),
                    };
                    keys = vec![
                        key("ArrowRight", "plan.next"),
                        key("ArrowLeft", "plan.back"),
                        key("d", "plan.done_next"),
                    ];
                }
                self.path_panels()
            }
            "sources" => self.sources_panels(),
            "source" => self.source_panels(),
            "about" => self.about_panels(),
            "criteria" => self.criteria_panels(),
            _ => self.intake_panels(),
        };
        if matches!(st.screen.as_str(), "deck" | "path" | "source") {
            panels.push(self.chat_panel());
        }
        Ui {
            screen: st.screen.clone(),
            title: d.s("app.title", &[]),
            tagline: d.s("app.tagline", &[]),
            nav,
            panels,
            hints: d.hints.clone(),
            keys,
            swipe,
            message: st.message.clone(),
            focus: once.focus,
            download: once.download,
            to_paper: once.to_paper,
            store: once.store,
            forget: once.forget,
            keep_refused: once.keep_refused,
            clip: once.clip,
            confetti: if once.confetti {
                d.look.confetti.clone()
            } else {
                Vec::new()
            },
            fling: once.fling,
            guard: st.typed != Typed::default() || st.answers.is_some(),
        }
    }

    fn intake_panels(&self) -> Vec<Panel> {
        let d = &self.data;
        let t = &self.state.typed;
        let err = |field: &str| -> String {
            self.state
                .problems
                .iter()
                .find(|p| p.field == field)
                .map(|p| d.s(p.key, &[]))
                .unwrap_or_default()
        };
        let text = |id: &str, value: &str, mode: &str| Field {
            id: id.into(),
            kind: "text".into(),
            label: d.s(&format!("intake.{id}.label"), &[]),
            hint: d.s(&format!("intake.{id}.hint"), &[]),
            value: value.into(),
            error: err(id),
            action: format!("intake.{id}"),
            inputmode: mode.into(),
            options: vec![],
            button: None,
            note: String::new(),
            icon: vec![],
        };
        let choice = |id: &str, kind: &str, choices: &[Choice], on: &dyn Fn(&str) -> bool| Field {
            id: id.into(),
            kind: kind.into(),
            label: d.s(&format!("intake.{id}.label"), &[]),
            hint: String::new(),
            value: String::new(),
            error: err(id),
            action: format!("intake.{id}"),
            inputmode: String::new(),
            options: choices
                .iter()
                .map(|c| Opt {
                    value: c.id.clone(),
                    label: c.label.clone(),
                    on: on(&c.id),
                    icon: d.icon(&c.icon),
                })
                .collect(),
            button: None,
            note: String::new(),
            icon: vec![],
        };
        let mut fields = vec![
            text("age", &t.age, "numeric"),
            text("money", &t.money, "decimal"),
            text("zip", &t.zip, "numeric"),
        ];
        // The goal box, above the goals, only when it scored well enough on
        // the written goals (P21, GP-Q28 A).
        if d.goal_scores.shown {
            let mut find = action("intake.match", "", &d.s("intake.words.match", &[]));
            find.icon = d.icon("search");
            fields.push(Field {
                id: "words".into(),
                kind: "words".into(),
                label: d.s("intake.words.label", &[]),
                hint: d.s("intake.words.hint", &[]),
                value: self.state.goal_words.clone(),
                error: String::new(),
                action: "intake.words".into(),
                inputmode: String::new(),
                options: vec![],
                button: Some(find),
                note: self.state.goal_note.clone(),
                icon: vec![],
            });
        }
        fields.extend([
            choice("goals", "multi", &d.intake.goals, &|id| {
                t.goals.iter().any(|g| g == id)
            }),
            choice("time_frame", "choice", &d.intake.time_frames, &|id| {
                t.time_frame == id
            }),
            choice("experience", "choice", &d.intake.experience, &|id| {
                t.experience == id
            }),
        ]);
        // The seventh question (T27, GP-Q40 A): one optional pick for each
        // goal chosen, in the goals' order.
        let groups: Vec<&PrefGroup> = d
            .intake
            .goals
            .iter()
            .filter(|g| t.goals.contains(&g.id))
            .filter_map(|g| d.intake.prefs.iter().find(|p| p.goal == g.id))
            .collect();
        if !groups.is_empty() {
            fields.push(Field {
                id: "prefs".into(),
                kind: "heading".into(),
                label: d.s("intake.prefs.label", &[]),
                hint: d.s("intake.prefs.hint", &[]),
                value: String::new(),
                error: String::new(),
                action: String::new(),
                inputmode: String::new(),
                options: vec![],
                button: None,
                note: String::new(),
                icon: vec![],
            });
        }
        for g in groups {
            let mut f = choice(&format!("pref-{}", g.goal), "choice", &g.choices, &|id| {
                t.prefs.iter().any(|p| p == id)
            });
            f.label = g.label.clone();
            f.action = "intake.pref".into();
            fields.push(f);
        }
        // The optional questions (P44, GP-Q61 A), under their own heading.
        if !d.intake.more.is_empty() {
            fields.push(Field {
                id: "more".into(),
                kind: "heading".into(),
                label: d.s("intake.more.label", &[]),
                hint: d.s("intake.more.hint", &[]),
                value: String::new(),
                error: String::new(),
                action: String::new(),
                inputmode: String::new(),
                options: vec![],
                button: None,
                note: String::new(),
                icon: vec![],
            });
        }
        for g in &d.intake.more {
            let kind = if g.multi { "multi" } else { "choice" };
            let mut f = choice(&format!("more-{}", g.id), kind, &g.choices, &|id| {
                t.more.iter().any(|p| p == id)
            });
            f.label = g.label.clone();
            f.action = "intake.more".into();
            fields.push(f);
        }
        // The question icons (P46), and how many of the questions are
        // answered: a field is a question when it isn't a heading, the goal
        // box, or one of the optional picks.
        for f in fields.iter_mut() {
            if let Some(name) = d.intake.icons.get(&f.id) {
                f.icon = d.icon(name);
            }
        }
        let asked: Vec<&Field> = fields
            .iter()
            .filter(|f| {
                f.kind != "heading"
                    && f.kind != "words"
                    && !f.id.starts_with("pref-")
                    && !f.id.starts_with("more-")
            })
            .collect();
        let answered = asked
            .iter()
            .filter(|f| !f.value.trim().is_empty() || f.options.iter().any(|o| o.on))
            .count();
        let progress = Bar {
            label: String::new(),
            text: d.s(
                "intake.progress",
                &[
                    ("answered", answered.to_string()),
                    ("count", asked.len().to_string()),
                ],
            ),
            width: 100,
            filled: (answered * 100 + asked.len() / 2)
                .checked_div(asked.len())
                .unwrap_or(0) as u32,
        };
        let mut lines = Vec::new();
        if self.answers_changed() {
            lines.push(d.s("intake.changed", &[]));
        }
        if let Some(a) = &self.state.answers {
            let name = d.zip3.names.get(&a.state).cloned().unwrap_or_default();
            lines.push(d.s("intake.state", &[("state", name)]));
            if a.state == "NC" {
                lines.push(d.s("intake.state.nc", &[]));
            }
        }
        vec![Panel {
            id: "intake".into(),
            kind: "form".into(),
            // The questions on screen, counted: the picks are one question
            // and come only once a goal is picked (P31). The optional
            // questions aren't counted (P44).
            heading: d.s(
                "intake.heading",
                &[(
                    "count",
                    fields
                        .iter()
                        .filter(|f| !f.id.starts_with("pref-") && !f.id.starts_with("more"))
                        .count()
                        .to_string(),
                )],
            ),
            text: d.s("intake.intro", &[]),
            lines,
            fields,
            progress: Some(progress),
            actions: vec![action("intake.done", "", &d.s("intake.done", &[]))],
            picture: d.picture(WELCOME),
            foot_picture: d.picture(QUESTIONS_FOOT),
            ..Panel::default()
        }]
    }

    /// A step as an item. On a card it carries no buttons and no draft line
    /// (the card says it once), so Keep and Skip sit right under it.
    /// A step as a card or plan item. On a card: its icon and headline only
    /// (GP-Q35 A). On the plan: icon, headline, one line, source and Done,
    /// and More, which opens the full text with View the source and its
    /// clip (GP-Q33 A).
    fn step_item(&self, s: &Step, done: bool, number: usize, on_card: bool, open: bool) -> Item {
        let d = &self.data;
        let helper = match &self.state.answers {
            Some(a) if pathways::shows_helper(s, a) => {
                d.s("path.helper", &[("helper", fill(&s.helper, &rule_values()))])
            }
            _ => String::new(),
        };
        let mut it = Item {
            id: s.id.clone(),
            kind: "step".into(),
            number: number.to_string(),
            heading: s.headline.clone(),
            helper,
            icon: d.icon(&s.icon),
            done,
            ..Item::default()
        };
        if on_card {
            return it;
        }
        it.text = s.line.clone();
        it.cite = if open {
            d.cite_line(&s.cite)
        } else {
            d.cite_short(&s.cite)
        };
        it.badge = if s.explainer {
            d.s("deck.explainer", &[])
        } else {
            String::new()
        };
        let label = if done { "path.undone" } else { "path.done" };
        let mut tick = action("plan.done", &s.id, &d.s(label, &[]));
        tick.icon = d.icon("check");
        it.actions.push(tick);
        let mut more = action(
            "step.more",
            &s.id,
            &d.s(if open { "path.less" } else { "path.more" }, &[]),
        );
        more.current = open;
        more.icon = d.icon(if open { "less" } else { "more" });
        it.actions.push(more);
        if open {
            it.more = s.text.clone();
            it.actions.push(action(
                "source.open",
                &format!("{}@{}", s.cite, s.id),
                &d.s("path.view", &[]),
            ));
            it.clip = d.clip(&s.clip);
            it.diagram = d.diagram(&s.id);
        }
        it
    }

    fn deck_panels(&self) -> Vec<Panel> {
        let d = &self.data;
        let st = &self.state;
        let Some(a) = &st.answers else {
            return Vec::new();
        };
        let kept = st.kept.len().to_string();
        let mut make = action("plan.make", "", &d.s("deck.make_plan", &[]));
        make.enabled = !st.kept.is_empty();
        let none = if st.kept.is_empty() {
            d.s("deck.confirm_none", &[])
        } else {
            String::new()
        };
        let Some(deck) = st.decks.get(st.deck_at) else {
            // After the last card (GP-Q32 A): nothing left to swipe.
            return vec![Panel {
                id: "card".into(),
                kind: "confirm".into(),
                heading: d.s("deck.finished", &[]),
                text: d.s("deck.kept_count", &[("kept", kept)]),
                actions: vec![make],
                foot: none,
                aside: d.picture(DECK_EMPTY),
                ..Panel::default()
            }];
        };
        if st.confirm {
            return vec![Panel {
                id: "card".into(),
                kind: "confirm".into(),
                heading: d.s("deck.confirm", &[]),
                text: d.s("deck.confirm_text", &[("kept", kept)]),
                actions: vec![action("deck.back", "", &d.s("deck.keep_swiping", &[])), make],
                foot: none,
                aside: d.picture(DECK_EMPTY),
                ..Panel::default()
            }];
        }
        let deck_name = d.label(&d.intake.decks, &deck.id);
        let p = &d.pathways.pathways[deck.pathways[st.card_at]];
        let steps = pathways::steps_for(p, a);
        let any_draft = steps
            .iter()
            .any(|s| d.source(&s.cite).map(|(_, x)| x.draft).unwrap_or(false));
        let mut skip = action("deck.skip", "", &d.s("deck.skip", &[]));
        skip.icon = d.icon("cross");
        let mut keep = action("deck.keep", "", &d.s("deck.keep", &[]));
        keep.icon = d.icon("check");
        let items = steps
            .into_iter()
            .enumerate()
            .map(|(k, s)| self.step_item(s, false, k + 1, true, false))
            .collect();
        let tabs = st
            .decks
            .iter()
            .enumerate()
            .map(|(k, dk)| Action {
                name: "deck.tab".into(),
                value: dk.id.clone(),
                label: d.label(&d.intake.decks, &dk.id),
                enabled: false,
                current: k == st.deck_at,
                icon: d
                    .intake
                    .decks
                    .iter()
                    .find(|c| c.id == dk.id)
                    .map(|c| d.icon(&c.icon))
                    .unwrap_or_default(),
            })
            .collect();
        let progress = d.s(
            "deck.progress",
            &[
                ("at", (st.card_at + 1).to_string()),
                ("count", deck.pathways.len().to_string()),
                ("deck", deck_name.clone()),
                ("decks_at", (st.deck_at + 1).to_string()),
                ("decks", st.decks.len().to_string()),
            ],
        );
        vec![Panel {
            id: "card".into(),
            kind: "card".into(),
            heading: p.title.clone(),
            text: p.blurb.clone(),
            lines: {
                // Which of your goals the card is here for, so a card that
                // fits two goals reads as one (T26).
                let goals: Vec<String> = d
                    .intake
                    .goals
                    .iter()
                    .filter(|g| a.goals.contains(&g.id) && p.goals.contains(&g.id))
                    .map(|g| g.label.clone())
                    .collect();
                let why = if st.again {
                    d.s("deck.again", &[])
                } else {
                    d.s("deck.for", &[("goals", goals.join(", "))])
                };
                let mut lines = vec![why, progress];
                // GP-Q4 A, P26: younger than the app is made for, said once
                // on the first card.
                if a.age < AUDIENCE_AGE && st.deck_at == 0 && st.card_at == 0 {
                    lines.insert(0, d.s("intake.young", &[]));
                }
                if any_draft {
                    lines.push(d.s("deck.draft", &[]));
                }
                lines
            },
            items,
            tabs,
            actions: vec![skip, keep, action("deck.done", "", &d.s("deck.done", &[]))],
            icon: d.icon(&p.icon),
            // the card's clip plays once over the screen as it arrives
            // (`card_clip`); drawn in the card too, it was a picture of the
            // card inside the card (R3.23)
            foot: d.s("deck.keys", &[]),
            // A deck's cover sits above its first card only (T55).
            picture: if st.card_at == 0 {
                d.picture(&deck_cover(&deck.id))
            } else {
                None
            },
            ..Panel::default()
        }]
    }

    /// Start here's line: how many steps, and from which pathways (T28).
    fn first_summary(&self, group: &[&PathStep]) -> String {
        let d = &self.data;
        let mut from: Vec<String> = Vec::new();
        for p in group {
            let t = self.pathway_title(p);
            if !from.contains(&t) {
                from.push(t);
            }
        }
        let and = d.s("path.and", &[]);
        let names = match from.len() {
            0 => String::new(),
            1 => from[0].clone(),
            n => format!("{} {and} {}", from[..n - 1].join(", "), from[n - 1]),
        };
        if group.len() == 1 {
            d.s("path.first_one", &[("pathways", names)])
        } else if from.len() > d.look.start_names {
            // Past a few names the line is a list nobody reads (R4.27).
            d.s(
                "path.first_from",
                &[
                    ("count", group.len().to_string()),
                    ("pathways", from.len().to_string()),
                ],
            )
        } else {
            d.s(
                "path.first_many",
                &[("count", group.len().to_string()), ("pathways", names)],
            )
        }
    }

    /// The plan at a glance (T29, GP-Q40 A): one bar per when group, its
    /// length the group's share of the longest, filled by the steps done.
    fn chart(&self, path: &[PathStep]) -> Option<Item> {
        let d = &self.data;
        let groups: Vec<(&Choice, usize, usize)> = d
            .intake
            .when
            .iter()
            .map(|w| {
                let steps: Vec<&PathStep> = path.iter().filter(|p| p.step.when == w.id).collect();
                let done = steps
                    .iter()
                    .filter(|p| self.state.done.contains(&p.step.id))
                    .count();
                (w, steps.len(), done)
            })
            .filter(|(_, n, _)| *n > 0)
            .collect();
        let longest = groups.iter().map(|(_, n, _)| *n).max()?;
        let pct = |part: usize, whole: usize| -> u32 {
            (part * 100 + whole / 2).checked_div(whole).unwrap_or(0) as u32
        };
        let bars = groups
            .iter()
            .map(|(w, n, done)| Bar {
                label: w.label.clone(),
                text: d.s(
                    "path.chart_done",
                    &[("done", done.to_string()), ("count", n.to_string())],
                ),
                width: pct(*n, longest),
                filled: pct(*done, *n),
            })
            .collect();
        Some(Item {
            id: "chart".into(),
            kind: "chart".into(),
            heading: d.s("path.chart", &[]),
            bars,
            ..Item::default()
        })
    }

    fn path_panels(&self) -> Vec<Panel> {
        let d = &self.data;
        let st = &self.state;
        let path = self.path();
        let mut panels = Vec::new();
        // P47, T52: the plan just finished asks "Still need help?".
        if st.finished {
            let more = !self.again_decks().is_empty();
            let mut actions = Vec::new();
            if more {
                actions.push(action("plan.again", "", &d.s("path.again_yes", &[])));
            }
            actions.push(action("plan.finish_close", "", &d.s("path.again_no", &[])));
            panels.push(Panel {
                id: "finish".into(),
                kind: "finish".into(),
                heading: d.s("path.finished", &[]),
                text: d.s("path.still_help", &[]),
                lines: vec![if more {
                    d.s("path.again_text", &[])
                } else {
                    d.s("path.again_none", &[])
                }],
                actions,
                picture: d.picture(FINISHED),
                aside: d.picture(STILL_HELP),
                ..Panel::default()
            });
        }
        let mut lines = Vec::new();
        if st.restored.is_some() && st.answers.is_none() {
            lines.push(d.s("path.restored", &[]));
        } else {
            // One pathway reads "the pathway", not "1 pathways" (P31, R4.44).
            lines.push(if st.kept.len() == 1 {
                d.s("path.intro_one", &[])
            } else {
                d.s("path.intro", &[("kept", st.kept.len().to_string())])
            });
        }
        let mut actions = Vec::new();
        if let Some(t) = st.topic {
            lines.push(d.s("path.topic", &[("topic", d.topics.topics[t].title.clone())]));
            actions.push(action("topic.clear", "", &d.s("path.topic_clear", &[])));
        }
        if path.is_empty() {
            lines.push(d.s("path.empty", &[]));
        }
        // One draft line for the plan, in place of one under every step.
        if path
            .iter()
            .any(|p| d.source(&p.step.cite).map(|(_, x)| x.draft).unwrap_or(false))
        {
            lines.push(d.s("deck.draft", &[]));
        }
        // Steps grouped by when they come.
        let mut items = Vec::new();
        let first = self.opens_first();
        if let Some(chart) = self.chart(&path) {
            items.push(chart);
        }
        let mut number = 0;
        let order = if st.plan_all {
            Vec::new()
        } else {
            self.plan_order()
        };
        if let Some(last) = order.len().checked_sub(1) {
            // One step at a time (GP-Q52 A, T43): where it comes from, the
            // step open, then Back, "Done, next step" and Next.
            let at = st.plan_at.min(last);
            let p = &order[at];
            lines.push(d.s(
                "path.step_of",
                &[("n", (at + 1).to_string()), ("total", order.len().to_string())],
            ));
            if let Some(w) = d.intake.when.iter().find(|w| w.id == p.step.when) {
                items.push(Item {
                    id: format!("when-{}", w.id),
                    kind: "group".into(),
                    heading: w.label.clone(),
                    icon: d.icon(&w.icon),
                    picture: d.when_picture(&w.id),
                    ..Item::default()
                });
            }
            items.push(Item {
                id: "from-now".into(),
                kind: "pathway".into(),
                heading: self.pathway_title(p),
                ..Item::default()
            });
            let open = self.is_open(&p.step.id, std::slice::from_ref(&p.step.id));
            let mut step = self.step_item(&p.step, st.done.contains(&p.step.id), at + 1, false, open);
            step.id = "step-now".into();
            items.push(step);
            let mut back = action("plan.back", "", &d.s("path.back", &[]));
            back.enabled = at > 0;
            let label = if at == last {
                "path.done_last"
            } else {
                "path.done_next"
            };
            let mut next = action("plan.next", "", &d.s("path.next", &[]));
            next.enabled = at < last;
            items.push(Item {
                id: "step-nav".into(),
                kind: "nav".into(),
                actions: vec![back, action("plan.done_next", "", &d.s(label, &[])), next],
                ..Item::default()
            });
        }
        for (k, w) in d.intake.when.iter().enumerate() {
            if !order.is_empty() {
                break;
            }
            let group: Vec<&PathStep> = path.iter().filter(|p| p.step.when == w.id).collect();
            if group.is_empty() {
                continue;
            }
            items.push(Item {
                id: format!("when-{}", w.id),
                kind: "group".into(),
                heading: w.label.clone(),
                // Start here says what it holds (T28, GP-Q40 A).
                text: if k == 0 {
                    self.first_summary(&group)
                } else {
                    String::new()
                },
                icon: d.icon(&w.icon),
                picture: d.when_picture(&w.id),
                ..Item::default()
            });
            // Inside a when group, a pathway's steps sit together under its
            // title, so a step keeps the pathway it came from (GP-Q39 A, T25).
            let mut last: Option<String> = None;
            for p in group {
                let from = self.pathway_title(p);
                if last.as_ref() != Some(&from) {
                    items.push(Item {
                        id: format!("from-{}-{}", w.id, number + 1),
                        kind: "pathway".into(),
                        heading: from.clone(),
                        ..Item::default()
                    });
                    last = Some(from);
                }
                number += 1;
                let open = self.is_open(&p.step.id, &first);
                items.push(self.step_item(&p.step, st.done.contains(&p.step.id), number, false, open));
            }
        }
        if !order.is_empty() {
            actions.push(action("plan.all", "", &d.s("path.see_all", &[])));
        } else if !path.is_empty() {
            actions.push(action("plan.one", "", &d.s("path.one_at_a_time", &[])));
        }
        actions.extend([
            action("plan.print", "", &d.s("path.print", &[])),
            action("plan.file", "", &d.s("path.file", &[])),
            if st.stored {
                action("plan.forget", "", &d.s("path.forget", &[]))
            } else {
                action("plan.keep", "", &d.s("path.keep", &[]))
            },
            action("plan.start_over", "", &d.s("path.start_over", &[])),
        ]);
        panels.push(Panel {
            id: "path".into(),
            kind: "path".into(),
            heading: d.s("path.heading", &[]),
            lines,
            items,
            actions,
            foot: if order.is_empty() {
                String::new()
            } else {
                d.s("path.keys", &[])
            },
            ..Panel::default()
        });
        // Named examples: the same for every user, beside their source and
        // the line that any investment can lose value (GP-7). None are listed
        // until GP-Q27, and an empty list shows no panel (P31): the line
        // stays, on the plan.
        let investing = path.iter().any(|p| p.step.id.starts_with("inv-"));
        if investing && d.pathways.examples.is_empty() {
            if let Some(p) = panels.iter_mut().find(|p| p.id == "path") {
                p.lines.push(d.s("path.lose", &[]));
            }
        }
        if investing && !d.pathways.examples.is_empty() {
            let items: Vec<Item> = d
                .pathways
                .examples
                .iter()
                .map(|e| Item {
                    id: format!("example-{}", e.name),
                    kind: "example".into(),
                    heading: e.name.clone(),
                    text: e.what.clone(),
                    cite: d.cite_line(&e.cite),
                    ..Item::default()
                })
                .collect();
            let lines = vec![d.s("path.lose", &[])];
            panels.push(Panel {
                id: "examples".into(),
                kind: "list".into(),
                heading: d.s("path.examples", &[]),
                lines,
                items,
                ..Panel::default()
            });
        }
        panels
    }

    fn chat_panel(&self) -> Panel {
        let d = &self.data;
        let n = self.state.chat.len();
        let items = self
            .state
            .chat
            .iter()
            .enumerate()
            .map(|(k, m)| {
                let id = if k + 1 == n {
                    "chat-last".to_string()
                } else {
                    format!("chat-{k}")
                };
                if m.from_you {
                    return Item {
                        id,
                        kind: "you".into(),
                        heading: d.s("chat.you", &[]),
                        text: m.text.clone(),
                        ..Item::default()
                    };
                }
                let mut it = Item {
                    id,
                    kind: "si".into(),
                    heading: d.s("chat.si", &[]),
                    text: m.text.clone(),
                    ..Item::default()
                };
                if let Some(h) = &m.hit {
                    let p = &d.passages[h.passage];
                    let s = &d.library.sources[p.source];
                    it.quote = chat::quote(p, &d.library.sources, &d.texts).to_string();
                    it.cite = d.s(
                        "chat.cite",
                        &[
                            ("publisher", s.publisher.clone()),
                            ("title", s.title.clone()),
                            ("read", s.read.clone()),
                        ],
                    );
                    let mut note = d.s("chat.matched", &[]);
                    if s.deck == "investing" {
                        it.caution = d.s("chat.lose", &[]);
                    }
                    let mut add = None;
                    if let Some(t) = m.topic {
                        if self.state.topic == Some(t) {
                            note = format!(
                                "{} {}",
                                d.s("chat.rebuilt", &[("topic", d.topics.topics[t].title.clone())]),
                                note
                            );
                        } else {
                            add = Some(action("chat.add", &d.topics.topics[t].id, &d.s("chat.add", &[])));
                        }
                    }
                    it.note = note;
                    it.actions = vec![
                        action(
                            "source.open",
                            &format!("{}#{}", s.id, h.passage),
                            &d.s("chat.view", &[]),
                        ),
                        action("chat.next", "", &d.s("chat.next", &[])),
                    ];
                    it.actions.extend(add);
                }
                it
            })
            .collect();
        Panel {
            id: "chat".into(),
            kind: "chat".into(),
            heading: d.s("chat.heading", &[]),
            text: d.s("chat.intro", &[]),
            items,
            actions_label: d.s("chat.try_heading", &[]),
            actions: d
                .strings
                .get("chat.try")
                .map(|l| l.all())
                .unwrap_or_default()
                .iter()
                .map(|q| action("chat.ask", q, q))
                .collect(),
            input: Some(Input {
                name: "chat.ask".into(),
                label: d.s("chat.heading", &[]),
                placeholder: d.s("chat.placeholder", &[]),
                button: d.s("chat.send", &[]),
            }),
            toggle: Some(action(
                "chat.toggle",
                "",
                &d.s(
                    if self.state.chat_open {
                        "chat.close"
                    } else {
                        "chat.open"
                    },
                    &[],
                ),
            )),
            open: self.state.chat_open,
            ..Panel::default()
        }
    }

    fn source_item(&self, s: &Source) -> Item {
        let d = &self.data;
        Item {
            id: format!("source-{}", s.id),
            kind: "source".into(),
            badge: d.s(&format!("kind.{}", s.kind), &[]),
            heading: s.title.clone(),
            text: s.publisher.clone(),
            cite: format!(
                "{} {}",
                d.s("source.read", &[("read", s.read.clone())]),
                d.s("source.licence", &[("licence", s.licence.clone())])
            ),
            note: if s.draft {
                d.s("source.draft", &[])
            } else {
                String::new()
            },
            actions: vec![action("source.open", &s.id, &d.s("sources.open", &[]))],
            ..Item::default()
        }
    }

    fn sources_panels(&self) -> Vec<Panel> {
        let d = &self.data;
        let mut panels = Vec::new();
        for deck in &d.intake.decks {
            let items: Vec<Item> = d
                .library
                .sources
                .iter()
                .filter(|s| s.deck == deck.id)
                .map(|s| self.source_item(s))
                .collect();
            panels.push(Panel {
                id: format!("sources-{}", deck.id),
                kind: "list".into(),
                heading: deck.label.clone(),
                items,
                ..Panel::default()
            });
        }
        panels.insert(
            0,
            Panel {
                id: "sources".into(),
                kind: "text".into(),
                heading: d.s("sources.heading", &[]),
                text: d.s(
                    "sources.intro",
                    &[
                        ("count", d.library.sources.len().to_string()),
                        ("checked", d.library.checked.clone()),
                    ],
                ),
                ..Panel::default()
            },
        );
        panels
    }

    fn source_panels(&self) -> Vec<Panel> {
        let d = &self.data;
        let Some((k, mark)) = self.state.viewing else {
            return self.sources_panels();
        };
        let s = &d.library.sources[k];
        let text = d.texts.texts.get(&s.id).cloned().unwrap_or_default();
        let span = match mark {
            Mark::Passage(n) => Some((d.passages[n].start, d.passages[n].end, "viewer.mark")),
            Mark::Step(a, b) => Some((a, b, "viewer.step")),
            Mark::Top => None,
        };
        let viewer = match span {
            Some((a, b, label)) => Viewer {
                before: text[..a].to_string(),
                mark: text[a..b].to_string(),
                after: text[b..].to_string(),
                label: d.s(label, &[]),
            },
            None => Viewer {
                before: String::new(),
                mark: String::new(),
                after: text,
                label: String::new(),
            },
        };
        let mut lines = vec![
            s.publisher.clone(),
            d.s("source.read", &[("read", s.read.clone())]),
            d.s("source.licence", &[("licence", s.licence.clone())]),
            d.s("source.address", &[("url", s.url.clone())]),
        ];
        match mark {
            Mark::Passage(_) => lines.push(d.s("source.passage", &[])),
            Mark::Step(..) => lines.push(d.s("source.step", &[])),
            Mark::Top => {}
        }
        if s.draft {
            lines.push(d.s("source.draft", &[]));
        }
        vec![Panel {
            id: "viewer".into(),
            kind: "viewer".into(),
            heading: s.title.clone(),
            lines,
            viewer: Some(viewer),
            actions: vec![
                action("source.open", "", &d.s("source.back", &[])),
                Action {
                    name: "link".into(),
                    value: s.url.clone(),
                    label: d.s("source.original", &[]),
                    enabled: true,
                    current: false,
                    icon: Vec::new(),
                },
            ],
            ..Panel::default()
        }]
    }

    fn about_panels(&self) -> Vec<Panel> {
        let d = &self.data;
        let lib = &d.library.sources;
        let count = |k: &str| lib.iter().filter(|s| s.kind == k).count().to_string();
        let scores = self.state.scores.clone().unwrap_or_default();
        let values = vec![
            ("sources", lib.len().to_string()),
            ("federal", count("federal")),
            ("state", count("state")),
            ("research", count("research")),
            ("company", count("company")),
            ("checked", d.library.checked.clone()),
            ("passages", d.passages.len().to_string()),
            ("topics", d.topics.topics.len().to_string()),
            ("words", d.vectors.by_word.len().to_string()),
            ("dims", d.vectors.dims.to_string()),
            ("model", d.embed_model.clone()),
            ("blind", scores.count.to_string()),
        ];
        let mut panels: Vec<Panel> = d
            .about
            .sections
            .iter()
            .enumerate()
            .map(|(k, sec)| Panel {
                id: format!("about-{k}"),
                kind: "text".into(),
                heading: fill(&sec.heading, &values),
                lines: sec
                    .text
                    .iter()
                    .map(|t| fill(&fill(t, &values), &rule_values()))
                    .collect(),
                clip: d.clip(&sec.clip),
                ..Panel::default()
            })
            .collect();
        panels.insert(
            0,
            Panel {
                id: "about".into(),
                kind: "text".into(),
                heading: d.s("about.heading", &[]),
                ..Panel::default()
            },
        );
        panels.push(Panel {
            id: "about-scores".into(),
            kind: "text".into(),
            heading: d.s("about.scores_heading", &values),
            lines: scores
                .rows
                .iter()
                .map(|(mode, t1, t3, p1)| {
                    d.s(
                        "about.scores_row",
                        &[
                            ("mode", mode.clone()),
                            ("top1", t1.to_string()),
                            ("top3", t3.to_string()),
                            ("passage", p1.to_string()),
                            ("count", scores.count.to_string()),
                        ],
                    )
                })
                .chain([
                    d.s("about.scores_means", &[]),
                    d.s(
                        "about.floor",
                        &[
                            ("off", scores.off.to_string()),
                            ("declined", scores.declined.to_string()),
                            ("count", scores.count.to_string()),
                            ("quoted", scores.quoted.to_string()),
                        ],
                    ),
                    d.s("about.fixed", &[]),
                ])
                .collect(),
            ..Panel::default()
        });
        panels.push(Panel {
            id: "about-sources".into(),
            kind: "list".into(),
            heading: d.s("about.sources", &values),
            items: lib.iter().map(|s| self.source_item(s)).collect(),
            ..Panel::default()
        });
        panels
    }

    fn criteria_panels(&self) -> Vec<Panel> {
        let d = &self.data;
        let c = &d.criteria;
        let items = c
            .criteria
            .iter()
            .map(|x| Item {
                id: format!("criterion-{}", x.id),
                kind: "criterion".into(),
                badge: d.s("criteria.row", &[("points", x.points.to_string())]),
                heading: x.name.clone(),
                text: x.rubric.clone(),
                quote: x.evidence.join("\n"),
                note: if x.gap.is_empty() {
                    String::new()
                } else {
                    d.s("criteria.gap", &[("gap", x.gap.clone())])
                },
                ..Item::default()
            })
            .collect();
        vec![Panel {
            id: "criteria".into(),
            kind: "list".into(),
            heading: d.s("criteria.heading", &[]),
            text: d.s("criteria.intro", &[("track", c.track.clone())]),
            items,
            ..Panel::default()
        }]
    }
}

/// Scores the blind set for each retrieval (P7, GP-12): the topic it meant
/// at top-1 and top-3, and whether the best passage comes from one of that
/// topic's sources.
pub fn blind_scores(d: &Data) -> Scores {
    let topics = &d.topics.topics;
    let cards = retrieve::topic_cards(topics);
    let topic_vectors: Vec<Vec<i64>> = topics
        .iter()
        .map(|t| embed::text_vector(&format!("{} {}", t.title, t.text), &d.vectors))
        .collect();
    let mut rows = Vec::new();
    for (mode, label) in [
        (Mode::Words, "words"),
        (Mode::Vectors, "vectors"),
        (Mode::Both, "both"),
    ] {
        let (mut t1, mut t3, mut p1) = (0, 0, 0);
        for r in &d.blind.requests {
            let order: Vec<usize> = match mode {
                Mode::Words => rank::rank(&r.q, &cards, &d.words)
                    .into_iter()
                    .map(|(_, i)| i)
                    .collect(),
                Mode::Vectors | Mode::Both => {
                    let qv = embed::text_vector(&r.q, &d.vectors);
                    let mut v: Vec<(i64, usize)> = topic_vectors
                        .iter()
                        .enumerate()
                        .map(|(i, t)| (embed::cosine_micro(&qv, t), i))
                        .collect();
                    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                    let vec_order: Vec<usize> = v.into_iter().map(|(_, i)| i).collect();
                    if mode == Mode::Vectors {
                        vec_order
                    } else {
                        let w: Vec<usize> = rank::rank(&r.q, &cards, &d.words)
                            .into_iter()
                            .map(|(_, i)| i)
                            .collect();
                        retrieve::fuse(&w, &vec_order)
                            .into_iter()
                            .map(|(_, i)| i)
                            .collect()
                    }
                }
            };
            let ids: Vec<&str> = order.iter().take(3).map(|&i| topics[i].id.as_str()).collect();
            if ids.first() == Some(&r.best.as_str()) {
                t1 += 1;
            }
            if ids.contains(&r.best.as_str()) {
                t3 += 1;
            }
            if let Some(t) = topics.iter().find(|t| t.id == r.best) {
                let own = chat::topic_sources(t, &d.library.sources);
                let hits = retrieve::passages(&r.q, &d.index, &d.words, &d.vectors, mode, &[]);
                if let Some(h) = hits.first() {
                    if own.contains(&d.passages[h.passage].source) {
                        p1 += 1;
                    }
                }
            }
        }
        rows.push((d.s(&format!("about.mode.{label}"), &[]), t1, t3, p1));
    }
    Scores {
        count: d.blind.requests.len(),
        rows,
        quoted: d.blind.requests.iter().filter(|r| quotes(d, &r.q)).count(),
        off: d.offtopic.questions.len(),
        declined: d.offtopic.questions.iter().filter(|q| !quotes(d, q)).count(),
    }
}
