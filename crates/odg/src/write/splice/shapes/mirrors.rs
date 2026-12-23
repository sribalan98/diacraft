//! The mirrors and the turn of the text of a held `draw:enhanced-geometry`, made the session's.
//!
//! A custom shape the `.odg` reader made keeps the geometry element its file had, and the model writer writes it back while its stamp (the `Geometry` rows and the equations) matches. The
//! element says three things the stamp does not cover, and the session can change each without a row changing: its mirrors (`draw:mirror-horizontal` and `draw:mirror-vertical`, which the
//! reader gives back as `FlipX` and `FlipY`), and the turn of its text (`draw:text-rotate-angle`, which the reader gives back as `TxtAngle` beside the flips,
//! [`crate::read::text_turn_beside_flips`]). Written as the file had them, a flip made in the session was in no file: the shape came back unflipped, with nothing said.
//!
//! [`mirrored`] makes the element say what the shape has now, and leaves it as it was when it says that already. [`changes`] is what has to change, for both writers: the model writer
//! makes the element with it ([`mirrored`]), and a save into the file edits the element's start tag with it (`write::flip`).

use diacraft_doc::{RawAttrs, RawElement};

use super::super::super::markup::scan::DRAW_URI;
use crate::read::text_turn_beside_flips;
use crate::read::values::units::{angle_degrees, boolean};

/// The words of the refusal of a text on a shape whose geometry is a fontwork: the reader reads no text from it (the shape is a foreign object on its frame), so
/// a text written would be read back as none. The save into a file refuses the same text on an object frame (`picture_words::WORDS_OBJECT_FRAME`).
pub(crate) const WORDS_OBJECT_TEXT: &str =
    "a text on a shape whose geometry is a fontwork (the file's readers read no text from such a shape, so the text would be lost)";

/// The value of the attribute `local` of the drawing namespace on the element: under the prefix of the element's own name (the attribute is in the namespace the element is in), and,
/// for a name with none, under a prefix the element declares for the namespace, or `draw`, the conventional one.
fn attr_of<'a>(el: &'a RawElement, local: &str) -> Option<&'a str> {
    match el.name.split_once(':') {
        Some((prefix, _)) => el.attrs.get(&format!("{prefix}:{local}")),
        None => el
            .attrs
            .iter()
            .find(|(name, _)| {
                name.split_once(':').is_some_and(|(p, l)| l == local && (p == "draw" || el.attrs.get(&format!("xmlns:{p}")) == Some(DRAW_URI)))
            })
            .map(|(_, value)| value),
    }
}

/// The prefix a drawing attribute is written under on the element, and the declaration to add with it when it has none: the element's own name's; for a name with none, one the element
/// declares for the drawing namespace; else `draw`, or the first of `draw1`, `draw2` and on that no declaration and no attribute of the element uses, declared on it (the
/// bullet on flips, item 1).
pub(super) fn prefix_for(el: &RawElement) -> (String, Option<(String, String)>) {
    if let Some((prefix, _)) = el.name.split_once(':') {
        return (prefix.to_owned(), None);
    }
    if let Some(declared) = el.attrs.iter().find_map(|(name, value)| name.strip_prefix("xmlns:").filter(|_| value == DRAW_URI)) {
        return (declared.to_owned(), None);
    }
    let used = |p: &str| el.attrs.iter().any(|(name, _)| name.strip_prefix("xmlns:") == Some(p) || name.split_once(':').is_some_and(|(q, _)| q == p));
    let mut prefix = "draw".to_owned();
    let mut n = 0u32;
    while used(&prefix) && n < 1024 {
        n += 1;
        prefix = format!("draw{n}");
    }
    let declaration = (format!("xmlns:{prefix}"), DRAW_URI.to_owned());
    (prefix, Some(declaration))
}

/// Whether the element is an object the reader does not draw: a fontwork (`draw:text-path` true). An extrusion is an ordinary custom shape.
pub(crate) fn is_object(el: &RawElement) -> bool {
    attr_of(el, "text-path").and_then(boolean).unwrap_or(false)
}

/// The two mirrors an element says as the reader reads them: `false` for an attribute that is not `true`.
pub(crate) fn mirrors_of(el: &RawElement) -> (bool, bool) {
    let flag = |local: &str| attr_of(el, local).and_then(boolean).unwrap_or(false);
    (flag("mirror-horizontal"), flag("mirror-vertical"))
}

/// The turn of the text the element says, in degrees as the file writes it (`draw:text-rotate-angle`), 0 when it says none or none that reads.
fn text_turn_of(el: &RawElement) -> f64 {
    attr_of(el, "text-rotate-angle").and_then(angle_degrees).unwrap_or(0.0)
}

/// The turn of a custom shape's text the file says (`draw:text-rotate-angle`, degrees) for the reader to give `txt` degrees (`TxtAngle`) beside the flips: the inverse of
/// [`text_turn_beside_flips`], in (-180, 180].
pub(crate) fn file_text_turn(txt: f64, flip_x: bool, flip_y: bool) -> f64 {
    let turn = if flip_y { txt - 180.0 } else { txt };
    let file = if flip_x != flip_y { -turn } else { turn };
    let r = file.rem_euclid(360.0);
    // What a computation leaves past nine places is noise.
    let r = (r * 1.0e9).round() / 1.0e9;
    if r > 180.0 { r - 360.0 } else { r }
}

/// Whether two turns in degrees are the same turn, a whole turn apart or not.
fn same_turn(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(360.0);
    d < 1.0e-7 || 360.0 - d < 1.0e-7
}

/// What a geometry element whose drawing attributes `attr` reads (by local name) has to change to say the shape's flips (`flip`: `FlipX`, `FlipY`) and, when `txt` is given (`TxtAngle`,
/// degrees, counterclockwise; `None` for an object the reader reads no text from, whose text turn is left as it is), a turn of its text that reads as it beside them: each attribute to
/// write, by local name, with its value. Nothing when it says them already. A mirror that is not wanted is written `false` where the element wrote one and is left out where it wrote none.
pub(crate) fn changes(attr: impl Fn(&str) -> Option<String>, flip: (bool, bool), txt: Option<f64>) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for (local, want) in [("mirror-horizontal", flip.0), ("mirror-vertical", flip.1)] {
        match attr(local) {
            Some(written) if boolean(&written) != Some(want) => out.push((local, want.to_string())),
            Some(_) => {}
            None if want => out.push((local, "true".to_owned())),
            None => {}
        }
    }
    if let Some(txt) = txt {
        let now = attr("text-rotate-angle").and_then(|t| angle_degrees(&t)).unwrap_or(0.0);
        // The text reads as `txt` beside the flips it will have: with the file's own number when that gives it, and else with the one that does.
        if !same_turn(text_turn_beside_flips(now, flip.0, flip.1), txt) {
            out.push(("text-rotate-angle", degrees(file_text_turn(txt, flip.0, flip.1))));
        }
    }
    out
}

/// Whether the element says the shape's mirrors (`flip`: `FlipX`, `FlipY`) and a turn of its text that reads as the shape's `TxtAngle` (`txt`, degrees; `None` for an object whose text
/// turn is left as it is) beside them. A copy of it made by [`mirrored`] is needed exactly when it does not.
pub(crate) fn differs(el: &RawElement, flip: (bool, bool), txt: Option<f64>) -> bool {
    mirrors_of(el) != flip || txt.is_some_and(|txt| !same_turn(text_turn_beside_flips(text_turn_of(el), flip.0, flip.1), txt))
}

/// The element with its mirrors the shape's and the turn of its text the one that reads as the shape's `TxtAngle` ([`changes`]), or `None` when it says both already ([`differs`]), in
/// which case it is written as it was. **What the file says is what the reader gives back**: after the call the reader's flips of the element are `flip`, and its turn of the text, beside
/// them, is `txt`.
pub(crate) fn mirrored(el: &RawElement, flip: (bool, bool), txt: Option<f64>) -> Option<RawElement> {
    if !differs(el, flip, txt) {
        return None;
    }
    let made = changes(|local| attr_of(el, local).map(str::to_owned), flip, txt);
    if made.is_empty() {
        return None;
    }
    let (prefix, declaration) = prefix_for(el);
    let mut pairs: Vec<(String, String)> = Vec::with_capacity(el.attrs.len().saturating_add(4));
    let mut done = vec![false; made.len()];
    for (name, value) in el.attrs.iter() {
        let local = name.strip_prefix(prefix.as_str()).and_then(|rest| rest.strip_prefix(':'));
        match made.iter().position(|(l, _)| Some(*l) == local) {
            Some(at) => {
                if let Some(slot) = done.get_mut(at) {
                    *slot = true;
                }
                pairs.push((name.to_owned(), made.get(at).map_or_else(|| value.to_owned(), |(_, v)| v.clone())));
            }
            None => pairs.push((name.to_owned(), value.to_owned())),
        }
    }
    pairs.extend(declaration);
    for ((local, value), done) in made.iter().zip(done) {
        if !done {
            pairs.push((format!("{prefix}:{local}"), value.clone()));
        }
    }
    Some(RawElement { name: el.name.clone(), attrs: RawAttrs::from_pairs(pairs), children: el.children.clone() })
}

/// A turn as the file writes it: a plain number of degrees.
fn degrees(turn: f64) -> String {
    format!("{turn}")
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/shapes/mirrors/tests.rs"]
mod tests;
