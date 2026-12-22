//! The walk of the XML tree into plain lists ([`Raw`]), one element at a time, each known by its namespace and its local name.
//!
//! Nothing is followed while reading: a reference is kept as the id it names, with whether it names this file, and looked up once everything is read.

mod diagram;
mod documentation;
mod flows;
mod nodes;
mod process;
mod roots;

use std::collections::BTreeSet;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use diacraft_container::xml::El;

use crate::error::Error;
use crate::names::{Names, Space};
use crate::notes::class;
use crate::raw::{Owner, Raw, Ref};
use crate::text::Gathered;

pub(crate) use documentation::Documentation;

/// The elements that draw nothing and hold nothing a person misses.
const PLUMBING: [&str; 27] = [
    "itemDefinition",
    "interface",
    "operation",
    "endPoint",
    "resource",
    "partnerEntity",
    "partnerRole",
    "correlationProperty",
    "relationship",
    "extension",
    "property",
    "ioBinding",
    "inputSet",
    "outputSet",
    "resourceRole",
    "performer",
    "humanPerformer",
    "potentialOwner",
    "auditing",
    "monitoring",
    "correlationKey",
    "correlationSubscription",
    "participantAssociation",
    "messageFlowAssociation",
    "conversationAssociation",
    "incoming",
    "outgoing",
];

pub(crate) struct Reader<'a> {
    names: Names<'a>,
    /// The namespace the file's own elements are named in.
    target: Option<&'a str>,
    raw: Raw<'a>,
    /// The ids more than one element holds.
    repeated: BTreeSet<&'a str>,
    waypoints: usize,
}

impl<'a> Reader<'a> {
    /// Reads the tree under `root`, whose prefixes are all known to stand for something.
    pub(crate) fn read(root: &'a El) -> Result<Raw<'a>, Error> {
        let mut reader =
            Reader { names: Names::default(), target: root.attr("targetNamespace"), raw: Raw::default(), repeated: BTreeSet::new(), waypoints: 0 };
        reader.names.enter(root);
        reader.own(root, Owner::Other);
        reader.definitions(root)?;
        Ok(reader.raw)
    }

    /// Hands each element in `el` to `read` with its namespace, its own declarations in scope.
    fn children(&mut self, el: &'a El, mut read: impl FnMut(&mut Self, Space, &'a El) -> Result<(), Error>) -> Result<(), Error> {
        for child in el.elements() {
            self.names.enter(child);
            let space = self.names.space(child);
            let done = read(self, space, child);
            self.names.leave(child);
            done?;
        }
        Ok(())
    }

    /// [`Reader::children`] for the elements of the model alone. Another program's are told of by their namespace.
    fn parts(&mut self, el: &'a El, mut read: impl FnMut(&mut Self, &'a El) -> Result<(), Error>) -> Result<(), Error> {
        self.children(el, |reader, space, child| if space == Space::Model { read(reader, child) } else { Ok(()) })
    }

    /// Makes `owner` what the id of `el` names, when `el` is the first element with it. → the id, empty when it has none.
    fn own(&mut self, el: &'a El, owner: Owner) -> &'a str {
        let id = el.attr("id").map(str::trim).unwrap_or_default();
        if id.is_empty() {
            return id;
        }
        match self.raw.owners.entry(id) {
            Entry::Vacant(free) => {
                free.insert(owner);
            }
            Entry::Occupied(_) => self.repeat(id),
        }
        id
    }

    /// Counts an id that a later element holds too, once.
    fn repeat(&mut self, id: &'a str) {
        if self.repeated.insert(id) {
            self.raw.notes.add(class::ID_REPEATED, id);
        }
    }

    /// The reference `value`, which the attribute or element `attribute` holds: an id, or a name with a prefix, which names this file's element only when the prefix stands for the file's own
    /// namespace.
    fn reference(&mut self, value: Option<&'a str>, attribute: &'static str) -> Ref<'a> {
        let value = value.map(str::trim).filter(|value| !value.is_empty());
        let id = match value.and_then(|value| value.split_once(':')) {
            Some((prefix, local)) => {
                let space = self.names.binding(prefix);
                (space.is_some() && space == self.target).then_some(local)
            }
            None => value,
        };
        Ref { id, attribute }
    }

    /// The reference the attribute `attribute` of `el` holds, when it is there.
    fn attribute_reference(&mut self, el: &'a El, attribute: &'static str) -> Option<Ref<'a>> {
        el.attr(attribute).map(|value| self.reference(Some(value), attribute))
    }

    /// The reference that is the text of `el`.
    fn text_reference(&mut self, el: &'a El, attribute: &'static str) -> Ref<'a> {
        use diacraft_container::xml::Node;
        let value = el.children.iter().find_map(|child| match child {
            Node::Text(text) | Node::CData(text) if !text.trim().is_empty() => Some(text.as_str()),
            _ => None,
        });
        self.reference(value, attribute)
    }

    /// The text `gathered` for the element called `id`, counted when it was cut.
    fn finish(&mut self, gathered: Gathered, id: &str) -> Arc<str> {
        if gathered.is_cut {
            self.raw.notes.add(class::TEXT_CUT, id);
        }
        gathered.finish()
    }

    /// The attribute `name` of `el` as a text of the element called `id`.
    fn words(&mut self, el: &'a El, name: &str, id: &str) -> Arc<str> {
        let mut gathered = Gathered::new();
        gathered.push(el.attr(name).unwrap_or_default());
        self.finish(gathered, id)
    }

    /// Reads an element that any other may hold. One that no row of the specification reads is counted.
    fn other(&mut self, child: &'a El, documentation: &mut Documentation) {
        let mut owner = Owner::Other;
        match child.local() {
            "documentation" => documentation.add(child),
            "extensionElements" => {}
            "categoryValueRef" => self.raw.notes.add(class::NOT_CARRIED, "categoryValueRef"),
            local if PLUMBING.contains(&local) => {}
            local => {
                self.raw.notes.add(class::ELEMENT_UNSUPPORTED, local);
                owner = Owner::Dropped;
            }
        }
        self.own(child, owner);
    }

    /// Counts an expression of the element called `id` that the drawing has no place for, when it says something.
    fn expression(&mut self, el: &El, id: &str, word: &str) {
        if crate::text::says_something(el) {
            self.raw.notes.add(class::EXPRESSION_NOT_KEPT, &if word.is_empty() { id.to_owned() } else { crate::notes::case(id, word) });
        }
    }
}

/// Whether the attribute `name` of `el` says yes, or `usual` when it says nothing that is one or the other.
fn flag(el: &El, name: &str, usual: bool) -> bool {
    match el.attr(name).map(str::trim) {
        Some("true" | "1") => true,
        Some("false" | "0") => false,
        _ => usual,
    }
}
