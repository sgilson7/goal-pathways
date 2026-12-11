//! tool_shim: forwards strings between the page and `tool_core::api`.
//!
//! Builder requirement: the shim decides nothing. Each function is one call
//! into the core. `crates/core/tests/boundary.rs` fails if a branch, a loop or
//! the `?` operator appears here; if a feature seems to need one, the rule
//! belongs in the core.
//!
//! The page holds an `App` handle instead of a state string (SECOND-ORDER.md
//! R3.2): the core parses the library and the embedding table once.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct App(tool_core::api::App);

#[wasm_bindgen]
impl App {
    #[wasm_bindgen(constructor)]
    pub fn new(bundle_json: &str, glossary_md: &str) -> App {
        App(tool_core::api::App::start(bundle_json, glossary_md))
    }

    pub fn ui(&mut self) -> String {
        self.0.ui()
    }

    pub fn act(&mut self, name: &str, value: &str) -> String {
        self.0.act(name, value)
    }
}
