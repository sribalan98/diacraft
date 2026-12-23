//! The phases of writing a plain shape read from a file back as its own element.

use diacraft_doc::Sheet;

use super::{AsRead, HeadAttrs, PLAIN, text_box_keeps_element};
use crate::ext::payload::Tier2;
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::changes::compare::PageDiff;
use crate::write::elements::geometry::plain_form::circle_form;
use crate::write::elements::own::{self, Pose};
use crate::write::elements::shapes::{Editor, Element, NewShape, NewWrote, Parents, TierCtx, native, rebuilt_connection, refuse, turn_and_flips};
use crate::write::markup::emit::Pfx;
use crate::write::markup::lengths::same;

/// The inputs of the phases that write a plain shape.
pub(super) struct PlainInput<'a> {
    pub(super) n: &'a NewShape,
    pub(super) diff: &'a PageDiff,
    pub(super) pfx: &'a Pfx,
    pub(super) id: Option<&'a str>,
    pub(super) z: Option<i64>,
    pub(super) read: &'a AsRead,
    pub(super) sheet: &'a Sheet,
}

/// The shape's parent and poses, computed before its native data and its tag.
pub(super) struct PlainFrame {
    parents: Parents,
    pose: Pose,
    angle: f64,
    flip: (bool, bool),
    here: Pose,
}

/// What the shape's start tag and text gave before its frame and outline are written.
pub(super) struct PlainBuilt {
    tag: String,
    wrote: Vec<(Ns, &'static str)>,
    data_flips: bool,
    kept_before: String,
    kept_body: String,
    kept_after: String,
    paragraphs: String,
    holds_text: bool,
    paras: Vec<(usize, String)>,
    tier2: Tier2,
    has_dia: bool,
}

impl Editor<'_, '_> {
    /// The element is written into the markup: only the elements of a plain shape are.
    pub(super) fn plain_shape_pose(&self, input: &PlainInput<'_>) -> Result<PlainFrame, WriteError> {
        if !PLAIN.contains(&input.read.element.as_str()) {
            return refuse("a shape read from an element the writer does not write back");
        }
        if input.n.shape.name_u.as_deref().is_some_and(crate::write::splice::has_bad_char)
            || input.n.shape.name.as_deref().is_some_and(crate::write::splice::has_bad_char)
        {
            return refuse(crate::write::splice::WORDS_XML_CHAR);
        }
        let parents = self.parents_of(input.sheet)?;
        let pose = own::pose_2d(input.sheet, &input.n.outer).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        let (angle, flip) = turn_and_flips(input.sheet, &pose, input.n.outer_turn)?;
        let here =
            own::pose_2d(input.sheet, &crate::read::Affine::IDENTITY).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        Ok(PlainFrame { parents, pose, angle, flip, here })
    }

    /// A text box that holds more than its text is written unflipped, its flips DiaCraft's data: the frame says the turn alone, and the rebuild is predicted so.
    pub(super) fn plain_shape_head(&mut self, input: &PlainInput<'_>, tc: &TierCtx<'_>, frame: &PlainFrame) -> Result<PlainBuilt, WriteError> {
        let data_flips = text_box_keeps_element(input.read);
        let frame_now = if data_flips {
            let (own_turn, _) = turn_and_flips(input.sheet, &frame.here, crate::write::elements::own::PageTurn::NONE)?;
            native::Frame::TwoD {
                cx: frame.here.centre.0,
                cy: frame.here.centre.1,
                w: frame.pose.size.0,
                h: frame.pose.size.1,
                angle: own_turn,
                flip: (false, false),
            }
        } else {
            crate::write::elements::shapes::own_frame(input.sheet, &frame.here, frame.pose.size)?
        };
        let kept_body = std::mem::take(&mut self.kept.body);
        let kept_before = std::mem::take(&mut self.kept.before);
        let kept_after = std::mem::take(&mut self.kept.after);
        let alt = std::mem::take(&mut self.kept.alt);
        let (paragraphs, holds_text, paras, plain, text_native) = self.paragraphs_text(input.n, input.pfx)?;
        let look = crate::write::styling::shadow::shown(&self.resolver, &input.n.at, input.sheet);
        let (_, mut ops, mut style_names) = crate::write::elements::shapes::native_style_as(&look, &[], true, true);
        crate::write::styling::held::graphic_ops_said(&input.n.shape, &mut ops, &mut style_names);
        let ops = self.in_cell_units(ops, input.sheet);
        let mut display = crate::write::styling::fx::display_of(input.sheet, &ops, true);
        crate::write::styling::shadow::unsay(input.sheet, &look, &ops, &mut style_names, &mut display);
        let (layer_text, layer_row) = self.read_layer(input.read.layer.as_deref(), input.sheet, &input.diff.layers)?;
        let native = native::Native {
            alt: Some((alt.0.as_str(), alt.1.as_str())),
            frame: frame_now,
            style: &style_names,
            display: Some(&display),
            geometry: true,
            outline_sections: 1,
            picture: false,
            connection: rebuilt_connection(input.sheet, self.work.model_path) && !self.kept.rows_ride,
            connector: false,
            route: None,
            glued: [None; 2],
            text: &plain,
            text_native,
            name: input.n.shape.name_u.as_deref(),
            layer: layer_row,
            outline: None,
            object: false,
            format: self.format_written(input.diff, input.n, &plain, text_native),
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Shape,
        };
        let (tier2, dia) = self.extension_of(input.n, &native, tc)?;
        let graphic = self.graphic_style((Some(input.read), &input.n.shape), ops, &dia, frame.parents.graphic.as_deref())?;
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let element = element_name(input, frame);
        let mut tag = format!("<{}:{element}{}", input.pfx.draw, input.pfx.declare);
        tag.push_str(&self.head_attrs(HeadAttrs {
            n: input.n,
            pfx: input.pfx,
            styles: (graphic.as_deref(), None, layer_text.as_deref()),
            z: input.z,
            id: input.id,
            wrote: &mut wrote,
        }));
        let has_dia = !dia.is_empty();
        Ok(PlainBuilt { tag, wrote, data_flips, kept_before, kept_body, kept_after, paragraphs, holds_text, paras, tier2, has_dia })
    }

    /// The frame: a circle or an ellipse given by its centre in that form, any other as its corner, size and transform.
    pub(super) fn plain_shape_element(&mut self, input: &PlainInput<'_>, frame: &PlainFrame, built: PlainBuilt) -> Result<Element, WriteError> {
        let PlainBuilt { mut tag, mut wrote, data_flips, kept_before, kept_body, kept_after, paragraphs, holds_text, paras, tier2, has_dia } = built;
        let element = element_name(input, frame);
        let by_centre = matches!(element, "circle" | "ellipse") && input.read.centre.is_some();
        if let (true, Some(centre)) = (by_centre, input.read.centre.as_deref()) {
            tag.push_str(&self.centre_attrs(input.read, centre, input.sheet, &frame.pose, input.pfx)?);
        } else {
            tag.push_str(&self.frame_attrs(
                Some(input.read),
                (input.sheet, &frame.pose, frame.angle, frame.flip.1 && !data_flips),
                input.pfx,
                &mut wrote,
            )?);
        }
        tag.push_str(&self.held_text(input.pfx, &input.read.outline, &mut Vec::new())?);
        if element == "rect" {
            tag.push_str(&self.held_text(input.pfx, &input.read.corner, &mut Vec::new())?);
        }
        match element {
            // An outline the reader could not read is the file's attributes, which `kept_tag` writes as they were; a view box it did read is written from what it held.
            "polygon" | "polyline" if !input.read.unread_outline.is_empty() => {
                if let Some(view_box) = input.read.view_box.as_deref().filter(|_| !input.read.unread_outline.contains(&"svg:viewBox")) {
                    tag.push_str(&input.pfx.attr_checked(Ns::Svg, "viewBox", view_box)?);
                }
            }
            "polygon" | "polyline" => {
                let view_box = input.read.view_box.as_deref().unwrap_or_default();
                let vb = crate::read::elements::geometry::view_box(view_box)
                    .and_then(Result::ok)
                    .ok_or(WriteError::Unsupported("a view box the reader does not read"))?;
                let points =
                    crate::write::elements::geometry::points_text(input.sheet, &vb, element == "polygon").map_err(WriteError::Unsupported)?;
                tag.push_str(&input.pfx.attr_checked(Ns::Svg, "viewBox", view_box)?);
                tag.push_str(&input.pfx.attr(Ns::Draw, "points", &points));
            }
            "path" => tag.push_str(&self.held_text(input.pfx, input.read.path.as_deref().unwrap_or_default(), &mut Vec::new())?),
            _ => {}
        }
        self.text_style_element(input.sheet, &frame.parents)?;
        self.kept_tag(&mut tag, input.pfx)?;
        self.work.charge_attribute(self.limits)?;
        let tier2_written = has_dia.then(|| std::sync::Arc::new(tier2));
        let (body, written) = if element == "frame" {
            self.kept.beside.text_box(&input.pfx.draw, &paragraphs)
        } else if !holds_text && !input.read.bare_text {
            (String::new(), false)
        } else {
            (paragraphs, true)
        };
        let paras = if written { paras } else { Vec::new() };
        Ok((
            // The children the schema puts before the text first, and a frame's after its content.
            format!("{tag}>{kept_before}{body}{kept_body}{kept_after}</{}:{element}>", input.pfx.draw),
            NewWrote { attrs: wrote, paras, tier2: tier2_written, ..NewWrote::default() },
        ))
    }
}

/// The name of the element written. **A circle that no longer draws a circle is an ellipse**: a `draw:circle` is read with the smaller of its two sides.
/// One given by its centre keeps its form, which is refused for sides that differ where its attributes are written.
fn element_name<'a>(input: &PlainInput<'a>, frame: &PlainFrame) -> &'a str {
    let (read, (w, h)) = (input.read, frame.pose.size);
    let stretched = read.element == "circle" && read.centre.is_none() && !same(w, h) && !circle_form(input.sheet);
    if stretched { "ellipse" } else { read.element.as_str() }
}
