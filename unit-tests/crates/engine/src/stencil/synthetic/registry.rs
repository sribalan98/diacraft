//! A family of the tests' own: three stencils that say everything a family can say, installed beside the shipped ones, so that the registration is driven through the commands a
//! person and a program use. **Compiled only with the `test-support` feature.** Its series are far past every band of a family (`family.rs`), and no shipped stencil meets them.
//!
//! * [`ONE`] (`syn-reg`, series 60,000): a hidden master first; a master with Shape Data, menu rows, `User` rows, a layer and **one observed size** ([`OBSERVED`]); one with a US and a metric size
//!   ([`VARIANTS`]); a connector with both lengths ([`LINE`]); a master the finisher makes a group ([`GROUP`]), one it fills past the caps ([`CAPS`]) and one it writes a formula on
//!   ([`FINISHED`]); and ids of 67, 69 and 128 bytes ([`long_id`]).
//! * [`TWO`] (`syn-reg-two`, series 60,001): under Flowchart and under Business > Business Process; it lists its own master and two of the first stencil's, one with a context; an explicit empty
//!   default of Quick Shapes.
//! * [`THREE`] (`syn-reg-three`, series 60,002): a hidden master, a connector and five shapes, and no default of its own.

use std::sync::Arc;

use diacraft_doc::{Cell, Links, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use super::super::catalogue::Catalogue;
use super::super::dress::{Dress, FieldDef, FieldKind, More};
use super::super::family::{Alias, Context, FAMILIES, Family, Member};
use super::super::kit::SIDES;
use super::super::look::ConnectorLook;
use super::super::meta::{ActionRow, Catalog, Points, Size, Sizes, Units, UserRow, UserValue, mm};
use super::super::{MasterSpec, Outline, StencilSpec, number_text, plain, put, tree};
use super::{Installed, hold, leak};
use crate::draw::actions::{Behaviour, Dialog, Local};

/// The first stencil.
pub const ONE: &str = "syn-reg";
/// The second stencil.
pub const TWO: &str = "syn-reg-two";
/// The third stencil.
pub const THREE: &str = "syn-reg-three";
/// The master with one observed size.
pub const OBSERVED: &str = "syn-reg.observed";
/// The master with a US and a metric size.
pub const VARIANTS: &str = "syn-reg.variants";
/// The connector with a US and a metric length.
pub const LINE: &str = "syn-reg.line";
/// The hidden master of the first stencil.
pub const HIDDEN: &str = "syn-reg.hidden";
/// The master the finisher gives two members.
pub const GROUP: &str = "syn-reg.group";
/// The master the finisher fills past the caps.
pub const CAPS: &str = "syn-reg.caps";
/// The master the finisher writes a formula on.
pub const FINISHED: &str = "syn-reg.finished";
/// The own master of the second stencil.
pub const OWN: &str = "syn-reg-two.own";
/// A former title of the first stencil, which a command takes and no listing says.
pub const FORMER_TITLE: &str = "Old Registry Title - Brand 2013";
/// A title two stencils are given, which names neither.
pub const TWIN_TITLE: &str = "Twin Registry Title";
/// The search word of [`OBSERVED`] in the family's table.
pub const WORD: &str = "zebrawords";

/// The lengths of the long ids the first stencil holds: two workflow ids of the published list, and the most a key may be.
pub const LONG_IDS: [usize; 3] = [67, 69, 128];

const SERIES: [u16; 3] = [60_000, 60_001, 60_002];

static FIELDS: [FieldDef; 2] = [
    FieldDef { row: "Cost", label: "Cost", kind: FieldKind::Currency, value: "", prompt: "" },
    FieldDef { row: "Owner", label: "Owner", kind: FieldKind::String, value: "", prompt: "" },
];

static DRESS: Dress = Dress { obj_type: Some(1), data: &FIELDS, ..Dress::NONE };
static DRESSED: More = More { dress: Some(&DRESS), hidden: false, brings: &[] };
static HIDDEN_MORE: More = More { hidden: true, ..More::NONE };

static ACTIONS: [ActionRow; 5] = [
    ActionRow::new("Properties", "%Properties").runs("DOCMD(1312)"),
    ActionRow::new("Secret", "Hidden item").runs("DOCMD(1312)").hidden(),
    ActionRow::new("Greyed", "Greyed item").disabled(),
    ActionRow::new("Restore", "Restore size").runs("DOCMD(1312)").hidden_when("Width=User.DefaultWidth"),
    ActionRow::new("Ticked", "Ticked item").checked().hidden().does(Behaviour::Toggle { cell: Local::User("Note") }),
];

static USERS: [UserRow; 4] = [
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "Note", value: UserValue::Text("drawn") },
    UserRow { name: "Twice", value: UserValue::Formula("Width*2") },
];

static OBSERVED_CATALOG: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &FIELDS,
    actions: &ACTIONS,
    user: &USERS,
    layers: &["Flowchart"],
    unknown: &["the US size"],
    on_drop: Some(Dialog::LineEnds),
    ..Catalog::NONE
};

static VARIANT_CATALOG: Catalog =
    Catalog { sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(30.0, 20.0) }, ..Catalog::NONE };

/// The default size rows alone, for the masters whose drop takes another path (a connector, a group).
static DEFAULT_SIZE: [UserRow; 2] =
    [UserRow { name: "DefaultWidth", value: UserValue::Width }, UserRow { name: "DefaultHeight", value: UserValue::Height }];

static LINE_CATALOG: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.0 }, metric: mm(40.0, 0.0) },
    user: &DEFAULT_SIZE,
    layers: &[],
    points: Points::Observed(0),
    ..Catalog::NONE
};

static GROUP_CATALOG: Catalog =
    Catalog { sizes: Sizes::Variants { us: Size { width: 2.0, height: 1.0 }, metric: mm(60.0, 30.0) }, user: &DEFAULT_SIZE, ..Catalog::NONE };

/// What the second stencil says of the connector: its own layer and observed length, and the cells a drop from it writes.
static LINE_CONTEXT: Context =
    Context { layers: Some(&["Connector"]), sizes: Some(Sizes::Observed { us: None, metric: Some(mm(19.0, 0.0)) }), instance: Some(line_instance) };

static QUICK_ONE: [&str; 5] = [VARIANTS, OBSERVED, LINE, HIDDEN, "syn-reg.none"];
static ALSO_TWO: [&super::super::Folder; 1] = [&tree::BUSINESS_PROCESS];
static MEMBERS_TWO: [Member; 3] = [Member::with(LINE, &LINE_CONTEXT), Member::of(OWN), Member::of(OBSERVED)];

/// An id of the first stencil of exactly `bytes` bytes (past the 64 the lookups once took), which ends in the number of its length.
pub fn long_id(bytes: usize) -> String {
    let tail = format!("-{bytes}");
    let head = "syn-reg.long";
    let fill = "x".repeat(bytes.saturating_sub(head.len() + tail.len()));
    format!("{head}{fill}{tail}")
}

/// The instance of the connector dropped from the second stencil: a heavier line, and a length of 19 mm.
fn line_instance(_: &MasterSpec, units: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(&mut sheet.cells, "LineWeight", Cell::constant(Value::from_text(&number_text(0.75 / 72.0))).with_unit("IN"));
    put(&mut sheet.cells, "LockHeight", plain(1.0));
    if units == Units::Metric {
        let begin = sheet.cells.get(&diacraft_doc::CellName::new("BeginX")).and_then(|c| c.value.as_ref()).and_then(Value::number);
        if let Some(begin) = begin {
            put(&mut sheet.cells, "EndX", super::super::meta::exact_length(begin + 19.0 / 25.4));
        }
    }
}

fn length(formula: &str) -> Cell {
    Cell::with_formula(formula, None).with_unit("IN")
}

/// One member of the group the finisher makes: a square at `at` of the group's width.
fn member(id: u32, at: &str) -> Arc<Shape> {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (cell, formula) in [
        ("PinX", at),
        ("PinY", "Sheet.5!Height*0.5"),
        ("Width", "Sheet.5!Width*0.25"),
        ("Height", "Sheet.5!Height*0.5"),
        ("LocPinX", "Width*0.5"),
        ("LocPinY", "Height*0.5"),
    ] {
        put(&mut sheet.cells, cell, length(formula));
    }
    for cell in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(&mut sheet.cells, cell, plain(0.0));
    }
    let mut section = Section::new("Geometry", Some(0));
    let corners = [("0", "0"), ("Width", "0"), ("Width", "Height"), ("0", "Height"), ("0", "0")];
    for (k, (x, y)) in corners.into_iter().enumerate() {
        let ix = u32::try_from(k + 1).unwrap_or(u32::MAX);
        let kind = if k == 0 { "MoveTo" } else { "LineTo" };
        section.append_row(Arc::new(row(ix, kind, &[("X", x), ("Y", y)])));
    }
    sheet.sections.push(Arc::new(section));
    Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(id) })
}

fn row(ix: u32, kind: &str, cells: &[(&str, &str)]) -> Row {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, formula) in cells {
        put(&mut row.cells, name, length(formula));
    }
    row
}

/// The finisher of the family: a group of two for [`GROUP`], 70 `Geometry` sections of 20 rows for [`CAPS`], and a `User` row that says the units and a formula for [`FINISHED`].
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if spec.id == GROUP {
        shape.kind = ShapeType::Group;
        shape.children = ShapeList::from_vec(vec![member(6, "Sheet.5!Width*0.25"), member(7, "Sheet.5!Width*0.75")]);
    }
    if spec.id == CAPS {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for ix in 1..70_u32 {
            let mut section = Section::new("Geometry", Some(ix));
            for k in 1..=20_u32 {
                section.append_row(Arc::new(row(k, if k == 1 { "MoveTo" } else { "LineTo" }, &[("X", "Width*0.5"), ("Y", "Height*0.5")])));
            }
            sheet.sections.push(Arc::new(section));
        }
    }
    if spec.id == FINISHED {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let mut section = Section::new("User", None);
        let mut said = Row { name: Some(Arc::from("Units")), ..Row::default() };
        put(&mut said.cells, "Value", Cell::constant(Value::from_text(units.word())));
        let mut twice = Row { name: Some(Arc::from("Twice")), ..Row::default() };
        put(&mut twice.cells, "Value", Cell::with_formula("Width*2", None));
        section.append_row(Arc::new(said));
        section.append_row(Arc::new(twice));
        sheet.sections.push(Arc::new(section));
    }
}

fn words(id: &str) -> &'static str {
    if id == OBSERVED { WORD } else { "" }
}

fn box_master(series: u16, at: u16, id: &'static str, name: &'static str, more: &'static More) -> MasterSpec {
    MasterSpec {
        identity: (series, at),
        more,
        id,
        name,
        width: 1.0,
        height: 0.75,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]),
        points: &SIDES,
    }
}

fn line_master(series: u16, at: u16, id: &'static str, name: &'static str) -> MasterSpec {
    MasterSpec {
        identity: (series, at),
        more: &More::NONE,
        id,
        name,
        width: 1.0,
        height: 0.0,
        outline: Outline::Connector(ConnectorLook::DATA_FLOW),
        points: &[],
    }
}

fn masters_one() -> Vec<MasterSpec> {
    let s = SERIES[0];
    let mut masters = vec![
        box_master(s, 1, HIDDEN, "Registry Hidden", &HIDDEN_MORE),
        MasterSpec { width: 25.0 / 25.4, height: 10.0 / 25.4, ..box_master(s, 2, OBSERVED, "Registry Observed", &DRESSED) },
        box_master(s, 3, VARIANTS, "Registry Variants", &More::PLACEABLE),
        line_master(s, 4, LINE, "Registry Line"),
        box_master(s, 5, GROUP, "Registry Group", &More::PLACEABLE),
        box_master(s, 6, CAPS, "Registry Caps", &More::NONE),
        box_master(s, 7, FINISHED, "Registry Finished", &More::NONE),
    ];
    for (k, bytes) in LONG_IDS.into_iter().enumerate() {
        let id = leak(long_id(bytes));
        let name = leak(format!("Registry Long {bytes}"));
        masters.push(box_master(s, 8 + u16::try_from(k).unwrap_or(0), id, name, &More::NONE));
    }
    masters
}

fn masters_three() -> Vec<MasterSpec> {
    let s = SERIES[2];
    let mut masters =
        vec![box_master(s, 1, "syn-reg-three.hidden", "Three Hidden", &HIDDEN_MORE), line_master(s, 2, "syn-reg-three.line", "Three Line")];
    for k in 1..=5_u16 {
        let id = leak(format!("syn-reg-three.box-{k}"));
        masters.push(box_master(s, 2 + k, id, leak(format!("Three Box {k}")), &More::NONE));
    }
    masters
}

fn family() -> &'static Family {
    let one: &'static [MasterSpec] = Box::leak(masters_one().into_boxed_slice());
    let two: &'static [MasterSpec] = Box::leak(Box::new([box_master(SERIES[1], 1, OWN, "Registry Own", &More::NONE)]));
    let three: &'static [MasterSpec] = Box::leak(masters_three().into_boxed_slice());
    let stencils = vec![
        StencilSpec::closed(ONE, "Registry One", &tree::GENERAL, one).quick(&QUICK_ONE),
        StencilSpec::closed(TWO, "Registry Two", &tree::FLOWCHART, two).also(&ALSO_TWO).quick(&[]).members(&MEMBERS_TWO),
        StencilSpec::closed(THREE, "Registry Three", &tree::GENERAL, three),
    ];
    let catalog: Vec<((u16, u16), &'static Catalog)> = vec![
        ((SERIES[0], 2), &OBSERVED_CATALOG),
        ((SERIES[0], 3), &VARIANT_CATALOG),
        ((SERIES[0], 4), &LINE_CATALOG),
        ((SERIES[0], 5), &GROUP_CATALOG),
    ];
    let mut aliases = vec![
        Alias::name("Former Observed", OBSERVED),
        Alias::id("syn-reg.old-id", OBSERVED),
        Alias::name("Moved Line", LINE).in_stencil(TWO),
        Alias::id("syn-reg-two.moved", VARIANTS).in_stencil(TWO),
    ];
    // An imported name past the 64 bytes the lookups once took, held in one stencil.
    aliases.push(Alias::name(leak(long_id(100).replace("long", "import")), OBSERVED).in_stencil(ONE));
    Box::leak(Box::new(Family {
        stencils: Box::leak(stencils.into_boxed_slice()),
        series: &[(ONE, 60_000), (TWO, 60_001), (THREE, 60_002)],
        stencil_aliases: &[(FORMER_TITLE, ONE), (TWIN_TITLE, ONE), (TWIN_TITLE, TWO)],
        catalog: Box::leak(catalog.into_boxed_slice()),
        aliases: Box::leak(aliases.into_boxed_slice()),
        keywords: words,
        finish: Some(finish),
        ..Family::EMPTY
    }))
}

/// The shipped stencils and the shipped families, and then the family above.
fn build() -> &'static Catalogue {
    let family = family();
    let mut stencils: Vec<StencilSpec> = super::super::shipped_stencils().to_vec();
    stencils.extend(family.stencils.iter().copied());
    let mut families: Vec<&'static Family> = FAMILIES.to_vec();
    families.push(family);
    Box::leak(Box::new(Catalogue::with_families(Box::leak(stencils.into_boxed_slice()), Box::leak(families.into_boxed_slice()))))
}

/// For as long as it lives, the engine of the calling thread reads the shipped stencils and the registry's three, which the family above describes. **Make the session after it.**
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: std::cell::Cell<Option<&'static Catalogue>> = const { std::cell::Cell::new(None) };
    }
    hold(&BUILT, build)
}

/// The families the catalogue the calling thread reads is made with, for the tests that hold every family's tables to the rules.
#[cfg(test)]
pub(crate) fn families() -> &'static [&'static Family] {
    super::super::catalogue::current().families()
}
