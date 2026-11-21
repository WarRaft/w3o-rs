use super::*;
use crate::tests::units;
use w3abdhqtu_rs::ObjectData;

#[test]
fn text_reads_back_to_the_same_collection() {
    let empty = Metadata::default();
    let mut c = Collection::new();
    c.set(Kind::Unit, Some(units()));
    c.set(Kind::Upgrade, Some(ObjectData { kind: Kind::Upgrade, ..units() }));
    let text = to_text(&c, |_| &empty);
    assert!(text.starts_with("[w3o]\nversion=1\n\n[w3u]\nversion=2\n"), "{text}");
    assert!(text.contains("\n[w3q]\nversion=2\n"), "{text}");
    assert!(!text.contains("//"), "{text}");
    assert_eq!(from_text(&text, |_| &empty).unwrap(), c);
    assert!(is_collection_text(&bni_rs::parse(&text)));

    // Blocks keep their lines.
    let b = blocks(&text);
    assert_eq!(b.iter().map(|b| b.kind).collect::<Vec<_>>(), [None, Some(Kind::Unit), Some(Kind::Upgrade)]);
    assert_eq!((b[1].first, b[1].text.lines().nth(b[1].first)), (3, Some("[w3u]")));
    assert_eq!(b[0].last + 1, b[1].first);
}

#[test]
fn errors_in_the_text() {
    let empty = Metadata::default();
    let e = from_text("[w3o]\nversion=2\n[w3u]\nversion=2\n[w3u]\nversion=2\n[hfoo]\nuhpm=x y\n", |_| &empty).unwrap_err();
    let lines: Vec<usize> = e.iter().map(|e| e.line).collect();
    assert_eq!(lines[..2], [2, 5], "{e:?}");
    assert!(from_text("[w3u]\n", |_| &empty).unwrap_err()[0].message.contains("starts with [w3o]"));
}
