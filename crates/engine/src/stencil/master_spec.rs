//! One master of the stencil.

use std::sync::LazyLock;

use diacraft_doc::{DocError, Document, Master};

use super::catalogue;
use super::index;
use super::records;
use super::scale;
use super::{Co, ConnectorLook, Dress, Identity, MasterError, More, Outline, PartKind, Point, Role, Sizes, TextBox, Units};
use super::{bring, cloud_import, find_same_master, hooks, line_ends, meta, quick, stencils, store, tables_drop_filled, xfunc};

/// The most masters a master brings in a chain (a master that brings another that brings another): a chain past it is left as far as it went.
pub(super) const MAX_BRING_DEPTH: usize = 4;

/// One master of the stencil.
pub struct MasterSpec {
    /// A stable lowercase id, optionally namespaced (`arrows.right`). Accepted by `shape.drop`, as is the name.
    pub id: &'static str,
    pub name: &'static str,
    /// The default size in inches.
    pub width: f64,
    pub height: f64,
    /// The series and the ordinal in it, which make the GUID ([`MasterSpec::guid`]): stable, and independent of display names and catalogue order. The series is the four
    /// hexadecimal digits the GUID holds (0 to 65,535), one for each stencil. The families' tables are keyed by it. A master renewed writes another ordinal ([`MasterSpec::written_identity`]).
    pub(super) identity: (u16, u16),
    pub(super) outline: Outline,
    pub(super) points: &'static [Point],
    /// What the master wears besides its outline: `More::NONE` for the masters of the first seven stencils.
    pub(super) more: &'static More,
}

/// What the table of the built-in masters' `BaseID`s holds of each: the shipped stencil that holds the master (none for a hidden master, a line end), and the master.
type GuidEntry = (Option<&'static str>, &'static MasterSpec);

impl MasterSpec {
    /// The record of the stencil index the descriptor is made of, for a master the program holds no table of.
    pub(super) fn record(&self) -> Option<&'static index::Master> {
        match self.outline {
            Outline::Record(record) => Some(record),
            _ => None,
        }
    }

    /// Whether the master's stencil holds it at a drawing scale (`scale.rs`), so that a listing says its size in drawing units.
    pub(super) fn is_scaled(&self) -> bool {
        match self.record() {
            Some(record) => record.scaled,
            None => scale::of(self, Units::Us).is_some(),
        }
    }

    /// The sizes a source gives that make no variant of the master, where it holds some.
    pub(super) fn observed_sizes(&self) -> Option<Sizes> {
        match self.record() {
            Some(record) => records::observed(record.observed_us, record.observed_metric),
            None => {
                self.catalog().map(|c| c.sizes).filter(|sizes| matches!(sizes, Sizes::Observed { us, metric } if us.is_some() || metric.is_some()))
            }
        }
    }

    /// The line-end numbers and the pattern of a one-dimensional master.
    pub(super) fn ends(&self) -> Option<(u8, u8, u8)> {
        match self.record() {
            Some(record) => record.ends,
            None => self.look().map(|look| look.numbers()),
        }
    }

    /// The connection points this master has.
    pub fn point_count(&self) -> usize {
        match self.record() {
            Some(record) => record.points.len(),
            None => self.points.len(),
        }
    }

    /// The `BaseID` of this master: fixed, so a drawing that already holds the master is found again (a copy keeps its `BaseID`). The `UniqueID` is another
    /// (`MasterSpec::unique_id`). Ours: no spec gives a form.
    /// `{D1AC<series as four hex digits>-0000-4000-8000-<ordinal as twelve>}`: Basic Shapes are `D1AC0001`, Basic
    /// Flowchart `D1AC0002`, each numbered from 1, and the second batch's stencils series 9 to 21 and the hidden line ends 22. A series past 255 is spelt the same way (`D1AC0100` for 256,
    /// up to `D1ACFFFF` for 65,535). A master with a US and a metric size has a `BaseID` for each ([`MasterSpec::guid_for`]).
    /// The ordinal is the one the master writes: for the masters `meta::renewed` lists (the 119, the 21 whose text block or colour
    /// changed, those changed later and Basic Shapes' masters that hold no `ObjType`) it is not the one the descriptor declares
    /// ([`MasterSpec::written_identity`]).
    pub(crate) fn guid(&self) -> String {
        let (series, at) = self.written_identity();
        meta::guid_text(series, 0, at)
    }

    /// Where this master's connection points are, from the lower left corner of its box at its default size: `(x, y)` in inches, in the order of the `Connection` section
    /// (`IX` 0 up). A shape dropped from the master has them there, whatever its place on the page (`shape.drop` gives it the master's size). What the window's drop
    /// preview passes the snap as the new shape's own places ([`crate::snap::dropped_points`]).
    pub fn connection_offsets(&self) -> Vec<(f64, f64)> {
        self.connection_offsets_at(self.width, self.height)
    }

    /// [`MasterSpec::connection_offsets`] for a box of `width` by `height`: the places that follow the size (shares of it) move with it, a fixed distance does not. A drop beyond the
    /// range of eight of the page's drawing scale has the master's size times the ratio.
    pub(super) fn connection_offsets_at(&self, width: f64, height: f64) -> Vec<(f64, f64)> {
        match self.record() {
            Some(record) => {
                let value = |[w, h, min, k, rad, rs]: index::Coordinate| Co { w, h, min, k, rad, rs }.value(width, height);
                record.points.iter().map(|[x, y]| (value(*x), value(*y))).collect()
            }
            None => self.points.iter().map(|p| (p.x.value(width, height), p.y.value(width, height))).collect(),
        }
    }

    /// Whether the master is one-dimensional: a connector, or a figure that is drawn along a line (`Fixed1D`). Its ends glue and it has a width and no height; the AutoConnect strip never
    /// offers it, and it needs no connection point of its own.
    pub fn is_connector(&self) -> bool {
        match self.outline {
            Outline::Record(record) => record.connector,
            _ => matches!(self.outline, Outline::Connector(_) | Outline::Fixed1D { .. }),
        }
    }

    /// Whether the master is a one-dimensional figure that is **not routed** (`Fixed1D`): its geometry is its own and a move of a shape it is glued to stretches it.
    pub fn is_fixed_1d(&self) -> bool {
        match self.outline {
            Outline::Record(record) => record.fixed_1d,
            _ => matches!(self.outline, Outline::Fixed1D { .. }),
        }
    }

    /// The line ends, pattern and route of a one-dimensional master.
    pub(super) fn look(&self) -> Option<&ConnectorLook> {
        match &self.outline {
            Outline::Connector(look) | Outline::Fixed1D { look, .. } => Some(look),
            _ => None,
        }
    }

    /// Whether the window and the listing leave the master out (a hidden line end).
    pub fn is_hidden(&self) -> bool {
        match self.record() {
            Some(record) => record.hidden,
            None => self.more.hidden,
        }
    }

    /// The dress of the master, when it has one.
    pub(super) fn dress(&self) -> Option<&'static Dress> {
        self.more.dress
    }

    /// Whether a drop of this master is put in a structure and is no shape of its outline: a Swimlane is inserted in a list of lanes, a Separator splits a phase (`xfunc.rs`), and BPMN's Pool
    /// and Lane are parts too (their dress says so).
    pub fn is_part(&self) -> bool {
        match self.record() {
            Some(record) => record.part,
            None => xfunc::is_part(self.id) || self.dress().is_some_and(|d| matches!(d.role, Role::Part(_))),
        }
    }

    /// Whether the master is a container (the container role of its dress: a package, a subject): a shape dropped inside it joins it, and the AutoConnect strip passes over it.
    pub(super) fn is_container(&self) -> bool {
        match self.record() {
            Some(record) => record.container,
            None => self.dress().is_some_and(|d| matches!(d.role, Role::Container { .. })),
        }
    }

    /// Whether a drop of this master on a bare page is no one shape of the master: it makes a structure of several shapes (BPMN's Pool: a frame, a list of lanes and a lane; a Swimlane of the
    /// Cross-Functional Flowchart: its frame, lists, lane and phase) or is refused (a Separator, which only splits a phase). The checks that drop a master and look at the one shape it makes
    /// pass it over, and its own tests look at the structure.
    pub fn makes_structure(&self) -> bool {
        match self.record() {
            Some(record) => record.structure,
            None => self.part_kind() == Some(PartKind::Pool) || xfunc::is_part(self.id),
        }
    }

    /// What part of a structure the master is, when its drop is put in one: BPMN's Pool and Lane (their dress says so). The Swimlane and the Separator of the Cross-Functional Flowchart stencil are
    /// parts by their ids (`xfunc::is_part`) and say none here.
    pub(crate) fn part_kind(&self) -> Option<PartKind> {
        hooks::part_kind(self)
    }

    /// Whether the AutoConnect strip may offer this master: it is no connector, no part of a structure, no container, **no shape that no connector joins** (a title or a key: the strip adds
    /// a shape and joins it to the one it came from), and in a stencil that feeds the strip.
    pub(super) fn on_strip(&self) -> bool {
        if let Some(record) = self.record() {
            return record.strip;
        }
        !self.is_connector()
            && !self.is_part()
            && !self.is_container()
            && !self.dress().is_some_and(|d| matches!(d.role, Role::Pointless))
            && stencils().iter().filter(|s| !s.feeds_strip()).all(|s| s.masters.iter().all(|m| m.id != self.id))
    }

    /// Where the text goes.
    pub(super) fn text_box(&self) -> TextBox {
        self.outline.text_box()
    }

    /// Whether the master is a group of members (a class's compartments, a lifeline's head and stem): dropped as a group with its members listed (`group_master`).
    pub fn is_group(&self) -> bool {
        match self.outline {
            Outline::Record(record) => record.group,
            _ => matches!(self.outline, Outline::Group { .. }),
        }
    }
}

impl MasterSpec {
    /// The writes the master makes of a drag of its control row `row` on the page shape `id` by `delta` (the distance asked, in the shape's own frame, in
    /// inches, not held to the row's axes), as one `sheet.set_cells` request (`{writes: [{page, id, cell, formula, force?}]}`); `None` leaves the drag to the generic rule
    /// of `draw::controls`. **The one place a stencil family gives a master a construction of its own**: a family adds its master here, and the window's
    /// gesture and `shape.move_control` reach it unchanged. Silt Chain's Length is the one so far.
    pub(crate) fn control_drag_writes(
        &self,
        doc: &diacraft_doc::Document,
        page: u32,
        id: u32,
        row: &str,
        delta: (f64, f64),
    ) -> Option<serde_json::Value> {
        hooks::control_drag_writes(self, doc, page, id, row, delta)
    }
}

/// Whether a fresh drop of `spec` gives the new shape a solid fill of its own: a link of the Extras with a closed filled body or a piece of the rack's equipment.
pub(crate) fn drops_filled(spec: &MasterSpec) -> bool {
    match spec.record() {
        Some(record) => record.filled,
        None => tables_drop_filled(spec),
    }
}

/// The built-in masters' `BaseID`s (every identity a drawing may hold the master by, [`MasterSpec::identities`], in capitals), each with what [`GuidEntry`] says. One table of the shipped
/// catalogue, made once.
fn guid_table() -> &'static std::collections::HashMap<String, GuidEntry> {
    static TABLE: LazyLock<std::collections::HashMap<String, GuidEntry>> = LazyLock::new(|| {
        let mut table = std::collections::HashMap::new();
        // The first stencil that holds a master names it, which is the stencil it is in when it is in one only.
        catalogue::shipped().each_identity(|guid, stencil, master| {
            table.entry(guid).or_insert((Some(stencil), master));
        });
        for master in line_ends::MASTERS.iter() {
            for guid in master.identities() {
                table.entry(guid.to_ascii_uppercase()).or_insert((None, master));
            }
        }
        table
    });
    &TABLE
}

/// The id of the shipped built-in stencil that holds the master whose identity is `guid` (`MasterSpec::identities`, compared whole, in any case, with white space round it), if one does: what a drawing's masters say about the stencils they came from. A master that is in no stencil
/// (the hidden line ends) is none's. One table, made once (`catalogue`).
pub(crate) fn stencil_of_guid(guid: &str) -> Option<&'static str> {
    by_guid(guid).map(|(stencil, _)| stencil)
}

/// The id of the built-in master whose identity is `guid`, as [`stencil_of_guid`] compares it: what a master of a drawing is, whatever `UniqueID` the drawing gave it.
pub(crate) fn builtin_master_id(guid: &str) -> Option<&'static str> {
    by_guid(guid).map(|(_, spec)| spec.id)
}

/// The shipped stencil and its master that `guid` names, as [`stencil_of_guid`] compares it.
fn by_guid(guid: &str) -> Option<(&'static str, &'static MasterSpec)> {
    // No built-in guid is longer than 38 characters (`{D1AC0001-0000-4000-8000-000000000001}`): a longer text is none of them and is not copied.
    if guid.len() > 64 {
        return None;
    }
    catalogue::current().by_identity(&guid.trim().to_ascii_uppercase())
}

/// Whether `guid` is the `BaseID` of a built-in master, shipped or hidden (compared as [`stencil_of_guid`] does): a master that holds one is a built-in master of some build, whatever `UniqueID`
/// that build gave it, and a copy of it in another drawing is the same master by it alone.
pub(crate) fn is_builtin_guid(guid: &str) -> bool {
    guid.len() <= 64 && guid_table().contains_key(&guid.trim().to_ascii_uppercase())
}

/// A built-in master by its exact id, shipped or hidden: what [`More::brings`] names.
pub(crate) fn find_any(id: &str) -> Option<&'static MasterSpec> {
    catalogue::current().find_exact(id)
}

/// The built-in master the shape `id` of `page` is an instance of, by the identity of the drawing's master (`BaseID`, else `UniqueID`): the shape's own `Master` only, so a
/// member of a group master's instance has none. `None` for any other shape, and for a shape that is not there.
pub(crate) fn builtin_of_shape(doc: &diacraft_doc::Document, page: u32, id: u32) -> Option<&'static MasterSpec> {
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id)?;
    builtin_of_master(doc.master(doc.shape(&at)?.master?)?)
}

/// The built-in master a drawing's master stands for: the one whose identity it holds (`BaseID`, else `UniqueID`), else, for a master another program made,
/// the generic cloud master its name is an import key of (`cloud_import`: read only here, when a drawing's master is looked at).
pub(crate) fn builtin_of_master(master: &diacraft_doc::Master) -> Option<&'static MasterSpec> {
    let by_identity = master.raw.get("BaseID").or(master.unique_id.as_deref()).and_then(by_guid).map(|(_, spec)| spec);
    by_identity.or_else(|| cloud_import::master_of(master))
}

/// The built-in stencil a drawing's master that is no copy of a built-in one opens: the stencil of the generic cloud master its name is an import key of
/// `None` for any other name.
pub(crate) fn stencil_of_imported(master: &diacraft_doc::Master) -> Option<&'static str> {
    cloud_import::master_of(master).and_then(|spec| stencil_of_guid(&spec.guid_for(Units::Us)))
}

/// The master a person or a program means by `key`, in any built-in stencil: its id or its name, in any case, with spaces, hyphens and
/// underscores alike, or an alias. IDs are unique; repeated display names select the first (legacy) master. A key longer than [`quick::MAX_KEY_BYTES`] bytes names none.
pub fn find_master(key: &str) -> Option<&'static MasterSpec> {
    if key.len() > quick::MAX_KEY_BYTES {
        return None;
    }
    catalogue::current().find(&catalogue::simple(key))
}

/// Whether a drop of `spec` on a page of `units` makes a group: a group master, or a master whose family's finisher gives it members. The store answers (`store.rs`).
pub(crate) fn drops_as_group(spec: &MasterSpec, units: Units) -> bool {
    store::drops_as_group(spec, units)
}

/// The `ID` of the master `spec` is in `doc`, copying the master in when the document has none of it, in the size of the units of the drawing's own page ([`Units::of_drawing`]). Whether it has
/// is decided by the one matcher ([`find_same_master`]): a built-in master is known by its fixed `BaseID`, whatever `UniqueID` the drawing's copy holds. The copy this adds keeps
/// its own `UniqueID` (`unique.rs`) unless the first three groups of it are another master's (`bring::unique_id_for`).
/// **The masters it brings** (`More::brings`: a connector's line end) are copied in first, each by the same rule.
/// **The master comes from the store** (`store.rs`): built from the tables, or read from its stencil's file, which can fail.
pub fn ensure_master(doc: &mut Document, spec: &MasterSpec) -> Result<u32, MasterError> {
    let units = Units::of_drawing(Some(doc));
    ensure_master_in(doc, spec, units)
}

/// [`ensure_master`] for a page of `units`: a master with a US and a metric size is the one of those units, and a drawing keeps one of each it was given.
pub fn ensure_master_in(doc: &mut Document, spec: &MasterSpec, units: Units) -> Result<u32, MasterError> {
    ensure_master_within(doc, spec, units, MAX_BRING_DEPTH)
}

fn ensure_master_within(doc: &mut Document, spec: &MasterSpec, units: Units, depth: usize) -> Result<u32, MasterError> {
    // The probe names the master by its `BaseID` alone: the `UniqueID` this build would give it costs the master built to make.
    let mut probe = Master::default();
    probe.raw.push("BaseID", &spec.guid_for(units));
    if let Some(found) = find_same_master(doc, &probe, Identity { unique_is_unique: false, base_is_unique: true }) {
        return Ok(found);
    }
    // What the master needs is had before anything is added, so that a stencil file that cannot be used leaves the drawing as it was.
    store::ready(spec, units)?;
    if depth > 0 {
        for id in store::brings(spec) {
            if let Some(brought) = find_any(id).filter(|m| !std::ptr::eq(*m, spec)) {
                ensure_master_within(doc, brought, units, depth - 1)?;
            }
        }
    }
    let id = doc.masters.iter().map(|m| m.id).max().map_or(Some(1), |highest| highest.checked_add(1)).ok_or(DocError::IdsExhausted)?;
    let mut master = store::master(spec, id, units)?;
    master.unique_id = bring::unique_id_for(doc, master.unique_id.as_deref());
    doc.add_master(master)?;
    Ok(id)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/master_spec/tests.rs"]
mod tests;
