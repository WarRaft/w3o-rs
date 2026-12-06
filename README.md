# w3o-rs

Reader, writer and text form of `.w3o`, the Object Editor's export of all
object data in one file (a map keeps each kind in its own file instead:
`war3map.w3u` ...). The CLI splits a collection into those files and joins
them.

## At a glance

- **Code:** `src/lib.rs` (`parse`, `get(Kind)`, write), `src/text.rs`
  (`to_text`, `from_text`, `blocks`), `src/main.rs` (CLI: `w3o-rs
  objects.w3o` check; `--split objects.w3o folder`; `--join folder
  objects.w3o`).
- **Build / test:** `cargo test`; `W3O_CORPUS=<folder of map folders> cargo
  test --release corpus -- --ignored`. The maps at hand have no `.w3o`;
  their object data (103 maps) joined reads back into the same files,
  through text too.
- **Related:** [w3abdhqtu-rs](../w3abdhqtu-rs) reads and writes each kind
  (`read`: one file's data from the middle of another).

## Reference

**Binary:** u32 version (1); then for units, items, destructables,
doodads, abilities, buffs, upgrades in that order: u32 1 if present, then
the kind's data as its `war3map.w3?` file holds it.

**Text:** a `[w3o]` section, then each kind's own text form under its
section (`[w3u]` ...). A kind left out isn't in the collection; each kind
once. `text::blocks` splits at the kinds' sections keeping line numbers,
so an editor checks each block with its kind's metadata.

```ini
[w3o]
version=1

[w3u]
version=2

[h000]
_parent=hfoo
unam="Footman Captain"
```
