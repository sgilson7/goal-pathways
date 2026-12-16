//! The pathway engine (P5, E4) and the combining rule (P6, E7).
//!
//! From the answers to the decks: each deck holds the pathways that fit, best
//! experience match first, then the data's order. Every pathway that fits
//! is dealt (T48, GP-Q59 A; four per deck until round 6).
//! From the pathways kept to your path: each step once, in order of when it
//! comes, then deck, then the pathway's place, then the step's place.

use crate::data::{Pathway, Pathways, Step};
use crate::intake::{Answers, ADULT_AGE};

/// The deck shown first when investing is a goal, and last otherwise
/// (GP-Q21 A).
pub const INVESTING: &str = "investing";

/// One deck: its id and the places (in `pathways.json`) of its pathways.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deck {
    pub id: String,
    pub pathways: Vec<usize>,
}

/// Whether a pathway fits the answers. Experience only orders the deck.
pub fn fits(p: &Pathway, a: &Answers) -> bool {
    p.goals.iter().any(|g| a.goals.contains(g))
        && p.ages.0 <= a.age
        && a.age <= p.ages.1
        && p.time_frames.contains(&a.time_frame)
        && (p.state.is_empty() || p.state == a.state)
        && a.cents >= p.min_cents
        && (p.max_cents == 0 || a.cents <= p.max_cents)
}

/// The deck order: the data's order, with investing moved to the front when
/// it's a goal and to the back when it isn't.
pub fn deck_order(decks: &[String], a: &Answers) -> Vec<String> {
    let mut rest: Vec<String> = decks.iter().filter(|d| *d != INVESTING).cloned().collect();
    if !decks.iter().any(|d| d == INVESTING) {
        return rest;
    }
    if a.goals.iter().any(|g| g == INVESTING) {
        rest.insert(0, INVESTING.to_string());
    } else {
        rest.push(INVESTING.to_string());
    }
    rest
}

/// The decks for these answers. A deck with no pathway that fits is left out.
pub fn decks(all: &[Pathway], deck_ids: &[String], a: &Answers) -> Vec<Deck> {
    let mut out = Vec::new();
    for id in deck_order(deck_ids, a) {
        let mut fitting: Vec<usize> = (0..all.len())
            .filter(|&k| all[k].deck == id && fits(&all[k], a))
            .collect();
        // The pathway naming the most of your picks comes first: the
        // seventh question's (T27) and the optional questions' (P44). Then
        // the best experience match, then the data's order. Every one that
        // fits is dealt (GP-Q59 A), so a pick changes the order, not the cards.
        let picked = |k: usize| {
            all[k].prefs.iter().filter(|p| a.prefs.contains(p)).count()
                + all[k].more.iter().filter(|p| a.more.contains(p)).count()
        };
        fitting.sort_by_key(|&k| {
            (
                std::cmp::Reverse(picked(k)),
                !all[k].experience.contains(&a.experience),
                k,
            )
        });
        let chosen: Vec<usize> = fitting;
        if !chosen.is_empty() {
            out.push(Deck { id, pathways: chosen });
        }
    }
    out
}

/// The steps of a pathway this person sees: a state's steps only in that
/// state, and a step with ages only to those ages (P26).
pub fn steps_for<'a>(p: &'a Pathway, a: &Answers) -> Vec<&'a Step> {
    p.steps.iter().filter(|s| shows(s, a)).collect()
}

/// Whether this person sees a step, from a pathway or a chat topic: its
/// state, if it has one, and its ages, if it has them (P26).
pub fn shows(s: &Step, a: &Answers) -> bool {
    (s.state.is_empty() || s.state == a.state)
        && s.ages.is_none_or(|(lo, hi)| lo <= a.age && a.age <= hi)
        && s.only
            .as_ref()
            .is_none_or(|o| !a.answered.contains(&o.question) || o.picks.iter().any(|p| a.more.contains(p)))
}

/// Whether a step's helper note shows: someone under the adult age, and a
/// step that names one (GP-6).
pub fn shows_helper(s: &Step, a: &Answers) -> bool {
    a.age < ADULT_AGE && !s.helper.is_empty()
}

/// One step of your path and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStep {
    pub step: Step,
    /// The pathway it came from (its place in `pathways.json`), or None for
    /// a topic's explainer step.
    pub from: Option<usize>,
}

/// Combines the kept pathways into your path (GP-9, GP-10). `kept` holds
/// pathway places in the order the decks were shown. `when` is the order of
/// the `when` ids. A step shared by two pathways comes once, where it first
/// sorts. Topic steps, when a topic rebuilt the path, go first in their own
/// order (P8).
pub fn combine(
    all: &[Pathway],
    decks: &[Deck],
    kept: &[usize],
    when: &[String],
    topic_steps: &[Step],
    a: &Answers,
) -> Vec<PathStep> {
    let rank = |w: &str| when.iter().position(|x| x == w).unwrap_or(when.len());
    // (when, deck, place in deck, place in pathway)
    let mut keyed: Vec<((usize, usize, usize, usize), PathStep)> = Vec::new();
    for (d, deck) in decks.iter().enumerate() {
        for (place, &p) in deck.pathways.iter().enumerate() {
            if !kept.contains(&p) {
                continue;
            }
            for (s, step) in steps_for(&all[p], a).into_iter().enumerate() {
                keyed.push((
                    (rank(&step.when), d, place, s),
                    PathStep {
                        step: step.clone(),
                        from: Some(p),
                    },
                ));
            }
        }
    }
    keyed.sort_by_key(|x| x.0);
    let mut out: Vec<PathStep> = Vec::new();
    for t in topic_steps {
        if !out.iter().any(|o| o.step.id == t.id) {
            out.push(PathStep {
                step: t.clone(),
                from: None,
            });
        }
    }
    for (_, ps) in keyed {
        if !out.iter().any(|o| o.step.id == ps.step.id) {
            out.push(ps);
        }
    }
    out
}

/// The most words a step's headline may have (GP-Q33 A).
pub const HEADLINE_WORDS: usize = 6;
/// The most words a step's line may have.
pub const LINE_WORDS: usize = 15;

/// What's wrong with the plan's short words and pictures (GP-Q33 A, GP-Q34
/// A): every step needs a headline and a line within their word caps and an
/// icon `has_icon` knows; every pathway needs an icon.
pub fn short_problems(p: &Pathways, has_icon: &dyn Fn(&str) -> bool) -> Vec<String> {
    let words = |t: &str| t.split_whitespace().count();
    let mut out = Vec::new();
    for pw in &p.pathways {
        if !has_icon(&pw.icon) {
            out.push(format!(
                "Pathway \"{}\" names icon \"{}\", which look.json doesn't have.",
                pw.id, pw.icon
            ));
        }
        for st in &pw.steps {
            let (h, l) = (words(&st.headline), words(&st.line));
            if h == 0 || h > HEADLINE_WORDS {
                out.push(format!(
                    "Step \"{}\" has a headline of {h} words; it needs 1 to {HEADLINE_WORDS}.",
                    st.id
                ));
            }
            if l == 0 || l > LINE_WORDS {
                out.push(format!(
                    "Step \"{}\" has a line of {l} words; it needs 1 to {LINE_WORDS}.",
                    st.id
                ));
            }
            if !has_icon(&st.icon) {
                out.push(format!(
                    "Step \"{}\" names icon \"{}\", which look.json doesn't have.",
                    st.id, st.icon
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(id: &str, when: &str) -> Step {
        Step {
            id: id.into(),
            text: format!("Do {id}."),
            headline: format!("Do {id}"),
            line: format!("Do {id} now."),
            cite: "src".into(),
            quote: String::new(),
            when: when.into(),
            helper: String::new(),
            explainer: false,
            state: String::new(),
            ages: None,
            clip: String::new(),
            icon: "check".into(),
            only: None,
        }
    }

    fn pathway(id: &str, deck: &str, exp: &[&str], steps: Vec<Step>) -> Pathway {
        Pathway {
            id: id.into(),
            deck: deck.into(),
            title: id.into(),
            blurb: String::new(),
            goals: vec!["money".into(), "investing".into()],
            ages: (13, 120),
            time_frames: vec!["year".into(), "few".into()],
            experience: exp.iter().map(|e| e.to_string()).collect(),
            state: String::new(),
            min_cents: 0,
            max_cents: 0,
            steps,
            clip: String::new(),
            icon: "check".into(),
            prefs: Vec::new(),
            more: Vec::new(),
        }
    }

    fn answers(goals: &[&str]) -> Answers {
        Answers {
            age: 16,
            cents: 50_000,
            state: "NC".into(),
            goals: goals.iter().map(|g| g.to_string()).collect(),
            time_frame: "year".into(),
            experience: "new".into(),
            prefs: Vec::new(),
            more: Vec::new(),
            answered: Vec::new(),
        }
    }

    fn when() -> Vec<String> {
        vec!["first".into(), "soon".into(), "later".into()]
    }

    #[test]
    fn investing_goes_first_only_when_it_is_a_goal() {
        let ids: Vec<String> = ["investing", "education", "money", "jobs"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(deck_order(&ids, &answers(&["investing"]))[0], "investing");
        assert_eq!(
            deck_order(&ids, &answers(&["money"])),
            vec!["education", "money", "jobs", "investing"]
        );
    }

    #[test]
    fn a_deck_puts_the_experience_match_first_and_deals_every_one() {
        // Six money pathways; m3 and m5 are for "new", the rest for "lots".
        // All six are dealt (GP-Q59 A): the matches, then the data's order.
        let all: Vec<Pathway> = (0..6)
            .map(|k| {
                let exp = if k == 3 || k == 5 { "new" } else { "lots" };
                pathway(&format!("m{k}"), "money", &[exp], vec![step("s", "first")])
            })
            .collect();
        let d = decks(&all, &["money".into()], &answers(&["money"]));
        assert_eq!(
            d,
            vec![Deck {
                id: "money".into(),
                pathways: vec![3, 5, 0, 1, 2, 4]
            }]
        );
    }

    #[test]
    fn a_pathway_outside_the_answers_is_left_out() {
        let mut p = pathway("p", "money", &["new"], vec![]);
        let a = answers(&["money"]);
        assert!(fits(&p, &a));
        p.ages = (18, 120);
        assert!(!fits(&p, &a), "age");
        p.ages = (13, 120);
        p.state = "SC".into();
        assert!(!fits(&p, &a), "state");
        p.state = String::new();
        p.min_cents = 50_001;
        assert!(!fits(&p, &a), "money floor");
        p.min_cents = 0;
        p.max_cents = 49_999;
        assert!(!fits(&p, &a), "money ceiling");
        p.max_cents = 0;
        p.time_frames = vec!["long".into()];
        assert!(!fits(&p, &a), "time frame");
        p.time_frames = vec!["year".into()];
        p.goals = vec!["job".into()];
        assert!(!fits(&p, &a), "goal");
    }

    #[test]
    fn combining_worked_by_hand() {
        // Deck 0 (investing): A = [a1 first, shared later]. Deck 1 (money):
        // B = [b1 soon, shared first, b2 first], C skipped.
        // Keys (when, deck, place, step): a1 (0,0,0,0), shared from A
        // (2,0,0,1), b1 (1,1,0,0), shared from B (0,1,0,1), b2 (0,1,0,2).
        // Sorted: a1, shared(B), b2, b1, shared(A) -> shared once.
        let all = vec![
            pathway(
                "A",
                "investing",
                &["new"],
                vec![step("a1", "first"), step("shared", "later")],
            ),
            pathway(
                "B",
                "money",
                &["new"],
                vec![step("b1", "soon"), step("shared", "first"), step("b2", "first")],
            ),
            pathway("C", "money", &["new"], vec![step("c1", "first")]),
        ];
        let a = answers(&["investing"]);
        let d = decks(&all, &["investing".into(), "money".into()], &a);
        let path = combine(&all, &d, &[0, 1], &when(), &[], &a);
        let ids: Vec<&str> = path.iter().map(|p| p.step.id.as_str()).collect();
        assert_eq!(ids, vec!["a1", "shared", "b2", "b1"]);
        assert_eq!(path[1].from, Some(1));
    }

    #[test]
    fn nothing_kept_is_an_empty_path() {
        let all = vec![pathway("A", "money", &["new"], vec![step("a1", "first")])];
        let a = answers(&["money"]);
        let d = decks(&all, &["money".into()], &a);
        assert!(combine(&all, &d, &[], &when(), &[], &a).is_empty());
    }

    #[test]
    fn a_topics_steps_go_first_and_are_not_repeated() {
        let all = vec![pathway(
            "A",
            "money",
            &["new"],
            vec![step("a1", "first"), step("t1", "later")],
        )];
        let a = answers(&["money"]);
        let d = decks(&all, &["money".into()], &a);
        let topic = vec![step("t1", "first"), step("t2", "first")];
        let ids: Vec<String> = combine(&all, &d, &[0], &when(), &topic, &a)
            .into_iter()
            .map(|p| p.step.id)
            .collect();
        assert_eq!(ids, vec!["t1", "t2", "a1"]);
    }

    #[test]
    fn a_states_steps_show_only_in_that_state_and_helpers_only_under_eighteen() {
        let mut nc = step("nc", "first");
        nc.state = "NC".into();
        nc.helper = "A parent or guardian signs.".into();
        let p = pathway("A", "jobs", &["new"], vec![step("a", "first"), nc.clone()]);
        let mut a = answers(&["money"]);
        assert_eq!(steps_for(&p, &a).len(), 2);
        assert!(shows_helper(&nc, &a));
        a.state = "SC".into();
        assert_eq!(steps_for(&p, &a).len(), 1);
        a.age = 18;
        assert!(!shows_helper(&nc, &a));
    }

    #[test]
    fn a_step_with_ages_shows_only_to_those_ages() {
        // P26: the 14-and-15 rule at 15 and not at 16; ages are inclusive.
        let mut young = step("young", "first");
        young.ages = Some((13, 15));
        let mut older = step("older", "first");
        older.ages = Some((16, 17));
        let p = pathway("A", "jobs", &["new"], vec![step("a", "first"), young, older]);
        let ids = |age: u32| {
            let mut a = answers(&["money"]);
            a.age = age;
            steps_for(&p, &a).iter().map(|s| s.id.clone()).collect::<Vec<_>>()
        };
        assert_eq!(ids(13), ["a", "young"]);
        assert_eq!(ids(15), ["a", "young"]);
        assert_eq!(ids(16), ["a", "older"]);
        assert_eq!(ids(17), ["a", "older"]);
        assert_eq!(ids(18), ["a"]);
    }

    #[test]
    fn short_words_and_icons_are_checked() {
        let ok = |i: &str| i == "check";
        let mut p = Pathways {
            about: String::new(),
            examples: Vec::new(),
            pathways: vec![pathway("a", "money", &["new"], vec![step("s1", "first")])],
        };
        assert!(short_problems(&p, &ok).is_empty());
        p.pathways[0].steps[0].headline = "one two three four five six seven".into();
        assert!(short_problems(&p, &ok)[0].contains("headline of 7 words"));
        p.pathways[0].steps[0].headline = "Short".into();
        p.pathways[0].steps[0].line = "w ".repeat(16);
        assert!(short_problems(&p, &ok)[0].contains("line of 16 words"));
        p.pathways[0].steps[0].line = "Short line.".into();
        p.pathways[0].steps[0].icon = "nope".into();
        assert!(short_problems(&p, &ok)[0].contains("icon \"nope\""));
        p.pathways[0].steps[0].icon = "check".into();
        p.pathways[0].icon = "nope".into();
        assert!(short_problems(&p, &ok)[0].contains("Pathway \"a\""));
    }
}
