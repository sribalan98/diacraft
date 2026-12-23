//! The outlines of nodes and the ways the text asks for them.

mod named;

use crate::cursor::Cursor;
use crate::error::Refusal;
use crate::label::Written;

pub(crate) use named::named;

/// The pairs, a longer opening before one it starts with.
const BRACKETS: [Brackets; 12] = [
    Brackets { open: "(((", closes: &[(")))", Asked::approximate(Outline::DoubleCircle, "double circle"))] },
    Brackets { open: "((", closes: &[("))", Asked::exact(Outline::Circle))] },
    Brackets { open: "([", closes: &[("])", Asked::exact(Outline::Terminator))] },
    Brackets { open: "(", closes: &[(")", Asked::approximate(Outline::Rounded, "round"))] },
    Brackets { open: "[[", closes: &[("]]", Asked::exact(Outline::Subroutine))] },
    Brackets { open: "[(", closes: &[(")]", Asked::exact(Outline::Cylinder))] },
    Brackets { open: "[/", closes: &[("/]", Asked::exact(Outline::LeanRight)), ("\\]", Asked::exact(Outline::Trapezoid))] },
    Brackets { open: "[\\", closes: &[("\\]", Asked::exact(Outline::LeanLeft)), ("/]", Asked::exact(Outline::ManualOperation))] },
    Brackets { open: "[", closes: &[("]", Asked::exact(Outline::Process))] },
    Brackets { open: "{{", closes: &[("}}", Asked::exact(Outline::Hexagon))] },
    Brackets { open: "{", closes: &[("}", Asked::exact(Outline::Decision))] },
    Brackets { open: ">", closes: &[("]", Asked::approximate(Outline::Asymmetric, "odd"))] },
];

/// The outline of a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outline {
    #[default]
    Process,
    Rounded,
    Terminator,
    Subroutine,
    Cylinder,
    Circle,
    /// A box whose left side is a notch that points in.
    Asymmetric,
    Decision,
    Hexagon,
    LeanRight,
    LeanLeft,
    /// A trapezoid wide at the bottom.
    Trapezoid,
    /// A trapezoid wide at the top.
    ManualOperation,
    DoubleCircle,
    Document,
    Documents,
    Delay,
    Display,
    InternalStorage,
    ManualInput,
    CrossedCircle,
    Triangle,
    /// A triangle that points down.
    FlippedTriangle,
    /// A block of text with no line and no fill.
    Text,
    SmallCircle,
    /// A small circle filled in the colour of its line, its label hidden.
    FilledCircle,
}

/// An outline that is asked for, and the name it is counted by where the drawing has a stand-in for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Asked<'a> {
    pub(crate) outline: Outline,
    pub(crate) stands_for: Option<&'a str>,
}

/// A way to write a node's brackets: the opening one, and each closing one with the outline the pair asks for.
struct Brackets {
    open: &'static str,
    closes: &'static [(&'static str, Asked<'static>)],
}

impl Asked<'_> {
    const fn exact(outline: Outline) -> Asked<'static> {
        Asked { outline, stands_for: None }
    }

    const fn approximate(outline: Outline, name: &'static str) -> Asked<'static> {
        Asked { outline, stands_for: Some(name) }
    }
}

/// Reads the brackets of a node at `cursor`, with the label in them. `None` when no bracket stands there.
pub(crate) fn bracketed<'a>(cursor: &mut Cursor<'a>) -> Result<Option<(Asked<'static>, Written<'a>)>, Refusal> {
    let opened = cursor.at;
    let Some(brackets) = BRACKETS.iter().find(|brackets| cursor.eat(brackets.open)) else { return Ok(None) };
    if brackets.open == "[" && cursor.peek() == Some('|') {
        return Err(Refusal::syntax(opened, "a node with fields in [|...|] is not read"));
    }
    let close = |cursor: &mut Cursor<'a>| brackets.closes.iter().find(|(close, _)| cursor.eat(close)).map(|(_, asked)| *asked);
    if let Some(label) = Written::quoted(cursor)? {
        cursor.skip_space();
        let asked = close(cursor).ok_or_else(|| Refusal::syntax(opened, "the closing bracket of the node is expected after its text in quotes"))?;
        return Ok(Some((asked, label)));
    }
    let text = cursor.at;
    loop {
        let end = cursor.at;
        if let Some(asked) = close(cursor) {
            return Ok(Some((asked, Written::plain(cursor.between(text, end)))));
        }
        match cursor.peek() {
            None => return Err(Refusal::syntax(opened, "the bracket of the node is not closed")),
            Some('[' | ']' | '(' | ')' | '{' | '}' | '|' | '"') => {
                return Err(Refusal::syntax(opened, "a bracket, a bar or a quote in the text of a node needs the whole text in double quotes"));
            }
            Some(c) => cursor.take(c.len_utf8()),
        };
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/outline/tests.rs"]
mod tests;
