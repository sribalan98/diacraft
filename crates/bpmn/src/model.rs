//! What a file says, in plain values: the pages it draws, what stands on each, and what could not be kept.

use std::sync::Arc;

use crate::notes::Notes;

/// What a file draws.
#[derive(Debug, Default, PartialEq)]
pub struct Drawing {
    pub pages: Vec<Page>,
    pub notes: Notes,
}

/// One page: what a diagram shows, or the whole model of a file that has no diagram.
#[derive(Debug, Default, PartialEq)]
pub struct Page {
    /// The diagram's own name, trimmed; empty when it has none.
    pub name: String,
    /// The page's width and height when the file places what is on it. `None` for a page DiaCraft lays out, and for one that draws nothing.
    pub size: Option<(f64, f64)>,
    /// The pools, the hindmost first.
    pub pools: Vec<Pool>,
    /// The shapes, the hindmost first.
    pub nodes: Vec<Node>,
    /// The connectors, the hindmost first.
    pub links: Vec<Link>,
    /// The groups of shapes a page without positions is laid out in, one under the next. Empty for a page the file places.
    pub areas: Vec<Area>,
}

/// What every element has: its id, its name, its notes and the text its shape shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Label {
    pub id: Arc<str>,
    pub name: Arc<str>,
    pub documentation: Arc<str>,
    pub text: Arc<str>,
}

/// A box on the page: its middle, its width and its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub centre: Point,
    pub size: (f64, f64),
}

/// Where the file puts a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    At(Frame),
    /// The file's box is none: the shape has its usual size, with its upper left corner here.
    Corner(Point),
    /// The file has no positions.
    Open,
}

/// A pool: a participant, or a process that has lanes and no participant.
#[derive(Debug, PartialEq)]
pub struct Pool {
    pub label: Label,
    /// Whether the participant stands for more than one.
    pub many: bool,
    /// Whether the lanes stand side by side.
    pub is_vertical: bool,
    pub place: Place,
    /// How wide the strip of the pool's name is, when the file leaves room for one before the lanes.
    pub strip: Option<f64>,
    /// The lanes from the top, or from the left. Never empty: a pool with no lanes of its own has one with no name.
    pub lanes: Vec<Lane>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Lane {
    pub label: Label,
    /// How thick the lane is, in inches. 0 when the file does not say.
    pub thickness: f64,
}

/// A shape.
#[derive(Debug, PartialEq)]
pub struct Node {
    pub label: Label,
    pub kind: Kind,
    /// Whether a sub-process shows what is in it.
    pub is_expanded: bool,
    /// Whether an exclusive gateway shows its mark.
    pub has_marker: bool,
    pub place: Place,
    /// The activity a boundary event is attached to, as its place in the page's list of shapes.
    pub attached: Option<usize>,
}

/// What a shape is, as the file says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Activity { form: Form, repeats: Repeats, is_compensation: bool },
    Event { position: Position, trigger: Trigger },
    Gateway(Gateway),
    Data { is_collection: bool, state: Arc<str>, role: DataRole },
    Store,
    Message,
    Annotation,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    Task {
        task: Task,
        script: Arc<str>,
    },
    SubProcess,
    EventSubProcess,
    Transaction,
    AdHoc {
        in_sequence: bool,
    },
    /// A call of a global task, or of nothing.
    CallOfTask(Task),
    /// A call of a process, of this file or of another.
    CallOfProcess,
}

/// The type of a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Plain,
    Service,
    Send,
    Receive,
    InstantiatingReceive,
    User,
    Manual,
    Script,
    BusinessRule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeats {
    No,
    Standard,
    Parallel,
    Sequential,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Start,
    StartNonInterrupting,
    Intermediate,
    IntermediateNonInterrupting,
    IntermediateThrowing,
    End,
}

/// What starts an event or comes of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    None,
    Message,
    Timer,
    Error,
    Escalation,
    Cancel,
    Compensation,
    Conditional,
    Link,
    Signal,
    Terminate,
    Multiple,
    ParallelMultiple,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gateway {
    Exclusive,
    Inclusive,
    Parallel,
    Complex,
    /// One that waits for one of several events.
    EventBased,
    /// The same at the start of a process.
    ExclusiveEventStart,
    ParallelEventStart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataRole {
    Plain,
    Input,
    Output,
}

/// A connector.
#[derive(Debug, PartialEq)]
pub struct Link {
    pub label: Label,
    pub kind: LinkKind,
    pub from: End,
    pub to: End,
    /// The points of its path, two or more, or none when DiaCraft routes it.
    pub path: Vec<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    Sequence(Condition),
    Message,
    Association(Direction),
    Data,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    None,
    Default,
    Expression,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    None,
    One,
    Both,
}

/// What an end of a connector is at, as a place in the page's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Node(usize),
    Pool(usize),
    Lane {
        pool: usize,
        lane: usize,
    },
    /// Another connector, which holds no glue: the end stands at the middle of it, on a page without positions.
    Link(usize),
    /// Nothing that holds glue: the end stands where the connector's own path ends.
    Free,
}

/// The shapes of one process on a page without positions.
#[derive(Debug, Default, PartialEq)]
pub struct Area {
    /// The pool round them. Without one they are laid out as a graph.
    pub pool: Option<usize>,
    /// The flow nodes but the boundary events, in the order of the file.
    pub steps: Vec<Step>,
    /// Data and annotations: they stand under the lanes of a pool, and are laid out with the rest where there is none.
    pub loose: Vec<usize>,
}

/// A flow node in the grid of a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub node: usize,
    /// Its lane, from 0.
    pub lane: usize,
    /// The length of the longest chain of sequence flows to it.
    pub rank: usize,
}

/// A place or a length on the page, in inches, x to the right and y up.
pub type Point = (f64, f64);

impl Frame {
    pub fn left(&self) -> f64 {
        self.centre.0 - self.size.0 / 2.0
    }

    pub fn top(&self) -> f64 {
        self.centre.1 + self.size.1 / 2.0
    }
}
