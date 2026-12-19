## #7642 - A hole pick on a part moves a stock-reading operation's Source

**What was decided.** A Drill, Bore or Thread operation that reads the stock
(`SrcRef::Stock`, the default of a new hole operation, #3544) and holds no
hole yet takes the part a pick is on as its Source: the pick lands, the
result names the new source, and the caller commits the source move and the
hole list as ONE undo step (`commands::commit_hole_pick`, one `History`
group: `EditOperationLinks` first, so its own source door judges the name,
then `EditOperationParams` built on the operation that move left). One
`Ctrl+Z` puts both back. Both front ends share it: the viewport pick
(`crates/ui/src/hole_pick.rs`) and the MCP `add_picked_hole`.

The switch happens only when all three hold: the source is the stock, the
hole list is empty, and the pick names a part - a model the source door
would accept (never the stock, a work offset or a fixture). Everything else
keeps refusing, and the refusal now names the choice:

- a list that already holds holes of the stock is refused, naming the part
  and the Source row that would let the pick land;
- a pick that names no part (MCP without `model`) is refused, naming the
  parts of the document to choose from;
- a source that is already a part (`SrcRef::Entity`) or a feature selection
  keeps the plain refusal, so an operation that deliberately reads another
  model, a fixture or a pick list is never re-pointed silently.

**Why.** The reporter's first action on a new hole operation was refused,
and Detect holes then searched a stock that has no holes, so the operation
was unusable without finding the Source row first. A pick already knows
which entity it landed on and a part is the only thing a hole operation can
mean there, so the move is unambiguous. The prime directive decides the
rest: a wrong silent switch is worse than a refusal. Switching the source
of an operation that already lists holes re-reads the whole operation under
new geometry, which no click should do on its behalf; and a pick that does
not say which model it is on could belong to two parts, which is exactly
the ambiguous case that stays a refusal.

**Dropped.** Switching at any time, also with a non-empty list (the
reporter's "(or nothing has been picked yet)" read as no restriction): it
would re-source an operation that already cuts the stock, and the added
hole would silently mix two geometries. Switching from
`SrcRef::Selection`: the pick list is deliberate and a switch would drop
it. A toast offering "Use <part> as the source?" instead of switching (the
issue's alternative): it needs a new dialog path and a second click for the
common case. Reporting the new source in `add_picked_hole`'s answer: the
caller can read it from `get_job`, and the answer's shape stays as it was.
A new UI test: the rule lives in the app and both callers go through
`commit_hole_pick`, so the MCP tests (`crates/app/tests/mcp/hole_pick.rs`)
pin the behaviour and the single undo step for both.

**Cost to change later.** The rule is three lines in
`crates/app/src/operation/hole_pick_follow.rs` (`follows_pick`); widening it
to any list, or to a selection source, is one condition there. If the
commit later needs to stop being a group, `commands/operation/pick.rs` is
the one place that builds it.
