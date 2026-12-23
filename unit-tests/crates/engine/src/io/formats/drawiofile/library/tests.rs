use super::*;
use diacraft_doc::CellName;
use diacraft_mxfile::{Limits, Read, read};

const ANNOTATION: &str = "shape=mxgraph.flowchart.annotation_1;html=1;";

/// A file of one page with `cells` on its first layer.
fn page(cells: &str) -> String {
    format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"1\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
}

fn vertex(id: &str, style: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"100\" height=\"100\" as=\"geometry\"/></mxCell>"
    )
}

fn connector(id: &str, style: &str, source: &str, target: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\" source=\"{source}\" target=\"{target}\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
    )
}

/// The reader's drawing of `style` on a shape joined by a connector with `end` to a plain shape, with the shape's mark made to name `master`.
fn marked(style: &str, end: &str, master: &str) -> Read {
    let cells = [vertex("a", style, 100.0, 100.0), vertex("b", "", 400.0, 100.0), connector("e", end, "a", "b")].concat();
    let mut made = read(page(&cells).as_bytes(), &Limits::default()).expect("the file reads");
    let part = Arc::make_mut(made.doc.pages.get_mut(0).expect("a page"));
    for at in 0..part.shapes.len() {
        let shape = Arc::make_mut(part.shapes.get_mut(at).expect("a shape"));
        let sheet = Arc::make_mut(&mut shape.sheet);
        for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "User") {
            for row in Arc::make_mut(section).rows.iter_mut().filter(|r| r.name.as_deref() == Some(MARK_MASTER)) {
                Arc::make_mut(row).cells.insert(CellName::new("Value"), Cell::constant(diacraft_doc::Value::from_text(master)));
            }
        }
    }
    made
}

/// The instance's connection points on the page, as `(IX, x, y)`.
fn points(doc: &Document, id: u32) -> Vec<(u32, f64, f64)> {
    let page = doc.first_foreground_page().map(|p| p.id).expect("a page");
    crate::draw::connection_points(doc, page, id).into_iter().map(|p| (p.index, p.x, p.y)).collect()
}

/// The shape of the first page named `a`: the first one, in drawing order.
fn first(doc: &Document) -> Arc<Shape> {
    doc.pages.get(0).and_then(|p| p.shapes.iter().next().cloned()).expect("a shape")
}

/// The `ToPart` of the begin of the connector of the page, glued to the shape `id`.
fn begin_part(doc: &Document, id: u32) -> Option<u32> {
    doc.pages.get(0)?.connects.iter().find(|c| c.to_sheet == id && c.from_cell.as_deref() == Some("BeginX")).and_then(|c| c.to_part)
}

#[test]
fn dlib_v19_every_row_of_the_key_table_resolves_to_a_master_of_one_shape_or_an_outline() {
    assert!(!library::rows().is_empty());
    for row in library::rows() {
        match row.kind {
            library::Kind::Master => {
                let spec =
                    stencil::find_any(row.target).unwrap_or_else(|| panic!("{}: the master {} is no master of the engine", row.key, row.target));
                let mut doc = Document::new_blank();
                let id = stencil::ensure_master_in(&mut doc, spec, Units::Us).expect("the master is made");
                let live = doc.master(id).map_or(0, |m| m.shapes.iter().filter(|s| !s.del).count());
                assert_eq!(live, 1, "{}: the master {} is one shape", row.key, row.target);
                // A master that is a line has two ends of its own, which the open lays at the tail and the tip of an arrow's box: right for the two arrows alone.
                let shape = doc.master(id).and_then(|m| m.shapes.iter().find(|s| !s.del)).expect("the one shape");
                let line = shape.sheet.cell("BeginX").is_some();
                assert_eq!(line, ["arrows.notched", "arrows.striped"].contains(&row.target), "{}: whether {} is a line", row.key, row.target);
            }
            library::Kind::Figure => assert!(["ellipse"].contains(&row.target), "{}: {} is no outline of the reader's", row.key, row.target),
        }
    }
}

#[test]
fn dlib_v7_a_fixed_end_on_a_standard_row_is_glued_to_the_masters_row_at_that_place() {
    let mut made = marked(ANNOTATION, "exitX=0.5;exitY=1;", "decision");
    swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
    let doc = &made.doc;
    let shape = first(doc);
    assert!(shape.master.is_some(), "an instance of the decision");
    assert!(shape.sheet.section(&SectionKey::new("Connection", None)).is_none(), "no row of its own: the master's show");
    // The bottom middle of the box, on the page.
    let page = doc.first_foreground_page().map(|p| p.id).expect("a page");
    let corners = crate::draw::shape_corners(doc, page, shape.id).expect("corners");
    let bottom = ((corners[0].0 + corners[1].0) / 2.0, (corners[0].1 + corners[1].1) / 2.0);
    let all = points(doc, shape.id);
    assert!(all.len() > 1, "the master has points of its own: {all:?}");
    let at = all.iter().find(|p| (p.1 - bottom.0).hypot(p.2 - bottom.1) < 0.005).expect("the master has a point at the bottom middle");
    assert_eq!(begin_part(doc, shape.id), Some(100 + at.0), "the begin is glued to that row");
}

#[test]
fn dlib_v7_a_fixed_end_where_the_master_has_no_row_keeps_a_row_of_the_shapes_own_after_the_masters() {
    let mut made = marked(ANNOTATION, "exitX=0.25;exitY=0.25;", "decision");
    swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
    let doc = &made.doc;
    let shape = first(doc);
    let own: Vec<u32> =
        shape.sheet.section(&SectionKey::new("Connection", None)).map(|s| s.rows.iter().filter_map(|r| r.ix).collect()).unwrap_or_default();
    assert_eq!(own.len(), 1, "one row of its own");
    let all = points(doc, shape.id);
    let master_rows = u32::try_from(all.len()).expect("a few") - 1;
    assert!(own[0] >= master_rows, "{own:?} is past the master's {master_rows} rows");
    assert_eq!(begin_part(doc, shape.id), Some(100 + own[0]));
}

#[test]
fn dlib_v8_a_list_of_points_replaces_the_masters_rows() {
    let mut made = marked("shape=mxgraph.flowchart.annotation_1;points=[[0.5,0]];", "", "decision");
    swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
    let shape = first(&made.doc);
    assert_eq!(points(&made.doc, shape.id).len(), 1, "the one point of the list, and none of the master's");
}

#[test]
fn e6_a_master_the_room_cannot_take_leaves_the_shape_a_stand_in_and_counts_it_so() {
    let mut made = marked(ANNOTATION, "", "bpmn.text-annotation");
    assert_eq!(made.report.warnings.get(warn::LIBRARY_SHAPE_DRAWN).map(|n| n.count), Some(1));
    swap_library_shapes(&mut made.doc, &mut made.report, 0);
    assert_eq!(made.doc.masters.len(), 0, "no master was brought in");
    assert!(made.doc.pages.get(0).is_some_and(|p| p.shapes.iter().all(|s| s.master.is_none())));
    assert!(user_text(&first(&made.doc).sheet, MARK_MASTER).is_none(), "the marks are gone");
    assert_eq!(user_text(&first(&made.doc).sheet, "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "the name stays");
    assert!(!made.report.warnings.contains_key(warn::LIBRARY_SHAPE_DRAWN), "nothing is counted as drawn");
    let stand_ins = made.report.warnings.get(warn::SHAPE_APPROXIMATED).expect("counted as a stand-in");
    assert_eq!(stand_ins.count, 1);
    assert_eq!(stand_ins.cases, ["mxgraph.flowchart.annotation_1 1"]);
    assert_eq!(stand_ins.parts, [("mxgraph.flowchart".to_owned(), 1)]);
}

/// An annotation turned by `direction` whose master is not brought stays the box it was read as, in the turned frame, and keeps the word in the one row for it.
#[test]
fn e6_a_turned_annotation_whose_master_is_not_brought_keeps_its_turned_frame_and_the_word() {
    let mut made = marked("shape=mxgraph.flowchart.annotation_1;html=1;direction=west;rotation=30;", "", "bpmn.text-annotation");
    swap_library_shapes(&mut made.doc, &mut made.report, 0);
    let shape = first(&made.doc);
    assert!(shape.master.is_none());
    assert_eq!(user_text(&shape.sheet, library::TURNED_ROW).as_deref(), Some("west"));
    assert_eq!(user_text(&shape.sheet, library::VALUES_ROW), None, "one of the two rows, never both");
    let angle = shape.sheet.cell("Angle").and_then(|cell| cell.value.as_ref()).and_then(Value::number).expect("an Angle");
    assert!((angle.to_degrees() - 150.0).abs() < 1e-6, "{angle}");
    assert!(made.report.warnings.contains_key(warn::SHAPE_APPROXIMATED), "counted as a stand-in");
}

/// The two sizes of the Text Annotation's text block are the formulas `level_block` changes about for a frame turned a quarter, so a change of the master shows here.
#[test]
fn the_text_annotations_block_sizes_are_the_two_formulas_a_turned_frame_changes_about() {
    let spec = stencil::find_any("bpmn.text-annotation").expect("the master");
    let mut doc = Document::new_blank();
    let id = stencil::ensure_master_in(&mut doc, spec, Units::Us).expect("the master is made");
    let master = doc.master(id).expect("the master");
    let shape = master.shapes.iter().find(|s| !s.del).expect("its shape");
    let formula = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.formula.text()).map(str::to_owned);
    for ((name, wanted, _), own) in TURNED_BLOCK.into_iter().zip(["TxtHeight", "TxtWidth"]) {
        assert_eq!(formula(own).as_deref(), Some(wanted), "the master's {own} is what a turned frame has as {name}");
    }
}

/// The block of a frame turned by quarters has `TxtAngle` that takes the turn back (the other way round under one flip), and a quarter turn swaps the master's two sizes.
#[test]
fn a_turned_frames_block_is_level_by_txt_angle_and_the_swapped_sizes() {
    let sheet_of = |flip_x: bool, flip_y: bool| {
        let mut sheet = Sheet::default();
        for (name, value) in [("Width", 0.6), ("Height", 1.0), ("FlipX", f64::from(u8::from(flip_x))), ("FlipY", f64::from(u8::from(flip_y)))] {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(value).expect("a number"))).expect("room");
        }
        sheet
    };
    let degrees = |sheet: &Sheet| sheet.cell("TxtAngle").and_then(|cell| cell.value.as_ref()).and_then(Value::number).map(f64::to_degrees);
    for (quarters, flips, want) in [
        (1, (false, false), Some(90.0)),
        (2, (false, false), Some(180.0)),
        (3, (false, false), Some(-90.0)),
        (1, (true, false), Some(-90.0)),
        (2, (false, true), Some(180.0)),
        (3, (true, false), Some(90.0)),
        (1, (true, true), Some(90.0)),
        (0, (false, false), None),
    ] {
        let mut sheet = sheet_of(flips.0, flips.1);
        level_block(&mut sheet, quarters);
        assert_eq!(degrees(&sheet).map(f64::round), want, "{quarters} quarters, flips {flips:?}");
        let sizes = (sheet.cell("TxtWidth").and_then(|c| c.formula.text()), sheet.cell("TxtHeight").and_then(|c| c.formula.text()));
        let swapped = quarters % 2 == 1;
        assert_eq!(sizes, if swapped { (Some("Height*1"), Some("Width*0.9")) } else { (None, None) }, "{quarters} quarters");
    }
    // A block the reader gave a turn of its own (a label beside the box) is left as it is.
    let mut sheet = sheet_of(false, false);
    sheet.set_cell(&CellAddr::direct("TxtAngle"), Cell::constant(Value::from_number(0.5).expect("a number"))).expect("room");
    level_block(&mut sheet, 1);
    assert_eq!(degrees(&sheet).map(f64::round), Some(29.0));
    assert!(sheet.cell("TxtWidth").is_none());
}

/// The reader's drawing of `n` BPMN tasks, each of which the key table draws as an instance of a master that is a group.
fn tasks(n: u32) -> Read {
    let cells: String =
        (0..n).map(|i| vertex(&format!("t{i}"), "shape=mxgraph.bpmn.task;html=1;", f64::from(i % 20) * 120.0, f64::from(i / 20) * 120.0)).collect();
    read(page(&cells).as_bytes(), &Limits::default()).expect("the file reads")
}

/// How many shapes the first page holds, the members of its groups with them, and how many of its own shapes hold members.
fn shapes_and_groups(doc: &Document) -> (usize, usize) {
    fn all(list: &ShapeList) -> usize {
        list.iter().map(|shape| 1 + all(&shape.children)).sum()
    }
    doc.pages.get(0).map(|part| (all(&part.shapes), part.shapes.iter().filter(|shape| !shape.children.is_empty()).count())).expect("a page")
}

/// The members of an instance are made without a read of the whole page for each: a file of many BPMN shapes would cost the square of their number (5,000 of them ran for minutes).
/// What is read is the chunk of the page each instance stands in, and its own members.
#[test]
fn the_members_of_many_instances_are_made_without_a_read_of_the_page_for_each() {
    const TASKS: usize = 400;
    let mut made = tasks(400);
    let before = crate::tally::draw::shapes_read();
    swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
    let read = crate::tally::draw::shapes_read() - before;
    let (shapes, groups) = shapes_and_groups(&made.doc);
    assert_eq!(groups, TASKS, "every task lists its members");
    let most = 2 * (TASKS * diacraft_doc::CHUNK + shapes);
    assert!(read <= most, "{read} shapes were read to make {shapes}, and {most} are enough");
}

/// E6 holds for the members of the instances too: they are charged to the room of the open before any is made. A file whose shapes would pass it keeps them as the stand-ins they are,
/// counted so, and the model stays inside the room; with the room for them every one is drawn.
#[test]
fn e6_the_members_of_the_instances_are_charged_to_the_room_before_they_are_made() {
    const TASKS: u32 = 200;
    let held = |doc: &Document| held_bytes_of([doc], u64::MAX);
    let grown = |n: u32| {
        let mut made = tasks(n);
        let before = held(&made.doc);
        swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
        held(&made.doc).saturating_sub(before)
    };
    // What the master and one instance take, and what each instance after it takes.
    let (first, two) = (grown(1), grown(2));
    let each = two.checked_sub(first).expect("a second instance takes room");
    assert!(each > 0, "an instance holds its members");

    let mut made = tasks(TASKS);
    let room = made.report.model_bytes + first + 20 * each;
    let most = held(&made.doc) + first + 20 * each;
    swap_library_shapes(&mut made.doc, &mut made.report, room);
    let after = held(&made.doc);
    assert!(after <= most, "the model holds {after} bytes, and the room was for {most}");
    assert_eq!(shapes_and_groups(&made.doc).1, 0, "the tasks are the stand-ins they were");
    assert!(made.doc.masters.is_empty(), "no master was brought in");
    assert!(!made.report.warnings.contains_key(warn::LIBRARY_SHAPE_DRAWN), "nothing is counted as drawn");
    assert_eq!(made.report.warnings.get(warn::SHAPE_APPROXIMATED).map(|noted| noted.count), Some(u64::from(TASKS)));

    let mut made = tasks(TASKS);
    // The members, and the memory their values are worked out in.
    let room = made.report.model_bytes + first + 2 * u64::from(TASKS) * each + 8 * drawn_cost(TASKS).1;
    swap_library_shapes(&mut made.doc, &mut made.report, room);
    assert_eq!(shapes_and_groups(&made.doc).1, 200, "every task is drawn when its members fit");
    assert_eq!(made.report.warnings.get(warn::LIBRARY_SHAPE_DRAWN).map(|noted| noted.count), Some(u64::from(TASKS)));
}

/// What the drawing holds and what the finish of it asks for its first page, once every library shape is an instance: the room the evaluator needs on top of the model.
fn drawn_cost(n: u32) -> (u64, u64) {
    let mut made = tasks(n);
    swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
    let page = made.doc.pages.get(0).map(|p| p.id).expect("a page");
    let memo = diacraft_calc::commit_scratch_estimate(&made.doc, diacraft_calc::Scope::Page(page));
    (held_bytes_of([&made.doc], u64::MAX), memo)
}

/// E6 holds for the working out of the members' values too: a room that takes the members and not the values the finish works out for them keeps the shapes the stand-ins they are,
/// and the file opens. It was refused as too big to open safely.
#[test]
fn e6_a_room_that_takes_the_members_and_not_their_values_keeps_the_stand_ins_and_opens() {
    const TASKS: u32 = 200;
    let (held, memo) = drawn_cost(TASKS);
    let mut made = tasks(TASKS);
    let room = held + memo / 2;
    super::super::finish_reserved(&mut made.doc, &mut made.report, room).expect("the file opens");
    assert_eq!(shapes_and_groups(&made.doc).1, 0, "the tasks are the stand-ins they were");
    assert!(made.doc.masters.is_empty(), "no master was brought in");
    assert!(!made.report.warnings.contains_key(warn::LIBRARY_SHAPE_DRAWN), "nothing is counted as drawn");
    assert_eq!(made.report.warnings.get(warn::SHAPE_APPROXIMATED).map(|noted| noted.count), Some(u64::from(TASKS)));
}

/// The same file with room for the values as well is drawn with its shapes.
#[test]
fn a_room_that_takes_the_members_and_their_values_draws_every_shape() {
    const TASKS: u32 = 200;
    let (held, memo) = drawn_cost(TASKS);
    let mut made = tasks(TASKS);
    super::super::finish_reserved(&mut made.doc, &mut made.report, held + memo.saturating_mul(8)).expect("the file opens");
    assert_eq!(shapes_and_groups(&made.doc).1, 200, "every task is drawn");
    assert_eq!(made.report.warnings.get(warn::LIBRARY_SHAPE_DRAWN).map(|noted| noted.count), Some(u64::from(TASKS)));
}

/// The sections of the members of every instance on the first page, as allocations: the same section held by two members is one.
fn member_sections(doc: &Document) -> (usize, usize) {
    fn walk(list: &ShapeList, seen: &mut HashSet<usize>, all: &mut usize) {
        for shape in list.iter() {
            for section in &shape.sheet.sections {
                seen.insert(Arc::as_ptr(section) as usize);
                *all += 1;
            }
            walk(&shape.children, seen, all);
        }
    }
    let (mut seen, mut all) = (HashSet::new(), 0);
    for shape in doc.pages.get(0).expect("a page").shapes.iter() {
        walk(&shape.children, &mut seen, &mut all);
    }
    (seen.len(), all)
}

/// The members of instances that are alike hold the same outlines once: of the sections of the members of 50 tasks of one size, those that write the same are one allocation, and so
/// most are held once and not once a task.
#[test]
fn the_members_of_alike_instances_share_their_outlines() {
    let mut made = tasks(50);
    super::super::finish_reserved(&mut made.doc, &mut made.report, u64::MAX).expect("the file opens");
    let (distinct, all) = member_sections(&made.doc);
    assert!(all > 0, "the members have sections");
    assert!(distinct * 2 < all, "{all} sections on 50 tasks, held as {distinct}: at least half are shared");
}

/// A connector from a library shape to itself whose two ends move rows: a move never rewrites what the move before it wrote.
#[test]
fn dlib_v7_a_loop_whose_two_ends_move_rows_keeps_them_apart() {
    let cells = [
        vertex("a", "shape=mxgraph.flowchart.annotation_1;html=1;", 100.0, 100.0),
        connector("e", "exitX=0.25;exitY=0;entryX=0.75;entryY=0;", "a", "a"),
    ]
    .concat();
    let mut made = read(page(&cells).as_bytes(), &Limits::default()).expect("the file reads");
    let part = Arc::make_mut(made.doc.pages.get_mut(0).expect("a page"));
    let (id, begin, end) = {
        let end_of = |name: &str| part.connects.iter().find(|c| c.from_cell.as_deref() == Some(name)).expect("glued");
        let (begin, end) = (end_of("BeginX"), end_of("EndX"));
        (begin.to_sheet, begin.to_part.expect("a row") - TO_PART_BASE, end.to_part.expect("a row") - TO_PART_BASE)
    };
    assert_eq!(begin + 1, end, "the two rows the reader added are one after the other");
    let moves = HashMap::from([(id, HashMap::from([(begin, end), (end, end + 1)]))]);
    reglue(part, &moves);
    let part_of = |name: &str| part.connects.iter().find(|c| c.from_cell.as_deref() == Some(name)).and_then(|c| c.to_part);
    assert_eq!(part_of("BeginX"), Some(TO_PART_BASE + end));
    assert_eq!(part_of("EndX"), Some(TO_PART_BASE + end + 1));
    let loop_shape = part.shapes.iter().find(|s| s.sheet.cell("BeginX").is_some()).expect("the connector");
    let formula = |name: &str| loop_shape.sheet.cell(name).and_then(|c| c.formula.text()).map(str::to_owned);
    assert_eq!(formula("BeginX"), Some(diacraft_mxfile::glue_formula(id, end)), "the begin follows the row it moved to");
    assert_eq!(formula("EndX"), Some(diacraft_mxfile::glue_formula(id, end + 1)), "the end follows the row it moved to");
}

/// A file may name one icon by many shape names (S-R50): each name is counted as its own, and a name said again as the one it was.
#[test]
fn marks_are_counted_by_each_name_once() {
    const NAMES: usize = 500;
    let cells: String = (0..NAMES * 2)
        .map(|i| vertex(&format!("v{i}"), &format!("shape=mxgraph.x{}.y;resIcon=mxgraph.bpmn.task;html=1;", i % NAMES), 0.0, 0.0))
        .collect();
    let made = read(page(&cells).as_bytes(), &Limits::default()).expect("the file reads");
    let marks = collect(&made.doc);
    assert_eq!(marks.list.len(), NAMES * 2);
    assert_eq!(marks.keys.len(), NAMES);
    assert_eq!(marks.targets.len(), 1);
    for (at, mark) in marks.list.iter().enumerate() {
        let (key, name) = marks.keys.get(mark.key).expect("a key");
        assert_eq!((key.as_str(), name.as_str()), ("mxgraph.bpmn.task", format!("mxgraph.x{}.y", at % NAMES).as_str()));
    }
}

#[test]
fn a_file_with_no_mark_is_left_alone() {
    let mut made = read(page(&vertex("a", "shape=cloud;", 0.0, 0.0)).as_bytes(), &Limits::default()).expect("reads");
    let before = made.doc.clone();
    swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
    assert_eq!(made.doc, before);
}
