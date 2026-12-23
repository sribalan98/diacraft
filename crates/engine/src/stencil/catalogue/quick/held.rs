//! The groups a drawing holds, for the stencils that were set.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::{Entry, MAX_DATA_BYTES, MAX_QUICK_PER_STENCIL, Problem, valid_key};

/// The child of DiaCraft's extension data that holds the choice, and its attribute.
pub(crate) const CHILD: &str = "quick_shapes";
const ATTR: &str = "v";

/// The most stencils the data holds a group for.
pub const MAX_QUICK_STENCILS: usize = 32;

/// The groups a drawing holds, for the stencils that were set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub(super) entries: Vec<Entry>,
}

impl Held {
    /// What `doc` holds (nothing for no drawing). `Err` for data that is there and unreadable.
    pub(crate) fn of(doc: Option<&Document>) -> Result<Held, Problem> {
        let Some(child) = doc.and_then(|d| d.diacraft_child(CHILD)) else { return Ok(Held::default()) };
        let Some(text) = child.attrs.get(ATTR) else { return Err(Problem::Unreadable) };
        Held::read(text)
    }

    /// What the data's text says.
    pub(super) fn read(text: &str) -> Result<Held, Problem> {
        if text.len() > MAX_DATA_BYTES {
            return Err(Problem::Unreadable);
        }
        let value: Value = serde_json::from_str(text).map_err(|_| Problem::Unreadable)?;
        let list = value.as_array().ok_or(Problem::Unreadable)?;
        if list.len() > MAX_QUICK_STENCILS {
            return Err(Problem::Unreadable);
        }
        let mut entries: Vec<Entry> = Vec::with_capacity(list.len());
        for item in list {
            let [kind, stencil, masters] = item.as_array().map(Vec::as_slice).ok_or(Problem::Unreadable)? else {
                return Err(Problem::Unreadable);
            };
            let builtin = match kind.as_str() {
                Some("b") => true,
                Some("f") => false,
                _ => return Err(Problem::Unreadable),
            };
            let stencil = stencil.as_str().filter(|k| valid_key(k)).ok_or(Problem::Unreadable)?;
            let masters = masters.as_array().filter(|m| m.len() <= MAX_QUICK_PER_STENCIL).ok_or(Problem::Unreadable)?;
            let mut keys: Vec<String> = Vec::with_capacity(masters.len());
            for m in masters {
                let key = m.as_str().filter(|k| valid_key(k)).ok_or(Problem::Unreadable)?;
                if !keys.iter().any(|k| k == key) {
                    keys.push(key.to_owned());
                }
            }
            if entries.iter().any(|e| e.builtin == builtin && e.stencil == stencil) {
                return Err(Problem::Unreadable);
            }
            entries.push(Entry { builtin, stencil: stencil.to_owned(), masters: keys });
        }
        Ok(Held { entries })
    }

    /// The data's text: nothing for no entry.
    pub(super) fn text(&self) -> Option<String> {
        if self.entries.is_empty() {
            return None;
        }
        let list: Vec<Value> = self.entries.iter().map(|e| json!([if e.builtin { "b" } else { "f" }, e.stencil, e.masters])).collect();
        Some(Value::Array(list).to_string())
    }

    /// Writes what is held into `doc`: the child is taken out when nothing is held. → whether `doc` changed; `Err` for extension data this build does not change, and for a text
    /// that would not read back as what is held (past [`MAX_DATA_BYTES`], say), which is not written.
    pub fn write(&self, doc: &mut Document) -> Result<bool, Problem> {
        let have = doc.diacraft_child(CHILD).and_then(|c| c.attrs.get(ATTR)).map(str::to_owned);
        let want = self.text();
        if have == want {
            return Ok(false);
        }
        // The text is read back by the reader itself, so every rule it has is met by what is written (one parse of at most `MAX_DATA_BYTES`: a longer text is refused unread).
        if let Some(text) = &want
            && !matches!(Held::read(text), Ok(back) if back == *self)
        {
            return Err(Problem::Unwritable);
        }
        let kept = match &want {
            Some(text) => doc.set_diacraft_child(CHILD, Some(&[(ATTR, text.as_str())])),
            None => doc.set_diacraft_child(CHILD, None),
        };
        if kept { Ok(true) } else { Err(Problem::NotKept) }
    }

    pub(super) fn entry(&self, builtin: bool, stencil: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.builtin == builtin && e.stencil == stencil)
    }

    /// The group for the stencil `key`, made if there is none and with the masters `current` (its default) in it, each once. A key the data cannot hold, the stencil's or one of
    /// `current`, is refused.
    pub(super) fn entry_mut(&mut self, builtin: bool, key: &str, current: Vec<String>) -> Result<&mut Entry, Problem> {
        if !valid_key(key) {
            return Err(Problem::BadKey);
        }
        if let Some(at) = self.entries.iter().position(|e| e.builtin == builtin && e.stencil == key) {
            return self.entries.get_mut(at).ok_or(Problem::Unreadable);
        }
        if self.entries.len() >= MAX_QUICK_STENCILS {
            return Err(Problem::TooManyStencils);
        }
        if current.len() > MAX_QUICK_PER_STENCIL {
            return Err(Problem::TooMany);
        }
        if !current.iter().all(|k| valid_key(k)) {
            return Err(Problem::BadKey);
        }
        let mut masters: Vec<String> = Vec::with_capacity(current.len());
        for k in current {
            if !masters.contains(&k) {
                masters.push(k);
            }
        }
        self.entries.push(Entry { builtin, stencil: key.to_owned(), masters });
        self.entries.last_mut().ok_or(Problem::Unreadable)
    }
}

/// The attributes of the child as they are held, for what undo and redo carry across: see `crate::view`.
pub(crate) fn held_attrs(doc: &Document) -> Option<diacraft_doc::RawAttrs> {
    doc.diacraft_child(CHILD).map(|c| c.attrs.clone())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/catalogue/quick/held/tests.rs"]
mod tests;
