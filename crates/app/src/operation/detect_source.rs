//! #3544: Detect holes on an operation whose source is the stock. A new
//! Drill, Bore or Thread operation reads the stock unless a model is
//! picked, and the stock has no holes or bosses. A refusal that said
//! "the source model" pointed the user at the wrong thing, so it names
//! the stock and the models the user can pick instead.
//! #7641: the app names that fix with its own Source row; only the MCP
//! `detect_holes` tool names the `add_operation` key `source: "<model>"`.
//! Provenance: our own wording; no vendor material consulted.

use flecs_ecs::prelude::World;

use crate::model;
use crate::operation::SrcRef;

/// What Detect holes read, for its refusals: "the stock" or "the source
/// model".
pub(super) fn searched(src: &SrcRef) -> &'static str {
    if matches!(src, SrcRef::Stock) { "the stock" } else { "the source model" }
}

/// Who reads a stock-source refusal (#7641): the app names the operation
/// page's own Source row, the MCP `detect_holes` tool names the
/// `add_operation` key `source: "<model>"`. Same meaning, same fix; only the
/// control's name differs.
#[derive(Clone, Copy)]
pub(super) enum HintFor {
    /// The app's Detect holes button: the Source row at the top of the page.
    App,
    /// The MCP `detect_holes` tool: the `add_operation` key.
    Mcp,
}

/// The fix that a refusal on a stock source adds, or nothing for any other
/// source: `name` reads the stock, and each model of the document is a
/// source to pick - named by `reader`'s own control.
pub(super) fn stock_hint(world: &World, name: &str, src: &SrcRef, reader: HintFor) -> String {
    if !matches!(src, SrcRef::Stock) {
        return String::new();
    }
    let models: Vec<String> = model::model_entities(world).into_iter().map(|(n, _)| n).collect();
    let lead = format!(". '{name}' reads the stock, not a model: ");
    match (reader, models.is_empty()) {
        (HintFor::App, true) => format!("{lead}import a model, then set Source to it at the top of this operation"),
        (HintFor::App, false) => {
            format!("{lead}set Source to {} at the top of this operation", models.join(" or "))
        }
        (HintFor::Mcp, true) => format!("{lead}import a model and pick it as the source"),
        (HintFor::Mcp, false) => {
            let keys: Vec<String> = models.iter().map(|n| format!("source: \"{n}\"")).collect();
            format!("{lead}pick a model as the source ({})", keys.join(" or "))
        }
    }
}
