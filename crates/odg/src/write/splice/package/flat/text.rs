//! DiaCraft's extension written as XML text for a flat document: a walk of the element's nodes on a stack of its own, its depth bounded.

use super::super::super::super::WriteError;
use super::super::super::escape_value;
use super::{MOST_EXTENSION_DEPTH, RawElement, RawNode, is_name};

/// One step of the walk over the element's nodes.
pub(super) enum Step<'a> {
    Open(&'a RawElement),
    Close(&'a str),
    Node(&'a RawNode),
}

/// What the walk holds as it writes the element's text.
pub(super) struct Walk<'a> {
    pub(super) out: String,
    pub(super) stack: Vec<Step<'a>>,
    pub(super) depth: usize,
}

/// A start tag: its name, its attributes and its children, the children put on the stack.
pub(super) fn open<'a>(walk: &mut Walk<'a>, el: &'a RawElement) -> Result<(), WriteError> {
    walk.depth += 1;
    if walk.depth > MOST_EXTENSION_DEPTH {
        return Err(WriteError::Unsupported("DiaCraft's extension nested deeper than a document can hold"));
    }
    if !is_name(&el.name) {
        return Err(WriteError::Unsupported("DiaCraft's extension holds an element whose name is no XML name"));
    }
    walk.out.push('<');
    walk.out.push_str(&el.name);
    for (name, value) in el.attrs.iter() {
        if !is_name(name) {
            return Err(WriteError::Unsupported("DiaCraft's extension holds an attribute whose name is no XML name"));
        }
        walk.out.push(' ');
        walk.out.push_str(name);
        walk.out.push_str("=\"");
        walk.out.push_str(&escape_value(value, b'"'));
        walk.out.push('"');
    }
    if el.children.is_empty() {
        walk.out.push_str("/>");
        walk.depth -= 1;
    } else {
        walk.out.push('>');
        walk.stack
            .try_reserve(el.children.len().saturating_add(1))
            .map_err(|_| WriteError::Limit { what: "memory for DiaCraft's extension", max: 0 })?;
        walk.stack.push(Step::Close(&el.name));
        walk.stack.extend(el.children.iter().rev().map(Step::Node));
    }
    Ok(())
}

/// An end tag: the depth comes back and the name is written out.
pub(super) fn close(walk: &mut Walk<'_>, name: &str) {
    walk.depth = walk.depth.saturating_sub(1);
    walk.out.push_str("</");
    walk.out.push_str(name);
    walk.out.push('>');
}

/// A node of the element: an element as a start tag, or the text, comment or instruction as XML text.
pub(super) fn node<'a>(walk: &mut Walk<'a>, node: &'a RawNode) -> Result<(), WriteError> {
    match node {
        RawNode::Element(el) => open(walk, el),
        RawNode::Text(text) => {
            walk.out.push_str(&crate::write::splice::shapes::alt::content(text));
            Ok(())
        }
        RawNode::Comment(text) => {
            if text.contains("--") || text.ends_with('-') {
                return Err(WriteError::Unsupported("DiaCraft's extension holds a comment that XML does not allow"));
            }
            walk.out.push_str("<!--");
            walk.out.push_str(text);
            walk.out.push_str("-->");
            Ok(())
        }
        RawNode::Pi { target, data } => {
            if !is_name(target) || target.eq_ignore_ascii_case("xml") || data.contains("?>") {
                return Err(WriteError::Unsupported("DiaCraft's extension holds a processing instruction that XML does not allow"));
            }
            walk.out.push_str("<?");
            walk.out.push_str(target);
            if !data.is_empty() {
                walk.out.push(' ');
                walk.out.push_str(data);
            }
            walk.out.push_str("?>");
            Ok(())
        }
    }
}
