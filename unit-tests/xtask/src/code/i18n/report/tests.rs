//! The report of a catalog against the list: what it lacks, what it holds that the list has not, and the lines it prints.

use std::collections::BTreeSet;
use std::path::Path;

use super::{Key, Share, keys_of, listed, share, shares, text};
use crate::code::i18n::extract;

fn key(context: &str, english: &str) -> Key {
    (context.to_owned(), english.to_owned())
}

fn list(keys: &[(&str, &str)]) -> BTreeSet<Key> {
    keys.iter().map(|(context, english)| key(context, english)).collect()
}

#[test]
fn a_catalog_lacks_the_rows_of_the_list_it_has_no_row_for() {
    let list = list(&[("", "Cancel"), ("ribbon", "Paste"), ("ribbon", "Solid"), ("ribbon.fill", "Solid")]);
    let catalog = "# a comment\nribbon\tPaste\tEinfügen\n\nribbon\tSolid\tDurchgehend\n";
    let found = share("de", &list, catalog, Vec::new());
    assert_eq!(found.held, 2);
    assert_eq!(found.missing, [key("", "Cancel"), key("ribbon.fill", "Solid")], "a row in another context does not stand for this one");
    assert!(found.stale.is_empty() && found.refused.is_empty());
}

#[test]
fn a_row_the_list_has_not_is_named_once() {
    let list = list(&[("ribbon", "Paste")]);
    let catalog = "ribbon\tPaste\tColler\nribbon\tPastee\tColler\nribbon\tPastee\tColler\n\tGone\tParti\n";
    let found = share("fr", &list, catalog, Vec::new());
    assert_eq!((found.held, found.missing.len()), (1, 0));
    assert_eq!(found.stale, [key("ribbon", "Pastee"), key("", "Gone")]);
}

#[test]
fn keys_are_compared_as_the_files_write_them() {
    let rows = extract::rows(&[("crates/ui-egui/src/x.rs".to_owned(), r#"fn f() { tl!("Two\nlines"); tc!("a\tb", "Tab"); }"#.to_owned())]).unwrap();
    let list = listed(&rows);
    assert_eq!(list, [key("", "Two\\nlines"), key("a\\tb", "Tab")].into_iter().collect());
    assert_eq!(keys_of("\tTwo\\nlines\tZwei\\nZeilen\r\na\\tb\tTab\tTab\n"), [key("", "Two\\nlines"), key("a\\tb", "Tab")]);
    assert_eq!(share("de", &list, "\tTwo\\nlines\tZwei\\nZeilen\r\n", Vec::new()).missing, [key("a\\tb", "Tab")]);
}

#[test]
fn the_report_names_each_language_and_its_rows() {
    let whole = Share { code: "da".to_owned(), held: 3, ..Share::default() };
    let part = Share {
        code: "de".to_owned(),
        held: 2,
        missing: vec![key("", "Cancel")],
        stale: vec![key("ribbon", "Pastee")],
        refused: vec!["de/app: line 4: placeholders differ from the source text".to_owned()],
    };
    assert_eq!(
        text(&[whole, part], 3),
        "da: 3 of 3 rows; lacks 0; holds 0 the list has not; 0 left out by the reader\n\
         de: 2 of 3 rows; lacks 1; holds 1 the list has not; 1 left out by the reader\n\
         \x20 lacks\t(none)\tCancel\n\
         \x20 not in the list\tribbon\tPastee\n\
         \x20 left out\tde/app: line 4: placeholders differ from the source text\n"
    );
}

/// The report of the tree itself can be made: every offered language has a catalog that is read, and the reader says of a row what it leaves out.
#[test]
fn the_tree_gives_a_share_for_every_offered_language() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    let rows = extract::rows(&crate::code::i18n::read_sources(root).unwrap()).unwrap();
    let found = shares(root, &rows).unwrap();
    let codes: Vec<&str> = found.iter().map(|share| share.code.as_str()).collect();
    assert_eq!(codes, diacraft_i18n::CATALOG_ASSETS.iter().map(|(code, _)| *code).collect::<Vec<_>>());
    assert!(found.iter().all(|share| share.held + share.missing.len() == rows.len()));
    let refused = diacraft_i18n::Catalogs::from_owned("de", "ribbon\tField: {name}\tFeld\n").problems();
    assert_eq!(refused.len(), 1, "{refused:?}");
}
