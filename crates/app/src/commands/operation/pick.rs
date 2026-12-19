//! The hole pick's own undo step (#7642): the new hole list and, when the
//! pick followed the part it is on, the source move that came with it.
//! Two commands in one `History` group, the source first - its own door
//! refuses a name that is no part, and the list edit then reads the
//! operation the move left - so one `Ctrl+Z` puts both back.
//!
//! Provenance: our own command layer over this repo's `EditOperation*`
//! commands; no vendor material.

use flecs_ecs::prelude::World;

use crate::commands::{CommandError, History};
use crate::operation::{OpParams, SrcRef};

use super::edit::EditOperationParams;
use super::edit_links::EditOperationLinks;

/// Store one landed hole pick as ONE undo step: the Source first, then
/// the list. A refusal rolls the group back, so the caller sees no change
/// and both stacks stay as they were (#6879).
pub fn commit_hole_pick(
    world: &World,
    history: &mut History,
    name: &str,
    params: &OpParams,
    src: Option<&SrcRef>,
) -> Result<(), CommandError> {
    history.begin_group(format!("Pick hole: {name}"));
    let step = |history: &mut History| -> Result<(), CommandError> {
        if let Some(src) = src {
            let links = EditOperationLinks::new(world, name, None, Some(src.clone()))?;
            history.execute(world, links);
        }
        let edit = EditOperationParams::new(world, name, params.clone())?;
        history.execute(world, edit);
        Ok(())
    };
    match step(history) {
        Ok(()) => {
            history.commit_group();
            Ok(())
        }
        Err(why) => {
            history.rollback_group(world);
            Err(why)
        }
    }
}
