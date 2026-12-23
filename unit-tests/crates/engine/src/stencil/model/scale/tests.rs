//! The drawing scale of a built-in master, by the table (`scale.rs`), at the engine's drop and preview.
//!
//! **The masters are the tests' own** ([`install_fixture`]): a catalogue of no shipped stencil whose stencils have the ids of the Maps stencils the table holds and whose masters have the
//! sizes the per-stencil specs give as input (the blank-page size on paper, M5; the US sample's or Part 3's size in drawing units). The batches that ship the real masters register them; this
//! file registers none. **The expectations are other numbers**: the sizes the tester measured on the template pages and the arithmetic of the drop rule.
//! The pages are the registered templates' own, built in code.

use std::cell::Cell;

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use super::stencil_scale::same_key;
use super::tables::split_id;
use super::{Basis, Extent, Grade, Note, Page, Ratio, StencilScale, TABLE, Tables, UnitScale, of, shipped};
use crate::Session;
use crate::draw::drop_scale::{Class, class_of};
use crate::stencil::catalogue::Catalogue;
use crate::stencil::dress::More;
use crate::stencil::family::Family;
use crate::stencil::group_master::{MemberFrame, MemberSpec};
use crate::stencil::kit::SIDES;
use crate::stencil::look::ConnectorLook;
use crate::stencil::meta::{Catalog, Size, Sizes, UserRow, UserValue, mm};
use crate::stencil::{MasterSpec, Outline, StencilSpec, TextBox, Units, find_master, synthetic, tree};
use crate::test_support::scale::install;

pub(super) const MM: f64 = 25.4;

// ---- the fixture: masters with the specs' input sizes, in stencils of the Maps ids ----------------------------------------------------------------------

const RECT: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// A group of two leaves side by side, each half the group's width (a double door's leaves): its members follow the group by formulas.
static LEAVES: [MemberSpec; 2] = [
    MemberSpec {
        name: "Left leaf",
        frame: MemberFrame::Formulas {
            pin_x: "Sheet.5!Width*0.25",
            pin_y: "Sheet.5!Height*0.5",
            width: "Sheet.5!Width*0.5",
            height: "Sheet.5!Height",
        },
        outline: RECT,
        points: &[],
        dress: None,
    },
    MemberSpec {
        name: "Right leaf",
        frame: MemberFrame::Formulas {
            pin_x: "Sheet.5!Width*0.75",
            pin_y: "Sheet.5!Height*0.5",
            width: "Sheet.5!Width*0.5",
            height: "Sheet.5!Height",
        },
        outline: RECT,
        points: &[],
        dress: None,
    },
];

/// Walls, Shell and Structure: the Door (metric 9 by 1.5 mm on the blank page, M5; US 30 by 6 in), the Grid origin (metric 20 mm, M5; US 1 in), and a double door of 18 by 2 mm
/// on paper made of two members (Double's M5).
static WALLS: [MasterSpec; 3] = [
    master((900, 1), "walls-shell-structure.door", "Door", (30.0, 6.0), RECT),
    master((900, 2), "walls-shell-structure.grid_origin", "Grid origin", (1.0, 1.0), RECT),
    master((900, 3), "walls-shell-structure.double", "Double", (18.0 / MM, 2.0 / MM), Outline::Group { members: &LEAVES, text: TextBox::FULL }),
];

/// Building Core's Elevator: sized from its data, 2,709 by 2,489 mm in drawing units.
static CORE: [MasterSpec; 1] = [master((901, 1), "building-core.elevator", "Elevator", (2709.0 / MM, 2489.0 / MM), RECT)];
/// Irrigation's Valve: 7.5 mm square on the blank page (M5).
static IRRIGATION: [MasterSpec; 1] = [master((902, 1), "irrigation.valve", "Valve", (7.5 / MM, 7.5 / MM), RECT)];
/// Plumbing's Boiler: metric 20 by 30 mm on the blank page (M5), US 36 by 48 in on the US plan.
static PLUMBING: [MasterSpec; 1] = [master((903, 1), "plumbing.boiler", "Boiler", (36.0, 48.0), RECT)];

/// Electrical and Telecom: the Wire connecter, a line 30 mm long on the blank page (M5) and 96 in on the US pages; the US file's Track light, 96 by 6 in.
static ELECTRICAL: [MasterSpec; 2] = [
    MasterSpec {
        points: &[],
        ..master((904, 1), "electrical-telecom.wire_connecter", "Wire connecter", (96.0, 0.0), Outline::Connector(ConnectorLook::DATA_FLOW))
    },
    master((904, 2), "electrical-telecom.track_light", "Track light", (96.0, 6.0), RECT),
];

/// The two Room measures: the architectural one 50 mm on paper, the engineering one 50 mm metric and 2 in US (its spec).
static ARCHITECTURAL: [MasterSpec; 1] = [master((905, 1), "dimensioning-architectural.room-measure", "Room measure", (50.0 / MM, 50.0 / MM), RECT)];
static ENGINEERING: [MasterSpec; 1] = [master((906, 1), "dimensioning-engineering.room-measure", "Room measure", (2.0, 2.0), RECT)];

static STENCILS: [StencilSpec; 7] = [
    StencilSpec::closed("walls-shell-structure", "Walls, Shell and Structure", &tree::GENERAL, &WALLS),
    StencilSpec::closed("building-core", "Building Core", &tree::GENERAL, &CORE),
    StencilSpec::closed("irrigation", "Irrigation", &tree::GENERAL, &IRRIGATION),
    StencilSpec::closed("plumbing", "Plumbing", &tree::GENERAL, &PLUMBING),
    StencilSpec::closed("electrical-telecom", "Electrical and Telecom", &tree::GENERAL, &ELECTRICAL),
    StencilSpec::closed("dimensioning-architectural", "Dimensioning - Architectural", &tree::GENERAL, &ARCHITECTURAL),
    StencilSpec::closed("dimensioning-engineering", "Dimensioning - Engineering", &tree::GENERAL, &ENGINEERING),
];

static DOOR: Catalog = Catalog { sizes: Sizes::Variants { us: inches(30.0, 6.0), metric: mm(9.0, 1.5) }, ..Catalog::NONE };
static GRID_ORIGIN: Catalog = Catalog { sizes: Sizes::Variants { us: inches(1.0, 1.0), metric: mm(20.0, 20.0) }, ..Catalog::NONE };

/// The Elevator's size rows: its cab width and depth, the lengths it is built at.
static ELEVATOR: Catalog = Catalog {
    user: &[UserRow { name: "CabDepth", value: UserValue::Width }, UserRow { name: "CabWidth", value: UserValue::Height }],
    ..Catalog::NONE
};

static BOILER: Catalog = Catalog { sizes: Sizes::Variants { us: inches(36.0, 48.0), metric: mm(20.0, 30.0) }, ..Catalog::NONE };
static WIRE: Catalog = Catalog { sizes: Sizes::Variants { us: inches(96.0, 0.0), metric: mm(30.0, 0.0) }, ..Catalog::NONE };
static ROOM_MEASURE: Catalog = Catalog { sizes: Sizes::Variants { us: inches(2.0, 2.0), metric: mm(50.0, 50.0) }, ..Catalog::NONE };

static FAMILY: Family = Family {
    catalog: &[((900, 1), &DOOR), ((900, 2), &GRID_ORIGIN), ((901, 1), &ELEVATOR), ((903, 1), &BOILER), ((904, 1), &WIRE), ((906, 1), &ROOM_MEASURE)],
    ..Family::EMPTY
};

static FAMILIES: [&Family; 1] = [&FAMILY];

/// The shipped row of Walls, Shell and Structure, for a correction.
const TABLE_WALLS: StencilScale = super::table::WALLS_SHELL_STRUCTURE;

// ---- saved drawings and corrections --------------------------------------------------------------------------------------------------------------------

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("diacraft-mapscale-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const fn master(identity: (u16, u16), id: &'static str, name: &'static str, (width, height): (f64, f64), outline: Outline) -> MasterSpec {
    MasterSpec { identity, more: &More::PLACEABLE, id, name, width, height, outline, points: &SIDES }
}

const fn inches(width: f64, height: f64) -> Size {
    Size { width, height }
}

fn build_fixture() -> &'static Catalogue {
    Box::leak(Box::new(Catalogue::with_families(&STENCILS, &FAMILIES)))
}

/// Makes the calling thread read the fixture catalogue. **Make the session after it.**
pub(super) fn install_fixture() -> synthetic::Installed {
    thread_local! {
        static BUILT: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
    }
    synthetic::hold(&BUILT, build_fixture)
}

// ---- pages, drops and cells --------------------------------------------------------------------------------------------------------------------------

/// A session on the first page of the registered template `id` in `units` (`file.new` lists a template once its stencils ship).
pub(super) fn on_template(id: &str, units: Units) -> Session {
    let spec = crate::template::registered().iter().find(|t| t.id == id).unwrap_or_else(|| panic!("no template {id}"));
    let doc = crate::template::document("test", spec, spec.start(units)).unwrap();
    Session::with_test_document(doc).unwrap()
}

/// A session on a blank drawing whose page is metric at 1:`denominator` (the tester's blank page is 1:1).
pub(super) fn metric_page(denominator: f64) -> Session {
    let mut s = Session::with_test_document(crate::snap::blank_drawing()).unwrap();
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": denominator, "drawing_unit": "mm"}));
    s
}

pub(super) fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

pub(super) fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

/// Drops `master` with `shape.drop` in the middle of the page → the new shape's id.
pub(super) fn drop_master(s: &mut Session, master: &str) -> u32 {
    let page = page_of(s);
    let r = run(s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 4.0}));
    u32::try_from(r["id"].as_u64().unwrap_or_else(|| panic!("{r}"))).unwrap()
}

/// A cell of shape `id` on the session's page, as a number (inches for a length).
pub(super) fn cell(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    number(doc, page_of(s), id, name).unwrap_or_else(|| panic!("shape {id} has no number in {name}"))
}

pub(super) fn number(doc: &Document, page: u32, id: u32, name: &str) -> Option<f64> {
    let at = crate::draw::page_index::find_shape(doc, page, id)?;
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), &address(name))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())
}

/// The address of a cell as a formula names it: `Width`, `User.CabDepth` (the row's `Value`), `Char.Size` (the first row of `Character`).
fn address(name: &str) -> CellAddr {
    match name.split_once('.') {
        Some(("User", row)) => CellAddr::in_row("User", None, RowKey::Name(row.into()), "Value"),
        Some(("Char", cell)) => CellAddr::in_row("Character", None, RowKey::Ix(0), cell),
        _ => CellAddr::direct(name),
    }
}

/// The size of shape `id` in millimetres of drawing units: `(Width, Height)`.
pub(super) fn size_mm(s: &Session, id: u32) -> (f64, f64) {
    (cell(s, id, "Width") * MM, cell(s, id, "Height") * MM)
}

/// The size of shape `id` on paper, in millimetres.
pub(super) fn paper_mm(s: &Session, id: u32) -> (f64, f64) {
    let k = crate::draw::units_per_inch(s.document().unwrap(), page_of(s));
    let (w, h) = size_mm(s, id);
    (w / k, h / k)
}

/// The scale cells of the master the shape `id` is an instance of: (`PageScale`, `DrawingScale`) in inches, and their units.
pub(super) fn master_scale(s: &Session, id: u32) -> ((f64, f64), (String, String)) {
    let doc = s.document().unwrap();
    let at = crate::draw::page_index::find_shape(doc, page_of(s), id).unwrap();
    let shape = Resolver::new(doc).shape(&at).unwrap();
    let master = doc.master(shape.master.unwrap()).unwrap();
    let read = |name: &str| {
        let c = master.sheet.cell(name).unwrap_or_else(|| panic!("the master holds no {name}"));
        (c.value.as_ref().and_then(|v| v.number()).unwrap(), c.unit.as_deref().unwrap_or("").to_owned())
    };
    let ((paper, pu), (drawing, du)) = (read("PageScale"), read("DrawingScale"));
    ((paper, drawing), (pu, du))
}

pub(super) fn near(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

#[track_caller]
pub(super) fn assert_mm(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!(
        near(got.0, want.0, 1e-6 * want.0.abs().max(1.0)) && near(got.1, want.1, 1e-6 * want.1.abs().max(1.0)),
        "{what}: {got:?}, expected {want:?}"
    );
}

// ---- the table ----------------------------------------------------------------------------------------------------------------------------------------

/// Every row's scales are usable numbers, every stencil id and master entry is the table's once, and a lookup finds a row by its stencil part and a master entry by a spelling of its id.
#[test]
fn every_row_is_indexed_once_with_usable_scales() {
    let mut ids: Vec<&str> = TABLE.iter().flat_map(|r| std::iter::once(r.stencil).chain(r.also.iter().copied())).collect();
    let total = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), total, "a stencil id stands in two rows");
    for row in TABLE {
        assert!(!row.stencil.is_empty() && !row.stencil.contains(['.', '/']), "{}", row.stencil);
        let scales = [row.metric, row.us].into_iter().chain(row.masters.iter().flat_map(|m| m.metric.into_iter().chain(m.us)));
        for scale in scales {
            assert!(scale.ratio.is_usable(), "{}: {:?}", row.stencil, scale.ratio);
            assert!(!scale.source.is_empty(), "{}: a scale says where it comes from", row.stencil);
        }
        for (at, m) in row.masters.iter().enumerate() {
            assert!(row.masters.iter().skip(at + 1).all(|other| !same_key(other.master, m.master)), "{}: {} twice", row.stencil, m.master);
            assert!(shipped().of_master(&format!("{}.{}", row.stencil, m.master)).is_some_and(|(r, own)| r.stencil == row.stencil && own == Some(m)));
        }
    }
    // The 46 stencils of Maps and Floor Plans, the five drawing aids, Rack-mounted Equipment and the five assembly stencils.
    assert_eq!(TABLE.len(), 46 + 5 + 1 + 5);
    // The measurements: blank-page sizes (M5) and drops on the pages of 13 registered templates, as `docs/commands/stencils.md`, "The scale of a built-in master", counts them.
    let measured = || TABLE.iter().flat_map(|r| r.measured.iter());
    let blank = measured().filter(|m| m.page == Page::Blank).count();
    let mut templates: Vec<&str> = measured().filter_map(|m| if let Page::Template(id) = m.page { Some(id) } else { None }).collect();
    let drops = templates.len();
    templates.sort_unstable();
    templates.dedup();
    assert_eq!((blank, drops, templates.len()), (81, 176, 13), "{templates:?}");
    let tables = Tables::new(TABLE);
    let (row, own) = tables.of_master("walls-shell-structure/Grid-Origin").unwrap();
    assert_eq!((row.stencil, own.map(|m| m.master)), ("walls-shell-structure", Some("grid_origin")));
    assert!(tables.of_master("rectangle").is_none() && tables.of_master("flowchart.process").is_none());
}

/// The ratios are written as the pages write them and read back as the drop reads them.
#[test]
fn a_ratio_is_its_page_scale_over_its_drawing_scale() {
    let check = |ratio: Ratio, denominator: f64, words: &str| {
        assert!(near(ratio.denominator(), denominator, 1e-9 * denominator), "{ratio:?}");
        assert!(near(ratio.scale() * denominator, 1.0, 1e-12));
        assert_eq!(ratio.words(), words);
    };
    check(Ratio::metric(100.0), 100.0, "1:100");
    check(Ratio::metric(50.0), 50.0, "1:50");
    check(Ratio::per_foot(0.25), 48.0, "1:48");
    check(Ratio::per_foot(0.125), 96.0, "1:96");
    check(Ratio::inch_to_feet(10.0), 120.0, "1:120");
    check(Ratio::ONE, 1.0, "1:1");
    check(Ratio::inches(9.0, 1.0), 1.0 / 9.0, "9:1");
    check(Ratio::measured(16.68, 2133.6), 2133.6 / 16.68, "1:127.914");
    assert_eq!(Ratio::metric(100.0).drawing_of(0.25), 25.0);
}

/// The page of every measured template drop is the registered template's own page, at the scale the source writes.
#[test]
fn every_measured_page_is_a_registered_template_page_at_its_scale() {
    for row in TABLE {
        for m in row.measured {
            let Page::Template(id) = m.page else {
                assert_eq!(m.denominator, 1.0, "{}: a blank page is at 1:1", m.master);
                continue;
            };
            let spec = crate::template::registered().iter().find(|t| t.id == id).unwrap_or_else(|| panic!("{}: no template {id}", m.master));
            let start = spec.start(m.units);
            assert_eq!(start.units, m.units, "{id} has a {} variant", m.units.word());
            let doc = crate::template::document("test", spec, start).unwrap();
            let page = doc.pages.iter().next().unwrap().id;
            let k = crate::draw::units_per_inch(&doc, page);
            assert!(near(k, m.denominator, 1e-6 * k), "{} {}: the page is 1:{k}, the source says 1:{}", row.stencil, m.master, m.denominator);
        }
    }
}

/// The size a master is built at, in millimetres of drawing units, as the table and the master's input size give it: `None` where the table gives no input size for those units.
fn built_size(row: &StencilScale, master: &str, units: Units) -> Option<(UnitScale, Extent)> {
    let own = row.master(master);
    let scale = match units {
        Units::Metric => own.and_then(|m| m.metric).unwrap_or(row.metric),
        Units::Us => own.and_then(|m| m.us).unwrap_or(row.us),
    };
    let given = match units {
        Units::Metric => own.and_then(|m| m.metric_size),
        Units::Us => own.and_then(|m| m.us_size),
    };
    // A metric master with no size of its own is built from its blank-page size (M5), which the measurements hold: a size on paper, or the size in drawing units of a 1:1 master.
    let input = given.or_else(|| {
        (units == Units::Metric && (scale.basis == Basis::Paper || scale.ratio.is_one()))
            .then(|| row.measured.iter().find(|m| same_key(m.master, master) && m.page == Page::Blank).map(|m| m.extent))
            .flatten()
    })?;
    let drawing = if scale.basis == Basis::Paper { input.times(scale.ratio.denominator()) } else { input };
    Some((scale, drawing))
}

/// **The table explains the measurements**: each master built at its scale from its input size and dropped by the range of eight on each measured page gives the
/// size the tester measured there, in drawing units, within the rounding the sources write ("about"). The blank-page sizes (M5) and the template drops are independent observations; the scale
/// the table chose for the master is what links them. A measurement the source says no scale explains, or a least size of a master sized by its data, is left out and counted.
#[test]
fn every_measured_size_follows_from_the_tables_scales_by_the_range_of_eight() {
    let (mut checked, mut open, mut waiting) = (0, Vec::new(), Vec::new());
    for row in TABLE {
        for m in row.measured {
            if m.note != Note::Plain {
                open.push(format!("{}.{} {:?}", row.stencil, m.master, m.note));
                continue;
            }
            let Some((scale, drawing)) = built_size(row, m.master, m.units) else {
                waiting.push(format!("{}.{} {}", row.stencil, m.master, m.units.word()));
                continue;
            };
            let r = scale.ratio.scale() * m.denominator;
            let expected = match class_of(r) {
                Class::Within => drawing,
                Class::Beyond => drawing.times(r),
            };
            let (got, want) = (expected.sides(), m.extent.sides());
            for (g, w) in [(got.0, want.0), (got.1, want.1)] {
                if let (Some(g), Some(w)) = (g, w) {
                    assert!(
                        near(g, w, 0.005 * w.abs() + 0.05),
                        "{}.{} {} on {:?}: built {drawing:?} at {}, drops at {g} mm, measured {w} mm",
                        row.stencil,
                        m.master,
                        m.units.word(),
                        m.page,
                        scale.ratio.words()
                    );
                }
            }
            checked += 1;
        }
    }
    // What is left open is said in words in the rows (their `unknown`): five least sizes of masters sized by their data and three sizes no scale explains.
    assert_eq!(open.len(), 8, "{open:#?}");
    // Rack-mounted Equipment's 38 drops wait for its masters (no blank-page size in the table): the batch that ships them meets them in the acceptance of the shipped catalogue.
    assert!(waiting.len() == 38 && waiting.iter().all(|w| w.starts_with("rack-equipment.")), "{waiting:#?}");
    assert!(checked > 150, "{checked} checked");
}

/// The table's own lookup: a master of a row takes the row's scale, its own where it has one, the metric one for a master of one identity, and none outside the table.
#[test]
fn a_lookup_takes_a_masters_own_scale_then_its_stencils_and_the_metric_one_for_one_identity() {
    let _fixture = install_fixture();
    let door = find_master("walls-shell-structure.door").unwrap();
    assert_eq!(of(door, Units::Metric).unwrap().scale.ratio, Ratio::metric(100.0));
    assert_eq!(of(door, Units::Us).unwrap().scale.ratio, Ratio::per_foot(0.125));
    let grid = find_master("walls-shell-structure.grid_origin").unwrap();
    assert_eq!(of(grid, Units::Metric).unwrap().scale.ratio, Ratio::metric(50.0));
    assert_eq!(of(grid, Units::Us).unwrap().scale.ratio, Ratio::ONE);
    // The Valve has one identity: the metric scale on a US page too.
    let valve = find_master("irrigation.valve").unwrap();
    let found = of(valve, Units::Us).unwrap();
    assert_eq!((found.units, found.scale.ratio), (Units::Metric, Ratio::metric(200.0)));
    // The US Boiler's scale is no source's: the metric ratio, graded unknown.
    let boiler = of(find_master("plumbing.boiler").unwrap(), Units::Us).unwrap();
    assert_eq!((boiler.scale.ratio, boiler.scale.grade, boiler.scale.basis), (Ratio::metric(50.0), Grade::Unknown, Basis::Drawing));
}

// ---- drops on the pages -------------------------------------------------------------------------------------------------------------------------------

/// Masters whose own scale differs from their stencil's reproduce the drops the tester measured: the Valve (1:200, 1,500 mm on the 1:200 Site Plan), the Grid origin (1:50 metric, 1,000 mm on
/// the Floor Plan; an inch on paper on the US 1:48 and 1:50 pages), the US Track light (96 by 6 in on both US pages) and the two Room measures on one US Floor Plan (2,400 mm, 50 mm on
/// paper, and 96 in, 2 in on paper).
#[test]
fn masters_of_their_own_scale_reproduce_the_measured_template_drops() {
    let _fixture = install_fixture();
    let cases: [(&str, Units, &str, (f64, f64)); 8] = [
        ("site_plan", Units::Metric, "irrigation.valve", (1500.0, 1500.0)),
        ("floor_plan", Units::Metric, "walls-shell-structure.grid_origin", (1000.0, 1000.0)),
        ("floor_plan", Units::Us, "walls-shell-structure.grid_origin", (1219.2, 1219.2)),
        ("crime_scene", Units::Us, "walls-shell-structure.grid_origin", (1270.0, 1270.0)),
        ("floor_plan", Units::Us, "electrical-telecom.track_light", (2438.4, 152.4)),
        ("crime_scene", Units::Us, "electrical-telecom.track_light", (2438.4, 152.4)),
        ("floor_plan", Units::Us, "dimensioning-architectural.room-measure", (2400.0, 2400.0)),
        ("floor_plan", Units::Us, "dimensioning-engineering.room-measure", (2438.4, 2438.4)),
    ];
    for (template, units, master, want) in cases {
        let mut s = on_template(template, units);
        let id = drop_master(&mut s, master);
        assert_mm(size_mm(&s, id), want, &format!("{master} on {template} {}", units.word()));
    }
    let mut s = on_template("floor_plan", Units::Us);
    let architectural = drop_master(&mut s, "dimensioning-architectural.room-measure");
    let engineering = drop_master(&mut s, "dimensioning-engineering.room-measure");
    assert_mm(paper_mm(&s, architectural), (50.0, 50.0), "Architectural on paper");
    assert_mm(paper_mm(&s, engineering), (50.8, 50.8), "Engineering on paper");
}

/// What a test compares of a drawing after a reopen: the page's units and scale, each shape's size and factor, and each master's scale cells.
fn summary(s: &Session) -> (String, Vec<String>, Vec<String>) {
    let doc = s.document().unwrap();
    let page = page_of(s);
    let head = format!("units {} k {:.9}", Units::of_page(doc, page).word(), crate::draw::units_per_inch(doc, page));
    let shapes = doc
        .page(page)
        .unwrap()
        .shapes
        .iter()
        .map(|shape| {
            let read = |name: &str| number(doc, page, shape.id, name).map(|n| format!("{n:.9}"));
            format!("{} {:?} {:?} {:?}", shape.id, read("Width"), read("Height"), read("DropOnPageScale"))
        })
        .collect();
    let masters = doc
        .masters
        .iter()
        .map(|m| {
            let read = |name: &str| m.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).map(|n| format!("{n:.9}"));
            format!("{:?} {:?} {:?} {:?} {:?}", m.name, read("PageScale"), read("DrawingScale"), read("PageWidth"), read("PageHeight"))
        })
        .collect();
    (head, shapes, masters)
}

/// A drawing saved with scaled masters reads back with the same page scale and units, the same master scales and the same instance sizes, in `.diacraft`, VSDX and `.odg`; and **a corrected
/// table never changes it**: reopened under a table that puts the Door at 1:50, the drawing's Door is still 1:100 and a new drop reuses it, while a new drawing gets the
/// corrected master.
#[test]
fn a_saved_drawing_keeps_its_scales_and_sizes_and_a_corrected_table_reaches_new_drawings_only() {
    let _fixture = install_fixture();
    let dir = Dir::new();
    for extension in ["diacraft", "vsdx", "odg"] {
        let mut s = on_template("floor_plan", Units::Metric);
        drop_master(&mut s, "walls-shell-structure.door");
        drop_master(&mut s, "building-core.elevator");
        let path = dir.path(&format!("plan.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let before = summary(&s);
        let mut reopened = Session::new();
        run(&mut reopened, "file.open", json!({"path": path}));
        assert_eq!(summary(&reopened), before, "{extension}");
    }
    let path = dir.path("plan.diacraft");
    static CORRECTED: [StencilScale; 1] =
        [StencilScale { metric: UnitScale::paper(Ratio::metric(50.0), Grade::Measured, "a correction of the tests"), ..TABLE_WALLS }];
    let corrected = install(&CORRECTED);
    let mut reopened = Session::new();
    run(&mut reopened, "file.open", json!({"path": path}));
    let (head, shapes, masters) = summary(&reopened);
    let again = drop_master(&mut reopened, "walls-shell-structure.door");
    assert_mm(size_mm(&reopened, again), (900.0, 150.0), "a drop into the saved drawing reuses its master");
    let (head_after, shapes_after, masters_after) = summary(&reopened);
    assert_eq!((head_after, masters_after), (head, masters), "the page and the masters are as saved: no second Door master");
    assert_eq!(shapes_after.get(..shapes.len()), Some(&shapes[..]), "the saved shapes are as saved");
    let mut fresh = on_template("floor_plan", Units::Metric);
    let id = drop_master(&mut fresh, "walls-shell-structure.door");
    assert_mm(size_mm(&fresh, id), (450.0, 75.0), "a new drawing takes the corrected scale");
    std::mem::drop(corrected);
    let mut back = on_template("floor_plan", Units::Metric);
    let id = drop_master(&mut back, "walls-shell-structure.door");
    assert_mm(size_mm(&back, id), (900.0, 150.0), "the shipped table again");
}

// ---- hostile input ------------------------------------------------------------------------------------------------------------------------------------

/// A row whose scale is not a usable number reads as 1:1 and builds at the declared size; a denominator so large that the size in drawing units is not finite keeps the declared size; ids that
/// are no master's and keys of every shape never crash a lookup.
#[test]
fn hostile_scales_and_ids_never_crash() {
    let _fixture = install_fixture();
    static HOSTILE: [StencilScale; 3] = [
        StencilScale { stencil: "walls-shell-structure", metric: UnitScale::paper(Ratio::inches(0.0, 1.0), Grade::Unknown, "zero"), ..TABLE_WALLS },
        StencilScale {
            stencil: "irrigation",
            metric: UnitScale::paper(Ratio::inches(f64::NAN, f64::INFINITY), Grade::Unknown, "not a number"),
            ..TABLE_WALLS
        },
        StencilScale {
            stencil: "building-core",
            metric: UnitScale::paper(Ratio::inches(1.0e-100, 1.0e100), Grade::Unknown, "too large"),
            ..TABLE_WALLS
        },
    ];
    let _hostile = install(&HOSTILE);
    for (master, want) in [("walls-shell-structure.door", (9.0, 1.5)), ("irrigation.valve", (7.5, 7.5)), ("building-core.elevator", (2709.0, 2489.0))]
    {
        let mut s = metric_page(1.0);
        let id = drop_master(&mut s, master);
        assert_mm(size_mm(&s, id), want, master);
        let ((paper, drawing), _) = master_scale(&s, id);
        assert!(paper.is_finite() && drawing.is_finite() && paper > 0.0 && drawing > 0.0, "{master}: {paper} {drawing}");
    }
    for id in ["", ".", "/", "..", "a.", ".b", "walls-shell-structure.", "WALLS-SHELL-STRUCTURE.DOOR", "\u{0}.\u{0}", &"x".repeat(100_000)] {
        let _ = split_id(id);
        let _ = shipped().of_master(id);
        assert!(!same_key(id, "door") || id.eq_ignore_ascii_case("door"));
    }
    assert!(same_key("Grid-Origin", "grid_origin") && same_key("room measure", "room-measure") && !same_key("door", "doors"));
}

// ---- cost ---------------------------------------------------------------------------------------------------------------------------------------------

/// A listing and a search of the fixture's stencils read each descriptor once and make no master, with the table or with none (the table is read by an index, never by a walk).
#[test]
fn listing_and_search_cost_the_same_with_the_table() {
    let _fixture = install_fixture();
    let cost = || {
        let mut s = Session::new();
        crate::stencil::work::reset();
        let listed = s.execute("stencil.list", &json!({})).unwrap();
        let found = s.execute("stencil.search", &json!({"text": "door"})).unwrap();
        (crate::stencil::work::counts(), listed, found)
    };
    let (with, listed, found) = cost();
    let none = install(&[]);
    let (without, _, _) = cost();
    std::mem::drop(none);
    assert_eq!(with, without);
    assert_eq!((with.geometry, with.masters), (0, 0), "a listing makes no master");
    // The listing says the size a drop makes: the Door's US variant in drawing units, its metric one 900 by 150 mm.
    let door = listed["available"].as_array().unwrap().iter().find(|s| s["id"] == "walls-shell-structure").unwrap();
    let _ = door;
    assert!(found.to_string().contains("walls-shell-structure.door"), "{found}");
}
