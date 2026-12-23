//! What a scale or a size in the table rests on, strongest first.

/// What a scale or a size in the table rests on, strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grade {
    /// Drops on template pages (Part 3 and the supplemental checks) that this scale reproduces with the master's blank-page size.
    Measured,
    /// The stencil's own size lists or rows stand in this ratio to the dropped sizes.
    Lists,
    /// A public sample drawing's copy of the stencil's masters holds this scale.
    Sample,
    /// The dropped sizes times the ratio give believable real sizes (low confidence).
    Plausible,
    /// A project rule of the specification (the provisional symbol scales, the drawing aids at 1:1).
    Rule,
    /// No source gives it: DiaCraft's provisional choice (and the like), said as `unknown`.
    Unknown,
}
