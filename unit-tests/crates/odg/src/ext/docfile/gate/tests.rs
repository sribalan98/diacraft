use super::super::*;
use crate::ShapeIndex;
use crate::ext::docfile::gate::style_entries;
use crate::ext::docfile::tests::constant;
use crate::ext::docfile::tests::document;
use crate::ext::docfile::tests::groups_of;
use crate::ext::docfile::tests::native_page;
use crate::ext::docfile::tests::page_of_groups;
use crate::ext::docfile::tests::planned;
use crate::ext::docfile::tests::refused_for;
use crate::ext::docfile::tests::sheet_with;
use crate::ext::docfile::tests::with_master;
use crate::write::Structure;
use diacraft_doc::SharedVec;
use diacraft_doc::cells_of;
use diacraft_doc::{CellName, Page};

/// The markup after a save has the style sheets the model added last, each as an empty common style gives it (its links, the name R11 writes, and
/// no cell: the sheet is the document file's), after the file's own, which stay as they were.
#[test]
fn the_native_markup_after_a_save_has_the_style_sheets_added_last_as_empty_common_styles() {
    let style = |id: u32, name: &str, link: u32| {
        let sheet = Sheet {
            links: diacraft_doc::Links { line: Some(link), fill: Some(link), text: Some(link) },
            cells: cells_of([(CellName::new("ThemeIndex"), constant("65534"))]),
            ..Sheet::default()
        };
        Arc::new(diacraft_doc::Style {
            id,
            name: Some(Arc::from(name)),
            name_u: Some(Arc::from(name)),
            sheet: Arc::new(sheet),
            ..diacraft_doc::Style::default()
        })
    };
    let native = Native {
        sheet: Arc::default(),
        pages: Vec::new(),
        styles: vec![NativeStyle { name: Some(Arc::from("No Style")), name_u: Some(Arc::from("No Style")), sheet: Arc::default() }],
        ..Native::default()
    };
    let mut doc = Document::empty();
    doc.styles = diacraft_doc::SharedVec::from_vec(vec![style(0, "No Style", 0), style(1, "My Theme", 0), style(2, "Next", 1)]);
    let after = native.after(&doc, &Structure::identity(doc.pages.len()), &crate::write::Entries::default());
    assert_eq!(after.styles.len(), 3);
    assert_eq!(after.styles[0].name_u.as_deref(), Some("No Style"), "the file's own is as it was");
    assert_eq!(after.styles[1].name_u.as_deref(), Some("My_20_Theme"), "a new one is held by the name R11 writes");
    assert_eq!(after.styles[2].name_u.as_deref(), Some("Next"));
    assert_eq!(after.styles[1].sheet.links, doc.styles.get(1).unwrap().sheet.links);
    assert_eq!(
        after.styles[2].sheet.links,
        diacraft_doc::Links { line: Some(1), fill: Some(1), text: Some(1) },
        "the links of an empty common style with a parent"
    );
    assert!(after.styles[1].sheet.cells.is_empty() && after.styles[2].sheet.cells.is_empty(), "and no cell: the document file carries them");
    // What the entries of the document file then say is the whole sheet of each new style, under the name R11 writes, and the NameU where it is another.
    let entries = style_entries(&doc, &after, &mut Gate::none()).unwrap();
    // (The root has an entry of its own, keyed by `root="1"`, where the model's root says more than the package's: the model writer's. A save into a file never gets here with one, its plan
    // refuses a change of the root.)
    let names: Vec<(Option<&str>, Option<&str>)> =
        entries.iter().filter(|e| e.attr("root").is_none()).map(|e| (e.attr("name"), e.attr("name-u"))).collect();
    assert_eq!(names, [(Some("My_20_Theme"), Some("My Theme")), (Some("Next"), None)]);
    assert_eq!(entries.iter().filter(|e| e.attr("root").is_some()).count(), 1, "the root's sheet differs from the package's here, and is carried");
}

/// A page is an entry of the file when what the model holds differs from the markup's by a cell it has, by a cell it lacks, by its id or by its universal name,
/// and is none when it holds nothing the markup does not.
#[test]
fn a_page_is_an_entry_for_a_cell_it_has_or_lacks_for_its_id_or_universal_name_and_for_nothing_else() {
    let native =
        Native { sheet: Arc::default(), pages: vec![native_page(1, sheet_with(&[("PageWidth", "1")]))], styles: Vec::new(), ..Native::default() };
    let entries = |doc: &Document| small(doc, &native, &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap();
    assert!(entries(&document(1, None, sheet_with(&[("PageWidth", "1")]))).is_empty(), "the same page is no entry");
    // A cell the markup lacks: an entry with the cell and no `gone`.
    let out = entries(&document(1, None, sheet_with(&[("PageWidth", "1"), ("UserCell", "2")])));
    assert_eq!(out.len(), 1);
    assert!(out[0].attr("gone").is_none() && out[0].elements().count() == 1, "{:?}", out[0]);
    // A cell the markup has that the model lacks: an entry with `gone` alone.
    let out = entries(&document(1, None, sheet_with(&[])));
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].attr("gone"), Some("c.PageWidth"));
    assert_eq!(out[0].elements().count(), 0, "{:?}", out[0]);
    // The id and the universal name: an entry with that attribute alone.
    let out = entries(&document(7, None, sheet_with(&[("PageWidth", "1")])));
    assert_eq!((out.len(), out[0].attr("id")), (1, Some("7")));
    let out = entries(&document(1, Some("U.1"), sheet_with(&[("PageWidth", "1")])));
    assert_eq!((out.len(), out[0].attr("name-u")), (1, Some("U.1")));
}

/// The index of a model whose shapes are numbered as a file's own are: the element of each shape is its `ID` (a group before its members, which the tests give consecutive `ID`s).
fn numbered_as_read(doc: &Document) -> ShapeIndex {
    let pages = doc
        .pages
        .iter()
        .enumerate()
        .map(|(at, page)| {
            let mut ordinals = std::collections::HashMap::new();
            let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().collect();
            while let Some(shape) = stack.pop() {
                ordinals.insert(shape.id, shape.id);
                stack.extend(shape.children.iter());
            }
            let high = ordinals.keys().copied().max().unwrap_or(0);
            crate::index::PageShapes::from_parts(crate::index::PageSource::Page(at), ordinals, Vec::new(), high, high)
        })
        .collect();
    ShapeIndex::from_pages(pages, crate::index::ReadCost::default())
}

/// The items of a tree: each element, each attribute and each text node of it, and the longest name or value of an attribute, with children of children.
#[test]
fn a_tree_is_measured_by_its_items_and_its_widest_attribute() {
    let el = |name: &str, attrs: &[(&str, &str)], children: Vec<Node>| El {
        name: name.to_owned(),
        attrs: attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
        children,
    };
    let tree = el(
        "a",
        &[("x", "12345"), ("yy", "1")],
        vec![
            Node::El(el("b", &[("z", "123456789")], vec![Node::El(el("d", &[], Vec::new()))])),
            Node::Text("text".to_owned()),
            Node::El(el("c", &[], Vec::new())),
        ],
    );
    // a: 1 + 2 attributes, a text node, b: 1 + 1 attribute, d: 1, c: 1.
    assert_eq!(measure(&tree), (9, 3 + 1 + 2 + 1 + 1, 3));
    assert_eq!(measure(&el("only", &[], Vec::new())), (0, 1, 1));
    assert_eq!(measure(&el("long", &[("a-name-of-eleven", "v")], Vec::new())), (16, 2, 1));
}

/// The file made holds the nodes the reader's trees may have and no more.
#[test]
fn a_file_of_the_most_nodes_is_written_and_one_node_more_is_refused() {
    let doc = with_master("m");
    let tree = tree(
        None,
        &doc,
        &Native::default().after(&doc, &Structure::identity(doc.pages.len()), &crate::write::Entries::default()),
        (&[], &[]),
        &mut Steps::new(u64::MAX),
        &mut Gate::none(),
    )
    .unwrap()
    .unwrap();
    let (_, nodes, _) = measure(&tree);
    let limits = crate::Limits { max_read_xml_nodes: nodes, ..crate::Limits::default() };
    let r = planned(&doc, None, &limits);
    assert!(matches!(r, Ok(Some(Change::Write(_)))), "{r:?}");
    let limits = crate::Limits { max_read_xml_nodes: nodes - 1, ..crate::Limits::default() };
    let r = planned(&doc, None, &limits);
    assert!(refused_for(&r, "more elements than the reader holds"), "{r:?}");
}

/// The most themes a file holds are written and one more is refused in words: the reader refuses a file of more.
#[test]
fn the_most_themes_are_written_and_one_more_is_refused() {
    let themes = |n: usize| {
        let mut doc = Document::empty();
        for k in 0..n {
            doc.themes.push(Arc::new(Theme { part: Arc::from(format!("t{k}").as_str()), bytes: Arc::from(vec![7u8; 3]), ..Theme::default() }));
        }
        doc
    };
    let limits = crate::Limits::default();
    let r = planned(&themes(MAX_THEMES), None, &limits);
    assert!(matches!(r, Ok(Some(Change::Write(_)))), "{:?}", r.map(|c| c.map(|_| ())));
    let r = planned(&themes(MAX_THEMES + 1), None, &limits);
    assert!(refused_for(&r, "more themes than DiaCraft's document file holds"), "{:?}", r.map(|c| c.map(|_| ())));
}

/// The file made is no more than 64 MiB: one of exactly that many bytes is written and one byte more is refused. The size is made by a theme of many bytes and a
/// part name of the length that is left over.
#[test]
fn a_file_made_of_the_most_bytes_is_written_and_one_byte_more_is_refused() {
    let theme = |bytes: usize, part: usize| {
        let mut doc = Document::empty();
        doc.themes.push(Arc::new(Theme { part: Arc::from("p".repeat(part).as_str()), bytes: Arc::from(vec![7u8; bytes]), ..Theme::default() }));
        doc
    };
    let limits = crate::Limits { max_write_bytes: u64::MAX, ..crate::Limits::default() };
    // What the file holds besides the text of the theme and the part's name: made by a theme of three bytes (four characters) and a part of one.
    let small = match planned(&theme(3, 1), None, &limits) {
        Ok(Some(Change::Write(b))) => b.len(),
        other => panic!("{other:?}"),
    };
    let fixed = small - 4 - 1;
    let bytes = 50_331_300usize;
    let text = 4 * bytes.div_ceil(3);
    let part = MOST_BYTES - fixed - text;
    assert!(part > 0 && part < 512 * 1024, "{part}");
    match planned(&theme(bytes, part), None, &limits) {
        Ok(Some(Change::Write(b))) => assert_eq!(b.len(), MOST_BYTES),
        other => panic!("a file of exactly the most is written: {:?}", other.map(|c| c.map(|_| ()))),
    }
    let r = planned(&theme(bytes, part + 1), None, &limits);
    assert!(refused_for(&r, "a document file of more than 64 MiB"), "{:?}", r.map(|c| c.map(|_| ())));
}

/// The file written has an entry with no key only when the file holds that entry already: a new one is refused in words, an unchanged one is kept, one that changed is
/// refused, and an entry with a key is written whenever it is wanted.
#[test]
fn an_entry_with_no_key_is_written_only_when_the_file_holds_it_already() {
    let native = |doc: &Document| {
        Native { sheet: Arc::default(), pages: vec![native_page(1, Arc::default())], styles: Vec::new(), ..Native::default() }.after(
            doc,
            &Structure::identity(doc.pages.len()),
            &crate::write::Entries::default(),
        )
    };
    let doc_of = |page: Page| {
        let mut doc = Document::empty();
        doc.pages = diacraft_doc::SharedVec::from_vec(vec![Arc::new(page)]);
        doc
    };
    let tree_of = |old: Option<&El>, doc: &Document| tree(old, doc, &native(doc), (&[], &[]), &mut Steps::new(u64::MAX), &mut Gate::none());
    // A group with a name and data: written, and the entry has no `nth`.
    let named = doc_of(page_of_groups(&[Some("A")], Some("1")));
    let written = tree_of(None, &named).unwrap().expect("a file for the entry");
    assert!(written.elements().all(|e| e.attr("nth").is_none()));
    // One with no name: refused when the file holds none, and kept when it holds the same entry.
    let unnamed = doc_of(page_of_groups(&[None], Some("1")));
    assert!(matches!(tree_of(None, &unnamed), Err(WriteError::Group { why: WORDS_UNKEYED_ENTRY, .. })));
    let held = El {
        name: format!("{}:document", body::P),
        attrs: vec![(format!("xmlns:{}", body::P), names::URN.to_owned())],
        children: groups_of(unnamed.pages.get(0).unwrap(), 1, &mut Steps::new(u64::MAX)).into_iter().map(Node::El).collect(),
    };
    assert!(tree_of(Some(&held), &unnamed).unwrap().is_some(), "the entry the file holds is kept");
    let changed = doc_of(page_of_groups(&[None], Some("2")));
    assert!(matches!(tree_of(Some(&held), &changed), Err(WriteError::Group { why: WORDS_UNKEYED_ENTRY, .. })), "an entry that changed is a new one");
    // No data and nothing to keep: no entry, and nothing is refused.
    let none = tree_of(None, &doc_of(page_of_groups(&[None], None))).unwrap();
    assert!(none.is_none_or(|t| t.elements().all(|e| !e.name.ends_with(":group"))), "no entry for a group that holds nothing");
    // A group with a name of its own and no connection points has an entry that says so; one with no key has none for that alone (above), and is not refused.
    let named = tree_of(None, &doc_of(page_of_groups(&[Some("A")], None))).unwrap().expect("a file for the entry");
    let entries: Vec<Option<&str>> = named.elements().filter(|e| e.name.ends_with(":group")).map(|e| e.attr("gone")).collect();
    assert_eq!(entries, [Some("s.Connection._")]);
}

/// The item of a group's VSDX data is paired with the group's `ID`, as the group's entry is, and comes
/// before it; **an item is never among the entries whose data the markup gives** ([`from_markup`]), so [`tree`] writes it where it leaves the group's entry out. A group with
/// no name, unchanged since the read, that holds data the markup gives (the drawing as read is the drawing) and carries VSDX data of its own.
#[test]
fn the_item_of_an_unnamed_group_is_paired_with_its_id_and_never_left_out_as_the_markups() {
    let mut page = page_of_groups(&[None], Some("1"));
    Arc::make_mut(page.shapes.get_mut(0).unwrap()).raw = diacraft_doc::RawAttrs::from_pairs([("UniqueID", "{G}")]);
    let mut doc = Document::empty();
    doc.pages = diacraft_doc::SharedVec::from_vec(vec![Arc::new(page)]);
    let made = group_entries_of(doc.pages.get(0).unwrap(), 1, &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap();
    let kinds: Vec<(u32, &str, Option<&str>, Option<&str>)> =
        made.iter().map(|(id, e)| (*id, e.name.rsplit(':').next().unwrap_or_default(), e.attr("of"), e.attr("nth"))).collect();
    assert_eq!(
        kinds,
        [(10, crate::ext::items::ITEM, Some("group"), Some("1")), (10, "group", None, Some("1"))],
        "the item, then the entry, each with the group's ID"
    );
    // The drawing as read is this one: the group's entry is the markup's own, and the item is not.
    let (st, index) = (Structure::identity(doc.pages.len()), numbered_as_read(&doc));
    let elements = Elements { st: &st, held: &index, fresh: &index };
    let markup = from_markup(&doc, &doc, &elements, None, &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap();
    let names: Vec<&str> = markup.iter().map(|(e, _)| e.name.rsplit(':').next().unwrap_or_default()).collect();
    assert_eq!(names, ["group"], "only the group's entry is the markup's: {markup:?}");
    // The file: the item, and no entry for the group; nothing refused.
    let native = Native { sheet: Arc::default(), pages: vec![native_page(1, Arc::default())], styles: Vec::new(), ..Native::default() }.after(
        &doc,
        &Structure::identity(doc.pages.len()),
        &crate::write::Entries::default(),
    );
    let written = tree(None, &doc, &native, (&markup, &[]), &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap().expect("a file for the item");
    let items: Vec<&El> =
        written.elements().filter(|e| e.name.ends_with(&format!(":{}", crate::ext::items::ITEM)) && e.attr("of") == Some("group")).collect();
    assert_eq!(items.len(), 1, "the group's item is written: {written:?}");
    assert_eq!((items[0].attr("name"), items[0].attr("nth")), (Some(""), Some("1")), "keyed by its place among the groups with no name");
    assert!(written.elements().all(|e| !e.name.ends_with(":group")), "the group's entry is left out: {written:?}");
    // The item is no `group` entry whatever the markup holds: a markup list that has the item itself leaves it in the file.
    let with_item: Vec<(El, bool)> = made.into_iter().map(|(_, e)| (e, false)).collect();
    let written = tree(None, &doc, &native, (&with_item, &[]), &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap().expect("a file for the item");
    assert_eq!(written.elements().filter(|e| e.attr("of") == Some("group")).count(), 1, "the item is written");
}

/// An index of one page whose shapes are in the elements `pairs` say: `(ID, element)`.
fn index_of(pairs: &[(u32, u32)]) -> ShapeIndex {
    let ordinals: std::collections::HashMap<u32, u32> = pairs.iter().copied().collect();
    let high = pairs.iter().map(|(_, element)| *element).max().unwrap_or(0);
    let page = crate::index::PageShapes::from_parts(crate::index::PageSource::Page(0), ordinals, Vec::new(), high, high);
    ShapeIndex::from_pages(vec![page], crate::index::ReadCost::default())
}

/// The group of the model is the group of the file read again by the element it is in, and never by its `ID`. A shape put last since the file was read changes
/// the `ID`s the reader gives the shapes after it, so the group the model knows as 10 is the one the file read again numbers 3: its entry is the markup's own when it is the same,
/// and no entry of another element is the group's (a group the model added has no element at all).
#[test]
fn a_group_is_the_files_by_the_element_it_is_in_and_not_by_its_id() {
    let page_of = |id: u32| {
        let mut page = page_of_groups(&[None], Some("1"));
        Arc::make_mut(page.shapes.get_mut(0).unwrap()).id = id;
        page
    };
    let doc_of = |page: Page| {
        let mut doc = Document::empty();
        doc.pages = SharedVec::from_vec(vec![Arc::new(page)]);
        doc
    };
    let (doc, base) = (doc_of(page_of(10)), doc_of(page_of(3)));
    let st = Structure::identity(1);
    let markup = |held: &ShapeIndex, fresh: &ShapeIndex| {
        let elements = Elements { st: &st, held, fresh };
        from_markup(&doc, &base, &elements, None, &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap().len()
    };
    // The model's 10 and the file's 3 are the fifth element of the page: one group.
    assert_eq!(markup(&index_of(&[(10, 5)]), &index_of(&[(3, 5)])), 1, "the same element is the same group, whatever its ID");
    // The same `ID` in both, in other elements: not the same group.
    assert_eq!(markup(&index_of(&[(10, 5)]), &index_of(&[(10, 6)])), 0, "the same ID in another element is another group");
    // A group the model has and the file lacks.
    assert_eq!(markup(&index_of(&[]), &index_of(&[(3, 5)])), 0, "a group with no element in the file is new");
    assert_eq!(markup(&index_of(&[(10, 5)]), &index_of(&[])), 0, "and a group of the model the file reads no group of is another");
    // A page of the model that the file lacks has no group of the file.
    let none = Structure { matched: vec![None], ..Structure::default() };
    let (held, fresh) = (index_of(&[(10, 5)]), index_of(&[(3, 5)]));
    let elements = Elements { st: &none, held: &held, fresh: &fresh };
    let made = from_markup(&doc, &base, &elements, None, &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap();
    assert!(made.is_empty(), "a page the file lacks holds no group of the file");
}

/// The survivors of the mutation run: the check of the entries with no key costs a step and one more for each entry the file holds already, for each
/// such entry the save would write, charged before it is looked at, and the check stops at the room.
#[test]
fn the_check_of_the_entries_with_no_key_costs_a_step_for_each_with_the_entries_the_file_holds() {
    let doc = {
        let mut doc = Document::empty();
        doc.pages = diacraft_doc::SharedVec::from_vec(vec![Arc::new(page_of_groups(&[None, None], Some("1")))]);
        doc
    };
    let native = Native { sheet: Arc::default(), pages: vec![native_page(1, Arc::default())], styles: Vec::new(), ..Native::default() }.after(
        &doc,
        &Structure::identity(doc.pages.len()),
        &crate::write::Entries::default(),
    );
    let held = El {
        name: format!("{}:document", body::P),
        attrs: vec![(format!("xmlns:{}", body::P), names::URN.to_owned())],
        children: groups_of(doc.pages.get(0).unwrap(), 1, &mut Steps::new(u64::MAX)).into_iter().map(Node::El).collect(),
    };
    assert_eq!(held.elements().count(), 2, "two entries with no key are held");
    let mut base = Steps::new(u64::MAX);
    children(&doc, &native, &mut base, &mut Gate::none()).unwrap();
    // Two entries wanted, two held: a step and the two held for each of the two.
    let mut all = Steps::new(u64::MAX);
    assert!(tree(Some(&held), &doc, &native, (&[], &[]), &mut all, &mut Gate::none()).unwrap().is_some());
    assert_eq!(all.used(), base.used() + 2 * (1 + 2));
    // The room of the children and of the first entry and not of the second: refused in words and stays over.
    let mut short = Steps::new(base.used() + 3 + 2);
    assert_eq!(tree(Some(&held), &doc, &native, (&[], &[]), &mut short, &mut Gate::none()), Err(WriteError::Unsupported(WORDS_STEPS)));
    assert!(short.over());
    let mut exact = Steps::new(base.used() + 6);
    assert!(tree(Some(&held), &doc, &native, (&[], &[]), &mut exact, &mut Gate::none()).unwrap().is_some(), "exactly the room is enough");
}
