//! The workflow stencils through the public commands, held against the M20 vectors of their specs ([`vectors`]).

mod vectors;

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, ShapeRef, SheetRef};
use serde_json::{Value, json};
use vectors::{STENCILS, VECTORS, Vector};

use crate::Session;
use crate::draw::connection_points;
use crate::stencil::meta::{Points, Sizes};

const MM_PER_INCH: f64 = 25.4;
/// Where a test drops a shape: its centre, in page inches.
const AT: (f64, f64) = (4.0, 5.0);

/// The side, in pixels, a master's box is drawn at by [`picture_of`].
const PIXELS: u32 = 96;
/// The margin round that box, in pixels.
const MARGIN: u32 = 8;

/// One master of every kind of the family.
const OF_EVERY_KIND: [&str; 14] = [
    "workflow-objects.customer",
    "workflow-departments-3d.bank",
    "workflow-actions.assign-a-task",
    "workflow-actions-classic.set-field",
    "workflow-conditions.if-any-value-equals-value",
    "workflow-conditions-classic.created-by",
    "workflow-terminators-classic.start",
    "workflow-stages-steps.stage",
    "workflow-stages-steps.simple-stage",
    "workflow-stages-steps.start-parallel-process",
    "workflow-stages-steps.start",
    "workflow-stages-steps.enter",
    "workflow-stages-steps.compound-condition",
    "workflow-objects-3d.dynamic-connector",
];

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

fn blank() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    s
}

/// A new drawing whose page is metric: a millimetre on paper is a millimetre of the drawing.
fn metric() -> Session {
    let mut s = blank();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    s
}

fn drop_at(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn drop_master(master: &str) -> (Session, u32) {
    let mut s = metric();
    let id = drop_at(&mut s, master, AT);
    (s, id)
}

/// The shape `id` of page 1.
fn shape_ref(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(1), id).unwrap()
}

/// The number of a cell of a shape, found by inheritance, in the model's own unit (inches, radians).
fn number(s: &Session, id: u32, address: CellAddr) -> Option<f64> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(shape_ref(s, id));
    Resolver::new(doc).resolve(&sheet, &address)?.value.cell?.value.as_ref()?.number()
}

fn cell(s: &Session, id: u32, name: &str) -> Option<f64> {
    number(s, id, CellAddr::direct(name))
}

/// The text of a cell of a named row of a section.
fn row_text(s: &Session, id: u32, section: &str, row: &str, cell: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(shape_ref(s, id));
    let address = CellAddr::in_row(section, None, RowKey::name(row), cell);
    let found = Resolver::new(doc).resolve(&sheet, &address)?;
    Some(found.value.cell?.value.as_ref()?.text().to_owned())
}

/// The shape that holds the words of the shape `id`: itself, or, for a group whose `IsTextEditTarget` is 0, the member on top of it, which is where typing goes and where
/// an `.odg` save can take a text.
fn holder(s: &Session, id: u32) -> u32 {
    if cell(s, id, "IsTextEditTarget") != Some(0.0) {
        return id;
    }
    let doc = s.document().unwrap();
    doc.shape(&shape_ref(s, id)).and_then(|shape| shape.children.len().checked_sub(1).and_then(|k| shape.children.get(k)).map(|m| m.id)).unwrap_or(id)
}

/// The text the shape shows: its holder's own, else its master's.
fn shown(s: &Session, id: u32) -> String {
    let id = holder(s, id);
    let doc = s.document().unwrap();
    let at = shape_ref(s, id);
    crate::draw::shown_parts_with(&Resolver::new(doc), &at)
        .iter()
        .filter_map(|part| match part {
            diacraft_doc::TextPart::Chars(text) => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn master_of(id: &str) -> &'static crate::stencil::MasterSpec {
    crate::stencil::find_master(id).unwrap_or_else(|| panic!("{id} is a built-in master"))
}

#[test]
fn the_twelve_stencils_are_offered_closed_under_flowchart_and_list_their_masters_in_order() {
    assert_eq!(VECTORS.len(), 290);
    assert_eq!(STENCILS.iter().map(|s| s.2).sum::<usize>(), 290);
    let mut s = blank();
    let list = run(&mut s, "stencil.list", json!({}));
    let open: BTreeSet<&str> = list["stencils"].as_array().unwrap().iter().filter_map(|e| e["id"].as_str()).collect();
    for (id, title, count) in STENCILS {
        assert!(!open.contains(id), "{id}: closed in a new session");
        let entry = list["available"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is offered"));
        assert_eq!(entry["name"], title, "{id}");
        assert_eq!(entry["category"], "Flowchart", "{id}");
        let shown = VECTORS.iter().filter(|v| v.stencil == id && !v.hidden).count();
        assert!(shown <= count, "{id}");
        assert_eq!(entry["masters_total"].as_u64(), Some(shown as u64), "{id}: the masters a person sees");
    }
    for (id, ..) in STENCILS {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    let list = run(&mut s, "stencil.list", json!({}));
    for (id, ..) in STENCILS {
        let entry = list["stencils"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is open"));
        let got: Vec<(String, String)> = entry["masters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned()))
            .collect();
        let want: Vec<(String, String)> =
            VECTORS.iter().filter(|v| v.stencil == id && !v.hidden).map(|v| (v.id.to_owned(), v.name.to_owned())).collect();
        assert_eq!(got, want, "{id}: the shown masters, in DiaCraft's order");
    }
}

#[test]
fn every_one_of_the_290_ids_is_one_drawable_master_with_an_identity_of_its_own() {
    let mut guids = BTreeSet::new();
    for v in &VECTORS {
        let m = master_of(v.id);
        assert_eq!((m.id, m.name, m.is_hidden()), (v.id, v.name, v.hidden), "{}", v.id);
        assert!(guids.insert(m.guid()), "{}: an identity of its own", v.id);
        let stencil = crate::stencil::find_stencil(v.stencil).unwrap();
        assert!(crate::stencil::find_master_in(stencil, v.id).is_some(), "{}", v.id);
    }
    assert_eq!(guids.len(), 290);
    // A hidden master stays out of a listing and drops by its id all the same.
    let hidden: Vec<&Vector> = VECTORS.iter().filter(|v| v.hidden).collect();
    assert_eq!(hidden.len(), 8);
    for v in hidden {
        let (s, id) = drop_master(v.id);
        assert!(cell(&s, id, "Width").unwrap() > 0.0, "{}", v.id);
    }
}

/// The size a drop of a vector's master has, in inches.
fn want_size(v: &Vector) -> Option<(f64, f64)> {
    v.size_mm.map(|(w, h)| (w / MM_PER_INCH, h / MM_PER_INCH))
}

#[test]
fn every_master_drops_at_its_observed_size_with_its_connection_points_and_text_format() {
    let mut wrong: Vec<String> = Vec::new();
    for v in &VECTORS {
        let (s, id) = drop_master(v.id);
        if let Some((w, h)) = want_size(v) {
            let got = (cell(&s, id, "Width").unwrap(), cell(&s, id, "Height").unwrap());
            if (got.0 - w).abs() > 1e-6 || (got.1 - h).abs() > 1e-6 {
                wrong.push(format!("{}: size {got:?} for {:?} mm", v.id, v.size_mm.unwrap()));
            }
        }
        if let Some(mm) = v.line_mm {
            let at = |name: &str| cell(&s, id, name).unwrap();
            let long = (at("EndX") - at("BeginX")).hypot(at("EndY") - at("BeginY")) * MM_PER_INCH;
            if (long - mm).abs() > 0.01 {
                wrong.push(format!("{}: a line of {long:.3} mm for {mm}", v.id));
            }
        }
        let mut points: Vec<(f64, f64)> = connection_points(s.document().unwrap(), 1, id)
            .iter()
            .map(|p| {
                let (w, h) = want_size(v).unwrap_or((1.0, 1.0));
                ((p.x - (AT.0 - w / 2.0)) / w, (p.y - (AT.1 - h / 2.0)) / h)
            })
            .collect();
        let mut want = v.points.to_vec();
        points.sort_by(|a, b| a.partial_cmp(b).unwrap());
        want.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let near = points.len() == want.len() && points.iter().zip(&want).all(|(a, b)| (a.0 - b.0).abs() < 0.0015 && (a.1 - b.1).abs() < 0.0015);
        if !near {
            wrong.push(format!("{}: points {points:?} for {want:?}", v.id));
        }
        let words = holder(&s, id);
        let size = number(&s, words, CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap_or_default() * 72.0;
        let across = number(&s, words, CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"));
        let down = cell(&s, words, "VerticalAlign");
        if (size - v.text_pt).abs() > 1e-6 || across != Some(1.0) || down != Some(1.0) {
            wrong.push(format!("{}: text {size} pt, {across:?}, {down:?}, for {} pt, centre, middle", v.id, v.text_pt));
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_catalogue_holds_for_each_master_the_observed_layer_size_and_point_count_and_what_is_not_known() {
    for v in &VECTORS {
        let m = master_of(v.id);
        assert_eq!(m.layers_in(None), v.layer.into_iter().collect::<Vec<_>>().as_slice(), "{}", v.id);
        let held = m.catalog().unwrap_or_else(|| panic!("{}: in the catalogue", v.id));
        assert!(!held.unknown.is_empty(), "{}: what is not known is said", v.id);
        let (w, h) = v.size_mm.unwrap_or_else(|| (v.line_mm.unwrap(), 0.0));
        let Sizes::Observed { us: None, metric: Some(size) } = held.sizes else { panic!("{}: one observed metric size, {:?}", v.id, held.sizes) };
        assert!((size.width - w / MM_PER_INCH).abs() < 1e-9 && (size.height - h / MM_PER_INCH).abs() < 1e-9, "{}: {size:?}", v.id);
        assert_eq!(held.points, Points::Observed(u16::try_from(v.points.len()).unwrap()), "{}", v.id);
    }
}

/// The ids of the stencil's Quick Shapes in a new drawing, in order.
fn quick_of(s: &mut Session, stencil: &str) -> Vec<String> {
    let answer = run(s, "stencil.quick", json!({"stencil": stencil}));
    answer["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_spec_ids_and_the_reference_name_of_the_renamed_master_find_the_masters_and_a_search_reads_the_words() {
    for v in &VECTORS {
        // The specs write the line of a 3-D stencil as `(connector)`.
        let slash = if v.line_mm.is_some() { format!("{}/(connector)", v.stencil) } else { v.id.replacen('.', "/", 1) };
        assert_eq!(crate::stencil::find_master(&slash).map(|m| m.id), Some(v.id), "{slash}");
    }
    let renamed = "workflow-conditions.person-is-a-valid-site-user";
    assert_eq!(crate::stencil::find_master("Person is a valid SharePoint user").map(|m| m.id), Some(renamed));
    let mut s = blank();
    let found = |s: &mut Session, text: &str| run(s, "stencil.search", json!({"text": text})).to_string();
    assert!(found(&mut s, "person is a valid sharepoint user").contains(renamed), "the reference name is a search word");
    assert!(found(&mut s, "customer segment").contains("workflow-objects.customer-segment"));
    assert!(found(&mut s, "treasurer").contains("workflow-departments-3d.treasurer"));
}

#[test]
fn the_reference_title_of_each_stencil_diacraft_names_otherwise_is_kept_with_its_id() {
    let differ = [
        "workflow-actions",
        "workflow-actions-classic",
        "workflow-conditions",
        "workflow-conditions-classic",
        "workflow-stages-steps",
        "workflow-terminators-classic",
    ];
    assert_eq!(super::masters::REFERENCE_TITLES.map(|(_, id)| id), differ);
    for (title, id) in super::masters::REFERENCE_TITLES {
        let stencil = crate::stencil::find_stencil(id).unwrap_or_else(|| panic!("{id}"));
        assert!(title.contains("SharePoint 201") && title != stencil.name, "{id}: {title}");
        // A command takes the reference title for the stencil; no listing says it.
        let mut session = blank();
        let answer = run(&mut session, "stencil.open", json!({"id": title}));
        assert_eq!(answer["id"], id, "{title}");
        assert!(!run(&mut session, "stencil.list", json!({})).to_string().contains(title), "{title} is input only");
    }
}

#[test]
fn each_stencil_starts_with_the_quick_shapes_its_spec_names() {
    let mut s = blank();
    for (id, ..) in STENCILS {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    let named = ["if-any-value-equals-value", "created-by-a-specific-person", "created-in-a-specific-date-span", "modified-in-a-specific-date-span"];
    assert_eq!(quick_of(&mut s, "workflow-conditions"), named.map(|m| format!("workflow-conditions.{m}")));
    assert_eq!(quick_of(&mut s, "workflow-stages-steps"), ["workflow-stages-steps.stage", "workflow-stages-steps.loop-with-condition"]);
    // The tester saw no divider in Terminators (`not seen`): DiaCraft's own rule applies, the first shown masters.
    assert_eq!(
        quick_of(&mut s, "workflow-terminators-classic"),
        VECTORS.iter().filter(|v| v.stencil == "workflow-terminators-classic").map(|v| v.id.to_owned()).collect::<Vec<_>>()
    );
}

#[test]
fn the_menu_of_each_classic_workflow_master_holds_the_observed_items_and_a_tagged_row_is_on_no_menu() {
    for v in VECTORS.iter().filter(|v| v.line_mm.is_none() && !v.menu.is_empty()) {
        let (mut s, id) = drop_master(v.id);
        let answer = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
        let items: Vec<&str> = answer["items"].as_array().unwrap().iter().map(|i| i["menu"].as_str().unwrap().trim_start_matches('%')).collect();
        assert_eq!(items, v.menu, "{}", v.id);
        assert_eq!(answer["items"][0]["at_bottom"], true, "{}", v.id);
        assert_eq!(answer["items"][0]["enabled"], true, "{}: it opens Shape Data", v.id);
    }
    // The rows of the later notation belong to the reference's action tag, which is not made: held, and on no menu.
    for (master, rows, first, last) in [
        ("workflow-actions.assign-a-task", 4, "Task Settings", "%Properties..."),
        ("workflow-actions.send-an-email", 2, "Email", "%Properties..."),
        ("workflow-actions.call-http-web-service", 6, "Http Request", "%Properties..."),
        ("workflow-conditions.if-any-value-equals-value", 4, "Value", "%Properties..."),
        ("workflow-stages-steps.start-parallel-process", 1, "Properties", "Properties"),
    ] {
        let (mut s, id) = drop_master(master);
        let answer = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
        assert!(answer["items"].as_array().unwrap().is_empty(), "{master}: {answer}");
        let names: Vec<String> = (1..=rows).filter_map(|n| row_text(&s, id, "Actions", &format!("Row_{n}"), "Menu")).collect();
        assert_eq!(names.len(), rows, "{master}: {names:?}");
        assert_eq!((names.first().unwrap().as_str(), names.last().unwrap().as_str()), (first, last), "{master}");
    }
}

#[test]
fn a_box_of_the_workflow_shows_its_name_on_drop_and_a_pictogram_shows_none() {
    for (master, text) in [
        ("workflow-actions.assign-a-task", "Assign a task"),
        ("workflow-actions-classic.set-field", "Set field in current item"),
        ("workflow-actions-classic.set-time", "Set time portion of date/time field"),
        ("workflow-conditions-classic.created-by", "Created by a specified person"),
        ("workflow-conditions-classic.file-type", "File is a specific type"),
        ("workflow-conditions.person-is-a-valid-site-user", "Person is a valid site user"),
        ("workflow-stages-steps.compound-condition", "Compound condition"),
        ("workflow-stages-steps.stage", "Title"),
        ("workflow-objects.person", ""),
        ("workflow-departments-3d.accounting", ""),
    ] {
        let (s, id) = drop_master(master);
        assert_eq!(shown(&s, id), text, "{master}");
    }
}

/// The formulas and values of the text block of `words` and of the handle of the shape `id`, for a failure to say.
fn text_cells(s: &Session, id: u32, words: u32) -> Vec<String> {
    let doc = s.document().unwrap();
    let found = |shape: u32, address: CellAddr| {
        let sheet = SheetRef::Shape(shape_ref(s, shape));
        Resolver::new(doc).resolve(&sheet, &address).and_then(|f| f.value.cell.map(|c| format!("{address:?}: {:?} {:?}", c.formula, c.value)))
    };
    ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight"]
        .iter()
        .filter_map(|n| found(words, CellAddr::direct(n)))
        .chain(["X", "Y"].iter().filter_map(|n| found(id, CellAddr::in_row("Control", None, RowKey::name("TextPosition"), n))))
        .collect()
}

#[test]
fn the_name_of_a_pictogram_stands_below_it_and_stays_level_when_the_shape_is_turned() {
    for master in ["workflow-objects.customer", "workflow-objects-3d.customer", "workflow-steps.start", "workflow-departments.bank"] {
        let (mut s, id) = drop_master(master);
        let (width, height) = (cell(&s, id, "Width").unwrap(), cell(&s, id, "Height").unwrap());
        let words = holder(&s, id);
        run(&mut s, "shape.set_text", json!({"id": words, "text": "Buyer"}));
        let (tall, pin) = (
            cell(&s, words, "TxtHeight").unwrap(),
            cell(&s, words, "TxtPinY").unwrap_or_else(|| panic!("{master}: {:?}", text_cells(&s, id, words))),
        );
        assert!(tall > 0.1 && tall < height, "{master}: one line of text, {tall}");
        assert!((pin + tall / 2.0).abs() < 1e-6, "{master}: the block's top is the box's foot, {pin} for {tall}");
        assert!((cell(&s, words, "TxtPinX").unwrap() - width / 2.0).abs() < 1e-6, "{master}");
        assert!(cell(&s, words, "TxtWidth").unwrap() > 0.2, "{master}: as wide as its words");
        run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 15.0}));
        let level = cell(&s, words, "TxtAngle").unwrap();
        assert!((level + 15f64.to_radians()).abs() < 1e-9, "{master}: level, {level}");
        // The Reposition Text handle moves the block, and a drag of it keeps the block where it was put.
        assert_eq!(row_text(&s, id, "Control", "TextPosition", "Prompt").as_deref(), Some("Reposition Text"), "{master}");
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Controls.TextPosition.Y", "formula": "-0.5 in"}));
        assert!((cell(&s, words, "TxtPinY").unwrap() + 0.5).abs() < 1e-9, "{master}");
    }
}

#[test]
fn a_3_d_master_is_another_drawing_than_its_2_d_pair_with_no_point_and_no_layer() {
    let pairs =
        [("workflow-objects", "workflow-objects-3d"), ("workflow-departments", "workflow-departments-3d"), ("workflow-steps", "workflow-steps-3d")];
    let key = |name: &str| name.to_ascii_lowercase().replace(['-', ' '], "");
    let mut compared = 0;
    for (flat, solid) in pairs {
        let flats: BTreeMap<String, &Vector> = VECTORS.iter().filter(|v| v.stencil == flat).map(|v| (key(v.name), v)).collect();
        for v in VECTORS.iter().filter(|v| v.stencil == solid && v.line_mm.is_none()) {
            let Some(other) = flats.get(&key(v.name)) else { continue };
            compared += 1;
            let (a, b) = (master_of(other.id), master_of(v.id));
            assert_ne!(a.guid(), b.guid(), "{}", v.id);
            assert_eq!(b.connection_offsets().len(), 0, "{}: no connection point", v.id);
            assert!(b.layers_in(None).is_empty(), "{}: no layer", v.id);
            // The 3-D drawing has the picture's own parts and more: the faces of the relief behind its bodies.
            let paths = |id: &str| {
                let (s, shape) = drop_master(id);
                let doc = s.document().unwrap();
                let at = shape_ref(&s, shape);
                let members = doc.shape(&at).unwrap().children.len();
                (0..members)
                    .map(|k| {
                        Resolver::new(doc)
                            .effective_sections(&SheetRef::Shape(at.child(u32::try_from(k).unwrap())), "Geometry")
                            .unwrap_or_default()
                            .len()
                    })
                    .sum::<usize>()
            };
            let (two, three) = (paths(other.id), paths(v.id));
            assert!(three > two, "{}: {three} paths for {two} of {}", v.id, other.id);
        }
    }
    assert!(compared >= 60, "{compared} pairs compared");
}

/// The shape a drop of `master` makes, drawn by the product's renderer with its box stretched to [`PIXELS`] a side on white paper: the pixels (premultiplied RGBA) and what the renderer left out.
fn picture_of(master: &str) -> (Vec<u8>, Vec<diacraft_render::Skipped>) {
    let (s, id) = drop_master(master);
    // A line has no height: it is looked at in a band of a quarter inch round it.
    let width = cell(&s, id, "Width").unwrap().max(0.05);
    let height = cell(&s, id, "Height").unwrap().abs().max(0.25);
    let (across, down) = (f64::from(PIXELS) / width, f64::from(PIXELS) / height);
    let (left, top) = (AT.0 - width / 2.0, AT.1 + height / 2.0);
    let side = PIXELS + 2 * MARGIN;
    let to_px = kurbo::Affine::new([across, 0.0, 0.0, -down, f64::from(MARGIN) - left * across, f64::from(MARGIN) + top * down]);
    let view = diacraft_render::View { to_px, width: side, height: side };
    let frame = diacraft_render::Renderer::new().render(s.document().unwrap(), 1, &view);
    (frame.rgba_premul, frame.skipped)
}

/// The share of the pixels of a picture that are not the white of the paper.
#[expect(clippy::cast_precision_loss, reason = "a picture is 112 pixels a side, so its pixel counts are below 2^53")]
fn inked(pixels: &[u8]) -> f64 {
    let (drawn, all) = (pixels.as_chunks::<4>().0.iter().filter(|p| p[..3].iter().any(|c| *c < 250)).count(), pixels.len() / 4);
    drawn as f64 / all as f64
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "a picture is 112 pixels a side, so its pixel counts are below 2^53")]
fn every_master_draws_ink_on_the_page_and_each_3_d_picture_draws_differently_from_its_flat_pair() {
    let mut wrong: Vec<String> = Vec::new();
    let mut seen: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    for v in &VECTORS {
        let (pixels, skipped) = picture_of(v.id);
        if !skipped.is_empty() {
            wrong.push(format!("{}: left out {skipped:?}", v.id));
        }
        // A line covers little of its band; a drawing covers some of its box and never all of the margin round it.
        let (share, least) = (inked(&pixels), if v.line_mm.is_some() { 0.005 } else { 0.03 });
        if share < least {
            wrong.push(format!("{}: {share:.4} of the picture is inked", v.id));
        }
        seen.insert(v.id, pixels);
    }
    let pairs =
        [("workflow-objects", "workflow-objects-3d"), ("workflow-departments", "workflow-departments-3d"), ("workflow-steps", "workflow-steps-3d")];
    let key = |name: &str| name.to_ascii_lowercase().replace(['-', ' '], "");
    let mut compared = 0;
    for (flat, solid) in pairs {
        let flats: BTreeMap<String, &Vector> = VECTORS.iter().filter(|v| v.stencil == flat).map(|v| (key(v.name), v)).collect();
        for v in VECTORS.iter().filter(|v| v.stencil == solid && v.line_mm.is_none()) {
            let Some(other) = flats.get(&key(v.name)) else { continue };
            compared += 1;
            let changed = seen[other.id].as_chunks::<4>().0.iter().zip(seen[v.id].as_chunks::<4>().0).filter(|(a, b)| a != b).count();
            let share = changed as f64 / (seen[v.id].len() / 4) as f64;
            if share < 0.05 {
                wrong.push(format!("{}: {share:.3} of its pixels differ from {}", v.id, other.id));
            }
        }
    }
    assert!(compared >= 60, "{compared} pairs compared");
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// The catalogue cuts a master past 64 `Geometry` sections, 1,024 rows or 32 members, and a window reads at most eight sections of a shape: a picture past any of them would lose parts.
#[test]
fn every_master_stays_within_the_catalogue_s_caps_and_no_member_is_cut_by_a_window() {
    let mut wrong = Vec::new();
    for v in &VECTORS {
        let m = master_of(v.id);
        let Some(def) = super::def_of(m) else {
            wrong.push(format!("{}: no data", v.id));
            continue;
        };
        let layers = super::build::tests::layer_count(def);
        let mut doc = diacraft_doc::Document::new_blank();
        let id = crate::stencil::ensure_master(&mut doc, m).unwrap();
        let top = doc.master(id).unwrap().shapes.get(0).unwrap().clone();
        let (mut sections, mut rows, mut most) = (0, 0, 0);
        for shape in std::iter::once(&top).chain(top.children.iter()) {
            let here: Vec<_> = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
            sections += here.len();
            rows += here.iter().map(|s| s.rows.len()).sum::<usize>();
            most = most.max(here.len());
        }
        let members = top.children.len();
        if layers > super::build::MAX_PICTURE_MEMBERS || members > 32 || sections > 64 || rows > 1_024 || most > 8 {
            wrong.push(format!("{}: {layers} layers, {members} members, {sections} sections, {rows} rows, {most} in one member", v.id));
        }
    }
    assert!(wrong.is_empty(), "{} masters past a cap:\n{}", wrong.len(), wrong.join("\n"));
}

/// What a drawing holds of each shape of its first page: its master's GUID, its width and height, and the words it shows.
fn held(s: &Session) -> Vec<(Option<String>, f64, f64, String)> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes
        .iter()
        .map(|shape| {
            let guid = shape.master.and_then(|m| doc.master(m)).and_then(|m| m.unique_id.as_deref().map(str::to_ascii_uppercase));
            (guid, cell(s, shape.id, "Width").unwrap(), cell(s, shape.id, "Height").unwrap(), shown(s, shape.id))
        })
        .collect()
}

#[test]
fn a_master_of_every_kind_saves_to_the_three_formats_with_no_warning_and_reads_back_with_its_master_size_and_words() {
    let dir = std::env::temp_dir().join(format!("diacraft-workflow-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut wrong: Vec<String> = Vec::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = metric();
        for (n, master) in (0u32..).zip(OF_EVERY_KIND) {
            let id = drop_at(&mut s, master, (1.5 + 2.5 * f64::from(n % 3), 1.5 + 2.2 * f64::from(n / 3)));
            // A name typed on a pictogram goes where typing goes.
            if master.contains("objects.") || master.contains("departments") {
                let words = holder(&s, id);
                run(&mut s, "shape.set_text", json!({"id": words, "text": "Buyer"}));
            }
        }
        let path = dir.join(format!("every-kind.{ext}"));
        let saved = match s.execute("file.save_as", &json!({"path": path})) {
            Ok(answer) => answer,
            Err(e) => {
                wrong.push(format!("{ext}: {e}"));
                continue;
            }
        };
        if saved["warnings"].as_array().is_some_and(|w| !w.is_empty()) {
            wrong.push(format!("{ext}: {}", saved["warnings"]));
        }
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path}));
        let (made, read) = (held(&s), held(&again));
        assert_eq!(made.len(), OF_EVERY_KIND.len(), "{ext}");
        if made.len() != read.len() {
            wrong.push(format!("{ext}: {} shapes read for {}", read.len(), made.len()));
            continue;
        }
        for (master, (a, b)) in OF_EVERY_KIND.iter().zip(made.iter().zip(&read)) {
            // An `.odg` keeps lengths in hundredths of a millimetre.
            let near = (a.1 - b.1).abs() < 1e-3 && (a.2.abs() - b.2.abs()).abs() < 1e-3;
            if a.0 != b.0 || !near || a.3 != b.3 {
                wrong.push(format!("{ext}: {master}: {a:?} read as {b:?}"));
            }
        }
    }
    std::fs::remove_dir_all(&dir).ok();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn nothing_a_person_reads_names_a_vendor_or_a_product_of_the_reference() {
    let mut s = blank();
    for (id, ..) in STENCILS {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    let list = run(&mut s, "stencil.list", json!({}));
    let mut said = vec![list.to_string()];
    for v in &VECTORS {
        let (mut s, id) = drop_master(v.id);
        said.push(shown(&s, id));
        said.push(run(&mut s, "shape.actions", json!({"id": id, "page": 1})).to_string());
        said.push(row_text(&s, id, "Actions", "Row_1", "Menu").unwrap_or_default());
    }
    for text in said {
        assert_eq!(vendor_word(&text), None, "{text:.200}");
    }
    assert_eq!(vendor_word(concat!("open it in Vi", "sio")), Some(concat!("vi", "sio")));
    assert_eq!(vendor_word("International division"), None);
}

/// The first name of a vendor or of a product of the reference that `text` holds as a word.
fn vendor_word(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    let words: BTreeSet<&str> = lower.split(|c: char| !c.is_ascii_alphanumeric()).collect();
    ["sharepoint", "microsoft", concat!("vi", "sio")]
        .into_iter()
        .find(|word| words.contains(word))
        .or_else(|| lower.contains("power automate").then_some("power automate"))
}
