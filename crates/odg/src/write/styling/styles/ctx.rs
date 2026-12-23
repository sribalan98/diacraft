//! What writing the attributes of a properties element needs of the editor, borrowed field by field so that the part's own splicer can be the one written to.

use super::super::stylemap::{Op, Val};
use crate::limits::Limits;
use crate::read::values::names::Ns;
use crate::read::values::units::{LenUnit, length};
use crate::write::markup::emit::Pfx;
use crate::write::markup::lengths::{length_text, same};
use crate::write::markup::scan::Scopes;
use crate::write::splice::Splicer;
use crate::write::splice::attrs::TagEdit;
use crate::write::styling::styles::loext_declaration;
use crate::write::{WriteError, WriteWork};

/// What writing the attributes of a properties element needs of the editor, borrowed field by field so that the part's own splicer can be the
/// one written to.
pub(crate) struct Ctx<'x> {
    pub(crate) scopes: &'x mut Scopes,
    pub(crate) work: &'x mut WriteWork,
    pub(crate) limits: &'x Limits,
    pub(crate) unit: LenUnit,
}

impl Ctx<'_> {
    pub(super) fn charge_one(&mut self) -> Result<(), WriteError> {
        self.work.charge_attribute(self.limits)
    }

    /// Writes `ops` on the tag of a properties element: each attribute in its place and its unit when it is there, added when it is not, taken
    /// out when the op says so and it is there. What it writes is noted in `wrote`.
    pub(crate) fn write_ops(
        &mut self,
        tag: &mut TagEdit<'_>,
        splicer: &mut Splicer<'_>,
        ops: &[Op],
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<(), WriteError> {
        for o in ops {
            let at = tag.find(self.scopes, o.ns, o.local, self.work);
            match (&o.val, at) {
                (Val::Remove, Some(at)) => {
                    self.charge_one()?;
                    tag.remove(splicer, at)?;
                }
                (Val::Remove, None) => {}
                (Val::Text(text), Some(at)) => {
                    if tag.text(at) != *text {
                        self.charge_one()?;
                        tag.set(splicer, at, text)?;
                    }
                    wrote.push((o.ns, o.local));
                }
                (Val::Text(text), None) => {
                    self.charge_one()?;
                    tag.add(splicer, self.scopes, self.work, o.ns, o.local, text)?;
                    wrote.push((o.ns, o.local));
                }
                (Val::Length(inches), held) => {
                    let existing = held.and_then(|at| length(&tag.text(at)).map(|l| (at, l)));
                    let words = WriteError::Unsupported("a length too large to write");
                    match (held, existing) {
                        (Some(_), Some((_, l))) if same(l.inches, *inches) => {}
                        (Some(_), Some((at, l))) => {
                            self.charge_one()?;
                            tag.set(splicer, at, &length_text(*inches, l.unit).ok_or(words)?)?;
                        }
                        // There, and no length: replaced in its place, in the page's unit, and never added twice.
                        (Some(at), None) => {
                            self.charge_one()?;
                            tag.set(splicer, at, &length_text(*inches, self.unit).ok_or(words)?)?;
                        }
                        (None, _) => {
                            self.charge_one()?;
                            let text = length_text(*inches, self.unit).ok_or(words)?;
                            tag.add(splicer, self.scopes, self.work, o.ns, o.local, &text)?;
                        }
                    }
                    wrote.push((o.ns, o.local));
                }
            }
        }
        Ok(())
    }

    /// The attributes `ops` write as text under the prefixes `pfx` gives, the removals left out: ` prefix:local="value"` each.
    pub(crate) fn attributes(&mut self, pfx: &Pfx, ops: &[Op], wrote: &mut Vec<(Ns, &'static str)>) -> Result<String, WriteError> {
        let mut text = String::new();
        for o in ops {
            let value = match &o.val {
                Val::Remove => continue,
                Val::Text(t) => t.clone(),
                Val::Length(inches) => length_text(*inches, self.unit).ok_or(WriteError::Unsupported("a length too large to write"))?,
            };
            self.charge_one()?;
            text.push_str(&pfx.attr(o.ns, o.local, &value));
            wrote.push((o.ns, o.local));
        }
        Ok(text)
    }

    /// The text of a new `style:graphic-properties` element holding what `ops` write and the attributes of the extension in `ext` (its declaration, if the place
    /// binds no prefix to it, and the attributes), put where `scope`'s namespaces are in force.
    pub(super) fn props_element(
        &mut self,
        scope: u32,
        ops: &[Op],
        ext: &(String, String),
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        let pfx = Pfx::of(self.scopes, scope, self.work);
        let attrs = self.attributes(&pfx, ops, wrote)?;
        let loext = loext_declaration(ops);
        Ok(format!("<{}:graphic-properties{}{loext}{}{attrs}{}/>", pfx.style, pfx.declare, ext.0, ext.1))
    }

    /// Makes the attributes of DiaCraft's extension that the writer owns on a properties tag exactly `attrs`, as local names and values: those the tag has that
    /// `attrs` lacks are taken out, those that differ are set, those it lacks are added, and `version` is `1` while any attribute of the extension is on the
    /// tag, and goes with the last. The names the writer does not own (`links`, `filled`, and a newer version's) are left as they are.
    pub(crate) fn write_dia(&mut self, tag: &mut TagEdit<'_>, splicer: &mut Splicer<'_>, attrs: &[(String, String)]) -> Result<(), WriteError> {
        use std::collections::{HashMap, HashSet};
        let held = tag.in_namespace(self.scopes, Ns::Diacraft, self.work);
        // The wanted attributes by name and the names the tag holds, each made once (the first of a name is the one a search finds), so that neither list is
        // searched for each of the other's: the work is the two lists, charged before it is done.
        self.work.charge_steps(held.len().saturating_add(attrs.len()))?;
        let mut wanted: HashMap<&str, &String> = HashMap::new();
        for (l, v) in attrs {
            wanted.entry(l.as_str()).or_insert(v);
        }
        let present: HashSet<&str> = held.iter().map(|(_, l)| l.as_str()).collect();
        let mut foreign = false;
        let mut version_at: Option<usize> = None;
        for (at, local) in &held {
            if local == crate::ext::names::VERSION_ATTR {
                version_at = Some(*at);
            } else if !crate::ext::names::owned(local) {
                foreign = true;
            } else {
                match wanted.get(local.as_str()) {
                    Some(value) => {
                        if tag.text(*at) != **value {
                            self.charge_one()?;
                            tag.set(splicer, *at, value)?;
                        }
                    }
                    None => {
                        self.charge_one()?;
                        tag.remove(splicer, *at)?;
                    }
                }
            }
        }
        let anything = foreign || !attrs.is_empty();
        match (anything, version_at) {
            (true, None) => {
                self.charge_one()?;
                tag.add(splicer, self.scopes, self.work, Ns::Diacraft, crate::ext::names::VERSION_ATTR, crate::ext::names::VERSION)?;
            }
            (false, Some(at)) => {
                self.charge_one()?;
                tag.remove(splicer, at)?;
            }
            _ => {}
        }
        for (local, value) in attrs {
            if !present.contains(local.as_str()) {
                self.charge_one()?;
                tag.add(splicer, self.scopes, self.work, Ns::Diacraft, local, value)?;
            }
        }
        Ok(())
    }
}
