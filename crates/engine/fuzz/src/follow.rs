//! The law of the `garden_panel_follow` target, which the engine's tests include
//! (`integration-tests/crates/engine/it/solutions/garden_panel_fuzzed.rs`).
//!
//! The rules of the raised bed garden and of the electrical panel run on an **edit** and not on a read, so the readers' targets never reach them:
//! this law opens a drawing, makes one move, one `shapedata.set`, one duplicate and one delete of its parts, then asks `panel.inspect`. An input is a
//! header of [`HEADER`] bytes (its table is on that constant) and a drawing, or a [`recipe`] over a seed of one of the four hostile [`KINDS`]
//! ([`seed`]); it is bounded as the readers' targets are ([`MAX_INPUT`] and the limits below it).
//!
//! **What is asserted:** no command reports a panic it caught; a drawing that holds the model's caps (and one that validates) still does after every
//! edit; `panel.inspect` answers at most the rules' limits; and a page's varieties are at most 64, their names at most 120 characters.

use std::borrow::Cow;
use std::cell::RefCell;
use std::path::Path;
use std::sync::OnceLock;

use diacraft_container::zip::{Archive, ArchiveWriter, Method};
use diacraft_container::{Limits as ContainerLimits, Work};
use diacraft_engine::doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};
use diacraft_engine::draw::garden;
use diacraft_engine::memory::{Budget, Hold};
use diacraft_engine::{EngineError, Session, memfs};
use serde_json::{Value, json};

/// The bytes at the front of an input that choose what is done to its drawing:
///
/// | byte | meaning |
/// |---|---|
/// | 0 | 0: the rest is a drawing of any format the program reads. `k` above 0: a recipe over the seed of the kind `(k - 1) % 4` ([`recipe`]) |
/// | 1, 2 | the shape moved (0: the first part; else top-level shape `n - 1` of the drawing, wrapped), and the distance it is moved by |
/// | 3, 4, 5 | the shape of `shapedata.set` (the same, but one with no shape data is passed over for the first with some), its row and its value |
/// | 6, 7 | the shape duplicated and the shape deleted, chosen as the move's |
pub const HEADER: usize = 8;

/// The most bytes of an input the target looks at.
pub const MAX_INPUT: usize = 4 << 20;

/// The most bytes a package of an input may unpack to.
const MAX_UNPACKED: u64 = 32 << 20;

/// The most pages and shapes looked through for the shape a plan names.
const MAX_PAGES: usize = 64;
const MAX_SHAPES: usize = 5_000;

/// The most shapes asked for their shape data while the one `shapedata.set` is done to is looked for.
const MAX_ASKED: usize = 32;

/// The four hostile kinds of drawing, in the order of [`seed`].
pub const KINDS: [&str; 4] = ["a-part-that-names-itself", "a-million-character-name", "circular-and-foreign-width", "a-variety-that-disagrees"];

/// The formats the seed of the kind `KINDS[kind]` (wrapped) is saved as: an `.odg` cannot hold a value of a million characters (the save is refused in words), so that kind has no `.odg` seed.
pub fn formats(kind: usize) -> &'static [&'static str] {
    if kind % KINDS.len() == 1 { &["diacraft", "vsdx"] } else { &["diacraft", "vsdx", "odg"] }
}

/// The distances a move and a duplicate may be made by, in inches of the paper: near, far, off the page, a space of a panel and nothing.
const DISTANCES: [(f64, f64); 8] = [(0.25, 0.25), (-0.25, 0.0), (0.0, -0.52), (3.4, 0.0), (-100.0, -100.0), (1.0e9, 0.0), (0.0, 0.0), (0.52, 0.52)];

/// The values `shapedata.set` may give: ordinary ones, ones at the edge of a limit and past it, and text that is no number.
const VALUES: [&str; 20] = [
    "",
    "0",
    "-1",
    "6 in",
    "9 in",
    "1200 in",
    "1201 in",
    "1e308",
    "NaN",
    "inf",
    "Carrot",
    " carrot ",
    "Kitchen",
    "2027-05-01",
    "9999-12-31",
    "3651",
    "1000001",
    "Sheet.1!Width",
    "a\u{1}\u{fffe}b\u{2028}c",
    "beet",
];

/// The fragments a recipe's payload bytes below this table's length stand for: the words and formulas the rules and the readers look at.
pub const SNIPPETS: [&str; 48] = [
    "<",
    ">",
    "</",
    "/>",
    "\"",
    "&amp;",
    " V=\"",
    " F=\"",
    " U=\"",
    " N=\"",
    "<Cell N=\"Width\" V=\"1\"/>",
    "<Section N=\"User\">",
    "<Row N=\"DiaCraftPart\">",
    "</Row>",
    "</Section>",
    "Width*2",
    "Sheet.1!Width",
    "Sheet.999999!Width",
    "Pages[Page-1]!Sheet.1!Width",
    "REPT(\"x\",100000)",
    "GUARD(",
    ")",
    "NaN",
    "INF",
    "1e308",
    "-1",
    "plant",
    "bed",
    "planting-key",
    "enclosure-12",
    "breaker-1",
    "breaker-2",
    "filler",
    "symbol-1",
    "symbol-2",
    "load",
    "directory",
    "Carrot",
    "Beet",
    "Variety",
    "Spacing",
    "Circuit",
    "Sown",
    "GermMin",
    "Spaces",
    "Block",
    "IN",
    "DATE",
];

/// What one command of a run did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// There was no shape to do it to.
    NoShape,
    Done,
    Refused(String),
}

/// What a run did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub opened: Step,
    pub moved: Step,
    pub set: Step,
    pub duplicated: Step,
    pub deleted: Step,
    pub inspected: Step,
}

/// A drawing of one hostile kind with the plans that reach its panel parts and its garden parts.
pub struct Seed {
    pub drawing: Vec<u8>,
    pub panel: [u8; HEADER - 1],
    pub garden: [u8; HEADER - 1],
}

thread_local! {
    /// The budget the sessions this thread makes are on: the process's, as the fuzz target's are, unless a test that shares its process with others names its own ([`on_budget`]).
    static BUDGET: RefCell<Option<Budget>> = const { RefCell::new(None) };
}

/// Puts the budget of the thread back to what it was when it is dropped.
struct Named(Option<Budget>);

impl Drop for Named {
    fn drop(&mut self) {
        let before = self.0.take();
        let _ = BUDGET.with(|slot| slot.replace(before));
    }
}

/// Runs `run` with every session it makes (a run of the law, the seeds) on `budget`, and not on the process's: the tests of the engine's `it` binary run in one process, and the law's
/// reads would be charged to each other. The fuzz target runs in a process of its own and names none.
pub fn on_budget<R>(budget: &Budget, run: impl FnOnce() -> R) -> R {
    let _back = Named(BUDGET.with(|slot| slot.replace(Some(budget.clone()))));
    run()
}

/// A session on the budget of the thread ([`on_budget`]): the process's where none was named.
fn session() -> Session {
    Session::with_budget(BUDGET.with(|slot| slot.borrow().clone()).unwrap_or_else(Budget::process))
}

/// A hold on the process's memory that leaves an edit of the session 256 MiB: the figure an edit may leave of the model is the model's 1.5 GiB less what the rest of the process holds
/// (`Session::edit_if`), and a read is given what is left of the process's budget after it. The target holds it for as long as it runs.
#[expect(
    dead_code,
    reason = "the fuzz target's (a target that runs alone in its process); the tests of the engine hold their room on a budget of their own ([`room_on`])"
)]
pub fn room() -> Hold {
    room_on(&Budget::process())
}

/// [`room`] on `budget`: a test that names a budget holds the room there, beside the sessions [`on_budget`] makes on it.
pub fn room_on(budget: &Budget) -> Hold {
    budget.hold((3 << 29) - (256 << 20))
}

/// Makes the seeds the recipes start from, which takes seconds in an instrumented build: the target does it before its first input, which a unit's timeout would else be spent on.
pub fn prepare() {
    let _ = recipe_seeds();
}

/// An input of the target: `mode`, the plan and the bytes after them.
pub fn input(mode: u8, plan: [u8; HEADER - 1], rest: &[u8]) -> Vec<u8> {
    let mut bytes = vec![mode];
    bytes.extend_from_slice(&plan);
    bytes.extend_from_slice(rest);
    bytes
}

/// The law over `input`; `None` for an input the target does not look at: one shorter than the header or longer than [`MAX_INPUT`], a recipe of no entry, or a package that unpacks to more
/// than the target takes.
pub fn run(input: &[u8]) -> Option<Ran> {
    if input.len() > MAX_INPUT {
        return None;
    }
    let (head, rest) = input.split_first_chunk::<HEADER>()?;
    let [mode, plan @ ..] = *head;
    let drawing: Cow<'_, [u8]> = match usize::from(mode).checked_sub(1) {
        None => Cow::Borrowed(rest),
        Some(kind) => Cow::Owned(recipe(kind % KINDS.len(), rest)?),
    };
    if too_big_unpacked(&drawing) {
        return None;
    }
    memfs::use_on_this_thread(true);
    let ran = follow(&drawing, plan);
    memfs::use_on_this_thread(false);
    ran
}

/// Whether `bytes` are a package whose parts say they unpack to more than [`MAX_UNPACKED`]. Not a package at all: the read judges it.
fn too_big_unpacked(bytes: &[u8]) -> bool {
    let limits = ContainerLimits { max_package_bytes: MAX_UNPACKED, max_parts: 1_024, ..ContainerLimits::default() };
    match Archive::read(bytes, &limits) {
        Ok(archive) => archive.entries().iter().map(|e| e.size).fold(0, u64::saturating_add) > MAX_UNPACKED,
        Err(e) => matches!(e.class(), "package_too_large" | "part_too_large" | "too_many_parts" | "zip_ratio_exceeded"),
    }
}

/// The seeds of the four kinds as `.diacraft` packages, made once.
fn recipe_seeds() -> &'static [Vec<u8>] {
    static SEEDS: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    SEEDS.get_or_init(|| (0..KINDS.len()).map(|kind| seed(kind, "diacraft").drawing).collect())
}

/// The package a recipe of the seed `kind` makes; `None` for a recipe too short to name an entry. The recipe is
/// `[entry][where lo][where hi][cut lo][cut hi][payload]`, as in the VSDX targets (a change of a package's own bytes is stopped by its checksums
/// nearly always, which the container's targets explore): the entry of the seed's `.diacraft` package that `entry` names is opened, `cut` bytes of it
/// are taken out at the place `where` (a share of the entry's length), the payload is put there (a byte below the length of [`SNIPPETS`] is that
/// fragment, any other byte is itself) and the package is packed again with right checksums.
fn recipe(kind: usize, rest: &[u8]) -> Option<Vec<u8>> {
    let (&[entry, at_lo, at_hi, cut_lo, cut_hi], payload) = rest.split_first_chunk::<5>()?;
    let seed = recipe_seeds().get(kind)?;
    let mut archive = Archive::read(seed, &ContainerLimits::default()).expect("a seed is a package");
    let count = archive.entries().len();
    let target = usize::from(entry).checked_rem(count)?;
    let mut payload_bytes = Vec::new();
    for &b in payload {
        match SNIPPETS.get(usize::from(b)) {
            Some(fragment) => payload_bytes.extend_from_slice(fragment.as_bytes()),
            None => payload_bytes.push(b),
        }
        if payload_bytes.len() > MAX_INPUT {
            return None;
        }
    }
    let mut work = Work::default();
    let mut out = ArchiveWriter::new();
    for index in 0..count {
        let (name, method) = {
            let entry = archive.entries().get(index)?;
            (entry.name.clone(), entry.compression().unwrap_or(Method::Deflated))
        };
        let mut content = archive.inflate(index, &mut work).expect("an entry of a seed inflates");
        if index == target {
            let at = content.len().saturating_mul(usize::from(u16::from_le_bytes([at_lo, at_hi]))) >> 16;
            let end = at.saturating_add(usize::from(u16::from_le_bytes([cut_lo, cut_hi]))).min(content.len());
            content.splice(at..end, payload_bytes.iter().copied());
        }
        out.add(&name, &content, method).expect("an entry of a seed is added");
    }
    Some(out.finish().expect("the package is finished"))
}

/// A top-level shape of the drawing: its page, its `ID` and whether it holds `User.DiaCraftPart`.
#[derive(Clone, Copy)]
struct Candidate {
    page: u32,
    id: u32,
    part: bool,
}

fn candidates(s: &Session) -> Vec<Candidate> {
    let Some(doc) = s.document() else { return Vec::new() };
    let resolver = Resolver::new(doc);
    let part = CellAddr::in_row("User", None, RowKey::name("DiaCraftPart"), "Value");
    let mut out = Vec::new();
    for page in doc.pages.iter().take(MAX_PAGES) {
        for (index, shape) in page.shapes.iter().enumerate() {
            if out.len() >= MAX_SHAPES {
                return out;
            }
            let Ok(index) = u32::try_from(index) else { break };
            let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), index));
            let part = resolver.resolve(&sheet, &part).and_then(|found| found.value.cell).is_some();
            out.push(Candidate { page: page.id, id: shape.id, part });
        }
    }
    out
}

/// The candidate a plan's byte names: byte 0 names none.
fn named(list: &[Candidate], byte: u8) -> Option<Candidate> {
    let at = usize::from(byte).checked_sub(1)?.checked_rem(list.len())?;
    list.get(at).copied()
}

/// The shape a move, a duplicate or a delete is done to: the one the byte names, else the first part, else the first shape.
fn shape_of(s: &Session, byte: u8) -> Option<Candidate> {
    let list = candidates(s);
    named(&list, byte).or_else(|| list.iter().find(|c| c.part).copied()).or_else(|| list.first().copied())
}

/// The names of the shape data rows of a shape, as `shapedata.list` gives them.
fn rows_of(s: &mut Session, c: Candidate) -> Vec<String> {
    let Ok(listed) = s.execute("shapedata.list", &json!({ "id": c.id, "page": c.page, "hidden": true })) else { return Vec::new() };
    listed["fields"].as_array().into_iter().flatten().filter_map(|f| f["row"].as_str().map(str::to_owned)).collect()
}

/// The shape `shapedata.set` is done to and its rows: the one the byte names when it has some, else the first that does.
fn data_shape(s: &mut Session, byte: u8) -> Option<(Candidate, Vec<String>)> {
    let list = candidates(s);
    let first = list.iter().filter(|c| c.part).chain(list.iter().filter(|c| !c.part)).copied();
    for c in named(&list, byte).into_iter().chain(first).take(MAX_ASKED) {
        let rows = rows_of(s, c);
        if !rows.is_empty() {
            return Some((c, rows));
        }
    }
    None
}

/// Runs `command`. A panic the engine caught is a bug the target reports as any other.
fn step(s: &mut Session, command: &str, params: &Value) -> Step {
    match s.execute(command, params) {
        Ok(_) => Step::Done,
        Err(e @ EngineError::Internal { .. }) => panic!("{command} {params}: {e}"),
        Err(e) => Step::Refused(e.to_string()),
    }
}

/// What a drawing holds when it is opened, which no edit may take away.
struct Laws {
    capped: bool,
    valid: bool,
}

impl Laws {
    fn of(s: &Session) -> Laws {
        let doc = s.document();
        Laws { capped: doc.is_some_and(|d| d.check_limits().is_ok()), valid: doc.is_some_and(|d| d.validate().is_ok()) }
    }

    fn check(&self, s: &Session, after: &str) {
        let Some(doc) = s.document() else { return };
        assert!(!self.capped || doc.check_limits().is_ok(), "{after}: the model holds its caps no more");
        assert!(!self.valid || doc.validate().is_ok(), "{after}: the model no longer validates: {:?}", doc.validate());
        read_gardens(doc);
    }
}

/// What the garden's rules read of each page is within their limits.
fn read_gardens(doc: &Document) {
    for page in doc.pages.iter().take(MAX_PAGES) {
        let found = garden::varieties_of(doc, page.id);
        assert!(found.list.len() <= garden::MAX_VARIETIES, "{} varieties", found.list.len());
        assert!(found.list.iter().all(|v| v.name.chars().count() <= 120), "a variety's name is not cut");
    }
}

/// The open and the five commands of the plan on `drawing`.
fn follow(drawing: &[u8], plan: [u8; HEADER - 1]) -> Option<Ran> {
    let [move_shape, move_by, set_shape, set_row, set_value, duplicate_shape, delete_shape] = plan;
    let path = Path::new("/garden-panel-follow/drawing");
    memfs::put(path, drawing.to_vec(), memfs::Keep::Once).ok()?;
    let mut s = session();
    let opened = step(&mut s, "file.open", &json!({ "path": path.to_str()? }));
    let mut ran =
        Ran { opened, moved: Step::NoShape, set: Step::NoShape, duplicated: Step::NoShape, deleted: Step::NoShape, inspected: Step::NoShape };
    if ran.opened != Step::Done {
        return Some(ran);
    }
    let laws = Laws::of(&s);
    // A drawing the open takes holds the model's caps: the readers' targets hold the same.
    assert!(laws.capped, "file.open: the model that was read passes its caps: {:?}", s.document().map(Document::check_limits));
    read_gardens(s.document()?);

    let distance = |byte: u8| DISTANCES[usize::from(byte) % DISTANCES.len()];
    if let Some(c) = shape_of(&s, move_shape) {
        let (dx, dy) = distance(move_by);
        ran.moved = step(&mut s, "shape.move", &json!({ "ids": [c.id], "page": c.page, "dx": dx, "dy": dy }));
        laws.check(&s, "shape.move");
    }
    if let Some((c, rows)) = data_shape(&mut s, set_shape) {
        let row = usize::from(set_row).checked_rem(rows.len()).and_then(|at| rows.get(at))?;
        let value = VALUES.get(usize::from(set_value) % VALUES.len())?;
        ran.set = step(&mut s, "shapedata.set", &json!({ "id": c.id, "page": c.page, "row": row, "value": value }));
        laws.check(&s, "shapedata.set");
    }
    if let Some(c) = shape_of(&s, duplicate_shape) {
        ran.duplicated = step(&mut s, "shape.duplicate", &json!({ "ids": [c.id], "page": c.page }));
        laws.check(&s, "shape.duplicate");
    }
    if let Some(c) = shape_of(&s, delete_shape) {
        ran.deleted = step(&mut s, "shape.delete", &json!({ "ids": [c.id], "page": c.page }));
        laws.check(&s, "shape.delete");
    }
    ran.inspected = match s.execute("panel.inspect", &json!({})) {
        Ok(found) => {
            let length = |key: &str| found[key].as_array().map_or(0, Vec::len);
            assert!(length("enclosures") <= 64 && length("symbols") <= 1_024 && length("conflicts") <= 4_096, "panel.inspect passes its limits");
            Step::Done
        }
        Err(e) => {
            assert!(!matches!(e, EngineError::Internal { .. }), "panel.inspect: {e}");
            Step::Refused(e.to_string())
        }
    };
    Some(ran)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ seeds

const CROPS: &str = "crops-vegetables";
const EQUIPMENT: &str = "residential-equipment";
const PLANNING: &str = "garden-planning";

/// Runs a command that makes a seed, which must be done.
fn made(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("a seed: {command} {params}: {e}"))
}

fn id_of(answer: &Value) -> u32 {
    answer["id"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("a seed: no id in {answer}"))
}

fn drop_on(s: &mut Session, stencil: &str, master: &str, page: u32, (x, y): (f64, f64)) -> u32 {
    id_of(&made(s, "shape.drop", json!({ "stencil": stencil, "master": master, "page": page, "x": x, "y": y })))
}

fn data(s: &mut Session, page: u32, id: u32, row: &str, value: &str) {
    made(s, "shapedata.set", json!({ "id": id, "page": page, "row": row, "value": value }));
}

fn formula(s: &mut Session, page: u32, id: u32, cell: &str, text: &str) {
    made(s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": cell, "formula": text, "force": true }));
}

/// The parts of the drawing every seed starts from, by their `ID`s.
struct Parts {
    panel: u32,
    garden: u32,
    enclosure: u32,
    breakers: [u32; 2],
    symbol: u32,
    load: u32,
    bed: u32,
    plants: [u32; 3],
}

/// A panel on page 1 (a 12-space enclosure, two single-pole breakers and a double-pole one, a symbol, a load and the directory) and a garden on page 2 (a bed, three carrots with a sowing date
/// and germination days, and the planting key), made as a person makes them.
fn base() -> (Session, Parts) {
    let mut s = session();
    made(&mut s, "file.new", json!({ "units": "us" }));
    made(&mut s, "stencil.open", json!({ "id": CROPS }));
    let panel = s.document().and_then(|d| d.pages.get(0)).map(|p| p.id).expect("a seed: the first page");
    // The middle of space `n` of a 12-space enclosure at (2.3, 4.5): odd spaces on the left, numbered from the top.
    let space = |n: u32| {
        let (left, top) = (2.3 - 1.7, 4.5 + (1.2 + 0.52 * 6.0) / 2.0);
        (left + if n % 2 == 1 { 1.06 } else { 2.34 }, top - (1.06 + 0.52 * f64::from((n - 1) / 2)))
    };
    let master = |name: &str| format!("{EQUIPMENT}.{name}");
    let enclosure = drop_on(&mut s, EQUIPMENT, &master("enclosure-12"), panel, (2.3, 4.5));
    let one = drop_on(&mut s, EQUIPMENT, &master("breaker"), panel, space(1));
    data(&mut s, panel, one, "Circuit", "Kitchen");
    data(&mut s, panel, one, "Load", "Counter");
    let two = drop_on(&mut s, EQUIPMENT, &master("breaker"), panel, space(2));
    data(&mut s, panel, two, "Circuit", "Lights");
    let (a, b) = (space(5), space(7));
    let double = drop_on(&mut s, EQUIPMENT, &master("double-pole-breaker"), panel, (a.0, (a.1 + b.1) / 2.0));
    data(&mut s, panel, double, "Circuit", "Water heater");
    let symbol = drop_on(&mut s, EQUIPMENT, &master("single-pole-symbol"), panel, (6.0, 6.5));
    data(&mut s, panel, symbol, "Circuit", "Kitchen");
    let load = drop_on(&mut s, EQUIPMENT, &master("load"), panel, (6.0, 5.0));
    drop_on(&mut s, EQUIPMENT, &master("panel-directory"), panel, (8.4, 4.5));

    let garden = id_of(&made(&mut s, "page.add", json!({ "name": "Garden" })));
    made(&mut s, "page.scale", json!({ "page": garden, "paper": 1, "paper_unit": "in", "drawing": 1, "drawing_unit": "ft" }));
    let bed = drop_on(&mut s, PLANNING, &format!("{PLANNING}.raised-bed"), garden, (4.0, 4.0));
    let plants = [3.5, 4.0, 4.5].map(|x| drop_on(&mut s, CROPS, "Carrot", garden, (x, 4.0)));
    data(&mut s, garden, plants[0], "Sown", "2027-05-01");
    data(&mut s, garden, plants[0], "GermMin", "7");
    data(&mut s, garden, plants[0], "GermMax", "10");
    drop_on(&mut s, PLANNING, &format!("{PLANNING}.planting-key"), garden, (8.0, 6.0));
    (s, Parts { panel, garden, enclosure, breakers: [one, two], symbol, load, bed, plants })
}

/// A part whose name, circuit and length are formulas that read the very cell they are in.
fn names_itself(s: &mut Session, p: &Parts) {
    let own = |s: &mut Session, page: u32, id: u32, row: &str| formula(s, page, id, &format!("Prop.{row}.Value"), &format!("Sheet.{id}!Prop.{row}"));
    own(s, p.garden, p.plants[0], "Variety");
    own(s, p.garden, p.bed, "BedLength");
    own(s, p.panel, p.breakers[0], "Circuit");
    own(s, p.panel, p.symbol, "Circuit");
}

/// A plant, a breaker and a symbol whose names are a million characters: the symbol reads the breaker's, so that the two are one circuit.
fn million_names(s: &mut Session, p: &Parts) {
    formula(s, p.garden, p.plants[0], "Prop.Variety.Value", "REPT(\"n\",1000000)");
    formula(s, p.panel, p.breakers[0], "Prop.Circuit.Value", "REPT(\"c\",1000000)");
    let circuit = format!("Sheet.{}!Prop.Circuit", p.breakers[0]);
    formula(s, p.panel, p.symbol, "Prop.Circuit.Value", &circuit);
}

/// Widths that read themselves, each other, a shape that is not there and a shape of another page.
fn widths(s: &mut Session, p: &Parts) {
    let [a, b, c] = p.plants;
    formula(s, p.garden, a, "Width", "Width*2");
    formula(s, p.garden, b, "Width", &format!("Sheet.{c}!Width"));
    formula(s, p.garden, c, "Width", &format!("Sheet.{b}!Width"));
    formula(s, p.garden, p.bed, "Width", "Sheet.999999!Width");
    formula(s, p.panel, p.breakers[0], "Width", &format!("Pages[Garden]!Sheet.{a}!Width"));
    formula(s, p.panel, p.breakers[1], "Width", "Width*2");
    formula(s, p.panel, p.symbol, "Width", &format!("Sheet.{}!Width", p.breakers[0]));
    formula(s, p.panel, p.enclosure, "Width", "Width+1");
}

/// Four plants of one variety that hold another spacing, sowing date, germination days, block and name's spelling, and two breakers of one circuit that name another load. The rules share the
/// data of a variety, so the plants are made as the sixty-sixth variety of the page, past the sixty-four they read, and the sixty-four before them (plants with no name) are then deleted.
fn disagreeing(s: &mut Session, p: &Parts) {
    let fillers: Vec<u32> = (0..garden::MAX_VARIETIES)
        .map(|k| {
            let x = u32::try_from(k % 16).expect("a seed: a column");
            let y = u32::try_from(k / 16).expect("a seed: a row");
            let id = drop_on(s, CROPS, "Carrot", p.garden, (0.5 + 0.2 * f64::from(x), 0.5 + 0.2 * f64::from(y)));
            data(s, p.garden, id, "Variety", "");
            id
        })
        .collect();
    let beets = [
        ("Beet", "4 in", "2027-04-01", "3", "5"),
        ("beet", "7 in", "2027-05-02", "4", "9"),
        (" BEET ", "10 in", "2027-06-03", "8", "20"),
        ("Beet ", "13 in", "2027-07-04", "2", "30"),
    ];
    for (n, (name, spacing, sown, least, most)) in (0_u32..).zip(beets) {
        let id = drop_on(s, CROPS, "Carrot", p.garden, (5.0 + 0.3 * f64::from(n), 2.0));
        data(s, p.garden, id, "Variety", name);
        for (row, value) in [("Spacing", spacing), ("Sown", sown), ("GermMin", least), ("GermMax", most)] {
            data(s, p.garden, id, row, value);
        }
        // Blocks that overlap and rows that say nothing true.
        formula(s, p.garden, id, "User.Block.Value", if n < 2 { "5" } else { "7" });
        formula(s, p.garden, id, "User.BlockRow.Value", &n.to_string());
    }
    made(s, "shape.delete", json!({ "ids": fillers, "page": p.garden }));
    data(s, p.panel, p.breakers[1], "Circuit", "Kitchen");
    data(s, p.panel, p.breakers[1], "Load", "Oven");
}

/// The plan byte that names `id` of `page` among the drawing's shapes.
fn byte_of(s: &Session, page: u32, id: u32) -> u8 {
    let at = candidates(s).iter().position(|c| c.page == page && c.id == id).expect("a seed: the shape is a candidate");
    u8::try_from(at + 1).expect("a seed: few shapes")
}

/// The index of the row `row` of the shape, as the plan's byte names it.
fn row_byte(s: &mut Session, page: u32, id: u32, row: &str) -> u8 {
    let rows = rows_of(s, Candidate { page, id, part: true });
    let at = rows.iter().position(|r| r.eq_ignore_ascii_case(row)).unwrap_or_else(|| panic!("a seed: no row {row} in {rows:?}"));
    u8::try_from(at).expect("a seed: few rows")
}

/// The drawing of the kind `KINDS[kind]` (wrapped) saved as `extension`, made with the program's own commands, with the plans that reach its panel and its garden.
pub fn seed(kind: usize, extension: &str) -> Seed {
    let on = memfs::active();
    memfs::use_on_this_thread(true);
    let (mut s, p) = base();
    match kind % KINDS.len() {
        0 => names_itself(&mut s, &p),
        1 => million_names(&mut s, &p),
        2 => widths(&mut s, &p),
        _ => disagreeing(&mut s, &p),
    }
    let value = |text: &str| u8::try_from(VALUES.iter().position(|v| *v == text).expect("a value of the table")).expect("a short table");
    let [plant, second, third] = p.plants;
    let (breaker, row) = (byte_of(&s, p.panel, p.breakers[0]), row_byte(&mut s, p.panel, p.breakers[0], "Circuit"));
    let panel = [breaker, 2, breaker, row, value("Kitchen"), breaker, byte_of(&s, p.panel, p.load)];
    let (first, spacing) = (byte_of(&s, p.garden, plant), row_byte(&mut s, p.garden, plant, "Spacing"));
    let garden = [first, 0, first, spacing, value("9 in"), byte_of(&s, p.garden, second), byte_of(&s, p.garden, third)];
    let path = format!("/garden-panel-follow/seed.{extension}");
    s.execute("file.save_as", &json!({ "path": path })).unwrap_or_else(|e| panic!("a seed: {} as {extension}: {e}", KINDS[kind % KINDS.len()]));
    let drawing = memfs::take(Path::new(&path)).expect("a seed: the file that was saved");
    memfs::use_on_this_thread(on);
    Seed { drawing, panel, garden }
}
