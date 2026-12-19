//! #7642: the source a hole pick follows. A new Drill, Bore or Thread
//! reads the stock (#3544), so the obvious first click - a hole on the
//! part - is refused. An operation that still reads the stock and holds
//! no hole yet takes the part the pick is on instead; every other pick
//! keeps the refusal, because a silent re-read of an operation that
//! already cuts the stock is worse than a named refusal.
//!
//! Provenance: our own pick rule over this crate's model kinds and its
//! mesh hole recogniser; no vendor material.

use flecs_ecs::prelude::World;

use crate::model;

use super::SrcRef;

/// The name of the part a pick is on, when that name can be a source: the
/// user's parts only - never the stock, a work offset or workholding.
/// `crate::commands`' source door refuses a fixture in the same words.
pub(super) fn source_part(world: &World, picked: &str) -> Option<String> {
    let e = model::find_by_name(world, picked)?;
    (model::is_model(world, &e) && !model::is_fixture(world, &e)).then(|| picked.to_owned())
}

/// The source a pick follows: the part it is on, while the operation
/// reads the stock and holds no hole yet. `None` keeps the pick's own
/// source, and so its refusal when the pick is on another model.
pub(super) fn follows_pick(world: &World, src: &SrcRef, picked: Option<&str>, holds_hole: bool) -> Option<SrcRef> {
    match (src, picked) {
        (SrcRef::Stock, Some(name)) if !holds_hole => source_part(world, name).map(SrcRef::Entity),
        _ => None,
    }
}

/// The parts a refusal names when the pick does not say which model it is
/// on, so a scripted pick reads the choice instead of a dead end.
pub(super) fn parts_named(world: &World) -> String {
    let names: Vec<String> = model::model_entities(world)
        .into_iter()
        .filter(|(_, e)| !model::is_fixture(world, e))
        .map(|(n, _)| n)
        .collect();
    match names.is_empty() {
        true => "this document has no part to follow".to_owned(),
        false => format!("one of: {}", names.join(", ")),
    }
}
