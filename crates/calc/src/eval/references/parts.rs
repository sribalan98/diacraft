//! The names a formula finds a master or a style by (the last of the cross-page work).
//!
//! **The gap.** `Masters[Door]!`, `Styles!Callout!`, `USE("Door")`, `MASTERNAME()` and `NAME()` read the names of the masters and styles. A master or a style that is renamed, added or
//! taken away changes what those find, and no cell is written that a graph holds, so the cells kept the values they had: a formula that named a master a drop had brought stayed `#REF!`,
//! and one that named the old name of a renamed style went on reading it.
//!
//! **What is done.** [`PartNames::between`] compares the lists of masters and styles of two documents, and says which names find another master or style (or none) and which masters and
//! styles have other names. It costs a comparison by pointer where nothing changed. [`readers`] walks the sheets of the drawing for the cells whose formulas read what changed, held or
//! inherited, a step for each `SEARCHED_PER_STEP` (`walk.rs`) bytes searched and a step a node of a formula that may matter, and [`crate::commit_changed_across`] works them out in the one commit
//! ([`crate::Changes::part_names`]). The walk is made only when a name changed.

mod name_change;
mod part_names;
mod qualified_name;
mod uses;
mod walk;

pub use part_names::PartNames;

use name_change::NameChange;
use qualified_name::QualifiedName;
use uses::Uses;
use walk::Walk;

use std::collections::HashMap;
use std::ops::ControlFlow;
use std::sync::Arc;

use crate::eval::Evaluator;
use crate::propagate::affected::Reader;
use crate::propagate::changes::SectionFormulas;
use crate::propagate::pages::Gathered;
use crate::recalc::walk_sheets_until;
use diacraft_doc::{Owner, SheetRef};

/// The names a master or a style has, as far as a formula reads them.
type Names = [Option<Arc<str>>; 3];

/// Which `ID` each name finds, the first of the list that has it, as the evaluator finds it (`names.rs`): `which` says the names of a part that the table is looked up by.
fn found(list: &[(u32, Names)], which: [bool; 3]) -> HashMap<Arc<str>, u32> {
    let mut table: HashMap<Arc<str>, u32> = HashMap::with_capacity(list.len());
    for (id, names) in list {
        for (name, wanted) in names.iter().zip(which) {
            if let (Some(name), true) = (name, wanted) {
                table.entry(Arc::clone(name)).or_insert(*id);
            }
        }
    }
    table
}

/// The words a formula's text holds, in any letter case, if it can read what changed: told by a scan of its bytes, without the tree.
fn words_of(names: &PartNames) -> Vec<&'static [u8]> {
    // A single prefilter word covers the two calls that evaluate another formula at run time.
    let mut out: Vec<&'static [u8]> = vec![b"eval"];
    if !names.masters.is_empty() {
        out.extend([b"masters".as_slice(), b"use", b"theme"]);
    }
    if !names.styles.is_empty() {
        out.push(b"styles");
    }
    if !names.renamed_masters.is_empty() || !names.renamed_styles.is_empty() {
        out.push(b"name");
    }
    out
}

/// Whether `MASTERNAME()` or `NAME()` of `sheet` can read a name that changed: the sheet of such a master or style, a shape of such a master, or a shape of a page that is, or is in, an
/// instance of one.
fn about_a_renamed_part(ev: &mut Evaluator<'_, '_>, names: &PartNames, sheet: &SheetRef) -> bool {
    match sheet {
        SheetRef::Style(id) => names.renamed_styles.contains_key(id),
        SheetRef::Master(id) => names.renamed_masters.contains_key(id),
        SheetRef::Shape(at) => match at.owner {
            Owner::Master(id) => names.renamed_masters.contains_key(&id),
            Owner::Page(_) => {
                if !ev.steps(at.path.len()) {
                    return false;
                }
                (1..=at.path.len()).any(|k| {
                    let above = at.path.get(..k).map(|path| diacraft_doc::ShapeRef { owner: at.owner, path: path.to_vec() });
                    above
                        .and_then(|above| ev.res.shape(&above))
                        .and_then(|shape| shape.master)
                        .is_some_and(|id| names.renamed_masters.contains_key(&id))
                })
            }
        },
        SheetRef::Document | SheetRef::Page(_) => false,
    }
}

/// The cells whose formulas read a name that changed, on every sheet of the drawing, each once and in the order of a walk. The walk ends where the budget or the memory runs out.
pub(crate) fn readers(ev: &mut Evaluator<'_, '_>, names: &PartNames) -> Vec<Reader> {
    let doc = ev.doc;
    let mut walk = Walk {
        names,
        words: words_of(names),
        searched: HashMap::new(),
        qualified: Vec::new(),
        unpaid: 0,
        sheets_left: 0,
        sections: SectionFormulas::default(),
        masters: HashMap::new(),
        styled: false,
    };
    // Whether a style gives a formula that reads the names is found before the walk meets a sheet that takes one from it.
    for style in doc.styles.iter() {
        if !walk.visit_sheet(ev) {
            return Vec::new();
        }
        if !walk.own_formulas(ev, &style.sheet).is_empty() {
            walk.styled = true;
            break;
        }
    }
    let mut gathered = Gathered::default();
    // Exhaustion is reported by the evaluator to the caller; the traversal itself stops here.
    let _ = walk_sheets_until(doc, &mut |sheet, data, addressable| {
        if !walk.visit_sheet(ev) {
            return ControlFlow::Break(());
        }
        // A sheet whose `ID` an earlier one has is not addressable.
        if !addressable {
            return ControlFlow::Continue(());
        }
        let cells = walk.formulas_of(ev, sheet, data);
        if ev.ctx.stats.budget_exhausted {
            return ControlFlow::Break(());
        }
        if cells.is_empty() {
            return ControlFlow::Continue(());
        }
        let uses_master = cells.iter().any(|(_, uses)| uses.uses_master);
        let about = cells.iter().any(|(_, uses)| uses.own_name) && about_a_renamed_part(ev, names, sheet);
        let renamed_any = !names.renamed_masters.is_empty() || !names.renamed_styles.is_empty();
        for (addr, uses) in cells {
            let reads = uses.named
                || uses.uses_master
                || (uses.theme && uses_master)
                || (uses.own_name && about)
                || (renamed_any && (uses.dynamic_name || walk.qualified_changed(ev, sheet, &addr, uses.qualified)));
            if reads && !gathered.add(ev, (sheet.clone(), addr)) {
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
    });
    gathered.into_cells()
}
