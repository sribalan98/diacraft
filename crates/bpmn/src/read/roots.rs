//! What stands at the root of a file: its processes and collaborations, what they refer to, and its diagrams.

use diacraft_container::xml::El;

use super::{Documentation, Reader};
use crate::error::Error;
use crate::model::{DataRole, Kind, Task, Trigger};
use crate::names::Space;
use crate::notes::{case, class};
use crate::raw::{Inside, Origin, Owner, Participant};
use crate::text::Gathered;

impl<'a> Reader<'a> {
    pub(super) fn definitions(&mut self, root: &'a El) -> Result<(), Error> {
        self.children(root, |reader, space, child| match (space, child.local()) {
            (Space::Model, _) => reader.root(child),
            (Space::Diagram, "BPMNDiagram") => reader.diagram(child),
            _ => Ok(()),
        })
    }

    fn root(&mut self, el: &'a El) -> Result<(), Error> {
        match el.local() {
            "import" => self.raw.notes.add(class::IMPORT_IGNORED, el.attr("location").unwrap_or_default()),
            "process" => return self.process(el),
            "collaboration" => return self.collaboration(el),
            "message" => return self.thing(el, Origin::Message, Kind::Message),
            "dataStore" => return self.thing(el, Origin::DataStore, Kind::Store),
            "category" => return self.category(el),
            "signal" | "error" | "escalation" => {
                self.own(el, Owner::Other);
            }
            local @ ("choreography" | "globalChoreographyTask") => {
                self.raw.notes.add(class::ELEMENT_UNSUPPORTED, local);
                self.own(el, Owner::Choreography);
            }
            local => match (global_task(local), trigger(local)) {
                (Some(task), _) => {
                    self.own(el, Owner::GlobalTask(task));
                }
                (None, Some(kind)) => {
                    self.own(el, Owner::Definition(kind));
                }
                (None, None) => {
                    let mut documentation = Documentation::new();
                    self.other(el, &mut documentation);
                    self.unplaced(documentation, "");
                }
            },
        }
        Ok(())
    }

    /// A message or a data store of the root, which a diagram may show and others refer to.
    fn thing(&mut self, el: &'a El, origin: Origin, kind: Kind) -> Result<(), Error> {
        let at = self.node(el, Inside::default(), origin, kind);
        self.described(el, at, |_, _| Ok(false))
    }

    /// A category's values, each with the label a group of it shows: the category's name and the value's, joined by a full stop.
    fn category(&mut self, el: &'a El) -> Result<(), Error> {
        self.own(el, Owner::Other);
        let name = el.attr("name").unwrap_or_default();
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            if child.local() != "categoryValue" {
                reader.other(child, &mut documentation);
                return Ok(());
            }
            let at = reader.raw.categories.len();
            let id = reader.own(child, Owner::CategoryValue(at));
            let mut label = Gathered::new();
            for part in if name.is_empty() { ["", ""] } else { [name, "."] } {
                label.push(part);
            }
            label.push(child.attr("value").unwrap_or_default());
            let label = reader.finish(label, id);
            reader.raw.categories.push(label);
            Ok(())
        })
    }

    fn collaboration(&mut self, el: &'a El) -> Result<(), Error> {
        let id = self.own(el, Owner::Other);
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| match child.local() {
            "participant" => reader.participant(child),
            "messageFlow" => reader.message_flow(child),
            local @ ("conversation" | "subConversation" | "callConversation" | "conversationLink" | "conversationNode" | "globalConversation") => {
                reader.raw.notes.add(class::ELEMENT_UNSUPPORTED, local);
                reader.own(child, Owner::Dropped);
                Ok(())
            }
            _ => {
                if !reader.artifact(child, Inside::default())? {
                    reader.other(child, &mut documentation);
                }
                Ok(())
            }
        })?;
        self.unplaced(documentation, id);
        Ok(())
    }

    /// Counts the notes of the element called `id`, or of the whole file, for which the drawing has no shape.
    pub(super) fn unplaced(&mut self, documentation: Documentation, id: &str) {
        if !documentation.gathered.is_empty() {
            self.raw.notes.add(class::NOT_CARRIED, &case(id, "documentation"));
        }
    }

    fn participant(&mut self, el: &'a El) -> Result<(), Error> {
        let id = self.own(el, Owner::Participant(self.raw.participants.len()));
        let name = self.words(el, "name", id);
        let process = self.attribute_reference(el, "processRef");
        let mut many = false;
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            if child.local() == "participantMultiplicity" {
                // The most that may take part, 1 when the file does not say.
                many |= child.attr("maximum").and_then(|most| most.trim().parse::<f64>().ok()).is_some_and(|most| most > 1.0);
                reader.own(child, Owner::Other);
            } else {
                reader.other(child, &mut documentation);
            }
            Ok(())
        })?;
        let documentation = self.finish(documentation.gathered, id);
        self.raw.participants.push(Participant { id, name, documentation, process, many });
        Ok(())
    }

    /// The inputs and outputs of a process, which a diagram may show.
    pub(super) fn process_data(&mut self, el: &'a El, inside: Inside) -> Result<(), Error> {
        self.own(el, Owner::Other);
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            let role = match child.local() {
                "dataInput" => DataRole::Input,
                "dataOutput" => DataRole::Output,
                _ => {
                    reader.other(child, &mut documentation);
                    return Ok(());
                }
            };
            reader.data(child, inside, Origin::ProcessData, role)
        })
    }
}

/// The kind of an event definition, by the name of its element.
pub(super) fn trigger(local: &str) -> Option<Trigger> {
    Some(match local {
        "messageEventDefinition" => Trigger::Message,
        "timerEventDefinition" => Trigger::Timer,
        "errorEventDefinition" => Trigger::Error,
        "escalationEventDefinition" => Trigger::Escalation,
        "cancelEventDefinition" => Trigger::Cancel,
        "compensateEventDefinition" => Trigger::Compensation,
        "conditionalEventDefinition" => Trigger::Conditional,
        "linkEventDefinition" => Trigger::Link,
        "signalEventDefinition" => Trigger::Signal,
        "terminateEventDefinition" => Trigger::Terminate,
        _ => return None,
    })
}

/// The type of task that a call of a global task shows.
fn global_task(local: &str) -> Option<Task> {
    Some(match local {
        "globalTask" => Task::Plain,
        "globalUserTask" => Task::User,
        "globalManualTask" => Task::Manual,
        "globalScriptTask" => Task::Script,
        "globalBusinessRuleTask" => Task::BusinessRule,
        _ => return None,
    })
}
