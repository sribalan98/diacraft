use super::*;
use crate::draw::{page_mut, write_cells};

/// A document whose first page holds `n` shapes, each on the layers `0` and `1` of a table of two, with the shapes' lists written as the commands write them.
fn page_of(n: u32) -> Document {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).map(|p| p.id).unwrap();
    for name in ["A", "B"] {
        add_layer(&mut doc, page, &Settings { name: Some(name.to_owned()), ..Settings::default() }).unwrap();
    }
    let p = page_mut(&mut doc, page).unwrap();
    for id in 1..=n {
        let mut shape = Shape::new(id);
        let mut sheet = diacraft_doc::Sheet::default();
        sheet.cells.insert(CellName::new("LayerMember"), diacraft_doc::Cell::constant(Value::from_text("0;1")));
        shape.sheet = Arc::new(sheet);
        p.shapes.push(Arc::new(shape));
    }
    doc
}

fn walked() -> usize {
    crate::tally::draw::nodes_walked()
}

fn reset() {
    crate::tally::draw::reset();
}

#[test]
fn requested_layer_lists_share_the_byte_budget_in_assign_to_layer() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    let page = PageBuilder::new()
        .shape(ShapeBuilder::new(1).cell("LayerMember", "0;1"))
        .shape(ShapeBuilder::new(2).set(CellAddr::direct("LayerMember"), Cell::with_formula("2-1", None)));
    let doc = DocBuilder::new().page(1, page).build();
    let remaining = |bytes| MemberBudget { read: MAX_PAGE_MEMBER_BYTES - bytes, ..MemberBudget::default() };
    let ids = [2, 99, 1];
    assert_eq!(lists_of_with_budget(&doc, 1, &ids, remaining(4)).unwrap(), [vec![1], vec![0, 1]]);
    let refused = lists_of_with_budget(&doc, 1, &ids, remaining(3)).unwrap_err();
    assert!(refused.message.contains("bytes of layer lists"), "{}", refused.message);
}

/// The work of a call is counted in the nodes of the page it walks, and each call walks the page a fixed number of times, whatever the layers say: a page of 3,000 shapes is
/// 3,000 nodes for a count of the layers' shapes, for the standing of the shapes, and for the removal of a layer, and two walks for an assignment of half of them.
#[test]
fn each_call_walks_the_page_a_fixed_number_of_times() {
    let mut doc = page_of(3_000);
    reset();
    let layers = page_layers(&doc, 1).unwrap();
    assert_eq!((layers.len(), layers[0].shapes, layers[1].shapes), (2, 3_000, 3_000));
    assert_eq!(walked(), 3_000, "the count of the shapes on the layers is one walk");
    // A table of plain layers needs no walk to say nothing is hidden or locked.
    reset();
    assert!(page_standing(&doc, 1).unwrap().is_empty());
    assert_eq!(walked(), 0);
    set_layer(&mut doc, 1, 0, &Settings { lock: Some(true), ..Settings::default() }).unwrap();
    reset();
    assert_eq!(page_standing(&doc, 1).unwrap().len(), 3_000, "every shape is on the locked layer");
    assert_eq!(walked(), 3_000);
    // Removing the other layer writes every list again, from one walk.
    set_layer(&mut doc, 1, 0, &Settings { lock: Some(false), ..Settings::default() }).unwrap();
    reset();
    let done = delete_layers(&mut doc, 1, &[1], false).unwrap();
    assert_eq!((done.lists_written, walked()), (3_000, 3_000));
    // An assignment of 1,500 shapes finds them in one walk (`scan`), and the standing of a page of plain layers costs none.
    let ids: Vec<u32> = (1..=1_500).collect();
    reset();
    let assigned = assign_layers(&mut doc, 1, &ids, &[], Mode::Replace, true).unwrap();
    assert_eq!(assigned.written, 1_500);
    assert_eq!(walked(), 3_000, "one walk to find the shapes; the layers are plain, so no walk for the standing");
}

/// A list is bounded and charged: a text over [`MAX_MEMBER_BYTES`] is read as empty and counted, one pieces' worth at most [`MAX_MEMBERS`], a number once, in rising order, one probe
/// for each piece that is a number, and the walk's budget refuses the page in words when it is spent.
#[test]
fn a_list_is_bounded_charged_and_a_set() {
    let mut budget = MemberBudget::default();
    let big = (0..100_000u32).map(|n| (n % 7).to_string()).collect::<Vec<_>>().join(";");
    assert!(big.len() > MAX_MEMBER_BYTES);
    assert!(read_members(&big, &mut budget).unwrap().is_empty(), "a list over the byte cap is read as on no layer");
    assert_eq!((budget.overlong, budget.read, budget.pieces), (1, 0, 0), "and nothing of it was parsed or charged");
    let spread = (0..1_500u32).map(|n| n.to_string()).collect::<Vec<_>>().join(";");
    assert!(spread.len() < MAX_MEMBER_BYTES);
    let listed = read_members(&spread, &mut budget).unwrap();
    assert_eq!(
        (listed.len(), budget.pieces, budget.probes),
        (MAX_MEMBERS, MAX_MEMBERS as u64, MAX_MEMBERS as u64),
        "every piece is counted, at most 1,024 of them"
    );
    let mut one = MemberBudget::default();
    assert_eq!(
        read_members("x;;-1;4294967296; 3 ;3;1;1", &mut one).unwrap(),
        [1, 3],
        "pieces that are no number are dropped, a number is kept once, in rising order"
    );
    assert_eq!((one.pieces, one.probes), (8, 4), "eight pieces, four of them numbers: one probe each");
    // The walk's budget: each text is charged before it is parsed, and the call is refused past the figure.
    let mut spent = MemberBudget { read: MAX_PAGE_MEMBER_BYTES - 2, ..MemberBudget::default() };
    let refused = read_members("0;1", &mut spent).unwrap_err();
    assert!(refused.message.contains("layer lists") && refused.message.contains("at most"), "{}", refused.message);
}

/// 76,000 shapes on a thousand layers, each list holding every number twice, is a page the layers are not read for: the walk is refused in words as soon as the bytes of the lists
/// come to the budget, after a small part of the page and not after all of it. (Parsing every list with a scan of the list for each number is minutes of work.)
#[test]
fn a_page_of_shapes_on_a_thousand_layers_each_with_repeats_is_refused_in_words_early() {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).map(|p| p.id).unwrap();
    let mut writes = Vec::new();
    for k in 0..1_000u32 {
        for (cell, text) in [("Name", format!("L{k}")), ("Visible", "0".to_owned())] {
            writes.push((SheetRef::Page(page), CellAddr::in_row("Layer", None, RowKey::Ix(k), cell), CellEdit::Value(Value::from_text(&text))));
        }
    }
    write_cells(&mut doc, writes).unwrap();
    // One text, shared by every cell: 2,000 pieces and about 7.8 KB.
    let list: String = (0..1_000u32).chain(0..1_000u32).map(|n| n.to_string()).collect::<Vec<_>>().join(";");
    assert!(list.len() < 16 * 1024);
    let value = Value::from_text(&list);
    let p = page_mut(&mut doc, page).unwrap();
    for id in 1..=76_000u32 {
        let mut shape = Shape::new(id);
        let mut sheet = diacraft_doc::Sheet::default();
        sheet.cells.insert(CellName::new("LayerMember"), diacraft_doc::Cell::constant(value.clone()));
        shape.sheet = Arc::new(sheet);
        p.shapes.push(Arc::new(shape));
    }
    for call in ["page_layers", "page_standing", "delete_layers"] {
        reset();
        let refused = match call {
            "page_layers" => page_layers(&doc, page).map(|_| ()),
            "page_standing" => page_standing(&doc, page).map(|_| ()),
            _ => delete_layers(&mut doc, page, &[0], false).map(|_| ()),
        };
        let words = refused.expect_err(call).message;
        assert!(words.contains("layer memberships") && words.contains("at most"), "{call}: {words}");
        let share = 8 * 1024 * 1024 / list.len() + 2;
        assert!(walked() <= share, "{call}: the walk stopped after {} of 76,000 shapes (the budget holds about {share})", walked());
    }
}

/// 10,000 layers on a page of 76,000 shapes is a table the layers are not read for: a removal of 5,000 of them is refused in words before the page is walked at all.
#[test]
fn removing_half_of_ten_thousand_layers_is_refused_in_words_before_a_walk() {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).map(|p| p.id).unwrap();
    {
        let p = page_mut(&mut doc, page).unwrap();
        let sheet = Arc::make_mut(&mut p.sheet);
        let mut section = diacraft_doc::Section::new("Layer", None);
        for k in 0..10_000u32 {
            let mut row = diacraft_doc::Row { ix: Some(k), ..diacraft_doc::Row::default() };
            row.cells.insert(CellName::new("Name"), diacraft_doc::Cell::constant(Value::from_text(&format!("L{k}"))));
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        for id in 1..=76_000u32 {
            let mut shape = Shape::new(id);
            let mut cells = diacraft_doc::Sheet::default();
            cells.cells.insert(CellName::new("LayerMember"), diacraft_doc::Cell::constant(Value::from_text("0;5000")));
            shape.sheet = Arc::new(cells);
            p.shapes.push(Arc::new(shape));
        }
    }
    reset();
    let which: Vec<u32> = (0..10_000).step_by(2).collect();
    let words = delete_layers(&mut doc, page, &which, false).unwrap_err().message;
    assert!(words.contains("10000 layers") && words.contains("at most 4096"), "{words}");
    assert_eq!(walked(), 0, "refused before the page was walked");
}

/// The most layers a page holds, 4,096, on a page of 76,000 shapes each on ten of them: removing half of them is one walk, **every number of every list is one probe of a set and
/// one search of the removed numbers**, and the lists come out renumbered: the work is the numbers read, not the numbers times the layers.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "MAX_LAYERS is the engine's layer cap of 4,096, below u32")]
fn removing_half_of_the_most_layers_from_a_page_of_many_shapes_costs_a_probe_for_each_number() {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).map(|p| p.id).unwrap();
    let mut writes = Vec::new();
    for k in 0..MAX_LAYERS as u32 {
        writes.push((
            SheetRef::Page(page),
            CellAddr::in_row("Layer", None, RowKey::Ix(k), "Name"),
            CellEdit::Value(Value::from_text(&format!("L{k}"))),
        ));
    }
    write_cells(&mut doc, writes).unwrap();
    let shapes = 76_000u32;
    {
        let p = page_mut(&mut doc, page).unwrap();
        // Ten numbers each, spread over the table, the same text for every shape.
        let value = Value::from_text("1;3;5;1000;2001;2002;3000;4000;4001;4095");
        for id in 1..=shapes {
            let mut shape = Shape::new(id);
            let mut cells = diacraft_doc::Sheet::default();
            cells.cells.insert(CellName::new("LayerMember"), diacraft_doc::Cell::constant(value.clone()));
            shape.sheet = Arc::new(cells);
            p.shapes.push(Arc::new(shape));
        }
    }
    let which: Vec<u32> = (0..MAX_LAYERS as u32).filter(|k| k % 2 == 0).collect();
    reset();
    let done = delete_layers(&mut doc, page, &which, false).unwrap();
    assert_eq!(walked(), shapes as usize, "one walk of the page");
    let numbers = u64::from(shapes) * 10;
    assert_eq!((done.cost.pieces, done.cost.probes), (numbers, numbers), "every piece read once, one set probe for each");
    assert_eq!(done.lookups, numbers, "one search of the removed numbers for each number: not a scan of the 4,096 rows for each");
    assert_eq!(done.lists_written, shapes as usize);
    // The numbers that stayed, odd ones, moved up by the removed even ones below them: 1 to 0, 3 to 1, 5 to 2, 1000 is removed, 2001 to 1000, 4095 to 2047.
    let at = doc.find_shape(Owner::Page(page), 1).unwrap();
    let text = doc.shape(&at).unwrap().sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!(text.as_deref(), Some("0;1;2;1000;2000;2047"), "the shape list, renumbered");
    assert_eq!(read_layers(&doc, page).unwrap().len(), MAX_LAYERS / 2);
}

// ---------- joining the layers a master names ----------

fn dropped(doc: &mut Document, id: &str) -> u32 {
    let spec = crate::stencil::find_master(id).unwrap();
    crate::draw::drop_shape(doc, 1, spec, 3.0, 3.0).unwrap().id
}

fn names_of(doc: &Document, id: u32) -> Vec<String> {
    let table = read_layers(doc, 1).unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    shape_layers(doc.shape(&at).unwrap()).iter().map(|ix| table.iter().find(|l| l.ix == *ix).unwrap().name.clone()).collect()
}

fn layer(doc: &mut Document, name: &str, lock: bool, active: bool) -> u32 {
    let settings = Settings { name: Some(name.to_owned()), lock: Some(lock), active: Some(active), ..Settings::default() };
    add_layer(doc, 1, &settings).unwrap()
}

#[test]
fn joining_a_layer_the_page_lacks_makes_it_with_the_new_layer_values_and_the_next_shape_uses_it() {
    let mut doc = Document::new_blank();
    let first = dropped(&mut doc, "rectangle");
    assert!(join_named(&mut doc, 1, first, &["Flowchart"]).unwrap().is_empty());
    assert_eq!(names_of(&doc, first), ["Flowchart"]);
    let made = &read_layers(&doc, 1).unwrap()[0];
    assert!(made.visible && made.print && made.snap && made.glue && !made.lock && !made.active);
    assert_eq!(made.name_univ, "Flowchart");
    let second = dropped(&mut doc, "rectangle");
    join_named(&mut doc, 1, second, &["Flowchart"]).unwrap();
    assert_eq!(names_of(&doc, second), ["Flowchart"]);
    assert_eq!(read_layers(&doc, 1).unwrap().len(), 1);
}

#[test]
fn joining_two_layers_matches_a_name_in_any_letter_case() {
    let mut doc = Document::new_blank();
    layer(&mut doc, "flowchart", false, false);
    let id = dropped(&mut doc, "rectangle");
    join_named(&mut doc, 1, id, &["Connector", "Flowchart"]).unwrap();
    assert_eq!(names_of(&doc, id), ["flowchart", "Connector"]);
    assert_eq!(read_layers(&doc, 1).unwrap().len(), 2);
}

#[test]
fn a_locked_layer_takes_no_new_shape_and_the_answer_says_so() {
    let mut doc = Document::new_blank();
    let locked = layer(&mut doc, "Flowchart", true, false);
    let id = dropped(&mut doc, "rectangle");
    let skipped = join_named(&mut doc, 1, id, &["Connector", "Flowchart"]).unwrap();
    assert_eq!(names_of(&doc, id), ["Connector"]);
    assert!(matches!(skipped.as_slice(), [words] if words.contains("Flowchart") && words.contains("locked")), "{skipped:?}");
    assert_eq!(read_layers(&doc, 1).unwrap().iter().find(|l| l.ix == locked).map(|l| l.lock), Some(true));
}

#[test]
fn a_shape_whose_only_named_layer_is_locked_is_left_to_the_active_layers() {
    let mut doc = Document::new_blank();
    layer(&mut doc, "Flowchart", true, false);
    layer(&mut doc, "Draft", false, true);
    let id = dropped(&mut doc, "rectangle");
    assert_eq!(join_named(&mut doc, 1, id, &["Flowchart"]).unwrap().len(), 1);
    assert!(names_of(&doc, id).is_empty(), "nothing is written");
    join_active(&mut doc, 1, id).unwrap();
    assert_eq!(names_of(&doc, id), ["Draft"]);
}

#[test]
fn named_layers_go_before_the_active_ones_and_keep_the_layers_a_shape_is_on() {
    let mut doc = Document::new_blank();
    layer(&mut doc, "Draft", false, true);
    let own = layer(&mut doc, "Mine", false, false);
    let id = dropped(&mut doc, "rectangle");
    assign_layers(&mut doc, 1, &[id], &[own], Mode::Replace, true).unwrap();
    assert!(join_named(&mut doc, 1, id, &["Flowchart"]).unwrap().is_empty());
    assert_eq!(names_of(&doc, id), ["Mine", "Flowchart"]);
    join_active(&mut doc, 1, id).unwrap();
    assert_eq!(names_of(&doc, id), ["Mine", "Flowchart"], "a shape with a list joins no active layer");
    // A name a layer cannot have is passed over, with words, and writes nothing.
    let skipped = join_named(&mut doc, 1, id, &["Flowchart", "layout", ""]).unwrap();
    assert_eq!(skipped.len(), 2, "{skipped:?}");
    assert_eq!(names_of(&doc, id), ["Mine", "Flowchart"]);
    assert_eq!(read_layers(&doc, 1).unwrap().len(), 3);
}

#[test]
fn a_full_layer_table_passes_over_a_new_layer_and_a_shape_that_is_not_there_is_refused() {
    let mut doc = Document::new_blank();
    let writes = (0..u32::try_from(MAX_LAYERS).unwrap())
        .map(|ix| (SheetRef::Page(1), CellAddr::in_row("Layer", None, RowKey::Ix(ix), "Name"), CellEdit::Value(Value::from_text(&format!("L{ix}")))))
        .collect();
    write_cells(&mut doc, writes).unwrap();
    let id = dropped(&mut doc, "rectangle");
    let skipped = join_named(&mut doc, 1, id, &["Flowchart", "L7"]).unwrap();
    assert!(matches!(skipped.as_slice(), [words] if words.contains("Flowchart")), "{skipped:?}");
    assert_eq!(names_of(&doc, id), ["L7"]);
    assert!(join_named(&mut doc, 1, 999, &["Flowchart"]).is_err());
    assert!(join_named(&mut doc, 1, 999, &[]).unwrap().is_empty(), "no names: nothing is looked for");
}

#[test]
fn a_drop_and_its_layer_are_one_undo_step_and_survive_saving_as_vsdx() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let id = s.edit("Drop shape", |doc| {
        let id = dropped(doc, "rectangle");
        join_named(doc, 1, id, &["Flowchart"]).unwrap();
        Ok(id)
    });
    let id = id.unwrap();
    assert_eq!(names_of(s.document().unwrap(), id), ["Flowchart"]);
    s.execute("edit.undo", &serde_json::json!({})).unwrap();
    assert!(read_layers(s.document().unwrap(), 1).unwrap().is_empty());
    s.execute("edit.redo", &serde_json::json!({})).unwrap();
    assert_eq!(names_of(s.document().unwrap(), id), ["Flowchart"]);
    let path = std::env::temp_dir().join(format!("diacraft-layers-{}.vsdx", std::process::id()));
    s.execute("file.save_as", &serde_json::json!({"path": path})).unwrap();
    let mut again = crate::Session::new();
    let opened = again.execute("file.open", &serde_json::json!({"path": path}));
    // The file is the test's own and goes whatever it holds.
    std::fs::remove_file(&path).unwrap();
    opened.unwrap();
    assert_eq!(names_of(again.document().unwrap(), id), ["Flowchart"]);
}

/// A session whose page 1 has the layers `A` (shown) and `B` (hidden), and a rectangle whose `Width` holds `formula`.
fn session_with_a_width_of(formula: &str) -> crate::Session {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap();
    for name in ["A", "B"] {
        s.execute("layer.add", &serde_json::json!({"page": 1, "name": name})).unwrap();
    }
    s.execute("layer.set", &serde_json::json!({"page": 1, "layer": 1, "visible": false})).unwrap();
    s.execute("sheet.set_cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width", "formula": formula})).unwrap();
    s
}

fn width(s: &mut crate::Session) -> Option<f64> {
    s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width"})).unwrap()["value"].as_f64()
}

#[test]
fn a_width_that_reads_whether_a_layer_is_visible_follows_a_change_of_the_layer() {
    // What a command works out again is what it changed and what reads it.
    let mut s = session_with_a_width_of("ThePage!Layers.Visible[2]+2");
    assert_eq!(width(&mut s), Some(2.0));
    s.execute("layer.set", &serde_json::json!({"page": 1, "layer": 1, "visible": true})).unwrap();
    assert_eq!(width(&mut s), Some(3.0), "the width reads the layer as the command left it");
}

#[test]
fn a_width_that_reads_a_layer_by_its_number_follows_the_layer_when_an_earlier_one_is_deleted() {
    // For the layers: the rows after a deleted one move up, and a formula that names one of them names it by its new number.
    let mut s = session_with_a_width_of("ThePage!Layers.Visible[2]+2");
    s.execute("layer.delete", &serde_json::json!({"page": 1, "layer": 0})).unwrap();
    s.execute("layer.set", &serde_json::json!({"page": 1, "layer": 0, "visible": true})).unwrap();
    let cell = s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width"})).unwrap();
    assert_eq!(cell["formula"].as_str(), Some("ThePage!Layers.Visible[1]+2"), "the layer the formula read is the first one now");
}

#[test]
fn a_width_that_reads_the_shapes_own_layers_follows_an_assignment() {
    let mut s = session_with_a_width_of("LEN(LayerMember)+1");
    assert_eq!(width(&mut s), Some(1.0));
    s.execute("layer.assign", &serde_json::json!({"page": 1, "ids": [1], "layers": ["A"]})).unwrap();
    assert_eq!(width(&mut s), Some(2.0), "the width reads the list the assignment wrote");
}

#[test]
fn a_width_that_reads_a_layer_that_is_not_there_yet_follows_the_adding_of_it() {
    let mut s = session_with_a_width_of("IFERROR(ThePage!Layers.Visible[3], 0)+1");
    assert_eq!(width(&mut s), Some(1.0));
    s.execute("layer.add", &serde_json::json!({"page": 1, "name": "C"})).unwrap();
    assert_eq!(width(&mut s), Some(2.0), "the width reads the row the command made");
}
