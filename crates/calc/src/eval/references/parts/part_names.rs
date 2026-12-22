//! The names an edit gave another reading: [`PartNames::between`].

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::Document;

use super::{NameChange, Names, found};

/// The names an edit gave another reading: [`PartNames::between`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartNames {
    /// The names (and `UniqueID`s) that find another master, or none, or find one where none was found.
    pub(super) masters: BTreeSet<Arc<str>>,
    /// The names that find another style, or none, or find one where none was found.
    pub(super) styles: BTreeSet<Arc<str>>,
    /// The `ID`s of the masters whose names changed, and of those added or taken away.
    pub(super) renamed_masters: BTreeMap<u32, NameChange>,
    /// The same for the styles.
    pub(super) renamed_styles: BTreeMap<u32, NameChange>,
}

impl PartNames {
    /// Whether nothing was given another reading.
    pub fn is_empty(&self) -> bool {
        self.masters.is_empty() && self.styles.is_empty() && self.renamed_masters.is_empty() && self.renamed_styles.is_empty()
    }

    /// What `after` gave another reading than `before`: nothing for two documents whose masters and styles are the same ones with the same names, which costs a comparison by pointer of
    /// each (an edit of a master's or a style's cells keeps its names). At most [`diacraft_doc::MAX_MASTERS`] masters and the styles of each are looked at.
    pub fn between(before: &Document, after: &Document) -> PartNames {
        let mut out = PartNames::default();
        let same_masters = before.masters.is_same_list_as(&after.masters)
            || (before.masters.len() == after.masters.len()
                && before
                    .masters
                    .iter()
                    .zip(after.masters.iter())
                    .all(|(a, b)| Arc::ptr_eq(a, b) || (a.id == b.id && a.name == b.name && a.name_u == b.name_u && a.unique_id == b.unique_id)));
        if !same_masters {
            let (was, now): (Vec<_>, Vec<_>) = (masters_of(before).collect(), masters_of(after).collect());
            // `Masters[..]` finds a master by `NameU` or `Name`; a theme's `USE` by `NameU` or `UniqueID`.
            moved(&found(&was, [true, true, false]), &found(&now, [true, true, false]), &mut out.masters);
            moved(&found(&was, [false, true, true]), &found(&now, [false, true, true]), &mut out.masters);
            renamed(&was, &now, &mut out.renamed_masters);
        }
        let same_styles = before.styles.is_same_list_as(&after.styles)
            || (before.styles.len() == after.styles.len()
                && before
                    .styles
                    .iter()
                    .zip(after.styles.iter())
                    .all(|(a, b)| Arc::ptr_eq(a, b) || (a.id == b.id && a.name == b.name && a.name_u == b.name_u)));
        if !same_styles {
            let (was, now): (Vec<_>, Vec<_>) = (styles_of(before).collect(), styles_of(after).collect());
            // `Styles!Name!` finds a style by its `NameU`.
            moved(&found(&was, [false, true, false]), &found(&now, [false, true, false]), &mut out.styles);
            renamed(&was, &now, &mut out.renamed_styles);
        }
        out
    }
}

/// The names of each part of a list, in the order of the list, with its `ID`.
fn masters_of(doc: &Document) -> impl Iterator<Item = (u32, Names)> + '_ {
    doc.masters.iter().map(|m| (m.id, [m.name.clone(), m.name_u.clone(), m.unique_id.clone()]))
}

fn styles_of(doc: &Document) -> impl Iterator<Item = (u32, Names)> + '_ {
    doc.styles.iter().map(|s| (s.id, [s.name.clone(), s.name_u.clone(), None]))
}

/// The names that find another `ID` in one table than in the other, in either.
fn moved(was: &HashMap<Arc<str>, u32>, now: &HashMap<Arc<str>, u32>, out: &mut BTreeSet<Arc<str>>) {
    out.extend(now.iter().filter(|(name, id)| was.get(*name) != Some(*id)).map(|(name, _)| Arc::clone(name)));
    out.extend(was.keys().filter(|name| !now.contains_key(*name)).map(Arc::clone));
}

/// The `ID`s whose names are others in one list than in the other, and those only one of them has. The first part of an `ID` is the one that counts.
fn renamed(was: &[(u32, Names)], now: &[(u32, Names)], out: &mut BTreeMap<u32, NameChange>) {
    let first = |list: &[(u32, Names)]| -> HashMap<u32, Names> {
        let mut by_id: HashMap<u32, Names> = HashMap::with_capacity(list.len());
        for (id, names) in list {
            by_id.entry(*id).or_insert_with(|| names.clone());
        }
        by_id
    };
    let (was, now) = (first(was), first(now));
    for (id, names) in &now {
        let before = was.get(id);
        if before != Some(names) {
            out.insert(*id, NameChange::between(before, Some(names)));
        }
    }
    for (id, names) in &was {
        if !now.contains_key(id) {
            out.insert(*id, NameChange::between(Some(names), None));
        }
    }
}
