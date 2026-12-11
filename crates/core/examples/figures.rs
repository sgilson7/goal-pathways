//! Writes what each explainer clip draws, as JSON on standard output, for
//! `tools/manim/clips.py`: the numbers come from the core (`explain.rs`), not
//! from the scene generator. Not part of the core library, so it may read a
//! file.
//!
//!     cargo run -q -p tool_core --example figures

use std::fs;
use std::path::Path;

use tool_core::data::Clips;
use tool_core::explain;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let text = fs::read_to_string(root.join("data/clips.json")).expect("data/clips.json");
    let clips: Clips = serde_json::from_str(&text).expect("clips.json parses");
    let drawings: Vec<explain::Drawing> = clips
        .clips
        .iter()
        .filter(|c| c.figure.is_some() || !c.labels.is_empty())
        .map(explain::draw)
        .collect();
    let out = serde_json::to_string_pretty(&drawings).expect("drawings serialize");
    println!("{out}");
}
