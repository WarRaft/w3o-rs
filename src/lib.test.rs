use super::*;
use w3abdhqtu_rs::{Mod, Object, Set, Value};

pub(crate) fn units() -> ObjectData {
    ObjectData {
        kind: Kind::Unit,
        version: 2,
        originals: vec![Object {
            base: w3abdhqtu_rs::Rawcode(*b"hfoo"),
            id: w3abdhqtu_rs::Rawcode::NONE,
            sets: vec![Set {
                flags: 0,
                mods: vec![Mod { field: w3abdhqtu_rs::Rawcode(*b"uhpm"), level: 0, column: 0, value: Value::Int(500), end: w3abdhqtu_rs::Rawcode::NONE }],
            }],
        }],
        customs: Vec::new(),
    }
}

#[test]
fn reads_and_writes_back() {
    let mut c = Collection::new();
    c.set(Kind::Unit, Some(units()));
    c.set(Kind::Ability, Some(ObjectData { kind: Kind::Ability, ..units() }));
    let bytes = c.to_bytes().unwrap();
    assert_eq!(&bytes[..8], &[1, 0, 0, 0, 1, 0, 0, 0]);
    let back = parse(&bytes).unwrap();
    assert_eq!(back, c);
    assert!(back.get(Kind::Unit).is_some() && back.get(Kind::Item).is_none());
    // A kind's data in another's place doesn't write.
    let mut wrong = Collection::new();
    wrong.kinds[1] = Some(units());
    assert!(wrong.to_bytes().unwrap_err().to_string().contains("w3u data where the w3t go"));
}

#[test]
fn bad_files() {
    let err = |b: &[u8]| parse(b).unwrap_err().to_string();
    assert!(err(&[2, 0, 0, 0]).contains("unknown w3o version 2"));
    assert!(err(&[1, 0, 0, 0, 2, 0, 0, 0]).contains("isn't 0"));
    let mut bytes = Collection::new().to_bytes().unwrap();
    assert_eq!(bytes.len(), 4 + 7 * 4);
    bytes.push(0);
    assert!(err(&bytes).contains("extra byte"));
}

/// Each map's object data, put together into a collection, reads back
/// into the same files: `W3O_CORPUS` is a folder of `<map>/war3map.w3u`
/// ... (the maps have no `.w3o`: World Editor exports it).
#[test]
#[ignore]
fn corpus() {
    let dir = std::env::var("W3O_CORPUS").expect("W3O_CORPUS");
    let (mut n, mut bad) = (0, Vec::new());
    for entry in std::fs::read_dir(dir).unwrap() {
        let folder = entry.unwrap().path();
        let mut c = Collection::new();
        let mut files = Vec::new();
        for kind in KINDS {
            let Ok(bytes) = std::fs::read(folder.join(format!("war3map.{}", kind.extension()))) else { continue };
            let Ok(data) = w3abdhqtu_rs::parse(&bytes, kind) else { continue };
            files.push((kind, bytes));
            c.set(kind, Some(data));
        }
        if files.is_empty() {
            continue;
        }
        n += 1;
        let back = parse(&c.to_bytes().unwrap()).unwrap();
        let empty = w3abdhqtu_rs::Metadata::default();
        match text::from_text(&text::to_text(&back, |_| &empty), |_| &empty) {
            // The text leaves out each field's `end` id, as each kind's own does.
            Ok(t) if t.kinds.iter().flatten().count() == back.kinds.iter().flatten().count() => {}
            Ok(_) => bad.push(format!("{}: kinds lost through text", folder.display())),
            Err(e) => bad.push(format!("{}: text: {:?}", folder.display(), &e[..e.len().min(2)])),
        }
        for (kind, bytes) in files {
            if back.get(kind).map(|d| d.to_bytes().unwrap()) != Some(bytes) {
                bad.push(format!("{}: {}", folder.display(), kind.extension()));
            }
        }
    }
    println!("{n} maps");
    assert!(n > 0 && bad.is_empty(), "{}", bad.join("\n"));
}
