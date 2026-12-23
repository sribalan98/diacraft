//! A callout, a dimension line and a 3-D scene written as their own elements again (the bullet on objects written
//! again, items 1 to 4).
//!
//! The reader holds the element each was read from beside its stamp of no `Geometry` sections, and the turn and the flips it gave the shape
//! (`AsRead::object` and `ReadPose` of `write::model::shapes_as_read`). The element is written again while the stamp holds ([`object_fits`]), with
//! its held start-tag attributes, its own style as a plain shape's is, its kept attributes and children in place, and a frame or ends from the cells:
//! a callout's point mirrored across the frame along each axis whose flip differs from the flip read, a dimension line's two points in the other
//! order when exactly one flip is on, and a scene's `dr3d:transform` taking the mirror of each flip that differs (`scene_flipped`). The flips are
//! DiaCraft's data on the shape's own style, as for any shape written unflipped: the prediction of the rebuild ([`crate::ext::native::Native`]) says
//! the markup flips nothing.

use diacraft_doc::Sheet;

use super::{Editor, Element, NewShape, NewWrote, ScanPage, TierCtx, WriteError, local_of, native, rebuilt_connection, refuse, turn_and_flips};
use crate::ext::native::Display;
use crate::read::values::names::Ns;
use crate::read::values::units::length;
use crate::write::changes::compare::PageDiff;
use crate::write::elements::own::{self, PageTurn, Pose};
use crate::write::markup::emit::Pfx;
use crate::write::markup::lengths::{length_text, unit_of_suffix};
use crate::write::markup::scan::{DR3D_URI, DRAW_URI, PartKind};
use crate::write::model::kept_styles::KeptStyles;
use crate::write::model::shapes_as_read::{AsRead, HeadAttrs, ObjectKind};
use crate::write::splice::shapes::scene_turn::{Now, SceneIn, Turned, Was, turned_scene};
use crate::write::styling::stylemap::Op;

/// The arguments of [`Editor::object_text`].
pub(super) struct ObjectText<'a, 't> {
    pub(super) n: &'a NewShape,
    pub(super) diff: &'a PageDiff,
    pub(super) scan: &'a ScanPage,
    pub(super) pfx: &'a Pfx,
    pub(super) id: Option<&'a str>,
    pub(super) z: Option<i64>,
    pub(super) tc: &'a TierCtx<'t>,
    pub(super) read: &'a AsRead,
}

/// The style of an object written again: its cells, the attributes they come to and the prediction of what the reader rebuilds.
struct ObjectStyle {
    alt: (String, String),
    ops: Vec<Op>,
    names: Vec<&'static str>,
    display: Display,
    layer: Option<u32>,
    layer_text: Option<String>,
}

type Flips = (bool, bool);

impl Editor<'_, '_> {
    /// A length kept as text (`-0.5in`) mirrored across `extent` (inches): `extent` minus the length, in the unit the text was written in (the document's otherwise).
    fn mirrored_length(&self, value: &str, extent: f64) -> Result<String, WriteError> {
        let inches = length(value).map(|l| l.inches).ok_or(WriteError::Unsupported("a callout's point that is no length"))?;
        let unit = value.get(value.len().saturating_sub(2)..).and_then(unit_of_suffix).unwrap_or(self.unit);
        length_text(extent - inches, unit).ok_or(WriteError::Unsupported("a length too large to write"))
    }

    /// **A callout's point mirrored across its frame** along each axis of `toggled` (x, y), in the attributes the shape kept for its start tag: the frame is `size`.
    fn mirror_callout_point(&mut self, toggled: (bool, bool), size: (f64, f64)) -> Result<(), WriteError> {
        for (local, on, extent) in [("caption-point-x", toggled.0, size.0), ("caption-point-y", toggled.1, size.1)] {
            if !on {
                continue;
            }
            let at = self.kept.attrs.iter().position(|(name, _, uri)| uri.as_deref() == Some(DRAW_URI) && local_of(name) == local);
            let Some(at) = at else { return Err(WriteError::Mismatch("a callout without the point it was written with")) };
            let held = self.kept.attrs.get(at).map(|(_, value, _)| value.clone()).unwrap_or_default();
            let text = self.mirrored_length(&held, extent)?;
            self.work.charge_copy(text.len(), self.limits)?;
            if let Some(slot) = self.kept.attrs.get_mut(at) {
                slot.1 = text;
            }
        }
        Ok(())
    }

    /// **A scene's `dr3d:transform` as the fit made it** (`list`), in the attributes the shape kept for its start tag (the attribute is added when the file had none, and taken out when no term is
    /// left, so that a flip and a flip back, a turn and a turn back, leave the file's own).
    fn set_scene_transform(&mut self, list: &str) -> Result<(), WriteError> {
        let now = list.to_owned();
        self.work.charge_copy(now.len(), self.limits)?;
        let at = self.kept.attrs.iter().position(|(name, _, uri)| uri.as_deref() == Some(DR3D_URI) && local_of(name) == "transform");
        match (at, now.is_empty()) {
            (Some(at), true) => {
                self.kept.attrs.remove(at);
            }
            (Some(at), false) => {
                if let Some(slot) = self.kept.attrs.get_mut(at) {
                    slot.1 = now;
                }
            }
            (None, true) => {}
            (None, false) => self.kept.attrs.push(("dr3d:transform".to_owned(), now, Some(DR3D_URI.to_owned()))),
        }
        Ok(())
    }

    /// A callout, a dimension line or a 3-D scene of a copy (or a duplicate of one in a save into the file), written as the element `read` says it was read from. See the module documentation.
    pub(super) fn object_text(&mut self, args: ObjectText<'_, '_>) -> Result<Element, WriteError> {
        let ObjectText { n, diff, scan, pfx, id, z, tc, read } = args;
        let _ = scan;
        let Some(object) = read.object else { return refuse("a shape read from an element the writer does not write back") };
        let sheet = &*n.shape.sheet;
        if n.shape.name_u.as_deref().is_some_and(crate::write::splice::has_bad_char)
            || n.shape.name.as_deref().is_some_and(crate::write::splice::has_bad_char)
        {
            return refuse(crate::write::splice::WORDS_XML_CHAR);
        }
        let parents = self.parents_of(sheet)?;
        let kept_body = std::mem::take(&mut self.kept.body);
        let kept_before = std::mem::take(&mut self.kept.before);
        let alt = std::mem::take(&mut self.kept.alt);
        let (now, toggled) = object_flips(n, read)?;
        let style = object_style(self, n, sheet, read, diff, alt)?;
        let turned = object_turned(self, n, read, object)?;
        let (pose, frame) = object_frame(sheet, n, object, turned.as_ref())?;
        let native = object_native(self, n, diff, sheet, &style, frame);
        let (tier2, dia) = self.extension_of(n, &native, tc)?;
        let graphic = self.graphic_style((Some(read), &n.shape), style.ops, &dia, parents.graphic.as_deref())?;
        let element = match object {
            ObjectKind::Caption => format!("{}:caption", pfx.draw),
            ObjectKind::Measure => format!("{}:measure", pfx.draw),
            ObjectKind::Scene => "dr3d:scene".to_owned(),
        };
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut tag = format!("<{element}{}", pfx.declare);
        // A scene's prefix is bound on its own tag, unless an attribute it keeps already declares it.
        if object == ObjectKind::Scene && !self.kept.declare.iter().any(|(prefix, _)| prefix == "dr3d") {
            tag.push_str(&format!(" xmlns:dr3d=\"{DR3D_URI}\""));
        }
        tag.push_str(&self.head_attrs(HeadAttrs {
            n,
            pfx,
            styles: (graphic.as_deref(), None, style.layer_text.as_deref()),
            z,
            id,
            wrote: &mut wrote,
        }));
        match (object, pose) {
            (ObjectKind::Measure, _) => {
                let ends = own::ends(sheet, &n.outer).ok_or(WriteError::Unsupported("a new dimension line whose ends are not numbers"))?;
                // The reader reads the points of a line with exactly one flip swapped: the flips are DiaCraft's data, and the points in the file are the other way round.
                let in_file = if now.0 != now.1 { [ends[1], ends[0]] } else { ends };
                tag.push_str(&self.ends_attrs(Some(read), sheet, in_file, pfx, &mut wrote)?);
            }
            (_, Some(pose)) => {
                // A callout is written upright, a scene in the box of its fit: the turn is DiaCraft's data (and a scene's terms of `dr3d:transform`).
                let boxed = turned.as_ref().map(|t| Pose { centre: t.centre, lin: [1.0, 0.0, 0.0, 1.0], size: t.size });
                tag.push_str(&self.frame_attrs(Some(read), (sheet, boxed.as_ref().unwrap_or(&pose), 0.0, false), pfx, &mut wrote)?);
                match &turned {
                    None => self.mirror_callout_point(toggled, pose.size)?,
                    Some(t) => {
                        self.set_scene_transform(&t.list)?;
                        if t.unfit.is_some() {
                            self.notes.push(crate::SaveNote::SceneTurnApproximate { page: diff.page_at, shape: n.shape.id });
                        }
                    }
                }
            }
            (_, None) => return Err(WriteError::Unsupported("a new shape whose frame is not numbers")),
        }
        self.text_style_element(sheet, &parents)?;
        self.kept_tag(&mut tag, pfx)?;
        self.work.charge_attribute(self.limits)?;
        let tier2 = (!dia.is_empty()).then(|| std::sync::Arc::new(tier2));
        Ok((format!("{tag}>{kept_before}{kept_body}</{element}>"), NewWrote { attrs: wrote, tier2, ..NewWrote::default() }))
    }
}

/// The flips the element's own kept markup is toggled by: those that differ from the ones the reader gave the shape.
fn object_flips(n: &NewShape, read: &AsRead) -> Result<(Flips, Flips), WriteError> {
    let now = flips_now(n).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
    let toggled = (now.0 != read.pose.flips.0, now.1 != read.pose.flips.1);
    Ok((now, toggled))
}

/// The style as a plain shape's is: the file's name while the cells are as they were, else a style of its own with the properties no cell reads.
fn object_style(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    sheet: &Sheet,
    read: &AsRead,
    diff: &PageDiff,
    alt: (String, String),
) -> Result<ObjectStyle, WriteError> {
    let look = crate::write::styling::shadow::shown(&ed.resolver, &n.at, sheet);
    let (_, mut ops, mut style_names) = super::native_style_as(&look, &[], true, true);
    crate::write::styling::held::graphic_ops_said(&n.shape, &mut ops, &mut style_names);
    let ops = ed.in_cell_units(ops, sheet);
    let mut display = crate::write::styling::fx::display_of(sheet, &ops, true);
    crate::write::styling::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
    let (layer_text, layer) = ed.read_layer(read.layer.as_deref(), sheet, &diff.layers)?;
    Ok(ObjectStyle { alt, ops, names: style_names, display, layer, layer_text })
}

/// The terms of a 3-D scene's `dr3d:transform` as the fit makes them, and the work of finding them.
fn object_turned(ed: &mut Editor<'_, '_>, n: &NewShape, read: &AsRead, object: ObjectKind) -> Result<Option<Turned>, WriteError> {
    let styles = ed.kept_styles();
    if object == ObjectKind::Scene {
        let words = WriteError::Unsupported("a flip or a turn of a 3-D scene whose camera gives no axis to mirror it or turn it across");
        let found = scene_turn(n, read, styles).ok_or(words)?;
        ed.work.charge_steps(found.work)?;
        Ok(Some(found))
    } else {
        Ok(None)
    }
}

/// The frame of an object as the native prediction reads it: a dimension line's ends, a callout's or a scene's box.
fn object_frame(sheet: &Sheet, n: &NewShape, object: ObjectKind, turned: Option<&Turned>) -> Result<(Option<Pose>, native::Frame), WriteError> {
    if object == ObjectKind::Measure {
        return Ok((None, native::Frame::OneD));
    }
    let pose = own::pose_2d(sheet, &n.outer).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
    let here = own::pose_2d(sheet, &crate::read::Affine::IDENTITY).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
    // The frame is written upright of flips: its turn is the shape's own, and its flips are DiaCraft's data.
    let (own_turn, _) = turn_and_flips(sheet, &here, PageTurn::NONE)?;
    // **A callout is written upright whatever its turn**: its turn rides in DiaCraft's data, `Angle` in tier 2.
    // **A scene is written in the box LibreOffice fits it into** (`write::elements::shapes::objects::scene_turn`), its turn a term of `dr3d:transform` and data, and a callout upright: the reader sees the box.
    let own_turn = if matches!(object, ObjectKind::Caption | ObjectKind::Scene) { 0.0 } else { own_turn };
    let ((dx, dy), (w, h)) = turned.map_or(((0.0, 0.0), pose.size), |t| ((t.centre.0 - pose.centre.0, t.centre.1 - pose.centre.1), t.size));
    let frame = native::Frame::TwoD { cx: here.centre.0 + dx, cy: here.centre.1 + dy, w, h, angle: own_turn, flip: (false, false) };
    Ok((Some(pose), frame))
}

/// The prediction of the rebuild of an object written again: an object is no geometry of the reader's, and its glue points are the ones the file listed.
fn object_native<'a>(
    ed: &mut Editor<'_, '_>,
    n: &'a NewShape,
    diff: &PageDiff,
    sheet: &'a Sheet,
    style: &'a ObjectStyle,
    frame: native::Frame,
) -> native::Native<'a> {
    native::Native {
        alt: Some((style.alt.0.as_str(), style.alt.1.as_str())),
        frame,
        style: &style.names,
        display: Some(&style.display),
        // The reader makes no `Geometry` section of an object: every one the model holds is tier 2 (a picture frame's prediction).
        geometry: false,
        outline_sections: 0,
        picture: true,
        // The glue points the file listed are written back with the element, so the rows they made are the reader's again.
        connection: rebuilt_connection(sheet, true) && !ed.kept.rows_ride,
        connector: false,
        route: None,
        glued: [None; 2],
        text: "",
        text_native: false,
        format: ed.format_written(diff, n, "", false),
        picture_bytes: None,
        expected: diacraft_doc::ShapeType::Foreign,
        name: n.shape.name_u.as_deref(),
        layer: style.layer,
        outline: None,
        object: true,
    }
}

/// The flips the shape has on the page now (the product of its own and those of the groups round it), as the model's cells say them: `None` for a flip that is no number.
fn flips_now(n: &NewShape) -> Option<(bool, bool)> {
    own::page_flips(&n.shape.sheet, n.outer_turn).map(|(x, y)| (x == -1.0, y == -1.0))
}

/// The text of the attribute `name` among those the shape kept.
fn kept_text<'a>(n: &'a NewShape, name: &str) -> Option<&'a str> {
    n.shape.ext.get().and_then(|data| data.odf.kept.raw.get(name))
}

/// **A scene written for the flips and the turn it has now** ([`turned_scene`]): from the attributes and the children the shape kept, the solids' styles among `styles`, against the turn, the flips
/// and the frame the reader gave it. `None` for a camera that gives no axis to mirror or turn across, or a frame that is no numbers.
fn scene_turn(n: &NewShape, read: &AsRead, styles: KeptStyles<'_>) -> Option<Turned> {
    let sheet = &n.shape.sheet;
    let pose = own::pose_2d(sheet, &n.outer)?;
    let (angle, _) = turn_and_flips(sheet, &pose, n.outer_turn).ok()?;
    let now = flips_now(n)?;
    let toggled = (now.0 != read.pose.flips.0, now.1 != read.pose.flips.1);
    let attr = |name: &str| kept_text(n, name).map(str::to_owned);
    let children = n.shape.ext.get().map(|data| data.odf.kept.kept.clone()).unwrap_or_default();
    let scene = SceneIn::of(&attr, &children, styles)?;
    let was = Was { turn: read.pose.angle, size: read.pose.size };
    turned_scene(kept_text(n, "dr3d:transform").unwrap_or(""), &scene, toggled, &was, &Now { centre: pose.centre, size: pose.size, turn: angle })
}

/// Whether the element the shape held says what the drawing holds of it, so that it is written as that element again and not as the stand-in a copy wrote before ([`AsRead::object`] is
/// set): its stamp of the `Geometry` sections holds (no outline drawn on it), it has no members and no text of the model's (an object's words are the element's), its dimension is its
/// element's (a dimension line is one-dimensional, a callout and a scene are not), a callout has both of its points, and a scene that is flipped has a camera to mirror across.
pub(in crate::write) fn object_fits(read: &AsRead, n: &NewShape) -> bool {
    let Some(object) = read.object else { return false };
    if !read.outline_holds || !n.shape.children.is_empty() {
        return false;
    }
    if n.shape.text.as_ref().is_some_and(|text| !text.parts.is_empty()) {
        return false;
    }
    if n.shape.sheet.cell("BeginX").is_some() != (object == ObjectKind::Measure) {
        return false;
    }
    match object {
        ObjectKind::Caption => kept_text(n, "draw:caption-point-x").is_some() && kept_text(n, "draw:caption-point-y").is_some(),
        ObjectKind::Measure => true,
        ObjectKind::Scene => scene_turn(n, read, KeptStyles::of(&[], PartKind::Content, false)).is_some(),
    }
}
