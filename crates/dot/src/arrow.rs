//! The marks at the ends of an edge.

/// Most shapes one arrow name holds.
const MOST_SHAPES: usize = 4;

/// The shapes of an arrow name: the mark filled, the mark open, and whether the filled one and the open one are only near to it.
const SHAPES: [(&str, u8, u8, bool, bool); 11] = [
    ("normal", 4, 16, false, false),
    ("vee", 5, 5, false, false),
    ("dot", 10, 20, false, false),
    ("box", 11, 21, false, false),
    ("diamond", 22, 22, true, false),
    ("tee", 24, 24, false, false),
    ("crow", 27, 27, true, true),
    ("inv", 27, 27, true, true),
    ("curve", 0, 0, true, true),
    ("icurve", 0, 0, true, true),
    ("none", 0, 0, false, false),
];

/// A mark as the model numbers it, and whether the model's is only near to it, or none at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub code: u8,
    pub approximate: bool,
}

/// One shape of a name, with its modifiers.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Shape {
    is_normal: bool,
    is_none: bool,
    open: bool,
    half: bool,
    mark: u8,
    approximate: bool,
}

/// The shape `text` starts with, `[o][l|r]shape`, and the text after it.
fn shape(text: &str) -> Option<(Shape, &str)> {
    let (open, text) = text.strip_prefix('o').map_or((false, text), |rest| (true, rest));
    let (half, text) = text.strip_prefix(['l', 'r']).map_or((false, text), |rest| (true, rest));
    let (name, filled, hollow, near, hollow_near) = SHAPES.iter().find(|(name, ..)| text.starts_with(name))?;
    let (mark, approximate) = if open { (*hollow, *hollow_near) } else { (*filled, *near) };
    let found = Shape { is_normal: *name == "normal", is_none: *name == "none", open, half, mark, approximate: approximate || half };
    Some((found, text.get(name.len()..)?))
}

/// The mark called `name`, `None` when it is no arrow's name.
pub(crate) fn mark(name: &str) -> Option<Mark> {
    // The names kept from the language's earlier form.
    let name = match name {
        "empty" => "onormal",
        "invempty" => "oinv",
        "ediamond" => "odiamond",
        "open" => "vee",
        "halfopen" => "lvee",
        name => name,
    };
    let mut shapes = [Shape::default(); MOST_SHAPES];
    let mut found = 0_usize;
    let mut rest = name;
    while !rest.is_empty() {
        let (next, after) = shape(rest)?;
        *shapes.get_mut(found)? = next;
        found += 1;
        rest = after;
    }
    let shapes = shapes.get(..found)?;
    match shapes {
        [] => None,
        [one] => Some(Mark { code: one.mark, approximate: one.approximate }),
        [a, b] if a == b && a.is_normal && !a.half => Some(Mark { code: if a.open { 40 } else { 39 }, approximate: false }),
        // The first that draws anything stands for them all.
        _ => Some(
            shapes
                .iter()
                .find(|shape| !shape.is_none)
                .map_or(Mark { code: 0, approximate: false }, |shape| Mark { code: shape.mark, approximate: true }),
        ),
    }
}

/// The base, in inches, a mark of `arrowsize` on a line of `penwidth` points would have to be drawn as long as the graph's: the model draws a triangle twice its base long,
/// the base being its size class's and the weight of the line.
pub fn wanted_base(arrowsize: f64, penwidth: f64) -> f64 {
    10.0 * arrowsize / 144.0 - penwidth / 72.0
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/arrow/tests.rs"]
mod tests;
