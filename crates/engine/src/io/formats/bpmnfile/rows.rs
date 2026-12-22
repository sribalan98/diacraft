//! The master each element of a model becomes, and the Shape Data that says its kind.

use std::borrow::Cow;

use diacraft_bpmn::model::{Condition, DataRole, Direction, Form, Gateway, Kind, LinkKind, Node, Position, Repeats, Task, Trigger};
use diacraft_doc::{Cell, CellAddr, RowKey, Sheet, Value};

/// The row of what starts an event or comes of it.
pub(super) const TRIGGER: &str = "BpmnTriggerOrResult";

/// What a Shape Data row is given.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Datum<'a> {
    Text(Cow<'a, str>),
    Truth(bool),
    Count(usize),
}

pub(super) type Rows<'a> = Vec<(&'static str, Datum<'a>)>;

fn word(word: &'static str) -> Datum<'static> {
    Datum::Text(Cow::Borrowed(word))
}

/// Writes `rows` on `sheet`: the value of each, the rest of the row staying the master's.
pub(super) fn write(sheet: &mut Sheet, rows: &Rows<'_>) {
    for (row, datum) in rows {
        let cell = match datum {
            Datum::Text(text) => Cell::constant(Value::from_text(text)).with_unit("STR"),
            Datum::Truth(truth) => Cell::constant(Value::from_text(if *truth { "1" } else { "0" })).with_unit("BOOL"),
            Datum::Count(count) => Cell::constant(Value::from_text(&count.to_string())),
        };
        // A sheet made for this shape takes every row its master has.
        let _ = sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name(row), "Value"), cell);
    }
}

/// The word for a type of task. A plain task has none of the marks.
fn task_word(task: Task) -> &'static str {
    match task {
        Task::Plain => "None",
        Task::Service => "Service",
        Task::Send => "Send",
        Task::Receive => "Receive",
        Task::InstantiatingReceive => "Instantiating Receive",
        Task::User => "User",
        Task::Manual => "Manual",
        Task::Script => "Script",
        Task::BusinessRule => "Business Rule",
    }
}

fn repeats_word(repeats: Repeats) -> &'static str {
    match repeats {
        Repeats::No => "None",
        Repeats::Standard => "Standard",
        Repeats::Parallel => "Parallel MultiInstance",
        Repeats::Sequential => "Sequential MultiInstance",
    }
}

fn position_word(position: Position) -> &'static str {
    match position {
        Position::Start => "Start",
        Position::StartNonInterrupting => "Start (Non-Interrupting)",
        Position::Intermediate => "Intermediate",
        Position::IntermediateNonInterrupting => "Intermediate (Non-Interrupting)",
        Position::IntermediateThrowing => "Intermediate (Throwing)",
        Position::End => "End",
    }
}

pub(super) fn trigger_word(trigger: Trigger) -> &'static str {
    match trigger {
        Trigger::None => "None",
        Trigger::Message => "Message",
        Trigger::Timer => "Timer",
        Trigger::Error => "Error",
        Trigger::Escalation => "Escalation",
        Trigger::Cancel => "Cancel",
        Trigger::Compensation => "Compensation",
        Trigger::Conditional => "Conditional",
        Trigger::Link => "Link",
        Trigger::Signal => "Signal",
        Trigger::Terminate => "Terminate",
        Trigger::Multiple => "Multiple",
        Trigger::ParallelMultiple => "Parallel Multiple",
    }
}

/// The id of the master `node` becomes.
pub(super) fn master(node: &Node) -> &'static str {
    match &node.kind {
        Kind::Activity { form, .. } => match form {
            Form::Task { .. } => "bpmn.task",
            Form::CallOfTask(_) => "bpmn.call-activity",
            Form::CallOfProcess if !node.is_expanded => "bpmn.call-activity",
            Form::SubProcess | Form::EventSubProcess | Form::Transaction | Form::AdHoc { .. } if !node.is_expanded => "bpmn.sub-process",
            _ => "bpmn.expanded-sub-process",
        },
        Kind::Event { position: Position::Start | Position::StartNonInterrupting, .. } => "bpmn.start-event",
        Kind::Event { position: Position::End, .. } => "bpmn.end-event",
        Kind::Event { .. } => "bpmn.intermediate-event",
        Kind::Gateway(_) => "bpmn.gateway",
        Kind::Data { .. } => "bpmn.data-object",
        Kind::Store => "bpmn.data-store",
        Kind::Message => "bpmn.message",
        Kind::Annotation => "bpmn.text-annotation",
        Kind::Group => "bpmn.group",
    }
}

/// The rows that say what kind of thing `node` is, beside its id, its name and its notes.
pub(super) fn of_node(node: &Node) -> Rows<'_> {
    match &node.kind {
        Kind::Activity { form, repeats, is_compensation } => {
            let mut rows = of_form(form, node.is_expanded);
            rows.push(("BpmnLoopType", word(repeats_word(*repeats))));
            rows.push(("BpmnIsForCompensation", Datum::Truth(*is_compensation)));
            rows
        }
        Kind::Event { position, trigger } => vec![("BpmnEventType", word(position_word(*position))), (TRIGGER, word(trigger_word(*trigger)))],
        Kind::Gateway(gateway) => of_gateway(*gateway, node.has_marker),
        Kind::Data { is_collection, state, role } => {
            let mut rows: Rows<'_> = vec![("BpmnCollection", Datum::Truth(*is_collection)), ("BpmnState", Datum::Text(Cow::Borrowed(state)))];
            match role {
                DataRole::Plain => {}
                DataRole::Input => rows.push(("BpmnDataRole", word("Input"))),
                DataRole::Output => rows.push(("BpmnDataRole", word("Output"))),
            }
            rows
        }
        Kind::Annotation => vec![("BpmnText", Datum::Text(Cow::Borrowed(&node.label.text)))],
        Kind::Group => vec![("BpmnCategoryRef", Datum::Text(Cow::Borrowed(&node.label.text)))],
        Kind::Store | Kind::Message => Vec::new(),
    }
}

fn of_form(form: &Form, is_expanded: bool) -> Rows<'_> {
    match form {
        Form::Task { task, script } => {
            let mut rows: Rows<'_> = vec![("BpmnTaskType", word(task_word(*task)))];
            if *task == Task::InstantiatingReceive {
                rows.push(("BpmnInstantiate", Datum::Truth(true)));
            }
            if !script.is_empty() {
                rows.push(("BpmnScript", Datum::Text(Cow::Borrowed(script))));
            }
            rows
        }
        Form::SubProcess => Vec::new(),
        Form::EventSubProcess => vec![("BpmnBoundaryType", word("Event"))],
        Form::Transaction => vec![("BpmnBoundaryType", word("Transaction")), ("BpmnIsATransaction", Datum::Truth(true))],
        Form::AdHoc { in_sequence } => {
            vec![("BpmnAdHoc", Datum::Truth(true)), ("BpmnAdHocOrdering", word(if *in_sequence { "Sequential" } else { "Parallel" }))]
        }
        Form::CallOfTask(task) => {
            vec![("BpmnActivityType", word("Task")), ("BpmnIsCollapsed", Datum::Truth(false)), ("BpmnTaskType", word(task_word(*task)))]
        }
        Form::CallOfProcess if is_expanded => vec![("BpmnBoundaryType", word("Call"))],
        Form::CallOfProcess => Vec::new(),
    }
}

/// The rows of a gateway. The three that start with no choice between a decision on data and one on events keep the master's rows for it.
fn of_gateway(gateway: Gateway, has_marker: bool) -> Rows<'static> {
    let exclusive = |by: &'static str, marked: bool| {
        vec![("BpmnGatewayType", word("Exclusive")), ("BpmnExclusiveType", word(by)), ("BpmnMarkerVisible", Datum::Truth(marked))]
    };
    let kind = match gateway {
        Gateway::Exclusive => return exclusive("Data", has_marker),
        Gateway::EventBased => return exclusive("Event", false),
        Gateway::Inclusive => "Inclusive",
        Gateway::Parallel => "Parallel",
        Gateway::Complex => "Complex",
        Gateway::ExclusiveEventStart => "Exclusive Event (Instantiate)",
        Gateway::ParallelEventStart => "Parallel Event (Instantiate)",
    };
    vec![("BpmnGatewayType", word(kind))]
}

/// The id of the master of a connector.
pub(super) fn link_master(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Sequence(_) => "bpmn.sequence-flow",
        LinkKind::Message => "bpmn.message-flow",
        LinkKind::Association(_) => "bpmn.association",
        LinkKind::Data => "bpmn.data-association",
    }
}

/// The rows that say what kind of flow a connector is.
pub(super) fn of_link(kind: LinkKind) -> Rows<'static> {
    match kind {
        LinkKind::Sequence(condition) => {
            let condition = match condition {
                Condition::None => "None",
                Condition::Default => "Default",
                Condition::Expression => "Expression",
            };
            vec![("BpmnConditionType", word(condition))]
        }
        LinkKind::Message => Vec::new(),
        LinkKind::Association(direction) => {
            let direction = match direction {
                Direction::None => "None",
                Direction::One => "One",
                Direction::Both => "Both",
            };
            vec![("BpmnDirection", word(direction))]
        }
        LinkKind::Data => vec![("BpmnDirection", word("One"))],
    }
}
