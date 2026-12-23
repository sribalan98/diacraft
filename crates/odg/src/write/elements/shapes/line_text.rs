//! A new line drawn with the line tool, written as a `draw:line`.

use std::sync::Arc;

use crate::ext::native::{Display, Native};
use crate::ext::payload;
use crate::read::values::names::Ns;
use crate::write::changes::compare::{NewShape, PageDiff};
use crate::write::elements::own;
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::{AsRead, HeadAttrs};

use super::Parents;
use super::args::LineText;
use super::{
    Editor, Element, NewWrote, TierCtx, WriteError, drawn_line_glue, is_line_outline, native_style_as, refuse, standard_connection, static_name,
};

/// What writing one line carries from phase to phase.
struct Line<'a, 'e, 'w, 't> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    diff: &'a PageDiff,
    pfx: &'a Pfx,
    id: Option<&'a str>,
    z: Option<i64>,
    tc: &'a TierCtx<'t>,
    parents: Parents,
    kept_body: String,
    kept_before: String,
    alt: (String, String),
    asread: Option<AsRead>,
    ends: [(f64, f64); 2],
    paragraphs: String,
    holds_text: bool,
    read: Vec<(usize, String)>,
    plain: String,
    text_native: bool,
    ops: Vec<crate::write::styling::stylemap::Op>,
    style_names: Vec<&'static str>,
    display: Option<Display>,
    layer_text: Option<String>,
    layer_row: Option<u32>,
    tier2: payload::Tier2,
    dia: Vec<(String, String)>,
    glue: String,
    graphic: Option<String>,
    paragraph: Option<String>,
    tag: String,
    wrote: Vec<(Ns, &'static str)>,
}

impl<'a, 'e, 'w, 't> Line<'a, 'e, 'w, 't> {
    fn start(ed: &'a mut Editor<'e, 'w>, args: LineText<'a, 't>) -> Result<Line<'a, 'e, 'w, 't>, WriteError> {
        let LineText { n, diff, pfx, id, z, tc } = args;
        let sheet = &*n.shape.sheet;
        if n.shape.name_u.as_deref().is_some_and(crate::write::splice::has_bad_char)
            || n.shape.name.as_deref().is_some_and(crate::write::splice::has_bad_char)
        {
            return refuse(crate::write::splice::WORDS_XML_CHAR);
        }
        let parents = ed.parents_of(sheet)?;
        let kept_body = std::mem::take(&mut ed.kept.body);
        let kept_before = std::mem::take(&mut ed.kept.before);
        let alt = std::mem::take(&mut ed.kept.alt);
        let asread = ed.kept.read.take();
        let ends = own::ends(sheet, &n.outer).ok_or(WriteError::Unsupported("a new line whose ends are not numbers"))?;
        Ok(Line {
            ed,
            n,
            diff,
            pfx,
            id,
            z,
            tc,
            parents,
            kept_body,
            kept_before,
            alt,
            asread,
            ends,
            paragraphs: String::new(),
            holds_text: false,
            read: Vec::new(),
            plain: String::new(),
            text_native: false,
            ops: Vec::new(),
            style_names: Vec::new(),
            display: None,
            layer_text: None,
            layer_row: None,
            tier2: payload::Tier2::default(),
            dia: Vec::new(),
            glue: String::new(),
            graphic: None,
            paragraph: None,
            tag: String::new(),
            wrote: Vec::new(),
        })
    }

    /// Its text, as `text:p` (ODF lets a line hold some): plain characters, the rest of what a text holds being tier 2 (a Data Flow's label).
    fn text(&mut self) -> Result<(), WriteError> {
        let (paragraphs, holds_text, read, plain, text_native) = self.ed.paragraphs_sized(self.n, self.pfx, self.asread.is_some())?;
        let (paragraphs, read) =
            if !holds_text && self.asread.as_ref().is_some_and(|r| !r.bare_text) { (String::new(), Vec::new()) } else { (paragraphs, read) };
        self.paragraphs = paragraphs;
        self.holds_text = holds_text;
        self.read = read;
        self.plain = plain;
        self.text_native = text_native;
        Ok(())
    }

    fn style(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let look = crate::write::styling::shadow::shown(&self.ed.resolver, &self.n.at, sheet);
        let (_, mut ops, mut style_names) = native_style_as(&look, &[], self.asread.is_some(), true);
        crate::write::styling::held::graphic_ops_said(&self.n.shape, &mut ops, &mut style_names);
        let ops = if self.asread.is_some() { self.ed.in_cell_units(ops, sheet) } else { ops };
        let mut display = crate::write::styling::fx::display_of(sheet, &ops, self.asread.is_some());
        crate::write::styling::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        let layer = self.diff.layers.of_shape(sheet);
        let (layer_text, layer_row) = match &self.asread {
            Some(r) => self.ed.read_layer(r.layer.as_deref(), sheet, &self.diff.layers)?,
            None => (Some(layer.name.clone()), layer.row),
        };
        self.ops = ops;
        self.style_names = style_names;
        self.display = Some(display);
        self.layer_text = layer_text;
        self.layer_row = layer_row;
        Ok(())
    }

    fn native(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let format = self.ed.format_written(self.diff, self.n, &self.plain, self.text_native);
        let native = Native {
            alt: Some((self.alt.0.as_str(), self.alt.1.as_str())),
            frame: crate::ext::native::Frame::OneD,
            style: &self.style_names,
            display: self.display.as_ref(),
            geometry: is_line_outline(sheet),
            outline_sections: 1,
            picture: false,
            // (A line, new or of the file, is read back with the four connection rows the reader gives every shape.)
            connection: !sheet.sections.iter().any(|s| s.name.as_str() == "Connection") || standard_connection(sheet),
            connector: false,
            route: None,
            glued: [None; 2],
            text: &self.plain,
            text_native: self.text_native,
            format,
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Shape,
            name: self.n.shape.name_u.as_deref(),
            layer: self.layer_row,
            outline: None,
            object: false,
        };
        let (tier2, dia) = self.ed.extension_of(self.n, &native, self.tc)?;
        self.tier2 = tier2;
        self.dia = dia;
        Ok(())
    }

    /// A drawn line says its connection points as its `draw:glue-point` elements, and its style that they are its own ([`drawn_line_glue`]).
    fn glue(&mut self) -> Result<(), WriteError> {
        self.glue = match drawn_line_glue(self.n) {
            Some((points, frame)) => {
                self.dia.push(("glue".to_owned(), "own".to_owned()));
                self.ed.glue_elements_of(&points, &frame, self.pfx)?
            }
            None => String::new(),
        };
        Ok(())
    }

    fn styles(&mut self) -> Result<(), WriteError> {
        let ops = std::mem::take(&mut self.ops);
        let (graphic, paragraph) = match &self.asread {
            Some(_) => (self.ed.graphic_style((self.asread.as_ref(), &self.n.shape), ops, &self.dia, self.parents.graphic.as_deref())?, None),
            None => {
                let (graphic, paragraph) = self.ed.new_styles_on(ops, false, &self.dia, &self.parents)?;
                (Some(graphic), Some(paragraph))
            }
        };
        self.graphic = graphic;
        self.paragraph = paragraph;
        Ok(())
    }

    fn tag(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut tag = format!("<{0}:line{1}", self.pfx.draw, self.pfx.declare);
        let styles = (self.graphic.as_deref(), self.paragraph.as_deref(), self.layer_text.as_deref());
        tag.push_str(&self.ed.head_attrs(HeadAttrs { n: self.n, pfx: self.pfx, styles, z: self.z, id: self.id, wrote: &mut wrote }));
        if self.asread.is_some() {
            tag.push_str(&self.ed.ends_attrs(self.asread.as_ref(), sheet, self.ends, self.pfx, &mut wrote)?);
        } else {
            let values = [
                ("x1", self.ends[0].0),
                ("y1", self.diff.height - self.ends[0].1),
                ("x2", self.ends[1].0),
                ("y2", self.diff.height - self.ends[1].1),
            ];
            for (local, v) in values {
                tag.push_str(&self.pfx.attr(Ns::Svg, local, &self.ed.length(v)?));
                wrote.push((Ns::Svg, static_name(local)));
            }
        }
        self.tag = tag;
        self.wrote = wrote;
        Ok(())
    }

    fn finish(&mut self) -> Result<Element, WriteError> {
        self.ed.work.charge_attribute(self.ed.limits)?;
        let tier2 = (!self.dia.is_empty()).then(|| Arc::new(std::mem::take(&mut self.tier2)));
        self.ed.text_style_element(&self.n.shape.sheet, &self.parents)?;
        self.ed.kept_tag(&mut self.tag, self.pfx)?;
        Ok((
            format!(
                "{tag}>{before}{glue}{paragraphs}{body}</{}:line>",
                self.pfx.draw,
                tag = self.tag,
                before = self.kept_before,
                glue = self.glue,
                paragraphs = self.paragraphs,
                body = self.kept_body
            ),
            NewWrote { attrs: std::mem::take(&mut self.wrote), paras: std::mem::take(&mut self.read), tier2, ..NewWrote::default() },
        ))
    }
}

/// A new line drawn with the line tool: a `draw:line` holding its two ends, flipped by R2, with its layer, its name, an empty `text:p` and a
/// new automatic graphic style and paragraph style. It has no geometry element, and no `draw:auto-grow-height` (R48 asks that of custom shapes). What else it holds (a text, a layer, a master,
/// other sections) is tier 2.
pub(super) fn line_text(ed: &mut Editor<'_, '_>, args: LineText<'_, '_>) -> Result<Element, WriteError> {
    let mut line = Line::start(ed, args)?;
    line.text()?;
    line.style()?;
    line.native()?;
    line.glue()?;
    line.styles()?;
    line.tag()?;
    line.finish()
}
