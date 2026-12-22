//! A flowchart while it is read: what its statements say, before it is known which names are subgraphs and what each class is.
//!
//! [`Draft::finish`] settles that once the whole text is read: a subgraph may be named before it is opened, a class used before it is defined, and only the last label of a node counts.

mod draft_node;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::arrow::{Mark, Stroke};
use crate::chart::{Flowchart, Link};
use crate::header::Direction;
use crate::label::Written;
use crate::limits::MAX_LINKS;
use crate::notes::{Notes, class};
use crate::style::Style;

pub(crate) use draft_node::DraftNode;

/// The class that every node has.
const EVERY_NODE: &str = "default";

pub(crate) struct DraftLink {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) stroke: Stroke,
    pub(crate) begin: Option<Mark>,
    pub(crate) end: Option<Mark>,
    /// The place of its label in [`Draft::labels`].
    pub(crate) label: Option<usize>,
    pub(crate) style: Style,
}

/// A class given to what `to` names: a node, a link or a subgraph.
pub(crate) struct Attachment<'a> {
    pub(crate) to: &'a str,
    pub(crate) class: &'a str,
}

#[derive(Default)]
pub(crate) struct Draft<'a> {
    pub(crate) nodes: Vec<DraftNode<'a>>,
    pub(crate) by_id: HashMap<&'a str, usize>,
    pub(crate) links: Vec<DraftLink>,
    /// The labels of links. The links that one statement makes between several nodes share theirs.
    pub(crate) labels: Vec<Written<'a>>,
    /// The links that have an id of their own.
    pub(crate) link_ids: HashMap<&'a str, usize>,
    /// The ids of the subgraphs.
    pub(crate) subgraphs: HashSet<&'a str>,
    pub(crate) classes: Vec<Style>,
    pub(crate) class_places: HashMap<&'a str, usize>,
    pub(crate) attachments: Vec<Attachment<'a>>,
    /// The style every link has.
    pub(crate) every_link: Style,
    pub(crate) title: Option<Written<'a>>,
    pub(crate) description: Option<Written<'a>>,
    pub(crate) notes: Notes,
}

impl<'a> Draft<'a> {
    /// The flowchart the draft is of.
    pub(crate) fn finish(mut self, direction: Direction) -> Flowchart {
        let (of_nodes, of_links) = self.attached();
        let mut styles = std::mem::take(&mut self.classes);
        let mut notes = std::mem::take(&mut self.notes);
        let mut nodes = Vec::with_capacity(self.nodes.len());
        // A name that is a subgraph's is the subgraph wherever it stands, and no node has it.
        let mut places = Vec::with_capacity(self.nodes.len());
        for (node, mut given) in self.nodes.iter_mut().zip(of_nodes) {
            let is_node = !self.subgraphs.contains(node.id);
            places.push(is_node.then_some(nodes.len()));
            if is_node {
                add_own(&mut styles, std::mem::take(&mut node.style), &mut given);
                nodes.push(node.finish(given, &mut notes));
            }
        }
        let mut every_link = Vec::new();
        add_own(&mut styles, self.every_link, &mut every_link);
        let mut labels: Vec<Option<Arc<str>>> = vec![None; self.labels.len()];
        let mut links = Vec::with_capacity(self.links.len());
        for (link, given) in self.links.into_iter().zip(of_links) {
            let name = |at: usize| self.nodes.get(at).map_or("", |node| node.id);
            let case = format!("{} --> {}", name(link.from), name(link.to));
            let place = |at: usize| places.get(at).copied().flatten();
            let Some((from, to)) = place(link.from).zip(place(link.to)) else {
                notes.add(class::LINK_TO_SUBGRAPH_DROPPED, &case);
                continue;
            };
            let mut given: Vec<usize> = every_link.iter().copied().chain(given).collect();
            add_own(&mut styles, link.style, &mut given);
            for _ in [link.begin, link.end].into_iter().filter(|mark| *mark == Some(Mark::Cross)) {
                notes.add(class::ARROW_APPROXIMATED, "x");
            }
            let written = link.label.and_then(|at| self.labels.get(at).zip(labels.get_mut(at)));
            let label = written.map(|(written, shown)| Arc::clone(shown.get_or_insert_with(|| Arc::from(written.shown(&case, &mut notes)))));
            let label = label.unwrap_or_default();
            links.push(Link { from, to, stroke: link.stroke, begin: link.begin, end: link.end, label, styles: given });
        }
        let mut words = |text: Option<Written<'a>>, owner| text.map(|text| text.shown(owner, &mut notes)).filter(|text| !text.is_empty());
        let (title, description) = (words(self.title, "accTitle"), words(self.description, "accDescr"));
        Flowchart { direction, nodes, links, styles, title, description, notes }
    }

    /// The places of the classes each node and each link is given, in the order it is given them. A class that nothing defines, or that is given to a name nothing has, is counted.
    fn attached(&mut self) -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
        let first: Vec<usize> = self.class_places.get(EVERY_NODE).copied().into_iter().collect();
        let mut of_nodes = vec![first; self.nodes.len()];
        let mut of_links = vec![Vec::new(); self.links.len()];
        // A statement may give one class to very many names: its place is looked up once.
        let mut last: (&str, Option<usize>) = ("", None);
        for Attachment { to, class } in &self.attachments {
            if !std::ptr::eq(last.0, *class) {
                last = (class, self.class_places.get(class).copied());
            }
            let Some(place) = last.1 else {
                self.notes.add(class::STYLE_UNSUPPORTED, &format!("class {class}"));
                continue;
            };
            let node = self.by_id.get(to).and_then(|at| of_nodes.get_mut(*at));
            let link = self.link_ids.get(to).and_then(|at| of_links.get_mut(*at));
            if node.is_none() && link.is_none() && !self.subgraphs.contains(to) {
                self.notes.add(class::STYLE_UNSUPPORTED, &format!("class {class}"));
            }
            node.into_iter().chain(link).for_each(|given| given.push(place));
        }
        (of_nodes, of_links)
    }
}

/// How many links there are when each of `from` nodes is joined to each of `to` nodes, beside the `made` ones. `None` past the most a flowchart has.
pub(crate) fn joined(made: usize, from: usize, to: usize) -> Option<usize> {
    from.checked_mul(to).and_then(|more| made.checked_add(more)).filter(|all| *all <= MAX_LINKS)
}

/// Adds `style`, which one node or link has, to `all`, and its place there to `given`, unless it asks for nothing.
fn add_own(all: &mut Vec<Style>, style: Style, given: &mut Vec<usize>) {
    if style != Style::default() {
        given.push(all.len());
        all.push(style);
    }
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mermaid/src/draft/kani_proofs.rs"]
mod kani_proofs;
