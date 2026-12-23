//! One copy of masters into a document, kept from the first master of it to the last.

use diacraft_doc::{Document, Master};

use super::meter::Meter;
use super::styles::Styles;
use super::{Brought, Identity, MAX_BRING_NODES, MAX_PASTE_NODES, Plan, Refusal, apply, find_same_master, plan, same_guid};

/// One copy of masters into a document: the meter that bounds it, and the styles it has brought, so that a style many of its masters use is read once. After a
/// refusal the copy is over.
pub(crate) struct Copying {
    pub(super) meter: Meter,
    pub(super) styles: Styles,
    /// Whether it is a paste from another drawing, whose caller carries the pictures and the masters named by `USE()`.
    pub(super) carried: bool,
    /// Whether the meter starts again for each master, as for masters a person picked one by one.
    each_anew: bool,
}

impl Copying {
    pub(super) fn new(budget: usize, carried: bool) -> Copying {
        Copying { meter: Meter { used: 0, budget }, styles: Styles::default(), carried, each_anew: false }
    }

    /// Masters copied as a drop brings one ([`super::bring_master`]), all of them together held to [`MAX_BRING_NODES`].
    pub(crate) fn of_masters() -> Copying {
        Copying::new(MAX_BRING_NODES, false)
    }

    /// The masters a person picked to copy, one command for all of them: the styles they share are read once, and each master is held to [`MAX_BRING_NODES`]
    /// as one copied alone is.
    pub(crate) fn of_picked() -> Copying {
        Copying { each_anew: true, ..Copying::of_masters() }
    }

    /// Masters of shapes copied from another drawing, all of them together held to [`MAX_PASTE_NODES`]: a master that shows pictures comes with them, since the caller has
    /// taken out every relationship and given each picture a media of this drawing's own, and the masters it names by `USE()` are the caller's to bring.
    pub(crate) fn of_pasted() -> Copying {
        Copying::new(MAX_PASTE_NODES, true)
    }

    /// [`super::bring_master`] as one of the masters of this copy.
    pub(crate) fn bring(&mut self, doc: &mut Document, from: &Document, position: usize, identity: Identity) -> Result<Brought, Refusal> {
        self.next_master();
        let source = from.masters.get(position).ok_or(Refusal::NoSuchMaster)?;
        if let Some(id) = find_same_master(doc, source, identity) {
            return Ok(Brought { id, ..Brought::default() });
        }
        let plan = plan(doc, from, source, self)?;
        add_planned(doc, source, identity, plan)
    }

    /// [`Copying::bring`] for a copy a person asks for: the master is **always added**, and one the target holds already is not matched. The copy keeps its
    /// `BaseID`, and its `UniqueID` is renewed when the target holds one that starts as it does ([`super::unique_id_for`]), as a copy is.
    pub(crate) fn add(&mut self, doc: &mut Document, from: &Document, position: usize) -> Result<Brought, Refusal> {
        self.next_master();
        let source = from.masters.get(position).ok_or(Refusal::NoSuchMaster)?;
        let plan = plan(doc, from, source, self)?;
        apply(doc, plan)
    }

    fn next_master(&mut self) {
        if self.each_anew {
            self.meter.used = 0;
        }
    }
}

/// The master of `plan` added to `doc`, or the one of `doc` that is exactly it.
fn add_planned(doc: &mut Document, source: &Master, identity: Identity, plan: Plan) -> Result<Brought, Refusal> {
    // A master that its ids do not tell (it has none, or each is on another master of its file too) is the one of the target that is exactly what
    // would be added, among those that share an id with it, or that have none as it has none and are called the same.
    let unidentified = !(identity.unique_is_unique || identity.base_is_unique);
    if unidentified && plan.styles.is_empty() && plan.colours.is_empty() && plan.faces.is_empty() {
        let (unique, base) = (source.unique_id.as_deref(), source.raw.get("BaseID"));
        let candidate = doc.masters.iter().find(|m| {
            let shares = matches!((unique, m.unique_id.as_deref()), (Some(a), Some(b)) if same_guid(a, b))
                || matches!((base, m.raw.get("BaseID")), (Some(a), Some(b)) if same_guid(a, b))
                || (unique.is_none() && base.is_none() && m.unique_id.is_none() && m.raw.get("BaseID").is_none() && m.name_u == source.name_u);
            shares && same_content(m, &plan.master)
        });
        if let Some(m) = candidate {
            return Ok(Brought { id: m.id, notes: plan.notes, ..Brought::default() });
        }
    }
    apply(doc, plan)
}

fn same_content(a: &Master, b: &Master) -> bool {
    a.name == b.name
        && a.name_u == b.name_u
        && a.pattern_flags == b.pattern_flags
        && a.icon == b.icon
        && a.sheet == b.sheet
        && a.shapes == b.shapes
        && a.connects == b.connects
        && a.raw == b.raw
        && a.passthrough == b.passthrough
}
