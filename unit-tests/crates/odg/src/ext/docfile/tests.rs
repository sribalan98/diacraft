use super::*;
use crate::ShapeIndex;
use crate::write::Structure;
use diacraft_doc::{Cell, CellName, Page, Value};

/// The entries of a page's groups, made with no memory held (a test of the entries is no save).
pub(super) fn groups_of(page: &Page, nth: u32, steps: &mut Steps) -> Vec<El> {
    group_entries(page, nth, steps, &mut Gate::none()).unwrap()
}

pub(super) fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

pub(super) fn sheet_with(cells: &[(&str, &str)]) -> Arc<Sheet> {
    let mut s = Sheet::default();
    for (name, text) in cells {
        s.cells.insert(CellName::new(name), constant(text));
    }
    Arc::new(s)
}

pub(super) fn native_page(id: u32, sheet: Arc<Sheet>) -> NativePage {
    NativePage { id, name_u: None, sheet }
}

/// A document of one page, called `P`, with `id`, `name_u` and `sheet`.
pub(super) fn document(id: u32, name_u: Option<&str>, sheet: Arc<Sheet>) -> Document {
    let mut doc = Document::empty();
    let mut page = Page::new(id, "P");
    page.name_u = name_u.map(Arc::from);
    page.sheet = sheet;
    doc.pages.push(Arc::new(page));
    doc
}

/// A document that holds one master called `name`, against one that holds nothing: a save has a file to write.
pub(super) fn with_master(name: &str) -> Document {
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(diacraft_doc::Master { id: 1, name: Some(Arc::from(name)), ..diacraft_doc::Master::default() }));
    doc
}

pub(super) fn planned(doc: &Document, old: Option<&[u8]>, limits: &crate::Limits) -> Result<Option<Change>, crate::write::WriteError> {
    let (st, none) = (Structure::identity(doc.pages.len()), ShapeIndex::default());
    let elements = Elements { st: &st, held: &none, fresh: &none };
    let entries = crate::write::Entries::default();
    plan(doc, &Document::empty(), &Native::default(), (&elements, &entries), old, limits, &mut crate::write::WriteWork::default())
}

pub(super) fn refused_for(r: &Result<Option<Change>, crate::write::WriteError>, words: &str) -> bool {
    matches!(r, Err(crate::write::WriteError::Unsupported(w)) if w.contains(words))
}

/// The old file is read when it is no bigger than 64 MiB and is refused, in words, past it (checked before it is parsed).
#[test]
fn an_old_file_of_the_most_bytes_is_read_and_one_byte_more_is_refused() {
    let limits = crate::Limits { max_write_bytes: u64::MAX, ..crate::Limits::default() };
    let doc = with_master("m");
    let exact = vec![0u8; MOST_BYTES];
    let r = planned(&doc, Some(&exact), &limits);
    assert!(matches!(r, Ok(Some(Change::Write(_)))), "{r:?}");
    let over = vec![0u8; MOST_BYTES + 1];
    let r = planned(&doc, Some(&over), &limits);
    assert!(refused_for(&r, "more than 64 MiB (it is not written again)"), "{r:?}");
}

/// An attribute holds what the parser's cap says and no more: a master's name of that many bytes is written and one byte more is refused in words.
#[test]
fn a_value_of_the_attribute_cap_is_written_and_one_byte_more_is_refused() {
    let mut limits = crate::Limits::default();
    limits.container.xml.max_attr_bytes = 200;
    let r = planned(&with_master(&"n".repeat(200)), None, &limits);
    assert!(matches!(r, Ok(Some(Change::Write(_)))), "{r:?}");
    let r = planned(&with_master(&"n".repeat(201)), None, &limits);
    assert!(refused_for(&r, "too long for an attribute"), "{r:?}");
}

/// Whether the reader's parser takes the file made of `root` at `limits`: the limits `parse` reads the document file at.
fn reader_parses(root: &El, limits: &crate::Limits) -> bool {
    let bytes = diacraft_container::xml::to_bytes(root, &[], &[], true).unwrap();
    let mut parse_at = parse_limits(limits);
    parse_at.max_nodes = parse_at.max_nodes.min(limits.max_read_xml_nodes);
    diacraft_container::xml::parse_counted(&bytes, &parse_at, &mut diacraft_container::Work::default()).is_ok()
}

/// Whether the writer makes a file of the tree `root` at `limits`.
fn writer_writes(root: El, limits: &crate::Limits) -> bool {
    let doc = Document::empty();
    let after = Native::default().after(&doc, &Structure::identity(doc.pages.len()), &crate::write::Entries::default());
    written(root, limits, &ReadCheck { doc: &doc, after: &after, room: u64::MAX, walk: 0 }).is_ok()
}

fn element(name: &str, attrs: Vec<(String, String)>, children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs, children }
}

/// Item 3: the writer takes the file where the reader's parser takes it, at the depth, the nodes and the attribute width, one step either side of each: a file
/// nested to the reader's depth is written and one level more is refused, as the parser refuses it (the depth had no test); and the same for the nodes and the widest value.
#[test]
fn the_writer_takes_a_file_where_the_readers_parser_takes_it_at_the_depth_the_nodes_and_the_widest_value() {
    let chain = |depth: usize| {
        let mut tree = element("diacraft:x", Vec::new(), Vec::new());
        for _ in 1..depth {
            tree = element("diacraft:x", Vec::new(), vec![Node::El(tree)]);
        }
        tree
    };
    let limits = crate::Limits::default();
    let ceiling = diacraft_container::limits::XML_DEPTH_CEILING;
    for depth in [ceiling - 1, ceiling, ceiling + 1, ceiling + 2] {
        let (writes, parses) = (writer_writes(chain(depth), &limits), reader_parses(&chain(depth), &limits));
        assert_eq!(writes, parses, "depth {depth}: the writer says {writes}, the reader's parser {parses}");
        assert_eq!(writes, depth <= ceiling, "depth {depth}");
    }
    // The nodes: a root with `k` empty children is `k + 1` of them. At `max_read_xml_nodes` of exactly that, and one either side.
    let fan = |k: usize| element("diacraft:x", Vec::new(), (0..k).map(|_| Node::El(element("diacraft:y", Vec::new(), Vec::new()))).collect());
    for nodes in [49usize, 50, 51, 52] {
        let limits = crate::Limits { max_read_xml_nodes: nodes, ..crate::Limits::default() };
        let (writes, parses) = (writer_writes(fan(50), &limits), reader_parses(&fan(50), &limits));
        assert_eq!(writes, parses, "{nodes} nodes for a tree of 51: the writer says {writes}, the reader's parser {parses}");
        assert_eq!(writes, nodes >= 51, "{nodes} nodes for a tree of 51");
    }
    // The widest value of an attribute.
    let wide = |n: usize| element("diacraft:x", vec![("v".to_owned(), "w".repeat(n))], Vec::new());
    let mut limits = crate::Limits::default();
    limits.container.xml.max_attr_bytes = 100;
    for n in [99usize, 100, 101] {
        let (writes, parses) = (writer_writes(wide(n), &limits), reader_parses(&wide(n), &limits));
        assert_eq!(writes, parses, "a value of {n} bytes at 100: the writer says {writes}, the reader's parser {parses}");
        assert_eq!(writes, n <= 100, "a value of {n} bytes at 100");
    }
}

/// A row of a `Connection` section whose `X` and `Y` have the formulas `x` and `y` (none for a constant), numbered `ix`.
fn glue_row(ix: Option<u32>, x: Option<&str>, y: Option<&str>) -> Arc<diacraft_doc::Row> {
    let mut row = diacraft_doc::Row { ix, ..diacraft_doc::Row::default() };
    for (name, formula) in [("X", x), ("Y", y)] {
        let cell = match formula {
            Some(f) => Cell::with_formula(f, Some(Value::from_text("1"))),
            None => constant("0"),
        };
        row.cells.insert(CellName::new(name), cell);
    }
    Arc::new(row)
}

/// The four rows the reader gives every shape, numbered 0 to 3, in a section named `name`.
pub(super) fn four_rows(name: &str) -> diacraft_doc::Section {
    let mut section = diacraft_doc::Section::new(name, None);
    for (ix, (x, y)) in
        [(Some("Width*0.5"), Some("Height")), (None, Some("Height*0.5")), (Some("Width*0.5"), None), (Some("Width"), Some("Height*0.5"))]
            .into_iter()
            .enumerate()
    {
        section.rows.push(glue_row(Some(ix as u32), x, y));
    }
    section
}

/// The standard `Connection` rows are no data of a group, and nothing else is: the count of rows, each row's number and the formulas of each row's place are all part
/// of it (a section the reader would not rebuild is the group's data).
#[test]
fn a_connection_section_is_the_standard_one_only_when_every_row_is() {
    assert!(is_standard_connection(&four_rows("Connection")));
    // A row number out of place, a row with no number (the reader numbers it), a missing row, an extra row.
    let mut section = four_rows("Connection");
    section.rows.get_mut(2).map(Arc::make_mut).unwrap().ix = Some(7);
    assert!(!is_standard_connection(&section), "a row at another place");
    let mut section = four_rows("Connection");
    section.rows.get_mut(2).map(Arc::make_mut).unwrap().ix = None;
    assert!(is_standard_connection(&section), "a row with no number is numbered by its place");
    let mut section = four_rows("Connection");
    section.rows.pop();
    assert!(!is_standard_connection(&section), "three rows");
    let mut section = four_rows("Connection");
    section.rows.push(glue_row(Some(4), Some("Width*0.5"), Some("Height")));
    assert!(!is_standard_connection(&section), "five rows");
    // Each of the two formulas of each row, taken one at a time.
    for at in 0..4 {
        let places =
            [(Some("Width*0.5"), Some("Height")), (None, Some("Height*0.5")), (Some("Width*0.5"), None), (Some("Width"), Some("Height*0.5"))];
        let (x, y) = places[at];
        let mut wrong_x = four_rows("Connection");
        *wrong_x.rows.get_mut(at).map(Arc::make_mut).unwrap() = Arc::unwrap_or_clone(glue_row(Some(at as u32), Some("Width*0.25"), y));
        assert!(!is_standard_connection(&wrong_x), "row {at}: another X");
        let mut wrong_y = four_rows("Connection");
        *wrong_y.rows.get_mut(at).map(Arc::make_mut).unwrap() = Arc::unwrap_or_clone(glue_row(Some(at as u32), x, Some("Height*0.25")));
        assert!(!is_standard_connection(&wrong_y), "row {at}: another Y");
    }
}

/// What a group's own sheet holds that the reader rebuilds: the frame, the pose and the standard `Connection` rows only, and no other section even if its rows are
/// the standard ones; a `Connection` section that is not standard is data.
#[test]
fn what_the_reader_rebuilds_of_a_group_is_its_frame_and_the_standard_connection_rows_and_nothing_else() {
    let mut sheet = Sheet::default();
    for name in ["PinX", "Width", "Angle", "Cost"] {
        sheet.cells.insert(CellName::new(name), constant("1"));
    }
    sheet.sections.push(Arc::new(four_rows("Connection")));
    sheet.sections.push(Arc::new(four_rows("User")));
    let native = group_native(&sheet, true, false);
    assert_eq!(native.cells.len(), 3, "the frame and the pose, and not `Cost`");
    assert!(!native.cells.contains_key("Cost") && native.cells.contains_key("Angle"));
    assert_eq!(native.sections.len(), 1, "the standard `Connection` rows, and not a `User` section that looks like them");
    assert_eq!(native.sections[0].name.as_str(), "Connection");
    let mut odd = Sheet::default();
    let mut section = four_rows("Connection");
    section.rows.pop();
    odd.sections.push(Arc::new(section));
    assert!(group_native(&odd, true, false).sections.is_empty(), "a `Connection` section of three rows is the group's data");
    // A group with no `Connection` section: the reader gives it the standard one, so the sheet it rebuilds holds one.
    let bare = group_native(&Sheet::default(), true, false);
    assert_eq!(bare.sections.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Connection"]);
    assert!(group_native(&Sheet::default(), false, false).sections.is_empty(), "a group with no key of its own is given no entry for that alone");
}

/// A glue point row a `draw:glue-point` of the markup made: a row at `ix` whose element is held with the stamp of the row when it is `valid`, and with another when it is not.
fn held_glue_row(ix: u32, valid: bool) -> Arc<diacraft_doc::Row> {
    let mut row = Arc::unwrap_or_clone(glue_row(Some(ix), Some("Width*0.25"), Some("Height*0.75")));
    let stamp = diacraft_doc::stamp_row(&row);
    let held = diacraft_doc::Held {
        group: diacraft_doc::HeldGroup::Glue,
        stamp: Some(if valid { stamp } else { diacraft_doc::stamp_row(&diacraft_doc::Row::default()) }),
        attrs: diacraft_doc::RawAttrs::from_pairs([("draw:id", ix.to_string().as_str())]),
        kept: diacraft_doc::Passthrough::new(),
    };
    row.ext.make_mut().odf.held = Some(held);
    Arc::new(row)
}

/// **On the model path the rows of a group's own `draw:glue-point` elements are what the markup gives** (the four standard rows, then rows whose element is held with the
/// row's stamp), so a group that holds nothing else has no entry, and with no key of its own is not refused for them; a row whose stamp no longer holds (the point was moved), or
/// a section that is not the standard rows then held ones, is the group's data as before. Off the model path the rows are data, as they were.
#[test]
fn a_groups_own_glue_points_are_what_the_markup_gives_on_the_model_path_only() {
    let sheet_of = |rows: &[Arc<diacraft_doc::Row>]| {
        let mut section = four_rows("Connection");
        section.rows.extend(rows.iter().cloned());
        let mut sheet = Sheet::default();
        sheet.sections.push(Arc::new(section));
        sheet
    };
    let held = sheet_of(&[held_glue_row(4, true), held_glue_row(5, true)]);
    assert_eq!(group_native(&held, true, true).sections.len(), 1, "the model path: the section is the one the markup gives");
    assert!(sheet_sections_equal(&group_native(&held, false, true), &held), "also for a group with no key of its own");
    assert!(group_native(&held, true, false).sections.is_empty(), "off the model path the rows are the group's data");
    let moved = sheet_of(&[held_glue_row(4, true), held_glue_row(5, false)]);
    assert!(group_native(&moved, true, true).sections.is_empty(), "a row whose stamp does not hold is data");
    let no_element = sheet_of(&[glue_row(Some(4), Some("Width*0.25"), Some("Height*0.75"))]);
    assert!(group_native(&no_element, true, true).sections.is_empty(), "a row with no element held is data");
    // Held rows after fewer than the four standard ones are no rebuilt section.
    let mut short = four_rows("Connection");
    short.rows.pop();
    short.rows.push(held_glue_row(4, true));
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(short));
    assert!(group_native(&sheet, true, true).sections.is_empty(), "three standard rows and a held one");
}

/// Whether the sections of two sheets are the same (the `Arc`s need not be).
fn sheet_sections_equal(a: &Sheet, b: &Sheet) -> bool {
    a.sections.len() == b.sections.len() && a.sections.iter().zip(b.sections.iter()).all(|(x, y)| x.rows.len() == y.rows.len() && x.name == y.name)
}

/// A page of groups, one for each of `names` (a group of id 10, 20, ... holding a shape of the next id), each with the cell `Cost` when `cost` says so.
pub(super) fn page_of_groups(names: &[Option<&str>], cost: Option<&str>) -> Page {
    let groups: Vec<Arc<diacraft_doc::Shape>> = names
        .iter()
        .enumerate()
        .map(|(k, name)| {
            let id = 10 * (u32::try_from(k).unwrap() + 1);
            let mut g = diacraft_doc::Shape::new(id);
            g.name_u = name.map(Arc::from);
            g.name = g.name_u.clone();
            g.children = diacraft_doc::ShapeList::from_vec(vec![Arc::new(diacraft_doc::Shape::new(id + 1))]);
            g.kind = diacraft_doc::ShapeType::Group;
            if let Some(c) = cost {
                Arc::make_mut(&mut g.sheet).cells.insert(CellName::new("Cost"), constant(c));
            }
            Arc::new(g)
        })
        .collect();
    let mut page = Page::new(1, "P");
    page.shapes = diacraft_doc::ShapeList::from_vec(groups);
    page
}

/// The groups of a page that need a key are the ones [`group_entries_of`] makes an entry for: one with a cell beyond its frame, one that holds no connection points, one linked
/// to a master, one a `Connect` row names; a group that holds none of these (the four standard connection points the reader gives a group a file had, and its members) needs none, and the
/// walk costs a step for each shape and each cell, and stops past its room.
#[test]
fn a_group_needs_a_key_when_it_holds_data_no_connection_points_a_link_to_a_master_or_an_id_another_shape_names() {
    // The groups of the page as a file gives them: each with the four standard connection points.
    let as_read = |names: &[Option<&str>], cost: Option<&str>| {
        let mut page = page_of_groups(names, cost);
        for at in 0..page.shapes.len() {
            let group = Arc::make_mut(page.shapes.get_mut(at).unwrap());
            Arc::make_mut(&mut group.sheet).sections.push(Arc::new(four_rows("Connection")));
        }
        page
    };
    let ids = |page: &Page| {
        let keys = groups_needing_a_key(page, u64::MAX);
        assert!(!keys.over);
        let mut ids: Vec<u32> = keys.ids.into_iter().collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(ids(&as_read(&[None, Some("A")], None)), Vec::<u32>::new(), "nothing on them but the four points");
    assert_eq!(ids(&as_read(&[None, Some("A")], Some("1"))), [10, 20], "a cell of their own");
    assert_eq!(ids(&page_of_groups(&[None, Some("A")], None)), [10, 20], "no connection points: the entry says so");
    let mut linked = as_read(&[None, None], None);
    Arc::make_mut(linked.shapes.get_mut(1).unwrap()).master_shape = Some(4);
    assert_eq!(ids(&linked), [20], "a link to a master's shape");
    let mut named = as_read(&[None, None], None);
    named.connects =
        diacraft_doc::Connects::from_vec(vec![diacraft_doc::Connect { from_sheet: 11, to_sheet: 10, ..diacraft_doc::Connect::default() }]);
    assert_eq!(ids(&named), [10], "an `ID` a connection names");
    // A page that holds no group costs nothing but the look at its top level, and a walk past its room stops and says so.
    let plain = Page::new(1, "P");
    assert_eq!(groups_needing_a_key(&plain, 0), GroupKeys::default());
    let many = as_read(&[None; 50], Some("1"));
    let full = groups_needing_a_key(&many, u64::MAX);
    let short = groups_needing_a_key(&many, full.steps / 2);
    assert!(short.over && short.ids.len() < full.ids.len() && short.steps <= full.steps / 2, "{short:?} {full:?}");
}
