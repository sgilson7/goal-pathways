//! Saves that survive a deploy. Part of the saves kit (`kits/saves/README.md`).
//!
//! The core owns the save: what is in it, its version, and how a save from
//! an older build becomes one this build can use. The page stores the text
//! the core gives it (`web/save/store.js`) and hands it back; it never looks
//! inside. A save this build cannot read is refused and kept, never
//! overwritten, so a bad deploy costs a reload and not a player's progress.
//!
//! Every change to what a save holds bumps `VERSION` and adds one step to
//! `migrate`. `tests/old_saves.rs` loads a save written by every deployed
//! build (`tests/saves/`), and the project writes one more before each
//! deploy. A field an old save holds either reaches `Save` or is listed in
//! `DROPPED` with the reason, because the loader refuses fields it does not
//! know.
//!
//! Goal Pathways' save (P10, GP-Q6 B): your path as step ids and the
//! source ids they cite, the topic it was rebuilt around, and the steps you
//! ticked off. Never the zip code, the age or the money: `Save` has no field
//! that could hold them, and `a_save_holds_ids_only` checks the text.
//! Copied from the saves kit; the kit's example save (wood and skills) and
//! its version-one migration are replaced by this one at version 1.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// The shape this build writes. Bump it, and add a step to `migrate`,
/// whenever a field is added, renamed, moved or removed.
pub const VERSION: u32 = 1;

/// Fields an old save holds that a migration removed or changed on purpose,
/// each with the version that did it and why. Every other field comes back
/// from loading with the value the old save held.
pub const DROPPED: &[(&str, u32, &str)] = &[];

/// Status keys. Each has a string in `data/` under the same key.
pub const UNREADABLE: &str = "save.unreadable";
pub const NEWER: &str = "save.newer";
pub const NO_STEP: &str = "save.no_step";

/// What a save holds. Unknown fields are refused, not dropped; a missing
/// field takes its default, which is why old_saves.rs checks that none is lost.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Save {
    pub version: u32,
    /// The steps of your path, in order.
    pub steps: Vec<String>,
    /// The library ids those steps cite.
    pub sources: Vec<String>,
    /// The topic the side chat rebuilt the path around, or empty.
    pub topic: String,
    /// Steps ticked off as done.
    pub done: Vec<String>,
}

/// What came back from the page's storage or a file the player chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loaded {
    /// Nothing was stored: start a new game.
    Fresh,
    /// A save this build can use, migrated to `VERSION`.
    Ready(Save),
    /// A save this build cannot use. `kept` is the text, unchanged, for the
    /// page to keep beside the new game and offer back as a file; `why` is a
    /// status key.
    Refused { why: &'static str, kept: String },
}

pub fn new_game() -> Save {
    Save {
        version: VERSION,
        ..Save::default()
    }
}

/// The text the page stores.
pub fn store(save: &Save) -> String {
    let mut s = save.clone();
    s.version = VERSION;
    serde_json::to_string(&s).expect("a Save always serialises")
}

/// One step from a save of version `from` to `from + 1`. Pure: it reads the
/// old fields and writes the new ones.
fn migrate(from: u32, v: Map<String, Value>) -> Option<Map<String, Value>> {
    // Version 1 is the first; a later version adds its step here.
    let _ = (from, v);
    None
}

pub fn load(text: &str) -> Loaded {
    if text.trim().is_empty() {
        return Loaded::Fresh;
    }
    let refuse = |why| Loaded::Refused {
        why,
        kept: text.to_string(),
    };
    let Ok(Value::Object(mut v)) = serde_json::from_str::<Value>(text) else {
        return refuse(UNREADABLE);
    };
    let Some(mut version) = v.get("version").and_then(Value::as_u64) else {
        return refuse(UNREADABLE);
    };
    if version > VERSION as u64 {
        return refuse(NEWER);
    }
    while version < VERSION as u64 {
        match migrate(version as u32, v) {
            Some(next) => v = next,
            None => return refuse(NO_STEP),
        }
        version += 1;
        v.insert("version".into(), json!(version));
    }
    match serde_json::from_value::<Save>(Value::Object(v)) {
        Ok(save) => Loaded::Ready(save),
        Err(_) => refuse(UNREADABLE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Save {
        Save {
            version: VERSION,
            steps: vec!["inv-what-index".into(), "mon-fdic".into()],
            sources: vec!["inv-index".into(), "mon-fdic".into()],
            topic: "index-funds".into(),
            done: vec!["mon-fdic".into()],
        }
    }

    #[test]
    fn a_save_reads_back_as_it_was_written() {
        assert_eq!(load(&store(&sample())), Loaded::Ready(sample()));
    }

    #[test]
    fn nothing_stored_is_a_new_game() {
        assert_eq!(load(""), Loaded::Fresh);
        assert_eq!(load("  \n"), Loaded::Fresh);
    }

    #[test]
    fn a_save_holds_ids_only() {
        // The whole text: the version and the four id fields, nothing else.
        assert_eq!(
            store(&sample()),
            r#"{"version":1,"steps":["inv-what-index","mon-fdic"],"sources":["inv-index","mon-fdic"],"topic":"index-funds","done":["mon-fdic"]}"#
        );
    }

    #[test]
    fn a_save_this_build_cannot_use_is_refused_and_kept_word_for_word() {
        for (text, why) in [
            ("{nope", UNREADABLE),
            ("[1,2]", UNREADABLE),
            (r#"{"steps":[]}"#, UNREADABLE),
            (r#"{"version":99,"steps":[]}"#, NEWER),
            (r#"{"version":0,"steps":[]}"#, NO_STEP),
            (r#"{"version":1,"steps":[],"zip":"27601"}"#, UNREADABLE),
        ] {
            assert_eq!(
                load(text),
                Loaded::Refused {
                    why,
                    kept: text.to_string()
                },
                "{text}"
            );
        }
    }

    #[test]
    fn a_new_game_stores_at_this_version() {
        assert!(store(&new_game()).contains(&format!("\"version\":{VERSION}")));
    }
}
