use diacraft_container::Work;
use diacraft_container::zip::{ArchiveWriter, Method};

use super::super::super::package::media::*;
use crate::package::{DRAWING_MEDIA_TYPE, TEMPLATE_MEDIA_TYPE};

const URI: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";

/// A package of a manifest whose root row says `root` (none when `None`) and of a `mimetype` that holds `mimetype` by `method`, first in the archive or
/// after `content.xml`.
fn package(root: Option<&str>, mimetype: Option<(&str, Method)>, first: bool) -> Vec<u8> {
    let row = root.map(|r| format!("<manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{r}\"/>")).unwrap_or_default();
    let manifest = format!("<manifest:manifest xmlns:manifest=\"{URI}\">{row}</manifest:manifest>");
    let mut w = ArchiveWriter::new();
    let put = |w: &mut ArchiveWriter| {
        if let Some((media, method)) = mimetype {
            w.add("mimetype", media.as_bytes(), method).unwrap();
        }
    };
    if first {
        put(&mut w);
    }
    w.add("content.xml", b"<a/>", Method::Deflated).unwrap();
    if !first {
        put(&mut w);
    }
    w.add(MANIFEST_PATH, manifest.as_bytes(), Method::Deflated).unwrap();
    w.finish().unwrap()
}

fn retype(variant: Variant, root: bool) -> Retype {
    Retype { variant, root }
}

fn checked(bytes: &[u8], retype: Retype) -> Result<(), WriteError> {
    check_made(bytes, retype, &Limits::default(), &mut WriteWork::default())
}

fn opened(bytes: &[u8]) -> Opened<'_> {
    match crate::package::open(bytes, &Limits::default(), &mut Work::default()) {
        Ok(opened) => opened,
        Err(e) => panic!("the package did not open: {e}"),
    }
}

#[test]
fn a_package_made_is_checked_for_the_kind_in_both_places_and_for_a_mimetype_as_asks() {
    let (d, t) = (DRAWING_MEDIA_TYPE, TEMPLATE_MEDIA_TYPE);
    let stored = |m| Some((m, Method::Stored));
    // Both say it and `mimetype` is first and stored: the kind it says is the kind it is.
    assert!(checked(&package(Some(d), stored(d), true), retype(Variant::Drawing, true)).is_ok());
    assert!(checked(&package(Some(t), stored(t), true), retype(Variant::Template, true)).is_ok());
    // Each fault alone is one the check finds: the root row says another kind, with `mimetype` saying the asked one or the other; the root row says
    // nothing; there is no root row; `mimetype` says another kind; it is absent, deflated, or not first.
    for (what, bytes) in [
        ("root row says another kind", package(Some(t), stored(d), true)),
        ("both say another kind", package(Some(t), stored(t), true)),
        ("the root row says nothing", package(Some(""), stored(d), true)),
        ("no root row", package(None, stored(d), true)),
        ("mimetype says another kind", package(Some(d), stored(t), true)),
        ("mimetype absent", package(Some(d), None, true)),
        ("mimetype deflated", package(Some(d), Some((d, Method::Deflated)), true)),
        ("mimetype not first", package(Some(d), stored(d), false)),
    ] {
        let refused = checked(&bytes, retype(Variant::Drawing, true));
        assert!(matches!(&refused, Err(WriteError::SelfCheck(why)) if why.contains("media type")), "{what}: {refused:?}");
    }
    // A save that did not write the root row (its kind was the package's own) asks nothing of the row: none at all, or one that says nothing, is
    // a package that says the kind by `mimetype`. What it does ask: `mimetype` as R2 asks, saying the kind.
    for bytes in [package(None, stored(d), true), package(Some(""), stored(d), true), package(Some(d), stored(d), true)] {
        assert!(checked(&bytes, retype(Variant::Drawing, false)).is_ok());
    }
    for (what, bytes) in [
        ("says another kind", package(Some(t), stored(t), true)),
        ("mimetype absent", package(Some(d), None, true)),
        ("mimetype not first", package(Some(d), stored(d), false)),
        ("mimetype says another kind", package(None, stored(t), true)),
    ] {
        assert!(matches!(checked(&bytes, retype(Variant::Drawing, false)), Err(WriteError::SelfCheck(_))), "{what}");
    }
    // A package that does not open is the open's error, as a self-check's.
    assert!(matches!(checked(b"not a package", retype(Variant::Drawing, true)), Err(WriteError::SelfCheck(why)) if why.contains("not_zip")));
}

#[test]
fn the_kind_a_save_states_is_chosen_from_what_the_package_says_and_where_it_can_state_it() {
    let (d, t) = (DRAWING_MEDIA_TYPE, TEMPLATE_MEDIA_TYPE);
    let stored = |m| Some((m, Method::Stored));
    let wanted_of = |bytes: &[u8], asked| wanted(&opened(bytes), asked);
    let template = package(Some(t), stored(t), true);
    // Nothing asked, or what the package says with a `mimetype` as R2 asks: nothing is written. The other kind: both statements are.
    assert_eq!(wanted_of(&template, None).unwrap(), None);
    assert_eq!(wanted_of(&template, Some(Variant::Template)).unwrap(), None);
    assert_eq!(wanted_of(&template, Some(Variant::Drawing)).unwrap(), Some(retype(Variant::Drawing, true)));
    // The root row wins where the two disagree: this says a template, so a drawing asked for is stated in both, and a template, which it
    // says already, is stated in `mimetype` alone, the root row being right.
    let disagree = package(Some(t), stored(d), true);
    assert_eq!(wanted_of(&disagree, Some(Variant::Template)).unwrap(), Some(retype(Variant::Template, false)));
    assert_eq!(wanted_of(&disagree, Some(Variant::Drawing)).unwrap(), Some(retype(Variant::Drawing, true)));
    assert_eq!(wanted_of(&disagree, None).unwrap(), None, "nothing asked, nothing written of the kind");
    // A `mimetype` that is not as R2 asks under a root row that says the kind: written as R2 asks, whatever is wrong with it.
    for bad in [package(Some(t), None, true), package(Some(t), Some((t, Method::Deflated)), true), package(Some(t), stored(t), false)] {
        assert_eq!(wanted_of(&bad, Some(Variant::Template)).unwrap(), Some(retype(Variant::Template, false)));
        assert_eq!(wanted_of(&bad, None).unwrap(), None);
    }
    // A package that says nothing (an empty root row, no `mimetype`) is given what was asked, in both.
    let nothing = package(Some(""), None, true);
    assert_eq!(wanted_of(&nothing, Some(Variant::Template)).unwrap(), Some(retype(Variant::Template, true)));
    // An empty root row beside a `mimetype` that says the kind and is not as R2 asks: the row says nothing, so it is given the kind too.
    let empty = package(Some(""), Some((t, Method::Deflated)), true);
    assert_eq!(wanted_of(&empty, Some(Variant::Template)).unwrap(), Some(retype(Variant::Template, true)));
    // No root row: nowhere to state the other kind, which is refused; the kind it says by `mimetype` alone is stated there, and no root row is
    // asked for.
    let no_root = package(None, stored(t), true);
    assert!(matches!(wanted_of(&no_root, Some(Variant::Drawing)), Err(WriteError::MediaType(why)) if why.contains("root entry")));
    assert_eq!(wanted_of(&no_root, Some(Variant::Template)).unwrap(), None);
    assert_eq!(wanted_of(&no_root, None).unwrap(), None);
    let no_root_bad = package(None, Some((t, Method::Deflated)), true);
    assert_eq!(wanted_of(&no_root_bad, Some(Variant::Template)).unwrap(), Some(retype(Variant::Template, false)));
}

#[test]
fn mimetype_is_replaced_in_its_place_when_it_is_regular_and_written_anew_when_it_is_not() {
    let (d, t) = (DRAWING_MEDIA_TYPE, TEMPLATE_MEDIA_TYPE);
    let regular = package(Some(t), Some((t, Method::Stored)), true);
    let mut changes = Changes::default();
    state_mimetype(&opened(&regular), Variant::Drawing, &mut changes);
    assert_eq!(changes.replace.get("mimetype").map(Vec::as_slice), Some(d.as_bytes()));
    assert_eq!(changes.mimetype, None);
    let irregular = package(Some(t), Some((t, Method::Deflated)), true);
    let mut changes = Changes::default();
    state_mimetype(&opened(&irregular), Variant::Drawing, &mut changes);
    assert!(changes.replace.is_empty());
    assert_eq!(changes.mimetype.as_deref(), Some(d));
}
