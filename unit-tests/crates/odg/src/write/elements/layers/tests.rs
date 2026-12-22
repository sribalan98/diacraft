use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Value};

use super::*;
use crate::write::splice;

fn section(names: &[&str]) -> Section {
    let mut section = Section::new("Layer", None);
    for (ix, name) in names.iter().enumerate() {
        let mut row = Row { ix: Some(u32::try_from(ix).unwrap_or(u32::MAX)), ..Row::default() };
        row.cells.insert(CellName::new("Name"), Cell::constant(Value::from_text(name)));
        section.rows.push(Arc::new(row));
    }
    section
}

fn sheet(names: &[&str], member: Option<&str>) -> Sheet {
    let mut sheet = Sheet::default();
    if !names.is_empty() {
        sheet.sections.push(Arc::new(section(names)));
    }
    if let Some(member) = member {
        sheet.cells.insert(CellName::new("LayerMember"), Cell::constant(Value::from_text(member)));
    }
    sheet
}

/// The layer of a shape on `member`, on a page whose markup has the rows `markup` and whose model has `model`; and the steps the maps took.
fn of(markup: &[&str], model: &[&str], member: Option<&str>) -> (Layer, u64) {
    let mut work = WriteWork { memory_room: u64::MAX, memory_cap: u64::MAX, ..WriteWork::default() };
    let markup = (!markup.is_empty()).then(|| section(markup));
    let layers = PageLayers::of(markup.as_ref(), &sheet(model, None), &[], &mut work).unwrap();
    (layers.of_shape(&sheet(&[], member)), work.order_steps)
}

fn on(name: &str, row: Option<u32>) -> Layer {
    Layer { name: name.to_owned(), row }
}

#[test]
fn the_first_number_of_the_members_names_a_row_of_the_model_and_the_name_is_written_where_the_markup_has_it() {
    let page = ["Notes", "Other", "Notes"];
    assert_eq!(of(&page, &page, Some("0")).0, on("Notes", Some(0)));
    assert_eq!(of(&page, &page, Some("1")).0, on("Other", Some(1)));
    assert_eq!(of(&page, &page, Some(" 1 ;0")).0, on("Other", Some(1)), "the first of two, with its white space");
    // A row that shares its name with an earlier one is read back as that one.
    assert_eq!(of(&page, &page, Some("2")).0, on("Notes", Some(0)));
}

/// The markup says `Notes` and `Other`, and the model's rows are others: the name is written only where the markup's row has the model's name.
#[test]
fn a_name_the_markups_row_does_not_have_is_not_written_whatever_the_model_s_row_says() {
    let markup = ["Notes", "Other"];
    // Row 0 renamed in the model.
    assert_eq!(of(&markup, &["Comments", "Other"], Some("0")).0, on(DEFAULT_LAYER, None));
    assert_eq!(of(&markup, &["Comments", "Other"], Some("1")).0, on("Other", Some(1)), "a row nothing changed");
    // The rows in another order: `Other` is the markup's row 1 and the model's row 0.
    assert_eq!(of(&markup, &["Other", "Notes"], Some("0")).0, on(DEFAULT_LAYER, None));
    assert_eq!(of(&markup, &["Other", "Notes"], Some("1")).0, on(DEFAULT_LAYER, None));
    // A page whose model has more rows than the markup.
    assert_eq!(of(&markup, &["Notes", "Other", "Third"], Some("2")).0, on(DEFAULT_LAYER, None));
    // A page whose markup has no layer set with a row: nothing is resolved.
    assert_eq!(of(&[], &["Notes"], Some("0")).0, on(DEFAULT_LAYER, None));
    // The model's row is the markup's: a row the markup has once.
    assert_eq!(of(&markup, &markup, Some("0")).0, on("Notes", Some(0)));
}

/// The row the reader gives a name back as is the **markup's** first row of it, not the model's. The markup has `Notes` twice and the model's row 0 is renamed, so the
/// model's first row of `Notes` is row 1 and the markup's is row 0: a shape on the model's row 1 is written under `Notes` and reads back as row 0 (and so is carried).
#[test]
fn the_row_a_name_reads_back_as_is_the_first_of_the_markups_rows_and_not_the_models() {
    assert_eq!(of(&["Notes", "Notes"], &["Comments", "Notes"], Some("1")).0, on("Notes", Some(0)));
    // The model's rows the other way round: its first `Notes` is row 0 and the markup's is row 1's name too; the shape on the model's row 1 is the markup's row 1.
    assert_eq!(of(&["Other", "Notes", "Notes"], &["Notes", "Other", "Notes"], Some("2")).0, on("Notes", Some(1)));
    assert_eq!(of(&["Notes", "Notes"], &["Notes", "Notes"], Some("1")).0, on("Notes", Some(0)));
}

#[test]
fn a_shape_on_no_layer_or_on_one_the_page_has_not_or_one_that_cannot_be_written_is_on_layout() {
    let page = ["Notes", "", "a\u{1}b", "c\rd"];
    for member in [None, Some(""), Some("x"), Some(";0"), Some("-1"), Some("4"), Some("4294967296"), Some("1"), Some("2"), Some("3")] {
        assert_eq!(of(&page, &page, member).0, on(DEFAULT_LAYER, None), "{member:?}");
    }
    // No `Layer` section at all.
    assert_eq!(of(&[], &[], Some("0")).0, on(DEFAULT_LAYER, None));
}

/// A layer of LibreOffice's is no row of the markup (the reader makes none), so a name of one is never the markup's row's name for a model row of another
/// name; where a markup (another program's) does hold one, the name is written and no row is read back.
#[test]
fn a_layer_named_as_one_of_libreoffice_s_has_a_name_and_no_row_to_be_read_back_as() {
    for producer in PRODUCER_LAYERS {
        assert_eq!(of(&["Notes"], &[producer], Some("0")).0, on(DEFAULT_LAYER, None), "{producer}");
        assert_eq!(of(&[producer], &[producer], Some("0")).0, on(producer, None), "{producer}");
    }
}

#[test]
fn the_rows_of_the_markup_and_of_the_model_are_the_steps_of_the_maps() {
    assert_eq!(of(&["a", "b", "c", "d"], &["a", "b"], None).1, 6);
    assert_eq!(of(&[], &[], None).1, 0);
}

/// A page of the model whose `Layer` rows are named `names`, as a document of one page.
fn doc_of(names: &[String]) -> diacraft_doc::Document {
    let mut section = Section::new("Layer", None);
    for (ix, name) in names.iter().enumerate() {
        let mut row = Row { ix: Some(u32::try_from(ix).unwrap_or(u32::MAX)), ..Row::default() };
        row.cells.insert(CellName::new("Name"), Cell::constant(Value::from_text(name)));
        section.rows.push(Arc::new(row));
    }
    let mut doc = diacraft_doc::Document::new_blank();
    if let Some(page) = doc.pages.get_mut(0) {
        Arc::make_mut(&mut Arc::make_mut(page).sheet).sections.push(Arc::new(section));
    }
    doc
}

/// The security scan's finding: the names a save keeps of the layers it adds, and the markup it makes of them, are charged to the memory a save may hold
/// **before** they are kept or made, by their bytes and not only by a count: a name of 64 MB of characters that grow when escaped (`"` to `&quot;`, `&` to `&amp;`) and
/// 100,000 layers are each refused in words when the room is short, and with room, what is held (the names' bytes, the text's capacity) is at or under the charge.
#[test]
fn the_layers_a_save_adds_are_charged_by_their_bytes_before_they_are_kept_or_written() {
    let huge: String = "\"&".repeat(32 * 1024 * 1024);
    let many: Vec<String> = (0..100_000u32).map(|n| format!("L{n}")).collect();
    let limits = crate::limits::Limits::default();
    for (what, names) in [("a name of 64 MB", vec![huge.clone()]), ("100,000 layers", many.clone())] {
        let doc = doc_of(&names);
        let kept_bytes: u64 = names.iter().map(|n| n.len() as u64).sum();
        // Short of room: refused in words, and nothing is kept.
        let mut work = WriteWork { memory_room: kept_bytes / 2, memory_cap: kept_bytes / 2, step_cap: u64::MAX, ..WriteWork::default() };
        let sections: Vec<&Section> = doc.pages.iter().filter_map(|p| p.sheet.section(&SectionKey::new("Layer", None)).map(|s| &**s)).collect();
        match new_layers(&sections, &HashSet::new(), &mut work) {
            Err(WriteError::Limit { what: words, .. }) => assert!(words.contains("layers"), "{what}: {words}"),
            other => panic!("{what}: the names were kept without the room for them: {:?}", other.map(|l| l.len())),
        }
        // With room: the names are kept, and charged at least their bytes.
        let room = 4 * 1024 * 1024 * 1024u64;
        let mut work = WriteWork { memory_room: room, memory_cap: room, step_cap: u64::MAX, ..WriteWork::default() };
        let added = new_layers(&sections, &HashSet::new(), &mut work).unwrap();
        assert_eq!(added.len(), names.len(), "{what}");
        let charged = room - work.memory_room;
        assert!(charged >= kept_bytes, "{what}: {kept_bytes} bytes of names kept for a charge of {charged}");
        // The markup: its bytes are what is charged, and the text holds no more.
        let escaped: u64 = names.iter().map(|n| splice::escaped_len(n, b'"')).sum();
        let mut short =
            WriteWork { memory_room: escaped / 2, memory_cap: escaped / 2, step_cap: u64::MAX, byte_cap: u64::MAX, ..WriteWork::default() };
        let big = crate::limits::Limits { max_write_attributes: usize::MAX, ..limits.clone() };
        match layers_text("draw", "", ("", ""), &added, &mut short, &big) {
            Err(WriteError::Limit { what: words, .. }) => assert!(words.contains("layers"), "{what}: {words}"),
            other => panic!("{what}: the markup was made without the room for it: {:?}", other.map(|t| t.len())),
        }
        let mut work = WriteWork { memory_room: room, memory_cap: room, step_cap: u64::MAX, byte_cap: u64::MAX, ..WriteWork::default() };
        let text = layers_text("draw", "", ("", ""), &added, &mut work, &big).unwrap();
        let charged = room - work.memory_room;
        assert!(text.capacity() as u64 <= charged, "{what}: a text of {} bytes held for a charge of {charged}", text.capacity());
        assert!(text.len() as u64 > escaped, "{what}: the names are in it, escaped");
    }
}

/// The row that decides is the last that changed, and none when none did; checked against the plain reading over every list of up to four rows of two
/// kinds of flags.
#[test]
fn the_row_that_decides_is_the_last_that_changed() {
    let kinds: [Flags; 2] = [(true, true, false), (false, true, true)];
    for n in 0..=4u32 {
        for bits in 0..(1u32 << (2 * n)) {
            let pick = |at: u32| kinds[((bits >> at) & 1) as usize];
            let rows: Vec<(Flags, Flags)> = (0..n).map(|i| (pick(2 * i), pick(2 * i + 1))).collect();
            let plain = (0..rows.len()).rev().find(|i| rows[*i].0 != rows[*i].1);
            assert_eq!(deciding(&rows), plain, "{rows:?}");
        }
    }
    assert_eq!(deciding(&[]), None);
}

/// A `Layer` section of rows `(name, visible, print, lock)`.
fn flagged(rows: &[(&str, bool, bool, bool)]) -> Section {
    let mut section = Section::new("Layer", None);
    for (ix, (name, visible, print, lock)) in rows.iter().enumerate() {
        section.rows.push(Arc::new(crate::read::document::layers::layer_row(u32::try_from(ix).unwrap(), name, *visible, *print, *lock)));
    }
    section
}

/// In the splice writer: a row is changed when it is not what its page had when the drawing was read (a page's rows that ride in DiaCraft's document file are no
/// change); the last page that changed a layer decides, and a layer whose deciding row says what the set says is not written.
#[test]
fn a_layers_flags_are_the_last_changed_rows_and_a_carried_row_is_no_change() {
    let mut work = WriteWork { memory_room: u64::MAX, memory_cap: u64::MAX, step_cap: u64::MAX, ..WriteWork::default() };
    let set = flagged(&[("Notes", false, true, false), ("Pins", true, true, false)]);
    let as_read = set.clone();
    let names = |out: Vec<NewLayer>| out.into_iter().map(|l| (l.name, l.visible, l.print, l.protected)).collect::<Vec<_>>();
    // Page 1 as read, page 2 shows Notes: page 2's.
    let shown = flagged(&[("Notes", true, true, false), ("Pins", true, true, false)]);
    let out = reflagged(&[(&set, Some(&as_read)), (&shown, Some(&as_read))], Some(&set), &mut work).unwrap();
    assert_eq!(names(out), [("Notes".to_owned(), true, true, false)]);
    // Both changed Pins: the later page's.
    let locked = flagged(&[("Notes", false, true, false), ("Pins", true, true, true)]);
    let hidden = flagged(&[("Notes", false, true, false), ("Pins", false, true, false)]);
    let out = reflagged(&[(&locked, Some(&as_read)), (&hidden, Some(&as_read))], Some(&set), &mut work).unwrap();
    assert_eq!(names(out), [("Pins".to_owned(), false, true, false)]);
    // Page 2 carries rows of its own that it had when read: no change, nothing written.
    let out = reflagged(&[(&set, Some(&as_read)), (&shown, Some(&shown))], Some(&set), &mut work).unwrap();
    assert!(out.is_empty(), "{:?}", names(out));
    // A page that changed back to what the set says: nothing to write.
    let out = reflagged(&[(&set, Some(&shown))], Some(&set), &mut work).unwrap();
    assert!(out.is_empty(), "{:?}", names(out));
    // A page the save adds is judged against the set.
    let out = reflagged(&[(&set, Some(&as_read)), (&shown, None)], Some(&set), &mut work).unwrap();
    assert_eq!(names(out), [("Notes".to_owned(), true, true, false)]);
}

#[test]
fn the_maps_are_charged_to_the_memory_a_save_may_hold_before_they_are_made() {
    let markup = section(&["Notes", "Other"]);
    let model = sheet(&["Notes", "Other"], None);
    let held = 2 * (ROW_BYTES * 2 + 2 * (5 + 5));
    let mut work = WriteWork { memory_room: held, memory_cap: held, ..WriteWork::default() };
    assert!(PageLayers::of(Some(&markup), &model, &[], &mut work).is_ok());
    assert_eq!((work.memory_room, work.order_steps), (0, 4), "the room is spent, one step for each row of each");
    // One byte less is refused, and nothing is made (no step is taken for the second map).
    let mut work = WriteWork { memory_room: held - 1, memory_cap: held, ..WriteWork::default() };
    assert!(matches!(PageLayers::of(Some(&markup), &model, &[], &mut work), Err(WriteError::Limit { .. })));
    assert_eq!(work.order_steps, 2, "the markup's map was made, and the model's was refused before it was");
}
