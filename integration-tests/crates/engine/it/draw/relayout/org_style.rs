//! The twelve organization chart style families on the existing position shapes. The tests hold the command surface (`orgchart.styles`, `orgchart.change_style`) to the
//! written recipes in `docs/design/decorative-sets/0.2.6/MANIFEST.md` (the names, the board cells, the inks and the dimensions, which the recipe rows are read for here), and hold the
//! chart to what a style must not change: the shapes, the people, the data, the links, the connectors, the places and the picture.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, Resolver, RowKey, SectionKey, SheetRef, Text, TextPart, Value as CellValue, WriteOrigin};
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::{org, org_style};
use diacraft_engine::draw::{shape_corners, text_view};
use diacraft_fonts::FontDb;
use diacraft_render::{TextFit, View, page_paper_size, with_text_measurer};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, PINNED};
use crate::{blank_session, check_session, run, snapshot};

const MANIFEST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/design/decorative-sets/0.2.6/MANIFEST.md"));

/// The ids of the twelve families in board order, with their names.
const FAMILIES: [(&str, &str); 12] = [
    ("tide-ledger", "Tide Ledger"),
    ("shell-locket", "Shell Locket"),
    ("reed-post", "Reed Post"),
    ("folio-stack", "Folio Stack"),
    ("harbor-caps", "Harbor Caps"),
    ("pebble-ledge", "Pebble Ledge"),
    ("kelp-clip", "Kelp Clip"),
    ("ink-lantern", "Ink Lantern"),
    ("estuary-pair", "Estuary Pair"),
    ("weathered-sail", "Weathered Sail"),
    ("quay-badge", "Quay Badge"),
    ("salt-pillar", "Salt Pillar"),
];

const PAPER: &str = "#efe9dc";
const INK: &str = "#0b0b0c";
const TEAL: &str = "#007a8c";
const MIST: &str = "#c3dcd6";
const RUST: &str = "#ae6549";

/// The families an `.odg` opened from a file takes into that file by Save (`docs/file-format-parity.md`).
const SAVED_INTO_AN_ODG: [&str; 12] = [
    "tide-ledger",
    "shell-locket",
    "reed-post",
    "folio-stack",
    "harbor-caps",
    "pebble-ledge",
    "kelp-clip",
    "ink-lantern",
    "estuary-pair",
    "weathered-sail",
    "quay-badge",
    "salt-pillar",
];

// ------------------------------------------------------------------------------------------------------------------ the recipe's live name and role text

/// The most a family makes a name or a title: the recipe's 11 px at 96 to the inch, in inches of paper (8.25 pt); and the least it fits one down to (5 pt).
const CAP: f64 = 11.0 / 96.0;
const FLOOR: f64 = 5.0 / 72.0;

/// The families whose words have the whole width of a card but its padding.
const WIDE_WORDS: [&str; 6] = ["tide-ledger", "folio-stack", "harbor-caps", "kelp-clip", "ink-lantern", "weathered-sail"];

/// The size the 0.2.5 positions dropped a name with (10 points), a size a person gives a run here.
const NAME_SIZE: f64 = 10.0 / 72.0;
/// The size the shipped positions drop their words with, the name's and the title's (8 pt).
const DROPPED: f64 = 8.0 / 72.0;

/// A section of a shape's geometry: its flags and the rows, each its type and its numbers.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    no_fill: bool,
    no_line: bool,
    no_show: bool,
    rows: Vec<(String, Vec<(String, f64)>)>,
}

/// The chart of the board: an executive, two managers under them and one position under each manager; a name and a title for each; a picture on the first manager when `picture`; and an
/// unrelated rectangle with words of its own.
struct Chart {
    boss: u32,
    managers: [u32; 2],
    reports: [u32; 2],
    other: u32,
}

impl Part {
    fn kinds(&self) -> Vec<&str> {
        self.rows.iter().map(|r| r.0.as_str()).collect()
    }

    /// The box of the points the rows name (`X`, `Y`).
    fn bounds(&self) -> (f64, f64, f64, f64) {
        let mut b = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for (_, cells) in &self.rows {
            let get = |n: &str| cells.iter().find(|c| c.0 == n).map(|c| c.1);
            if let (Some(x), Some(y)) = (get("X"), get("Y")) {
                b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            }
        }
        b
    }
}

impl Chart {
    fn positions(&self) -> [u32; 5] {
        [self.boss, self.managers[0], self.managers[1], self.reports[0], self.reports[1]]
    }
}

/// A recipe row of the manifest: (row, column, name, geometry words, inks in lower case).
fn recipes() -> Vec<(u32, u32, String, String, Vec<String>)> {
    let section = MANIFEST.split("## Org chart style families").nth(1).expect("the org chart section").split("## Callout styles").next().unwrap();
    let mut out = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| [families](org-chart-families/families.png) |")) {
        let cells: Vec<&str> = line.split('|').map(str::trim).filter(|c| !c.is_empty()).collect();
        let [_, place, name, geometry, inks] = cells.as_slice() else { continue };
        let (r, c) = place.split_once(' ').expect("R and C");
        let inks = inks.split('`').filter(|s| s.starts_with('#')).map(str::to_ascii_lowercase).collect();
        out.push((r[1..].parse().unwrap(), c[1..].parse().unwrap(), (*name).to_owned(), (*geometry).to_owned(), inks));
    }
    out
}

fn recipe(name: &str) -> (String, Vec<String>) {
    let found = recipes().into_iter().find(|r| r.2 == name).unwrap_or_else(|| panic!("no recipe for {name}"));
    (found.3, found.4)
}

fn sheet_of(d: &Document, page: u32, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}")))
}

/// The home of the name of the position `id`: the `name` member its band holds, or the position itself where it has none (a single shape, the
/// Staff). The title is the group's own words.
fn name_home(d: &Document, id: u32) -> u32 {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    diacraft_engine::draw::relayout::org_group::parts(d, &at).name().map_or(id, |m| m.id)
}

/// A cell of the run of the name (`row` 0) or of the title (`row` 1), as the 0.2.5 single shape's `Character` rows 0 and 1 were: on a group position the name's run is its `name`
/// member's row 0 and the title's the group's row 0.
fn run_cell(d: &Document, id: u32, row: u32, name: &str) -> Option<String> {
    match (name_home(d, id), row) {
        (home, 0) if home != id => row_cell(d, home, "Character", None, 0, name),
        (home, 1) if home != id => row_cell(d, id, "Character", None, 0, name),
        _ => row_cell(d, id, "Character", None, row, name),
    }
}

/// The value of the cell at `addr`, as text (`None` when the cell is not there or holds no value).
fn text_at(d: &Document, id: u32, addr: &CellAddr) -> Option<String> {
    let res = Resolver::new(d);
    let found = res.resolve_or_root(&sheet_of(d, 1, id), addr)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn cell(d: &Document, id: u32, name: &str) -> String {
    text_at(d, id, &CellAddr::direct(name)).unwrap_or_default()
}

fn number(d: &Document, id: u32, name: &str) -> f64 {
    cell(d, id, name).parse().unwrap_or_else(|_| panic!("shape {id}: {name} is no number: {:?}", cell(d, id, name)))
}

/// One cell of a row of a section.
fn row_cell(d: &Document, id: u32, section: &str, six: Option<u32>, row: u32, name: &str) -> Option<String> {
    let addr = CellAddr { section: Some(SectionKey::new(section, six)), row: Some(RowKey::Ix(row)), cell: diacraft_doc::CellName::new(name) };
    text_at(d, id, &addr)
}

fn row_number(d: &Document, id: u32, section: &str, six: Option<u32>, row: u32, name: &str) -> f64 {
    row_cell(d, id, section, six, row, name).and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("shape {id}: {section}{six:?} row {row} {name}"))
}

fn parts(d: &Document, id: u32) -> Vec<Part> {
    let res = Resolver::new(d);
    let sheet = sheet_of(d, 1, id);
    let keys = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
    let mut out = Vec::new();
    for key in keys {
        let flag = |name: &str| {
            let addr = CellAddr { section: Some(key.clone()), row: None, cell: diacraft_doc::CellName::new(name) };
            text_at(d, id, &addr).and_then(|v| v.parse::<f64>().ok()).is_some_and(|v| v != 0.0)
        };
        let rows = res
            .effective_rows(&sheet, &key)
            .unwrap_or_default()
            .iter()
            .map(|row| {
                let cells = row.cells.iter().filter_map(|(n, r)| Some((n.as_str().to_owned(), r.value.cell?.value.as_ref()?.number()?))).collect();
                (row.row_type.as_deref().unwrap_or("").to_owned(), cells)
            })
            .collect();
        out.push(Part { no_fill: flag("NoFill"), no_line: flag("NoLine"), no_show: flag("NoShow"), rows });
    }
    out
}

/// The unit of a card: the smaller of a share of its width and of its height, of the nominal 84 x 34 card (the tall card of Reed Post has its own nominal width).
fn unit(d: &Document, id: u32, nominal_width: f64) -> f64 {
    (number(d, id, "Width") / nominal_width).min(number(d, id, "Height") / 34.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

#[track_caller]
fn assert_near(what: &str, got: f64, want: f64) {
    assert!(near(got, want), "{what}: got {got}, want {want}");
}

/// The stops of the shape's fill gradient: (colour, position), none when the gradient is off.
fn stops(d: &Document, id: u32) -> Vec<(String, f64)> {
    if number(d, id, "FillGradientEnabled") == 0.0 {
        return Vec::new();
    }
    let res = Resolver::new(d);
    let rows = res.effective_rows(&sheet_of(d, 1, id), &SectionKey::new("FillGradient", None)).unwrap_or_default();
    rows.iter()
        .map(|row| {
            let get = |name: &str| {
                row.cells.iter().find(|c| c.0.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref().map(|v| v.text().to_owned()))
            };
            (
                get("GradientStopColor").unwrap_or_default().to_ascii_lowercase(),
                get("GradientStopPosition").and_then(|v| v.parse().ok()).map(|v: f64| (v * 1.0e6).round() / 1.0e6).unwrap_or(0.0),
            )
        })
        .collect()
}

/// What is told apart between two families: the fill, the gradient, the line, the geometry's row types and flags, the text colour and alignment and the shadow.
fn look(d: &Document, id: u32) -> String {
    let shapes: Vec<String> = parts(d, id).iter().map(|p| format!("{:?}{}{}{}", p.kinds(), p.no_fill, p.no_line, p.no_show)).collect();
    let number = |name: &str| format!("{:.6}", number(d, id, name));
    let colour = |value: String| value.to_ascii_lowercase();
    format!(
        "{} {} {:?} line {} {} {} geometry {:?} text {:?} {:?} shadow {}",
        number("FillPattern"),
        colour(cell(d, id, "FillForegnd")),
        stops(d, id),
        number("LinePattern"),
        colour(cell(d, id, "LineColor")),
        number("LineWeight"),
        shapes,
        row_cell(d, id, "Character", None, 0, "Color").map(colour),
        row_cell(d, id, "Paragraph", None, 0, "HorzAlign").and_then(|v| v.parse::<f64>().ok()).map(|v| format!("{v:.6}")),
        number("ShdwPattern"),
    )
}

/// The shape that holds the picture of the position `id`: its `frame` member when it is a group with one, else the position itself (the single form).
fn holder(d: &Document, id: u32) -> u32 {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    diacraft_engine::draw::relayout::org_group::parts(d, &at).frame().map_or(id, |m| m.id)
}

/// The picture's box (left, bottom, width, height) in the position's own coordinates: a frame member's `ImgOffsetX` and `ImgOffsetY` are of the member's own box, which its pin
/// and local pin place in the group's.
fn picture_box(d: &Document, id: u32) -> (f64, f64, f64, f64) {
    let at = holder(d, id);
    let (iw, ih) = (number(d, at, "ImgWidth"), number(d, at, "ImgHeight"));
    let (ox, oy) = (number(d, at, "ImgOffsetX"), number(d, at, "ImgOffsetY"));
    if at == id {
        return (ox, oy, iw, ih);
    }
    let (x0, y0) = (number(d, at, "PinX") - number(d, at, "LocPinX"), number(d, at, "PinY") - number(d, at, "LocPinY"));
    (x0 + ox, y0 + oy, iw, ih)
}

fn centre(d: &Document, id: u32) -> (f64, f64) {
    let c = shape_corners(d, 1, id).unwrap();
    (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

fn put(s: &mut Session, master: &str, at: (f64, f64)) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": 1, "x": at.0, "y": at.1})))
}

fn put_under(s: &mut Session, master: &str, manager: u32) -> u32 {
    let at = centre(doc(s), manager);
    put(s, master, at)
}

/// A small PNG of 16 by 24 pixels.
fn png(dir: &Dir) -> String {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 16, 24);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[200u8; 16 * 24 * 4]).unwrap();
    dir.write("face.png", &out)
}

/// The cells every shape of page 1 holds **of its own** (a cell with a formula of its own or a constant; not a cached result of an inherited formula, which a recalculation adds and which says
/// nothing new), by shape and cell: the formula's text, and the number or the text of a constant. Numbers are to a billionth.
fn own_cells(d: &Document) -> BTreeMap<String, String> {
    let said = |c: &diacraft_doc::Cell| {
        let value = c.value.as_ref().map(|v| v.number().map_or_else(|| v.text().to_owned(), |n| format!("{:.9}", n)));
        match c.formula.text() {
            Some(f) => format!("F {f}"),
            None => format!("V {value:?} {:?}", c.unit),
        }
    };
    let own = |c: &diacraft_doc::Cell| c.formula.text() != Some("Inh");
    let mut out = BTreeMap::new();
    for shape in d.page(1).unwrap().shapes.iter() {
        for (name, cell) in shape.sheet.cells.iter().filter(|(_, c)| own(c)) {
            out.insert(format!("{} {}", shape.id, name.as_str()), said(cell));
        }
        for section in &shape.sheet.sections {
            for (name, cell) in section.cells.iter().filter(|(_, c)| own(c)) {
                out.insert(format!("{} {}{:?}.{}", shape.id, section.name.as_str(), section.ix, name.as_str()), said(cell));
            }
            for row in section.rows.iter() {
                let key = row.name.as_deref().map_or_else(|| format!("{:?}", row.ix), str::to_owned);
                if row.del {
                    out.insert(format!("{} {}{:?}[{key}]", shape.id, section.name.as_str(), section.ix), "Del".to_owned());
                }
                for (name, cell) in row.cells.iter().filter(|(_, c)| own(c)) {
                    out.insert(format!("{} {}{:?}[{key}].{}", shape.id, section.name.as_str(), section.ix, name.as_str()), said(cell));
                }
            }
        }
    }
    out
}

fn made(s: &mut Session, dir: &Dir, picture: bool) -> Chart {
    let boss = put(s, "executive", (4.25, 9.5));
    let m0 = put_under(s, "manager", boss);
    let m1 = put_under(s, "manager", boss);
    let r0 = put_under(s, "position", m0);
    let r1 = put_under(s, "assistant", m1);
    let other = id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0})));
    run(s, "shape.set_text", json!({"id": other, "text": "Not a position"}));
    for (id, name, title) in [
        (boss, "Ada Kowalczyk", "Chief Executive"),
        (m0, "Brij Natarajan", "Sales lead"),
        (m1, "Carmen Ibáñez", "Engineering lead"),
        (r0, "Dele Adeyemi", "Analyst"),
        (r1, "Elin Sjöberg", "Assistant"),
    ] {
        run(s, "shapedata.set", json!({"id": id, "row": "Name", "value": name}));
        run(s, "shapedata.set", json!({"id": id, "row": "Title", "value": title}));
    }
    if picture {
        run(s, "orgchart.picture_set", json!({"id": m0, "path": png(dir)}));
    }
    Chart { boss, managers: [m0, m1], reports: [r0, r1], other }
}

/// What a style must not change: the chart as `orgchart.info` tells it (each position's kind, manager, reports and picture), the text, the Shape Data, the pin, the glue and the
/// connectors, and the bytes of every picture.
fn facts(s: &mut Session, ids: &[u32]) -> Value {
    let mut told = run(s, "orgchart.info", json!({"page": 1, "ids": ids}));
    for selected in told["selected"].as_array_mut().unwrap() {
        selected.as_object_mut().unwrap().remove("style");
    }
    let mut each = Vec::new();
    for id in ids {
        let data = run(s, "shapedata.list", json!({"id": id, "page": 1}));
        let d = doc(s);
        // The words of both homes: the name's, then the group's own.
        let home = name_home(d, *id);
        let mut text: Vec<String> =
            if home == *id { Vec::new() } else { text_view(d, 1, home).unwrap().fields.iter().map(|f| f.text.clone()).collect() };
        text.extend(text_view(d, 1, *id).unwrap().fields.iter().map(|f| f.text.clone()));
        let picture =
            d.shape(&d.find_shape(Owner::Page(1), holder(d, *id)).unwrap()).and_then(|sh| sh.foreign.clone()).and_then(|f| f.picture.clone());
        each.push(json!({
            "id": id,
            "text": text,
            "data": data["fields"].as_array().unwrap().iter().map(|f| json!([f["row"], f["value"]])).collect::<Vec<_>>(),
            "pin": ([number(d, *id, "PinX"), number(d, *id, "PinY")].map(|v| (v * 1.0e9).round() / 1.0e9)),
            "picture": picture.map(|m| m.bytes.to_vec()),
        }));
    }
    let d = doc(s);
    let glue: Vec<Value> =
        d.page(1).unwrap().connects.iter().map(|c| json!([c.from_sheet, c.from_cell.as_deref(), c.to_sheet, c.to_cell.as_deref()])).collect();
    let ids_on_page: Vec<u32> = d.page(1).unwrap().shapes.iter().map(|sh| sh.id).collect();
    json!({"positions": told["positions"], "links": told["links"], "roots": told["roots"], "selected": told["selected"], "layout": told["layout"], "each": each, "glue": glue, "ids": ids_on_page})
}

fn apply(s: &mut Session, style: &str) -> Value {
    run(s, "orgchart.change_style", json!({"style": style, "page": 1}))
}

fn steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

#[test]
fn the_twelve_families_are_listed_in_board_order_with_the_places_and_inks_of_their_recipes() {
    let mut s = blank_session();
    let list = run(&mut s, "orgchart.styles", json!({}));
    let styles = list["styles"].as_array().unwrap();
    let recipe = recipes();
    assert_eq!(recipe.len(), 12, "the manifest lists twelve families");
    assert_eq!(styles.len(), 12, "{list}");
    for (((id, name), row), style) in FAMILIES.iter().zip(&recipe).zip(styles) {
        assert_eq!((style["id"].as_str(), style["name"].as_str()), (Some(*id), Some(*name)));
        assert_eq!(row.2, *name, "the manifest's order is the board's order");
        assert_eq!(
            (style["board"].as_str(), style["row"].as_u64(), style["column"].as_u64()),
            (Some("families"), Some(row.0.into()), Some(row.1.into())),
            "{name}"
        );
        let inks: Vec<String> = style["inks"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_ascii_lowercase()).collect();
        assert_eq!(inks, row.4, "{name}: the inks of the recipe, in its order");
    }
    // The portrait slots of the recipes: a disk, a square or a diamond where a row says so, and none where it says no photo.
    for (_, name) in FAMILIES {
        let (words, _) = self::recipe(name);
        let style = styles.iter().find(|s| s["name"] == name).unwrap();
        let slot = style["photo"].as_str();
        let expected = if words.contains("no photo") {
            None
        } else if words.contains("circular photo") {
            Some("disk")
        } else if words.contains("square photo") {
            Some("square")
        } else if words.contains("diamond photo") {
            Some("diamond")
        } else {
            panic!("{name}: the recipe says nothing of a photo: {words}")
        };
        assert_eq!(slot, expected, "{name}: {words}");
    }
}

#[test]
fn every_family_puts_its_own_geometry_and_only_inks_of_its_recipe_on_every_position() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let mut seen = BTreeSet::new();
    for (id, name) in FAMILIES {
        let said = apply(&mut s, id);
        assert_eq!((said["style"].as_str(), said["positions"].as_u64(), said["connectors"].as_u64()), (Some(id), Some(5), Some(4)), "{said}");
        check_session(&s).unwrap();
        let (_, inks) = self::recipe(name);
        let d = doc(&s);
        for position in chart.positions() {
            let mut used = vec![cell(d, position, "FillForegnd")];
            if number(d, position, "LinePattern") != 0.0 {
                used.push(cell(d, position, "LineColor"));
            }
            used.extend(stops(d, position).into_iter().map(|s| s.0));
            used.extend(row_cell(d, position, "Character", None, 0, "Color"));
            for colour in used {
                assert!(inks.iter().any(|i| i.eq_ignore_ascii_case(&colour)), "{name}: {colour} is no ink of the recipe {inks:?}");
            }
        }
        let info = run(&mut s, "orgchart.info", json!({"page": 1, "ids": [chart.boss]}));
        assert_eq!((info["style"].as_str(), info["selected"][0]["style"].as_str()), (Some(id), Some(id)), "{info}");
        seen.insert(look(doc(&s), chart.managers[1]));
    }
    assert_eq!(seen.len(), 12, "each family looks different from every other");
}

#[test]
fn tide_ledger_is_square_paper_cards_with_a_two_unit_ink_edge_and_a_four_unit_teal_header() {
    let (words, _) = recipe("Tide Ledger");
    assert!(words.contains("2 px ink edges") && words.contains("4 px teal header stripe") && words.contains("centered"), "{words}");
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    apply(&mut s, "tide-ledger");
    let d = doc(&s);
    for id in chart.positions() {
        let (u, h) = (unit(d, id, 84.0), number(d, id, "Height"));
        assert_eq!((cell(d, id, "LineColor"), number(d, id, "Rounding")), (INK.to_owned(), 0.0));
        assert_near("the edge is 2 units", number(d, id, "LineWeight"), 2.0 * u);
        let stops = stops(d, id);
        assert_eq!(stops.len(), 4, "{stops:?}");
        assert_eq!((stops[0].0.as_str(), stops[1].0.as_str(), stops[2].0.as_str(), stops[3].0.as_str()), (TEAL, TEAL, PAPER, PAPER));
        assert_near("the stripe is 4 units from the top", stops[1].1, 4.0 * u / h);
        assert_near("and the paper starts where it ends", stops[2].1, stops[1].1);
        let shapes = parts(d, id);
        assert_eq!(shapes.len(), 1, "no photo slot");
        assert_eq!(shapes[0].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"], "square corners");
        assert_eq!(row_cell(d, id, "Paragraph", None, 0, "HorzAlign").as_deref(), Some("1"), "centred text");
    }
}

#[test]
fn shell_locket_is_rounded_with_a_teal_disk_slot_on_the_left_and_the_words_beside_it() {
    let (words, _) = recipe("Shell Locket");
    assert!(words.contains("outlined 2 px teal") && words.contains("circular photo placeholder on left"), "{words}");
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    apply(&mut s, "shell-locket");
    let d = doc(&s);
    for id in chart.positions() {
        let (u, w, h) = (unit(d, id, 84.0), number(d, id, "Width"), number(d, id, "Height"));
        assert_eq!((cell(d, id, "FillForegnd"), cell(d, id, "LineColor"), stops(d, id).len()), (PAPER.to_owned(), TEAL.to_owned(), 0));
        assert_near("the outline is 2 units", number(d, id, "LineWeight"), 2.0 * u);
        let shapes = parts(d, id);
        assert_eq!(shapes.len(), 2, "the card and the slot: {shapes:?}");
        assert!(shapes[0].kinds().iter().filter(|k| **k == "EllipticalArcTo").count() == 4, "four rounded corners: {:?}", shapes[0].kinds());
        assert!(shapes[1].no_fill && !shapes[1].no_line, "an empty outline");
        assert_eq!(shapes[1].kinds(), ["Ellipse"]);
        let ellipse = &shapes[1].rows[0].1;
        let at = |n: &str| ellipse.iter().find(|c| c.0 == n).unwrap().1;
        assert_near("an 18 unit disk", 2.0 * (at("A") - at("X")), 18.0 * u);
        assert_near("round: as high as wide", 2.0 * (at("D") - at("Y")), 18.0 * u);
        assert!(at("X") < w * 0.5, "on the left");
        assert_near("in the middle of the height", at("Y"), h * 0.5);
        assert_eq!(row_cell(d, id, "Paragraph", None, 0, "HorzAlign").as_deref(), Some("0"), "left aligned");
        let text_left = number(d, id, "TxtPinX") - number(d, id, "TxtLocPinX");
        assert!(text_left >= at("A") && text_left + number(d, id, "TxtWidth") <= w + 1.0e-9, "the words are to the right of the slot, in the card");
    }
}

#[test]
fn reed_post_is_a_tall_mist_card_with_a_teal_spine_left_aligned_words_and_no_photo() {
    // The ruling: the board draws wide cards, and the recipe wants a tall one. The card is made tall, its pin kept.
    let (words, _) = recipe("Reed Post");
    assert!(words.contains("Tall mist") && words.contains("3 px teal left spine") && words.contains("no photo"), "{words}");
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, true);
    let before: Vec<_> =
        chart.positions().iter().map(|id| (number(doc(&s), *id, "Width"), number(doc(&s), *id, "Height"), centre(doc(&s), *id))).collect();
    apply(&mut s, "reed-post");
    {
        let d = doc(&s);
        for (id, was) in chart.positions().into_iter().zip(&before) {
            let (w, h) = (number(d, id, "Width"), number(d, id, "Height"));
            let u = (w / 34.0).min(h / 42.5);
            assert!(w < h, "taller than wide: {w} by {h}");
            assert_near("four wide to five high", w, h * 0.8);
            assert_near("the height grows by a quarter", h, was.1 * 1.25);
            assert_near("and the width is the old height", w, was.1);
            let now = centre(d, id);
            assert!(near(now.0, was.2.0) && near(now.1, was.2.1), "the card stays where it was: {now:?} {:?}", was.2);
            let stops = stops(d, id);
            assert_eq!((stops[0].0.as_str(), stops[1].0.as_str(), stops[3].0.as_str()), (TEAL, TEAL, MIST), "{stops:?}");
            assert_near("a 3 unit spine", stops[1].1, 3.0 * u / w);
            assert_near("the gradient runs across the card", number(d, id, "FillGradientAngle"), 0.0);
            assert_eq!(row_cell(d, id, "Paragraph", None, 0, "HorzAlign").as_deref(), Some("0"));
            assert!(number(d, id, "TxtPinX") - number(d, id, "TxtLocPinX") >= 3.0 * u, "the words are clear of the spine");
            assert_eq!(parts(d, id).len(), 1, "no photo slot");
        }
        // The picture is held, and not shown: the frame member, posed in a family with no slot, is 0 wide (3).
        assert_ne!(holder(d, chart.managers[0]), chart.managers[0], "the picture is the frame member's");
        assert_eq!(number(d, holder(d, chart.managers[0]), "ImgWidth"), 0.0);
    }
    let info = run(&mut s, "orgchart.info", json!({"page": 1, "ids": [chart.managers[0]]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": true, "hidden": false}), "the picture is the position's own still: {info}");
    // The words are the person's own data still: one changes without the other.
    run(&mut s, "shapedata.set", json!({"id": chart.boss, "row": "Title", "value": "Chair"}));
    let d = doc(&s);
    let mut texts: Vec<String> = text_view(d, 1, name_home(d, chart.boss)).unwrap().fields.iter().map(|f| f.text.clone()).collect();
    texts.extend(text_view(d, 1, chart.boss).unwrap().fields.iter().map(|f| f.text.clone()));
    assert_eq!(texts, ["Ada Kowalczyk", "Chair"], "the name on its member, the title on the group");
    // The next family gives the widths back.
    apply(&mut s, "tide-ledger");
    for (id, was) in chart.positions().into_iter().zip(&before) {
        assert_near("the width of before", number(doc(&s), id, "Width"), was.0);
        assert_near("and the height", number(doc(&s), id, "Height"), was.1);
    }
}

#[test]
fn a_width_a_person_gives_a_reed_post_card_is_kept_by_the_next_family() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    // The manager's width as dropped (the size, 1.625 in).
    let own = number(doc(&s), chart.managers[0], "Width");
    assert_near("the manager as dropped", own, 1.625);
    apply(&mut s, "reed-post");
    run(&mut s, "shape.resize", json!({"id": chart.boss, "x": 1.0, "y": 8.0, "width": 2.5, "height": 1.2}));
    apply(&mut s, "harbor-caps");
    assert_near("the person's width", number(doc(&s), chart.boss, "Width"), 2.5);
    assert_near("and height", number(doc(&s), chart.boss, "Height"), 1.2);
    assert_near("another card takes its own width back", number(doc(&s), chart.managers[0], "Width"), own);
}

#[test]
fn a_picture_put_in_a_tall_card_a_person_has_widened_keeps_the_size_the_person_gave() {
    // The card was tall already when the family came, so no size was remembered: drawing it again for its picture must not make it tall.
    let dir = Dir::new();
    let mut s = blank_session();
    let id = put(&mut s, "manager", (4.0, 5.0));
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 4.0, "width": 0.8, "height": 1.5}));
    apply(&mut s, "reed-post");
    assert_near("already tall", number(doc(&s), id, "Width"), 0.8);
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 4.0, "width": 2.4, "height": 1.0}));
    run(&mut s, "orgchart.picture_set", json!({"id": id, "path": png(&dir)}));
    assert_near("the width the person gave", number(doc(&s), id, "Width"), 2.4);
    assert_near("and the height", number(doc(&s), id, "Height"), 1.0);
    assert_eq!(run(&mut s, "orgchart.info", json!({"ids": [id]}))["selected"][0]["style"], "reed-post");
    run(&mut s, "orgchart.picture_delete", json!({"id": id}));
    assert_near("still", number(doc(&s), id, "Width"), 2.4);
}

#[test]
fn folio_stack_offsets_a_rust_sheet_four_units_down_and_right_behind_an_ink_outline() {
    let (words, _) = recipe("Folio Stack");
    assert!(words.contains("offset down-right 4 px") && words.contains("1.5 px ink outline"), "{words}");
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    apply(&mut s, "folio-stack");
    let d = doc(&s);
    for id in chart.positions() {
        let u = unit(d, id, 84.0);
        assert_eq!((cell(d, id, "ShdwPattern"), cell(d, id, "ShdwForegnd")), ("1".to_owned(), RUST.to_owned()));
        assert_near("right", number(d, id, "ShapeShdwOffsetX"), 4.0 * u);
        assert_near("down", number(d, id, "ShapeShdwOffsetY"), -4.0 * u);
        assert_eq!(number(d, id, "ShapeShdwBlur"), 0.0, "a sheet, not a blur");
        assert_near("a 1.5 unit outline", number(d, id, "LineWeight"), 1.5 * u);
        assert_eq!(cell(d, id, "LineColor"), INK);
    }
}

#[test]
fn harbor_caps_are_teal_pills_with_paper_words_and_square_ink_elbows() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let said = apply(&mut s, "harbor-caps");
    let d = doc(&s);
    for id in chart.positions() {
        assert_eq!((cell(d, id, "FillForegnd"), number(d, id, "LinePattern")), (TEAL.to_owned(), 0.0));
        assert_eq!(run_cell(d, id, 0, "Color").as_deref(), Some(PAPER), "the name");
        assert_eq!(run_cell(d, id, 1, "Color").as_deref(), Some(PAPER), "the title");
        let shapes = parts(d, id);
        assert_eq!(shapes[0].kinds(), ["MoveTo", "LineTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo"], "a pill");
        let (x0, y0, x1, y1) = shapes[0].bounds();
        assert!(near(x0, 0.0) || x0 > 0.0, "inside the box: {x0}");
        assert!(y0 >= -1.0e-9 && x1 <= number(d, id, "Width") + 1.0e-9 && y1 <= number(d, id, "Height") + 1.0e-9);
    }
    // The bus: every connector of the chart in ink, square cornered, at the width the recipe gives, and the same connectors as before.
    let connectors: Vec<u32> = d.page(1).unwrap().connects.iter().map(|c| c.from_sheet).collect::<BTreeSet<_>>().into_iter().collect();
    assert_eq!(connectors.len(), 4, "{said}");
    for id in connectors {
        assert_eq!((cell(d, id, "LineColor"), number(d, id, "Rounding"), number(d, id, "LinePattern")), (INK.to_owned(), 0.0, 1.0), "connector {id}");
        assert_near("1.5 units of a position", number(d, id, "LineWeight"), 1.5 * (1.8_f64 / 84.0).min(0.8 / 34.0));
    }
}

#[test]
fn pebble_ledge_has_a_dark_three_unit_baseline_two_rounded_upper_corners_and_a_square_slot() {
    let (words, _) = recipe("Pebble Ledge");
    assert!(words.contains("rounded upper corners") && words.contains("3 px baseline") && words.contains("square photo at left"), "{words}");
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    apply(&mut s, "pebble-ledge");
    let d = doc(&s);
    for id in chart.positions() {
        let (u, w, h) = (unit(d, id, 84.0), number(d, id, "Width"), number(d, id, "Height"));
        let stops = stops(d, id);
        assert_eq!((stops[0].0.as_str(), stops[3].0.as_str()), (PAPER, INK), "{stops:?}");
        assert_near("the baseline is the lowest 3 units", stops[1].1, (h - 3.0 * u) / h);
        let shapes = parts(d, id);
        assert_eq!(shapes[0].kinds().iter().filter(|k| **k == "EllipticalArcTo").count(), 2, "{:?}", shapes[0].kinds());
        assert_eq!(shapes[1].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
        let (x0, y0, x1, y1) = shapes[1].bounds();
        assert_near("18 units wide", x1 - x0, 18.0 * u);
        assert_near("18 units high", y1 - y0, 18.0 * u);
        assert!(x1 < w * 0.5);
    }
}

#[test]
fn kelp_clip_ink_lantern_weathered_sail_and_quay_badge_keep_their_silhouettes() {
    const LEFT: u32 = 1;
    const RIGHT: u32 = 2;
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let id = chart.boss;

    apply(&mut s, "kelp-clip");
    let d = doc(&s);
    let (u, w, h) = (unit(d, id, 84.0), number(d, id, "Width"), number(d, id, "Height"));
    let shapes = parts(d, id);
    assert_eq!(shapes[0].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo", "LineTo"], "a chamfer");
    let points: Vec<(f64, f64)> =
        shapes[0].rows.iter().map(|r| (r.1.iter().find(|c| c.0 == "X").unwrap().1, r.1.iter().find(|c| c.0 == "Y").unwrap().1)).collect();
    assert!(points.iter().any(|p| near(p.0, w) && p.1 < h - 1.0e-6), "the upper right corner is cut: {points:?}");
    assert!(points.iter().any(|p| near(p.1, h) && p.0 < w - 1.0e-6), "{points:?}");
    assert!(points.contains(&(0.0, h)) || points.iter().any(|p| near(p.0, 0.0) && near(p.1, h)), "the upper left corner is square: {points:?}");
    assert_eq!((cell(d, id, "FillForegnd"), cell(d, id, "LineColor")), (MIST.to_owned(), TEAL.to_owned()));
    assert!(number(d, id, "LineWeight") <= 1.0 * u + 1.0e-9, "thin");
    assert_eq!(row_cell(d, id, "Paragraph", None, 0, "HorzAlign").as_deref(), Some("0"));

    apply(&mut s, "ink-lantern");
    let d = doc(&s);
    let (u, w) = (unit(d, id, 84.0), number(d, id, "Width"));
    assert_eq!((cell(d, id, "FillForegnd"), cell(d, id, "LineColor")), (INK.to_owned(), TEAL.to_owned()));
    assert_eq!(run_cell(d, id, 1, "Color").as_deref(), Some(PAPER), "the title");
    let shapes = parts(d, id);
    assert!(shapes[0].no_line && !shapes[0].no_fill, "the card has no outline");
    assert_eq!(shapes.len(), 2, "one tick");
    assert!(shapes[1].no_fill && !shapes[1].no_line);
    assert_eq!(shapes[1].kinds(), ["MoveTo", "LineTo"]);
    let (x0, _, x1, _) = shapes[1].bounds();
    assert_near("upright", x0, x1);
    assert!(x0 < w * 0.5, "on one side");
    assert_near("3 units wide", number(d, id, "LineWeight"), 3.0 * u);

    apply(&mut s, "weathered-sail");
    let d = doc(&s);
    let (w, h) = (number(d, id, "Width"), number(d, id, "Height"));
    assert_eq!((cell(d, id, "FillForegnd"), cell(d, id, "LineColor")), (PAPER.to_owned(), RUST.to_owned()));
    assert_near("a 2 unit outline", number(d, id, "LineWeight"), 2.0 * unit(d, id, 84.0));
    let shapes = parts(d, id);
    let points: Vec<(f64, f64)> =
        shapes[0].rows.iter().map(|r| (r.1.iter().find(|c| c.0 == "X").unwrap().1, r.1.iter().find(|c| c.0 == "Y").unwrap().1)).collect();
    let top: Vec<f64> = points.iter().filter(|p| near(p.1, h)).map(|p| p.0).collect();
    let bottom: Vec<f64> = points.iter().filter(|p| near(p.1, 0.0)).map(|p| p.0).collect();
    let span = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max) - v.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(span(&top) < span(&bottom) && near(span(&bottom), w), "narrower at the top: {top:?} {bottom:?}");
    // The side points sit on the slanted sides, so the connectors of a hanging layout meet the card. The positions' points are: 0 `Top`, 1 `Left`, 2 `Right`, 3 `Bottom`,
    // 4 `Float`.
    let left = row_number(d, id, "Connection", None, LEFT, "X");
    let right = row_number(d, id, "Connection", None, RIGHT, "X");
    assert!(left > 0.0 && left < w * 0.25 && near(right, w - left), "{left} {right} {w}");

    apply(&mut s, "quay-badge");
    let d = doc(&s);
    let (u, w) = (unit(d, id, 84.0), number(d, id, "Width"));
    assert_near("the side points are back at the edges", row_number(d, id, "Connection", None, LEFT, "X"), 0.0);
    assert_near("the side points are back at the edges", row_number(d, id, "Connection", None, RIGHT, "X"), w);
    let shapes = parts(d, id);
    assert_eq!(shapes[0].kinds(), ["MoveTo", "LineTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo"], "a capsule");
    assert_eq!(shapes[1].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"], "a diamond");
    let (x0, y0, x1, y1) = shapes[1].bounds();
    assert_near("18 units across", x1 - x0, 18.0 * u);
    assert_near("18 units high", y1 - y0, 18.0 * u);
    assert!(x1 < w * 0.5);
}

#[test]
fn estuary_pair_splits_a_teal_quarter_with_a_paper_disk_and_salt_pillar_rules_its_foot_twice() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let id = chart.boss;

    apply(&mut s, "estuary-pair");
    let d = doc(&s);
    let (u, w) = (unit(d, id, 84.0), number(d, id, "Width"));
    let split = stops(d, id);
    assert_eq!((split[0].0.as_str(), split[1].0.as_str(), split[2].0.as_str()), (TEAL, TEAL, PAPER), "{split:?}");
    assert_near("a quarter", split[1].1, 0.25);
    let shapes = parts(d, id);
    assert!(shapes[0].no_line, "the card has no outline: the line draws the disk");
    assert_eq!((cell(d, id, "LineColor"), shapes[1].kinds()), (PAPER.to_owned(), vec!["Ellipse"]));
    let ellipse = &shapes[1].rows[0].1;
    let at = |n: &str| ellipse.iter().find(|c| c.0 == n).unwrap().1;
    let radius = at("A") - at("X");
    assert_near("the ring of the width of its own radius fills the disk", number(d, id, "LineWeight"), 2.0 * radius);
    assert_near("an 18 unit disk", 4.0 * radius, 18.0 * u);
    assert!(at("X") + 9.0 * u <= 0.25 * w + 1.0e-9, "inside the teal quarter");

    apply(&mut s, "salt-pillar");
    let d = doc(&s);
    let (u, w, h) = (unit(d, id, 84.0), number(d, id, "Width"), number(d, id, "Height"));
    let rules = stops(d, id);
    let teal_bands: Vec<(f64, f64)> =
        rules.windows(2).filter(|p| p[0].0 == TEAL && p[1].0 == TEAL && p[1].1 > p[0].1).map(|p| (p[0].1, p[1].1)).collect();
    assert_eq!(teal_bands.len(), 2, "two rules: {rules:?}");
    for (from, to) in &teal_bands {
        assert_near("thin: 1 unit", (to - from) * h, u);
        assert!(*from > 0.5, "at the foot");
    }
    let shapes = parts(d, id);
    assert_eq!(shapes[1].kinds(), ["Ellipse"]);
    let ellipse = &shapes[1].rows[0].1;
    let at = |n: &str| ellipse.iter().find(|c| c.0 == n).unwrap().1;
    assert!(at("X") > w * 0.5, "the slot is on the right");
    assert_near("18 units", 2.0 * (at("A") - at("X")), 18.0 * u);
    let text_right = number(d, id, "TxtPinX") - number(d, id, "TxtLocPinX") + number(d, id, "TxtWidth");
    assert!(text_right <= at("X") - 9.0 * u + 1.0e-9, "the words are left of the slot");
}

#[test]
fn two_families_one_after_another_keep_the_people_the_links_the_places_and_the_picture_and_each_is_one_undo_step() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, true);
    let ids = chart.positions();
    let want = facts(&mut s, &ids);
    let plain_shape = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), chart.other).unwrap()).cloned().unwrap();
    let before = snapshot(&s);
    apply(&mut s, "shell-locket");
    assert_eq!(steps(&s), before.undo_steps + 1, "one step");
    assert_eq!(facts(&mut s, &ids), want, "Shell Locket");
    // The picture is shown in the disk, its proportions kept (16 by 24), inside the circle.
    let (m0, d) = (chart.managers[0], doc(&s));
    let (u, h) = (unit(d, m0, 84.0), number(d, m0, "Height"));
    let (ox, oy, iw, ih) = picture_box(d, m0);
    assert!(iw > 0.0 && ih > 0.0);
    assert_near("proportions", iw / ih, 2.0 / 3.0);
    // A group's picture fills its frame's shorter side and is cropped to the frame: what shows is the box within the frame, a
    // portrait picture cut one to three, so the frame is what sits on the slot.
    let at = holder(d, m0);
    let (cx, cy) = if at == m0 {
        (ox + iw / 2.0, oy + ih / 2.0)
    } else {
        let corner = (number(d, at, "PinX") - number(d, at, "LocPinX"), number(d, at, "PinY") - number(d, at, "LocPinY"));
        (corner.0 + number(d, at, "Width") / 2.0, corner.1 + number(d, at, "Height") / 2.0)
    };
    assert_near("centred on the slot", cx, 17.0 * u);
    assert_near("centred on the slot", cy, h / 2.0);
    let (vw, vh) = if at == m0 { (iw, ih) } else { (iw.min(number(d, at, "Width")), ih.min(number(d, at, "Height"))) };
    assert!((vw / 2.0).hypot(vh / 2.0) <= 9.0 * u + 1.0e-9, "inside the disk");
    let shell = doc(&s).clone();
    apply(&mut s, "ink-lantern");
    assert_eq!(steps(&s), before.undo_steps + 2);
    assert_eq!(facts(&mut s, &ids), want, "Ink Lantern");
    let ink = doc(&s).clone();
    assert_eq!(doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), chart.other).unwrap()), Some(&plain_shape), "the unrelated shape is untouched");
    // The same family again is no step.
    apply(&mut s, "ink-lantern");
    assert_eq!(steps(&s), before.undo_steps + 2, "a change of nothing is no undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*doc(&s), shell, "undo brings Shell Locket back whole");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(Some(doc(&s).clone()), before.document, "and then the chart as it was");
    run(&mut s, "edit.redo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(*doc(&s), ink, "redo");
    check_session(&s).unwrap();
}

#[test]
fn a_resize_keeps_the_stripe_and_the_slot_in_their_units() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    apply(&mut s, "tide-ledger");
    let id = chart.boss;
    run(&mut s, "shape.resize", json!({"id": id, "x": 0.5, "y": 7.5, "width": 4.0, "height": 2.0}));
    let d = doc(&s);
    let u = unit(d, id, 84.0);
    assert_near("units follow the box", u, (4.0_f64 / 84.0).min(2.0 / 34.0));
    assert_near("the edge", number(d, id, "LineWeight"), 2.0 * u);
    assert_near("the stripe", stops(d, id)[1].1, 4.0 * u / 2.0);
    apply(&mut s, "shell-locket");
    run(&mut s, "shape.resize", json!({"id": id, "x": 0.5, "y": 7.5, "width": 2.0, "height": 1.0}));
    let d = doc(&s);
    let (u, h) = (unit(d, id, 84.0), number(d, id, "Height"));
    let ellipse = &parts(d, id)[1].rows[0].1;
    let at = |n: &str| ellipse.iter().find(|c| c.0 == n).unwrap().1;
    assert_near("the disk", 2.0 * (at("A") - at("X")), 18.0 * u);
    assert_near("in the middle", at("Y"), h / 2.0);
}

#[test]
fn a_picture_set_hidden_shown_changed_and_deleted_on_a_styled_position_stays_in_the_slot_and_in_the_style() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let id = chart.managers[1];
    apply(&mut s, "estuary-pair");
    run(&mut s, "orgchart.picture_set", json!({"id": id, "path": png(&dir)}));
    let d = doc(&s);
    let u = unit(d, id, 84.0);
    let (ox, _, iw, _) = picture_box(d, id);
    assert!(iw > 0.0);
    assert_near("in the quarter", ox + iw / 2.0, 10.5 * u);
    assert!(parts(d, id)[1].no_show, "the empty disk gives way to the picture");
    assert_eq!(cell(d, id, "LineColor"), PAPER);
    run(&mut s, "orgchart.picture_hide", json!({"id": id, "hidden": true}));
    let d = doc(&s);
    assert_eq!(number(d, holder(d, id), "ImgWidth"), 0.0);
    assert!(!parts(d, id)[1].no_show, "the empty disk is back");
    assert_near("the words keep their place", number(d, id, "TxtPinX") - number(d, id, "TxtLocPinX"), 29.0 * u);
    run(&mut s, "orgchart.picture_hide", json!({"id": id, "hidden": false}));
    assert!(number(doc(&s), holder(doc(&s), id), "ImgWidth") > 0.0);
    let frame = holder(doc(&s), id);
    run(&mut s, "orgchart.picture_delete", json!({"id": id}));
    let d = doc(&s);
    for at in [id, frame] {
        assert!(d.shape(&d.find_shape(Owner::Page(1), at).unwrap()).unwrap().foreign.is_none(), "{at} holds no picture");
    }
    assert!(!parts(d, id)[1].no_show);
    assert_near("the words keep their place", number(d, id, "TxtPinX") - number(d, id, "TxtLocPinX"), 29.0 * u);
    assert_eq!(run(&mut s, "orgchart.info", json!({"ids": [id]}))["selected"][0]["style"], "estuary-pair");
    check_session(&s).unwrap();
}

#[test]
fn the_default_gives_the_chart_back_as_it_was_before_the_first_family() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let before = doc(&s).clone();
    let steps_before = steps(&s);
    let said = run(&mut s, "orgchart.change_style", json!({"style": "default", "page": 1}));
    assert_eq!(said["style"], "default", "{said}");
    assert_eq!(steps(&s), steps_before, "a legacy chart given the default is no change");
    apply(&mut s, "reed-post");
    apply(&mut s, "weathered-sail");
    apply(&mut s, "default");
    assert_eq!(run(&mut s, "orgchart.info", json!({}))["style"], "default");
    for id in chart.positions() {
        let (now, was) = (doc(&s), &before);
        for name in [
            "Width",
            "Height",
            "PinX",
            "PinY",
            "FillForegnd",
            "LineColor",
            "LineWeight",
            "LinePattern",
            "TxtPinX",
            "TxtWidth",
            "ShdwPattern",
            "Rounding",
        ] {
            assert_eq!(cell(now, id, name), cell(was, id, name), "shape {id}: {name}");
        }
        assert_eq!(parts(now, id), parts(was, id), "shape {id}: the geometry");
        assert_eq!(row_cell(now, id, "Connection", None, 1, "X"), row_cell(was, id, "Connection", None, 1, "X"));
    }
    let (now, was) = (own_cells(doc(&s)), own_cells(&before));
    assert_eq!(now, was, "every shape holds of its own what it held before the first family: nothing of the families is left");
    assert_eq!(doc(&s).page(1).unwrap().connects, before.page(1).unwrap().connects);
    check_session(&s).unwrap();
}

#[test]
fn a_legacy_chart_works_as_before_and_a_style_reaches_only_the_page_asked_for() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    assert_eq!(run(&mut s, "orgchart.info", json!({}))["style"], "default");
    run(&mut s, "orgchart.layout", json!({"layout": "left_to_right"}));
    run(&mut s, "page.add", json!({}));
    let second = doc(&s).pages.iter().next_back().unwrap().id;
    let other = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": second, "x": 4.0, "y": 5.0})));
    let was = doc(&s).page(second).unwrap().clone();
    apply(&mut s, "harbor-caps");
    assert_eq!(doc(&s).page(second), Some(&was), "the other page is untouched");
    let info = run(&mut s, "orgchart.info", json!({"page": second, "ids": [other]}));
    assert_eq!((info["style"].as_str(), info["selected"][0]["style"].as_str()), (Some("default"), Some("default")));
    // A position dropped later keeps the master's look, and the page then says its looks differ.
    put_under(&mut s, "position", chart.reports[0]);
    assert_eq!(run(&mut s, "orgchart.info", json!({"page": 1}))["style"], "mixed");
}

/// Writes a protection cell into a shape's own sheet, as a file that holds one reads.
fn lock(s: &mut Session, id: u32, name: &str, value: &str) {
    s.edit_if("Lock", |d| {
        let sheet = sheet_of(d, 1, id);
        d.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(CellValue::from_text(value)), WriteOrigin::Drawing).unwrap();
        Ok(((), true))
    })
    .unwrap();
}

#[test]
fn a_protected_or_unknown_request_changes_nothing_at_all() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let refused = |s: &mut Session, params: Value, words: &[&str]| {
        let before = snapshot(s);
        let e = s.execute("orgchart.change_style", &params).unwrap_err().to_string();
        for w in words {
            assert!(e.contains(w), "`{w}` in: {e}");
        }
        let after = snapshot(s);
        assert_eq!(after.document, before.document, "nothing changed: {e}");
        assert_eq!(after.undo_steps, before.undo_steps, "{e}");
    };
    refused(&mut s, json!({"style": "tide ledger"}), &["tide-ledger"]);
    refused(&mut s, json!({"style": 4}), &["style"]);
    refused(&mut s, json!({}), &["style"]);
    refused(&mut s, json!({"style": "tide-ledger", "page": 99}), &["page 99"]);
    // The last position of the chart refuses: the first ones are not styled either.
    let last = chart.reports[1];
    lock(&mut s, last, "LockFormat", "1");
    refused(&mut s, json!({"style": "tide-ledger"}), &["LockFormat", &last.to_string()]);
    lock(&mut s, last, "LockFormat", "0");
    run(&mut s, "sheet.set_cell", json!({"id": last, "cell": "FillForegnd", "formula": "GUARD(RGB(1,2,3))"}));
    refused(&mut s, json!({"style": "tide-ledger"}), &["GUARD", "FillForegnd", &last.to_string()]);
    run(&mut s, "sheet.set_cell", json!({"id": last, "cell": "FillForegnd", "formula": "RGB(1,2,3)", "force": true}));
    // A lock on the width stops only the family that changes the width.
    lock(&mut s, last, "LockWidth", "1");
    refused(&mut s, json!({"style": "reed-post"}), &["LockWidth", &last.to_string()]);
    apply(&mut s, "tide-ledger");
    lock(&mut s, last, "LockWidth", "0");
    // A guarded connector stops the chart too.
    let connector = doc(&s).page(1).unwrap().connects.iter().next().unwrap().from_sheet;
    run(&mut s, "sheet.set_cell", json!({"id": connector, "cell": "LineColor", "formula": "GUARD(RGB(9,9,9))"}));
    refused(&mut s, json!({"style": "harbor-caps"}), &["GUARD", "LineColor", &connector.to_string()]);
}

#[test]
fn a_position_on_a_locked_layer_stops_the_whole_chart() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    run(&mut s, "layer.add", json!({"name": "Held", "page": 1}));
    run(&mut s, "layer.assign", json!({"ids": [chart.reports[0]], "layers": ["Held"], "page": 1}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true, "page": 1}));
    let before = snapshot(&s);
    let e = s.execute("orgchart.change_style", &json!({"style": "tide-ledger", "page": 1})).unwrap_err().to_string();
    assert!(e.contains("Held"), "{e}");
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn a_page_with_no_chart_says_so() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    let e = s.execute("orgchart.change_style", &json!({"style": "tide-ledger"})).unwrap_err().to_string();
    assert!(e.contains("no org chart"), "{e}");
}

// ------------------------------------------------------------------------------------------------------------------ saved and read again

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// What the card of each position looks like, by its id: the look and the geometry.
fn cards(s: &Session, ids: &[u32]) -> Vec<(u32, String, Vec<Part>)> {
    ids.iter().map(|id| (*id, look(doc(s), *id), parts(doc(s), *id))).collect()
}

/// The looks compared with numbers to a millionth: what a file keeps of a number.
fn rounded(cards: &[(u32, String, Vec<Part>)]) -> Vec<String> {
    cards
        .iter()
        .map(|(id, look, parts)| {
            let parts: Vec<String> = parts
                .iter()
                .map(|p| {
                    let rows: Vec<String> = p
                        .rows
                        .iter()
                        .map(|(kind, cells)| format!("{kind} {:?}", cells.iter().map(|(n, v)| (n.clone(), (v * 1.0e6).round())).collect::<Vec<_>>()))
                        .collect();
                    format!("{}{}{} {rows:?}", p.no_fill, p.no_line, p.no_show)
                })
                .collect();
            format!("{id} {look} {parts:?}")
        })
        .collect()
}

fn saved_clean(saved: &Value) {
    assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{saved}");
}

#[test]
fn a_styled_chart_with_a_picture_is_kept_by_a_diacraft_and_a_vsdx_save_and_can_be_restyled_and_given_back() {
    for ext in ["diacraft", "vsdx"] {
        for style in ["shell-locket", "reed-post", "salt-pillar", "harbor-caps"] {
            let dir = Dir::new();
            let mut s = blank_session();
            s.pin_clock(Some(PINNED));
            let chart = made(&mut s, &dir, true);
            let ids = chart.positions();
            apply(&mut s, style);
            let want_facts = facts(&mut s, &ids);
            let want = rounded(&cards(&s, &ids));
            let path = dir.path(&format!("chart.{ext}"));
            let saved = run(&mut s, "file.save_as", json!({ "path": path }));
            if ext == "vsdx" {
                saved_clean(&saved);
            }
            let mut back = opened(&path);
            assert_eq!(run(&mut back, "orgchart.info", json!({}))["style"], style, "{ext}");
            assert_eq!(facts(&mut back, &ids), want_facts, "{ext} {style}");
            assert_eq!(rounded(&cards(&back, &ids)), want, "{ext} {style}");
            // The file that came back takes another family, and a save into it keeps that.
            apply(&mut back, "ink-lantern");
            let ink = rounded(&cards(&back, &ids));
            run(&mut back, "file.save", json!({}));
            let mut again = opened(&path);
            assert_eq!(rounded(&cards(&again, &ids)), ink, "{ext}: saved into itself");
            apply(&mut again, "default");
            assert_eq!(run(&mut again, "orgchart.info", json!({}))["style"], "default", "{ext}");
            for id in chart.positions() {
                assert_eq!(parts(doc(&again), id).len(), 1, "{ext}: the plain card again");
            }
            check_session(&again).unwrap();
        }
    }
}

#[test]
fn an_odg_of_a_styled_chart_keeps_the_family_the_people_and_the_links_and_says_what_it_cannot() {
    // A group position's picture is on its frame member, which holds no text, so a styled chart with a picture is written, its family kept. (
    // refusal stands for the single form only: `orgchart_files.rs`.)
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    made(&mut s, &dir, true);
    apply(&mut s, "tide-ledger");
    let path = dir.path("pic.odg");
    saved_clean(&run(&mut s, "file.save_as", json!({ "path": path })));
    assert_eq!(run(&mut opened(&path), "orgchart.info", json!({}))["style"], "tide-ledger");
    for (style, _) in FAMILIES {
        let dir = Dir::new();
        let mut s = blank_session();
        s.pin_clock(Some(PINNED));
        let chart = made(&mut s, &dir, false);
        apply(&mut s, style);
        let ids = chart.positions();
        let want_facts = facts(&mut s, &ids);
        let path = dir.path(&format!("{style}.odg"));
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        saved_clean(&saved);
        let mut back = opened(&path);
        assert_eq!(run(&mut back, "orgchart.info", json!({}))["style"], style);
        assert_eq!(facts(&mut back, &ids), want_facts, "{style}");
        let lost: Vec<_> = ids.iter().flat_map(|id| kept_in_odg(doc(&s), doc(&back), *id)).collect();
        assert_eq!(lost, Vec::new(), "{style}: an .odg written from the model keeps the look");
        // Saved into itself, the file takes the default look back.
        apply(&mut back, "default");
        back.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("{style}: {e}"));
        let mut again = opened(&path);
        assert_eq!(run(&mut again, "orgchart.info", json!({}))["style"], "default", "{style}");
        assert_eq!(facts(&mut again, &ids), want_facts, "{style}: saved into itself");
        // The session that wrote an .odg takes the default and saves into it too.
        let own = dir.path("own.odg");
        run(&mut s, "file.save_as", json!({ "path": own }));
        apply(&mut s, "default");
        run(&mut s, "file.save", json!({}));
        assert_eq!(run(&mut opened(&own), "orgchart.info", json!({}))["style"], "default", "{style}: the writer's own session");
        for id in chart.positions() {
            assert_eq!(parts(doc(&again), id).len(), 1, "{style}: a plain card");
        }
        check_session(&again).unwrap();
        // A chart never styled, opened from an .odg, takes the family and saves into the file or says why not.
        let plain = dir.path("plain.odg");
        {
            let mut fresh = blank_session();
            fresh.pin_clock(Some(PINNED));
            made(&mut fresh, &dir, false);
            run(&mut fresh, "file.save_as", json!({ "path": plain }));
        }
        let mut opened_plain = opened(&plain);
        let bytes = dir.read("plain.odg");
        apply(&mut opened_plain, style);
        // An `.odg` saved into itself takes every family: an outline with its sets, a run's colour of a formula; a family it could not write would be refused in words with the file left as it was.
        match opened_plain.execute("file.save", &json!({})) {
            Ok(_) => {
                assert!(SAVED_INTO_AN_ODG.contains(&style), "{style} is saved into the file now: add it to the list and to the docs");
                assert_eq!(run(&mut opened(&plain), "orgchart.info", json!({}))["style"], style, "{style}: saved into itself");
            }
            Err(e) => {
                assert!(!SAVED_INTO_AN_ODG.contains(&style), "{style}: {e}");
                assert!(e.to_string().contains("saving does not yet write this change"), "{style}: {e}");
                assert_eq!(dir.read("plain.odg"), bytes, "{style}: nothing was written");
            }
        }
        let native = dir.path("from-odg.diacraft");
        run(&mut opened_plain, "file.save_as", json!({ "path": native }));
        assert_eq!(run(&mut opened(&native), "orgchart.info", json!({}))["style"], style, "{style}: Save As .diacraft holds it");
        check_session(&opened_plain).unwrap();
    }
}

#[test]
fn a_tall_chart_read_again_from_any_file_takes_the_default_and_another_family_where_it_stands() {
    // A file keeps the numbers of a card, not always the formulas of its pin: a card that is made another size must stay about its middle.
    for ext in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = blank_session();
        s.pin_clock(Some(PINNED));
        let chart = made(&mut s, &dir, false);
        let ids = chart.positions();
        let plain: Vec<_> = ids.iter().map(|id| (number(doc(&s), *id, "Width"), number(doc(&s), *id, "Height"), centre(doc(&s), *id))).collect();
        apply(&mut s, "reed-post");
        let path = dir.path(&format!("tall.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let stands = |s: &Session, step: &str| {
            for (id, was) in ids.iter().zip(&plain) {
                let d = doc(s);
                let now = (number(d, *id, "Width"), number(d, *id, "Height"), centre(d, *id));
                let close = |a: f64, b: f64| (a - b).abs() < 1.0e-4;
                assert!(close(now.0, was.0) && close(now.1, was.1), "{ext} {step} {id}: the size of before: {now:?} {was:?}");
                assert!(close(now.2.0, was.2.0) && close(now.2.1, was.2.1), "{ext} {step} {id}: it stays where it was: {now:?} {was:?}");
            }
        };
        for next in ["default", "tide-ledger"] {
            let mut back = opened(&path);
            apply(&mut back, next);
            stands(&back, next);
            // And so it is when the file is saved into itself and read again.
            let copy = dir.path(&format!("copy-{next}.{ext}"));
            std::fs::copy(&path, &copy).unwrap();
            let mut copied = opened(&copy);
            apply(&mut copied, next);
            run(&mut copied, "file.save", json!({}));
            stands(&opened(&copy), &format!("{next}, saved and read again"));
        }
        // And a card of a file made tall again stands where it stood.
        let mut back = opened(&path);
        apply(&mut back, "default");
        apply(&mut back, "reed-post");
        for (id, was) in ids.iter().zip(&plain) {
            let now = centre(doc(&back), *id);
            assert!(
                (now.0 - was.2.0).abs() < 1.0e-4 && (now.1 - was.2.1).abs() < 1.0e-4,
                "{ext} {id}: made tall where it stood: {now:?} {:?}",
                was.2
            );
        }
    }
}

/// What of a card is not the same after an `.odg` save: (shape, before, after).
fn kept_in_odg(was: &Document, now: &Document, id: u32) -> Vec<(u32, String, String)> {
    let mut out = Vec::new();
    for name in [
        "FillPattern",
        "FillForegnd",
        "FillGradientEnabled",
        "LinePattern",
        "LineColor",
        "LineWeight",
        "ShdwPattern",
        "ShdwForegnd",
        "ShapeShdwOffsetX",
        "Rounding",
        "TxtPinX",
        "TxtWidth",
        "TxtPinY",
        "TxtHeight",
    ] {
        let (a, b) = (cell(was, id, name), cell(now, id, name));
        let same = a == b || a.parse::<f64>().ok().zip(b.parse::<f64>().ok()).is_some_and(|(x, y)| (x - y).abs() < 1.0e-4);
        if !same {
            out.push((id, format!("{name} {a}"), b));
        }
    }
    let (a, b) = (stops(was, id), stops(now, id));
    if a.len() != b.len() || a.iter().zip(&b).any(|(x, y)| x.0 != y.0 || (x.1 - y.1).abs() > 2.0e-3) {
        out.push((id, format!("stops {a:?}"), format!("{b:?}")));
    }
    let shape = |d: &Document| {
        parts(d, id).iter().map(|p| format!("{:?} fill{} line{} show{}", p.kinds(), !p.no_fill, !p.no_line, !p.no_show)).collect::<Vec<_>>()
    };
    if shape(was) != shape(now) {
        out.push((id, format!("paths {:?}", shape(was)), format!("{:?}", shape(now))));
    }
    let text = |d: &Document| (row_cell(d, id, "Character", None, 0, "Color"), row_cell(d, id, "Paragraph", None, 0, "HorzAlign"));
    if text(was) != text(now) {
        out.push((id, format!("text {:?}", text(was)), format!("{:?}", text(now))));
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------ the gallery's picture and the budgets

#[test]
fn the_sample_a_gallery_tile_draws_holds_three_cards_of_the_family() {
    for (id, _) in FAMILIES.into_iter().chain([("default", "Default")]) {
        let sample = org_style::sample(id).unwrap();
        let page = sample.first_foreground_page().unwrap().id;
        let positions = org::positions(&sample, page).unwrap();
        assert_eq!(positions.len(), 3, "{id}");
        assert_eq!(org_style::page_style(&sample, &positions), id);
        assert_eq!(org::chart(&sample, page).unwrap().links.len(), 2, "{id}: two connectors");
        // The picture shows the whole chart: every card is on the page, the executive above the managers, and no two cards overlap.
        let boxes: Vec<(f64, f64, f64, f64)> = positions
            .iter()
            .map(|p| {
                let c = shape_corners(&sample, page, p.id).unwrap();
                let xs = c.iter().map(|q| q.0);
                let ys = c.iter().map(|q| q.1);
                (
                    xs.clone().fold(f64::INFINITY, f64::min),
                    ys.clone().fold(f64::INFINITY, f64::min),
                    xs.fold(f64::NEG_INFINITY, f64::max),
                    ys.fold(f64::NEG_INFINITY, f64::max),
                )
            })
            .collect();
        let (w, h) = (org_style::SAMPLE_WIDTH, org_style::SAMPLE_HEIGHT);
        for b in &boxes {
            assert!(b.0 >= 0.0 && b.1 >= 0.0 && b.2 <= w && b.3 <= h, "{id}: a card off the page: {b:?} of {w} by {h}");
        }
        assert!(boxes[0].1 > boxes[1].3 && boxes[0].1 > boxes[2].3, "{id}: the executive stands above: {boxes:?}");
        assert!(boxes[1].2 <= boxes[2].0 || boxes[2].2 <= boxes[1].0, "{id}: the managers stand side by side: {boxes:?}");
    }
    assert!(org_style::sample("nothing").is_err());
}

/// A page of `n` positions apart, each a report of the one before it in a chain of short links, made by one edit.
fn many(s: &mut Session, n: usize) {
    let spec = diacraft_engine::stencil::find_master("orgchart.position").unwrap();
    s.edit("Many positions", |d| {
        for i in 0..n {
            let (x, y) = (1.0 + 2.5 * f64::from(u32::try_from(i % 50).unwrap()), 1.0 + 1.5 * f64::from(u32::try_from(i / 50).unwrap()));
            diacraft_engine::draw::drop_shape(d, 1, spec, x, y).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_chart_of_four_hundred_positions_is_styled_and_given_back_in_one_step_each() {
    let mut s = blank_session();
    many(&mut s, 400);
    let before = steps(&s);
    let said = apply(&mut s, "salt-pillar");
    assert_eq!(said["positions"], 400, "{said}");
    apply(&mut s, "default");
    assert_eq!(steps(&s), before + 2);
    check_session(&s).unwrap();
}

#[test]
#[ignore = "timed: cargo nextest run -p diacraft-engine --test it --run-ignored only org_style"]
fn the_time_of_a_style_on_five_thousand_positions() {
    let mut s = blank_session();
    many(&mut s, 5_000);
    let start = std::time::Instant::now();
    apply(&mut s, "salt-pillar");
    let styled = start.elapsed();
    apply(&mut s, "default");
    eprintln!("5000 positions: salt-pillar {styled:?}, default {:?}", start.elapsed() - styled);
}
#[test]
fn more_positions_than_a_change_takes_are_refused_in_words_with_nothing_changed() {
    let mut s = blank_session();
    many(&mut s, 1);
    // The one position copied up to one more than the most a change takes.
    s.edit("Copies", |d| {
        let template = Arc::clone(d.page(1).unwrap().shapes.get(0).unwrap());
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        for id in 2..=5_001_u32 {
            let mut shape = (*template).clone();
            shape.id = id;
            page.push_shape(Arc::new(shape));
        }
        Ok(())
    })
    .unwrap();
    let before = snapshot(&s);
    let e = s.execute("orgchart.change_style", &json!({"style": "tide-ledger"})).unwrap_err().to_string();
    assert!(e.contains("5001") && e.contains("5000"), "{e}");
    assert_eq!(snapshot(&s).document, before.document);
}

/// The `Size` of every `Character` row of a shape, by its `IX`, in inches of paper.
fn rows_of(d: &Document, id: u32) -> BTreeMap<u32, f64> {
    let res = Resolver::new(d);
    let rows = res.effective_rows(&sheet_of(d, 1, id), &SectionKey::new("Character", None)).unwrap_or_default();
    rows.iter()
        .filter_map(|row| match row.key {
            RowKey::Ix(ix) => Some((ix, row_number(d, id, "Character", None, ix, "Size"))),
            RowKey::Name(_) => None,
        })
        .collect()
}

/// The sizes of a position's runs, keyed as the 0.2.5 single shape's `Character` rows: 0 the name, 1 the title, each further run after them. On a group position
/// the name's run is its `name` member's row 0 (a further run of that member is keyed 100 and up) and the title's is the group's row 0 (the group's row `k` is keyed `k + 1`).
fn sizes(d: &Document, id: u32) -> BTreeMap<u32, f64> {
    let home = name_home(d, id);
    if home == id {
        return rows_of(d, id);
    }
    let mut out: BTreeMap<u32, f64> = rows_of(d, home).into_iter().map(|(ix, size)| (if ix == 0 { 0 } else { 100 + ix }, size)).collect();
    out.extend(rows_of(d, id).into_iter().map(|(ix, size)| (ix + 1, size)));
    out
}

#[track_caller]
fn assert_size(what: &str, got: f64, want: f64) {
    assert!(near(got, want), "{what}: got {} pt, want {} pt", got * 72.0, want * 72.0);
}

#[track_caller]
fn assert_fitted(what: &str, size: f64) {
    assert!((FLOOR - 1.0e-6..=CAP + 1.0e-6).contains(&size), "{what}: {} pt, want 5 to 8.25 pt", size * 72.0);
}

/// The places, in inches of the page, of the pixels that the words of the positions paint at 100 % (96 to the inch): those that differ between the page and the same page with the words of
/// every position hidden.
#[expect(clippy::cast_precision_loss, reason = "a page at 96 pixels to the inch holds fewer than a million pixels, exact in f64")]
fn word_ink(s: &Session, ids: &[u32]) -> Vec<(f64, f64)> {
    let shown = doc(s).clone();
    let mut hidden = shown.clone();
    for id in ids {
        // Both homes' words: the group's own and its `name` member's.
        for at in [*id, name_home(&shown, *id)] {
            let sheet = sheet_of(&hidden, 1, at);
            hidden.write_cell(&sheet, &CellAddr::direct("HideText"), CellEdit::Value(CellValue::from_text("1")), WriteOrigin::Drawing).unwrap();
        }
    }
    let render = |d: &Document| crate::support::untimed::renderer().render(d, 1, &View::fit_page(d, 1, 96.0).unwrap());
    let (with, without) = (render(&shown), render(&hidden));
    let height = page_paper_size(&shown, 1).unwrap().1;
    let width = with.width as usize;
    with.rgba_premul
        .as_chunks::<4>()
        .0
        .iter()
        .zip(without.rgba_premul.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 24))
        .map(|(n, _)| (((n % width) as f64 + 0.5) / 96.0, height - ((n / width) as f64 + 0.5) / 96.0))
        .collect()
}

/// The box of a shape on the page: left, bottom, right, top, with a pixel of slack.
fn box_of(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let c = shape_corners(doc(s), 1, id).unwrap();
    let slack = 1.0 / 96.0;
    let low = |f: fn(&(f64, f64)) -> f64| c.iter().map(f).fold(f64::INFINITY, f64::min) - slack;
    let high = |f: fn(&(f64, f64)) -> f64| c.iter().map(f).fold(f64::NEG_INFINITY, f64::max) + slack;
    (low(|p| p.0), low(|p| p.1), high(|p| p.0), high(|p| p.1))
}

fn within(b: (f64, f64, f64, f64), p: (f64, f64)) -> bool {
    p.0 >= b.0 && p.0 <= b.2 && p.1 >= b.1 && p.1 <= b.3
}

/// How many pixels of the words stand outside every card, and the first of them.
fn words_outside(s: &Session, ids: &[u32]) -> (usize, Vec<(f64, f64)>) {
    let boxes: Vec<_> = ids.iter().map(|id| box_of(s, *id)).collect();
    let outside: Vec<_> = word_ink(s, ids).into_iter().filter(|p| !boxes.iter().any(|b| within(*b, *p))).collect();
    (outside.len(), outside.into_iter().take(4).collect())
}

/// A session whose page is tall enough for the charts of these tests: a card off the page paints nothing, which would say nothing of its words.
fn tall_page() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    s
}

/// No word crosses the edge of a card, so none reaches a connector between two of them; and every card paints its words.
#[track_caller]
fn assert_words_inside(s: &Session, ids: &[u32], what: &str) {
    let page = page_paper_size(doc(s), 1).unwrap();
    for id in ids {
        let b = box_of(s, *id);
        assert!(b.0 >= 0.0 && b.1 >= 0.0 && b.2 <= page.0 && b.3 <= page.1, "{what}: shape {id} is off the page: {b:?}");
    }
    let (n, some) = words_outside(s, ids);
    assert_eq!(n, 0, "{what}: pixels of words outside every card, such as {some:?}");
    for id in ids {
        let ink = word_ink(s, &[*id]);
        assert!(!ink.is_empty() && ink.iter().all(|p| within(box_of(s, *id), *p)), "{what}: shape {id} paints its words in its own card");
    }
}

/// How the words of a shape lie in its text block, in the bundled faces.
fn fit_of(s: &Session, id: u32) -> TextFit {
    let d = doc(s);
    let one = |id: u32| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        with_text_measurer(d, &FontDb::bundled(), |m| m.fit(&at, &[], 1.0)).unwrap()
    };
    // Both homes' words: what either does.
    let (group, name) = (one(id), one(name_home(d, id)));
    TextFit { overflow: group.overflow || name.overflow, broken_word: group.broken_word || name.broken_word }
}

/// A chart of the same shape as [`made`]'s whose positions keep the words they drop with: `Name` over the kind of position.
fn dropped(s: &mut Session) -> Vec<u32> {
    let boss = put(s, "executive", (4.25, 9.5));
    let m0 = put_under(s, "manager", boss);
    let m1 = put_under(s, "manager", boss);
    let r0 = put_under(s, "position", m0);
    let r1 = put_under(s, "assistant", m1);
    vec![boss, m0, m1, r0, r1]
}

/// Gives a card the recipe's nominal size, 84 by 34 px at 96 to the inch, about its middle.
fn nominal(s: &mut Session, id: u32) {
    let c = centre(doc(s), id);
    let (w, h) = (84.0 / 96.0, 34.0 / 96.0);
    run(s, "shape.resize", json!({"id": id, "x": c.0 - w / 2.0, "y": c.1 - h / 2.0, "width": w, "height": h}));
}

#[test]
fn an_ordinary_chart_keeps_every_label_in_its_card_at_no_more_than_the_recipes_eleven_pixels() {
    assert!(MANIFEST.contains("nominal 84 × 34 nodes") && MANIFEST.contains("11 px live name/role text"), "the recipe");
    for named in [true, false] {
        let dir = Dir::new();
        let mut s = tall_page();
        let ids: Vec<u32> = if named { made(&mut s, &dir, false).positions().to_vec() } else { dropped(&mut s) };
        for (id, name) in FAMILIES {
            apply(&mut s, id);
            for position in &ids {
                let held = sizes(doc(&s), *position);
                assert_eq!(held.keys().copied().collect::<Vec<_>>(), [0, 1], "{name}: no run is added");
                for (row, size) in &held {
                    let what = format!("{name} (named {named}) shape {position} row {row}");
                    assert_fitted(&what, *size);
                    if id != "reed-post" {
                        assert_size(&what, *size, CAP);
                    }
                }
                // The weights of the two runs are not the recipe's to change.
                let style = |row| run_cell(doc(&s), *position, row, "Style");
                assert_eq!((style(0), style(1)), (Some("1".to_owned()), Some("0".to_owned())));
            }
            assert_words_inside(&s, &ids, &format!("{name} (named {named})"));
            for position in &ids {
                assert_eq!(fit_of(&s, *position), TextFit::default(), "{name} (named {named}) shape {position}: in its block, every word whole");
            }
        }
    }
}

#[test]
fn cards_of_the_recipes_nominal_size_keep_name_and_position_inside_them() {
    let mut s = tall_page();
    let boss = put(&mut s, "position", (4.25, 8.0));
    let under = [put_under(&mut s, "position", boss), put_under(&mut s, "position", boss)];
    let ids = [boss, under[0], under[1]];
    for id in ids {
        nominal(&mut s, id);
    }
    for (id, name) in FAMILIES {
        apply(&mut s, id);
        for position in ids {
            for (row, size) in sizes(doc(&s), position) {
                let what = format!("{name} shape {position} row {row}");
                assert_fitted(&what, size);
                if WIDE_WORDS.contains(&id) {
                    assert_size(&what, size, CAP);
                }
            }
        }
        assert_words_inside(&s, &ids, name);
        for position in ids {
            assert_eq!(fit_of(&s, position), TextFit::default(), "{name} shape {position}");
        }
    }
}

#[test]
fn a_larger_card_never_has_larger_words_and_a_drawing_scale_does_not_change_them() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    apply(&mut s, "tide-ledger");
    run(&mut s, "shape.resize", json!({"id": chart.boss, "x": 0.5, "y": 7.5, "width": 4.2, "height": 1.7}));
    let steps_before = steps(&s);
    apply(&mut s, "tide-ledger");
    assert_eq!(steps(&s), steps_before, "a card twice the size needs nothing new");
    for size in sizes(doc(&s), chart.boss).values() {
        assert_size("a card twice the size", *size, CAP);
    }
    // A page drawn at 1 to 10: the words are as large on paper as on a plain page.
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 10.0}));
    let id = put(&mut s, "position", (40.0, 50.0));
    apply(&mut s, "shell-locket");
    assert!(number(doc(&s), id, "Width") > 5.0, "drawing units");
    for size in sizes(doc(&s), id).values() {
        assert_size("on paper", *size, CAP);
    }
}

#[test]
fn an_overlong_name_takes_the_least_size_is_neither_cut_nor_changed_and_is_fitted_again_by_the_next_style() {
    let mut s = tall_page();
    let id = put(&mut s, "position", (4.25, 6.0));
    let long = "Wolfeschlegelsteinhausenbergerdorffvoralternwarengewissenhaft";
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": long}));
    let want = facts(&mut s, &[id]);
    apply(&mut s, "tide-ledger");
    for size in sizes(doc(&s), id).values() {
        assert_size("a name no card holds", *size, FLOOR);
    }
    assert_eq!(facts(&mut s, &[id]), want, "nothing is cut");
    // A word longer than a line is broken within itself and stays in the card.
    assert!(fit_of(&s, id).broken_word, "{:?}", fit_of(&s, id));
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Ann Li"}));
    apply(&mut s, "tide-ledger");
    for size in sizes(doc(&s), id).values() {
        assert_size("fitted again", *size, CAP);
    }
    assert_words_inside(&s, &[id], "a short name again");
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Title", "value": "Deputy keeper of the lower harbour records ".repeat(20)}));
    apply(&mut s, "tide-ledger");
    for size in sizes(doc(&s), id).values() {
        assert_size("a title of hundreds of words", *size, FLOOR);
    }
    assert!(fit_of(&s, id).overflow && words_outside(&s, &[id]).0 > 0, "words past the card are drawn: nothing is hidden or cut");
}

/// A size a person gives one run of a position: the name's row is `Char.Size`, the title's `Char.Size[2]`, as on the 0.2.5 single shape. On a group position the
/// name's run is the `name` member's `Char.Size` and the title's the group's `Char.Size`.
fn size_run(s: &mut Session, id: u32, cell: &str, size: &str) {
    let home = name_home(doc(s), id);
    let (at, cell) = match cell {
        "Char.Size" if home != id => (home, "Char.Size"),
        "Char.Size[2]" if home != id => (id, "Char.Size"),
        _ => (id, cell),
    };
    run(s, "sheet.set_cell", json!({"id": at, "cell": cell, "formula": size}));
}

#[test]
fn a_size_a_person_gave_a_run_stays_and_the_others_follow_the_recipe_and_come_back() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let ([m0, m1], r0) = (chart.managers, chart.reports[0]);
    // The name of one manager is given 14 points; the title of the other is given the 10 points a name drops with, which is a person's choice for a title; and a report's whole text is
    // given 4 points, less than any family would choose.
    size_run(&mut s, m0, "Char.Size", "14 pt");
    size_run(&mut s, m1, "Char.Size[2]", "10 pt");
    run(&mut s, "text.format", json!({"ids": [r0], "size": 4}));
    let before = doc(&s).clone();
    let (own0, own1) = (sizes(&before, m0), sizes(&before, m1));
    assert_size("set", own0[&0], 14.0 / 72.0);
    assert_size("set", own1[&1], NAME_SIZE);
    assert_size("dropped", own0[&1], DROPPED);
    let own2 = sizes(&before, r0);
    assert!(own2.values().all(|size| near(*size, 4.0 / 72.0)), "{own2:?}");
    for style in ["shell-locket", "reed-post"] {
        apply(&mut s, style);
        let d = doc(&s);
        assert_size(&format!("{style}: the name a person sized"), sizes(d, m0)[&0], 14.0 / 72.0);
        assert_fitted(&format!("{style}: the title beside it"), sizes(d, m0)[&1]);
        assert_size(&format!("{style}: the title a person sized"), sizes(d, m1)[&1], NAME_SIZE);
        assert_fitted(&format!("{style}: the name beside it"), sizes(d, m1)[&0]);
        assert_eq!(sizes(d, r0), own2, "{style}: a whole text a person sized");
    }
    apply(&mut s, "default");
    assert_eq!((sizes(doc(&s), m0), sizes(doc(&s), m1), sizes(doc(&s), r0)), (own0, own1, own2), "the sizes of before");
    assert_eq!(own_cells(doc(&s)), own_cells(&before), "and nothing of the families is left");
}

#[test]
fn a_persons_size_that_no_card_holds_is_left_and_does_not_make_the_other_run_small() {
    let mut s = tall_page();
    let id = put(&mut s, "position", (4.25, 8.0));
    nominal(&mut s, id);
    size_run(&mut s, id, "Char.Size[2]", "24 pt");
    apply(&mut s, "reed-post");
    assert_size("the person's title", sizes(doc(&s), id)[&1], 24.0 / 72.0);
    assert_size("the name is not shrunk for it", sizes(doc(&s), id)[&0], CAP);
}

#[test]
fn a_size_set_after_a_style_stays_through_another_family_and_the_default() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let (id, m0) = (chart.boss, chart.managers[0]);
    // The sizes the two cards hold before the first family: the drop's, which the default gives back.
    let (dropped, dropped_m0) = (sizes(doc(&s), id), sizes(doc(&s), m0));
    apply(&mut s, "tide-ledger");
    size_run(&mut s, id, "Char.Size[2]", "20 pt");
    // A run split off after the style (typed words in the title line set in italics) is no choice of a size: it follows the recipe.
    run(&mut s, "shape.set_text", json!({"id": m0, "text": "Jo\nHead"}));
    run(&mut s, "text.format", json!({"ids": [m0], "start": 3, "end": 7, "italic": true}));
    assert!(sizes(doc(&s), m0).len() > 2, "a run of its own: {:?}", sizes(doc(&s), m0));
    apply(&mut s, "ink-lantern");
    let d = doc(&s);
    assert_size("the person's title", sizes(d, id)[&1], 20.0 / 72.0);
    assert_size("the name", sizes(d, id)[&0], CAP);
    for size in sizes(d, m0).values() {
        assert_size("every run of the other card", *size, CAP);
    }
    let styled = sizes(d, m0);
    let steps_before = steps(&s);
    apply(&mut s, "default");
    assert_eq!(steps(&s), steps_before + 1);
    let d = doc(&s);
    assert_size("the person's title still", sizes(d, id)[&1], 20.0 / 72.0);
    assert_size("the name of before", sizes(d, id)[&0], dropped[&0]);
    // Row 0 is the name's and row 1 the title's; the split run holds words of the title line.
    for (row, size) in sizes(d, m0) {
        let want = if row == 0 { dropped_m0[&0] } else { dropped_m0[&1] };
        assert_size(&format!("row {row} takes the size of its line"), size, want);
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(sizes(doc(&s), m0), styled, "undo");
    check_session(&s).unwrap();
}

#[test]
fn a_guarded_text_size_refuses_a_style_and_a_guarded_size_of_a_persons_own_is_left() {
    let dir = Dir::new();
    let mut s = blank_session();
    let chart = made(&mut s, &dir, false);
    let last = chart.reports[1];
    // The name's run (the `name` member's on a group position) guarded at the size it drops with (the 8 pt): a size a family writes, so the style is refused.
    let home = name_home(doc(&s), last);
    run(&mut s, "sheet.set_cell", json!({"id": home, "cell": "Char.Size", "formula": "GUARD(8 pt)"}));
    let before = snapshot(&s);
    let e = s.execute("orgchart.change_style", &json!({"style": "tide-ledger"})).unwrap_err().to_string();
    for word in ["GUARD", "Character", "Size", &last.to_string()] {
        assert!(e.contains(word), "`{word}` in: {e}");
    }
    assert_eq!((snapshot(&s).document, snapshot(&s).undo_steps), (before.document, before.undo_steps), "{e}");
    // A guarded size that no family would write stands in no way.
    run(&mut s, "sheet.set_cell", json!({"id": home, "cell": "Char.Size", "formula": "GUARD(14 pt)", "force": true}));
    apply(&mut s, "tide-ledger");
    assert_size("kept", sizes(doc(&s), last)[&0], 14.0 / 72.0);
    apply(&mut s, "default");
    assert_size("kept", sizes(doc(&s), last)[&0], 14.0 / 72.0);
    assert_size("the title", sizes(doc(&s), last)[&1], DROPPED);
}

#[test]
fn the_text_sizes_are_kept_by_a_diacraft_and_a_vsdx_save_are_set_again_there_and_come_back() {
    for ext in ["diacraft", "vsdx"] {
        let dir = Dir::new();
        let mut s = blank_session();
        s.pin_clock(Some(PINNED));
        let chart = made(&mut s, &dir, false);
        size_run(&mut s, chart.managers[0], "Char.Size", "14 pt");
        apply(&mut s, "salt-pillar");
        let path = dir.path(&format!("text.{ext}"));
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        if ext == "vsdx" {
            saved_clean(&saved);
        }
        let mut back = opened(&path);
        for id in chart.positions() {
            assert_eq!(sizes(doc(&back), id), sizes(doc(&s), id), "{ext} {id}");
        }
        // A card made small in the file that came back is fitted by the style chosen again: its sizes are still the family's.
        run(&mut back, "shape.resize", json!({"id": chart.boss, "x": 0.5, "y": 7.5, "width": 0.6, "height": 0.3}));
        apply(&mut back, "salt-pillar");
        assert!(sizes(doc(&back), chart.boss)[&0] < CAP - 1.0e-3, "{ext}: fitted after the file: {:?}", sizes(doc(&back), chart.boss));
        apply(&mut back, "reed-post");
        run(&mut back, "file.save", json!({}));
        let mut again = opened(&path);
        assert_eq!(sizes(doc(&again), chart.reports[0]), sizes(doc(&back), chart.reports[0]), "{ext}: restyled and saved");
        assert_size(&format!("{ext}: the person's size"), sizes(doc(&again), chart.managers[0])[&0], 14.0 / 72.0);
        apply(&mut again, "default");
        for id in chart.positions() {
            let name = if id == chart.managers[0] { 14.0 / 72.0 } else { DROPPED };
            let held = sizes(doc(&again), id);
            assert_size(&format!("{ext} {id}: the name"), held[&0], name);
            assert_size(&format!("{ext} {id}: the title"), held[&1], DROPPED);
        }
        run(&mut again, "file.save", json!({}));
        assert_eq!(sizes(doc(&opened(&path)), chart.boss), sizes(doc(&again), chart.boss), "{ext}: the default saved");
    }
}

#[test]
fn an_odg_keeps_the_text_sizes_and_a_save_into_it_holds_them() {
    // Written from the model.
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    let chart = made(&mut s, &dir, false);
    apply(&mut s, "tide-ledger");
    let path = dir.path("styled.odg");
    saved_clean(&run(&mut s, "file.save_as", json!({ "path": path })));
    let close = |a: f64, b: f64| (a - b).abs() < 1.0e-4;
    let mut back = opened(&path);
    for size in sizes(doc(&back), chart.reports[0]).values() {
        assert!(close(*size, CAP), "written from the model: {} pt", size * 72.0);
    }
    apply(&mut back, "default");
    run(&mut back, "file.save", json!({}));
    let held = sizes(doc(&opened(&path)), chart.reports[0]);
    assert!(close(held[&0], DROPPED) && close(held[&1], DROPPED), "the default, saved into itself: {held:?}");
    // A chart never styled, opened from an .odg: each family it saves into the file holds the sizes, and the next family finds them its own.
    for style in SAVED_INTO_AN_ODG {
        let dir = Dir::new();
        let plain = dir.path("plain.odg");
        let mut fresh = blank_session();
        fresh.pin_clock(Some(PINNED));
        let chart = made(&mut fresh, &dir, false);
        run(&mut fresh, "file.save_as", json!({ "path": plain }));
        let mut opened_plain = opened(&plain);
        apply(&mut opened_plain, style);
        let id = chart.reports[0];
        let styled = sizes(doc(&opened_plain), id);
        run(&mut opened_plain, "file.save", json!({}));
        let mut again = opened(&plain);
        for (row, size) in sizes(doc(&again), id) {
            assert_fitted(style, size);
            assert!(close(size, styled[&row]), "{style}: {} pt", size * 72.0);
        }
        // The card is made small and given another family: the sizes are still the family's to set.
        run(&mut again, "shape.resize", json!({"id": id, "x": 0.5, "y": 0.5, "width": 0.4, "height": 0.2}));
        apply(&mut again, "kelp-clip");
        for size in sizes(doc(&again), id).values() {
            assert!(*size < CAP - 1.0e-3, "{style} then kelp-clip: {} pt", size * 72.0);
        }
        apply(&mut again, "default");
        let held = sizes(doc(&again), id);
        assert!(close(held[&0], DROPPED) && close(held[&1], DROPPED), "{style} then default: {held:?}");
    }
}

/// Gives each of `ids` a text of its own of these parts.
fn give_text(s: &mut Session, ids: &[u32], parts: &[TextPart]) {
    s.edit("Texts", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        for index in 0..page.shapes.len() {
            let shape = page.shapes.get(index).unwrap();
            if ids.contains(&shape.id) {
                let mut changed = (**shape).clone();
                changed.text = Some(Arc::new(Text { parts: parts.to_vec(), ..Text::default() }));
                page.shapes.set(index, Arc::new(changed)).unwrap();
            }
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_text_of_more_parts_than_are_measured_takes_the_least_size_without_a_layout() {
    // Two letters would fit at the most: the thousands of markers before them are what keeps the card from being measured, as a master's text of a million markers shared by every
    // position of a page would otherwise be walked and laid out for each.
    let mut s = tall_page();
    let id = put(&mut s, "position", (4.25, 6.0));
    let mut parts = vec![TextPart::Cp(0); 1_100];
    parts.push(TextPart::Chars("Jo".into()));
    give_text(&mut s, &[id], &parts);
    apply(&mut s, "tide-ledger");
    assert_size("not measured", sizes(doc(&s), id)[&0], FLOOR);
}

#[test]
fn a_change_measures_a_million_characters_at_the_most_and_leaves_the_rest_at_the_recipes_size() {
    let mut s = blank_session();
    many(&mut s, 2_100);
    let ids: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    // 500 characters stand in no card, so each card measured takes the least size.
    give_text(&mut s, &ids, &[TextPart::Cp(0), TextPart::Chars("harbour ".repeat(62).into())]);
    apply(&mut s, "tide-ledger");
    assert_size("the first card is measured", sizes(doc(&s), ids[0])[&0], FLOOR);
    assert_size("the last is past the budget", sizes(doc(&s), ids[2_099])[&0], CAP);
}

/// A position's own gradient stops come back with the default, whether the family put on it drew bands or one ink.
#[test]
fn a_familys_default_gives_a_positions_own_gradient_stops_back() {
    for family in ["tide-ledger", "shell-locket"] {
        let mut s = blank_session();
        let id = put(&mut s, "executive", (4.25, 9.5));
        s.edit("test: own stops", move |d| {
            let at = d.find_shape(Owner::Page(1), id).unwrap();
            let path = at.path.clone();
            let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
            let shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(path[0]).unwrap()).unwrap());
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.cells.insert(diacraft_doc::CellName::new("FillGradientEnabled"), diacraft_doc::Cell::constant(CellValue::from_text("1")));
            let mut section = diacraft_doc::Section::new("FillGradient", None);
            for (n, (colour, at)) in [("#ff0000", "0"), ("#00ff00", "0.5"), ("#0000ff", "1")].into_iter().enumerate() {
                let mut row = diacraft_doc::Row { ix: Some(u32::try_from(n).unwrap()), ..diacraft_doc::Row::default() };
                for (name, value) in [("GradientStopColor", colour), ("GradientStopColorTrans", "0"), ("GradientStopPosition", at)] {
                    row.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(CellValue::from_text(value)));
                }
                section.rows.push(Arc::new(row));
            }
            sheet.sections.push(Arc::new(section));
            Ok(())
        })
        .unwrap();
        let before = stops(doc(&s), id);
        assert_eq!(before.len(), 3, "{before:?}");
        apply(&mut s, family);
        assert_ne!(stops(doc(&s), id), before, "{family}: the family draws its own fill");
        apply(&mut s, "default");
        assert_eq!(stops(doc(&s), id), before, "{family}: the own stops are back");
        check_session(&s).unwrap();
    }
}

/// A `GUARD` on a cell of a `Geometry` section itself (`NoShow`) or on a gradient stop stops a style, as one on a row's cell does.
#[test]
fn a_guard_on_a_geometry_sections_own_cell_or_on_a_gradient_stop_stops_a_style() {
    let mut s = blank_session();
    let id = put(&mut s, "executive", (4.25, 9.5));
    let refused = |s: &mut Session, family: &str, words: &[&str]| {
        let before = snapshot(s);
        let e = s.execute("orgchart.change_style", &json!({"style": family, "page": 1})).unwrap_err().to_string();
        for word in words {
            assert!(e.contains(word), "{family}: {e} lacks {word}");
        }
        assert_eq!(snapshot(s).document, before.document, "nothing changed: {e}");
    };
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Geometry1.NoShow", "formula": "GUARD(FALSE)"}));
    refused(&mut s, "tide-ledger", &["GUARD", "Geometry1.NoShow", &id.to_string()]);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Geometry1.NoShow", "formula": "FALSE", "force": true}));
    // A gradient stop of the shape's own.
    s.edit("test: a guarded stop", move |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        let mut section = diacraft_doc::Section::new("FillGradient", None);
        for n in 0..2_u32 {
            let mut row = diacraft_doc::Row { ix: Some(n), ..diacraft_doc::Row::default() };
            row.cells.insert(
                diacraft_doc::CellName::new("GradientStopColor"),
                diacraft_doc::Cell::with_formula("GUARD(RGB(1,2,3))", Some(CellValue::from_text("#010203"))),
            );
            row.cells.insert(diacraft_doc::CellName::new("GradientStopPosition"), diacraft_doc::Cell::constant(CellValue::from_text(&n.to_string())));
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Ok(())
    })
    .unwrap();
    for family in ["tide-ledger", "shell-locket"] {
        refused(&mut s, family, &["GUARD", "FillGradient", "GradientStopColor", &id.to_string()]);
    }
}

/// Gives shape `id` of page 1 a `FillGradient` section of its own of `rows` stops, as a crafted file holds one; the stop of row `guard`, if any, is guarded.
fn many_stops(s: &mut Session, id: u32, rows: u32, guard: Option<u32>) {
    s.edit("test: many stops", move |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|section| section.name.as_str() != "FillGradient");
        let mut section = diacraft_doc::Section::new("FillGradient", None);
        for n in 0..rows {
            let mut row = diacraft_doc::Row { ix: Some(n), ..diacraft_doc::Row::default() };
            let colour = if guard == Some(n) {
                diacraft_doc::Cell::with_formula("GUARD(RGB(1,2,3))", Some(CellValue::from_text("#010203")))
            } else {
                diacraft_doc::Cell::constant(CellValue::from_text("#010203"))
            };
            row.cells.insert(diacraft_doc::CellName::new("GradientStopColor"), colour);
            let place = format!("{}", f64::from(n) / f64::from(rows));
            row.cells.insert(diacraft_doc::CellName::new("GradientStopPosition"), diacraft_doc::Cell::constant(CellValue::from_text(&place)));
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Ok(())
    })
    .unwrap();
}

/// Gives the master shape of shape `id` of page 1 `rows` gradient stops, which the shape inherits and holds none of itself.
fn master_stops(s: &mut Session, id: u32, rows: u32) {
    s.edit("test: the master's stops", move |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let step = Resolver::new(d).master_step(&at).unwrap().unwrap();
        for n in 0..rows {
            let addr = CellAddr::in_row("FillGradient", None, RowKey::Ix(n), "GradientStopColor");
            let value = CellEdit::Value(CellValue::from_text("#010203"));
            d.write_cell(&SheetRef::Shape(step.shape.clone()), &addr, value, WriteOrigin::Drawing).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

/// The stops of the `FillGradient` section shape `id` of page 1 holds of its own.
fn own_stops(d: &Document, id: u32) -> usize {
    let shape = d.page(1).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "FillGradient").map(|section| section.rows.len()).sum()
}

/// A style keeps the stops of a position's own, for the default to give back, and looks for a `GUARD` in them, as far as 256 rows: a position with more is refused whole,
/// rather than lose the ones past that or write over a guarded one. A section of 256 rows comes back whole.
#[test]
fn a_gradient_past_256_rows_stops_a_style_and_one_of_256_comes_back_whole() {
    for family in ["weathered-sail", "tide-ledger"] {
        for (rows, guard) in [(257_u32, None), (300, Some(280_u32))] {
            let mut s = blank_session();
            let id = put(&mut s, "executive", (4.25, 9.5));
            many_stops(&mut s, id, rows, guard);
            let before = snapshot(&s);
            match s.execute("orgchart.change_style", &json!({"style": family, "page": 1})) {
                Ok(_) => {
                    apply(&mut s, "default");
                    panic!("{family}: {rows} rows were accepted; the default then gives back {} of them", own_stops(doc(&s), id));
                }
                Err(e) => {
                    let e = e.to_string();
                    for word in ["FillGradient", "256", &id.to_string()] {
                        assert!(e.contains(word), "{family}: `{word}` in: {e}");
                    }
                    assert_eq!(snapshot(&s).document, before.document, "nothing changed: {e}");
                }
            }
        }
        let mut s = blank_session();
        let id = put(&mut s, "executive", (4.25, 9.5));
        many_stops(&mut s, id, 256, None);
        apply(&mut s, family);
        apply(&mut s, "default");
        assert_eq!(own_stops(doc(&s), id), 256, "{family}: every stop is back");
        check_session(&s).unwrap();
    }
    // Stops the master holds count too, for a family that draws bands over them (a one-ink family leaves them as they are).
    let mut s = blank_session();
    let id = put(&mut s, "executive", (4.25, 9.5));
    master_stops(&mut s, id, 257);
    assert_eq!(own_stops(doc(&s), id), 0, "the stops are the master's");
    let before = snapshot(&s);
    let e = s.execute("orgchart.change_style", &json!({"style": "salt-pillar", "page": 1})).unwrap_err().to_string();
    assert!(e.contains("256"), "{e}");
    assert_eq!(snapshot(&s).document, before.document, "nothing changed: {e}");
}
