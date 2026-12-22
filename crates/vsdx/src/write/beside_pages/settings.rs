//! The Snap & Glue words of `DocumentSettings` in the document part.
//!
//! A save patches the file's own `DocumentSettings` element ([`patch_words`]): a word that differs is given the new text where it sits, a word the
//! element lacks is added where files put it (in the order of `ORDER`), a word the model dropped is taken out, and nothing else of the element or the
//! part changes (its attributes, a child this crate does not know, a blank between two children, a word that is the same). A file with no
//! `DocumentSettings` is given one, first in the document, as every sample holds it. A new drawing's skeleton writes the same words
//! ([`words_el`]). A save that changes only words changes only the bytes of those words ([`patch_bytes`]).

use std::sync::Arc;

use diacraft_doc::{MAX_SNAP_ANGLES_READ, SnapWords, is_other_namespace, namespace_attribute};
use diacraft_opc::xml::{self, El, Node, SpanKind, XmlLimits};
use diacraft_sort::SharedSort as _;

use crate::ns::Scope;
use crate::write::trees::build::element;
use crate::write::{R, WriteError, trees::build};

/// The element that holds the words.
const SETTINGS: &str = "DocumentSettings";

/// The list of isometric angles, and an angle of it.
const ANGLES: &str = "SnapAngles";
const ANGLE: &str = "SnapAngle";

/// The words in the order files write them, with the list of angles in its place, so that an added word lands in the right slot among the children.
const ORDER: [&str; 5] = ["GlueSettings", "SnapSettings", "SnapExtensions", "SnapAngles", "DynamicGridEnabled"];

/// The warning for words left alone.
const LEFT: &str = "DiaCraft's Snap and Glue options were not saved: the file's DocumentSettings holds an element named like one of them in a namespace this build does not read as the file's own, and the model and the writer would not agree on which element is the word, so the words were left as the file has them";

/// What [`patch_words`] did.
pub(in crate::write) enum Patched {
    /// The `DocumentSettings` says the words.
    Done,
    /// Nothing was written: the model and the writer would not have meant the same element by a word, and the text says why, for a warning.
    Left(&'static str),
}

/// What the document part's tree held of `DocumentSettings` before the words were patched: the kinds of the root's children, where the element is among them,
/// and the element itself, so that its bytes can be found ([`patch_bytes`]).
pub(in crate::write) struct Before {
    kinds: Vec<SpanKind>,
    at: usize,
    settings: El,
}

/// A word's element name and the text the model gives it, for the four words the model holds.
fn named(words: &SnapWords) -> [(&'static str, Option<&str>); 4] {
    [
        ("GlueSettings", words.glue.as_deref()),
        ("SnapSettings", words.snap.as_deref()),
        ("SnapExtensions", words.extensions.as_deref()),
        ("DynamicGridEnabled", words.dynamic_grid.as_deref()),
    ]
}

/// The list of angles as an element: a `SnapAngle` for each, and an empty `SnapAngles` for none.
fn angles_el(angles: &[Arc<str>]) -> El {
    let children = angles.iter().map(|a| Node::El(element(ANGLE, Vec::new(), vec![Node::Text(a.to_string())]))).collect();
    element(ANGLES, Vec::new(), children)
}

/// The texts of the angles a `SnapAngles` element lists, as the model reads them; `None` for one that holds something else than angles (an attribute, another element,
/// an angle that is no plain text), which the model reads as no angle and nothing writes over.
fn angles_in(list: &El, sc: &Scope) -> Option<Vec<String>> {
    let plain = |n: &Node| match n {
        Node::El(a) => sc.enter(a).is(a, ANGLE) && a.attrs.is_empty() && a.children.iter().all(|c| matches!(c, Node::Text(_) | Node::CData(_))),
        Node::Text(t) => t.trim().is_empty(),
        _ => false,
    };
    let angles = || list.children.iter().filter_map(|n| if let Node::El(a) = n { Some(a.text().trim().to_owned()) } else { None });
    (list.attrs.is_empty() && list.children.iter().all(plain)).then(|| angles().take(MAX_SNAP_ANGLES_READ).collect())
}

/// Whether a list that says `held` (as [`angles_in`] gives it) says `angles`.
fn says(held: Option<&[String]>, angles: &[Arc<str>]) -> bool {
    held.unwrap_or_default().iter().map(String::as_str).eq(angles.iter().map(|a| &**a))
}

/// Brings the list of angles among `children` to say `angles`; a list that says them already is not touched, and neither is one that is no plain list.
fn patch_angles(children: &mut Vec<Node>, sc: &Scope, prefix: &str, angles: &[Arc<str>]) {
    let at = children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, ANGLES)));
    let mut made = angles_el(angles);
    build::with_prefix(&mut made, prefix);
    match at.and_then(|at| children.get_mut(at)) {
        Some(Node::El(list)) => {
            let held = angles_in(list, &sc.enter(list));
            if held.is_some() && !says(held.as_deref(), angles) {
                list.children = made.children;
            }
        }
        _ if angles.is_empty() => {}
        _ => {
            let at = place_for(children, sc, ANGLES);
            children.insert(at, Node::El(made));
        }
    }
}

/// The children of a new drawing's `DocumentSettings` for these words: the elements, in the order files write them, for the words the model has, with the
/// `SnapAngles` between `SnapExtensions` and `DynamicGridEnabled` that every sample holds, empty for a drawing with no angle. None for a
/// model with no word and no angle.
pub(in crate::write) fn words_el(words: &SnapWords) -> Vec<Node> {
    let given = named(words);
    if given.iter().all(|(_, text)| text.is_none()) && words.angles.is_empty() {
        return Vec::new();
    }
    ORDER
        .iter()
        .filter_map(|name| {
            if *name == ANGLES {
                return Some(Node::El(angles_el(&words.angles)));
            }
            let text = given.iter().find(|(n, _)| n == name).and_then(|(_, text)| *text)?;
            Some(Node::El(element(name, Vec::new(), vec![Node::Text(text.to_owned())])))
        })
        .collect()
}

/// Whether `e` is the element the **model** means by `local`: that local name, and not a namespace of another application declared on the element itself
/// (`diacraft_doc::is_other_namespace`, the one rule).
fn model_means(e: &El, local: &str) -> bool {
    e.is(local) && !e.attr(&namespace_attribute(&e.name)).is_some_and(is_other_namespace)
}

/// The position of the element called `local` among `children`, if the model and the namespace-aware writer pick the same one (or both pick none):
/// `Err(())` when they pick different elements, and the words are then not written.
fn agreed(children: &[Node], sc: &Scope, local: &str) -> Result<Option<usize>, ()> {
    let model = children.iter().position(|n| matches!(n, Node::El(e) if model_means(e, local)));
    let writer = children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, local)));
    if model == writer { Ok(writer) } else { Err(()) }
}

/// Where a child called `name` goes in `children`: after the last child that files write before it, else before the first they write after it, else
/// at the end.
fn place_for(children: &[Node], sc: &Scope, name: &str) -> usize {
    let rank = |n: &str| ORDER.iter().position(|o| *o == n);
    let Some(mine) = rank(name) else { return children.len() };
    let known = |c: &Node| match c {
        Node::El(el) => ORDER.iter().position(|o| sc.enter(el).is(el, o)),
        _ => None,
    };
    if let Some(at) = children.iter().rposition(|c| known(c).is_some_and(|r| r < mine)) {
        return at + 1;
    }
    children.iter().position(|c| known(c).is_some_and(|r| r > mine)).unwrap_or(children.len())
}

/// Brings the `DocumentSettings` of the document part `root` to say `words`. `prefix` is the document element's own, so that an element made here
/// is written as the file writes its names.
pub(in crate::write) fn patch_words(root: &mut El, sc: &Scope, prefix: &str, words: &SnapWords) -> R<Patched> {
    // The element the model reads and the element the writer would write must be the same one, for the settings and for each word.
    let Ok(at) = agreed(&root.children, sc, SETTINGS) else { return Ok(Patched::Left(LEFT)) };
    let at = match at {
        Some(at) => at,
        None => {
            let mut made = element(SETTINGS, Vec::new(), words_el(words));
            if made.children.is_empty() {
                return Ok(Patched::Done);
            }
            build::with_prefix(&mut made, prefix);
            root.children.insert(0, Node::El(made));
            return Ok(Patched::Done);
        }
    };
    let Some(Node::El(settings)) = root.children.get_mut(at) else {
        return Err(WriteError::Mismatch("the document's settings went away"));
    };
    let inner = sc.enter(settings);
    if named(words).iter().any(|(name, _)| agreed(&settings.children, &inner, name).is_err()) || agreed(&settings.children, &inner, ANGLES).is_err() {
        return Ok(Patched::Left(LEFT));
    }
    patch_angles(&mut settings.children, &inner, prefix, &words.angles);
    for (name, wanted) in named(words) {
        let child = settings.children.iter().position(|n| matches!(n, Node::El(e) if inner.enter(e).is(e, name)));
        match (child, wanted) {
            (Some(at), Some(text)) => {
                if let Some(Node::El(el)) = settings.children.get_mut(at)
                    && el.text().trim() != text
                {
                    // The blanks round the old text stay, as they do when the bytes are patched in place.
                    let old = el.text();
                    let blank = old.trim().is_empty();
                    let lead = if blank { "" } else { &old[..old.len() - old.trim_start().len()] };
                    let trail = if blank { "" } else { &old[old.trim_end().len()..] };
                    el.children = vec![Node::Text(format!("{lead}{text}{trail}"))];
                }
            }
            (Some(at), None) => {
                settings.children.remove(at);
            }
            (None, Some(text)) => {
                let mut made = element(name, Vec::new(), vec![Node::Text(text.to_owned())]);
                build::with_prefix(&mut made, prefix);
                let at = place_for(&settings.children, &inner, name);
                settings.children.insert(at, Node::El(made));
            }
            (None, None) => {}
        }
    }
    Ok(Patched::Done)
}

/// The tree's `DocumentSettings` as it is now, if it has one.
pub(in crate::write) fn snapshot(root: &El, sc: &Scope) -> Option<Before> {
    let at = root.children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, SETTINGS)))?;
    let Some(Node::El(settings)) = root.children.get(at) else { return None };
    Some(Before { kinds: root.children.iter().map(SpanKind::from).collect(), at, settings: settings.clone() })
}

/// The part's own `bytes` with the text of each word that differs from `words` replaced in place, and nothing else changed; `None` when that cannot be done
/// or does not give the tree `after`, the root the words were patched into, and the tree is to be written instead.
///
/// It is tried when the document part's tree is otherwise as it was, and only for a word that is there, whose element has no attribute and holds
/// plain text. Every other byte of the part (the spelling of an empty element, the quotes, the line ends, the white space between elements) is
/// the file's. A word that is added, taken out or written with a reference has the tree written instead.
pub(in crate::write) fn patch_bytes(bytes: &[u8], before: &Before, sc: &Scope, words: &SnapWords, after: &El) -> Option<Vec<u8>> {
    let root_spans = xml::child_spans(bytes, before.kinds.len())?;
    if root_spans.children.len() != before.kinds.len() || !root_spans.children.iter().zip(&before.kinds).all(|((kind, _, _), seen)| kind == seen) {
        return None;
    }
    let &(SpanKind::Element, a, b) = root_spans.children.get(before.at)? else { return None };
    let slice = bytes.get(a..b)?;
    let spans = xml::child_spans(slice, before.settings.children.len())?;
    if spans.children.len() != before.settings.children.len()
        || !spans.children.iter().zip(&before.settings.children).all(|((kind, _, _), node)| *kind == SpanKind::from(node))
    {
        return None;
    }
    let inner = sc.enter(&before.settings);
    // A list of angles that changed is the tree's.
    let held = before.settings.children.iter().find_map(|n| match n {
        Node::El(e) if inner.enter(e).is(e, ANGLES) => angles_in(e, &inner.enter(e)),
        _ => None,
    });
    if !says(held.as_deref(), &words.angles) {
        return None;
    }
    let mut edits: Vec<(usize, usize, &str)> = Vec::new();
    for (name, wanted) in named(words) {
        let at = before.settings.children.iter().position(|n| matches!(n, Node::El(e) if inner.enter(e).is(e, name)));
        let (at, text) = match (at, wanted) {
            (None, None) => continue,
            // A word added or taken out is the tree's.
            (None, Some(_)) | (Some(_), None) => return None,
            (Some(at), Some(text)) => (at, text),
        };
        let Some(Node::El(el)) = before.settings.children.get(at) else { return None };
        if el.text().trim() == text {
            continue;
        }
        if !el.attrs.is_empty() || !matches!(el.children.as_slice(), [Node::Text(_)]) || !text.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        {
            return None;
        }
        let &(SpanKind::Element, c, d) = spans.children.get(at)? else { return None };
        let element = slice.get(c..d)?;
        let open_end = element.iter().position(|c| *c == b'>')?;
        let close_start = element.windows(2).rposition(|w| w == b"</")?;
        if close_start <= open_end || element.get(open_end.checked_sub(1)?) == Some(&b'/') {
            return None;
        }
        let content = element.get(open_end + 1..close_start)?;
        if content.iter().any(|c| *c == b'&' || *c == b'<') || content.iter().all(u8::is_ascii_whitespace) {
            return None;
        }
        let lead = content.iter().take_while(|c| c.is_ascii_whitespace()).count();
        let trail = content.iter().rev().take_while(|c| c.is_ascii_whitespace()).count();
        edits.push((a + c + open_end + 1 + lead, a + c + close_start - trail, text));
    }
    if edits.is_empty() {
        return None;
    }
    // From the last to the first, so that the offsets of the others hold.
    edits.shared_sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut out = bytes.to_vec();
    for (start, end, text) in edits {
        out.splice(start..end, text.bytes());
    }
    // The check: what was written reads as the tree the words were patched into.
    let reread = xml::parse_with(&out, &XmlLimits::default()).ok()?;
    (reread == *after).then_some(out)
}
