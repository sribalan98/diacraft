//! What reached a changed shape of one level.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_formula::Qualifier;

use crate::draw::remap::may_name_by_id;

/// What reached a changed shape of one level.
#[derive(Default)]
pub(super) struct Level {
    /// By name alone, and so by a whole name `<name>.<number>`: each old name that reached a changed shape, and the name and the `ID` the shape has now.
    pub(super) first: HashMap<Arc<str>, (Arc<str>, u32)>,
    /// By name and `ID`: a changed shape's old name and old `ID`, and the name and the `ID` it has now.
    pub(super) by_id: HashMap<(Arc<str>, u32), (Arc<str>, u32)>,
    /// The names `<old name>.<old ID>` of changed shapes that were the whole name of a shape the change left alone, before any changed one: `<name>.<ID>!` read that shape.
    pub(super) others: HashSet<Arc<str>>,
    /// For each name a rewritten qualifier may be written with, the `ID` after the change of the first shape that holds it then.
    pub(super) after: HashMap<Arc<str>, u32>,
    /// By the master's stem and the `ID`: each changed shape that has no name of its own and that `<stem>.<ID>` reached, and the `ID` it has now.
    pub(super) instances: HashMap<(Arc<str>, u32), u32>,
    /// Whether a changed shape has another name than it had, and whether one has another `ID`: noted as each is added.
    pub(super) renames: bool,
    pub(super) renumbers: bool,
    /// A changed shape is named by `Sheet.<ID>`, whatever its name (a person's rename).
    pub(super) by_sheet_id: bool,
    /// Whole names that read another shape before the change and that a changed shape takes: the `ID` of the shape each read.
    pub(super) captured: HashMap<Arc<str>, u32>,
}

/// A changed shape as a qualifier read it before the change.
pub(super) struct Read<'l> {
    /// The name it was read by: the shape's name, which is the whole of a `<name>.<number>` that is one.
    pub(super) by: String,
    /// The `ID` the qualifier gave after the name, where the shape was read by both.
    pub(super) was: Option<u32>,
    /// The name the shape has now (`None` for one with no name of its own) and the `ID` it has now.
    pub(super) now: Option<&'l Arc<str>>,
    pub(super) new: u32,
}

impl Level {
    /// Adds a changed shape: its old name and `ID`, the ones it has now, and whether its old name alone reached it.
    pub(super) fn add(&mut self, old: Arc<str>, was: u32, now: Arc<str>, id: u32, alone: bool) {
        self.renames |= old != now;
        self.renumbers |= was != id;
        if alone {
            self.first.insert(Arc::clone(&old), (Arc::clone(&now), id));
        }
        self.by_id.insert((old, was), (now, id));
    }

    /// Adds a changed shape with no name of its own that `<stem>.<ID>` reached: it is named by its new `ID` after the change.
    pub(super) fn add_instance(&mut self, stem: Arc<str>, was: u32, id: u32) {
        self.renumbers = true;
        self.instances.entry((stem, was)).or_insert(id);
    }

    /// Whether a formula's text may name a changed shape of this level otherwise than by `Sheet.<id>`: a `!` where a name changed, a `<name>.<id>!` where an `ID` did.
    pub(super) fn may_be_named_in(&self, source: &str) -> bool {
        (self.renames && source.contains('!')) || (self.renumbers && may_name_by_id(source))
    }

    /// Whether a formula's qualifier names a shape of `ID` that changed here, by name or by name and `ID`.
    pub(super) fn reaches(&self, qualifier: &Qualifier) -> bool {
        self.read(qualifier).is_some()
    }

    /// The changed shape a formula's qualifier read before the change, as the calculation reads a name (`refs.rs` `peer_place`, with the qualifier's name from
    /// `diacraft_calc::shape_name_of`): `None` when it read none. **The three steps of R67**, each after the one before: the shape whose whole name it is, whatever its `ID`; the
    /// shape named what stands before the last point whose `ID` is the digits after it; the instance with no name of its own whose master's stem and `ID` they are.
    pub(super) fn read<'l>(&'l self, qualifier: &Qualifier) -> Option<Read<'l>> {
        let Qualifier::Path(segments) = qualifier else { return None };
        let whole = diacraft_calc::shape_name_of(segments)?;
        if let Some((now, new)) = self.first.get(whole.as_str()) {
            return Some(Read { by: whole, was: None, now: Some(now), new: *new });
        }
        if self.others.contains(whole.as_str()) {
            return None;
        }
        let (name, was) = diacraft_calc::name_and_id(&whole)?;
        if let Some((now, new)) = self.by_id.get(&(Arc::from(name), was)) {
            return Some(Read { by: name.to_owned(), was: Some(was), now: Some(now), new: *new });
        }
        let new = *self.instances.get(&(Arc::from(name), was))?;
        Some(Read { by: whole, was: Some(was), now: None, new })
    }

    /// How a formula names the changed shape that is named `now` and numbered `new` after the change: by that name where it reads the shape, else by `Sheet.<ID>`.
    pub(super) fn written(&self, now: &str, new: u32) -> String {
        if self.by_sheet_id || self.after.get(now).is_some_and(|holder| *holder != new) { format!("Sheet.{new}") } else { name_text(now, new) }
    }

    /// The `ID` of the shape a formula's qualifier read before a changed shape took its whole name.
    pub(super) fn captured_by(&self, qualifier: &Qualifier) -> Option<u32> {
        let Qualifier::Path(segments) = qualifier else { return None };
        self.captured.get(diacraft_calc::shape_name_of(segments)?.as_str()).copied()
    }
}

/// Whether a name reads as one part of a qualifier: a letter or `_` and then letters, digits and `_`.
fn plain(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The qualifier that names the shape of the name `name` and `ID` `id`, as a formula writes it before a `!`: the name as it is when it is [`plain`], or is a plain word, a point
/// and digits (which the calculation reads by the whole name first), else in single quotes with each quote doubled. `Sheet.<ID>` where no way of writing the name reads it:
/// `ThePage`, `TheDoc` and `Styles` mean something else, quoted or not, and `Sheet.<number>` reads the shape of that `ID`.
fn name_text(name: &str, id: u32) -> String {
    let dotted = name.rsplit_once('.').filter(|(head, tail)| plain(head) && !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()));
    let taken = ["ThePage", "TheDoc", "Styles"].iter().any(|w| name.eq_ignore_ascii_case(w));
    match dotted {
        Some((head, _)) if head.eq_ignore_ascii_case("Sheet") => format!("Sheet.{id}"),
        _ if taken => format!("Sheet.{id}"),
        Some(_) => name.to_owned(),
        None if plain(name) => name.to_owned(),
        None => format!("'{}'", name.replace('\'', "''")),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/change/change_ids/level/tests.rs"]
mod tests;
