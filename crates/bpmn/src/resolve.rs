//! Follows the references of a file once it is read, each one step, and counts those that name nothing here.

use std::collections::HashSet;
use std::sync::Arc;

use crate::model::{Condition, Form, Kind, Label, Task, Trigger};
use crate::notes::{case, class};
use crate::raw::{Origin, Owner, Raw, RawNode, Ref, Sort};

/// Something a connector can be at, as a place in the file's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Thing {
    Node(usize),
    Flow(usize),
    Participant(usize),
    Lane(usize),
}

/// The two sides of a flow: what it may start from, the first that is drawn, and where it goes.
#[derive(Debug, Default)]
pub(crate) struct Sides {
    pub(crate) from: Vec<Thing>,
    pub(crate) to: Vec<Thing>,
}

/// A file with its references followed.
pub(crate) struct Model<'a> {
    pub(crate) raw: Raw<'a>,
    /// For each flow, its sides. `None` for one that a reference of keeps from being made, which is counted.
    pub(crate) sides: Vec<Option<Sides>>,
    pub(crate) conditions: Vec<Condition>,
    /// For each node, the activity it is attached to.
    pub(crate) attached: Vec<Option<usize>>,
    /// For each participant, the process it shows. A process is shown by the first that names it.
    pub(crate) shows: Vec<Option<usize>>,
    /// The data objects some reference stands for.
    pub(crate) referred: HashSet<usize>,
}

impl<'a> Model<'a> {
    pub(crate) fn resolve(raw: Raw<'a>) -> Model<'a> {
        let mut model = Model { raw, sides: Vec::new(), conditions: Vec::new(), attached: Vec::new(), shows: Vec::new(), referred: HashSet::new() };
        for at in 0..model.raw.nodes.len() {
            let attached = model.node(at);
            model.attached.push(attached);
        }
        for at in 0..model.raw.flows.len() {
            let sides = model.sides(at);
            model.sides.push(sides);
        }
        model.conditions();
        model.participants();
        model
    }

    /// Follows what the node at `at` names. → the activity it is attached to.
    fn node(&mut self, at: usize) -> Option<usize> {
        let node = self.raw.nodes.get(at)?;
        let (id, origin) = (node.id, node.origin);
        // The way an element takes when no condition holds has to be there.
        if let Some(default) = node.default
            && !matches!(self.raw.owner(&default), Some(Owner::Flow(_)))
        {
            self.raw.unresolved(id, &default);
        }
        let refers = self.raw.nodes.get(at)?.refers;
        match origin {
            Origin::Step => self.called(at, refers),
            Origin::DataObjectReference | Origin::DataStoreReference => self.stands_for(at, refers),
            Origin::Group => self.grouped(at, refers),
            Origin::Boundary => {
                let to = refers.as_ref().and_then(|refers| self.raw.owner(refers));
                if let Some(Owner::Node(to)) = to
                    && self.raw.nodes.get(to).is_some_and(|node| matches!(node.kind, Kind::Activity { .. }))
                {
                    self.trigger(at);
                    return Some(to);
                }
                if let Some(refers) = refers {
                    self.raw.unresolved(id, &refers);
                }
            }
            Origin::DataObject | Origin::ProcessData | Origin::DataStore | Origin::Message | Origin::Annotation => {}
        }
        self.trigger(at);
        self.data(at);
        None
    }

    /// Finds what a call activity calls. A call of what is not in the file is a call of a process kept elsewhere.
    fn called(&mut self, at: usize, calls: Option<Ref<'a>>) {
        let Some(calls) = calls else { return };
        let called = match self.raw.owner(&calls) {
            Some(Owner::GlobalTask(task)) => Form::CallOfTask(task),
            _ => Form::CallOfProcess,
        };
        if let Some(Kind::Activity { form: form @ Form::CallOfTask(Task::Plain), .. }) = self.raw.nodes.get_mut(at).map(|node| &mut node.kind) {
            *form = called;
        }
    }

    /// Gives a reference to a data object or a data store what it lacks of the thing it stands for.
    fn stands_for(&mut self, at: usize, refers: Option<Ref<'a>>) {
        let Some(refers) = refers else { return };
        let wanted = match self.raw.origin(at) {
            Some(Origin::DataObjectReference) => Origin::DataObject,
            _ => Origin::DataStore,
        };
        let found = match self.raw.owner(&refers) {
            Some(Owner::Node(to)) if self.raw.origin(to) == Some(wanted) => to,
            _ => {
                let id = self.raw.nodes.get(at).map_or("", |node| node.id);
                return self.raw.unresolved(id, &refers);
            }
        };
        self.referred.insert(found);
        let Some((name, kind)) = self.raw.nodes.get(found).map(|node| (Arc::clone(&node.name), node.kind.clone())) else { return };
        let Some(node) = self.raw.nodes.get_mut(at) else { return };
        if node.name.is_empty() {
            node.text = Arc::clone(&name);
            node.name = name;
        }
        if let (Kind::Data { is_collection, state, .. }, Kind::Data { is_collection: many, state: theirs, .. }) = (&mut node.kind, kind) {
            *is_collection = many;
            if state.is_empty() {
                *state = theirs;
            }
        }
    }

    fn grouped(&mut self, at: usize, category: Option<Ref<'a>>) {
        let label = match category {
            None => None,
            Some(category) => match self.raw.owner(&category) {
                Some(Owner::CategoryValue(value)) => self.raw.categories.get(value).map(Arc::clone),
                _ => {
                    let id = self.raw.nodes.get(at).map_or("", |node| node.id);
                    self.raw.unresolved(id, &category);
                    None
                }
            },
        };
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.text = label.unwrap_or_default();
        }
    }

    /// Puts the state of a data element in its text.
    fn data(&mut self, at: usize) {
        if let Some(node) = self.raw.nodes.get_mut(at)
            && let Kind::Data { state, .. } = &node.kind
        {
            node.text = data_text(&node.name, state);
        }
    }

    /// What starts the event at `at`, or comes of it, from all its definitions.
    fn trigger(&mut self, at: usize) {
        let Some(node) = self.raw.nodes.get_mut(at) else { return };
        if !matches!(node.kind, Kind::Event { .. }) {
            return;
        }
        let (id, definitions) = (node.id, std::mem::take(&mut node.event));
        let mut kinds = definitions.own;
        for named in &definitions.named {
            match self.raw.owner(named) {
                Some(Owner::Definition(kind)) => kinds.push(kind),
                _ => self.raw.unresolved(id, named),
            }
        }
        let found = match kinds.as_slice() {
            [] => Trigger::None,
            [one] => *one,
            _ if definitions.is_parallel => Trigger::ParallelMultiple,
            _ => Trigger::Multiple,
        };
        if let Some(Kind::Event { trigger, .. }) = self.raw.nodes.get_mut(at).map(|node| &mut node.kind) {
            *trigger = found;
        }
    }

    /// What `owner` is to a flow of the sort `sort`, `None` for what such a flow cannot be at.
    fn thing(&self, owner: Option<Owner>, sort: Sort) -> Option<Thing> {
        let thing = match owner? {
            Owner::Node(at) => Thing::Node(at),
            Owner::Flow(at) => Thing::Flow(at),
            Owner::Participant(at) => Thing::Participant(at),
            Owner::Lane(at) => Thing::Lane(at),
            _ => return None,
        };
        let origin = if let Thing::Node(at) = thing { self.raw.origin(at) } else { None };
        let is_step = matches!(origin, Some(Origin::Step | Origin::Boundary));
        let fits = match sort {
            Sort::Sequence { .. } => is_step,
            Sort::Message => is_step || matches!(thing, Thing::Participant(_)),
            Sort::Association(_) => true,
            Sort::Input { .. } | Sort::Output { .. } => matches!(
                origin,
                Some(Origin::DataObject | Origin::DataObjectReference | Origin::ProcessData | Origin::DataStore | Origin::DataStoreReference)
            ),
        };
        fits.then_some(thing)
    }

    /// The sides of the flow at `at`. `None` when an end it needs is not there, which is counted.
    fn sides(&mut self, at: usize) -> Option<Sides> {
        let flow = self.raw.flows.get(at)?;
        let (id, sort, sources, target) = (flow.id, flow.sort, flow.sources.clone(), flow.target);
        let mut sides = Sides::default();
        let mut is_whole = true;
        if let Sort::Output { owner } = sort {
            sides.from.push(Thing::Node(owner));
        } else {
            let mut missed = None;
            for source in &sources {
                match self.thing(self.raw.owner(source), sort) {
                    Some(thing) => sides.from.push(thing),
                    None => missed = Some(*source),
                }
            }
            if let Some(missed) = missed {
                self.raw.unresolved(id, &missed);
                is_whole = !sides.from.is_empty();
            }
        }
        if let Sort::Input { owner } = sort {
            sides.to.push(Thing::Node(owner));
        } else {
            let target = target.unwrap_or(Ref { id: None, attribute: "targetRef" });
            match self.thing(self.raw.owner(&target), sort) {
                Some(thing) => sides.to.push(thing),
                None => {
                    self.raw.unresolved(id, &target);
                    is_whole = false;
                }
            }
        }
        is_whole.then_some(sides)
    }

    /// Which sequence flows are the usual way out of their source, and which depend on a condition.
    fn conditions(&mut self) {
        let usual: HashSet<(usize, usize)> = self
            .raw
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(at, node)| match self.raw.owner(node.default.as_ref()?)? {
                Owner::Flow(flow) => Some((at, flow)),
                _ => None,
            })
            .collect();
        let conditions = self.raw.flows.iter().zip(&self.sides).enumerate().map(|(at, (flow, sides))| {
            let Some(&Thing::Node(from)) = sides.as_ref().and_then(|sides| sides.from.first()) else { return Condition::None };
            let from_gateway = self.raw.nodes.get(from).is_some_and(|node| matches!(node.kind, Kind::Gateway(_)));
            match flow.sort {
                Sort::Sequence { .. } if usual.contains(&(from, at)) => Condition::Default,
                Sort::Sequence { has_condition: true } if !from_gateway => Condition::Expression,
                _ => Condition::None,
            }
        });
        self.conditions = conditions.collect();
    }

    fn participants(&mut self) {
        let mut shown = HashSet::new();
        for at in 0..self.raw.participants.len() {
            let Some((id, process)) = self.raw.participants.get(at).map(|one| (one.id, one.process)) else { continue };
            let found = match process.as_ref().map(|process| self.raw.owner(process)) {
                Some(Some(Owner::Process(process))) => Some(process),
                Some(_) => {
                    if let Some(process) = process {
                        self.raw.unresolved(id, &process);
                    }
                    None
                }
                None => None,
            };
            self.shows.push(found.filter(|process| shown.insert(*process)));
        }
    }
}

impl Raw<'_> {
    pub(crate) fn owner(&self, reference: &Ref<'_>) -> Option<Owner> {
        reference.id.and_then(|id| self.owners.get(id)).copied()
    }

    fn unresolved(&mut self, id: &str, reference: &Ref<'_>) {
        self.notes.add(class::REFERENCE_UNRESOLVED, &case(id, reference.attribute));
    }

    pub(crate) fn origin(&self, node: usize) -> Option<Origin> {
        self.nodes.get(node).map(|node| node.origin)
    }
}

impl RawNode<'_> {
    pub(crate) fn label(&self) -> Label {
        Label { id: self.id.into(), name: Arc::clone(&self.name), documentation: Arc::clone(&self.documentation), text: Arc::clone(&self.text) }
    }
}

/// The text of a data object: its name, and its state in brackets on the line below.
fn data_text(name: &str, state: &str) -> Arc<str> {
    match (name, state) {
        (name, "") => name.into(),
        ("", state) => format!("[{state}]").into(),
        (name, state) => format!("{name}\n[{state}]").into(),
    }
}
