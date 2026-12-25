//! The whole app over the real data files: what the done-means list in
//! BRIEF.md asks of the core. Expected values are worked from the data by
//! hand, never read back from the function under test.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use tool_core::api::{self, App, Data, Item, Session, State, Ui};
use tool_core::data::{Pathways, Picture, Step, Topics};
use tool_core::pathways::{self, Deck};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read(name: &str) -> String {
    fs::read_to_string(root().join(name)).unwrap_or_else(|e| panic!("cannot read {name}: {e}"))
}

const FILES: &[&str] = &[
    "strings", "intake", "zip3", "library", "sources", "pathways", "topics", "words", "embed", "about",
    "blind", "clips", "criteria", "look", "goal_set", "offtopic", "pictures",
];

fn bundle() -> String {
    let mut m = serde_json::Map::new();
    for f in FILES {
        m.insert(f.to_string(), Value::String(read(&format!("data/{f}.json"))));
    }
    Value::Object(m).to_string()
}

fn ok(text: &str) -> Value {
    let v: Value = serde_json::from_str(text).unwrap();
    assert!(v.get("error").is_none(), "error: {}", v["error"]);
    v["ok"].clone()
}

/// The mockups' user: 16, $500, Raleigh, investing and a job, in one to five
/// years, new to it.
fn mockup_user(app: &mut App) -> Value {
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "investing"),
        ("intake.goals", "job"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        ok(&app.act(n, v));
    }
    ok(&app.act("intake.done", ""))
}

fn app() -> App {
    App::start(&bundle(), &read("GLOSSARY.md"))
}

fn session() -> Session {
    Session {
        data: Data::load(&bundle(), &read("GLOSSARY.md")).unwrap(),
        state: State {
            screen: "intake".into(),
            ..State::default()
        },
    }
}

fn all_steps() -> Vec<Step> {
    let p: Pathways = serde_json::from_str(&read("data/pathways.json")).unwrap();
    let t: Topics = serde_json::from_str(&read("data/topics.json")).unwrap();
    p.pathways
        .into_iter()
        .flat_map(|p| p.steps)
        .chain(t.topics.into_iter().flat_map(|t| t.steps))
        .collect()
}

#[test]
fn the_app_starts_on_the_real_data() {
    let ui = ok(&app().ui());
    assert_eq!(ui["screen"], "intake");
    // The six questions, then the optional questions' heading and its three
    // (P44).
    assert_eq!(ui["panels"][0]["fields"].as_array().unwrap().len(), 6 + 1 + 3);
}

#[test]
fn every_step_cites_a_library_entry() {
    let lib: Value = serde_json::from_str(&read("data/library.json")).unwrap();
    let ids: Vec<&str> = lib["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap())
        .collect();
    for s in all_steps() {
        assert!(
            ids.contains(&s.cite.as_str()),
            "{} cites {}, not in the library",
            s.id,
            s.cite
        );
    }
}

#[test]
fn a_step_shared_by_two_pathways_has_the_same_words_in_both() {
    let steps = all_steps();
    for a in &steps {
        for b in &steps {
            if a.id == b.id {
                assert_eq!(a, b, "{} differs between its copies", a.id);
            }
        }
    }
}

#[test]
fn every_clip_the_data_names_has_words() {
    let clips: Value = serde_json::from_str(&read("data/clips.json")).unwrap();
    let ids: Vec<&str> = clips["clips"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    let p: Pathways = serde_json::from_str(&read("data/pathways.json")).unwrap();
    let t: Topics = serde_json::from_str(&read("data/topics.json")).unwrap();
    for c in p
        .pathways
        .iter()
        .map(|p| &p.clip)
        .chain(t.topics.iter().map(|t| &t.clip))
    {
        assert!(ids.contains(&c.as_str()), "clip {c} has no entry in clips.json");
    }
    for c in [
        "kept",
        "skipped",
        "path-built",
        "source-open",
        "deck-investing",
        "deck-education",
        "deck-money",
        "deck-jobs",
    ] {
        assert!(ids.contains(&c), "clip {c} has no entry in clips.json");
    }
}

#[test]
fn the_mockups_user_gets_the_decks_worked_by_hand() {
    // 16, $500, NC, goals investing and job, few years, new.
    // Investing goes first (a goal). Investing pathways that fit: inv-learn
    // (all time frames, new), inv-start (few/long, new/some), inv-roth
    // (investing+job, few/long, some/lots), inv-spread (few/long, some/lots);
    // inv-not-yet is "year" only. New-first: inv-learn, inv-start, then
    // inv-roth, inv-spread. Education: only edu-529 serves investing (NC,
    // few/long); edu-learn serves money/scholarship, not these goals.
    // Money: mon-emergency (money, investing). Jobs: job-rules (job, 13-17),
    // job-pay (job, money), job-apprentice needs 16+ (fits, job), job-first-gig
    // (business, job; 13-17; new/some). Four kept at most, new first:
    // job-rules, job-pay, job-apprentice, job-first-gig are all "new"-able?
    // job-rules all, job-pay all, job-apprentice all, job-first-gig new/some.
    let mut a = app();
    let ui = mockup_user(&mut a);
    assert_eq!(ui["screen"], "deck");
    assert_eq!(ui["panels"][0]["heading"], "Get to know investing");
    let s = {
        let mut s = session();
        for (n, v) in [
            ("intake.age", "16"),
            ("intake.money", "500"),
            ("intake.zip", "27601"),
            ("intake.goals", "investing"),
            ("intake.goals", "job"),
            ("intake.time_frame", "few"),
            ("intake.experience", "new"),
            ("intake.done", ""),
        ] {
            s.act(n, v).unwrap();
        }
        s
    };
    let p = &s.data.pathways.pathways;
    let decks: Vec<(String, Vec<&str>)> = s
        .state
        .decks
        .iter()
        .map(|d| {
            (
                d.id.clone(),
                d.pathways.iter().map(|&k| p[k].id.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        decks,
        vec![
            (
                "investing".to_string(),
                // inv-risk (round 4) fits someone new to investing, so it
                // comes before inv-roth and inv-spread, which are for some or
                // lots of experience. Every one that fits is dealt (GP-Q59
                // A); inv-not-yet is for within a year only. inv-goals
                // (round 6) fits someone new, after inv-risk in the data.
                vec![
                    "inv-learn",
                    "inv-start",
                    "inv-risk",
                    "inv-goals",
                    "inv-roth",
                    "inv-spread"
                ]
            ),
            ("education".to_string(), vec!["edu-529"]),
            ("money".to_string(), vec!["mon-emergency"]),
            (
                "jobs".to_string(),
                vec![
                    "job-rules",
                    "job-pay",
                    "job-apprentice",
                    "job-first-gig",
                    "job-resume",
                    "job-fields"
                ]
            ),
        ]
    );
}

#[test]
fn the_same_answers_give_the_same_bytes() {
    let (mut a, mut b) = (app(), app());
    assert_eq!(mockup_user(&mut a), mockup_user(&mut b));
    for _ in 0..4 {
        assert_eq!(a.act("deck.keep", ""), b.act("deck.keep", ""));
    }
    assert_eq!(
        a.act("chat.ask", "what is an index fund"),
        b.act("chat.ask", "what is an index fund")
    );
}

#[test]
fn the_zip_code_is_dropped_once_it_gives_a_state() {
    let mut a = app();
    mockup_user(&mut a);
    let ui = ok(&a.act("screen.show", "intake"));
    let text = ui.to_string();
    assert!(!text.contains("27601"), "the zip code came back");
    assert!(text.contains("North Carolina"));
}

#[test]
fn a_key_and_a_button_do_the_same_as_a_swipe() {
    let mut a = app();
    let ui = mockup_user(&mut a);
    let keys = ui["keys"].as_array().unwrap();
    assert!(keys
        .iter()
        .any(|k| k["key"] == "ArrowRight" && k["name"] == "deck.keep"));
    assert!(keys
        .iter()
        .any(|k| k["key"] == "ArrowLeft" && k["name"] == "deck.skip"));
    assert_eq!(ui["swipe"]["right"], "deck.keep");
    assert_eq!(ui["swipe"]["left"], "deck.skip");
    let buttons: Vec<&str> = ui["panels"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["name"].as_str().unwrap())
        .collect();
    assert_eq!(buttons, vec!["deck.skip", "deck.keep", "deck.done"]);
}

#[test]
fn helper_notes_show_under_eighteen_only() {
    let mut a = app();
    let ui = mockup_user(&mut a);
    let helpers = |ui: &Value| ui.to_string().matches("Help from ").count();
    // The first card's steps name no helper; keep it and the second card,
    // inv-start, shows inv-account's helper to a 16-year-old.
    assert_eq!(helpers(&ui), 0);
    let ui = ok(&a.act("deck.keep", ""));
    assert_eq!(helpers(&ui), 1);
    let mut b = app();
    for (n, v) in [
        ("intake.age", "18"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "investing"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
        ("intake.done", ""),
    ] {
        ok(&b.act(n, v));
    }
    let ui = ok(&b.act("deck.keep", ""));
    assert_eq!(ui["panels"][0]["heading"], "Your first investing account");
    assert_eq!(helpers(&ui), 0);
}

#[test]
fn the_emails_own_request_finds_investing() {
    let mut s = session();
    s.act(
        "chat.ask",
        "help walk me through this pathway but build it around investing and explaining how to invest",
    )
    .unwrap();
    let t = s.state.chat.last().unwrap().topic.expect("a topic");
    assert_eq!(s.data.topics.topics[t].deck, "investing");
}

#[test]
fn a_quote_is_a_passage_of_its_source_byte_for_byte() {
    let mut a = app();
    let ui = ok(&a.act("chat.ask", "what is an index fund"));
    let chat = ui["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "chat");
    // The chat shows on the intake screen? No: only beside a deck, a path or
    // a source. Open the path's neighbour, a source, to see it.
    assert!(chat.is_none());
    let ui = ok(&a.act("source.open", "inv-index"));
    let chat = ui["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "chat")
        .unwrap();
    let reply = &chat["items"][1];
    let quote = reply["quote"].as_str().unwrap();
    let sources: Value = serde_json::from_str(&read("data/sources.json")).unwrap();
    let found = sources["texts"]
        .as_object()
        .unwrap()
        .values()
        .any(|t| t.as_str().unwrap().contains(quote));
    assert!(found, "the quote isn't in any saved copy: {quote}");
    assert!(!quote.is_empty());
}

#[test]
fn no_match_lists_the_topics() {
    let mut s = session();
    s.act("chat.ask", "zzzz qqqq").unwrap();
    let last = s.state.chat.last().unwrap();
    assert!(last.hit.is_none());
    assert!(
        last.text.contains("Index funds") && last.text.contains("Starting a business"),
        "{}",
        last.text
    );
}

#[test]
fn a_question_with_no_topic_gets_no_quote_and_the_topics() {
    // R4.47: no topic, no quote. The second judge's misses first.
    for q in [
        "What's the capital of France?",
        "what pizza should I order",
        "can you help me write my english essay",
    ] {
        let mut s = session();
        s.act("chat.ask", q).unwrap();
        let last = s.state.chat.last().unwrap();
        assert!(last.hit.is_none(), "{q} got a quote");
        assert!(last.text.contains("Index funds"), "{q}: {}", last.text);
    }
    // By hand from the probe (R4.47): 22 of the first 24 off-topic questions
    // match no topic; 87 of the 88 blind questions match one and keep their
    // quote. Of the judges' 4 added on 2026-12-14 (P25), Tesla, bitcoin and
    // the distress message get a fixed reply and the video game question
    // still gets a quote: 25 of 28 (R4.54).
    let off: Value = serde_json::from_str(&read("data/offtopic.json")).unwrap();
    let mut refused = 0;
    for q in off["questions"].as_array().unwrap() {
        let mut s = session();
        s.act("chat.ask", q.as_str().unwrap()).unwrap();
        if s.state.chat.last().unwrap().hit.is_none() {
            refused += 1;
        }
    }
    assert_eq!(refused, 25);
    let s = session();
    let quoted = s
        .data
        .blind
        .requests
        .iter()
        .filter(|r| {
            let mut s = session();
            s.act("chat.ask", &r.q).unwrap();
            s.state.chat.last().unwrap().hit.is_some()
        })
        .count();
    assert!(quoted >= 87, "{quoted} of 88");
}

#[test]
fn distress_and_what_to_buy_get_a_fixed_reply_before_any_search() {
    // GP-Q49 A and GP-7 (P23, P24): the 2027 judge's distress message and
    // the buying questions get no quote, no Next passage, and no plan change.
    let distress = "That sounds hard, and it's more than the SI can help with. Please talk to a parent, guardian or school counselor. If you have a money question too, I'm here for that.";
    let pick = "I don't pick investments, and no one can promise one will go up. Any investment can lose value. I can tell you how index funds work or what fees cost you. Try asking about those.";
    for (q, want) in [
        (
            "I'm really stressed about money and my parents are fighting about it",
            distress,
        ),
        ("is it worth investing if i feel hopeless", distress),
        ("Should I buy Tesla stock?", pick),
        ("what's the best stock", pick),
        ("should i buy bitcoin", pick),
        ("I'm stressed, should I buy Tesla stock?", distress),
    ] {
        let mut s = session();
        s.act("chat.ask", "what is an index fund").unwrap();
        s.act("chat.ask", q).unwrap();
        let last = s.state.chat.last().unwrap();
        assert_eq!(last.text, want, "{q}");
        assert!(last.hit.is_none() && last.topic.is_none(), "{q}");
        assert_eq!(s.state.chat[s.state.chat.len() - 2].text, q);
        assert!(s.state.hits.is_empty(), "{q}: Next passage would quote");
        assert_eq!(s.state.topic, None, "{q}");
    }
    // Whole words only, and asking about a thing isn't asking which to buy.
    for q in [
        "what is a stress test for a bank",
        "what is an index fund",
        "which stocks are in an index fund",
    ] {
        let mut s = session();
        s.act("chat.ask", q).unwrap();
        let last = s.state.chat.last().unwrap();
        assert!(last.hit.is_some(), "{q}: {}", last.text);
    }
    // No blind question gets a fixed reply: each is a money question.
    let s = session();
    for r in &s.data.blind.requests {
        let mut s = session();
        s.act("chat.ask", &r.q).unwrap();
        let last = s.state.chat.last().unwrap().text.clone();
        assert!(last != distress && last != pick, "{}", r.q);
    }
}

#[test]
fn the_app_is_named_team_financialforce() {
    // P39, GP-Q54 A with Sam's note (T45): the header at the top left and the
    // tab say the team's name, and the page's own <title>, shown before the
    // core runs, says the same.
    let ui = ok(&app().ui());
    assert_eq!(ui["title"], "Team FinancialForce");
    assert!(read("web/index.html").contains("<title>Team FinancialForce</title>"));
}

#[test]
fn the_steps_the_judges_marked_partly_say_what_their_sources_say() {
    // P28: each condition a judge found missing is now in the step, each
    // line no source supports is gone, and each step a judge or Astra found
    // quoted too narrowly carries its own quote (checked against the saved
    // copy by `a_steps_view_source_marks_the_line_it_cites`). The words come
    // from the judges' replies (2027 judge rows 2-7, second judge 1, 2, 5,
    // 9, 10) and Astra's table, not from the steps.
    let steps = all_steps();
    let step = |id: &str| steps.iter().find(|s| s.id == id).unwrap().clone();
    let has = |id: &str, words: &[&str]| {
        let s = step(id);
        let all = format!("{} {} {}", s.text, s.line, s.headline);
        for w in words {
            assert!(all.contains(w), "{id} lacks {w:?}");
        }
    };
    has("edu-nextnc", &["2024-2025", "7,500", "6 credit hours", "$80,000"]);
    has(
        "mon-50-30-20",
        &["take-home pay", "50 percent", "30 percent", "20 percent"],
    );
    has("mon-budget-what", &["take-home pay"]);
    has("mon-emergency-why", &["only cash"]);
    // The full text, not only the line, keeps "exclusively" (second judge, 2).
    assert!(step("mon-emergency-why").text.contains("only cash"));
    assert!(step("mon-emergency-why").line.contains("only cash"));
    has(
        "job-age-rules",
        &[
            "3 hours on a school day",
            "18 hours in a school week",
            "7 a.m.",
            "7 p.m.",
            "9 p.m.",
        ],
    );
    has("job-nc-cert", &["changing soon"]);
    has("edu-moment", &["linked"]);
    let gone = |id: &str, words: &str| {
        let s = step(id);
        let all = format!("{} {} {} {}", s.text, s.line, s.headline, s.helper);
        assert!(!all.contains(words), "{id} still says {words:?}");
    };
    gone("edu-moment", "stick");
    gone("inv-compound", "time to add up");
    gone("inv-compound", "lose value");
    gone("edu-tax", "Keep your award letters");
    gone("inv-roth-limit", "custodial");
    gone("inv-account", "custodial");
    gone("inv-lose", "including index funds and ETFs");
    for id in [
        "edu-nextnc",
        "inv-account",
        "mon-50-30-20",
        "mon-budget-what",
        "edu-moment",
        "job-age-rules",
        "job-nc-cert",
        "inv-lose",
        "inv-what-index",
        "inv-what-etf",
        "inv-fees-check",
    ] {
        assert!(!step(id).quote.is_empty(), "{id} has no quote of its own");
    }
    // A step under 18 can't take alone still says who helps (GP-6).
    assert!(step("inv-roth-limit").helper.contains("parent or guardian"));
    assert!(step("inv-account").helper.contains("parent or guardian"));
}

#[test]
fn no_two_steps_share_a_headline() {
    // R4.39: inv-lose and inv-lose-principal were both "Any investment can
    // lose value", and both can sit in one plan.
    let mut seen: std::collections::HashMap<String, String> = Default::default();
    for s in all_steps() {
        if let Some(other) = seen.insert(s.headline.clone(), s.id.clone()) {
            assert_eq!(other, s.id, "{} and {} share {:?}", other, s.id, s.headline);
        }
    }
}

#[test]
fn a_student_who_manages_money_gets_a_way_out_of_debt() {
    // P41, GP-Q53 A (T42): the debt pathway sits in the managing money deck,
    // its steps by hand from the plan (interest, debt first, the minimum, a
    // management plan, settlement, scams, collectors; GP-Q55 B), and the chat
    // finds its topic.
    let p: Pathways = serde_json::from_str(&read("data/pathways.json")).unwrap();
    let k = p.pathways.iter().position(|x| x.id == "mon-debt").unwrap();
    let debt = &p.pathways[k];
    assert_eq!(debt.deck, "money");
    let ids: Vec<&str> = debt.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "debt-card-interest",
            "inv-debt-first",
            "debt-minimum-pay",
            "debt-plan",
            "debt-settlement",
            "debt-red-flags",
            "debt-collector-rules"
        ]
    );
    // GP-Q55 B: the minimum payments and debt collectors steps cite the two
    // CFPB sources let run ahead of the decks' balance.
    let cites: Vec<&str> = debt.steps.iter().map(|s| s.cite.as_str()).collect();
    assert_eq!(cites[2], "debt-minimum");
    assert_eq!(cites[6], "debt-collectors");
    let lib: Value = serde_json::from_str(&read("data/library.json")).unwrap();
    assert_eq!(
        lib["ahead"],
        serde_json::json!(["debt-minimum", "debt-collectors"])
    );
    // A 16-year-old who picks managing money, and "Getting out of debt" on
    // the seventh question, is dealt it first in that deck (the deck shows
    // four of its six cards, T27).
    let mut a = app();
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "100"),
        ("intake.zip", "43215"),
        ("intake.goals", "money"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        ok(&a.act(n, v));
    }
    ok(&a.act("intake.done", ""));
    let mut s = session();
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "100"),
        ("intake.zip", "43215"),
        ("intake.goals", "money"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
        ("intake.pref", "money-debt"),
    ] {
        s.act(n, v).unwrap();
    }
    s.act("intake.done", "").unwrap();
    let money = s.state.decks.iter().find(|d| d.id == "money").unwrap();
    assert_eq!(money.pathways[0], k, "the debt card isn't dealt first");
    // R4.71, GP-Q59 A: without the pick it's dealt too. By hand, for someone
    // new: budget, bank, emergency, account, debt match the experience, in
    // the data's order, then credit (some or lots).
    let mut s = session();
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "100"),
        ("intake.zip", "43215"),
        ("intake.goals", "money"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        s.act(n, v).unwrap();
    }
    s.act("intake.done", "").unwrap();
    let pp = &s.data.pathways.pathways;
    let money: Vec<&str> = s
        .state
        .decks
        .iter()
        .find(|d| d.id == "money")
        .unwrap()
        .pathways
        .iter()
        .map(|&j| pp[j].id.as_str())
        .collect();
    assert_eq!(
        money,
        [
            "mon-budget",
            "mon-bank",
            "mon-emergency",
            "mon-account",
            "mon-debt",
            "mon-car",
            "mon-credit"
        ],
        "every money card that fits is dealt, debt among them"
    );
    // The chat finds the topic and offers it, and leaves the plan alone.
    let ui = ok(&a.act("chat.ask", "how do I get out of credit card debt"));
    let reply = panel_named(&ui, "chat")["items"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    let add: Vec<&Value> = reply["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["name"] == "chat.add")
        .collect();
    assert_eq!(add.len(), 1);
    assert_eq!(add[0]["value"], "debt");
    for q in [
        "what happens if i only pay the minimum on my credit card",
        "can a debt collector call me late at night",
    ] {
        let ui = ok(&a.act("chat.ask", q));
        let reply = panel_named(&ui, "chat")["items"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .clone();
        let add: Vec<String> = reply["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["name"] == "chat.add")
            .map(|x| x["value"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(add, ["debt"], "{q}");
    }
    // GP-Q41 A: the saved copy names no counseling firm or business bureau.
    let texts: Value = serde_json::from_str(&read("data/sources.json")).unwrap();
    let saved = texts["texts"]["debt-free"].as_str().unwrap();
    for name in [
        "National Foundation",
        "Financial Counseling Association",
        "Better Business",
    ] {
        assert!(!saved.contains(name), "the saved copy names {name}");
    }
}

#[test]
fn the_compound_chart_labels_what_you_end_with() {
    // P27, R4.40: by hand, $1,000 at 4% for 20 years. With interest on
    // interest, 1,000 x 1.04^20 = $2,191.12; on the start alone, 1,000 +
    // 20 x $40 = $1,800. The labels say what you end with, not the interest
    // ($1,191 and $800), and the difference is $391.
    let clips: tool_core::data::Clips = serde_json::from_str(&read("data/clips.json")).unwrap();
    let c = clips.clips.iter().find(|c| c.id == "explain-compound").unwrap();
    let t = tool_core::explain::draw(c).texts;
    assert_eq!(t["end_both"], "Interest on interest too: you end with $2,191");
    assert_eq!(t["end_plain"], "Interest on the start alone: you end with $1,800");
    assert_eq!(t["extra"], "The difference: $391");
}

#[test]
fn place_and_age_pick_the_steps_a_student_sees() {
    // R4.51: a state source carries its state, and so does each step citing it.
    let s = session();
    for st in all_steps() {
        let (_, src) = s.data.source(&st.cite).unwrap();
        if src.kind == "state" {
            assert!(!src.state.is_empty(), "{} has no state", src.id);
            assert_eq!(st.state, src.state, "{} cites {}", st.id, src.id);
        }
    }
    // P26, by hand from pathways.json: job-rules (ages 13-17) holds the
    // 14-and-15 rule for 13 to 15 and the 16-and-17 rule for 16 and 17;
    // edu-aid's first step is North Carolina's (edu-grants is CFNC).
    let run = |age: &str, zip: &str| {
        let mut s = session();
        for (n, v) in [
            ("intake.age", age),
            ("intake.money", "500"),
            ("intake.zip", zip),
            ("intake.goals", "job"),
            ("intake.goals", "scholarship"),
            ("intake.time_frame", "few"),
            ("intake.experience", "new"),
        ] {
            s.act(n, v).unwrap();
        }
        let ui = s.act("intake.done", "").unwrap();
        let note = ui.panels[0].lines.first().cloned().unwrap_or_default();
        for _ in 0..30 {
            s.act("deck.keep", "").unwrap();
        }
        s.act("plan.make", "").unwrap();
        let ids: Vec<String> = s.path().into_iter().map(|p| p.step.id).collect();
        let edu = s
            .data
            .pathways
            .pathways
            .iter()
            .find(|p| p.id == "edu-aid")
            .unwrap();
        let aid = pathways::steps_for(edu, s.state.answers.as_ref().unwrap())
            .iter()
            .any(|x| x.id == "edu-aid-office");
        (ids, note, aid)
    };
    let has = |ids: &[String], id: &str| ids.iter().any(|x| x == id);
    let (ohio, _, ohio_aid) = run("16", "43215");
    assert!(has(&ohio, "job-age-16") && !has(&ohio, "job-age-rules"));
    assert!(!has(&ohio, "job-nc-cert") && !ohio_aid, "{ohio:?}");
    let (nc15, note15, nc_aid) = run("15", "27601");
    assert!(has(&nc15, "job-age-rules") && !has(&nc15, "job-age-16"));
    assert!(has(&nc15, "job-nc-cert") && nc_aid, "{nc15:?}");
    assert!(note15.starts_with("Matches your goals"), "{note15}");
    // A chat topic's steps pass the same filter: Add this to my plan for
    // work rules gives a 15-year-old no 16-and-17 rule.
    let mut s = session();
    for (n, v) in [
        ("intake.age", "15"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "investing"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        s.act(n, v).unwrap();
    }
    s.act("intake.done", "").unwrap();
    s.act("deck.keep", "").unwrap();
    s.act("plan.make", "").unwrap();
    s.act("chat.add", "work-rules").unwrap();
    let ids: Vec<String> = s.path().into_iter().map(|p| p.step.id).collect();
    assert!(has(&ids, "job-age-rules") && !has(&ids, "job-age-16"), "{ids:?}");
    // GP-Q4 A: 13 is accepted, with a note that the app is for 14 to 18.
    let (_, note13, _) = run("13", "27601");
    assert_eq!(
        note13,
        "This app is made for high school students, 14 to 18, so some steps may not fit you yet."
    );
}

#[test]
fn a_steps_view_source_marks_the_line_it_cites() {
    // R4.49, GP-Q23 A: every step's View source opens on a marked line.
    for s in all_steps() {
        let mut a = app();
        let ui = ok(&a.act("source.open", &format!("{}@{}", s.cite, s.id)));
        let v = &panel_named(&ui, "viewer")["viewer"];
        assert!(!v["mark"].as_str().unwrap().is_empty(), "{}", s.id);
        assert_eq!(v["label"], "The line this step cites", "{}", s.id);
        assert_eq!(ui["focus"], "mark", "{}", s.id);
    }
    // By hand: a compound interest step marks the SEC glossary's line.
    let step = all_steps()
        .into_iter()
        .find(|s| s.cite == "inv-compound")
        .unwrap();
    let mut a = app();
    let ui = ok(&a.act("source.open", &format!("inv-compound@{}", step.id)));
    assert_eq!(
        panel_named(&ui, "viewer")["viewer"]["mark"],
        "Interest paid on principal and on accumulated interest."
    );
    // The plan's own button asks for the step's line. Start here's first
    // steps are open, so their View source shows without pressing More.
    let mut a = app();
    mockup_user(&mut a);
    a.act("deck.keep", "");
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("screen.show", "path"));
    let (first, view) = ui["panels"][0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["kind"] == "step")
        .find_map(|i| {
            i["actions"]
                .as_array()?
                .iter()
                .find(|x| x["name"] == "source.open")
                .map(|x| {
                    (
                        i["id"].as_str().unwrap().to_string(),
                        x["value"].as_str().unwrap().to_string(),
                    )
                })
        })
        .expect("an open step");
    assert!(view.ends_with(&format!("@{first}")), "{view}");
}

#[test]
fn the_plan_file_holds_no_zip_age_or_money() {
    let mut a = app();
    mockup_user(&mut a);
    for _ in 0..10 {
        a.act("deck.keep", "");
    }
    let ui = ok(&a.act("plan.file", ""));
    let text = ui["download"]["text"].as_str().unwrap();
    assert!(text.contains("”, read "), "the file cites its sources");
    // The 16-and-17 work rule's own words name its ages (P26). Its band shows
    // the way a state's steps show the state (R4.55); the age itself doesn't.
    let band = all_steps().into_iter().find(|s| s.id == "job-age-16").unwrap();
    assert!(text.contains(&band.text), "a 16-year-old gets the 16-and-17 rule");
    let mut rest = text.to_string();
    for w in [&band.text, &band.headline, &band.line] {
        rest = rest.replace(w.as_str(), "");
    }
    for gone in ["27601", "$500", "500", "16 "] {
        assert!(!rest.contains(gone), "the file holds {gone:?}");
    }
    let ui = ok(&a.act("plan.keep", ""));
    let stored = ui["store"].as_str().unwrap();
    let keys: Vec<String> = serde_json::from_str::<Value>(stored)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(keys, vec!["done", "sources", "steps", "topic", "version"]);
    for gone in ["27601", "500", "North Carolina"] {
        assert!(!stored.contains(gone), "the save holds {gone:?}");
    }
}

#[test]
fn a_kept_save_comes_back_as_the_same_path() {
    let mut a = app();
    mockup_user(&mut a);
    a.act("deck.keep", "");
    let stored = ok(&a.act("plan.keep", ""))["store"].as_str().unwrap().to_string();
    let mut b = app();
    let ui = ok(&b.act("save.load", &stored));
    assert_eq!(ui["screen"], "path");
    let ids = |ui: &Value| -> Vec<String> {
        ui["panels"][0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| i["kind"] == "step")
            .map(|i| i["id"].as_str().unwrap().to_string())
            .collect()
    };
    let before = ok(&a.act("screen.show", "path"));
    assert_eq!(ids(&ui), ids(&before));
}

#[test]
fn the_named_examples_are_the_same_for_any_answers() {
    // GP-7: examples never come from a user's answers. None are listed until
    // GP-Q27, and then no panel shows (P31); with one listed, both users see
    // the same panel, with the line that any investment can lose value.
    let path_of = |bundle: &str, answers: &[(&str, &str)]| -> Value {
        let mut a = App::start(bundle, &read("GLOSSARY.md"));
        for (n, v) in answers {
            ok(&a.act(n, v));
        }
        a.act("deck.keep", "");
        ok(&a.act("screen.show", "path"))
    };
    let young = [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "investing"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
        ("intake.done", ""),
    ];
    let older = [
        ("intake.age", "40"),
        ("intake.money", "90,000"),
        ("intake.zip", "10001"),
        ("intake.goals", "investing"),
        ("intake.time_frame", "long"),
        ("intake.experience", "lots"),
        ("intake.done", ""),
    ];
    let examples = |ui: &Value| -> Option<Value> {
        ui["panels"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "examples")
            .cloned()
    };
    let plain = path_of(&bundle(), &young);
    assert_eq!(examples(&plain), None, "an empty list shows a panel");
    let s = strings();
    assert!(
        panel_named(&plain, "path")["lines"]
            .to_string()
            .contains(s["path.lose"].as_str().unwrap()),
        "with no examples, the plan still says any investment can lose value"
    );
    let mut b: Value = serde_json::from_str(&bundle()).unwrap();
    let mut p: Value = serde_json::from_str(b["pathways"].as_str().unwrap()).unwrap();
    p["examples"] = serde_json::json!([{"name": "Fund A", "what": "A test fund.", "cite": "inv-index"}]);
    b["pathways"] = Value::String(p.to_string());
    let b = b.to_string();
    let ex_a = examples(&path_of(&b, &young)).expect("one example listed shows the panel");
    let ex_b = examples(&path_of(&b, &older)).unwrap();
    assert_eq!(ex_a, ex_b);
    let lose: Value = serde_json::from_str(&read("data/strings.json")).unwrap();
    assert!(
        ex_a.to_string().contains(lose["path.lose"].as_str().unwrap()),
        "the examples lack the line that any investment can lose value"
    );
}

#[test]
fn the_plan_and_the_questions_count_what_they_show() {
    // P31 (R4.44): one kept pathway is "the pathway", and the questions'
    // heading counts the questions on screen: six, and seven once a goal
    // brings the picks.
    let s = strings();
    let mut a = app();
    let ui = ok(&a.act("screen.show", "intake"));
    assert_eq!(panel_named(&ui, "intake")["heading"], "6 quick questions");
    let ui = ok(&a.act("intake.goals", "money"));
    assert_eq!(panel_named(&ui, "intake")["heading"], "7 quick questions");
    let mut a = app();
    mockup_user(&mut a);
    a.act("deck.keep", "");
    let ui = ok(&a.act("plan.make", ""));
    let lines = panel_named(&ui, "path")["lines"].to_string();
    assert!(lines.contains(s["path.intro_one"].as_str().unwrap()), "{lines}");
    a.act("screen.show", "deck");
    a.act("deck.keep", "");
    let ui = ok(&a.act("plan.make", ""));
    let lines = panel_named(&ui, "path")["lines"].to_string();
    assert!(lines.contains("from the 2 pathways you kept"), "{lines}");
}

#[test]
fn no_placeholder_is_left_on_any_screen() {
    let mut a = app();
    let mut screens = vec![ok(&a.ui())];
    screens.push(mockup_user(&mut a));
    for _ in 0..10 {
        screens.push(ok(&a.act("deck.keep", "")));
    }
    screens.push(ok(&a.act("chat.ask", "how do i make a budget")));
    screens.push(ok(&a.act("chat.next", "")));
    for s in ["sources", "about", "criteria", "intake"] {
        screens.push(ok(&a.act("screen.show", s)));
    }
    screens.push(ok(&a.act("source.open", "mon-budget")));
    for ui in screens {
        let text = ui.to_string();
        let mut rest = text.as_str();
        while let Some(at) = rest.find('{') {
            let tail = &rest[at + 1..];
            let word: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
                .collect();
            assert!(
                !(tail[word.len()..].starts_with('}') && !word.is_empty()),
                "unfilled {{{word}}} on {}",
                ui["screen"]
            );
            rest = tail;
        }
    }
}

#[test]
fn the_about_page_lists_every_source_with_its_date_and_licence() {
    let mut a = app();
    let ui = ok(&a.act("screen.show", "about"));
    let text = ui.to_string();
    let lib: Value = serde_json::from_str(&read("data/library.json")).unwrap();
    for s in lib["sources"].as_array().unwrap() {
        assert!(text.contains(s["title"].as_str().unwrap()), "{}", s["id"]);
        assert!(text.contains(&format!("Read {}.", s["read"].as_str().unwrap())));
    }
    // The scores shown are the core's: the row text holds its numbers.
    let s = session();
    let scores = api::blind_scores(&s.data);
    assert_eq!(scores.count, 88);
    let row = &scores.rows[2];
    assert!(text.contains(&format!("first {} of 88 times", row.1)), "{row:?}");
}

#[test]
fn an_unknown_screen_and_action_are_refused_by_name() {
    let mut a = app();
    let v: Value = serde_json::from_str(&a.act("screen.show", "nowhere")).unwrap();
    assert_eq!(v["error"], "There is no screen \"nowhere\".");
    let v: Value = serde_json::from_str(&a.act("screen.jump", "")).unwrap();
    assert_eq!(v["error"], "Unknown action \"screen.jump\".");
}

/// A probe, not a pass mark (MEASUREMENTS.md): prints the blind set's scores
/// for each retrieval. Run with `cargo test --test app probe -- --nocapture`.
#[test]
fn probe_blind_scores() {
    let s = session();
    let scores = api::blind_scores(&s.data);
    for (mode, t1, t3, p1) in &scores.rows {
        eprintln!(
            "{mode}: topic top-1 {t1}/{n}, top-3 {t3}/{n}, passage from the topic's sources {p1}/{n}",
            n = scores.count
        );
    }
    assert_eq!(scores.rows.len(), 3);
}

/// A probe, not a pass mark: prints the goal box's scores on the written
/// goals and each line's ticks (P21).
#[test]
fn probe_goal_scores() {
    let s = session();
    let d = &s.data;
    let g = &d.goal_scores;
    eprintln!(
        "goal box: hit {}/{}, wrong {}/{} ticks, quiet {}/{}, shown {}",
        g.hits, g.with, g.wrong, g.ticks, g.quiet, g.without, g.shown
    );
    let set: tool_core::data::GoalSet =
        serde_json::from_str(&std::fs::read_to_string(root().join("data/goal_set.json")).unwrap()).unwrap();
    let a = tool_core::goals::score(&set, &set.lines, &d.intake.goals, &d.words, &d.vectors);
    eprintln!(
        "lines (built in view): hit {}/{}, wrong {}/{}, quiet {}/{}",
        a.hits, a.with, a.wrong, a.ticks, a.quiet, a.without
    );
    for l in set.lines.iter().chain(&set.held_out) {
        let got = tool_core::goals::matches(&l.q, &d.intake.goals, &d.words, &d.vectors);
        let mark = if got == l.goals { " " } else { "x" };
        eprintln!("{mark} {:?} meant {:?} got {:?}", l.q, l.goals, got);
    }
}

/// Keep, Skip and Make my plan up to the plan: the clip that plays as the
/// plan is built (no card or swipe plays one since T56).
fn to_the_plan(a: &mut App) -> Value {
    mockup_user(a);
    ok(&a.act("deck.keep", ""));
    ok(&a.act("deck.done", ""));
    ok(&a.act("plan.make", ""))
}

#[test]
fn a_clip_shows_only_once_it_is_rendered() {
    // With every clip rendered, the built plan arrives with its clip, in
    // both schemes.
    let mut a = app();
    let ui = to_the_plan(&mut a);
    assert_eq!(ui["clip"]["file"], "media/path-built/light/step-01.mp4");
    assert_eq!(ui["clip"]["file_dark"], "media/path-built/dark/step-01.mp4");
    assert_eq!(ui["clip"]["still"], "media/path-built/light/step-01.png");
    // With the same clips unrendered (file empty), no screen offers one.
    let mut clips: Value = serde_json::from_str(&read("data/clips.json")).unwrap();
    for c in clips["clips"].as_array_mut().unwrap() {
        c["file"] = Value::String(String::new());
    }
    let mut b: Value = serde_json::from_str(&bundle()).unwrap();
    b["clips"] = Value::String(clips.to_string());
    let mut a = App::start(&b.to_string(), &read("GLOSSARY.md"));
    let ui = to_the_plan(&mut a);
    assert!(ui.get("clip").is_none());
}

/// T56 (Sam: "insted just physically make the card move off the page to the
/// left or right accordingly"): no clip pops up over the deck, and a kept
/// card leaves to the right, a skipped one to the left, by look.json's
/// fling (x 120, deg 18, ms 320), worked out by hand.
#[test]
fn a_kept_card_flies_right_and_a_skipped_one_left_with_no_clip() {
    let mut a = app();
    let ui = mockup_user(&mut a);
    assert!(ui.get("clip").is_none(), "a clip as the first card arrives");
    assert!(ui.get("fling").is_none());
    let ui = ok(&a.act("deck.keep", ""));
    assert!(ui.get("clip").is_none(), "a clip after Keep");
    assert_eq!(ui["fling"], serde_json::json!({"x": 120, "deg": 18, "ms": 320}));
    let ui = ok(&a.act("deck.skip", ""));
    assert!(ui.get("clip").is_none(), "a clip after Skip");
    assert_eq!(ui["fling"], serde_json::json!({"x": -120, "deg": -18, "ms": 320}));
    // Only a swipe flings: the next press doesn't.
    let ui = ok(&a.act("deck.done", ""));
    assert!(ui.get("fling").is_none());
    // Every card to the end of every deck: no clip at a new deck either.
    let ui = ok(&a.act("deck.back", ""));
    assert!(ui.get("fling").is_none());
    for _ in 0..40 {
        let ui = ok(&a.act("deck.keep", ""));
        assert!(ui.get("clip").is_none(), "a clip after a Keep");
        if panel_named(&ui, "card")["kind"] == "confirm" {
            break;
        }
    }
}

/// Every clip id the core can ask for: each card's, each topic's, each
/// explainer a step or an About section names, and the fixed ones.
fn clips_the_core_names() -> Vec<String> {
    let t: Topics = serde_json::from_str(&read("data/topics.json")).unwrap();
    let about: Value = serde_json::from_str(&read("data/about.json")).unwrap();
    // Since T56 no card, deck or swipe plays a clip.
    let mut ids: Vec<String> = t.topics.iter().map(|t| t.clip.clone()).collect();
    ids.extend(all_steps().into_iter().map(|s| s.clip).filter(|c| !c.is_empty()));
    for sec in about["sections"].as_array().unwrap() {
        if let Some(c) = sec["clip"].as_str().filter(|c| !c.is_empty()) {
            ids.push(c.into());
        }
    }
    ids.extend(["path-built", "source-open"].map(String::from));
    ids.sort();
    ids.dedup();
    ids
}

#[test]
fn every_clip_the_core_names_has_been_rendered() {
    // After Cyber Academy's every-lesson-has-its-clip check: each clip the
    // core can ask for points at files that exist, in both schemes, made by
    // a render (its manifest is beside them).
    let clips: Value = serde_json::from_str(&read("data/clips.json")).unwrap();
    let ids = clips_the_core_names();
    // 23 topics (debt from P41), 5 explainers, the path and the source. No
    // card, deck or swipe plays one since T56.
    assert_eq!(ids.len(), 23 + 5 + 2);
    for id in &ids {
        let c = clips["clips"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id.as_str())
            .unwrap_or_else(|| panic!("clip {id} has no entry in clips.json"));
        for key in ["file", "still", "file_dark", "still_dark"] {
            let f = c[key].as_str().unwrap_or("");
            assert!(!f.is_empty(), "clip {id} has no {key}");
            // media/ in the built page is deck/media/ in the repository
            let on_disk = root().join("deck").join(f);
            assert!(on_disk.is_file(), "clip {id}'s {key} {f} is not under deck/media");
        }
        assert!(
            root().join("deck/media").join(id).join("manifest.json").is_file(),
            "clip {id} has no manifest: render it with tools/manim/build.py"
        );
    }
}

#[test]
fn the_explainer_clips_draw_the_cores_numbers() {
    // The scene files tools/manim/clips.py wrote must hold what explain.rs
    // gives today: a changed figure or label without a new scene file fails.
    // (explain.rs's own tests check the numbers by hand, against the SEC's.)
    let clips: tool_core::data::Clips = serde_json::from_str(&read("data/clips.json")).unwrap();
    let mut drawn = 0;
    for c in clips
        .clips
        .iter()
        .filter(|c| c.figure.is_some() || !c.labels.is_empty())
    {
        let d = tool_core::explain::draw(c);
        let scene: Value = serde_json::from_str(&read(&format!("deck/scenes/{}.json", c.id))).unwrap();
        let p = &scene["params"];
        assert_eq!(
            p["values"],
            serde_json::to_value(&d.values).unwrap(),
            "{} values",
            c.id
        );
        assert_eq!(
            p["texts"],
            serde_json::to_value(&d.texts).unwrap(),
            "{} labels",
            c.id
        );
        assert_eq!(p["cite"], d.cite.as_str(), "{} cite", c.id);
        drawn += 1;
    }
    assert_eq!(drawn, 5);
    // The fee scene names the SEC's three ends, worked in explain.rs's test.
    let fees: Value = serde_json::from_str(&read("deck/scenes/explain-fees.json")).unwrap();
    assert_eq!(fees["params"]["texts"]["end_2"], "about $179,000");
}

#[test]
fn an_explainer_plays_beside_its_step_on_the_path_and_not_on_the_card() {
    let mut a = app();
    let ui = mockup_user(&mut a);
    let card = panel_named(&ui, "card");
    assert!(card["items"]
        .as_array()
        .unwrap()
        .iter()
        .all(|i| i.get("clip").is_none()));
    ok(&a.act("deck.keep", ""));
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("screen.show", "path"));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    // inv-what-index is under Start here, which opens with its full text
    // (T28), so its clip shows; closing its More puts the clip away.
    let index = items.iter().find(|i| i["id"] == "inv-what-index").unwrap();
    assert_eq!(index["clip"]["file"], "media/explain-index/light/step-01.mp4");
    let ui = ok(&a.act("step.more", "inv-what-index"));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    let index = items.iter().find(|i| i["id"] == "inv-what-index").unwrap();
    assert!(
        index.get("clip").is_none(),
        "the clip goes with the full text (GP-Q33 A)"
    );
    let ui = ok(&a.act("step.more", "inv-what-index"));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    let etf = items.iter().find(|i| i["id"] == "inv-what-etf").unwrap();
    assert!(etf.get("clip").is_none());
    let ui = ok(&a.act("screen.show", "about"));
    assert_eq!(
        panel_named(&ui, "about-0")["clip"]["file"],
        "media/explain-search/light/step-01.mp4"
    );
}

#[test]
fn the_plan_file_names_helpers_under_eighteen_only() {
    // inv-start's account step names a helper (data/pathways.json): the file
    // says who helps for a 16-year-old, and not for an 18-year-old.
    let file = |age: &str| {
        let mut a = app();
        for (n, v) in [
            ("intake.age", age),
            ("intake.money", "500"),
            ("intake.zip", "27601"),
            ("intake.goals", "investing"),
            ("intake.time_frame", "few"),
            ("intake.experience", "new"),
            ("intake.done", ""),
        ] {
            ok(&a.act(n, v));
        }
        a.act("deck.keep", "");
        a.act("deck.keep", "");
        ok(&a.act("plan.file", ""))["download"]["text"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert!(file("16").contains("Help from "));
    assert!(!file("18").contains("Help from "));
}

fn panel_named<'a>(ui: &'a Value, id: &str) -> &'a Value {
    ui["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == id)
        .unwrap_or_else(|| panic!("no panel {id}"))
}

/// The mockup's card: numbered steps with nothing to press, then Skip and
/// Keep right under them, and the four decks as tabs.
#[test]
fn the_card_holds_only_its_steps_so_keep_and_skip_sit_under_it() {
    let mut a = app();
    let ui = mockup_user(&mut a);
    let card = panel_named(&ui, "card");
    let names: Vec<&str> = card["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["deck.skip", "deck.keep", "deck.done"]);
    let items = card["items"].as_array().unwrap();
    for it in items {
        assert!(
            it.get("actions").is_none(),
            "{} has buttons on the card",
            it["id"]
        );
        assert!(it.get("note").is_none(), "{} has its own draft line", it["id"]);
    }
    // inv-learn has five steps, none limited by age or state.
    let numbers: Vec<&str> = items.iter().map(|i| i["number"].as_str().unwrap()).collect();
    assert_eq!(numbers, ["1", "2", "3", "4", "5"]);
    let tabs: Vec<(&str, bool)> = card["tabs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["label"].as_str().unwrap(), t["current"] == true))
        .collect();
    assert_eq!(
        tabs,
        [
            ("Investing", true),
            ("Education", false),
            ("Managing money", false),
            ("Job opportunities", false)
        ]
    );
    assert!(card["foot"].as_str().unwrap().contains("arrow"));
    // no clip plays as it arrives, over the screen or in the card (T56)
    assert!(ui.get("clip").is_none());
    assert!(card.get("clip").is_none());
}

#[test]
fn the_paths_steps_are_numbered_once_across_their_groups() {
    let mut a = app();
    mockup_user(&mut a);
    for _ in 0..3 {
        ok(&a.act("deck.keep", ""));
    }
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("screen.show", "path"));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    let numbers: Vec<String> = items
        .iter()
        .filter(|i| i["kind"] == "step")
        .map(|i| i["number"].as_str().unwrap().to_string())
        .collect();
    assert!(
        numbers.len() > 4,
        "the three kept pathways give more than four steps"
    );
    let want: Vec<String> = (1..=numbers.len()).map(|n| n.to_string()).collect();
    assert_eq!(numbers, want);
    assert!(items
        .iter()
        .filter(|i| i["kind"] == "group")
        .all(|g| g.get("number").is_none()));
}

/// GP-7: a quote from an investing source sits beside the line that any
/// investment can lose value; a quote about pay doesn't need it.
#[test]
fn an_investing_quote_carries_the_lose_line_and_a_pay_quote_does_not() {
    let lose = "Any investment can lose value, including index funds and ETFs.";
    let mut a = app();
    mockup_user(&mut a);
    let ui = ok(&a.act("chat.ask", "what is an index fund"));
    let reply = &panel_named(&ui, "chat")["items"][1];
    assert!(reply["cite"].as_str().unwrap().contains("Index Fund"));
    assert_eq!(reply["caution"], lose);
    let ui = ok(&a.act("chat.ask", "how do taxes on a paycheck work"));
    let reply = &panel_named(&ui, "chat")["items"][3];
    assert!(reply["cite"].as_str().unwrap().contains("Tax tips for students"));
    assert!(reply.get("caution").is_none());
    assert!(reply
        .get("note")
        .unwrap()
        .as_str()
        .unwrap()
        .contains("shared words"));
}

/// Each suggestion under "Try asking" finds the topic it was written for.
#[test]
fn each_suggested_question_finds_its_topic() {
    let mut a = app();
    let ui = mockup_user(&mut a);
    let asks: Vec<String> = panel_named(&ui, "chat")["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            assert_eq!(x["name"], "chat.ask");
            x["value"].as_str().unwrap().to_string()
        })
        .collect();
    assert_eq!(asks.len(), 3);
    let want = ["index-funds", "fees", "work-rules"];
    for (q, w) in asks.iter().zip(want) {
        let mut s = session();
        s.act("chat.ask", q).unwrap();
        let t = s
            .state
            .chat
            .last()
            .unwrap()
            .topic
            .unwrap_or_else(|| panic!("{q} found no topic"));
        assert_eq!(s.data.topics.topics[t].id, w, "{q}");
    }
}

#[test]
fn the_viewer_names_the_passage_it_highlights() {
    let mut a = app();
    mockup_user(&mut a);
    let ui = ok(&a.act("chat.ask", "what is an index fund"));
    // Open what the reply's own View source names, not a passage number.
    let reply = panel_named(&ui, "chat")["items"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    let view = reply["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["name"] == "source.open")
        .unwrap()["value"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(view.starts_with("inv-index#"), "{view}");
    let ui = ok(&a.act("source.open", &view));
    let v = &panel_named(&ui, "viewer")["viewer"];
    assert_eq!(v["label"], "What the side chat quoted");
    assert!(v["mark"]
        .as_str()
        .unwrap()
        .starts_with("An index fund is a mutual fund"));
    let ui = ok(&a.act("source.open", "inv-index"));
    assert!(panel_named(&ui, "viewer")["viewer"].get("label").is_none());
}

/// data/embed.json is built from the data's own words (tools/embed/build.py);
/// a word the data gained after the last build has no vector, so the table
/// is out of step (R3.15). The same files build.py reads.
#[test]
fn every_word_in_the_data_has_a_vector() {
    let s = session();
    let mut texts: Vec<String> = [
        "data/pathways.json",
        "data/topics.json",
        "data/strings.json",
        "data/intake.json",
        "data/about.json",
    ]
    .iter()
    .map(|f| read(f))
    .collect();
    for e in fs::read_dir(root().join("sources")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "txt") {
            texts.push(fs::read_to_string(p).unwrap());
        }
    }
    let mut missing: Vec<String> = texts
        .iter()
        .flat_map(|t| tool_core::embed::tokens(t))
        .filter(|w| !s.data.vectors.by_word.contains_key(w))
        .collect();
    missing.sort();
    missing.dedup();
    assert!(
        missing.is_empty(),
        "rerun tools/embed/build.py: {} words have no vector, such as {:?}",
        missing.len(),
        &missing[..missing.len().min(8)]
    );
}

/// GP-Q16 A: on a phone the side chat is a sheet at the foot of the screen.
/// It starts closed, so the card and its Keep and Skip are in view; its
/// button opens it and puts the cursor in the box; asking keeps it open (a
/// suggestion pressed while it is closed opens it); pressing again closes it.
#[test]
fn the_side_chat_is_a_sheet_that_opens_and_closes() {
    let strings: Value = serde_json::from_str(&read("data/strings.json")).unwrap();
    let mut a = app();
    let ui = mockup_user(&mut a);
    let chat = panel_named(&ui, "chat");
    assert!(chat.get("open").is_none(), "the sheet starts closed");
    assert_eq!(chat["toggle"]["name"], "chat.toggle");
    assert_eq!(chat["toggle"]["label"], strings["chat.open"]);

    let ui = ok(&a.act("chat.toggle", ""));
    let chat = panel_named(&ui, "chat");
    assert_eq!(chat["open"], true);
    assert_eq!(chat["toggle"]["label"], strings["chat.close"]);
    assert_eq!(ui["focus"], "ask");

    let ui = ok(&a.act("chat.toggle", ""));
    assert!(
        panel_named(&ui, "chat").get("open").is_none(),
        "pressing again closes it"
    );

    let ui = ok(&a.act("chat.ask", "What's an index fund?"));
    assert_eq!(panel_named(&ui, "chat")["open"], true, "asking opens it");

    // Viewing the quoted source, or going to another screen, puts it away.
    let view = panel_named(&ui, "chat")["items"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|it| it["actions"].as_array().cloned().unwrap_or_default())
        .find(|act| act["name"] == "source.open")
        .expect("the answer offers its source");
    let ui = ok(&a.act("source.open", view["value"].as_str().unwrap()));
    assert!(
        panel_named(&ui, "chat").get("open").is_none(),
        "opening the source closes the sheet"
    );
    ok(&a.act("chat.toggle", ""));
    let ui = ok(&a.act("screen.show", "path"));
    assert!(
        panel_named(&ui, "chat").get("open").is_none(),
        "another screen closes the sheet"
    );
}

/// The mobile kit's touch floor lives in data (D3) and the stylesheet draws
/// it; the two must agree, or a target could be drawn smaller than the floor.
#[test]
fn the_touch_floor_in_data_is_the_one_the_stylesheet_draws() {
    let look: Value = serde_json::from_str(&read("data/look.json")).unwrap();
    assert_eq!(look["touch_px"], 44, "Apple's guidance, as the kit gives it");
    let css = read("web/style.css");
    assert!(
        css.contains(&format!("--touch: {}px;", look["touch_px"])),
        "web/style.css's --touch is not data/look.json's touch_px"
    );
}

fn actions_of(p: &Value) -> Vec<(String, bool)> {
    p["actions"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|x| {
                    (
                        x["name"].as_str().unwrap().to_string(),
                        x["enabled"].as_bool().unwrap(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Done swiping asks first (GP-Q32 A): how many were kept, Keep swiping and
/// Make my plan, which is off with nothing kept; no swipe while it asks.
#[test]
fn done_swiping_asks_first_and_needs_a_kept_pathway() {
    let mut a = app();
    mockup_user(&mut a);
    let ui = ok(&a.act("deck.done", ""));
    let card = panel_named(&ui, "card");
    assert_eq!(card["kind"], "confirm");
    assert_eq!(
        actions_of(card),
        vec![("deck.back".to_string(), true), ("plan.make".to_string(), false)]
    );
    assert!(card["foot"].as_str().unwrap().contains("at least one"));
    assert!(ui.get("swipe").is_none() && ui.get("keys").is_none());
    assert!(
        a.act("plan.make", "").contains("error"),
        "a plan with nothing kept"
    );
    ok(&a.act("deck.back", ""));
    ok(&a.act("deck.keep", ""));
    let ui = ok(&a.act("deck.done", ""));
    let card = panel_named(&ui, "card");
    assert!(card["text"].as_str().unwrap().contains("You've kept 1."));
    assert_eq!(actions_of(card)[1], ("plan.make".to_string(), true));
    let ui = ok(&a.act("plan.make", ""));
    assert_eq!(ui["screen"], "path");
}

/// After the last card the question shows in place of a jump to the plan.
#[test]
fn after_the_last_card_the_question_shows() {
    let mut a = app();
    let mut ui = mockup_user(&mut a);
    for _ in 0..200 {
        if panel_named(&ui, "card")["kind"] == "confirm" {
            break;
        }
        ui = ok(&a.act("deck.keep", ""));
    }
    assert_eq!(ui["screen"], "deck");
    let card = panel_named(&ui, "card");
    assert_eq!(card["kind"], "confirm");
    assert_eq!(actions_of(card), vec![("plan.make".to_string(), true)]);
}

/// A card's steps are icon and headline only (GP-Q35 A); on the plan a step
/// is icon, headline, line, source and Done, and More opens its full text
/// (GP-Q33 A).
#[test]
fn a_card_shows_headlines_and_the_plan_opens_full_text_on_more() {
    let mut a = app();
    let ui = mockup_user(&mut a);
    let card = panel_named(&ui, "card");
    assert!(!card["icon"].as_array().unwrap().is_empty(), "the card's picture");
    for it in card["items"].as_array().unwrap() {
        assert!(!it["heading"].as_str().unwrap().is_empty());
        assert!(!it["icon"].as_array().unwrap().is_empty());
        assert!(it.get("text").is_none() && it.get("more").is_none(), "{it}");
    }
    ok(&a.act("deck.keep", ""));
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("screen.show", "path"));
    let steps: Vec<Value> = panel_named(&ui, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["kind"] == "step")
        .cloned()
        .collect();
    // A step under Start here opens with its full text (T28, GP-Q40 A).
    let index = steps.iter().find(|i| i["id"] == "inv-what-index").unwrap();
    assert_eq!(index["heading"], "What's an index fund?");
    assert_eq!(
        index["text"],
        "It follows a market index, so your investment moves with it."
    );
    assert!(index["more"]
        .as_str()
        .unwrap()
        .starts_with("An index fund aims to match a market index."));
    // A step under Up next shows its headline and line until More.
    let fees = steps.iter().find(|i| i["id"] == "inv-fees-check").unwrap();
    assert!(fees.get("more").is_none());
    let names: Vec<&str> = fees["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["plan.done", "step.more"]);
    let ui = ok(&a.act("step.more", "inv-fees-check"));
    let index = panel_named(&ui, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "inv-fees-check")
        .unwrap()
        .clone();
    assert!(!index["more"].as_str().unwrap().is_empty());
    let names: Vec<&str> = index["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["plan.done", "step.more", "source.open"]);
}

/// Asking the chat for it simpler closes every More; for more detail opens
/// them all; the steps, their order and their sources don't move (GP-Q33 A).
#[test]
fn the_chat_closes_and_opens_every_more_without_moving_a_step() {
    let mut a = app();
    mockup_user(&mut a);
    ok(&a.act("deck.keep", ""));
    ok(&a.act("deck.keep", ""));
    let shape = |ui: &Value| -> Vec<(String, String)> {
        panel_named(ui, "path")["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| {
                // the same step in the same place, still naming its source
                let cited = i["kind"] != "step" || !i["cite"].as_str().unwrap_or("").is_empty();
                (i["id"].as_str().unwrap().to_string(), cited.to_string())
            })
            .collect()
    };
    let before = ok(&a.act("screen.show", "path"));
    let ui = ok(&a.act("chat.ask", "can you give me more detail?"));
    assert_eq!(shape(&ui), shape(&before));
    let all_open = panel_named(&ui, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["kind"] == "step")
        .all(|i| i.get("more").is_some());
    assert!(all_open);
    assert!(ui.to_string().contains("All steps are open"));
    let ui = ok(&a.act("chat.ask", "make my plan simpler please"));
    assert_eq!(shape(&ui), shape(&before));
    assert!(panel_named(&ui, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .all(|i| i.get("more").is_none()));
    assert!(ui.to_string().contains("just the headline and short line"));
}

/// The bundle with the goal set's bar at zero, so the goal box shows
/// whatever it scores: for the box's behaviour, which the real bar hides
/// while the held-out lines fail it (R4.11).
fn app_with_goal_box() -> App {
    let mut b: Value = serde_json::from_str(&bundle()).unwrap();
    let mut set: Value = serde_json::from_str(b["goal_set"].as_str().unwrap()).unwrap();
    set["bar"] = serde_json::json!({"hit_pct": 0, "wrong_pct_max": 100, "none_pct": 0});
    b["goal_set"] = Value::String(set.to_string());
    App::start(&b.to_string(), &read("GLOSSARY.md"))
}

fn field_named<'a>(ui: &'a Value, id: &str) -> Option<&'a Value> {
    panel_named(ui, "intake")["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == id)
}

fn goals_on(ui: &Value) -> Vec<String> {
    field_named(ui, "goals").unwrap()["options"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|o| o["on"] == true)
        .map(|o| o["value"].as_str().unwrap().to_string())
        .collect()
}

/// GP-Q28 A: the box shows only when its scores on the held-out written
/// goals meet the bar, and its actions do nothing while it's hidden.
#[test]
fn the_goal_box_shows_only_when_the_held_out_lines_meet_the_bar() {
    let s = session();
    let mut a = app();
    let ui = ok(&a.act("screen.same", ""));
    assert_eq!(field_named(&ui, "words").is_some(), s.data.goal_scores.shown);
    if !s.data.goal_scores.shown {
        assert!(a.act("intake.words", "start a business").contains("error"));
        assert!(a.act("intake.match", "").contains("error"));
    }
    let mut b = app_with_goal_box();
    let ui = ok(&b.act("screen.same", ""));
    let f = field_named(&ui, "words").expect("the box shows when the bar is met");
    assert_eq!(f["kind"], "words");
    assert_eq!(f["button"]["name"], "intake.match");
    let ids: Vec<&str> = panel_named(&ui, "intake")["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "age",
            "money",
            "zip",
            "words",
            "goals",
            "time_frame",
            "experience",
            "more",
            "more-grade",
            "more-interests",
            "more-after"
        ]
    );
}

/// The box ticks the goals its words match, never one the user unticked,
/// and says which matched, or that none did.
#[test]
fn the_goal_box_ticks_what_it_matches_and_not_what_was_unticked() {
    let mut a = app_with_goal_box();
    ok(&a.act("intake.words", "start my own business and get a part time job"));
    let ui = ok(&a.act("intake.match", ""));
    // In the intake's order: investing, job, money, business, scholarship.
    assert_eq!(goals_on(&ui), ["job", "business"]);
    let note = field_named(&ui, "words").unwrap()["note"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(note.contains("Find a job, Start a business"), "{note}");
    ok(&a.act("intake.goals", "job"));
    let ui = ok(&a.act("intake.match", ""));
    assert_eq!(goals_on(&ui), ["business"], "an unticked goal stays unticked");
    ok(&a.act("intake.goals", "job"));
    ok(&a.act("intake.words", "learn to play guitar"));
    let ui = ok(&a.act("intake.match", ""));
    assert_eq!(goals_on(&ui), ["job", "business"], "no match changes nothing");
    let note = field_named(&ui, "words").unwrap()["note"].as_str().unwrap();
    assert!(note.starts_with("We couldn't match that"), "{note}");
}

/// GP-Q28 A: the box's words aren't saved, printed or put in the file. Once
/// the intake is done they're gone from every screen the core describes.
#[test]
fn the_goal_box_words_are_never_kept() {
    let mut a = app_with_goal_box();
    let words = "start a lemonade business";
    ok(&a.act("intake.words", words));
    ok(&a.act("intake.match", ""));
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        ok(&a.act(n, v));
    }
    let mut seen = vec![a.act("intake.done", "")];
    for (n, v) in [
        ("deck.keep", ""),
        ("deck.done", ""),
        ("plan.make", ""),
        ("plan.print", ""),
        ("plan.keep", ""),
        ("plan.file", ""),
        ("screen.show", "intake"),
    ] {
        seen.push(a.act(n, v));
    }
    for (k, text) in seen.iter().enumerate() {
        assert!(!text.contains("lemonade"), "the words came back at step {k}");
    }
}

#[test]
fn a_pathways_steps_sit_under_its_title_inside_each_when_group() {
    // T25, GP-Q39 A. The mockup user keeps every card. inv-fees-check is the
    // fifth step of inv-learn ("Get to know investing"), the investing deck's
    // first pathway, and comes "next"; its siblings come "start". Under "Up
    // next" it must sit under inv-learn's title, not under the budget step's
    // pathway before it.
    let mut a = app();
    mockup_user(&mut a);
    for _ in 0..40 {
        a.act("deck.keep", "");
    }
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("screen.show", "path"));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    let under = |id: &str| -> String {
        let at = items.iter().position(|i| i["id"] == id).unwrap();
        items[..at]
            .iter()
            .rev()
            .take_while(|i| i["kind"] != "group")
            .find(|i| i["kind"] == "pathway")
            .map(|i| i["heading"].as_str().unwrap().to_string())
            .unwrap_or_default()
    };
    assert_eq!(under("inv-fees-check"), "Get to know investing");
    assert_eq!(under("inv-what-index"), "Get to know investing");
    // Every step has a pathway title above it in its group, and a title only
    // comes where the pathway changes.
    for (k, i) in items.iter().enumerate() {
        if i["kind"] == "step" {
            assert!(
                !under(i["id"].as_str().unwrap()).is_empty(),
                "{} has no pathway",
                i["id"]
            );
        }
        if i["kind"] == "pathway" {
            assert_eq!(items[k + 1]["kind"], "step", "a title with no step under it");
        }
    }
    let mut last = "";
    for i in &items {
        match i["kind"].as_str().unwrap() {
            "group" => last = "",
            "pathway" => {
                let h = i["heading"].as_str().unwrap();
                assert_ne!(h, last, "the same pathway titled twice in a row");
                last = h;
            }
            _ => {}
        }
    }
    // The file names the pathway too.
    let file = ok(&a.act("plan.file", ""))["download"]["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(file.contains("Get to know investing\n\n1. "), "{file}");
}

fn strings() -> Value {
    serde_json::from_str(&read("data/strings.json")).unwrap()
}

fn swipe_tab_on(ui: &Value) -> bool {
    ui["nav"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["value"] == "deck")
        .unwrap()["enabled"]
        .as_bool()
        .unwrap()
}

#[test]
fn changing_an_answer_after_a_deal_waits_for_a_new_deal() {
    // T26, R4.19: the team changed their goals by the Your answers tab and
    // the Swipe tab went on with the deck dealt from the old ones.
    let changed = strings()["intake.changed"].as_str().unwrap().to_string();
    let mut a = app();
    mockup_user(&mut a);
    a.act("deck.keep", "");
    a.act("screen.show", "path");
    let ui = ok(&a.act("screen.show", "intake"));
    assert!(
        swipe_tab_on(&ui),
        "nothing changed yet, so the deck is still yours"
    );
    assert!(!panel_named(&ui, "intake")["lines"]
        .as_array()
        .unwrap()
        .iter()
        .any(|l| l == &changed));
    for g in ["investing", "job", "business", "money"] {
        a.act("intake.goals", g);
    }
    let ui = ok(&a.act("screen.same", ""));
    assert!(!swipe_tab_on(&ui), "the Swipe tab waits for a new deal");
    assert!(
        panel_named(&ui, "intake")["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l == &changed),
        "the answers screen says why"
    );
    let ui = ok(&a.act("screen.show", "deck"));
    assert_eq!(ui["screen"], "intake", "the old deck can't be reached");
    // Dealt again with the ZIP box empty: the state it gave is kept (GP-Q7).
    let ui = ok(&a.act("intake.done", ""));
    assert_eq!(ui["screen"], "deck");
    assert!(swipe_tab_on(&ui));
    let p: Pathways = serde_json::from_str(&read("data/pathways.json")).unwrap();
    let heading = panel_named(&ui, "card")["heading"].as_str().unwrap().to_string();
    let first = p.pathways.iter().find(|x| x.title == heading).unwrap();
    assert!(
        first.goals.iter().any(|g| g == "business" || g == "money"),
        "the new deal fits the new goals, not \"{heading}\""
    );
    // Changing an answer and changing it back leaves the deck as dealt.
    a.act("screen.show", "intake");
    a.act("intake.goals", "money");
    assert!(!swipe_tab_on(&ok(&a.act("screen.same", ""))));
    a.act("intake.goals", "money");
    assert!(swipe_tab_on(&ok(&a.act("screen.same", ""))));
}

#[test]
fn each_card_says_which_of_your_goals_it_fits() {
    // T26: goals share cards, so a card says which of yours it's here for.
    let s = strings();
    let intake: Value = serde_json::from_str(&read("data/intake.json")).unwrap();
    let p: Pathways = serde_json::from_str(&read("data/pathways.json")).unwrap();
    let mut a = app();
    let mut ui = mockup_user(&mut a);
    let mut seen = 0;
    while ui["screen"] == "deck" && panel_named(&ui, "card")["kind"] == "card" {
        let card = panel_named(&ui, "card");
        let heading = card["heading"].as_str().unwrap();
        let pw = p.pathways.iter().find(|x| x.title == heading).unwrap();
        let labels: Vec<&str> = intake["goals"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|g| {
                let id = g["id"].as_str().unwrap();
                ["investing", "job"].contains(&id) && pw.goals.iter().any(|x| x == id)
            })
            .map(|g| g["label"].as_str().unwrap())
            .collect();
        assert!(!labels.is_empty(), "\"{heading}\" fits none of the goals picked");
        let want = s["deck.for"]
            .as_str()
            .unwrap()
            .replace("{goals}", &labels.join(", "));
        assert_eq!(card["lines"][0], want.as_str(), "on \"{heading}\"");
        seen += 1;
        ui = ok(&a.act("deck.skip", ""));
    }
    assert!(seen >= 4, "only {seen} cards");
}

fn field_ids(ui: &Value) -> Vec<String> {
    panel_named(ui, "intake")["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap().to_string())
        .collect()
}

fn pressed(ui: &Value, field: &str) -> Vec<String> {
    panel_named(ui, "intake")["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == field)
        .map(|f| {
            f["options"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|o| o["on"] == true)
                .map(|o| o["value"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_seventh_question_asks_one_optional_pick_per_goal() {
    // T27, GP-Q40 A.
    let mut a = app();
    let ui = ok(&a.ui());
    assert!(
        !field_ids(&ui).iter().any(|f| f.starts_with("pref")),
        "no goals, no seventh question"
    );
    a.act("intake.goals", "business");
    let ui = ok(&a.act("intake.goals", "investing"));
    let ids = field_ids(&ui);
    let at = ids.iter().position(|f| f == "prefs").expect("its heading");
    // in the goals' order, after the six questions
    assert_eq!(
        &ids[at..],
        [
            "prefs",
            "pref-investing",
            "pref-business",
            "more",
            "more-grade",
            "more-interests",
            "more-after"
        ]
    );
    assert!(ids.iter().position(|f| f == "experience").unwrap() < at);
    let ui = ok(&a.act("intake.pref", "investing-risk"));
    assert_eq!(pressed(&ui, "pref-investing"), ["investing-risk"]);
    let ui = ok(&a.act("intake.pref", "investing-learn"));
    assert_eq!(
        pressed(&ui, "pref-investing"),
        ["investing-learn"],
        "one pick per goal"
    );
    let ui = ok(&a.act("intake.pref", "business-buyers"));
    assert_eq!(pressed(&ui, "pref-business"), ["business-buyers"]);
    assert_eq!(
        pressed(&ui, "pref-investing"),
        ["investing-learn"],
        "a pick in one goal leaves the other"
    );
    let ui = ok(&a.act("intake.pref", "investing-learn"));
    assert!(
        pressed(&ui, "pref-investing").is_empty(),
        "picking it again clears it"
    );
    assert!(a.act("intake.pref", "nope").contains("error"));
    // Skipping it still deals; a goal unticked takes its pick with it.
    a.act("intake.pref", "investing-account");
    a.act("intake.goals", "investing");
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        a.act(n, v);
    }
    let ui = ok(&a.act("intake.done", ""));
    assert_eq!(ui["screen"], "deck");
    let s = {
        let mut s = session();
        for (n, v) in [
            ("intake.age", "16"),
            ("intake.money", "500"),
            ("intake.zip", "27601"),
            ("intake.goals", "business"),
            ("intake.goals", "investing"),
            ("intake.pref", "investing-account"),
            ("intake.goals", "investing"),
            ("intake.time_frame", "few"),
            ("intake.experience", "new"),
            ("intake.done", ""),
        ] {
            s.act(n, v).unwrap();
        }
        s
    };
    assert!(
        s.state.answers.as_ref().unwrap().prefs.is_empty(),
        "the unticked goal's pick is gone"
    );
}

#[test]
fn a_pick_puts_its_pathways_first_and_changes_the_deal() {
    // T27: a pick puts its pathways first. Every card that fits is dealt
    // (GP-Q59 A), so the pick changes the order, not the cards.
    let deal = |pick: &str| -> Vec<(String, Vec<String>)> {
        let mut s = session();
        for (n, v) in [
            ("intake.age", "16"),
            ("intake.money", "500"),
            ("intake.zip", "27601"),
            ("intake.goals", "investing"),
            ("intake.goals", "job"),
            ("intake.time_frame", "few"),
            ("intake.experience", "new"),
        ] {
            s.act(n, v).unwrap();
        }
        if !pick.is_empty() {
            s.act("intake.pref", pick).unwrap();
        }
        s.act("intake.done", "").unwrap();
        let p = &s.data.pathways.pathways;
        s.state
            .decks
            .iter()
            .map(|d| {
                (
                    d.id.clone(),
                    d.pathways.iter().map(|&k| p[k].id.clone()).collect(),
                )
            })
            .collect()
    };
    let none = deal("");
    let jobs = |d: &[(String, Vec<String>)]| d.iter().find(|x| x.0 == "jobs").unwrap().1.clone();
    let invs = |d: &[(String, Vec<String>)]| d.iter().find(|x| x.0 == "investing").unwrap().1.clone();
    assert_eq!(
        jobs(&none)[4],
        "job-resume",
        "without the pick the resume card comes fifth, in the data's order"
    );
    let resume = deal("job-resume");
    assert_eq!(jobs(&resume)[0], "job-resume", "with it, it's first");
    assert_eq!(jobs(&resume).len(), 6, "the same six cards either way");
    let account = deal("investing-account");
    assert_eq!(invs(&account)[0], "inv-start");
    let spread = deal("investing-risk");
    assert_eq!(
        &invs(&spread)[..2],
        ["inv-risk", "inv-spread"],
        "both risk pathways first; for someone new, the one for new investors leads"
    );
}

#[test]
fn every_pick_names_a_pathway_for_its_goal() {
    // The data: each pick puts at least one pathway of its goal first, and
    // each pathway's picks are real picks for one of its goals.
    let intake: Value = serde_json::from_str(&read("data/intake.json")).unwrap();
    let p: Pathways = serde_json::from_str(&read("data/pathways.json")).unwrap();
    let groups = intake["prefs"].as_array().unwrap();
    let goals: Vec<&str> = intake["goals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["id"].as_str().unwrap())
        .collect();
    assert_eq!(groups.len(), goals.len(), "one follow-up for each goal");
    for g in groups {
        let goal = g["goal"].as_str().unwrap();
        for c in g["choices"].as_array().unwrap() {
            let id = c["id"].as_str().unwrap();
            assert!(
                p.pathways
                    .iter()
                    .any(|x| x.prefs.iter().any(|q| q == id) && x.goals.iter().any(|q| q == goal)),
                "{id} names no {goal} pathway"
            );
        }
    }
    for x in &p.pathways {
        for q in &x.prefs {
            let g = groups
                .iter()
                .find(|g| {
                    g["choices"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|c| c["id"] == q.as_str())
                })
                .unwrap_or_else(|| panic!("{}: no pick {q}", x.id));
            assert!(
                x.goals.iter().any(|y| y == g["goal"].as_str().unwrap()),
                "{}: {q} is for another goal",
                x.id
            );
        }
    }
}

#[test]
fn start_here_opens_and_says_what_it_holds() {
    // T28, GP-Q40 A. The mockup user keeps the first two investing cards.
    let s = strings();
    let mut a = app();
    mockup_user(&mut a);
    a.act("deck.keep", "");
    a.act("deck.keep", "");
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("screen.show", "path"));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    let first_at = items.iter().position(|i| i["id"] == "when-first").unwrap();
    let next_at = items
        .iter()
        .position(|i| i["kind"] == "group" && i["id"] != "when-first")
        .unwrap();
    let first: Vec<&Value> = items[first_at..next_at]
        .iter()
        .filter(|i| i["kind"] == "step")
        .collect();
    let titles: Vec<&str> = items[first_at..next_at]
        .iter()
        .filter(|i| i["kind"] == "pathway")
        .map(|i| i["heading"].as_str().unwrap())
        .collect();
    assert!(first.len() > 1 && titles.len() == 2);
    let want = s["path.first_many"]
        .as_str()
        .unwrap()
        .replace("{count}", &first.len().to_string())
        .replace(
            "{pathways}",
            &format!("{} {} {}", titles[0], s["path.and"].as_str().unwrap(), titles[1]),
        );
    assert_eq!(items[first_at]["text"], want.as_str());
    // The first three of Start here open (look.json start_open, R4.27);
    // the mockup user's Start here holds more than three, so the rest wait.
    assert!(first.len() > 3);
    let open: Vec<bool> = first.iter().map(|i| i.get("more").is_some()).collect();
    let mut want_open = vec![true; 3];
    want_open.resize(first.len(), false);
    assert_eq!(open, want_open, "Start here opens its first three");
    assert!(
        items[next_at..]
            .iter()
            .filter(|i| i["kind"] == "step")
            .all(|i| i.get("more").is_none()),
        "the rest wait for More"
    );
    // the chat's simpler closes every step, more detail opens every step
    let ui = ok(&a.act("chat.ask", s["chat.simpler_asks"][0].as_str().unwrap()));
    assert!(panel_named(&ui, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .all(|i| i.get("more").is_none()));
    let ui = ok(&a.act("chat.ask", s["chat.more_asks"][0].as_str().unwrap()));
    assert!(panel_named(&ui, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["kind"] == "step")
        .all(|i| i.get("more").is_some()));
}

#[test]
fn the_plan_goes_one_step_at_a_time() {
    // P40, GP-Q52 A (T43): the plan opens on one step, and Back, Next and
    // "Done, next step" walk it in the list's own order (its numbering is
    // tested on its own in the_paths_steps_are_numbered_once_across_their_groups).
    let s = strings();
    let st = |k: &str| s[k].as_str().unwrap().to_string();
    let mut a = app();
    mockup_user(&mut a);
    for _ in 0..3 {
        a.act("deck.keep", "");
    }
    // As it opens: one step, the first, with the keys and their foot line.
    let ui = ok(&a.act("plan.make", ""));
    let now = |ui: &Value| -> (String, Vec<(String, bool, String)>, String) {
        let p = panel_named(ui, "path");
        let items = p["items"].as_array().unwrap();
        let steps: Vec<&Value> = items.iter().filter(|i| i["kind"] == "step").collect();
        assert_eq!(steps.len(), 1, "one step shows");
        let id = steps[0]["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["name"] == "plan.done")
            .unwrap()["value"]
            .as_str()
            .unwrap()
            .to_string();
        let nav = items.iter().find(|i| i["kind"] == "nav").unwrap()["actions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| {
                (
                    x["name"].as_str().unwrap().to_string(),
                    x["enabled"].as_bool().unwrap(),
                    x["label"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        let line = p["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l.as_str().unwrap().to_string())
            .find(|l| l.starts_with("Step "))
            .unwrap();
        (id, nav, line)
    };
    let keys: Vec<(String, String)> = ui["keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| {
            (
                k["key"].as_str().unwrap().to_string(),
                k["name"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        keys,
        vec![
            ("ArrowRight".to_string(), "plan.next".to_string()),
            ("ArrowLeft".to_string(), "plan.back".to_string()),
            ("d".to_string(), "plan.done_next".to_string()),
        ]
    );
    assert_eq!(panel_named(&ui, "path")["foot"], st("path.keys"));
    // The list's order, to walk against.
    a.act("plan.all", "");
    let list = ok(&a.act("screen.show", "path"));
    let ids: Vec<String> = panel_named(&list, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["kind"] == "step")
        .map(|i| i["id"].as_str().unwrap().to_string())
        .collect();
    let n = ids.len();
    assert!(n >= 3);
    assert!(ok(&a.act("screen.same", ""))["keys"]
        .as_array()
        .is_none_or(|k| k.is_empty()));
    let ui = ok(&a.act("plan.one", ""));
    let of = |k: usize| format!("Step {k} of {n}");
    let (id, nav, line) = now(&ui);
    assert_eq!((id.as_str(), line), (ids[0].as_str(), of(1)));
    assert_eq!(
        nav,
        vec![
            ("plan.back".to_string(), false, st("path.back")),
            ("plan.done_next".to_string(), true, st("path.done_next")),
            ("plan.next".to_string(), true, st("path.next")),
        ]
    );
    // Back at the first step stays; Next and Back move one.
    assert_eq!(now(&ok(&a.act("plan.back", ""))).0, ids[0]);
    assert_eq!(now(&ok(&a.act("plan.next", ""))).0, ids[1]);
    assert_eq!(now(&ok(&a.act("plan.back", ""))).0, ids[0]);
    // "Done, next step" ticks the step it shows and moves on.
    let (id, _, line) = now(&ok(&a.act("plan.done_next", "")));
    assert_eq!((id.as_str(), line), (ids[1].as_str(), of(2)));
    // At the last step, Next is off and the button says Done.
    let mut ui = Value::Null;
    for _ in 0..n {
        ui = ok(&a.act("plan.next", ""));
    }
    let (id, nav, line) = now(&ui);
    assert_eq!((id.as_str(), line), (ids[n - 1].as_str(), of(n)));
    assert!(!nav[2].1, "Next is off at the last step");
    assert_eq!(nav[1].2, st("path.done_last"));
    let (id, _, _) = now(&ok(&a.act("plan.done_next", "")));
    assert_eq!(id, ids[n - 1], "Done at the end stays on the last step");
    // The list shows what was ticked, and only that.
    let list = ok(&a.act("plan.all", ""));
    let done: Vec<String> = panel_named(&list, "path")["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["kind"] == "step" && i["done"] == true)
        .map(|i| i["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(done, vec![ids[0].clone(), ids[n - 1].clone()]);
}

#[test]
fn the_chart_counts_each_groups_steps_and_what_is_done() {
    // T29, GP-Q40 A: every number on the chart comes from the core.
    let s = strings();
    let mut a = app();
    mockup_user(&mut a);
    for _ in 0..3 {
        a.act("deck.keep", "");
    }
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("screen.show", "path"));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    assert_eq!(items[0]["kind"], "chart", "the chart comes first");
    let count = |group: &str| -> usize {
        let at = items
            .iter()
            .position(|i| i["id"] == format!("when-{group}"))
            .unwrap();
        items[at + 1..]
            .iter()
            .take_while(|i| i["kind"] != "group")
            .filter(|i| i["kind"] == "step")
            .count()
    };
    let bars = items[0]["bars"].as_array().unwrap();
    let intake: Value = serde_json::from_str(&read("data/intake.json")).unwrap();
    let whens: Vec<(&str, &str)> = intake["when"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| (w["id"].as_str().unwrap(), w["label"].as_str().unwrap()))
        .collect();
    let counts: Vec<usize> = whens.iter().map(|(id, _)| count(id)).collect();
    let longest = *counts.iter().max().unwrap();
    for (bar, ((_, label), n)) in bars.iter().zip(whens.iter().zip(counts.iter())) {
        assert_eq!(bar["label"], *label);
        let text = s["path.chart_done"]
            .as_str()
            .unwrap()
            .replace("{done}", "0")
            .replace("{count}", &n.to_string());
        assert_eq!(bar["text"], text.as_str());
        assert_eq!(
            bar["width"].as_u64().unwrap(),
            ((n * 100 + longest / 2) / longest) as u64
        );
        assert_eq!(bar["filled"], 0);
    }
    // Ticking a Start here step done fills its bar.
    let first_step = items.iter().find(|i| i["kind"] == "step").unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let ui = ok(&a.act("plan.done", &first_step));
    let bar = &panel_named(&ui, "path")["items"][0]["bars"][0];
    let n = counts[0];
    assert_eq!(bar["filled"].as_u64().unwrap(), ((100 + n / 2) / n) as u64);
    assert_eq!(
        bar["text"],
        s["path.chart_done"]
            .as_str()
            .unwrap()
            .replace("{done}", "1")
            .replace("{count}", &n.to_string())
            .as_str()
    );
}

#[test]
fn leaving_asks_first_only_while_there_are_answers() {
    // R4.27: answers are never stored (GP-Q6 B), so the page is told to ask
    // before it's left while any are typed or read; Start over clears it.
    let mut a = app();
    let ui = ok(&a.ui());
    assert!(ui.get("guard").is_none(), "a fresh page lets you leave");
    let ui = ok(&a.act("intake.age", "16"));
    assert_eq!(ui["guard"], true, "one typed answer is worth asking about");
    let ui = ok(&a.act("intake.age", ""));
    assert!(ui.get("guard").is_none(), "an emptied box isn't");
    mockup_user(&mut a);
    a.act("deck.keep", "");
    let ui = ok(&a.act("deck.done", ""));
    assert_eq!(ui["guard"], true);
    let ui = ok(&a.act("plan.start_over", ""));
    assert!(
        ui.get("guard").is_none(),
        "Start over clears everything, so nothing to lose"
    );
}

#[test]
fn a_company_page_is_counted_and_marked_on_its_own() {
    // R4.28: Microsoft's careers advice is the one company page; the About
    // page counts it apart from federal, state and research sources, and the
    // Sources list marks it.
    let s = strings();
    let lib: Value = serde_json::from_str(&read("data/library.json")).unwrap();
    let companies: Vec<&Value> = lib["sources"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["kind"] == "company")
        .collect();
    assert_eq!(companies.len(), 1);
    assert_eq!(companies[0]["id"], "job-resume-first");
    let mut a = app();
    let ui = ok(&a.act("screen.show", "about"));
    let text = ui.to_string();
    assert!(
        text.contains("research reports and 1 from a company's careers advice"),
        "the count"
    );
    let ui = ok(&a.act("screen.show", "sources"));
    assert!(
        ui.to_string()
            .contains(&format!("\"badge\":{}", s["kind.company"])),
        "the badge"
    );
    // Every Treasury resume step says it's for federal jobs.
    let p: Value = serde_json::from_str(&read("data/pathways.json")).unwrap();
    for pw in p["pathways"].as_array().unwrap() {
        for st in pw["steps"].as_array().unwrap() {
            if st["cite"] == "job-resume" {
                for k in ["text", "line"] {
                    assert!(
                        st[k].as_str().unwrap().contains("federal"),
                        "{}: {k} says federal",
                        st["id"]
                    );
                }
            }
        }
    }
}

#[test]
fn start_heres_line_counts_pathways_past_three() {
    // R4.27: keep every card and Start here's steps come from many
    // pathways; past three (look.json start_names) the line counts them.
    let s = strings();
    let mut a = app();
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "investing"),
        ("intake.goals", "money"),
        ("intake.goals", "job"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
        ("intake.done", ""),
    ] {
        a.act(n, v);
    }
    for _ in 0..40 {
        let ui = ok(&a.act("deck.keep", ""));
        if ui.to_string().contains("\"deck.next\"") {
            a.act("deck.next", "");
        }
    }
    a.act("deck.done", "");
    // The plan as a list sits behind "See all steps" (GP-Q52 A).
    a.act("plan.all", "");
    let ui = ok(&a.act("plan.make", ""));
    let items = panel_named(&ui, "path")["items"].as_array().unwrap().clone();
    let at = items.iter().position(|i| i["id"] == "when-first").unwrap();
    let mut titles: Vec<&str> = Vec::new();
    let mut count = 0;
    for i in &items[at + 1..] {
        if i["kind"] == "group" {
            break;
        }
        if i["kind"] == "pathway" && !titles.contains(&i["heading"].as_str().unwrap()) {
            titles.push(i["heading"].as_str().unwrap());
        }
        if i["kind"] == "step" {
            count += 1;
        }
    }
    assert!(titles.len() > 3, "{titles:?}");
    let want = s["path.first_from"]
        .as_str()
        .unwrap()
        .replace("{count}", &count.to_string())
        .replace("{pathways}", &titles.len().to_string());
    assert_eq!(items[at]["text"], want.as_str());
}

#[test]
fn a_question_leaves_the_plan_alone_until_add_this_to_my_plan() {
    // GP-Q46 A: an answer never changes the plan; only its button does.
    let mut a = app();
    mockup_user(&mut a);
    a.act("deck.keep", "");
    let before = ok(&a.act("screen.show", "path"))["panels"][0].clone();
    let ui = ok(&a.act("chat.ask", "what is an index fund"));
    assert_eq!(ui["panels"][0], before, "the question changed the plan");
    let last = |ui: &Value| -> Value {
        panel_named(ui, "chat")["items"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .clone()
    };
    let reply = last(&ui);
    let add: Vec<&Value> = reply["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["name"] == "chat.add")
        .collect();
    assert_eq!(add.len(), 1);
    assert_eq!(add[0]["value"], "index-funds");
    assert_eq!(add[0]["label"], "Add this to my plan");
    assert!(!reply["note"].as_str().unwrap().contains("Your plan now starts"));
    let ui = ok(&a.act("chat.add", "index-funds"));
    let lines: Vec<&str> = ui["panels"][0]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l.as_str().unwrap())
        .collect();
    assert!(
        lines.contains(&"Your plan now starts with the steps that explain Index funds."),
        "{lines:?}"
    );
    let reply = last(&ui);
    assert!(reply["note"]
        .as_str()
        .unwrap()
        .starts_with("Your plan now starts with Index funds."));
    assert!(!reply["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["name"] == "chat.add"));
}

/// A probe, not a pass mark: for each blind and off-topic question, whether a
/// topic matched and the best passage's word and closeness scores (R4.47).
/// Run with `cargo test --test app probe_floor -- --nocapture`.
#[test]
fn probe_floor() {
    use tool_core::chat::{self, Found};
    let s = session();
    let d = &s.data;
    let off: Value = serde_json::from_str(&read("data/offtopic.json")).unwrap();
    let offq: Vec<String> = off["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q.as_str().unwrap().to_string())
        .collect();
    let sets = [
        (
            "blind",
            d.blind.requests.iter().map(|r| r.q.clone()).collect::<Vec<_>>(),
        ),
        ("off", offq),
    ];
    for (name, qs) in sets {
        for q in qs {
            let f = chat::ask(
                &q,
                &d.topics.topics,
                &d.library.sources,
                &d.passages,
                &d.index,
                &d.words,
                &d.vectors,
            );
            let (kind, top) = match &f {
                Found::Topic {
                    hits, words, cosine, ..
                } => (format!("topic w{words} c{cosine}"), hits.first().cloned()),
                _ => ("nothing".to_string(), None),
            };
            let (w, c) = top.map(|h| (h.words, h.cosine)).unwrap_or((0, 0));
            eprintln!("PROBE\t{name}\t{kind}\t{w}\t{c}\t{q}");
        }
    }
}

/// A probe, not a pass mark: each blind question's first quoted passage
/// (R4.48). Run with `cargo test --test app probe_first_passage -- --nocapture`.
#[test]
fn probe_first_passage() {
    let s = session();
    let d = &s.data;
    for r in &d.blind.requests {
        let mut a = session();
        a.act("chat.ask", &r.q).unwrap();
        let m = a.state.chat.last().unwrap();
        let text = m
            .hit
            .as_ref()
            .map(|h| {
                let p = &d.passages[h.passage];
                let src = &d.library.sources[p.source];
                format!("{}: {}", src.id, &d.texts.texts[&src.id][p.start..p.end])
            })
            .unwrap_or_default();
        eprintln!(
            "FIRST\t{}\t{}",
            r.q,
            text.replace('\n', " / ").chars().take(150).collect::<String>()
        );
    }
}

/// A reader-visible string's first internal note: a notebook row (R1.9), a
/// question id (GP-Q13), the person's first name, or a file name.
fn internal_note(s: &str) -> Option<String> {
    for w in s.split(|c: char| c.is_whitespace() || "()[]{},;:\"“”‘’'".contains(c)) {
        let w = w.trim_end_matches('.');
        let b = w.as_bytes();
        let row = b.len() >= 4
            && b[0] == b'R'
            && b[1].is_ascii_digit()
            && b[2] == b'.'
            && b[3].is_ascii_digit()
            && b[3..].iter().all(|c| c.is_ascii_digit());
        let file = !w.contains("://")
            && [".json", ".md", ".rs", ".py", ".txt", ".js"]
                .iter()
                .any(|e| w.len() > e.len() && w.ends_with(e));
        if row || w.starts_with("GP-Q") || w == "Sam" || file {
            return Some(w.to_string());
        }
    }
    None
}

/// Every string a reader sees in a panel: links, ids and action values are
/// not read.
fn reader_strings(v: &Value, key: &str, out: &mut Vec<String>) {
    match v {
        Value::String(s)
            if ![
                "id", "name", "value", "kind", "icon", "clip", "url", "href", "key", "src",
            ]
            .contains(&key) =>
        {
            out.push(s.clone())
        }
        Value::Array(a) => a.iter().for_each(|x| reader_strings(x, key, out)),
        Value::Object(o) => o.iter().for_each(|(k, x)| reader_strings(x, k, out)),
        _ => {}
    }
}

#[test]
fn no_internal_note_reaches_the_page() {
    // P30 (fix 8, R4.50): no notebook row, question id, first name or file
    // name in any panel of any screen.
    assert_eq!(internal_note("Sam confirms (R2.4)."), Some("Sam".into()));
    assert_eq!(internal_note("see R1.9"), Some("R1.9".into()));
    assert_eq!(
        internal_note("data/strings.json: Swipe"),
        Some("data/strings.json".into())
    );
    assert_eq!(internal_note("Read 2026-12-11. License Not stated."), None);
    let mut a = app();
    let mut screens: Vec<(String, Value)> = vec![("intake".into(), ok(&a.act("screen.show", "intake")))];
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "investing"),
        ("intake.goals", "job"),
        ("intake.goals", "money"),
        ("intake.goals", "business"),
        ("intake.goals", "scholarship"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        ok(&a.act(n, v));
    }
    screens.push(("deck".into(), ok(&a.act("intake.done", ""))));
    for i in 0..40 {
        let ui: Value = serde_json::from_str(&a.act("deck.keep", "")).unwrap();
        if ui.get("error").is_some() {
            break;
        }
        screens.push((format!("deck {i}"), ui["ok"].clone()));
    }
    screens.push(("plan".into(), ok(&a.act("plan.make", ""))));
    screens.push(("plan list".into(), ok(&a.act("plan.all", ""))));
    screens.push(("chat".into(), ok(&a.act("chat.ask", "how do I open a roth ira"))));
    for s in ["sources", "about", "criteria"] {
        screens.push((s.into(), ok(&a.act("screen.show", s))));
    }
    let lib: Value = serde_json::from_str(&read("data/library.json")).unwrap();
    for s in lib["sources"].as_array().unwrap() {
        let id = s["id"].as_str().unwrap();
        screens.push((format!("source {id}"), ok(&a.act("source.open", id))));
    }
    // GP-Q3 A credits the builder by name on About (GP-Q37 keeps it): the one
    // line a name may stand in.
    let about: Value = serde_json::from_str(&read("data/about.json")).unwrap();
    let credit = about
        .to_string()
        .split('"')
        .find(|x| x.contains(" built it with Builder and Claude"))
        .unwrap()
        .to_string();
    let mut found = Vec::new();
    for (name, ui) in &screens {
        let mut strings = Vec::new();
        reader_strings(&ui["panels"], "", &mut strings);
        assert!(!strings.is_empty(), "{name} has no words");
        for s in strings.into_iter().filter(|s| *s != credit) {
            if let Some(w) = internal_note(&s) {
                found.push(format!("{name}: {w} in {s:?}"));
            }
        }
    }
    found.sort();
    found.dedup();
    assert!(
        found.is_empty(),
        "{} internal notes, the first: {:#?}",
        found.len(),
        &found[..found.len().min(8)]
    );
}

/// Lower case words of a text, with curly quotes made straight and split at
/// hyphens too: the PDF breaks "well-reasoned" across lines with a criterion's
/// name between the halves.
fn rubric_words(t: &str) -> Vec<String> {
    t.replace('’', "'")
        .split(|c: char| c.is_whitespace() || c == '-')
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '/')
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

#[test]
fn the_criteria_are_the_2027_standard_tracks_word_for_word() {
    // P34, GP-Q48 A: eight rows, each the guidebook's description in its own
    // words and order within the lines it cites, each worth the points
    // printed on those lines, 100 in all (lines 813-847, by hand: 10 + 20 +
    // 15 + 10 + 15 + 10 + 10 + 10).
    let text = read("tests/fixtures/guidebook-2027-scoring.txt");
    let line = |n: u32| -> String {
        text.lines()
            .find_map(|l| {
                l.strip_prefix(&format!("{n}| "))
                    .or(if l == format!("{n}|") { Some("") } else { None })
            })
            .unwrap_or_else(|| panic!("line {n} isn't in the fixture"))
            .to_string()
    };
    // The fixture is the guidebook's own text, where the guidebook is on disk.
    let guide = root().join("../criteria-2027/guidebook-2027.txt");
    if let Ok(g) = std::fs::read_to_string(&guide) {
        let g: Vec<&str> = g.split('\n').collect();
        for n in 805..=848u32 {
            assert_eq!(line(n), g[n as usize - 1], "line {n}");
        }
    }
    let c: Value = serde_json::from_str(&read("data/criteria.json")).unwrap();
    assert_eq!(c["track"], "2027 Standard Track");
    let rows = c["criteria"].as_array().unwrap();
    let points: Vec<u64> = rows.iter().map(|r| r["points"].as_u64().unwrap()).collect();
    assert_eq!(points, [10, 20, 15, 10, 15, 10, 10, 10]);
    assert_eq!(points.iter().sum::<u64>(), 100);
    assert!(rows.iter().any(|r| r["name"] == "Safety"));
    for r in rows {
        let name = r["name"].as_str().unwrap();
        let (a, b) = (
            r["lines"][0].as_u64().unwrap() as u32,
            r["lines"][1].as_u64().unwrap() as u32,
        );
        assert!(
            (813..=847).contains(&a) && a <= b && b <= 847,
            "{name}: lines {a}-{b}"
        );
        let span: Vec<String> = (a..=b).map(line).collect();
        let have = rubric_words(&span.join("\n"));
        // The name is the guidebook's too, its words in order (the tie-break
        // marks 1 and 2 stuck to "Solution2" and "Creativity1" aside).
        let named: Vec<String> = have
            .iter()
            .map(|w| w.trim_end_matches(|c: char| c.is_ascii_digit()).to_string())
            .collect();
        let mut at = 0;
        for w in rubric_words(name) {
            let k = named[at..]
                .iter()
                .position(|h| *h == w)
                .unwrap_or_else(|| panic!("{name}: the name's {w:?} isn't in lines {a}-{b} in order"));
            at += k + 1;
        }
        let mut at = 0;
        for w in rubric_words(r["rubric"].as_str().unwrap()) {
            let k = have[at..]
                .iter()
                .position(|h| *h == w)
                .unwrap_or_else(|| panic!("{name}: {w:?} isn't in lines {a}-{b} in order"));
            at += k + 1;
        }
        let printed = span
            .iter()
            .filter_map(|l| l.split_whitespace().last().and_then(|w| w.parse::<u64>().ok()))
            .collect::<Vec<_>>();
        assert_eq!(
            printed,
            [r["points"].as_u64().unwrap()],
            "{name}: the points on its lines"
        );
    }
}

#[test]
fn no_criterion_says_what_is_still_needed() {
    // T57 (R4.99): the team reviewed every line, so the Criteria tab shows
    // each row's rubric and evidence and no "Still needed" line.
    let mut a = app();
    let ui = ok(&a.act("screen.show", "criteria"));
    let items = panel_named(&ui, "criteria")["items"].as_array().unwrap().clone();
    assert_eq!(items.len(), 8);
    for it in &items {
        let note = it.get("note").and_then(|n| n.as_str()).unwrap_or("");
        assert!(note.is_empty(), "{} says {note:?}", it["id"]);
    }
}

#[test]
fn about_tells_the_whole_measurement() {
    // P33 (fix 11): About gives topic first, top three and the passage figure
    // for each retrieval, what each means, the floor's counts and the two
    // fixed replies; its numbers are the core's and MEASUREMENTS.md's.
    let s = session();
    let sc = api::blind_scores(&s.data);
    // By hand: 88 blind questions, 28 off-topic ones (24 + the judges' 4).
    assert_eq!((sc.count, sc.off), (88, 28));
    let mut a = app();
    let ui = ok(&a.act("screen.show", "about"));
    let lines = panel_named(&ui, "about-scores")["lines"].clone();
    let text = lines.to_string();
    let st = strings();
    for k in ["about.scores_means", "about.fixed"] {
        assert!(text.contains(st[k].as_str().unwrap()), "About lacks {k}");
    }
    assert!(
        text.contains(&format!(
            "Of {} questions the library has no answer for, {} got no quote. Of the {} questions written blind, {} got one.",
            sc.off, sc.declined, sc.count, sc.quoted
        )),
        "{text}"
    );
    let both = sc.rows.last().unwrap();
    let line = format!(
        "About shows (P33): both together {} first, {} in the top three, a passage from the topic's sources {} of {}; {} of {} off-topic questions get no quote; {} of {} blind questions get one.",
        both.1, both.2, both.3, sc.count, sc.declined, sc.off, sc.quoted, sc.count
    );
    assert!(
        read("MEASUREMENTS.md").contains(&line),
        "MEASUREMENTS.md lacks: {line}"
    );
}

#[test]
fn a_finished_plan_asks_if_you_still_need_help() {
    // P47, T52, GP-Q63 A. A 16-year-old in Ohio, new to it all, who picks
    // getting out of debt keeps only that card: a plan of its seven steps.
    let mut s = session();
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "100"),
        ("intake.zip", "43215"),
        ("intake.goals", "money"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
        ("intake.pref", "money-debt"),
        ("intake.done", ""),
        // Education comes first with its two money cards (edu-cost and
        // edu-learn); then the money deck, debt first for the pick.
        ("deck.skip", ""),
        ("deck.skip", ""),
        ("deck.keep", ""),
        ("deck.done", ""),
        ("plan.make", ""),
    ] {
        s.act(n, v).unwrap();
    }
    let kept: Vec<&str> = s
        .state
        .kept
        .iter()
        .map(|&k| s.data.pathways.pathways[k].id.as_str())
        .collect();
    assert_eq!(kept, ["mon-debt"]);
    let ids = |s: &Session, d: &Deck| -> Vec<String> {
        d.pathways
            .iter()
            .map(|&k| s.data.pathways.pathways[k].id.clone())
            .collect()
    };
    let has = |ui: &Ui, id: &str| ui.panels.iter().any(|p| p.id == id);
    // Six steps marked done: no confetti, no question.
    for _ in 0..6 {
        let ui = s.act("plan.done_next", "").unwrap();
        assert!(ui.confetti.is_empty() && !has(&ui, "finish"));
    }
    // The seventh finishes it: confetti once, and the question comes first.
    let ui = s.act("plan.done_next", "").unwrap();
    assert!(!ui.confetti.is_empty(), "no confetti on the last step");
    assert_eq!(ui.panels[0].id, "finish");
    assert_eq!(ui.panels[0].heading, "You finished your plan.");
    assert_eq!(ui.panels[0].text, "Still need help?");
    let names: Vec<&str> = ui.panels[0].actions.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["plan.again", "plan.finish_close"]);
    // T55: the finish scene over the box, the two friends beside the question.
    assert_eq!(
        ui.panels[0].picture.as_ref().map(|p| p.id.as_str()),
        Some("plan-finish")
    );
    assert_eq!(
        ui.panels[0].aside.as_ref().map(|p| p.id.as_str()),
        Some("plan-help")
    );
    // Pressing Done again on a finished plan throws no more confetti.
    assert!(s.act("plan.done_next", "").unwrap().confetti.is_empty());
    // No puts the question away; the plan stays finished.
    let ui = s.act("plan.finish_close", "").unwrap();
    assert!(!has(&ui, "finish"));
    // Unmark a step and mark it again: finished again, confetti again.
    let last = s.state.done.last().unwrap().clone();
    s.act("plan.done", &last).unwrap();
    let ui = s.act("plan.done", &last).unwrap();
    assert!(!ui.confetti.is_empty() && has(&ui, "finish"));
    // Yes deals every pathway that fits for any goal, less the one kept.
    // By hand: investing comes first when it's a goal, and every goal is;
    // inv-not-yet is for within a year; matches for someone new come first.
    let ui = s.act("plan.again", "").unwrap();
    assert_eq!(ui.screen, "deck");
    assert_eq!(s.state.decks[0].id, "investing");
    assert_eq!(
        ids(&s, &s.state.decks[0]),
        [
            "inv-learn",
            "inv-start",
            "inv-risk",
            "inv-goals",
            "inv-roth",
            "inv-spread"
        ]
    );
    let money = s.state.decks.iter().find(|d| d.id == "money").unwrap();
    assert_eq!(
        ids(&s, money),
        [
            "mon-budget",
            "mon-bank",
            "mon-emergency",
            "mon-account",
            "mon-car",
            "mon-credit"
        ],
        "the debt card is kept already, so it isn't dealt again"
    );
    // The card says why it's here instead of naming goals you didn't tick.
    assert_eq!(ui.panels[0].lines[0], "A pathway you haven't kept yet");
    // What's kept joins the plan, and what was done stays done.
    s.act("deck.keep", "").unwrap();
    s.act("deck.done", "").unwrap();
    let ui = s.act("plan.make", "").unwrap();
    assert_eq!(s.state.kept.len(), 2);
    assert_eq!(s.state.done.len(), 7);
    assert!(!has(&ui, "finish"));
    let path = ui.panels.iter().find(|p| p.id == "path").unwrap();
    assert!(path.lines[0].contains("2 pathways"), "{}", path.lines[0]);
    // With every pathway that fits kept, Yes isn't offered.
    s.state.kept = (0..s.data.pathways.pathways.len()).collect();
    s.state.finished = true;
    s.state.screen = "path".into();
    let ui = s.act("screen.show", "path").unwrap();
    let names: Vec<&str> = ui.panels[0].actions.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["plan.finish_close"]);
    assert_eq!(
        ui.panels[0].lines[0],
        "You've seen every pathway that fits your answers."
    );
    assert!(s.act("plan.again", "").is_err());
}

/// A student for the optional questions (P44): 16, $500, Raleigh, a job and
/// a scholarship, in one to five years, new to it, with these picks.
fn more_session(picks: &[&str]) -> Session {
    let mut s = session();
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "job"),
        ("intake.goals", "scholarship"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
    ] {
        s.act(n, v).unwrap();
    }
    for p in picks {
        s.act("intake.more", p).unwrap();
    }
    s.act("intake.done", "").unwrap();
    s
}

fn deck_ids(s: &Session, id: &str) -> Vec<String> {
    let p = &s.data.pathways.pathways;
    s.state
        .decks
        .iter()
        .find(|d| d.id == id)
        .map(|d| d.pathways.iter().map(|&k| p[k].id.clone()).collect())
        .unwrap_or_default()
}

#[test]
fn an_optional_answer_moves_its_cards_forward() {
    // P44 (T49, GP-Q61 A). Worked by hand from pathways.json: the jobs deck
    // for this student holds six pathways, each a match for someone new, so
    // with no optional answer they come in the data's order.
    let none = more_session(&[]);
    assert_eq!(
        deck_ids(&none, "jobs"),
        [
            "job-rules",
            "job-pay",
            "job-apprentice",
            "job-first-gig",
            "job-resume",
            "job-fields"
        ]
    );
    // Helping people names only the job fields, so they come first.
    let help = more_session(&["interest-help"]);
    assert_eq!(
        deck_ids(&help, "jobs"),
        [
            "job-fields",
            "job-rules",
            "job-pay",
            "job-apprentice",
            "job-first-gig",
            "job-resume"
        ]
    );
    // Hands-on work names the apprenticeship and the job fields, once each:
    // a tie, so the data's order.
    let hands = more_session(&["interest-hands"]);
    assert_eq!(
        deck_ids(&hands, "jobs"),
        [
            "job-apprentice",
            "job-fields",
            "job-rules",
            "job-pay",
            "job-first-gig",
            "job-resume"
        ]
    );
    // A trade as the plan names the apprenticeship a second time, so it
    // leads alone.
    let trade = more_session(&["interest-hands", "after-trade"]);
    assert_eq!(deck_ids(&trade, "jobs")[..2], ["job-apprentice", "job-fields"]);
    // Hands-on work and working as the plan: the job fields name both, so
    // they lead, though they're last in the data; then the three that name
    // one (pay, the apprenticeship, the resume) in the data's order.
    let work = more_session(&["interest-hands", "after-work"]);
    assert_eq!(
        deck_ids(&work, "jobs"),
        [
            "job-fields",
            "job-pay",
            "job-apprentice",
            "job-resume",
            "job-rules",
            "job-first-gig"
        ]
    );
    // Twelfth grade puts the FAFSA and paying for college ahead of the
    // kinds of school; with no answer the education deck is in the data's
    // order (edu-529 is North Carolina's; edu-scholar is for some or lots
    // of experience, so it's last).
    assert_eq!(
        deck_ids(&none, "education"),
        [
            "edu-fafsa",
            "edu-cost",
            "edu-529",
            "edu-learn",
            "edu-aid",
            "edu-kinds",
            "edu-scholar"
        ]
    );
    let twelfth = more_session(&["grade-12"]);
    assert_eq!(
        deck_ids(&twelfth, "education"),
        [
            "edu-fafsa",
            "edu-aid",
            "edu-scholar",
            "edu-cost",
            "edu-529",
            "edu-learn",
            "edu-kinds"
        ]
    );
    // The answers change the order, never the cards.
    for s in [&help, &hands, &trade, &twelfth] {
        for d in ["jobs", "education"] {
            let mut a = deck_ids(s, d);
            let mut b = deck_ids(&none, d);
            a.sort();
            b.sort();
            assert_eq!(a, b);
        }
    }
}

#[test]
fn a_one_pick_question_keeps_one_and_what_you_like_keeps_many() {
    let mut s = session();
    s.act("intake.more", "grade-9").unwrap();
    s.act("intake.more", "grade-12").unwrap();
    assert_eq!(
        s.state.typed.more,
        ["grade-12"],
        "a second grade replaces the first"
    );
    s.act("intake.more", "grade-12").unwrap();
    assert!(s.state.typed.more.is_empty(), "picking it again clears it");
    s.act("intake.more", "interest-hands").unwrap();
    s.act("intake.more", "interest-help").unwrap();
    assert_eq!(s.state.typed.more, ["interest-hands", "interest-help"]);
    s.act("intake.more", "interest-hands").unwrap();
    assert_eq!(s.state.typed.more, ["interest-help"]);
    assert!(s.act("intake.more", "grade-13").is_err());
}

#[test]
fn the_job_fields_follow_the_interests_picked() {
    // P43 (T47, GP-Q60 A): the job fields shown are the ones you said you
    // like; skip the question and you see all six, with the Interest
    // Profiler to help you choose.
    let steps = |s: &Session| -> Vec<String> {
        let p = s
            .data
            .pathways
            .pathways
            .iter()
            .find(|p| p.id == "job-fields")
            .unwrap();
        pathways::steps_for(p, s.state.answers.as_ref().unwrap())
            .into_iter()
            .map(|st| st.id.clone())
            .collect()
    };
    assert_eq!(
        steps(&more_session(&[])),
        [
            "job-interests-why",
            "job-interests-profiler",
            "job-fields-hands",
            "job-fields-ideas",
            "job-fields-create",
            "job-fields-help",
            "job-fields-lead",
            "job-fields-detail"
        ]
    );
    assert_eq!(
        steps(&more_session(&["interest-help", "interest-create"])),
        ["job-interests-why", "job-fields-create", "job-fields-help"]
    );
    // Another question answered doesn't hide the fields.
    assert_eq!(steps(&more_session(&["grade-10"])).len(), 8);
}

#[test]
fn each_optional_pick_names_a_pathway_and_each_only_a_real_question() {
    let intake: Value = serde_json::from_str(&read("data/intake.json")).unwrap();
    let p: Pathways = serde_json::from_str(&read("data/pathways.json")).unwrap();
    let groups = intake["more"].as_array().unwrap();
    let choices = |g: &Value| -> Vec<String> {
        g["choices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_string())
            .collect()
    };
    let all: Vec<String> = groups.iter().flat_map(choices).collect();
    for c in &all {
        // "Not in high school" changes nothing on purpose.
        if c == "grade-none" {
            continue;
        }
        assert!(
            p.pathways.iter().any(|x| x.more.contains(c)),
            "{c} names no pathway"
        );
    }
    for x in &p.pathways {
        for m in &x.more {
            assert!(all.contains(m), "{}: no optional pick {m}", x.id);
        }
        for st in &x.steps {
            if let Some(o) = &st.only {
                let g = groups
                    .iter()
                    .find(|g| g["id"] == o.question.as_str())
                    .unwrap_or_else(|| panic!("{}: no optional question {}", st.id, o.question));
                for pk in &o.picks {
                    assert!(
                        choices(g).contains(pk),
                        "{}: {pk} isn't a pick of {}",
                        st.id,
                        o.question
                    );
                }
            }
        }
    }
}

#[test]
fn the_questions_count_what_is_answered_and_carry_icons() {
    // P46 (T51): the mockup's bar over the questions. Six questions; the
    // optional ones and the seventh don't count. Worked by hand: 2 of 6 is
    // 33 percent, rounded.
    let mut a = app();
    let progress = |ui: &Value| ui["panels"][0]["progress"].clone();
    let ui = ok(&a.ui());
    assert_eq!(progress(&ui)["text"], "0 of 6 answered");
    assert_eq!(progress(&ui)["filled"], 0);
    ok(&a.act("intake.age", "16"));
    let ui = ok(&a.act("intake.goals", "job"));
    assert_eq!(progress(&ui)["text"], "2 of 6 answered");
    assert_eq!(progress(&ui)["filled"], 33);
    ok(&a.act("intake.pref", "job-resume"));
    let ui = ok(&a.act("intake.more", "grade-10"));
    assert_eq!(
        progress(&ui)["text"],
        "2 of 6 answered",
        "optional picks aren't counted"
    );
    for (n, v) in [
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.time_frame", "few"),
    ] {
        ok(&a.act(n, v));
    }
    let ui = ok(&a.act("intake.experience", "new"));
    assert_eq!(progress(&ui)["text"], "6 of 6 answered");
    assert_eq!(progress(&ui)["filled"], 100);
    // Each of the six has its icon; the optional ones don't.
    let fields = ui["panels"][0]["fields"].as_array().unwrap();
    let has_icon = |id: &str| {
        fields
            .iter()
            .find(|f| f["id"] == id)
            .is_some_and(|f| f["icon"].as_array().is_some_and(|i| !i.is_empty()))
    };
    for id in ["age", "money", "zip", "goals", "time_frame", "experience"] {
        assert!(has_icon(id), "{id} has no icon");
    }
    assert!(!has_icon("more-grade"));
}

/// The id of a picture, or "" for none.
fn pic(p: &Option<Picture>) -> &str {
    p.as_ref().map(|p| p.id.as_str()).unwrap_or("")
}

/// T55: each of Astra's pictures in the place the kit drew it for
/// (data/art-kit.json's "where"), worked out by hand from that list.
#[test]
fn each_picture_sits_where_the_kit_drew_it_for() {
    let mut s = session();
    let ui = s.act("intake.age", "16").unwrap();
    assert_eq!(pic(&ui.panels[0].picture), "welcome-signpost");
    assert_eq!(pic(&ui.panels[0].foot_picture), "questions-foot");
    // The Ohio debt user of the finish test: education's two cards, then the
    // money deck.
    for (n, v) in [
        ("intake.money", "100"),
        ("intake.zip", "43215"),
        ("intake.goals", "money"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
        ("intake.pref", "money-debt"),
    ] {
        s.act(n, v).unwrap();
    }
    let card = |ui: &Ui| ui.panels.iter().find(|p| p.id == "card").unwrap().clone();
    // A deck's cover is over its first card only.
    let ui = s.act("intake.done", "").unwrap();
    assert_eq!(pic(&card(&ui).picture), "deck-education");
    let ui = s.act("deck.skip", "").unwrap();
    assert_eq!(pic(&card(&ui).picture), "");
    let ui = s.act("deck.skip", "").unwrap();
    assert_eq!(pic(&card(&ui).picture), "deck-money");
    assert!(card(&ui).items.iter().all(|i| i.diagram.is_none()));
    s.act("deck.keep", "").unwrap();
    // Ready to make your plan? has the deck set aside beside it.
    let ui = s.act("deck.done", "").unwrap();
    assert_eq!(pic(&card(&ui).aside), "deck-empty");
    assert_eq!(pic(&card(&ui).picture), "");
    s.act("plan.make", "").unwrap();
    let ui = s.act("plan.all", "").unwrap();
    let path = ui.panels.iter().find(|p| p.id == "path").unwrap();
    let mut seen = 0;
    for g in path.items.iter().filter(|i| i.kind == "group") {
        let want = match g.heading.as_str() {
            "Start here" => "plan-start",
            "Up next" => "plan-next",
            _ => "",
        };
        assert_eq!(pic(&g.picture), want, "the group {}", g.heading);
        seen += 1;
    }
    assert!(seen >= 2, "only {seen} groups in the plan");
    // Only groups have one.
    assert!(path
        .items
        .iter()
        .filter(|i| i.kind != "group")
        .all(|i| i.picture.is_none()));
}

/// T55: a step's diagram shows with its full text, when More is open, and
/// its captions are the ones Astra wrote from the step's words.
#[test]
fn a_steps_diagram_opens_with_its_more() {
    let mut s = session();
    for (n, v) in [
        ("intake.age", "16"),
        ("intake.money", "500"),
        ("intake.zip", "27601"),
        ("intake.goals", "scholarship"),
        ("intake.goals", "investing"),
        ("intake.time_frame", "few"),
        ("intake.experience", "new"),
        ("intake.done", ""),
    ] {
        s.act(n, v).unwrap();
    }
    for _ in 0..80 {
        if s.state.decks.get(s.state.deck_at).is_none() {
            break;
        }
        let ui = s.act("deck.keep", "").unwrap();
        let c = ui.panels.iter().find(|p| p.id == "card").unwrap();
        assert!(c.items.iter().all(|i| i.diagram.is_none()), "a diagram on a card");
    }
    s.act("plan.make", "").unwrap();
    let step = |ui: &Ui, id: &str| -> Item {
        ui.panels
            .iter()
            .flat_map(|p| p.items.iter())
            .find(|i| i.id == id)
            .unwrap_or_else(|| panic!("no step {id}"))
            .clone()
    };
    let ui = s.act("plan.all", "").unwrap();
    assert!(
        step(&ui, "edu-529-what").diagram.is_none(),
        "a diagram on a closed step"
    );
    let ui = s.act("step.more", "edu-529-what").unwrap();
    let g = step(&ui, "edu-529-what")
        .diagram
        .expect("no diagram on the open 529 step");
    let frames: Vec<(&str, &str)> = g
        .panels
        .iter()
        .map(|f| (f.file.as_str(), f.caption.as_str()))
        .collect();
    assert_eq!(
        frames,
        [
            ("art/dia-529-1.svg", "An account for school savings"),
            ("art/dia-529-2.svg", "Used for qualified education costs"),
        ]
    );
    assert_eq!((g.w, g.h), (160, 160));
    // A step with no diagram has none open.
    let other = ui
        .panels
        .iter()
        .flat_map(|p| p.items.iter())
        .find(|i| i.kind == "step" && i.more.is_empty())
        .unwrap()
        .id
        .clone();
    let ui = s.act("step.more", &other).unwrap();
    let open = step(&ui, &other);
    assert!(!open.more.is_empty());
    let has_one = [
        "job-apprentice-what",
        "edu-cc-transfer-nc",
        "job-nc-cert",
        "bus-edge",
        "inv-goals-stick",
        "edu-529-what",
    ];
    assert_eq!(
        open.diagram.is_some(),
        has_one.contains(&other.as_str()),
        "{other}"
    );
}

/// T55: pictures.json is refused when a picture has no place, a diagram's
/// step doesn't exist, or a step has two diagrams.
#[test]
fn pictures_with_no_place_or_no_step_are_refused() {
    let with = |change: &dyn Fn(&mut Value)| -> Option<String> {
        let mut b: Value = serde_json::from_str(&bundle()).unwrap();
        let mut p: Value = serde_json::from_str(b["pictures"].as_str().unwrap()).unwrap();
        change(&mut p);
        b["pictures"] = Value::String(p.to_string());
        Data::load(&b.to_string(), &read("GLOSSARY.md")).err()
    };
    assert_eq!(with(&|_| {}), None);
    let stray = with(&|p| {
        p["pictures"][0]["id"] = "stray-picture".into();
    });
    assert_eq!(
        stray.as_deref(),
        Some("Picture \"stray-picture\" has no place on the page.")
    );
    let no_step = with(&|p| {
        p["diagrams"][0]["step"] = "no-such-step".into();
    });
    assert!(no_step.unwrap().contains("which doesn't exist"));
    let twice = with(&|p| {
        let first = p["diagrams"][0].clone();
        p["diagrams"].as_array_mut().unwrap().push(first);
    });
    assert!(twice.unwrap().contains("has two diagrams"));
}
