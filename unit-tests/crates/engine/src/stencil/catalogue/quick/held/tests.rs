use diacraft_doc::Document;

use super::super::tests::{basic, data, named_stencil, six_boxes};
use super::super::{MAX_KEY_BYTES, View, add, remove, reset, valid_key};
use super::Held;
use crate::stencil::builtin_stencil;

#[test]
fn the_data_reads_back_as_written_and_nothing_held_is_no_text() {
    assert_eq!(Held::default().text(), None);
    let mut held = Held::default();
    add(&mut held, &basic(), "hexagon", Some(0)).unwrap();
    let text = held.text().unwrap();
    // Basic Shapes' own default with the master added first.
    let expected = ["hexagon", "rectangle", "square", "circle", "ellipse", "right_triangle", "triangle", "rotated_triangle", "pentagon"];
    assert_eq!(text, data(&[("b", "basic", &expected)]));
    assert_eq!(Held::read(&text).unwrap(), held);
    // A drawing with no child holds nothing, and the document is untouched by reading it.
    assert_eq!(Held::of(None).unwrap(), Held::default());
    assert_eq!(Held::of(Some(&Document::new_blank())).unwrap(), Held::default());
}

/// A write-read differential: a stencil file's name is what the data names its group by, and the reader refuses a key with a control character or past
/// [`MAX_KEY_BYTES`]. A name of either kind is kept in a form the reader takes (each control character as U+FFFD, cut at a character boundary at the limit), so what is written
/// reads back the same and the group is the one the window showed; a name the reader takes is its own key.
#[test]
fn a_file_name_the_data_cannot_hold_is_kept_in_a_form_that_reads_back() {
    let limit = "k".repeat(MAX_KEY_BYTES);
    let past = "k".repeat(MAX_KEY_BYTES + 1);
    // Three bytes a character: 43 of them are one byte past the limit, and the cut falls inside the 43rd.
    let wide = "表".repeat(43);
    for (name, key) in [
        ("Mine\u{7}", "Mine\u{fffd}".to_owned()),
        ("\u{1b}[2J\n", "\u{fffd}[2J\u{fffd}".to_owned()),
        (limit.as_str(), limit.clone()),
        (past.as_str(), limit.clone()),
        (wide.as_str(), "表".repeat(42)),
        ("Plain", "Plain".to_owned()),
    ] {
        let opened = named_stencil(name, six_boxes());
        let view = View::find(&opened, "file-1").unwrap();
        assert_eq!(*view.key(), key, "{name:?}");
        assert!(valid_key(&view.key()), "{name:?}");
        let mut held = Held::default();
        add(&mut held, &view, "5", Some(0)).unwrap();
        let shown: Vec<String> = view.group(&held).0.into_iter().map(|i| i.key).collect();
        assert_eq!(shown, ["5"], "{name:?}");
        let text = held.text().unwrap();
        let back = Held::read(&text).unwrap_or_else(|e| panic!("{name:?}: {e:?} for {text}"));
        assert_eq!(back, held, "{name:?}");
        let (again, customized) = view.group(&back);
        assert!(customized, "{name:?}");
        assert_eq!(again.into_iter().map(|i| i.key).collect::<Vec<_>>(), shown, "{name:?}: the group the window showed");
        // Written into a drawing and read from it, the same.
        let mut doc = Document::new_blank();
        assert_eq!(held.write(&mut doc), Ok(true));
        assert_eq!(Held::of(Some(&doc)), Ok(held.clone()), "{name:?}");
        // Taken away and reset by the same key.
        assert!(remove(&mut held, &view, "5").unwrap(), "{name:?}");
        assert!(reset(&mut held, &view), "{name:?}");
        assert_eq!(held, Held::default());
    }
}

/// A group a drawing holds may name a master this build does not have, such as one that went. The group lists the others, with no refusal.
#[test]
fn a_saved_group_that_names_a_removed_master_lists_the_others() {
    let view = View::Builtin(builtin_stencil("computers").unwrap());
    let held = Held::read(&data(&[("b", "computers", &["computers.server", "computers.laptop", "Desktop"])])).unwrap();
    let (items, customized) = view.group(&held);
    let keys: Vec<&str> = items.iter().map(|i| i.key.as_str()).collect();
    assert_eq!(keys, ["computers.laptop"]);
    assert!(customized);
}
