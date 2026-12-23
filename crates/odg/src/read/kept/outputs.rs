//! The fingerprints of the native outputs a shape's markup has, for tier 3: what the reader compares the
//! fingerprints the shape's own style carries with (`ext::tier3::judge`).
//!
//! They are made **once for a shape and only for what its fingerprints ask** (`ext::tier3::Needs`): the outline from the shape's element and its geometry
//! element, the text from the text the reader just read natively, the name from the `draw:name` it took, and each cell from the sheet the markup gave, all before
//! tier 2 is put over them. Every byte an outline's fingerprint reads is charged to the document's budget before it is read, and every element looked at is an
//! item.

use diacraft_container::xml::El;
use diacraft_doc::{Shape, Sheet};

use crate::error::OdgError;
use crate::ext::fingerprint::{
    Outline, OutlineFp, OutlineKind, cell_fp, format_fp, is_shadow_cell, name_fp, other_marker_fp, outline_parts, picture_fp, plain_format_fp,
    plain_of, shadow_fp, text_fp,
};
use crate::ext::tier3::{Natives, Needs};
use crate::read::Reader;
use crate::read::kept::stamps::charge;
use crate::read::values::names::{Names, Ns};

/// The natives `needs` asks of the shape `el`, whose outline (if it has one) is of `kind`.
pub(in crate::read) fn natives<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    kind: Option<OutlineKind>,
    (shape, sheet, other_ends): (&Shape, &Sheet, &[&'static str]),
    needs: &Needs,
) -> Result<Natives, OdgError> {
    let mut out = Natives::default();
    if needs.outline
        && let Some(kind) = kind
    {
        out.outline = outline_of(r, names, el, kind)?;
    }
    if needs.text {
        let plain = shape.text.as_deref().map(plain_of).unwrap_or_default();
        r.take_model_bytes(plain.len())?;
        out.text = Some(text_fp(&plain));
    }
    if needs.format {
        // The formatting of the text as the markup says it: the rows the markup gave, before tier 2 is put over them. A part walked is an item.
        let mut steps = 0u64;
        out.format = Some(match shape.text.as_deref() {
            Some(text) => format_fp(text, sheet, &mut steps, &mut r.ext.formats),
            None => plain_format_fp(0),
        });
        let hashed = r.ext.formats.take_hashed();
        charge(r, hashed)?;
        let held = r.ext.formats.take_held();
        r.holds_for_later(held);
        r.take_items(usize::try_from(steps).unwrap_or(usize::MAX))?;
    }
    if needs.foreign {
        // The picture the markup shows: its length and its first eight bytes (the foreign data of the shape sits beside it).
        out.foreign = Some(picture_fp(shape.foreign.as_deref().and_then(|f| f.picture.as_deref()).map(|p| &p.bytes[..])));
    }
    if needs.name {
        out.name = Some(name_fp(shape.name_u.as_deref()));
    }
    for name in &needs.cells {
        r.take_items(1)?;
        // A line end whose marker is not DiaCraft's own holds the stand-in 4, as DiaCraft's own number 4 does: they are told apart by the marker.
        let fp = if other_ends.contains(&name.as_str()) {
            other_marker_fp(name)
        } else if is_shadow_cell(name) {
            // The shadow's items are judged by the shadow the markup says, not each by one attribute.
            shadow_fp(name, sheet)
        } else {
            cell_fp(name, sheet.cells.get(name.as_str()))
        };
        out.cells.insert(name.clone(), fp);
    }
    Ok(out)
}

/// The fingerprint of the outline of the element `el`: a custom shape's geometry element, a path's `svg:d`, a polygon's or polyline's `draw:points`. `None` when
/// a custom shape has no geometry element.
fn outline_of<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, kind: OutlineKind) -> Result<Option<OutlineFp>, OdgError> {
    match kind {
        OutlineKind::Path | OutlineKind::Points => {
            let attrs = names.attrs(el);
            let mut o = Outline::new(kind);
            o.path = if kind == OutlineKind::Path { attrs.peek(Ns::Svg, "d") } else { attrs.peek(Ns::Draw, "points") };
            o.view_box = attrs.peek(Ns::Svg, "viewBox");
            r.take_model_bytes(o.bytes())?;
            Ok(Some(outline_parts(&o)))
        }
        OutlineKind::Custom => {
            let mut found = None;
            for child in el.elements() {
                r.take_items(1)?;
                let mark = names.enter(child);
                let is = names.is(child, Ns::Draw, "enhanced-geometry");
                names.leave(mark);
                if is {
                    found = Some(child);
                    break;
                }
            }
            let Some(eg) = found else { return Ok(None) };
            let mark = names.enter(eg);
            let made = custom_outline(r, names, eg);
            names.leave(mark);
            made
        }
    }
}

/// The outline of a `draw:enhanced-geometry` element, `names` being in its scope.
fn custom_outline<'t>(r: &mut Reader, names: &mut Names<'t>, eg: &'t El) -> Result<Option<OutlineFp>, OdgError> {
    let attrs = names.attrs(eg);
    let mut o = Outline::new(OutlineKind::Custom);
    o.path = attrs.peek(Ns::Draw, "enhanced-path");
    o.view_box = attrs.peek(Ns::Svg, "viewBox");
    o.shape_type = attrs.peek(Ns::Draw, "type");
    o.modifiers = attrs.peek(Ns::Draw, "modifiers");
    for child in eg.elements() {
        r.take_items(1)?;
        let mark = names.enter(child);
        match names.element(child) {
            (Ns::Draw, "equation") => {
                let a = names.attrs(child);
                o.equations.push((a.peek(Ns::Draw, "name").unwrap_or_default(), a.peek(Ns::Draw, "formula").unwrap_or_default()));
            }
            (Ns::Draw, "handle") => {
                let a = names.attrs(child);
                r.take_items(a.len())?;
                o.handles.push(a.iter().map(|x| (x.local, x.value)).collect());
            }
            _ => {}
        }
        names.leave(mark);
    }
    r.take_model_bytes(o.bytes())?;
    Ok(Some(outline_parts(&o)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/outputs/tests.rs"]
mod tests;
