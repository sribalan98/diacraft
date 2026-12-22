//! The keys of a file: what its data values are called, what they are of and what type they have.

mod domain;
mod key;

use std::collections::HashMap;
use std::sync::Arc;

use crate::budget::Budget;
use crate::error::Error;
use crate::limits::{MAX_KEYS, MAX_VALUE_BYTES};
use crate::notes::{Notes, class};
use crate::ns::{At, Space};
use crate::value::{Kind, Value, trimmed, typed};

pub(crate) use domain::Domain;
pub(crate) use key::Key;

/// What a key holds beside its texts.
const KEY_BYTES: usize = 256;

/// What the values of a key are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holds {
    Values(Kind),
    /// The look of a node or an edge.
    Looks,
    /// The pictures of the file.
    Pictures,
    /// Something else of the program that draws the looks: it gives nothing and is not counted.
    Private,
}

/// The keys in the order they are declared.
#[derive(Default)]
pub(crate) struct Keys {
    all: Vec<Key>,
    by_id: HashMap<Arc<str>, usize>,
    /// The places of the keys whose default a node takes, and of those an edge takes.
    node_defaults: Vec<usize>,
    edge_defaults: Vec<usize>,
    /// The key whose value is the text of a node with no label, and of an edge.
    node_label: Option<usize>,
    edge_label: Option<usize>,
}

impl Keys {
    /// Reads the keys of `root`, wherever they stand among its children.
    pub(crate) fn read(root: &At<'_>, budget: &mut Budget, notes: &mut Notes) -> Result<Keys, Error> {
        let mut keys = Keys::default();
        for child in root.children() {
            let child = child?;
            if child.space == Space::Graphml && child.name() == "key" {
                keys.add(&child, budget, notes)?;
            }
        }
        keys.node_label = keys.label_key(Domain::Node);
        keys.edge_label = keys.label_key(Domain::Edge);
        Ok(keys)
    }

    fn label_key(&self, domain: Domain) -> Option<usize> {
        ["label", "name"].iter().find_map(|name| self.all.iter().position(|key| key.is_of(domain) && key.is_text_called(name)))
    }

    fn add(&mut self, el: &At<'_>, budget: &mut Budget, notes: &mut Notes) -> Result<(), Error> {
        if self.all.len() >= MAX_KEYS {
            return Err(Error::too_many(MAX_KEYS, "keys"));
        }
        let Some(id) = el.attr("id").filter(|id| !id.is_empty() && !self.by_id.contains_key(*id)) else {
            notes.add(class::KEY_INVALID, el.attr("id").unwrap_or_default());
            return Ok(());
        };
        let domain = match el.attr("for") {
            None => Domain::All,
            Some(name) => Domain::of(name).unwrap_or_else(|| {
                notes.invalid("for", name);
                Domain::All
            }),
        };
        let holds = match el.attr("yfiles.type") {
            Some("nodegraphics" | "edgegraphics") => Holds::Looks,
            Some("resources") => Holds::Pictures,
            Some(_) => Holds::Private,
            None => Holds::Values(el.attr("attr.type").map_or(Kind::Text, |name| {
                Kind::of(name).unwrap_or_else(|| {
                    notes.invalid("attr.type", name);
                    Kind::Text
                })
            })),
        };
        let label = el.attr("attr.name").filter(|name| !name.is_empty()).unwrap_or(id);
        let default = if let Holds::Values(kind) = holds { default(el, (label, kind), notes)? } else { None };
        let held = id.len().saturating_add(label.len()).saturating_add(default.as_ref().map_or(0, Value::bytes));
        budget.charge(KEY_BYTES.saturating_add(held))?;
        let place = self.all.len();
        let key = Key { label: Arc::from(label), domain, holds, default };
        if key.default.is_some() {
            if key.is_of(Domain::Node) {
                self.node_defaults.push(place);
            }
            if key.is_of(Domain::Edge) {
                self.edge_defaults.push(place);
            }
        }
        self.by_id.insert(Arc::from(id), place);
        self.all.push(key);
        Ok(())
    }

    pub(crate) fn find(&self, id: &str) -> Option<(usize, &Key)> {
        let place = *self.by_id.get(id)?;
        Some((place, self.all.get(place)?))
    }

    pub(crate) fn get(&self, place: usize) -> Option<&Key> {
        self.all.get(place)
    }

    pub(crate) fn defaults(&self, domain: Domain) -> &[usize] {
        if domain == Domain::Node { &self.node_defaults } else { &self.edge_defaults }
    }

    pub(crate) fn label_of(&self, domain: Domain) -> Option<usize> {
        if domain == Domain::Node { self.node_label } else { self.edge_label }
    }
}

/// The `default` of key `el`, whose values are called `label` and are of `kind`. One that holds elements is no value.
fn default(el: &At<'_>, (label, kind): (&str, Kind), notes: &mut Notes) -> Result<Option<Value>, Error> {
    for child in el.children() {
        let child = child?;
        if child.space != Space::Graphml || child.name() != "default" {
            continue;
        }
        if child.el.elements().next().is_some() {
            notes.add(class::DATA_STRUCTURED, label);
            return Ok(None);
        }
        return Ok(Some(value(&child, (label, kind), notes)));
    }
    Ok(None)
}

/// The value `el` holds, which is called `label` and is of `kind`: cut at the most a value holds, and counted when it is none of its type.
pub(crate) fn value(el: &At<'_>, (label, kind): (&str, Kind), notes: &mut Notes) -> Value {
    let (text, cut) = crate::text::joined(el.el, MAX_VALUE_BYTES);
    if cut {
        notes.add(class::DATA_CUT, label);
    }
    let (value, is_one) = typed(kind, Arc::from(text));
    if let (Value::Text(text), false) = (&value, is_one) {
        notes.invalid(label, trimmed(text));
    }
    value
}
