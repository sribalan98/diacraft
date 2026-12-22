//! The Embellishments stencil: the 41 original ornaments of DiaCraft's four approved boards, reached through the public commands as a person reaches them: `stencil.list`,
//! `stencil.open`, `stencil.search` and `shape.drop`, then resized, undone, saved and read again. The expected names, board places, sizes, inks and weights below are the manifest's recipes
//! (`docs/design/decorative-sets/0.2.6/MANIFEST.md`, "Embellishments"), written here by hand: a change of an ornament is a change of this table too.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
mod functional;
mod resize_check;

use diacraft_doc::{CellAddr, Document, EffectiveRow, FormulaSlot, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_frame;
use diacraft_engine::stencil::work;
use diacraft_render::{Renderer, View};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::four;
use crate::run;
use crate::support::odg_build::{Dir, open_drawing};

use resize_check::stretched_size;

const STENCIL: &str = "embellishments";
/// The inks of the boards, as the cells hold them.
const PAPER: &str = "#efe9dc";
const INK: &str = "#0b0b0c";
const TEAL: &str = "#007a8c";
const MIST: &str = "#c3dcd6";
const RUST: &str = "#ae6549";
/// One logical unit of the manifest's glyph window, in inches: 48 units are one inch, so a stroke of 2 units is 3 points.
const UNIT: f64 = 1.0 / 48.0;

/// The forty-one, in the boards' reading order. A compact ornament fits a window of 48 by 48 units and a divider one of 100 by 28; the size is the board's own proportion fitted into its window.
const ORNAMENTS: [Ornament; 41] = [
    Ornament {
        id: "embellishments.tide-spandrel",
        name: "Tide Spandrel",
        place: (1, 1, 1),
        size: (48.0, 48.0),
        parts: &[part("Tide Spandrel", Some(INK), Some((TEAL, 2.0)), 5)],
    },
    Ornament {
        id: "embellishments.salt-stitch",
        name: "Salt Stitch",
        place: (1, 1, 2),
        size: (100.0, 100.0 * 32.0 / 388.0),
        parts: &[part("Rules", None, Some((INK, 2.0)), 2), part("Stitches", None, Some((TEAL, 2.0)), 5)],
    },
    Ornament {
        id: "embellishments.reed-rosette",
        name: "Reed Rosette",
        place: (1, 1, 3),
        size: (48.0 * 160.0 / 180.0, 48.0),
        parts: &[part("Petals", Some(TEAL), None, 6), part("Core", Some(PAPER), Some((INK, 1.0)), 1)],
    },
    Ornament {
        id: "embellishments.ink-weir",
        name: "Ink Weir",
        place: (1, 2, 1),
        size: (100.0, 100.0 * 105.0 / 387.0),
        parts: &[part("Ink Weir", Some(TEAL), Some((INK, 2.0)), 3)],
    },
    Ornament {
        id: "embellishments.tern-flights",
        name: "Tern Flights",
        place: (1, 2, 2),
        size: (48.0, 48.0 * 172.0 / 179.5),
        parts: &[part("Tern Flights", None, Some((TEAL, 3.0)), 3)],
    },
    Ornament {
        id: "embellishments.pebble-stop",
        name: "Pebble Stop",
        place: (1, 2, 3),
        size: (100.0, 100.0 * 70.6 / 387.0),
        parts: &[part("Pebble Stop", Some(RUST), Some((INK, 1.0)), 5)],
    },
    Ornament {
        id: "embellishments.kelp-frond",
        name: "Kelp Frond",
        place: (1, 3, 1),
        size: (48.0, 48.0 * 176.0 / 201.0),
        parts: &[part("Stem", None, Some((TEAL, 2.0)), 1), part("Leaves", Some(TEAL), None, 8)],
    },
    Ornament {
        id: "embellishments.folio-seal",
        name: "Folio Seal",
        place: (1, 3, 2),
        size: (48.0, 48.0),
        parts: &[part("Rings", None, Some((TEAL, 2.0)), 2), part("Centre", Some(INK), Some((INK, 2.0)), 5)],
    },
    Ornament {
        id: "embellishments.quay-knuckle",
        name: "Quay Knuckle",
        place: (1, 3, 3),
        size: (48.0, 48.0 * 179.3 / 206.0),
        parts: &[part("Quay Knuckle", Some(TEAL), Some((RUST, 2.0)), 5)],
    },
    Ornament {
        id: "embellishments.cairn-divider",
        name: "Cairn Divider",
        place: (2, 1, 1),
        size: (48.0, 48.0 * 178.0 / 241.0),
        parts: &[part("Cairn Divider", Some(INK), Some((TEAL, 1.0)), 5)],
    },
    Ornament {
        id: "embellishments.shell-fan",
        name: "Shell Fan",
        place: (2, 1, 2),
        size: (48.0, 48.0 * 178.6 / 314.6),
        parts: &[part("Shell Fan", Some(TEAL), Some((INK, 2.0)), 6)],
    },
    Ornament {
        id: "embellishments.ledger-sprout",
        name: "Ledger Sprout",
        place: (2, 1, 3),
        size: (48.0 * 125.0 / 179.0, 48.0),
        parts: &[part("Ledger Sprout", Some(TEAL), Some((INK, 1.0)), 5)],
    },
    Ornament {
        id: "embellishments.drift-knot",
        name: "Drift Knot",
        place: (2, 2, 1),
        size: (48.0, 48.0),
        parts: &[part("Drift Knot", None, Some((TEAL, 3.0)), 3)],
    },
    Ornament {
        id: "embellishments.copper-wake",
        name: "Copper Wake",
        place: (2, 2, 2),
        size: (100.0, 100.0 * 79.6 / 383.4),
        parts: &[part("Waves", None, Some((RUST, 2.0)), 2), part("Baseline", None, Some((TEAL, 2.0)), 1)],
    },
    Ornament {
        id: "embellishments.paper-burr",
        name: "Paper Burr",
        place: (2, 2, 3),
        size: (48.0, 48.0),
        parts: &[part("Star", Some(TEAL), None, 1), part("Disk", Some(PAPER), None, 1)],
    },
    Ornament {
        id: "embellishments.reef-compass",
        name: "Reef Compass",
        place: (2, 3, 1),
        size: (48.0, 48.0 * 178.0 / 188.0),
        parts: &[part("Points", Some(TEAL), None, 4), part("Centre", Some(RUST), None, 1), part("Ticks", None, Some((INK, 1.0)), 4)],
    },
    Ornament {
        id: "embellishments.firth-hook",
        name: "Firth Hook",
        place: (2, 3, 2),
        size: (48.0, 48.0 * 178.6 / 322.6),
        parts: &[part("Arrow", Some(TEAL), None, 1), part("Dot", Some(RUST), None, 1)],
    },
    Ornament {
        id: "embellishments.silt-chain",
        name: "Silt Chain",
        place: (2, 3, 3),
        size: (100.0, 100.0 * 66.6 / 387.0),
        parts: &[part("Left stop", Some(INK), None, 1), part("Chain", None, Some((TEAL, 2.0)), 1), part("Right stop", Some(INK), None, 1)],
    },
    Ornament {
        id: "embellishments.nacre-clasp",
        name: "Nacre Clasp",
        place: (3, 1, 1),
        size: (100.0, 20.0),
        parts: &[part("Ribbons", Some(TEAL), None, 2), part("Disk", Some(RUST), None, 1), part("Stems", None, Some((INK, 1.5)), 2)],
    },
    Ornament {
        id: "embellishments.ledge-arcade",
        name: "Ledge Arcade",
        place: (3, 1, 2),
        size: (100.0, 26.923076923),
        parts: &[part("Lintel", Some(TEAL), None, 4), part("Openings", Some(PAPER), Some((INK, 1.5)), 8)],
    },
    Ornament {
        id: "embellishments.scree-cascade",
        name: "Scree Cascade",
        place: (3, 1, 3),
        size: (48.0, 48.0),
        parts: &[part("Blocks", Some(TEAL), None, 3), part("Last block", Some(RUST), None, 1)],
    },
    Ornament {
        id: "embellishments.folio-wick",
        name: "Folio Wick",
        place: (3, 1, 4),
        size: (26.181818182, 48.0),
        parts: &[part("Folio Wick", Some(TEAL), Some((INK, 1.5)), 3)],
    },
    Ornament {
        id: "embellishments.shale-hourglass",
        name: "Shale Hourglass",
        place: (3, 2, 1),
        size: (48.0, 48.0),
        parts: &[part("Upper triangle", Some(TEAL), None, 1), part("Lower triangle and rules", Some(RUST), Some((INK, 1.5)), 3)],
    },
    Ornament {
        id: "embellishments.rush-weave",
        name: "Rush Weave",
        place: (3, 2, 2),
        size: (48.0, 48.0),
        parts: &[
            part("Paper", Some(PAPER), None, 1),
            part("Corners", Some(MIST), None, 4),
            part("Edges", Some(TEAL), None, 4),
            part("Centre", Some(RUST), None, 1),
        ],
    },
    Ornament {
        id: "embellishments.cove-transit",
        name: "Cove Transit",
        place: (3, 2, 3),
        size: (48.0, 17.0),
        parts: &[part("Crescent", Some(TEAL), None, 1), part("Disk and ticks", Some(RUST), Some((INK, 1.5)), 3)],
    },
    Ornament {
        id: "embellishments.polder-ladder",
        name: "Polder Ladder",
        place: (3, 2, 4),
        size: (100.0, 12.5),
        parts: &[part("Rules", None, Some((INK, 2.0)), 4), part("Struts", None, Some((TEAL, 2.0)), 4)],
    },
    Ornament {
        id: "embellishments.flint-suture",
        name: "Flint Suture",
        place: (3, 3, 1),
        size: (48.0, 24.615384615),
        parts: &[part("Gutter and stitches", Some(PAPER), Some((INK, 1.5)), 6), part("Triangles", Some(TEAL), None, 2)],
    },
    Ornament {
        id: "embellishments.quill-comma",
        name: "Quill Comma",
        place: (3, 3, 2),
        size: (27.243243243, 48.0),
        parts: &[part("Wedge", Some(TEAL), None, 1), part("Dot", Some(INK), None, 3)],
    },
    Ornament {
        id: "embellishments.pebble-sill",
        name: "Pebble Sill",
        place: (3, 3, 3),
        size: (48.0, 21.714285714),
        parts: &[part("Plinth", Some(INK), None, 4), part("Pebbles", Some(MIST), None, 2), part("Centre", Some(TEAL), None, 1)],
    },
    Ornament {
        id: "embellishments.reed-shuttle",
        name: "Reed Shuttle",
        place: (3, 3, 4),
        size: (68.0, 28.0),
        parts: &[part("Reeds", Some(TEAL), None, 4), part("Shuttle", Some(RUST), None, 4)],
    },
    Ornament {
        id: "embellishments.rill-meander",
        name: "Rill Meander",
        place: (4, 1, 1),
        size: (100.0, 14.102564103),
        parts: &[part("Pulses", None, Some((TEAL, 4.0)), 1), part("Dashes", None, Some((INK, 1.5)), 2)],
    },
    Ornament {
        id: "embellishments.marsh-pod",
        name: "Marsh Pod",
        place: (4, 1, 2),
        size: (48.0, 43.219394147),
        parts: &[part("Pod and stalk", Some(PAPER), Some((INK, 1.5)), 2), part("Seeds", Some(RUST), None, 3)],
    },
    Ornament {
        id: "embellishments.ink-comb",
        name: "Ink Comb",
        place: (4, 1, 3),
        size: (94.315789474, 28.0),
        parts: &[part("Teeth", Some(TEAL), None, 4), part("Rail", Some(INK), None, 4)],
    },
    Ornament {
        id: "embellishments.dune-keystone",
        name: "Dune Keystone",
        place: (4, 1, 4),
        size: (48.0, 25.142857143),
        parts: &[part("Sides", Some(TEAL), None, 4), part("Gutters", Some(PAPER), None, 4), part("Keystone", Some(RUST), None, 4)],
    },
    Ornament {
        id: "embellishments.vellum-turn",
        name: "Vellum Turn",
        place: (4, 2, 1),
        size: (48.0, 48.0),
        parts: &[part("Outline", None, Some((INK, 1.5)), 4), part("Fold", Some(RUST), Some((TEAL, 1.5)), 8)],
    },
    Ornament {
        id: "embellishments.lichen-mosaic",
        name: "Lichen Mosaic",
        place: (4, 2, 2),
        size: (48.0, 48.0),
        parts: &[part("Tiles", Some(PAPER), None, 4), part("Teal quadrants", Some(TEAL), None, 2), part("Rust quadrants", Some(RUST), None, 2)],
    },
    Ornament {
        id: "embellishments.shoal-buoy",
        name: "Shoal Buoy",
        place: (4, 2, 3),
        size: (48.0, 37.5),
        parts: &[part("Float", Some(TEAL), None, 1), part("Stripes", Some(PAPER), None, 2), part("Mast and light", Some(RUST), Some((INK, 1.5)), 4)],
    },
    Ornament {
        id: "embellishments.cairn-aperture",
        name: "Cairn Aperture",
        place: (4, 2, 4),
        size: (48.0, 44.140880842),
        parts: &[part("Cairn Aperture", Some(TEAL), Some((INK, 3.0)), 5)],
    },
    Ornament {
        id: "embellishments.wren-tracks",
        name: "Wren Tracks",
        place: (4, 3, 1),
        size: (40.888888889, 48.0),
        parts: &[part("Wren Tracks", Some(TEAL), Some((INK, 2.0)), 8)],
    },
    Ornament {
        id: "embellishments.harbor-spool",
        name: "Harbor Spool",
        place: (4, 3, 2),
        size: (76.740740741, 28.0),
        parts: &[
            part("Endcaps", Some(RUST), None, 2),
            part("Windings", None, Some((TEAL, 2.0)), 1),
            part("Turned endcaps", Some(RUST), None, 2),
            part("Turned windings", None, Some((TEAL, 2.0)), 1),
        ],
    },
    Ornament {
        id: "embellishments.frost-panes",
        name: "Frost Panes",
        place: (4, 3, 3),
        size: (48.0, 38.709677419),
        parts: &[part("Frost Panes", Some(TEAL), Some((INK, 1.5)), 8)],
    },
];

/// What one shape or member of an ornament paints: its name (the master's own for a shape of one piece), the fill ink, the line ink and the line weight in units, and how many `Geometry`
/// sections it holds.
struct Part {
    name: &'static str,
    fill: Option<&'static str>,
    line: Option<(&'static str, f64)>,
    sections: usize,
}

/// One ornament: its id, name, board place (boards 1 to 4, row and column from 1), default size in units of the window, and its parts (one for a shape of one piece, more for a group).
struct Ornament {
    id: &'static str,
    name: &'static str,
    place: (u8, u8, u8),
    size: (f64, f64),
    parts: &'static [Part],
}

/// A point of a geometry row as shares of the shape's whole box (the group's for a member), and the ratio of an elliptical arc.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    part: usize,
    section: u32,
    kind: String,
    to: (f64, f64),
    via: Option<(f64, f64)>,
    ratio: Option<f64>,
    controls: Option<[(f64, f64); 2]>,
}

/// The cells that say what a part paints: `(fill, fill pattern, line, line pattern, weight in inches, cap)`.
type Paint = (Option<String>, f64, Option<String>, f64, f64, f64);

/// Each shape of a page: its master's name, its rows and what each part paints.
type Picture = Vec<(String, Vec<Row>, Vec<Paint>)>;

impl Ornament {
    /// The default size in inches.
    fn inches(&self) -> (f64, f64) {
        functional::expected(self.id).map_or((self.size.0 * UNIT, self.size.1 * UNIT), |v| (v.mm.0 / 25.4, v.mm.1 / 25.4))
    }

    /// Independent recipe pitch in inches on the measured box, before any resize of the instance.
    fn paper_unit(&self, part: &Part) -> f64 {
        if functional::expected(self.id).is_none() {
            return UNIT;
        }
        let depth_mm = match self.name {
            "Ledge Arcade" => Some((6.25, 21.0)),
            "Polder Ladder" => Some((6.0, 10.0)),
            "Vellum Turn" => Some((185.0 * 0.027, 17.0)),
            "Cairn Aperture" => Some((6.25, 9.7)),
            "Wren Tracks" => Some((6.25, 17.0)),
            "Frost Panes" => Some((185.0 * 0.054, 17.0)),
            _ => None,
        };
        if let Some((mm, units)) = depth_mm {
            return mm / 25.4 / units;
        }
        let (w, h) = self.inches();
        // New boards specify dimensions directly in glyph units. The first boards used the fitted 48/100-unit window.
        let (gw, gh) = match self.name {
            "Silt Chain" => (100.0, 100.0 * 66.6 / 387.0),
            "Nacre Clasp" => (100.0, 20.0),
            "Folio Wick" => (24.0, 44.0),
            "Shale Hourglass" => (32.0, 32.0),
            "Cove Transit" => (48.0, 17.0),
            "Flint Suture" => (39.0, 20.0),
            "Rill Meander" => (78.0, 11.0),
            "Marsh Pod" => (35.6709516, 32.1182691),
            "Shoal Buoy" => (32.0, 25.0),
            "Harbor Spool" if part.name == "Turned windings" => (27.0, 74.0),
            "Harbor Spool" => (74.0, 27.0),
            _ => ((self.size.0 * UNIT * 1e6).round() / 1e6 / UNIT, (self.size.1 * UNIT * 1e6).round() / 1e6 / UNIT),
        };
        let columns = match self.name {
            "Silt Chain" => 3.0,
            "Paper Burr" => 9.0,
            "Harbor Spool" => 2.0,
            _ => 1.0,
        };
        let inset = if matches!(self.name, "Drift Knot" | "Quill Comma" | "Flint Suture" | "Shoal Buoy") { 0.74 } else { 1.0 };
        (w * inset / columns / gw).min(h * inset / gh)
    }

    fn angle(&self) -> f64 {
        functional::expected(self.id).map_or(0., |v| v.degrees.to_radians())
    }
    fn is_group(&self) -> bool {
        self.parts.len() > 1
    }
}

const fn part(name: &'static str, fill: Option<&'static str>, line: Option<(&'static str, f64)>, sections: usize) -> Part {
    Part { name, fill, line, sections }
}

fn new_drawing() -> Session {
    diacraft_testkit::fixtures::landscape_session()
}

/// The source locks 29 functional masters against typing. Pebble Sill's editable text block is ten millimetres wide.
pub(crate) fn upright_odg_group(s: &mut Session, page: u32, id: u32, master: &str) {
    if matches!(master, "embellishments.paper-burr" | "embellishments.nacre-clasp") {
        run(s, "sheet.set_cell", json!({"page":page,"id":id,"cell":"Angle","formula":"0 deg"}));
    }
}

pub(crate) fn fitting_label(master: &diacraft_engine::stencil::MasterSpec) -> Option<&'static str> {
    match functional::expected(master.id).map(|s| s.key) {
        None | Some("Arc ornament" | "Graphic tile") => Some(master.name),
        Some(key) if key.ends_with(" frame") => Some(master.name),
        Some("Button ornament") => Some("A"),
        Some(_) => None,
    }
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page_of(s);
    let answer = run(s, "shape.drop", json!({ "master": master, "page": page, "x": x, "y": y }));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The shape `id` and its members: the sheet each part is read from, in order. A shape of one piece is its own part.
fn parts_of(doc: &Document, page: u32, id: u32) -> (ShapeRef, Vec<ShapeRef>) {
    let top = doc.find_shape(Owner::Page(page), id).unwrap();
    let members = doc.shape(&top).unwrap().children.len();
    let parts = if members == 0 { vec![top.clone()] } else { (0..members).map(|k| top.child(u32::try_from(k).unwrap())).collect() };
    (top, parts)
}

fn value_of(res: &Resolver<'_>, at: &ShapeRef, addr: &CellAddr) -> Option<diacraft_doc::Value> {
    res.resolve(&SheetRef::Shape(at.clone()), addr)?.value.cell.and_then(|c| c.value.clone())
}

fn number_of(res: &Resolver<'_>, at: &ShapeRef, name: &str) -> Option<f64> {
    value_of(res, at, &CellAddr::direct(name)).and_then(|v| v.number())
}

fn text_of(res: &Resolver<'_>, at: &ShapeRef, name: &str) -> Option<String> {
    value_of(res, at, &CellAddr::direct(name)).map(|v| v.text().to_ascii_lowercase())
}

/// Every geometry row of the shape `id` and its members, in shares of the box of the shape (`Width` by `Height`).
fn rows_of(doc: &Document, page: u32, id: u32) -> Vec<Row> {
    let res = Resolver::new(doc);
    let (top, parts) = parts_of(doc, page, id);
    let (width, height) = (number_of(&res, &top, "Width").unwrap(), number_of(&res, &top, "Height").unwrap());
    let mut rows = Vec::new();
    for (n, at) in parts.iter().enumerate() {
        // The member's lower left corner in the group's frame; the shape of one piece is its own frame.
        let origin = if *at == top {
            (0.0, 0.0)
        } else {
            let c = |name: &str| number_of(&res, at, name).unwrap();
            (c("PinX") - c("LocPinX"), c("PinY") - c("LocPinY"))
        };
        let sheet = SheetRef::Shape(at.clone());
        for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            for row in res.effective_rows(&sheet, &key).unwrap() {
                let cell = |name: &str| value_of(&res, at, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), name)).and_then(|v| v.number());
                let kind = row_kind(&row);
                let share = |x: f64, y: f64| ((origin.0 + x) / width, (origin.1 + y) / height);
                let point = |x, y| {
                    let (x, y) = (cell(x).unwrap(), cell(y).unwrap());
                    if kind == "RelCubBezTo" {
                        share(x * number_of(&res, at, "Width").unwrap(), y * number_of(&res, at, "Height").unwrap())
                    } else {
                        share(x, y)
                    }
                };
                let to = point("X", "Y");
                let controls = (kind == "RelCubBezTo").then(|| [point("A", "B"), point("C", "D")]);
                let arc = kind == "EllipticalArcTo";
                let via = arc.then(|| share(cell("A").unwrap(), cell("B").unwrap()));
                let ratio = arc.then(|| cell("D").unwrap());
                rows.push(Row { part: n, section: key.ix.unwrap_or(0), kind, to, via, ratio, controls });
            }
        }
    }
    rows
}

fn row_kind(row: &EffectiveRow<'_>) -> String {
    row.row_type.as_deref().unwrap_or("").to_owned()
}

/// What a part paints.
fn paint_of(doc: &Document, at: &ShapeRef) -> Paint {
    let res = Resolver::new(doc);
    (
        text_of(&res, at, "FillForegnd"),
        number_of(&res, at, "FillPattern").unwrap_or(-1.0),
        text_of(&res, at, "LineColor"),
        number_of(&res, at, "LinePattern").unwrap_or(-1.0),
        number_of(&res, at, "LineWeight").unwrap_or(-1.0),
        number_of(&res, at, "LineCap").unwrap_or(-1.0),
    )
}

/// Asserts that shape `id` paints the ornament's inks and weights, part by part.
#[track_caller]
fn assert_paints(doc: &Document, page: u32, id: u32, o: &Ornament, within: f64, what: &str) {
    let (_, parts) = parts_of(doc, page, id);
    assert_eq!(parts.len(), o.parts.len(), "{what}: parts");
    for (at, want) in parts.iter().zip(o.parts) {
        let (fill, fill_pattern, line, line_pattern, weight, cap) = paint_of(doc, at);
        let key = format!("{what} {}", want.name);
        match want.fill {
            Some(ink) => {
                assert_eq!(fill.as_deref(), Some(ink), "{key}: the fill");
                assert_eq!(fill_pattern, 1.0, "{key}: a solid fill");
            }
            None => assert_eq!(fill_pattern, 0.0, "{key}: no fill"),
        }
        match want.line {
            Some((ink, units)) => {
                assert_eq!(line.as_deref(), Some(ink), "{key}: the line");
                assert_eq!(line_pattern, 1.0, "{key}: a solid line");
                assert!((weight - units * o.paper_unit(want)).abs() <= within, "{key}: a weight of {units} units, and the cell holds {weight}");
                assert_eq!(cap, 1.0, "{key}: a flat cap and a mitred join");
            }
            None => assert_eq!(line_pattern, 0.0, "{key}: no line"),
        }
    }
}

// ---- 1. discovery ----------------------------------------------------------------------------------------------------------------------------

fn ids(list: &Value) -> Vec<&str> {
    list.as_array().unwrap().iter().filter_map(|e| e["id"].as_str()).collect()
}

#[test]
fn a_new_session_offers_embellishments_closed_under_general_and_keeps_decorative_shapes_open() {
    let mut s = new_drawing();
    let listed = run(&mut s, "stencil.list", json!({}));
    let found = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == STENCIL).unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(
        (found["name"].as_str(), found["category"].as_str(), found["masters_total"].as_u64()),
        (Some("Embellishments"), Some("General"), Some(41))
    );
    // It stands directly in General: the category and nothing under it, in a drawing's own listing.
    assert_eq!(found["category_path"], json!([{ "id": "general", "name": "General" }]), "{found}");
    assert!(!ids(&listed["stencils"]).contains(&STENCIL), "closed in a new session: {listed}");
    // Decorative Shapes is open by default, under General, with the masters that stand there (two of its stars and its cross are in Basic Shapes, where its
    // family's tests find them by their ids).
    let decorative = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == "decorative").expect("Decorative Shapes is open");
    assert_eq!((decorative["name"].as_str(), decorative["category"].as_str()), (Some("Decorative Shapes"), Some("General")));
    let held = ids(&decorative["masters"]);
    for id in ["decorative.star-8", "decorative.burst", "decorative.heart", "decorative.lightning-bolt", "decorative.ribbon"] {
        assert!(held.contains(&id), "{id}: {held:?}");
    }
}

#[test]
fn nacre_clasp_drops_from_the_closed_stencil() {
    let mut s = new_drawing();
    drop(&mut s, "embellishments.nacre-clasp", 2.0, 2.0);
}

#[test]
fn opening_it_lists_the_forty_one_ornaments_in_the_boards_order_with_their_sizes_and_connection_points() {
    let mut s = new_drawing();
    let opened = run(&mut s, "stencil.open", json!({ "id": STENCIL }));
    assert_eq!(opened["masters_total"], 41);
    let listed = run(&mut s, "stencil.list", json!({}));
    let stencil = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == STENCIL).expect("open");
    let masters = stencil["masters"].as_array().unwrap();
    assert_eq!(masters.len(), 41);
    // Boards 1 and 2 have nine cells. Boards 3 and 4 have four columns, with the last cell of board 4 blank.
    for (n, (m, o)) in masters.iter().zip(ORNAMENTS.iter()).enumerate() {
        let (board, row, column) = o.place;
        assert_eq!(
            usize::from(
                match board {
                    1 | 2 => (board - 1) * 9 + (row - 1) * 3,
                    _ => 18 + (board - 3) * 12 + (row - 1) * 4,
                } + column
                    - 1
            ),
            n,
            "{}: board {board}, row {row}, column {column}",
            o.name
        );
        assert_eq!((m["id"].as_str(), m["name"].as_str()), (Some(o.id), Some(o.name)));
        assert_eq!(m["connection_points"], if functional::expected(o.id).is_some() { 0 } else { 4 }, "{}", o.name);
        let (w, h) = o.inches();
        if functional::expected(o.id).is_some() {
            assert!(m.get("variants").is_none() && m["observed"].get("us").is_none(), "{}", o.name);
            assert!((m["observed"]["metric"]["width"].as_f64().unwrap() - w).abs() < 1e-9, "{}", o.name);
            assert!((m["observed"]["metric"]["height"].as_f64().unwrap() - h).abs() < 1e-9, "{}", o.name);
        }
        assert!((m["width"].as_f64().unwrap() - w).abs() < 1e-6, "{}: width {} and {w}", o.name, m["width"]);
        assert!((m["height"].as_f64().unwrap() - h).abs() < 1e-6, "{}: height {} and {h}", o.name, m["height"]);
    }
    let page = page_of(&s);
    crate::stencil::model::stencil_meta::make_metric(&mut s, page);
    for o in &ORNAMENTS[18..] {
        let id = drop(&mut s, o.id, 3.0, 4.0);
        let frame = shape_frame(s.document().unwrap(), page, id).unwrap();
        let (w, h) = o.inches();
        assert!(
            (frame.width - w).abs() < 1e-6 && (frame.height - h).abs() < 1e-6 && (frame.angle - o.angle()).abs() < 1e-8,
            "{} on a metric page: {frame:?}",
            o.name
        );
    }
    // No id and no name appears twice, among these and among every built-in master.
    let mut all_ids = std::collections::BTreeSet::new();
    for master in diacraft_engine::stencil::all_masters() {
        assert!(all_ids.insert(master.id), "{}: an id twice", master.id);
    }
    for o in &ORNAMENTS {
        assert_eq!(diacraft_engine::stencil::all_masters().filter(|m| m.name == o.name).count(), 1, "{}: a name twice", o.name);
        assert!(all_ids.contains(o.id), "{}", o.id);
    }
}

#[test]
fn each_is_found_by_name_and_by_words_while_closed_and_listing_and_search_build_no_geometry() {
    let mut s = new_drawing();
    work::reset();
    run(&mut s, "stencil.list", json!({}));
    for o in &ORNAMENTS {
        let found = run(&mut s, "stencil.search", json!({ "text": o.name }));
        let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == STENCIL).unwrap_or_else(|| panic!("{}: {found}", o.name));
        assert!(ids(&group["masters"]).contains(&o.id), "{}: {group}", o.name);
    }
    for (words, count) in [("embellishment", 41), ("ornament", 41), ("divider", 13)] {
        let found = run(&mut s, "stencil.search", json!({ "text": words }));
        let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == STENCIL).unwrap_or_else(|| panic!("{words}: {found}"));
        assert_eq!(group["masters"].as_array().unwrap().len(), count, "{words}: {group}");
    }
    run(&mut s, "stencil.open", json!({ "id": STENCIL }));
    run(&mut s, "stencil.list", json!({}));
    let c = work::counts();
    assert_eq!((c.geometry, c.masters), (0, 0), "a listing and a search make no master: {c:?}");
}

// ---- 2. drop: identity, geometry, paint ------------------------------------------------------------------------------------------------------
#[test]
#[expect(clippy::cast_precision_loss, reason = "the ornament list holds 41 entries, exact in f64")]
fn every_ornament_drops_by_id_and_name_with_an_identity_of_its_own_and_editable_geometry_in_its_inks() {
    let mut s = new_drawing();
    let mut guids = std::collections::BTreeSet::new();
    for (n, o) in ORNAMENTS.iter().enumerate() {
        let (x, y) = (1.5 + 2.5 * (n % 4) as f64, 1.0 + 1.6 * (n / 4) as f64);
        let id = drop(&mut s, o.id, x, y);
        let by_name = drop(&mut s, o.name, x, y);
        let (doc, page) = (s.document().unwrap(), page_of(&s));
        let by_name = doc.find_shape(Owner::Page(page), by_name).unwrap();
        assert_eq!(doc.masters.len(), n + 1, "{} reuses the same master by name", o.name);
        let frame = shape_frame(doc, page, id).unwrap();
        assert!((frame.angle - o.angle()).abs() < 1e-8, "{}: orientation on drop", o.name);
        let (w, h) = o.inches();
        assert!((frame.width - w).abs() < 1e-6 && (frame.height - h).abs() < 1e-6, "{}: {frame:?}", o.name);
        let (top, parts) = parts_of(doc, page, id);
        let shape = doc.shape(&top).unwrap();
        assert_eq!(shape.master, doc.shape(&by_name).unwrap().master, "{}", o.name);
        let master = doc.master(shape.master.unwrap_or_else(|| panic!("{}: linked to its master", o.name))).unwrap();
        assert_eq!(master.name.as_deref(), Some(o.name));
        // Its `BaseID` (the `UniqueID` is a GUID of its own).
        let guid = master.raw.get("BaseID").map(std::sync::Arc::<str>::from).unwrap();
        let ordinal = format!("{{D1AC0028-0000-4000-8000-{:012X}}}", n + 1);
        assert_eq!(guid.as_ref(), ordinal, "{}: series 40, ordinal {}", o.name, n + 1);
        assert!(guids.insert(guid.to_string()), "{}", o.name);
        assert_eq!(shape.children.len(), if o.is_group() { o.parts.len() } else { 0 }, "{}", o.name);
        let names: Vec<String> = parts
            .iter()
            .filter(|at| **at != top)
            .map(|at| {
                let member = doc.shape(at).unwrap();
                let shape_of_master = master.shapes.get(0).unwrap();
                let source = shape_of_master.children.iter().find(|c| Some(c.id) == member.master_shape).unwrap();
                source.name.as_deref().unwrap().to_owned()
            })
            .collect();
        if o.is_group() {
            assert_eq!(names, o.parts.iter().map(|p| p.name.to_owned()).collect::<Vec<_>>(), "{}", o.name);
        }
        assert_paints(doc, page, id, o, 1e-9, o.name);
        // Each part draws as many sections as its recipe has marks, at most the eight the window reads of a shape, and every section shows: filled, stroked or both.
        assert!(o.parts.iter().all(|p| p.sections <= 8), "{}: the window reads eight sections of a shape", o.name);
        let rows = rows_of(doc, page, id);
        for (k, want) in o.parts.iter().enumerate() {
            let sections: std::collections::BTreeSet<u32> = rows.iter().filter(|r| r.part == k).map(|r| r.section).collect();
            assert_eq!(sections.len(), want.sections, "{} {}: sections", o.name, want.name);
        }
        // The selection outline is the ornament's own: the geometry lies in the box and reaches all four of its sides.
        let mut points: Vec<_> = rows.iter().flat_map(|r| [Some(r.to), r.via]).flatten().collect();
        for pair in rows.windows(2) {
            if let Some([c1, c2]) = pair[1].controls {
                use kurbo::{CubicBez, ParamCurveExtrema};
                let bounds = CubicBez::new(pair[0].to, c1, c2, pair[1].to).bounding_box();
                points.extend([(bounds.x0, bounds.y0), (bounds.x1, bounds.y1)]);
            }
        }
        for axis in [0, 1] {
            let (low, high) = points.iter().map(|&(x, y)| if axis == 0 { x } else { y }).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
            if functional::expected(o.id).is_some() {
                assert!(low >= -1e-3 && high <= 1.0 + 1e-3 && high > low, "{} axis {axis}: fitted ink {low} to {high}", o.name);
                continue;
            }
            assert!(low.abs() < 1e-3 && (high - 1.0).abs() < 1e-3, "{} axis {axis}: geometry spans {low} to {high} of the box", o.name);
        }
        // The geometry is formulas of the box, so a person's resize carries it and the cells are editable.
        let formulas = parts.iter().all(|at| {
            let sheet = SheetRef::Shape(at.clone());
            let res = Resolver::new(doc);
            res.effective_sections(&sheet, "Geometry").unwrap_or_default().iter().all(|key| {
                res.effective_rows(&sheet, key).unwrap().iter().any(|row| {
                    ["X", "Y"].iter().any(|name| {
                        let addr = CellAddr::in_row("Geometry", key.ix, row.key.clone(), name);
                        res.resolve(&sheet, &addr)
                            .and_then(|found| found.formula.cell)
                            .is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
                    })
                })
            })
        });
        assert!(formulas, "{}: every section is written as formulas of the box", o.name);
    }
    assert_eq!(guids.len(), 41);
    // Nothing was skipped by the renderer.
    let (doc, page) = (s.document().unwrap(), page_of(&s));
    let view = View::fit_page(doc, page, 60.0).unwrap();
    let frame = Renderer::new().render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "{:?}", frame.skipped);
}

#[test]
fn open_marks_are_open_and_arcs_are_arcs() {
    let mut s = new_drawing();
    let page = page_of(&s);
    let rows_for = |s: &mut Session, id: &str| {
        let shape = drop(s, id, 4.0, 4.0);
        rows_of(s.document().unwrap(), page, shape)
    };
    // The chevrons are three open paths of three points each.
    let tern = rows_for(&mut s, "embellishments.tern-flights");
    for section in 0..3 {
        let marks: Vec<&Row> = tern.iter().filter(|r| r.section == section).collect();
        assert_eq!(marks.iter().map(|r| r.kind.as_str()).collect::<Vec<_>>(), ["MoveTo", "LineTo", "LineTo"]);
        assert_ne!(marks[0].to, marks[2].to, "a chevron is open");
    }
    // The spiral is one open path of twelve corners that turns inward: two and a half turns of straight sides.
    let knot: Vec<_> = rows_for(&mut s, "embellishments.drift-knot").into_iter().filter(|row| row.section == 0).collect();
    assert_eq!(knot.len(), 12);
    assert!(knot.iter().skip(1).all(|r| r.kind == "LineTo"));
    assert_ne!(knot[0].to, knot[11].to);
    let comma = rows_for(&mut s, "embellishments.quill-comma");
    let wedge: Vec<_> = comma.iter().filter(|r| r.part == 0).collect();
    assert_eq!(wedge.iter().map(|r| r.kind.as_str()).collect::<Vec<_>>(), ["MoveTo", "RelCubBezTo", "RelCubBezTo"]);
    assert!((wedge[0].to.0 - wedge[2].to.0).abs() < 1e-6 && (wedge[0].to.1 - wedge[2].to.1).abs() < 1e-6);
    assert!(wedge[1].controls.unwrap()[0].0 > wedge[0].to.0 && wedge[2].controls.unwrap()[0].0 < wedge[0].to.0);
    // Quarter circles, rings, the dome and the wave crests are elliptical arcs of three points: each arc's through point is off the chord.
    for (id, arcs) in [
        ("embellishments.tide-spandrel", 5),
        ("embellishments.folio-seal", 4),
        ("embellishments.shell-fan", 1),
        ("embellishments.copper-wake", 4),
        ("embellishments.paper-burr", 18),
        ("embellishments.reed-rosette", 2),
    ] {
        let rows = rows_for(&mut s, id);
        let found: Vec<&Row> = rows.iter().filter(|r| r.kind == "EllipticalArcTo").collect();
        assert_eq!(found.len(), arcs, "{id}");
        for r in found {
            let from = rows
                .iter()
                .position(|other| std::ptr::eq(other, r))
                .and_then(|at| at.checked_sub(1))
                .and_then(|at| rows.get(at))
                .unwrap_or_else(|| panic!("{id}: an arc has a start"));
            let via = r.via.unwrap();
            let (a, b) = (from.to, r.to);
            let area = (b.0 - a.0) * (via.1 - a.1) - (b.1 - a.1) * (via.0 - a.0);
            assert!(area.abs() > 1e-4, "{id}: the through point is off the chord");
            assert!(r.ratio.is_some_and(|d| d > 0.0), "{id}: a positive ratio");
        }
    }
}

// ---- 3. resize at two aspects, undo, redo ----------------------------------------------------------------------------------------------------

#[test]
fn a_resize_at_two_aspects_carries_every_point_and_arc_and_keeps_the_weights() {
    for o in &ORNAMENTS {
        let mut s = new_drawing();
        let page = page_of(&s);
        let id = drop(&mut s, o.id, 5.0, 4.0);
        let before = rows_of(s.document().unwrap(), page, id);
        let points = diacraft_engine::draw::connection_points(s.document().unwrap(), page, id);
        // The shape's own size (the table's, to the millionth a master holds it to), which a ratio of an arc's axes is compared from.
        let own = shape_frame(s.document().unwrap(), page, id).unwrap();
        let (w, h) = (own.width, own.height);
        // A master that holds `LockAspect` is sized in proportion by a resize of one shape: one factor, the changing axis's, else the
        // geometric mean of the two; its stretch is then the same on both axes.
        let aspect = {
            let doc = s.document().unwrap();
            let at = doc.find_shape(Owner::Page(page), id).unwrap();
            number_of(&Resolver::new(doc), &at, "LockAspect").is_some_and(|v| v != 0.0)
        };
        for (sx, sy) in [(2.5, 0.75), (0.8, 3.0)] {
            let frame = shape_frame(s.document().unwrap(), page, id).unwrap();
            let sy = if functional::expected(o.id).is_some_and(|slot| slot.height) { 1.0 } else { sy };
            let size = (w * sx, h * sy);
            run(
                &mut s,
                "shape.resize",
                json!({ "id": id, "x": frame.pin_x - size.0 / 2.0, "y": frame.pin_y - size.1 / 2.0, "width": size.0, "height": size.1 }),
            );
            let (size, sx, sy) = stretched_size(size, &frame, (w, h), aspect, (sx, sy));
            let doc = s.document().unwrap();
            let after = shape_frame(doc, page, id).unwrap();
            assert!((after.width - size.0).abs() < 1e-6 && (after.height - size.1).abs() < 1e-6, "{}: {after:?}", o.name);
            let rows = rows_of(doc, page, id);
            assert_eq!(rows.len(), before.len(), "{}", o.name);
            if o.id == "embellishments.silt-chain" {
                let (_, members) = parts_of(doc, page, id);
                let res = Resolver::new(doc);
                let terminal = (after.height / 4.0).min(after.width / 5.0);
                for index in [0, 2] {
                    assert!(
                        (number_of(&res, &members[index], "Width").unwrap() - terminal).abs() < 1e-6,
                        "terminal width follows the locked band height"
                    );
                }
                assert!(
                    (number_of(&res, &members[1], "Width").unwrap() - (after.width - 2.0 * terminal)).abs() < 1e-6,
                    "chain fills remaining width"
                );
                assert_paints(doc, page, id, o, 1e-9, "resized strip");
                continue;
            }
            // A page frame keeps its band thickness uniform on all four sides when just one side grows.
            // The frame-specific test checks the opening, perimeter and thickness control independently.
            if functional::expected(o.id).is_some_and(functional::is_frame) {
                assert_paints(doc, page, id, o, 1e-9, "resized frame");
                continue;
            }
            for (a, b) in before.iter().zip(&rows) {
                let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-6 && (p.1 - q.1).abs() < 1e-6;
                assert!(near(a.to, b.to), "{}: a point moved off its share, {a:?} to {b:?}", o.name);
                assert!(a.via.zip(b.via).is_none_or(|(p, q)| near(p, q)), "{}: a through point, {a:?} to {b:?}", o.name);
                assert!(
                    a.controls.zip(b.controls).is_none_or(|(p, q)| near(p[0], q[0]) && near(p[1], q[1])),
                    "{}: both cubic handles keep their shares",
                    o.name
                );
                // An arc keeps its shape under the stretch: the ratio of its axes is the ratio at the default size times the stretch of one axis over the other.
                if let (Some(d0), Some(d)) = (a.ratio, b.ratio) {
                    assert!((d - d0 * sx / sy).abs() < 1e-6, "{}: ratio {d} for {d0} at {sx} by {sy}", o.name);
                }
            }
            // The connection points stay on the same shares, and the strokes keep their weight on paper.
            let moved = diacraft_engine::draw::connection_points(doc, page, id);
            let share = |p: &diacraft_engine::draw::ConnectionPoint, f: diacraft_engine::draw::Frame| {
                ((p.x - (f.pin_x - f.width / 2.0)) / f.width, (p.y - (f.pin_y - f.height / 2.0)) / f.height)
            };
            for (p, q) in points.iter().zip(&moved) {
                let first = ((p.x - (5.0 - w / 2.0)) / w, (p.y - (4.0 - h / 2.0)) / h);
                let now = share(q, after);
                assert!((first.0 - now.0).abs() < 1e-6 && (first.1 - now.1).abs() < 1e-6, "{}: point {first:?} and {now:?}", o.name);
            }
            assert_paints(doc, page, id, o, 1e-9, &format!("{} resized", o.name));
        }
    }
}

#[test]
fn a_drop_and_a_resize_undo_and_redo() {
    for o in &ORNAMENTS {
        let mut s = new_drawing();
        let page = page_of(&s);
        let blank = s.document().unwrap().clone();
        let id = drop(&mut s, o.id, 5.0, 4.0);
        let dropped = s.document().unwrap().clone();
        let (w, h) = o.inches();
        run(&mut s, "shape.resize", json!({ "id": id, "x": 2.0, "y": 2.0, "width": w * 2.0, "height": h * 1.5 }));
        let resized = s.document().unwrap().clone();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(s.document().unwrap().page(page).unwrap().shapes, dropped.page(page).unwrap().shapes, "{}: the resize is undone", o.name);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(s.document().unwrap().page(page).unwrap().shapes.len(), blank.page(page).unwrap().shapes.len(), "{}: the drop is undone", o.name);
        run(&mut s, "edit.redo", json!({}));
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(s.document().unwrap().page(page).unwrap().shapes, resized.page(page).unwrap().shapes, "{}: both come back", o.name);
    }
}

// ---- 4. page scales --------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drop_keeps_its_size_within_the_range_of_scales_and_follows_a_scale_beyond_it_with_the_same_weights() {
    // (paper, drawing) in inches: the ratio is `drawing / paper`; 8 is the range's edge.
    for (paper, drawing, factor) in [(1.0, 1.0, 1.0), (1.0, 4.0, 1.0), (1.0, 8.0, 1.0), (1.0, 100.0, 100.0)] {
        for o in &ORNAMENTS {
            let mut s = new_drawing();
            let page = page_of(&s);
            run(&mut s, "page.scale", json!({ "page": page, "paper": paper, "paper_unit": "in", "drawing": drawing, "drawing_unit": "in" }));
            let id = drop(&mut s, o.id, 5.0, 4.0);
            let doc = s.document().unwrap();
            let (w, h) = o.inches();
            let what = format!("{} at 1:{drawing}", o.name);
            let (top, _) = parts_of(doc, page, id);
            let res = Resolver::new(doc);
            let held = number_of(&res, &top, "Width").unwrap();
            assert!((held - w * factor).abs() < 1e-6 * factor, "{what}: the cell holds {held}, wanted {}", w * factor);
            let tall = number_of(&res, &top, "Height").unwrap();
            assert!((tall - h * factor).abs() < 1e-6 * factor, "{what}: height {tall}");
            // The shares and the weights do not depend on the scale: a line weight is a length on paper.
            assert_paints(doc, page, id, o, 1e-9, &what);
            let rows = rows_of(doc, page, id);
            assert!(rows.iter().all(|r| r.to.0.is_finite() && (-1e-6..=1.0 + 1e-6).contains(&r.to.0)), "{what}");
        }
    }
}

// ---- 5. representative compositions render in their inks -------------------------------------------------------------------------------------

/// The page's width and height in inches.
fn page_size(doc: &Document, page: u32) -> (f64, f64) {
    let cell = |name: &str| doc.page(page).unwrap().sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
    (cell("PageWidth"), cell("PageHeight"))
}
#[expect(clippy::cast_possible_truncation, reason = "each channel is the low byte of a 24-bit colour")]
fn rgb(hex: &str) -> [u8; 3] {
    let n = u32::from_str_radix(&hex[1..], 16).unwrap();
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}
/// The colour of the render at (`x`, `y`) inches of the page, 96 pixels to the inch, on a white sheet.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel is inside the rendered page, non-negative and fits usize")]
fn pixel(frame: &diacraft_render::Rendered, page_height: f64, x: f64, y: f64) -> [u8; 3] {
    let col = (x * 96.0).floor() as usize;
    let row = ((page_height - y) * 96.0).floor() as usize;
    let at = (row * frame.width as usize + col) * 4;
    [frame.rgba_premul[at], frame.rgba_premul[at + 1], frame.rgba_premul[at + 2]]
}

/// Whether the pixel is the ink `hex`, give or take the rounding of a render.
fn is_ink(got: [u8; 3], hex: &str) -> bool {
    got.iter().zip(rgb(hex)).all(|(g, w)| (i32::from(*g) - i32::from(w)).abs() <= 3)
}
#[test]
#[expect(clippy::cast_precision_loss, reason = "a board slot is a small index, exact in f64")]
fn compositions_at_two_aspects_show_their_inks_where_the_boards_put_them() {
    // (ornament, a point as shares of its box, the ink there).
    let probes: [(&str, (f64, f64), &str); 12] = [
        ("embellishments.paper-burr", (0.5, 0.5), PAPER),
        ("embellishments.paper-burr", (0.5, 0.82), TEAL),
        ("embellishments.pebble-stop", (0.5, 0.5), RUST),
        ("embellishments.folio-seal", (0.5, 0.5), INK),
        ("embellishments.reed-rosette", (0.5, 0.5), PAPER),
        ("embellishments.reed-rosette", (0.5, 0.82), TEAL),
        ("embellishments.firth-hook", (0.4947, 0.1826), RUST),
        ("embellishments.firth-hook", (0.2, 0.123), TEAL),
        ("embellishments.cairn-divider", (0.5, 0.234), INK),
        ("embellishments.ink-weir", (0.7, 0.2), TEAL),
        ("embellishments.shell-fan", (0.5, 0.2), TEAL),
        ("embellishments.reef-compass", (0.5, 0.5), RUST),
    ];
    for (sx, sy) in [(3.0, 3.0), (4.0, 1.5)] {
        let mut s = new_drawing();
        let page = page_of(&s);
        let (page_width, page_height) = page_size(s.document().unwrap(), page);
        let (cell_w, cell_h) = (page_width / 3.0, page_height / 3.0);
        let mut placed: Vec<&str> = Vec::new();
        for (id, ..) in probes {
            if placed.contains(&id) {
                continue;
            }
            let slot = placed.len();
            placed.push(id);
            let o = ORNAMENTS.iter().find(|o| o.id == id).unwrap();
            let (w, h) = (o.inches().0 * sx, o.inches().1 * sy);
            // The stretch keeps its ratio: both sides shrink together when a side would not fit its place.
            let (sin, cos) = o.angle().sin_cos();
            let fit = (cell_w * 0.9 / (w * cos.abs() + h * sin.abs())).min(cell_h * 0.9 / (w * sin.abs() + h * cos.abs())).min(1.0);
            let shape = drop(&mut s, o.id, 3.0, 3.0);
            let x = cell_w * ((slot % 3) as f64 + 0.5) - (w * cos - h * sin) * fit / 2.0;
            let y = cell_h * ((slot / 3) as f64 + 0.5) - (w * sin + h * cos) * fit / 2.0;
            run(&mut s, "shape.resize", json!({ "id": shape, "x": x, "y": y, "width": w * fit, "height": h * fit }));
        }
        assert_eq!(placed.len(), 9);
        let doc = s.document().unwrap();
        let view = View::fit_page(doc, page, 96.0).unwrap();
        let mut renderer = Renderer::new();
        renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
        let frame = renderer.render(doc, page, &view);
        assert!(frame.skipped.is_empty(), "{:?}", frame.skipped);
        for (id, (fx, fy), ink) in probes {
            let name = ORNAMENTS.iter().find(|o| o.id == id).unwrap().name;
            let top = doc
                .pages
                .get(0)
                .unwrap()
                .shapes
                .iter()
                .find(|s| s.master.and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref()) == Some(name))
                .unwrap();
            let f = shape_frame(doc, page, top.id).unwrap();
            let o = ORNAMENTS.iter().find(|o| o.id == id).unwrap();
            let (w, h) = o.inches();
            let columns = if id == "embellishments.paper-burr" { 9.0 } else { 1.0 };
            let scale = (w / columns / o.size.0).min(h / o.size.1);
            let (dx, dy) = ((fx - 0.5) * o.size.0 * scale / w * f.width, (fy - 0.5) * o.size.1 * scale / h * f.height);
            let (sin, cos) = f.angle.sin_cos();
            let (x, y) = (f.pin_x + dx * cos - dy * sin, f.pin_y + dx * sin + dy * cos);
            let got = pixel(&frame, page_height, x, y);
            assert!(is_ink(got, ink), "{id} at {sx} by {sy}: ({fx}, {fy}) is {got:?}, and the ink is {ink}");
        }
    }
}

#[test]
fn the_buoy_light_has_a_solid_rust_face() {
    let mut s = new_drawing();
    let page = page_of(&s);

    let buoy = drop(&mut s, "embellishments.shoal-buoy", 7., 3.);
    let doc = s.document().unwrap();
    let rows = rows_of(doc, page, buoy);
    let mast: Vec<_> = rows.iter().filter(|r| r.part == 2 && r.section == 0).collect();
    let disk: Vec<_> = rows.iter().filter(|r| r.part == 2 && r.section == 1).collect();
    let bottom = disk.iter().filter_map(|r| r.via).map(|(_, y)| y).fold(f64::INFINITY, f64::min);
    assert!((mast.last().unwrap().to.1 - bottom).abs() < 1e-6, "the mast stops at the bottom of the disk");
}

// ---- 6. the three formats, and a drawing that holds a legacy decorative shape ----------------------------------------------------------------

/// The shares and paints of every shape of the page, in order, for a comparison of a drawing with its read-back.
fn picture(doc: &Document) -> Picture {
    let page = doc.pages.get(0).unwrap();
    page.shapes
        .iter()
        .map(|shape| {
            let (_, parts) = parts_of(doc, page.id, shape.id);
            let name = shape.master.and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref().map(str::to_owned)).unwrap_or_default();
            (name, rows_of(doc, page.id, shape.id), parts.iter().map(|at| paint_of(doc, at)).collect())
        })
        .collect()
}
#[test]
#[expect(clippy::cast_precision_loss, reason = "the ornament list holds 41 entries, exact in f64")]
fn every_ornament_keeps_its_sizes_inks_and_weights_through_the_three_formats_and_a_second_save_changes_nothing() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = new_drawing();
        let page = page_of(&s);
        for (n, o) in ORNAMENTS.iter().enumerate() {
            let id = drop(&mut s, o.id, 1.0 + 2.5 * (n % 4) as f64, 0.8 + 1.7 * (n / 4) as f64);
            let (w, h) = o.inches();
            run(
                &mut s,
                "shape.resize",
                json!({ "id": id, "x": 0.3 + 2.5 * (n % 4) as f64, "y": 0.3 + 1.7 * (n / 4) as f64, "width": w * 1.3, "height": h * 0.9 }),
            );
        }
        assert_eq!(s.document().unwrap().page(page).unwrap().shapes.len(), 41);
        let dir = Dir::new();
        let path = dir.path(&format!("ornaments.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        let (made, read) = (picture(s.document().unwrap()), picture(again.document().unwrap()));
        assert_eq!(made.len(), read.len(), "{ext}");
        for (a, b) in made.iter().zip(&read) {
            assert_eq!(a.0, b.0, "{ext}: the master's name");
            assert_eq!(a.1.len(), b.1.len(), "{ext} {}: rows", a.0);
            for (p, q) in a.1.iter().zip(&b.1) {
                // An `.odg` holds lengths in hundredths of a millimetre.
                let near = |u: (f64, f64), v: (f64, f64)| (u.0 - v.0).abs() < 2e-3 && (u.1 - v.1).abs() < 2e-3;
                assert!(
                    p.kind == q.kind
                        && near(p.to, q.to)
                        && p.controls.zip(q.controls).is_none_or(|(a, b)| near(a[0], b[0]) && near(a[1], b[1]))
                        && p.via.zip(q.via).is_none_or(|(u, v)| near(u, v)),
                    "{ext} {}: {p:?} and {q:?}",
                    a.0
                );
            }
            for (p, q) in a.2.iter().zip(&b.2) {
                // A pattern of 0 shows no colour, and a format need not keep the colour of a fill or a line it does not draw.
                let shown =
                    |paint: &Paint| (paint.0.clone().filter(|_| paint.1 != 0.0), paint.1, paint.2.clone().filter(|_| paint.3 != 0.0), paint.3);
                assert_eq!(shown(p), shown(q), "{ext} {}: inks and patterns", a.0);
                assert!((p.4 - q.4).abs() < 1e-3, "{ext} {}: the weight, {} and {}", a.0, p.4, q.4);
                assert_eq!(p.5, q.5, "{ext} {}: the cap", a.0);
            }
        }
        // Saved in place as no edit, the file is the same bytes.
        let before = dir.read(&format!("ornaments.{ext}"));
        run(&mut again, "file.save", json!({}));
        assert_eq!(dir.read(&format!("ornaments.{ext}")), before, "{ext}: a second save is no edit");
    }
}

#[test]
fn a_drawing_with_a_decorative_star_keeps_it_and_takes_an_ornament_in_every_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = new_drawing();
        drop(&mut s, "decorative.star-5", 2.0, 2.0);
        let dir = Dir::new();
        let path = dir.path(&format!("legacy.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let legacy = picture(s.document().unwrap());
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        let masters_before = again.document().unwrap().masters.len();
        run(&mut again, "stencil.open", json!({ "id": STENCIL }));
        drop(&mut again, "embellishments.tide-spandrel", 6.0, 4.0);
        run(&mut again, "file.save", json!({}));
        let mut third = Session::isolated();
        run(&mut third, "file.open", json!({ "path": path }));
        let doc = third.document().unwrap();
        assert_eq!(doc.masters.len(), masters_before + 1, "{ext}: one master more");
        let star = &doc.pages.get(0).unwrap().shapes.get(0).unwrap();
        let master = doc.master(star.master.unwrap()).unwrap();
        // The star keeps its series, with the ordinal it writes as a Basic Shapes master that holds no `ObjType` (item 1) and an identity for each units: the US
        // page's. Its `BaseID` (the `UniqueID` is a GUID of its own).
        assert_eq!(master.raw.get("BaseID"), Some("{D1AC0004-0001-4000-8000-000000000020}"), "{ext}: the star is the same master");
        let now = picture(doc);
        assert_eq!(now.len(), 2, "{ext}");
        assert_eq!(now[0].0, legacy[0].0, "{ext}");
        assert_eq!(now[0].1.len(), legacy[0].1.len(), "{ext}");
        for (a, b) in legacy[0].1.iter().zip(&now[0].1) {
            assert!((a.to.0 - b.to.0).abs() < 2e-3 && (a.to.1 - b.to.1).abs() < 2e-3, "{ext}: the star's outline, {a:?} and {b:?}");
        }
        // The legacy stencil is open as the drawing had it.
        let listed = run(&mut third, "stencil.list", json!({}));
        assert!(ids(&listed["stencils"]).contains(&"decorative"), "{ext}: {listed}");
    }
}

#[test]
fn text_typed_on_a_grouped_ornament_is_saved_in_its_face_in_an_odg() {
    // The splice of an `.odg` that was opened: a text on the group is written in its face and reads back.
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({ "master": "embellishments.salt-stitch", "page": 0, "x": 4.0, "y": 2.0 }))["id"].as_u64().unwrap(),
    )
    .unwrap();
    run(&mut s, "shape.set_text", json!({ "page": 0, "id": id, "text": "typed" }));
    run(&mut s, "file.save", json!({}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("a.odg") }));
    let page = back.document().unwrap().pages.get(0).unwrap().id;
    assert_eq!(diacraft_engine::draw::text_view(back.document().unwrap(), page, id).unwrap().chars, "typed", "a save into the file");
    // The writer that makes an `.odg` of a new drawing writes it too.
    let mut fresh = new_drawing();
    let id = drop(&mut fresh, "embellishments.salt-stitch", 4.0, 4.0);
    let page = page_of(&fresh);
    run(&mut fresh, "shape.set_text", json!({ "page": page, "id": id, "text": "typed" }));
    let path = dir.path("fresh.odg");
    run(&mut fresh, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let page = back.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    assert_eq!(diacraft_engine::draw::text_view(back.document().unwrap(), page, id).unwrap().chars, "typed", "the model writer");
}
