//! The text form of a collection: a `[w3o]` section, then each kind's
//! object data in its own text form (`w3abdhqtu-rs`), one after another,
//! each starting at its kind's section (`[w3u]`, `[w3t]` ...):
//!
//! ```ini
//! [w3o]
//! version=1
//!
//! [w3u]
//! version=2
//!
//! [h000]
//! _parent=hfoo
//! unam="Footman Captain"
//!
//! [w3t]
//! version=2
//! ...
//! ```
//!
//! A kind left out isn't in the collection. Each block reads with its
//! kind's metadata, as its own file would ([`blocks`] splits the text,
//! keeping lines where they are).

use bni_rs::Document;
use parser_rs::ParseError;
use w3abdhqtu_rs::{Kind, Metadata};

use crate::{Collection, KINDS, VERSION};

/// The first section.
pub const HEADER: &str = "w3o";

/// The text form, each kind's with its metadata from `meta`.
pub fn to_text<'a>(c: &Collection, meta: impl Fn(Kind) -> &'a Metadata) -> String {
    let mut out = format!("[{HEADER}]\nversion={}\n", c.version);
    for data in c.kinds.iter().flatten() {
        let text = data.to_text_with(meta(data.kind), false);
        // Its first line names its file, which a collection isn't.
        let text = text.strip_prefix("//").map_or(text.as_str(), |t| t.split_once('\n').map_or("", |(_, r)| r));
        out += "\n";
        out += text;
    }
    out
}

/// A block of the text: the header (`kind` `None`) or one kind's data,
/// its text padded with empty lines so that its lines keep their numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub kind: Option<Kind>,
    /// Its first line, 0-based.
    pub first: usize,
    /// Its last line, 0-based, inclusive.
    pub last: usize,
    pub text: String,
}

/// The kind a line's section names, if it's one: `[w3u]`.
fn kind_of(line: &str) -> Option<Kind> {
    let name = line.trim().strip_prefix('[')?.strip_suffix(']')?;
    Kind::from_extension(name.trim()).filter(|_| name.trim().len() == 3)
}

/// Splits the text at its kinds' sections.
pub fn blocks(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = parser_rs::lines::split(text).collect();
    let mut starts: Vec<(usize, Option<Kind>)> = vec![(0, None)];
    for (n, line) in lines.iter().enumerate() {
        if let Some(kind) = kind_of(line) {
            starts.push((n, Some(kind)));
        }
    }
    let mut out = Vec::new();
    for (i, &(first, kind)) in starts.iter().enumerate() {
        let end = starts.get(i + 1).map_or(lines.len(), |s| s.0);
        let text = "\n".repeat(first) + &lines[first..end].join("\n");
        out.push(Block { kind, first, last: end.saturating_sub(1).max(first), text });
    }
    out
}

/// Is `doc` a collection's text form?
pub fn is_collection_text(doc: &Document) -> bool {
    doc.sections.first().is_some_and(|s| s.name.text == HEADER)
}

/// Reads the text form back, each kind's block with its metadata from
/// `meta`: the collection, or every error, in line order.
pub fn from_text<'a>(text: &str, meta: impl Fn(Kind) -> &'a Metadata) -> Result<Collection, Vec<ParseError>> {
    let mut c = Collection::new();
    let mut errors = Vec::new();
    for block in blocks(text) {
        match block.kind {
            None => errors.extend(header(&block.text)),
            Some(kind) => {
                let i = KINDS.iter().position(|k| *k == kind).expect("every kind");
                let parsed = w3abdhqtu_rs::from_text(&block.text, meta(kind));
                if c.kinds[i].is_some() {
                    errors.push(ParseError::at(
                        format!("[{}] a second time: a collection has each kind once", kind.extension()),
                        block.first + 1,
                        1,
                    ));
                }
                errors.extend(parsed.errors);
                c.kinds[i] = parsed.data;
            }
        }
    }
    errors.sort_by_key(|e| (e.line, e.col));
    if errors.is_empty() { Ok(c) } else { Err(errors) }
}

/// What's wrong with the header block.
pub fn header(text: &str) -> Vec<ParseError> {
    let doc = bni_rs::parse_text(text);
    let mut errors = doc.errors.clone();
    let at = |line: usize, m: String| ParseError::at(m, line, 1);
    match doc.sections.as_slice() {
        [s] if s.name.text == HEADER => {
            for item in &s.items {
                let key = item.key.as_ref().map(|k| k.text.trim()).unwrap_or("");
                match (key, item.value_text().trim().parse::<u32>()) {
                    ("version", Ok(VERSION)) => {}
                    ("version", _) => errors.push(at(item.line, format!("the version is {VERSION}, the only one known"))),
                    _ => errors.push(at(item.line, format!("[{HEADER}] has only `version`"))),
                }
            }
        }
        _ => errors.push(at(doc.sections.first().map_or(1, |s| s.line), format!(
            "the file starts with [{HEADER}], then each kind's data from its section: [w3u], [w3t], [w3b], [w3d], [w3a], [w3h], [w3q]"
        ))),
    }
    for item in &doc.preamble {
        errors.push(at(item.line, format!("a field outside a section: the file starts with [{HEADER}]")));
    }
    errors
}

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
