//! What is known of each of the 290 masters besides its figure (`meta::Catalog`), and the other names a master is found by (`family::Alias`).
//!
//! * **One size** (ours): a master has the one size its spec observed in the metric file (`Sizes::Observed`), so it is one master with one identity on every page. Its connection points are
//!   held at the observed count (`Points::Observed`), its layers are the observed ones (the drop that applies them is the core flowchart task's), and what no source says of it is in words.
//! * The `Actions` and `User` rows are **not** here: the finisher writes them ([`super::build`]), because a row of a classic menu holds `BeginGroup`, and a row of the later notation a tag key,
//!   which the catalogue's row type does not carry.
//! * Our rule: the spec's own id of a master (`workflow-objects/customer`) resolves to it, and the one master DiaCraft renames is also found by the name the
//!   reference gives it, for import mapping and as a search word.

use super::spec::{Def, Kind};
use super::{data, masters};
use crate::stencil::family::Alias;
use crate::stencil::meta::{Catalog, Points, Sizes, mm};

/// The number of masters of the family.
const MASTERS: usize = 290;

/// The master data of each stencil with its series, in the order of the series.
const TABLES: [(u16, &[Def]); 12] = [
    (280, &data::DEPARTMENTS),
    (281, &data::DEPARTMENTS_3D),
    (282, &data::OBJECTS),
    (283, &data::OBJECTS_3D),
    (284, &data::STEPS),
    (285, &data::STEPS_3D),
    (286, &data::ACTIONS),
    (287, &data::ACTIONS_CLASSIC),
    (288, &data::CONDITIONS),
    (289, &data::CONDITIONS_CLASSIC),
    (290, &data::STAGES),
    (291, &data::TERMINATORS),
];

static CATALOGS: [Catalog; MASTERS] = catalogs();

/// The table the family registers.
pub(super) static BY_IDENTITY: [((u16, u16), &Catalog); MASTERS] = by_identity();

/// The aliases the family registers.
pub(super) static ALIASES: [Alias; MASTERS + masters::REFERENCE_NAMES.len()] = aliases();

/// What no source says of a master of `kind`: the specs' `unknown` fields and the parts of the reference master DiaCraft leaves out.
const fn unknown(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Picture(_) => &[
            "US file's size and master",
            "what dragging the Reposition Text handle does",
            "double-click and link behaviour",
            "theme colours the reference uses",
            "User.ConnGap of the reference master is not carried",
        ],
        Kind::Relief(_) => &[
            "US file's size and master",
            "what dragging the Reposition Text handle does",
            "double-click and link behaviour",
            "theme colours the reference uses",
            "the reference's skin colour cell is not carried",
        ],
        Kind::Action(_) | Kind::Condition => &[
            "US file's size and master",
            "double-click and link behaviour",
            "theme colours the reference uses",
            "effects of the menu rows",
            "the reference's workflow User rows and action tag are left out",
        ],
        Kind::ClassicAction(_) | Kind::ClassicCondition | Kind::Terminator(_) => &[
            "US file's size and master",
            "text block of the reference's member",
            "double-click and link behaviour",
            "theme colours the reference uses",
            "the reference's workflow User rows are left out",
        ],
        Kind::Frame(_) | Kind::SimpleStage | Kind::Parallel(_) | Kind::Start | Kind::Endpoint(_) | Kind::Compound => &[
            "US file's size and master",
            "what dragging a control handle does",
            "double-click and link behaviour",
            "text block of the reference's heading member",
            "effects of the menu rows",
            "the reference's workflow User rows and action tag are left out",
        ],
        Kind::Connector => &[
            "US file's size and master",
            "drop direction of the line: DiaCraft drops it level at the observed length",
            "double-click and link behaviour",
        ],
    }
}

/// What is known of the master `def` describes.
#[expect(clippy::cast_possible_truncation, reason = "a workflow master's points table holds at most four points, exact in u16")]
const fn catalog(def: &Def) -> Catalog {
    Catalog {
        sizes: Sizes::Observed { us: None, metric: Some(mm(def.mm.0, def.mm.1)) },
        layers: def.layers,
        points: Points::Observed(def.points.len() as u16),
        unknown: unknown(def.kind),
        ..Catalog::NONE
    }
}

/// The catalogue of every master, in the order of [`TABLES`].
const fn catalogs() -> [Catalog; MASTERS] {
    let mut out = [const { Catalog::NONE }; MASTERS];
    let (mut table, mut at) = (0, 0);
    while table < TABLES.len() {
        let defs = TABLES[table].1;
        let mut n = 0;
        while n < defs.len() {
            out[at] = catalog(&defs[n]);
            n += 1;
            at += 1;
        }
        table += 1;
    }
    out
}

/// Each master's identity with its catalogue.
const fn by_identity() -> [((u16, u16), &'static Catalog); MASTERS] {
    let mut out: [((u16, u16), &'static Catalog); MASTERS] = [((0, 0), &Catalog::NONE); MASTERS];
    let (mut table, mut at) = (0, 0);
    while table < TABLES.len() {
        let (series, defs) = TABLES[table];
        let mut n = 0;
        while n < defs.len() {
            out[at] = ((series, defs[n].at), &CATALOGS[at]);
            n += 1;
            at += 1;
        }
        table += 1;
    }
    out
}

/// The other names: the spec's own id of each master, then the reference names that differ for a licence reason.
const fn aliases() -> [Alias; MASTERS + masters::REFERENCE_NAMES.len()] {
    let mut out = [Alias::id("", ""); MASTERS + masters::REFERENCE_NAMES.len()];
    let mut at = 0;
    while at < masters::SLASH_IDS.len() {
        let (_, slash, id) = masters::SLASH_IDS[at];
        out[at] = Alias::id(slash, id);
        at += 1;
    }
    let mut n = 0;
    while n < masters::REFERENCE_NAMES.len() {
        let (_, name, id) = masters::REFERENCE_NAMES[n];
        out[at] = Alias::name(name, id);
        at += 1;
        n += 1;
    }
    out
}
