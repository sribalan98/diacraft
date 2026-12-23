use crate::draw::remap::may_name_by_id;

use super::*;

pub(super) fn names(pages: &[(u32, &str, Option<&str>)]) -> PageNames {
    let (mut any, mut universal) = (HashMap::new(), HashMap::new());
    for (id, name, name_u) in pages {
        if let Some(n) = name_u {
            any.entry(Arc::from(*n)).or_insert(*id);
            universal.entry(Arc::from(*n)).or_insert(*id);
        }
        any.entry(Arc::from(*name)).or_insert(*id);
    }
    PageNames { any, universal }
}

/// The changed shapes of one level, each its old name and `ID` and the ones it has now, each the first holder of its name.
pub(super) fn level(changed: &[(&str, u32, &str, u32)]) -> Level {
    let mut level = Level::default();
    for (old, was, now, id) in changed {
        level.add(Arc::from(*old), *was, Arc::from(*now), *id, true);
    }
    level
}

#[test]
fn a_page_qualified_sheet_reference_is_found_with_its_page_and_strings_and_quoted_names_are_not() {
    let refs = |s: &str| page_sheet_refs(s).into_iter().map(|(i, a, e, id)| (i, s.get(a..e).unwrap().to_owned(), id)).collect::<Vec<_>>();
    assert_eq!(refs("Pages[Page-1]!Sheet.12!Width"), [(Index::Name("Page-1".into()), "12".to_owned(), 12)]);
    assert_eq!(
        refs("pages['Page 1']!sheet.3!PinX+Pages[2]!Sheet.4!PinY"),
        [(Index::Name("Page 1".into()), "3".to_owned(), 3), (Index::Number(2), "4".to_owned(), 4)]
    );
    // A string, a reference with no sheet after the page, a page's own cell and a name that is no `Sheet.<id>`.
    assert!(refs("\"Pages[Page-1]!Sheet.12!Width\"").is_empty());
    assert!(refs("Pages[Page-1]!PageWidth").is_empty());
    assert!(refs("Pages[Page-1]!Process.12!Width").is_empty());
    assert!(refs("Pages[Page-1]!Sheet.!Width+Pages[Page-1]!Sheet.12345678901!Width").is_empty(), "no digits, or more than an ID holds");
}

#[test]
fn a_page_qualified_sheet_reference_is_read_with_blanks_and_before_a_call() {
    let refs = |s: &str| page_sheet_refs(s).into_iter().map(|(i, a, e, id)| (i, s.get(a..e).unwrap().to_owned(), id)).collect::<Vec<_>>();
    let found = [(Index::Name("Page-1".into()), "12".to_owned(), 12)];
    assert_eq!(refs("Pages[Page-1]! Sheet.12 !Width"), found);
    assert_eq!(refs("DEPENDSON(1,Pages[Page-1]!Sheet.12!SheetRef())"), found);
    assert!(refs("Pages[Page-1]!Data Sheet.12!Width").is_empty(), "a shape of that name, not shape 12");
}

#[test]
fn a_formula_of_the_page_names_the_new_ids_and_one_of_another_page_is_told_whether_it_names_them() {
    let pages = names(&[(1, "Page-1", Some("Page-1")), (2, "Two", Some("Page-2")), (7, "7", None)]);
    let map: HashMap<u32, u32> = [(3, 9)].into_iter().collect();
    let on = |src: &str| rewritten(src, 1, &map, &pages);
    assert_eq!(on("Sheet.3!Width*2").as_deref(), Some("Sheet.9!Width*2"));
    assert_eq!(on("Pages[Page-1]!Sheet.3!Width").as_deref(), Some("Pages[Page-1]!Sheet.9!Width"), "a formula of the page that names its own page");
    assert_eq!(on("Pages[Two]!Sheet.3!Width"), None, "another page's shape 3");
    assert_eq!(
        on("Sheet.4!Width+Sheet.3!Height+Pages[Page-1]!Sheet.3!PinX").as_deref(),
        Some("Sheet.4!Width+Sheet.9!Height+Pages[Page-1]!Sheet.9!PinX")
    );
    assert_eq!(on("\"Sheet.3!Width\"&Sheet.3!Width").as_deref(), Some("\"Sheet.3!Width\"&Sheet.9!Width"), "text in a string is kept");
    // On another page: only a `Pages[..]` that finds page 1, by its Name or its NameU, names the changed shape.
    let top = level(&[("Rectangle", 3, "Ellipse", 9)]);
    let names1 = |src: &str| names_changed(src, 1, &map, &pages, Some(&top));
    assert!(names1("Pages[Page-1]!Sheet.3!Width"));
    assert!(!names1("Sheet.3!Width"), "on another page `Sheet.3` is that page's shape");
    assert!(!names1("Pages[Two]!Sheet.3!Width") && !names1("Pages[Page-2]!Sheet.3!Width"), "page 2, by its Name and its NameU");
    assert!(!names1("Pages[Page-1]!Sheet.4!Width"), "a shape that was not changed");
    assert!(!names1("\"Pages[Page-1]!Sheet.3!Width\""), "text in a string");
    // A number in the brackets reads a page by its NameU alone: page 7's name is "7" and it has no NameU, so `Pages[7]` is none of these pages, and a quoted 7 is a name.
    assert!(!names_changed("Pages[7]!Sheet.3!Width", 7, &map, &pages, None));
    assert!(names_changed("Pages['7']!Sheet.3!Width", 7, &map, &pages, None));
    // By the name of a changed shape of the page's top level.
    assert!(names1("Pages[Page-1]!Rectangle!Width") && names1("Pages['Page-1']!'Rectangle'!Width"));
    assert!(names1("DEPENDSON(1,Pages[Page-1]!Rectangle!SheetRef())"), "a call names it as a reference to a cell does");
    assert!(!names1("Pages[Two]!Rectangle!Width") && !names1("Pages[Page-1]!Diamond!Width") && !names1("Rectangle!Width"));
}

#[test]
fn a_name_and_id_reference_follows_the_shape_of_that_name_and_id_or_else_the_one_so_named() {
    let pages = names(&[(1, "Page-1", Some("Page-1"))]);
    // "Door" 7 keeps its name and takes 12; "Rectangle" 3 takes the name "Ellipse"; the shape named "Gate.4" is `ID` 4; "Two Words" 8 keeps its name.
    let reached =
        level(&[("Door", 7, "Door", 12), ("Rectangle", 3, "Ellipse", 9), ("Gate.4", 4, "Ellipse.13", 13), ("Two Words", 8, "Two Words", 14)]);
    let on = |src: &str| renamed_refs(src, 1, &pages, Some(&reached), Some(&reached));
    assert_eq!(on("Door.7!Width*2").as_deref(), Some("Door.12!Width*2"));
    assert_eq!(on("'Two Words'.8!Width").as_deref(), Some("'Two Words'.14!Width"), "the name stays as written");
    assert_eq!(on("Rectangle.3!Width+Pages[Page-1]!Door.7!PinX").as_deref(), Some("Ellipse!Width+Pages[Page-1]!Door.12!PinX"));
    assert_eq!(on("Gate.4!Width").as_deref(), Some("Ellipse.13!Width"), "the shape so named, with that ID");
    assert_eq!(on("Door!Width+'Two Words'!Width"), None, "a name alone that stays");
    assert_eq!(on("Door.5!Width+Gate.5!Width+Sheet.7!Width"), None, "another ID, and `Sheet.<id>`");
    assert!(may_name_by_id("A.7!Width") && may_name_by_id("1+'A B'.12!Width"));
    assert!(may_name_by_id("'A-B.7'!Width") && may_name_by_id("A B.7 !Width") && !may_name_by_id("'A.7x'!Width"));
    assert!(!may_name_by_id("A!Width") && !may_name_by_id("Prop.Cost+7!") && !may_name_by_id(".!x"));
}

#[test]
fn a_whole_name_is_read_whatever_the_id_and_what_is_written_never_reads_another_shape() {
    let pages = names(&[(1, "Page-1", Some("Page-1"))]);
    // "Door" 7 keeps its name and takes 12; "Gate.99" (`ID` 4) keeps its name and takes 13; "Rectangle" 3 takes the name "Ellipse" and 9.
    let mut reached = level(&[("Door", 7, "Door", 12), ("Gate.99", 4, "Gate.99", 13), ("Rectangle", 3, "Ellipse", 9)]);
    let on = |reached: &Level, src: &str| renamed_refs(src, 1, &pages, Some(reached), Some(reached));
    assert_eq!(on(&reached, "Gate.99!Width"), None, "the whole name reads the shape whatever its `ID`");
    // Another shape that holds "Door.7" before the changed one is the shape `Door.7!` read, and it is not changed.
    reached.others.insert(Arc::from("Door.7"));
    assert_eq!(on(&reached, "Door.7!Width"), None);
    reached.others.clear();
    // Another shape that holds "Door.12" after the change: `Door.12!` would read it, so the shape is named by its `ID`.
    reached.after.insert(Arc::from("Door.12"), 40);
    assert_eq!(on(&reached, "Door.7!Width").as_deref(), Some("Sheet.12!Width"));
    // The name the shape takes is held by an earlier shape: the same.
    reached.after.insert(Arc::from("Ellipse"), 41);
    assert_eq!(on(&reached, "Rectangle.3!Width+Rectangle!Width").as_deref(), Some("Sheet.9!Width+Sheet.9!Width"));
    // A name the changed shape holds itself is no other shape.
    reached.after.insert(Arc::from("Ellipse"), 9);
    assert_eq!(on(&reached, "Rectangle!Width").as_deref(), Some("Ellipse!Width"));
}

/// A cell of shape `id` on page `page`.
fn cell_of(s: &crate::Session, page: u32, id: u32, name: &str) -> Cell {
    let d = s.document().unwrap();
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    d.shape(&at).unwrap().sheet.cell(name).unwrap().clone()
}

#[test]
fn a_formula_of_another_page_reading_an_unnamed_instance_becomes_its_value_when_change_shape_gives_it_a_new_id() {
    use crate::Session;
    use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
    use serde_json::json;

    let frame = |width: &str| {
        format!(
            r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/>{width}<Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#
        )
    };
    let master = shape_with(5, r#" Type="Shape""#, &frame(r#"<Cell N="Width" V="2"/>"#));
    let instance = shape_with(7, r#" Type="Shape" Master="1""#, &frame(r#"<Cell N="Width" V="2"/>"#));
    let other = shape_with(8, r#" NameU="Other" Name="Other" Type="Shape""#, &frame(r#"<Cell N="Width" V="3"/>"#));
    let reader = shape_with(9, r#" NameU="Reader" Name="Reader" Type="Shape""#, &frame(r#"<Cell N="Width" V="2" F="Pages[Page-1]!Disc.7!Width"/>"#));
    let kept = shape_with(10, r#" NameU="Kept" Name="Kept" Type="Shape""#, &frame(r#"<Cell N="Width" V="3" F="Pages[Page-1]!Other!Width"/>"#));
    let built = VsdxBuilder::new()
        .master(MasterSpec::new(1, "Disc").shapes(&master))
        .page(PageSpec::new(1, "Page-1").shapes(&format!("{instance}{other}")))
        .page(PageSpec::new(2, "Page-2").shapes(&format!("{reader}{kept}")))
        .build();
    let path = std::env::temp_dir().join(format!("diacraft-change-ids-instance-{}.vsdx", std::process::id()));
    std::fs::write(&path, &built).unwrap();
    let mut s = Session::isolated();
    s.execute("file.open", &json!({"path": path})).unwrap();
    let _ = std::fs::remove_file(&path);

    let before = cell_of(&s, 2, 9, "Width");
    assert_eq!(before.formula.text(), Some("Pages[Page-1]!Disc.7!Width"));
    assert_eq!(before.value.as_ref().and_then(diacraft_doc::Value::number), Some(2.0));

    let changed = s.execute("shape.change", &json!({"ids": [7], "master": "ellipse"})).unwrap();
    let now = changed["renumbered"][0]["now"].as_u64().unwrap();
    assert_ne!(now, 7, "{changed}");
    let after = cell_of(&s, 2, 9, "Width");
    assert_eq!(after.formula.text(), None, "the formula of the other page is gone");
    assert_eq!(after.value.as_ref().and_then(diacraft_doc::Value::number), Some(2.0), "the cell keeps its value as a constant");
    assert_eq!(cell_of(&s, 2, 10, "Width").formula.text(), Some("Pages[Page-1]!Other!Width"), "a formula that reads another shape is untouched");
    assert_eq!(cell_of(&s, 2, 10, "Width").value.as_ref().and_then(diacraft_doc::Value::number), Some(3.0));

    s.execute("edit.undo", &json!({})).unwrap();
    let undone = cell_of(&s, 2, 9, "Width");
    assert_eq!(undone.formula.text(), Some("Pages[Page-1]!Disc.7!Width"), "one undo gives the formula back");
    assert_eq!(undone.value.as_ref().and_then(diacraft_doc::Value::number), Some(2.0));
}

#[test]
fn a_page_is_named_by_its_name_u_before_an_earlier_pages_name() {
    // `Pages[X]` is page 2, whose `NameU` is X, though page 1 has X as its `Name`.
    let mut doc = Document::empty();
    for (id, name, name_u) in [(1, "X", "A"), (2, "B", "X")] {
        let mut page = Page::new(id, name);
        page.name_u = Some(Arc::from(name_u));
        doc.pages.push(Arc::new(page));
    }
    let names = PageNames::of(&doc);
    assert_eq!(names.page(&Index::Name("X".into())), Some(2));
    assert_eq!(names.page(&Index::Name("A".into())), Some(1));
    assert_eq!(names.page(&Index::Name("B".into())), Some(2));
}
