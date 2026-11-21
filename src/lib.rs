//! Reader and writer for Warcraft III object collections, `.w3o`: what
//! World Editor's Object Editor exports (File > Export All Object Data)
//! and imports, every kind of a map's object data in one file. It isn't
//! kept in a map: a map has each kind in its own file (`war3map.w3u` ...).
//!
//! ```no_run
//! let bytes = std::fs::read("objects.w3o").unwrap();
//! let collection = w3o_rs::parse(&bytes).unwrap();
//! if let Some(units) = collection.get(w3abdhqtu_rs::Kind::Unit) {
//!     println!("{} custom units", units.customs.len());
//! }
//! assert_eq!(collection.to_bytes().unwrap(), bytes);
//! ```
//!
//! Each kind's data is read and written by `w3abdhqtu-rs`, as its own
//! file would be.

pub mod text;

use parser_rs::bin::{Reader, Writer};
pub use parser_rs::{BinError, BinResult};
use w3abdhqtu_rs::{Kind, ObjectData};

/// The format version this crate reads and writes: the only one there is.
pub const VERSION: u32 = 1;

/// The kinds a collection holds, in the file's order.
pub const KINDS: [Kind; 7] = [
    Kind::Unit,
    Kind::Item,
    Kind::Destructable,
    Kind::Doodad,
    Kind::Ability,
    Kind::Buff,
    Kind::Upgrade,
];

/// A whole `.w3o`.
#[derive(Debug, Clone, PartialEq)]
pub struct Collection {
    /// Always [`VERSION`].
    pub version: u32,
    /// Each kind's data, in [`KINDS`]' order: `None` for a kind the file
    /// doesn't have.
    pub kinds: [Option<ObjectData>; 7],
}

impl Collection {
    /// An empty collection.
    pub fn new() -> Collection {
        Collection { version: VERSION, kinds: Default::default() }
    }

    /// The data of `kind`, if the collection has it.
    pub fn get(&self, kind: Kind) -> Option<&ObjectData> {
        KINDS.iter().position(|k| *k == kind).and_then(|i| self.kinds[i].as_ref())
    }

    /// Puts `data` in as its kind's, or takes the kind out with `None`.
    pub fn set(&mut self, kind: Kind, data: Option<ObjectData>) {
        if let Some(i) = KINDS.iter().position(|k| *k == kind) {
            self.kinds[i] = data;
        }
    }

    /// The file's bytes.
    pub fn to_bytes(&self) -> BinResult<Vec<u8>> {
        if self.version != VERSION {
            return Err(BinError::new(0, format!("unknown w3o version {}", self.version)));
        }
        let mut w = Writer::new();
        w.u32(self.version);
        for (kind, data) in KINDS.iter().zip(&self.kinds) {
            match data {
                None => w.u32(0),
                Some(data) => {
                    if data.kind != *kind {
                        return Err(BinError::new(
                            w.len(),
                            format!("{} data where the {} go", data.kind.extension(), kind.extension()),
                        ));
                    }
                    w.u32(1);
                    w.bytes(&data.to_bytes()?);
                }
            }
        }
        Ok(w.into_bytes())
    }
}

impl Default for Collection {
    fn default() -> Collection {
        Collection::new()
    }
}

/// Reads a `.w3o`. Every byte must be read.
pub fn parse(bytes: &[u8]) -> BinResult<Collection> {
    let mut r = Reader::new(bytes);
    let version = r.u32()?;
    if version != VERSION {
        return Err(BinError::new(0, format!("unknown w3o version {version} (1 is the only one)")));
    }
    let mut c = Collection::new();
    for (i, kind) in KINDS.iter().enumerate() {
        let at = r.pos();
        match r.u32()? {
            0 => {}
            1 => c.kinds[i] = Some(w3abdhqtu_rs::read(&mut r, *kind)?),
            n => {
                return Err(BinError::new(
                    at,
                    format!("{}: {n} isn't 0 (not in the file) or 1 (in it)", kind.extension()),
                ));
            }
        }
    }
    r.finish()?;
    Ok(c)
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
