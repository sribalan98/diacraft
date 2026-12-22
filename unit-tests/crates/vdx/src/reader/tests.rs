use diacraft_container::xml::parse;

use super::*;

/// How many elements of a list declare a prefix, and how many after them have it from the element round them.
const EACH: usize = 2_000;

/// An element that holds `EACH` elements `inside` that each declare a prefix, and `EACH` more that have it from the element round them. The prefix is too long for a scope
/// to keep what it is bound to, so that each name is looked up. It is bound to no namespace at all, which is a core one.
fn list(name: &str, inside: &str, attributes: impl Fn(usize) -> String) -> El {
    let prefix = "p".repeat(65);
    let declares = |at: usize| format!("<{prefix}:{inside} xmlns:{prefix}='' {}/>", attributes(at));
    let asks = |at: usize| format!("<{prefix}:{inside} {}/>", attributes(at));
    let elements: String = (0..EACH).map(declares).chain((EACH..2 * EACH).map(asks)).collect();
    parse(format!("<{prefix}:{name} xmlns:{prefix}=''>{elements}</{prefix}:{name}>").as_bytes()).unwrap()
}

/// Each element is entered twice, when it is found and when it is read. Each time takes a step to look its name up, and two more to close one that declares the prefix, which the
/// element round it declares too: 16,001 steps with the element round them, where elements held open beside each other took 8,004,001.
#[track_caller]
fn a_few_steps_each(sc: &Scope) {
    let steps = sc.lookup_steps();
    assert!(steps <= 8 * 2 * EACH as u64, "{steps} steps for {} elements", 2 * EACH);
}

/// The lists of a page's connections wait until its shapes are read, and none is open while it waits.
#[test]
fn the_lists_of_connections_of_a_page_take_a_few_steps_each_however_many_there_are() {
    let page = list("Page", "Connects", |_| String::new());
    let (sc, _) = enter(&Scope::empty(), &page).unwrap();
    let limits = Limits::default();
    let mut reader = Reader::new(&limits, u64::MAX);
    let (sheet, shapes, connects) = reader.contents(&mut Part::default(), &page, &sc, Under::Nothing).unwrap();
    assert_eq!((sheet.is_none(), shapes.len(), connects.len(), reader.notes.notes.len()), (true, 0, 0, 0));
    a_few_steps_each(&sc);
}

/// The styles wait until all their numbers are known, and none is open while it waits.
#[test]
fn the_styles_of_a_file_take_a_few_steps_each_however_many_there_are() {
    let sheets = list("StyleSheets", "StyleSheet", |at| format!("ID='{}'", at + 1));
    let (sc, _) = enter(&Scope::empty(), &sheets).unwrap();
    let limits = Limits::default();
    let mut reader = Reader::new(&limits, u64::MAX);
    let mut styles = Vec::new();
    reader.styles(&sheets, &sc, &mut styles).unwrap();
    assert_eq!((styles.len(), reader.notes.notes.len()), (2 * EACH, 0));
    a_few_steps_each(&sc);
}
