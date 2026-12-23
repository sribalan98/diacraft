//! Subgraphs and the nodes their statements mention.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use super::{Defaults, End, MENTION_BYTES, OBJECT_BYTES, Parser, Side};
use crate::error::Refusal;
use crate::graph::Map;
use crate::lex::Token;
use crate::value;

/// A thing a statement of a subgraph mentions.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    Node(usize),
    Subgraph(usize),
}

#[derive(Default)]
pub(super) struct Subgraph {
    /// Empty for a subgraph with no name.
    pub(super) name: Arc<str>,
    pub(super) cluster: bool,
    /// The names of the attributes its statements set.
    pub(super) set: BTreeSet<Arc<str>>,
    items: Vec<Item>,
}

impl Parser<'_> {
    /// Keeps that the statements of the subgraph `inside` mention `item`.
    pub(super) fn mention(&mut self, inside: Option<usize>, item: Item) -> Result<(), Refusal> {
        let Some(subgraph) = inside.and_then(|at| self.subgraphs.get_mut(at)) else { return Ok(()) };
        if subgraph.items.last() != Some(&item) {
            subgraph.items.push(item);
            self.charge(MENTION_BYTES)?;
        }
        Ok(())
    }

    /// `subgraph name { ... }` or `{ ... }`: the place of the subgraph, which is the earlier one's when the name is taken.
    pub(super) fn subgraph(&mut self, parent: &Defaults, inside: Option<usize>, depth: usize) -> Result<usize, Refusal> {
        let name = if self.eat_word("subgraph")? && self.next.is_id() { Some(self.id("a name")?.text) } else { None };
        let at = match name.as_ref().and_then(|name| self.named.get(name)) {
            Some(at) => *at,
            None => {
                let at = self.subgraphs.len();
                let name = name.unwrap_or_default();
                self.charge(OBJECT_BYTES.saturating_add(name.len()))?;
                if !name.is_empty() {
                    self.named.insert(Arc::clone(&name), at);
                }
                let cluster = name.starts_with("cluster");
                self.subgraphs.push(Subgraph { name, cluster, ..Subgraph::default() });
                at
            }
        };
        let mut defaults = parent.clone();
        self.body(&mut defaults, Some(at), depth.saturating_add(1))?;
        if says_cluster(&defaults.graph)
            && let Some(subgraph) = self.subgraphs.get_mut(at)
        {
            subgraph.cluster = true;
        }
        self.mention(inside, Item::Subgraph(at))?;
        Ok(at)
    }

    /// The ends a side gives its edges.
    pub(super) fn ends_of(&mut self, side: &Side) -> Result<Vec<End>, Refusal> {
        match side {
            Side::Nodes(ends) => Ok(ends.clone()),
            Side::Subgraph(at) => Ok(self.nodes_of(*at)?.into_iter().map(|node| End { node, port: None }).collect()),
        }
    }

    /// The nodes the statements of subgraph `at`, and of the subgraphs inside it, mention: each once, in the order of first mention. Each subgraph is walked once, so one that is
    /// continued inside itself ends.
    fn nodes_of(&mut self, at: usize) -> Result<Vec<usize>, Refusal> {
        let mut nodes = Vec::new();
        let mut seen = HashSet::new();
        let mut walked = HashSet::from([at]);
        let mut open = vec![(at, 0_usize)];
        let mut steps = 0_usize;
        while let Some((subgraph, place)) = open.last_mut() {
            steps = steps.saturating_add(1);
            let item = self.subgraphs.get(*subgraph).and_then(|subgraph| subgraph.items.get(*place)).copied();
            *place = place.saturating_add(1);
            match item {
                None => {
                    open.pop();
                }
                Some(Item::Node(node)) => {
                    if seen.insert(node) {
                        nodes.push(node);
                    }
                }
                Some(Item::Subgraph(inner)) => {
                    if walked.insert(inner) {
                        open.push((inner, 0));
                    }
                }
            }
        }
        self.step(steps)?;
        Ok(nodes)
    }
}

impl Token {
    /// Whether a subgraph starts here.
    pub(super) fn opens_subgraph(&self) -> bool {
        *self == Token::LBrace || self.is("subgraph")
    }
}

/// Whether the attributes a subgraph ends with make it a cluster.
fn says_cluster(graph: &Map) -> bool {
    graph.get("cluster").is_some_and(|value| value::boolean(&value.text) == Some(true))
}
