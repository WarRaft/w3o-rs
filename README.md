# w3o-rs

Reader and writer for Warcraft III object collections, `.w3o`: what
World Editor's Object Editor exports (File > Export All Object Data) and
imports, every kind of a map's object data in one file. A map doesn't
keep one: it has each kind in a file of its own (`war3map.w3u` ...). A
library and a small CLI that splits a collection into those files and
puts them together.

Each kind's data is read and written by [`w3abdhqtu-rs`](../w3abdhqtu-rs)
(`read`: one file's data from the middle of another), so a collection is
exact as its files are. The maps at hand have no `.w3o`; their object
data (103 maps) put together into one reads back into the same files.

## Format

| type | field |
|---|---|
| u32 | version: 1 |
| | then for units, items, destructables, doodads, abilities, buffs, upgrades, in that order: |
| u32 | 1 when the collection has the kind, 0 when not |
| ... | (1) the kind's data, as its `war3map.w3u` ... file would hold it |

## Library

```rust
let collection = w3o_rs::parse(&std::fs::read("objects.w3o")?)?;
if let Some(units) = collection.get(w3abdhqtu_rs::Kind::Unit) {
    println!("{} custom units", units.customs.len());
}
```

## Text

`text::to_text` and `text::from_text`, each kind with its metadata: a
`[w3o]` section, then each kind's text form (`w3abdhqtu-rs`) from its
section, one after another:

```ini
[w3o]
version=1

[w3u]
version=2

[h000]
_parent=hfoo
unam="Footman Captain"

[w3t]
version=2
```

`text::blocks` splits the text at the kinds' sections, keeping each
line's number, so an editor checks and hints each block with its kind's
metadata. A kind left out isn't in the collection; each kind comes once.
Through text, every map's collection at hand reads back (103).

## CLI

```sh
w3o-rs objects.w3o                  # read and write back: a check
w3o-rs --split objects.w3o folder   # folder/war3map.w3u ...
w3o-rs --join folder objects.w3o    # folder/war3map.w3u ... into one
```

## Tests

```sh
cargo test
W3O_CORPUS=<folder of map folders> cargo test --release corpus -- --ignored
```
