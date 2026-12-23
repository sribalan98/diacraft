//! A saved `.drawio` keeps the page's stacking: where writing layer by layer would hide a shape under one that it lies over, the page has as many layer cells as it needs
//! (vectors).

use diacraft_doc::{Document, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::draw::DrawioSave;
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::io::across::drawio_lost_in_a_trip::drawing_order;
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, boxed, cell, letter, one_page, rect, reopen, save};
use crate::run;

/// `page` with the layer `name` as its row `ix`, shown or not.
fn layer(page: PageBuilder, ix: u32, name: &str, visible: &str) -> PageBuilder {
    [
        ("Name", name),
        ("Visible", visible),
        ("Print", "1"),
        ("Active", "0"),
        ("Lock", "0"),
        ("Snap", "1"),
        ("Glue", "1"),
        ("Color", "255"),
        ("ColorTrans", "0"),
    ]
    .into_iter()
    .fold(page, |page, (cell, value)| page.row_cell("Layer", None, RowKey::Ix(ix), cell, value))
}

/// The number of times the save counted `class`.
fn counted(saved: &DrawioSave, class: &str) -> u64 {
    saved.written.notes.iter().find(|note| note.class == class).map_or(0, |note| note.count)
}

/// The layer cells of `xml`, in order: each one's id, name and whether it is shown.
fn layer_cells(xml: &str) -> Vec<(String, String, bool)> {
    xml.split("<mxCell ")
        .skip(1)
        .map(|rest| format!("<mxCell {}", rest.split_once('>').map_or(rest, |(open, _)| open).trim_end_matches('/')) + "/>")
        .filter(|open| open.contains(r#" parent="0""#))
        .map(|open| (attr(&open, "id").unwrap_or_default(), attr(&open, "value").unwrap_or_default(), attr(&open, "visible").as_deref() != Some("0")))
        .collect()
}

fn layer_cell(id: &str, name: &str, visible: bool) -> (String, String, bool) {
    (id.to_owned(), name.to_owned(), visible)
}

/// The cell that shape `id` is a child of.
fn parent(xml: &str, id: u32) -> String {
    let element = cell(xml, &format!("s{id}"));
    let open = element.split_once('>').map_or(element, |(open, _)| open);
    attr(&format!("{}/>", open.trim_end_matches('/')), "parent").unwrap_or_default()
}

/// The names of the `Layer` rows of the first page of `doc`, with whether each is shown.
fn rows(doc: &Document) -> Vec<(String, bool)> {
    let page = doc.first_foreground_page().expect("a page");
    let res = Resolver::new(doc);
    let rows = res.effective_rows(&SheetRef::Page(page.id), &SectionKey::new("Layer", None)).unwrap_or_default();
    rows.iter()
        .map(|row| {
            let text = |name: &str| {
                let found = row.cells.iter().find(|(held, _)| held.as_str() == name);
                found.and_then(|(_, r)| r.value.cell?.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
            };
            (text("Name"), text("Visible") != "0")
        })
        .collect()
}

/// The shapes of the first page of `doc` in drawing order: each one's pin, in hundredths of an inch across, and its `LayerMember`.
fn drawn(doc: &Document) -> Vec<(i64, String)> {
    let page = doc.first_foreground_page().expect("a page");
    page.shapes
        .iter()
        .map(|shape| {
            let value = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref());
            #[expect(clippy::cast_possible_truncation, reason = "hundredths of an inch of a page")]
            let across = value("PinX").and_then(diacraft_doc::Value::number).map_or(0, |x| (x * 100.0).round() as i64);
            (across, value("LayerMember").map(|v| v.text().to_owned()).unwrap_or_default())
        })
        .collect()
}

/// The three rectangles, S2 of the layers "1;0", S3 of none and S1 of the layer "0", across the page at `at`, saved.
fn v26(at: [f64; 3]) -> (String, DrawioSave) {
    let page = layer(layer(letter(), 0, "Base", "1"), 1, "Notes", "0")
        .shape(rect(2, at[0], 5.0, 1.0, 1.0).cell("LayerMember", "1;0"))
        .shape(rect(3, at[1], 5.0, 1.0, 1.0))
        .shape(rect(1, at[2], 5.0, 1.0, 1.0).cell("LayerMember", "0"));
    save(&one_page(page))
}

/// Three shapes apart from one another are written layer by layer, in the rows' order.
#[test]
fn a_page_whose_layers_keep_its_stacking_is_written_in_the_rows_order() {
    let (xml, saved) = v26([1.0, 3.0, 6.0]);
    assert_eq!(layer_cells(&xml), [layer_cell("1", "", true), layer_cell("L2", "Base", true), layer_cell("L3", "Notes", false)], "{xml}");
    assert_eq!([parent(&xml, 3), parent(&xml, 2), parent(&xml, 1)], ["1", "L2", "L2"], "{xml}");
    assert_eq!((counted(&saved, "drawio_write_layer_merged"), counted(&saved, "drawio_write_order_changed")), (1, 0), "{:?}", saved.written.notes);
    assert_eq!(counted(&saved, "drawio_write_layer_settings"), 0);
    assert_eq!(rows(&reopen(&xml)).iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), ["Layer 1", "Base", "Notes"]);
}

/// Shapes that each lie over the one before make a second cell of a layer, and keep their stacking.
#[test]
fn a_shape_over_a_shape_of_a_later_layer_gets_a_part_of_its_own() {
    let (xml, saved) = v26([2.0, 2.2, 2.4]);
    let cells = [layer_cell("L2", "Base", true), layer_cell("1", "", true), layer_cell("L2_2", "Base", true), layer_cell("L3", "Notes", false)];
    assert_eq!(layer_cells(&xml), cells, "{xml}");
    assert_eq!([parent(&xml, 2), parent(&xml, 3), parent(&xml, 1)], ["L2", "1", "L2_2"], "{xml}");
    assert_eq!((counted(&saved, "drawio_write_layer_merged"), counted(&saved, "drawio_write_order_changed")), (1, 0), "{:?}", saved.written.notes);
    let back = reopen(&xml);
    assert_eq!(rows(&back).iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), ["Base", "Layer 2", "Notes"]);
    assert_eq!(drawn(&back), [(200, "0".to_owned()), (220, "1".to_owned()), (240, "0".to_owned())], "{xml}");
}

/// A shape that lies over no other stays in its layer's first cell, and no part is made.
#[test]
fn a_shape_that_lies_over_no_other_needs_no_part() {
    let (xml, _) = v26([2.0, 2.2, 6.0]);
    assert_eq!(layer_cells(&xml), [layer_cell("L2", "Base", true), layer_cell("1", "", true), layer_cell("L3", "Notes", false)], "{xml}");
    assert_eq!([parent(&xml, 2), parent(&xml, 1), parent(&xml, 3)], ["L2", "L2", "1"], "{xml}");
}

/// A filled rectangle at (`x`, `y`), `w` by `h`, on the layer of the row 0 when `held`.
fn filled(id: u32, (x, y, w, h): (f64, f64, f64, f64), held: bool) -> ShapeBuilder {
    let shape = rect(id, x, y, w, h);
    if held { shape.cell("LayerMember", "0") } else { shape }
}

/// A filled shape of a layer behind shapes on none gets its cell before theirs.
#[test]
fn a_filled_shape_on_a_layer_stays_behind_the_shapes_on_none() {
    let page = layer(letter(), 0, "Container", "1")
        .shape(filled(1, (4.0, 5.0, 4.0, 3.0), true))
        .shape(filled(2, (3.0, 5.0, 1.0, 0.5), false))
        .shape(filled(3, (5.0, 5.0, 1.0, 0.5), false));
    let (xml, saved) = save(&one_page(page));
    assert!(xml.contains(r#"<mxCell id="0"/><mxCell id="L2" value="Container" parent="0"/><mxCell id="1" parent="0"/>"#), "{xml}");
    assert_eq!([parent(&xml, 1), parent(&xml, 2), parent(&xml, 3)], ["L2", "1", "1"], "{xml}");
    assert_eq!(counted(&saved, "drawio_write_order_changed"), 0, "{:?}", saved.written.notes);
    let back = reopen(&xml);
    assert_eq!(rows(&back).iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), ["Container", "Layer 2"]);
    assert_eq!(drawn(&back).iter().map(|shape| shape.0).collect::<Vec<_>>(), [400, 300, 500], "{xml}");
}

/// The several parts: C1, M1 in it, C2 over M1 and M2 in C2.
fn several_parts() -> (String, DrawioSave) {
    let page = layer(letter(), 0, "Container", "1")
        .shape(filled(1, (2.0, 5.0, 2.0, 2.0), true))
        .shape(filled(2, (2.5, 5.0, 0.5, 0.5), false))
        .shape(filled(3, (3.2, 5.0, 2.0, 2.0), true))
        .shape(filled(4, (3.6, 5.0, 0.5, 0.5), false));
    save(&one_page(page))
}

/// Parts carry the layer's name and settings, and read back as the one row with the shapes stacked as they were; a part hidden in another program opens as a row of its own.
#[test]
fn parts_of_a_layer_read_back_as_one_row_with_the_shapes_stacked_as_they_were() {
    let (xml, saved) = several_parts();
    let cells = [layer_cell("L2", "Container", true), layer_cell("1", "", true), layer_cell("L2_2", "Container", true), layer_cell("1_2", "", true)];
    assert_eq!(layer_cells(&xml), cells, "{xml}");
    assert_eq!([parent(&xml, 1), parent(&xml, 2), parent(&xml, 3), parent(&xml, 4)], ["L2", "1", "L2_2", "1_2"], "{xml}");
    assert_eq!(counted(&saved, "drawio_write_order_changed"), 0, "{:?}", saved.written.notes);
    let back = reopen(&xml);
    assert_eq!(rows(&back), [("Container".to_owned(), true), ("Layer 2".to_owned(), true)]);
    let held: Vec<(i64, String)> = [(200, "0"), (250, "1"), (320, "0"), (360, "1")].into_iter().map(|(x, l)| (x, l.to_owned())).collect();
    assert_eq!(drawn(&back), held, "{xml}");
    let hidden =
        xml.replacen(r#"<mxCell id="L2_2" value="Container" parent="0"/>"#, r#"<mxCell id="L2_2" value="Container" parent="0" visible="0"/>"#, 1);
    assert_ne!(hidden, xml, "{xml}");
    assert_eq!(
        rows(&reopen(&hidden)),
        [("Container".to_owned(), true), ("Layer 2".to_owned(), true), ("Container (2)".to_owned(), false)],
        "{hidden}"
    );
}

/// `n` rectangles of one place and size on two layers by turns, saved.
fn by_turns(n: u32) -> (String, DrawioSave) {
    let page = (1..=n).fold(layer(layer(letter(), 0, "A", "1"), 1, "B", "1"), |page, id| {
        page.shape(rect(id, 4.0, 5.0, 1.0, 1.0).cell("LayerMember", if id % 2 == 1 { "0" } else { "1" }))
    });
    save(&one_page(page))
}

/// The bound: 200 parts are made and no more, and a page past them is counted once.
#[test]
fn a_page_gets_at_most_two_hundred_parts_and_is_counted_past_them() {
    let (xml, saved) = by_turns(202);
    assert_eq!((layer_cells(&xml).len(), counted(&saved, "drawio_write_order_changed")), (202, 0), "{:?}", saved.written.notes);
    let (xml, saved) = by_turns(203);
    assert_eq!((layer_cells(&xml).len(), counted(&saved, "drawio_write_order_changed")), (202, 1), "{:?}", saved.written.notes);
    assert_eq!(parent(&xml, 203), "1_101");
}

/// A sample saved as a `.drawio` shows each two-dimensional shape that lies over an earlier one over it still, and no order is counted as changed.
#[test]
fn a_sample_keeps_its_stacking_when_it_is_saved() {
    for sample in ["system_overview", "office_floor_plan"] {
        let mut s = diacraft_engine::Session::new();
        run(&mut s, "file.new", json!({ "sample": sample }));
        let doc = s.document().expect("a drawing");
        let (xml, saved) = save(doc);
        assert_eq!(counted(&saved, "drawio_write_order_changed"), 0, "{sample}: {:?}", saved.written.notes);
        let order = drawing_order(&xml);
        let place = |id: u32| order.iter().position(|cell| *cell == format!("s{id}"));
        let page = doc.first_foreground_page().expect("a page");
        let res = Resolver::new(doc);
        let boxes: Vec<(u32, [f64; 4])> = page
            .shapes
            .iter()
            .filter(|shape| !shape.sheet.cells.contains_key("BeginX"))
            .map(|shape| {
                let at = SheetRef::Shape(doc.find_shape(diacraft_doc::Owner::Page(page.id), shape.id).expect("the shape"));
                let number = |name: &str| {
                    let found = res.resolve(&at, &diacraft_doc::CellAddr::direct(name));
                    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(0.0)
                };
                let (x, y) = (number("PinX") - number("LocPinX"), number("PinY") - number("LocPinY"));
                (shape.id, [x, y, x + number("Width"), y + number("Height")])
            })
            .collect();
        for (i, (below, a)) in boxes.iter().enumerate() {
            for (above, b) in boxes.iter().skip(i + 1) {
                let over = a[0] + 0.05 < b[2] && b[0] + 0.05 < a[2] && a[1] + 0.05 < b[3] && b[1] + 0.05 < a[3];
                if over && let (Some(below), Some(above)) = (place(*below), place(*above)) {
                    assert!(below < above, "{sample}: a shape lies under one it lay over: {order:?}");
                }
            }
        }
    }
}

/// A hidden shape counts as a shown one, so a hidden text stays over the shape it lies over.
#[test]
fn a_hidden_text_keeps_its_place_over_the_shape_it_lies_over() {
    let note = boxed(3, 4.0, 5.0, 1.0, 1.0).text("note").cell("HideText", "1").cell("LayerMember", "0");
    let page = layer(layer(letter(), 0, "Notes", "1"), 1, "Base", "1").shape(rect(2, 4.0, 5.0, 1.0, 1.0).cell("LayerMember", "1")).shape(note);
    let (xml, _) = save(&one_page(page));
    let at = |id: &str| xml.find(&format!(" id=\"{id}\"")).unwrap_or_else(|| panic!("no cell {id}: {xml}"));
    assert!(at("s2") < at("s3"), "{xml}");
}
