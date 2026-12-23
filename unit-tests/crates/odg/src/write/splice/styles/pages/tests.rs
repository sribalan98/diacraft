use super::super::super::styles::pages::*;

#[test]
fn a_plan_says_where_the_edit_goes_and_a_split_names_its_copies() {
    let split = Split { master: "Default_2".into(), display: "Default 2".into(), layout: "PM2".into() };
    let plan =
        PagePlan { scan_page: Some(1), made_page: 1, master: "Default".into(), layout: "PM1".into(), split: Some(split.clone()), ops: Vec::new() };
    assert_eq!(plan.split.as_ref(), Some(&split));
    assert_eq!(refuse("x"), WriteError::Unsupported("x"));
}

fn named(name: &str) -> ScanPage {
    ScanPage { name: Some(name.to_owned()), display: Some(name.to_owned()), ..ScanPage::default() }
}

/// The copy of a master page is named for the lowest number from 2 that no master page has after its name, each copy goes on from the one before, and the layout of
/// each is the next free name in its prefix.
#[test]
fn the_name_of_a_copy_of_a_master_page_is_the_lowest_number_from_2_in_no_name_and_each_copy_goes_on() {
    let mut scan = super::super::super::super::markup::scan::Scan::default();
    for name in ["Default", "Default_2", "Default_4", "Other_3"] {
        scan.pages.push(named(name));
    }
    let mut work = WriteWork::default();
    let mut namer = Namer::of(&scan, &mut work).unwrap();
    assert_eq!(work.master_name_tries, 4, "each name looked at once");
    let master = named("Default");
    let first = namer.copy("Default", &master, &mut work).unwrap();
    assert_eq!((first.master.as_str(), first.display.as_str()), ("Default_3", "Default 3"));
    let second = namer.copy("Default", &master, &mut work).unwrap();
    assert_eq!((second.master.as_str(), second.display.as_str()), ("Default_5", "Default 5"), "4 is in use, and the cursor goes on from 3");
    assert_ne!(first.layout, second.layout);
    assert!(first.layout.starts_with("PM") && second.layout.starts_with("PM"));
    // Another master page's copies are numbered apart, from 2 again, and a display name that is none is the name.
    let other = namer.copy("Other", &ScanPage { name: Some("Other".into()), ..ScanPage::default() }, &mut work).unwrap();
    assert_eq!((other.master.as_str(), other.display.as_str()), ("Other_2", "Other 2"));
    // A copy whose name a master page already has, under no number the names found hold, is refused.
    let mut scan = super::super::super::super::markup::scan::Scan::default();
    scan.pages.push(named("Default"));
    let mut namer = Namer::of(&scan, &mut work).unwrap();
    namer.taken.insert("Default_2".to_owned());
    assert!(matches!(namer.copy("Default", &named("Default"), &mut work), Err(WriteError::Unsupported(w)) if w.contains("repeat")));
}

/// The layout cells of two pages make one key when each cell is the same number in the same unit, and two when one is another number, another unit or missing; a cell with
/// a formula counts as its value, and one with no value has no key.
#[test]
fn two_pages_have_one_layout_key_only_when_their_seven_cells_are_the_same() {
    use diacraft_doc::{Cell, CellName, Sheet, Value};
    let sheet = |cells: &[(&str, &str, Option<&str>)]| {
        let mut s = Sheet::default();
        for (name, value, unit) in cells {
            let mut cell = Cell::constant(Value::from_text(value));
            if let Some(unit) = unit {
                cell = cell.with_unit(unit);
            }
            s.cells.insert(CellName::new(name), cell);
        }
        s
    };
    let base = [("PageWidth", "11", Some("IN")), ("PageHeight", "8.5", Some("IN")), ("PageLeftMargin", "0", Some("IN"))];
    let key = |cells: &[(&str, &str, Option<&str>)]| layout_key(&sheet(cells)).unwrap();
    assert_eq!(key(&base), key(&base));
    assert_ne!(key(&base), key(&[("PageWidth", "12", Some("IN")), base[1], base[2]]), "another number");
    assert_ne!(key(&base), key(&[("PageWidth", "11", Some("CM")), base[1], base[2]]), "another unit");
    assert_ne!(key(&base), key(&[base[0], base[1]]), "a margin missing");
    assert_ne!(key(&base), key(&[base[0], base[1], ("PageRightMargin", "0", Some("IN"))]), "another cell");
    assert_eq!(key(&base), key(&[base[2], base[0], base[1]]), "the cells are taken in the order of the layout, whatever order they were put in");
    // A cell that is not a layout cell is no part of the key.
    assert_eq!(key(&base), key(&[base[0], base[1], base[2], ("DrawingScale", "5", None)]));
    let mut formula = sheet(&base);
    formula.cells.insert(CellName::new("PageWidth"), Cell::read(Some("1+10"), Some("11"), Some("IN"), None, &mut 100));
    assert_eq!(
        layout_key(&formula).unwrap(),
        key(&base),
        "a formula counts as what it came to: the page's entry in DiaCraft's data holds the formula"
    );
    formula.cells.insert(CellName::new("PageWidth"), Cell::read(Some("1+10"), None, Some("IN"), None, &mut 100));
    assert!(layout_key(&formula).is_err(), "a cell with no value has none a layout can say");
}
