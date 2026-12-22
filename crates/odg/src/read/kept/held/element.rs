//! The values a shape's own element gives, as held data.

use diacraft_doc::{Held, Passthrough, Sheet};

use super::{Source, Value, extrusion_pairs, intern, intern_outline, pairs_non_empty, pairs_of, pairs_read};
use crate::error::OdgError;
use crate::read::elements::shapes::{Kindof, Shared};
use crate::read::values::names::Ns;
use crate::read::{Reader, cost};

/// Charges a held value, shares its attributes and pushes it with its stamp.
fn put_held(
    r: &mut Reader,
    shared: &mut Shared,
    sheet: &Sheet,
    out: &mut Vec<Held>,
    value: Value,
    pairs: Vec<(&str, &str)>,
    kept: Passthrough,
) -> Result<(), OdgError> {
    r.take_items(cost::HELD)?;
    let attrs = intern(r, shared, &pairs)?;
    out.push(Held { group: value.group(), stamp: value.stamp(sheet), attrs, kept });
    Ok(())
}

/// The layer the shape names.
pub(super) fn layer_value(r: &mut Reader, shared: &mut Shared, src: &Source<'_, '_>, sheet: &Sheet, out: &mut Vec<Held>) -> Result<(), OdgError> {
    let a = src.attrs;
    if let Some(layer) = pairs_non_empty(pairs_of(a, &[(Ns::Draw, "layer")])) {
        put_held(r, shared, sheet, out, Value::Layer, layer, Passthrough::new())?;
    }
    Ok(())
}

/// The shape's frames and the values its kind gives.
pub(super) fn frame_and_kind_values(
    r: &mut Reader,
    shared: &mut Shared,
    src: &Source<'_, '_>,
    sheet: &Sheet,
    out: &mut Vec<Held>,
) -> Result<(), OdgError> {
    let a = src.attrs;
    // A 1-D shape's ends as written, with the transform when it has one (every segment, since the model writer judges a connector's route by them).
    if src.one_d {
        let pairs = pairs_read(r, a, &[(Ns::Svg, "x1"), (Ns::Svg, "y1"), (Ns::Svg, "x2"), (Ns::Svg, "y2"), (Ns::Draw, "transform")]);
        put_held(r, shared, sheet, out, Value::Frame1d, pairs, Passthrough::new())?;
    }
    if src.transform && !src.one_d && src.kind != Kindof::Group {
        let pairs = pairs_read(r, a, &[(Ns::Svg, "x"), (Ns::Svg, "y"), (Ns::Svg, "width"), (Ns::Svg, "height"), (Ns::Draw, "transform")]);
        put_held(r, shared, sheet, out, Value::Frame2d, pairs, Passthrough::new())?;
    }
    let has = |ns: Ns, local: &str| a.peek(ns, local).is_some();
    let centred = match src.kind {
        Kindof::Circle => has(Ns::Svg, "cx") && has(Ns::Svg, "cy") && has(Ns::Svg, "r"),
        Kindof::Ellipse => has(Ns::Svg, "cx") && has(Ns::Svg, "cy") && has(Ns::Svg, "rx") && has(Ns::Svg, "ry"),
        _ => false,
    };
    if centred {
        let pairs = pairs_read(r, a, &[(Ns::Svg, "cx"), (Ns::Svg, "cy"), (Ns::Svg, "r"), (Ns::Svg, "rx"), (Ns::Svg, "ry")]);
        put_held(r, shared, sheet, out, Value::CircleCentre, pairs, Passthrough::new())?;
    }
    match src.kind {
        Kindof::Custom if src.enhanced_geometry && !src.geometry_carried => {
            put_held(r, shared, sheet, out, Value::EnhancedGeometry, Vec::new(), Passthrough::new())?;
            if let Some(says) = src.extrusion {
                let parts = crate::extrusion::parts_digest(sheet);
                put_held(r, shared, sheet, out, Value::Extrusion, extrusion_pairs(says, &parts, src.record), Passthrough::new())?;
            }
        }
        Kindof::Connector => {
            if let Some(route) =
                pairs_non_empty(pairs_of(a, &[(Ns::Svg, "d"), (Ns::Svg, "viewBox"), (Ns::Draw, "line-skew")])).filter(|_| !src.geometry_carried)
            {
                put_held(r, shared, sheet, out, Value::Route, route, Passthrough::new())?;
            }
            // The type, or its absence: an empty value says the element wrote none.
            put_held(r, shared, sheet, out, Value::ConnectorType, pairs_of(a, &[(Ns::Draw, "type")]), Passthrough::new())?;
        }
        Kindof::Rect | Kindof::Circle | Kindof::Ellipse | Kindof::RegularPolygon => {
            if src.kind == Kindof::Rect
                && let Some(radii) = pairs_non_empty(pairs_of(a, &[(Ns::Draw, "corner-radius"), (Ns::Svg, "rx"), (Ns::Svg, "ry")]))
            {
                put_held(r, shared, sheet, out, Value::CornerRadii, radii, Passthrough::new())?;
            }
        }
        Kindof::Polyline | Kindof::Polygon => {
            if let Some(view_box) = pairs_non_empty(pairs_of(a, &[(Ns::Svg, "viewBox")])) {
                put_held(r, shared, sheet, out, Value::ViewBox, view_box, Passthrough::new())?;
            }
        }
        Kindof::Path => {
            if let Some(path) = pairs_non_empty(pairs_of(a, &[(Ns::Svg, "d"), (Ns::Svg, "viewBox")])).filter(|_| !src.geometry_carried) {
                put_held(r, shared, sheet, out, Value::PathData, path, Passthrough::new())?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// A callout, a dimension line and a 3-D scene: the element they were read from, stamped by the `Geometry` sections, and the turn and the flips the reader gave them, which the writer toggles
/// what the model has now against (the bullet on objects written again, item 1). A form control is none of these: a copy never writes it again.
pub(super) fn object_element(r: &mut Reader, shared: &mut Shared, src: &Source<'_, '_>, sheet: &Sheet, out: &mut Vec<Held>) -> Result<(), OdgError> {
    if matches!(src.kind, Kindof::Object("caption" | "measure" | "scene_3d")) && !src.geometry_carried {
        let kept = intern_outline(r, shared, src.el.name.as_str(), &[], false)?;
        put_held(r, shared, sheet, out, Value::ObjectElement, Vec::new(), kept)?;
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let flip = |name: &str| if number(name) == Some(1.0) { "1" } else { "0" };
        let angle = number("Angle").unwrap_or(0.0).to_string();
        let (width, height) = (number("Width").unwrap_or(0.0).to_string(), number("Height").unwrap_or(0.0).to_string());
        let pairs = vec![
            ("Angle", angle.as_str()),
            ("FlipX", flip("FlipX")),
            ("FlipY", flip("FlipY")),
            ("Width", width.as_str()),
            ("Height", height.as_str()),
        ];
        put_held(r, shared, sheet, out, Value::Pose, pairs, Passthrough::new())?;
    }
    Ok(())
}

/// The element the shape was read from: a plain shape's own element and the attributes beside its frame that give its outline (stamped by the `Geometry` sections:
/// a polygon, polyline or path, a rectangle, a circle or ellipse, a regular polygon and a text frame have the outline the element implies), and for any other shape the element alone.
pub(super) fn plain_element(r: &mut Reader, shared: &mut Shared, src: &Source<'_, '_>, sheet: &Sheet, out: &mut Vec<Held>) -> Result<(), OdgError> {
    let a = src.attrs;
    let plain = if src.geometry_carried {
        None
    } else {
        match src.kind {
            Kindof::Circle | Kindof::Ellipse => Some(pairs_of(a, &[(Ns::Draw, "kind"), (Ns::Draw, "start-angle"), (Ns::Draw, "end-angle")])),
            Kindof::RegularPolygon => Some(pairs_of(a, &[(Ns::Draw, "corners"), (Ns::Draw, "concave"), (Ns::Draw, "sharpness")])),
            Kindof::Rect | Kindof::Polyline | Kindof::Polygon | Kindof::Path => Some(Vec::new()),
            Kindof::Frame if src.frame_text => Some(Vec::new()),
            _ => None,
        }
    };
    match plain {
        Some(outline) => {
            let kept = intern_outline(r, shared, src.el.name.as_str(), &outline, src.bare_text)?;
            put_held(r, shared, sheet, out, Value::PlainOutline, Vec::new(), kept)?;
        }
        None if !matches!(src.kind, Kindof::Group | Kindof::Object(_) | Kindof::Kept(_)) => {
            let kept = intern_outline(r, shared, src.el.name.as_str(), &[], src.bare_text)?;
            put_held(r, shared, sheet, out, Value::Element, Vec::new(), kept)?;
        }
        None => {}
    }
    Ok(())
}
