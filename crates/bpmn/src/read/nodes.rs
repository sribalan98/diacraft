//! The shapes of a model: activities, events, gateways, data and artifacts.

use std::sync::Arc;

use diacraft_container::xml::El;

use super::roots::trigger;
use super::{Documentation, Reader, flag};
use crate::error::Error;
use crate::limits::MAX_EVENT_DEFINITIONS;
use crate::model::{DataRole, Direction, Form, Gateway, Kind, Position, Repeats, Task, Trigger};
use crate::notes::{case, class};
use crate::raw::{Definitions, Inside, Origin, Owner, RawNode, Sort};
use crate::text::Gathered;

impl<'a> Reader<'a> {
    /// Adds the node of `el`, with its id and its name. → its place in the list.
    pub(super) fn node(&mut self, el: &'a El, inside: Inside, origin: Origin, kind: Kind) -> usize {
        let at = self.raw.nodes.len();
        let id = self.own(el, Owner::Node(at));
        let name = self.words(el, "name", id);
        let empty: Arc<str> = Arc::from("");
        self.raw.nodes.push(RawNode {
            id,
            text: Arc::clone(&name),
            name,
            documentation: empty,
            kind,
            origin,
            inside,
            refers: None,
            default: None,
            event: Definitions::default(),
        });
        at
    }

    /// Reads what is in `el`, the node at `at`: `read` takes the elements of its kind and says whether one was, and the notes go to the node.
    pub(super) fn described(&mut self, el: &'a El, at: usize, mut read: impl FnMut(&mut Self, &'a El) -> Result<bool, Error>) -> Result<(), Error> {
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            if !read(reader, child)? {
                reader.other(child, &mut documentation);
            }
            Ok(())
        })?;
        let id = self.id_of(at);
        let documentation = self.finish(documentation.gathered, id);
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.documentation = documentation;
        }
        Ok(())
    }

    pub(super) fn id_of(&self, at: usize) -> &'a str {
        self.raw.nodes.get(at).map_or("", |node| node.id)
    }

    /// Reads `el` as an activity, an event, a gateway or a data element of a process. → whether it was one.
    pub(super) fn step(&mut self, el: &'a El, inside: Inside) -> Result<bool, Error> {
        if let Some(form) = form(el) {
            self.activity(el, inside, form)?;
        } else if let Some(position) = position(el) {
            self.event(el, inside, position)?;
        } else if let Some(gateway) = gateway(el) {
            let at = self.node(el, inside, Origin::Step, Kind::Gateway(gateway));
            self.set_default(el, at);
            let id = self.id_of(at);
            self.described(el, at, |reader, child| {
                let is_condition = child.local() == "activationCondition";
                if is_condition {
                    reader.own(child, Owner::Other);
                    reader.expression(child, id, "activationCondition");
                }
                Ok(is_condition)
            })?;
        } else {
            match el.local() {
                "dataObject" => self.data(el, inside, Origin::DataObject, DataRole::Plain)?,
                "dataObjectReference" => self.data(el, inside, Origin::DataObjectReference, DataRole::Plain)?,
                "dataStoreReference" => {
                    let at = self.node(el, inside, Origin::DataStoreReference, Kind::Store);
                    let store = self.attribute_reference(el, "dataStoreRef");
                    if let Some(node) = self.raw.nodes.get_mut(at) {
                        node.refers = store;
                    }
                    self.described(el, at, |reader, child| {
                        let is_state = reader.is_state(child);
                        if is_state {
                            // A data store's shape has no place for a state.
                            let id = reader.id_of(at);
                            reader.raw.notes.add(class::NOT_CARRIED, &case(id, "dataState"));
                        }
                        Ok(is_state)
                    })?;
                }
                _ => return Ok(false),
            }
        }
        Ok(true)
    }

    fn set_default(&mut self, el: &'a El, at: usize) {
        let default = self.attribute_reference(el, "default");
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.default = default;
        }
    }

    /// Whether `child` is the state of a data element, whose name a data object shows and any other has no place for.
    fn is_state(&mut self, child: &'a El) -> bool {
        let is_state = child.local() == "dataState";
        if is_state {
            self.own(child, Owner::Other);
        }
        is_state
    }

    /// Reads an activity, and what is in a sub-process.
    fn activity(&mut self, el: &'a El, inside: Inside, form: Form) -> Result<(), Error> {
        let holds_steps = !matches!(form, Form::Task { .. } | Form::CallOfTask(_) | Form::CallOfProcess);
        let calls = el.local() == "callActivity";
        let kind = Kind::Activity { form, repeats: Repeats::No, is_compensation: flag(el, "isForCompensation", false) };
        let at = self.node(el, inside, Origin::Step, kind);
        self.set_default(el, at);
        if calls {
            let called = self.attribute_reference(el, "calledElement");
            if let Some(node) = self.raw.nodes.get_mut(at) {
                node.refers = called;
            }
        }
        let within = Inside { process: inside.process, parent: Some(at), depth: inside.depth.saturating_add(1) };
        self.described(el, at, |reader, child| {
            if reader.owned_data(child, at, inside)? || reader.activity_part(child, at)? {
                return Ok(true);
            }
            if holds_steps { reader.process_part(child, within, at) } else { Ok(false) }
        })
    }

    /// Reads what only an activity holds: how it repeats, a task's script and an ad hoc sub-process's end. → whether `child` was one.
    fn activity_part(&mut self, child: &'a El, at: usize) -> Result<bool, Error> {
        let id = self.id_of(at);
        let repeats = match child.local() {
            "standardLoopCharacteristics" => Repeats::Standard,
            "multiInstanceLoopCharacteristics" if flag(child, "isSequential", false) => Repeats::Sequential,
            "multiInstanceLoopCharacteristics" => Repeats::Parallel,
            "script" => {
                let mut gathered = Gathered::new();
                gathered.push_text_of(child);
                let text = self.finish(gathered, id);
                if let Some(Kind::Activity { form: Form::Task { script, .. }, .. }) = self.raw.nodes.get_mut(at).map(|node| &mut node.kind) {
                    *script = text;
                }
                return Ok(true);
            }
            "completionCondition" => {
                self.expression(child, id, "completionCondition");
                return Ok(true);
            }
            _ => return Ok(false),
        };
        self.own(child, Owner::Other);
        if let Some(Kind::Activity { repeats: held, .. }) = self.raw.nodes.get_mut(at).map(|node| &mut node.kind) {
            *held = repeats;
        }
        // The mark says that the activity repeats. How often, and until when, has no place in the drawing.
        self.parts(child, |reader, part| {
            if let word @ ("loopCondition" | "loopCardinality" | "completionCondition") = part.local() {
                reader.expression(part, id, word);
            }
            Ok(())
        })?;
        Ok(true)
    }

    fn event(&mut self, el: &'a El, inside: Inside, position: Position) -> Result<(), Error> {
        let is_boundary = el.local() == "boundaryEvent";
        let origin = if is_boundary { Origin::Boundary } else { Origin::Step };
        let at = self.node(el, inside, origin, Kind::Event { position, trigger: Trigger::None });
        let attached = is_boundary.then(|| self.reference(el.attr("attachedToRef"), "attachedToRef"));
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.refers = attached;
        }
        let mut definitions = Definitions { is_parallel: flag(el, "parallelMultiple", false), ..Definitions::default() };
        self.described(el, at, |reader, child| {
            if let Some(kind) = trigger(child.local()) {
                reader.own(child, Owner::Other);
                definitions.own.push(kind);
            } else if child.local() == "eventDefinitionRef" {
                let named = reader.text_reference(child, "eventDefinitionRef");
                definitions.named.push(named);
            } else {
                return reader.owned_data(child, at, inside);
            }
            if definitions.own.len().saturating_add(definitions.named.len()) > MAX_EVENT_DEFINITIONS {
                return Err(Error::too_large(format!("an event has more than {MAX_EVENT_DEFINITIONS} definitions")));
            }
            Ok(true)
        })?;
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.event = definitions;
        }
        Ok(())
    }

    /// Reads a data element: its state, whether it is a collection, and the data object a reference stands for.
    pub(super) fn data(&mut self, el: &'a El, inside: Inside, origin: Origin, role: DataRole) -> Result<(), Error> {
        let kind = Kind::Data { is_collection: flag(el, "isCollection", false), state: Arc::from(""), role };
        let at = self.node(el, inside, origin, kind);
        let object = self.attribute_reference(el, "dataObjectRef");
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.refers = object;
        }
        self.described(el, at, |reader, child| {
            if !reader.is_state(child) {
                return Ok(false);
            }
            let name = reader.words(child, "name", reader.id_of(at));
            if let Some(Kind::Data { state, .. }) = reader.raw.nodes.get_mut(at).map(|node| &mut node.kind) {
                *state = name;
            }
            Ok(true)
        })
    }

    /// Reads the inputs and outputs an activity or an event holds, and the associations that bring its data. → whether `child` was one.
    fn owned_data(&mut self, child: &'a El, at: usize, inside: Inside) -> Result<bool, Error> {
        match child.local() {
            "dataInputAssociation" => self.data_association(child, Sort::Input { owner: at }, inside)?,
            "dataOutputAssociation" => self.data_association(child, Sort::Output { owner: at }, inside)?,
            "dataInput" | "dataOutput" => {
                self.own(child, Owner::Other);
            }
            "ioSpecification" => {
                self.own(child, Owner::Other);
                self.parts(child, |reader, port| {
                    reader.own(port, Owner::Other);
                    Ok(())
                })?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Reads a text annotation, a group or an association, which a process and a collaboration hold. → whether `el` was one.
    pub(super) fn artifact(&mut self, el: &'a El, inside: Inside) -> Result<bool, Error> {
        match el.local() {
            "textAnnotation" => {
                let at = self.node(el, inside, Origin::Annotation, Kind::Annotation);
                let mut text = Gathered::new();
                self.described(el, at, |_, child| {
                    let is_text = child.local() == "text";
                    if is_text {
                        text.push_text_of(child);
                    }
                    Ok(is_text)
                })?;
                let text = self.finish(text, self.id_of(at));
                if let Some(node) = self.raw.nodes.get_mut(at) {
                    node.text = text;
                }
            }
            "group" => {
                let at = self.node(el, inside, Origin::Group, Kind::Group);
                let category = self.attribute_reference(el, "categoryValueRef");
                if let Some(node) = self.raw.nodes.get_mut(at) {
                    node.refers = category;
                }
                self.described(el, at, |_, _| Ok(false))?;
            }
            "association" => {
                let direction = match el.attr("associationDirection").map(str::trim) {
                    Some(value) if value.eq_ignore_ascii_case("one") => Direction::One,
                    Some(value) if value.eq_ignore_ascii_case("both") => Direction::Both,
                    _ => Direction::None,
                };
                self.flow(el, Sort::Association(direction), inside)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// The kind of task an element is, `None` for one that is none.
fn task(el: &El) -> Option<Task> {
    Some(match el.local() {
        "task" => Task::Plain,
        "serviceTask" => Task::Service,
        "sendTask" => Task::Send,
        "receiveTask" if flag(el, "instantiate", false) => Task::InstantiatingReceive,
        "receiveTask" => Task::Receive,
        "userTask" => Task::User,
        "manualTask" => Task::Manual,
        "scriptTask" => Task::Script,
        "businessRuleTask" => Task::BusinessRule,
        _ => return None,
    })
}

/// The form of an activity, `None` for an element that is none. What a call calls is found once the file is read.
fn form(el: &El) -> Option<Form> {
    if let Some(task) = task(el) {
        return Some(Form::Task { task, script: Arc::from("") });
    }
    Some(match el.local() {
        "subProcess" if flag(el, "triggeredByEvent", false) => Form::EventSubProcess,
        "subProcess" => Form::SubProcess,
        "transaction" => Form::Transaction,
        "adHocSubProcess" => Form::AdHoc { in_sequence: el.attr("ordering").map(str::trim) == Some("Sequential") },
        "callActivity" => Form::CallOfTask(Task::Plain),
        _ => return None,
    })
}

/// Where an event stands in its process, `None` for an element that is no event.
fn position(el: &El) -> Option<Position> {
    Some(match el.local() {
        "startEvent" if flag(el, "isInterrupting", true) => Position::Start,
        "startEvent" => Position::StartNonInterrupting,
        "intermediateCatchEvent" => Position::Intermediate,
        "boundaryEvent" if flag(el, "cancelActivity", true) => Position::Intermediate,
        "boundaryEvent" => Position::IntermediateNonInterrupting,
        "intermediateThrowEvent" => Position::IntermediateThrowing,
        "endEvent" => Position::End,
        _ => return None,
    })
}

/// The kind of a gateway, `None` for an element that is none.
fn gateway(el: &El) -> Option<Gateway> {
    Some(match el.local() {
        "exclusiveGateway" => Gateway::Exclusive,
        "inclusiveGateway" => Gateway::Inclusive,
        "parallelGateway" => Gateway::Parallel,
        "complexGateway" => Gateway::Complex,
        "eventBasedGateway" if !flag(el, "instantiate", false) => Gateway::EventBased,
        "eventBasedGateway" if el.attr("eventGatewayType").map(str::trim) == Some("Parallel") => Gateway::ParallelEventStart,
        "eventBasedGateway" => Gateway::ExclusiveEventStart,
        _ => return None,
    })
}
