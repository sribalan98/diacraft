//! The `data` of an element: the values it holds, with the defaults of the keys it has none for, and the element its look is in.

use std::sync::Arc;

use diacraft_sort::SharedSort as _;

use super::Named;
use crate::budget::Budget;
use crate::error::Error;
use crate::keys::{Domain, Holds, Keys, value};
use crate::label::Label;
use crate::limits::{MAX_ROWS, MAX_VALUE_BYTES};
use crate::notes::{Notes, class};
use crate::ns::{At, Space};
use crate::value::{Kind, Value, trimmed};

/// What the `data` and the `desc` of a node or an edge hold.
pub(super) struct Held<'a> {
    pub(super) values: Vec<Named>,
    /// The text of the key that holds labels.
    pub(super) label: Option<Arc<str>>,
    /// The element that says how it is drawn.
    pub(super) look: Option<At<'a>>,
}

/// What the values of a file are read by.
pub(super) struct Data<'k> {
    pub(super) keys: &'k Keys,
    /// For each key, the element whose own value of it was read last: an element holds one of each.
    seen: Vec<u32>,
    element: u32,
}

impl<'k> Data<'k> {
    pub(super) fn new(keys: &'k Keys) -> Data<'k> {
        Data { keys, seen: Vec::new(), element: 0 }
    }

    /// Goes on to the next element.
    fn next_element(&mut self) {
        self.element = self.element.saturating_add(1);
    }

    /// The key of `data`, when it has one that is of `domain` and that the element has had no value of. Any other is counted.
    fn key(&mut self, data: &At<'_>, domain: Domain, notes: &mut Notes) -> Option<(usize, &'k crate::keys::Key)> {
        let id = data.attr("key").unwrap_or_default();
        let found = self.keys.find(id).filter(|(_, key)| key.is_of(domain)).filter(|(place, _)| {
            if self.seen.len() <= *place {
                self.seen.resize(place.saturating_add(1), 0);
            }
            self.seen.get_mut(*place).is_some_and(|seen| std::mem::replace(seen, self.element) != self.element)
        });
        if found.is_none() {
            notes.add(class::DATA_KEY_UNKNOWN, id);
        }
        found
    }

    /// Reads what the node or edge `el` holds.
    pub(super) fn read<'a>(&mut self, el: &At<'a>, domain: Domain, budget: &mut Budget, notes: &mut Notes) -> Result<Held<'a>, Error> {
        self.next_element();
        let mut own: Vec<(usize, Value)> = Vec::new();
        let mut held = Held { values: Vec::new(), label: None, look: None };
        for child in el.children() {
            let child = child?;
            match child.name() {
                _ if child.space != Space::Graphml => {}
                "desc" => {
                    let value = value(&child, ("desc", Kind::Text), notes);
                    push(&mut held.values, &Arc::from("desc"), value, budget, notes)?;
                }
                "data" => {
                    let Some((place, key)) = self.key(&child, domain, notes) else { continue };
                    match key.holds {
                        Holds::Looks => held.look = child.looks().next().transpose()?,
                        Holds::Pictures | Holds::Private => {}
                        Holds::Values(_) if child.el.elements().next().is_some() => notes.add(class::DATA_STRUCTURED, &key.label),
                        Holds::Values(kind) => own.push((place, value(&child, (&key.label, kind), notes))),
                    }
                }
                _ => {}
            }
        }
        // In the order the keys are declared, each with the element's own value or else the default.
        own.shared_sort_by_key(|(place, _)| *place);
        let mut own = own.into_iter().peekable();
        let label_key = self.keys.label_of(domain);
        let mut defaults = self.keys.defaults(domain).iter().copied().peekable();
        loop {
            let place = match (own.peek().map(|(place, _)| *place), defaults.peek().copied()) {
                (Some(own), Some(default)) => own.min(default),
                (Some(place), None) | (None, Some(place)) => place,
                (None, None) => break,
            };
            defaults.next_if_eq(&place);
            let own = own.next_if(|(own, _)| *own == place).map(|(_, value)| value);
            let Some(key) = self.keys.get(place) else { continue };
            let Some(value) = own.or_else(|| key.default.clone()) else { continue };
            if let (true, Value::Text(text)) = (label_key == Some(place), &value) {
                held.label = Some(Arc::clone(text));
            }
            push(&mut held.values, &key.label, value, budget, notes)?;
        }
        Ok(held)
    }

    /// Counts the `data` of an element that has no shape: each value that is not empty, and the pictures of the file.
    pub(super) fn count_unplaced(&mut self, el: &At<'_>, domain: Domain, notes: &mut Notes) -> Result<(), Error> {
        self.next_element();
        for child in el.children() {
            let child = child?;
            if child.space != Space::Graphml || child.name() != "data" {
                continue;
            }
            let Some((_, key)) = self.key(&child, domain, notes) else { continue };
            match key.holds {
                Holds::Looks | Holds::Private => {}
                Holds::Pictures => {
                    for list in child.looks() {
                        for picture in list?.looks() {
                            if picture?.name() == "Resource" {
                                notes.add(class::IMAGE_DROPPED, "Resource");
                            }
                        }
                    }
                }
                Holds::Values(_) if child.el.elements().next().is_some() => notes.add(class::DATA_STRUCTURED, &key.label),
                Holds::Values(_) => {
                    if !trimmed(&crate::text::joined(child.el, MAX_VALUE_BYTES).0).is_empty() {
                        notes.add(class::DATA_UNPLACED, &key.label);
                    }
                }
            }
        }
        Ok(())
    }
}

/// Adds a value to those of a shape, unless it holds as many as it may.
fn push(values: &mut Vec<Named>, label: &Arc<str>, value: Value, budget: &mut Budget, notes: &mut Notes) -> Result<(), Error> {
    if values.len() >= MAX_ROWS {
        notes.add(class::DATA_CUT, label);
        return Ok(());
    }
    budget.value(value.bytes().saturating_add(label.len()))?;
    values.push(Named { label: Arc::clone(label), value });
    Ok(())
}

/// The label of a node or an edge with no label of its own look: the text of its key, else `otherwise`.
pub(super) fn plain_label(held: &Held<'_>, otherwise: Option<&str>, owner: &str, notes: &mut Notes) -> Option<Label> {
    held.label.as_deref().and_then(|text| Label::plain(text, owner, notes)).or_else(|| Label::plain(otherwise?, owner, notes))
}
