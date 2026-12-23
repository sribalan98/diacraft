//! A new custom shape written as its `draw:custom-shape` element.

use diacraft_doc::Sheet;

use crate::ext::native::Display;
use crate::ext::payload;
use crate::read::Affine;
use crate::write::changes::compare::{NewShape, PageDiff};
use crate::write::elements::drawn_frame::backward;
use crate::write::elements::geometry::PageWindow;
use crate::write::elements::own::{self, Pose};
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::{AsRead, HeadAttrs};
use crate::write::splice;
use crate::write::styling::stylemap::Op;

use super::Parents;
use super::{
    Editor, Element, NewWrote, PLACEHOLDER_PATH, TierCtx, WriteError, native_style_as, own_frame, rebuilt_connection, refuse, rows_are_own,
    static_name, turn_and_flips,
};

/// What writing one custom shape carries from phase to phase.
struct Custom<'a, 'e, 'w, 't> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    diff: &'a PageDiff,
    pfx: &'a Pfx,
    id: Option<&'a str>,
    z: Option<i64>,
    tc: &'a TierCtx<'t>,
    area: Option<&'a str>,
    parents: Parents,
    /// The sheet the element is written from, for a shape with a side below 0: the shape's own is on no frame an element has.
    drawn: Option<Sheet>,
    pose: Pose,
    angle: f64,
    flip: (bool, bool),
    path: String,
    outline_native: bool,
    subpaths: usize,
    reader_form: bool,
    over_budget: bool,
    held_geometry: Option<String>,
    held_own: Option<bool>,
    extrusion: Option<crate::extrusion::Extrusion>,
    sides: Option<String>,
    kept_body: String,
    kept_before: String,
    kept_words: String,
    alt: (String, String),
    asread: Option<AsRead>,
    paragraphs: String,
    holds_text: bool,
    read: Vec<(usize, String)>,
    plain: String,
    text_native: bool,
    ops: Vec<Op>,
    style_names: Vec<&'static str>,
    display: Option<Display>,
    here: Pose,
    w: f64,
    h: f64,
    layer_text: Option<String>,
    layer_row: Option<u32>,
    tier2: payload::Tier2,
    dia: Vec<(String, String)>,
    own_glue: Option<(String, Option<String>)>,
    graphic: Option<String>,
    paragraph: Option<String>,
    tag: String,
    wrote: Vec<(crate::read::values::names::Ns, &'static str)>,
    kid: Vec<(crate::read::values::names::Ns, &'static str)>,
    mirrors: String,
    geometry: String,
}

impl<'a, 'e, 'w, 't> Custom<'a, 'e, 'w, 't> {
    fn start(
        ed: &'a mut Editor<'e, 'w>,
        n: &'a NewShape,
        diff: &'a PageDiff,
        pfx: &'a Pfx,
        (id, z, area): (Option<&'a str>, Option<i64>, Option<&'a str>),
        tc: &'a TierCtx<'t>,
    ) -> Result<Custom<'a, 'e, 'w, 't>, WriteError> {
        let sheet = &*n.shape.sheet;
        if n.shape.name_u.as_deref().is_some_and(splice::has_bad_char) || n.shape.name.as_deref().is_some_and(splice::has_bad_char) {
            return refuse(splice::WORDS_XML_CHAR);
        }
        let parents = ed.parents_of(sheet)?;
        let drawn = backward(sheet);
        let pose =
            own::pose_2d(drawn.as_ref().unwrap_or(sheet), &n.outer).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        let (angle, flip) = turn_and_flips(sheet, &pose, n.outer_turn)?;
        Ok(Custom {
            ed,
            n,
            diff,
            pfx,
            id,
            z,
            tc,
            area,
            parents,
            drawn,
            pose,
            angle,
            flip,
            path: String::new(),
            outline_native: false,
            subpaths: 0,
            reader_form: false,
            over_budget: false,
            held_geometry: None,
            held_own: None,
            extrusion: None,
            sides: None,
            kept_body: String::new(),
            kept_before: String::new(),
            kept_words: String::new(),
            alt: (String::new(), String::new()),
            asread: None,
            paragraphs: String::new(),
            holds_text: false,
            read: Vec::new(),
            plain: String::new(),
            text_native: false,
            ops: Vec::new(),
            style_names: Vec::new(),
            display: None,
            here: Pose { centre: (0.0, 0.0), lin: [1.0, 0.0, 0.0, 1.0], size: (0.0, 0.0) },
            w: 0.0,
            h: 0.0,
            layer_text: None,
            layer_row: None,
            tier2: payload::Tier2::default(),
            dia: Vec::new(),
            own_glue: None,
            graphic: None,
            paragraph: None,
            tag: String::new(),
            wrote: Vec::new(),
            kid: Vec::new(),
            mirrors: String::new(),
            geometry: String::new(),
        })
    }

    /// The outline: the rows of tier 1 as a path; any other rows are tier 2, with a placeholder rectangle in the file for a viewer that does not read it. A polyline outline past what a read
    /// of the file takes is a rectangle too.
    fn outline(&mut self) -> Result<(), WriteError> {
        let sheet: &Sheet = self.drawn.as_ref().unwrap_or(&self.n.shape.sheet);
        let window = PageWindow::of(sheet, &self.n.outer, (self.diff.width, self.diff.height));
        let rendered = match crate::write::elements::geometry::new_outline_on(sheet, window) {
            Ok(outline) => {
                self.ed.work.charge_steps(outline.rows)?;
                self.over_budget = self.ed.work.outline_over.contains(&(self.diff.page_at, self.n.shape.id));
                if self.over_budget {
                    (PLACEHOLDER_PATH.to_owned(), false, 1, false)
                } else {
                    // The rows of a shape drawn on another frame than its own ride in DiaCraft's data.
                    (outline.path, true, outline.subpaths, outline.reader_form && self.drawn.is_none())
                }
            }
            Err(_) => (PLACEHOLDER_PATH.to_owned(), false, 1, false),
        };
        (self.path, self.outline_native, self.subpaths, self.reader_form) = rendered;
        Ok(())
    }

    /// **The geometry element the file held is written back while its stamp matches** (model path: the design's "written back while its stamp matches; otherwise made
    /// again from the cells"): a shape of a file keeps its own `draw:enhanced-geometry`, which draws the shape in any program, where the rows alone give the placeholder above.
    /// (Found by `kept_markup`, by its namespace, with the declarations it needs where it is written.) **A geometry element made from the rows says the extrusion the
    /// effect cells make**. A guide's, and a 1-D shape's, says none: their cells are DiaCraft's data only.
    fn geometry(&mut self) {
        let sheet = &*self.n.shape.sheet;
        let held_geometry: Option<String> = self.ed.kept.geometry.take();
        let held_own = held_geometry.as_ref().and_then(|_| self.ed.kept.glue_own.take());
        let shown = self.ed.shown_effects(self.n).0;
        let extrusion = (held_geometry.is_none() && self.n.shape.kind != diacraft_doc::ShapeType::Guide && sheet.cell("BeginX").is_none())
            .then(|| crate::extrusion::Extrusion::of(shown.as_deref().unwrap_or(sheet), None))
            .flatten();
        let mut sides = self.ed.kept.sides.take();
        if let Some(made) = &extrusion {
            sides.clone_from(&made.colour);
            self.ed.kept.extruded = splice::shapes::extrude::stamped_of(made);
            self.ed.kept.record = shown.as_deref().map(|shown| splice::shapes::extrude::record_of_whole(made, shown));
        }
        self.outline_native = self.outline_native || held_geometry.is_some();
        if self.over_budget && held_geometry.is_none() {
            self.ed.work.outline_rectangles = self.ed.work.outline_rectangles.saturating_add(1);
        }
        self.held_geometry = held_geometry;
        self.held_own = held_own;
        self.extrusion = extrusion;
        self.sides = sides;
    }

    /// The paragraphs of the shape, and the children kept whole about them.
    fn paragraphs(&mut self) -> Result<(), WriteError> {
        self.kept_body = std::mem::take(&mut self.ed.kept.body);
        self.kept_before = std::mem::take(&mut self.ed.kept.before);
        self.kept_words = std::mem::take(&mut self.ed.kept.words);
        self.alt = std::mem::take(&mut self.ed.kept.alt);
        self.asread = self.ed.kept.read.take();
        let (paragraphs, holds_text, read, plain, text_native) = self.ed.paragraphs_sized(self.n, self.pfx, self.asread.is_some())?;
        // A custom shape of a file that held no paragraph of its own is written with none: the empty paragraph a new shape is written with is the writer's.
        let (paragraphs, read) = if !holds_text && self.asread.as_ref().is_some_and(|r| r.element == "custom-shape" && !r.bare_text) {
            (String::new(), Vec::new())
        } else {
            (paragraphs, read)
        };
        self.paragraphs = paragraphs;
        self.holds_text = holds_text;
        self.read = read;
        self.plain = plain;
        self.text_native = text_native;
        Ok(())
    }

    /// The style is made from the shadow the shape shows: `shadow::unsay` then has the shape's own cells carried.
    fn style(&mut self) {
        let sheet = &*self.n.shape.sheet;
        let look = crate::write::styling::shadow::shown(&self.ed.resolver, &self.n.at, sheet);
        let (_, mut ops, mut style_names) = native_style_as(&look, &[], self.asread.is_some(), true);
        crate::write::styling::held::graphic_ops_said(&self.n.shape, &mut ops, &mut style_names);
        let mut ops = if self.asread.is_some() { self.ed.in_cell_units(ops, sheet) } else { ops };
        let mut display = crate::write::styling::fx::display_of(sheet, &ops, self.asread.is_some());
        crate::write::styling::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        ops.extend(self.sides.take().map(crate::write::styling::stylemap::secondary_colour));
        self.ops = ops;
        self.style_names = style_names;
        self.display = Some(display);
    }

    /// Where the shape is in its own parent's frame, which is where the reader rebuilds it (for a member of a group, measured from the group's box): the shape's own cells, and not the
    /// page's.
    fn place(&mut self) -> Result<(), WriteError> {
        let sheet: &Sheet = self.drawn.as_ref().unwrap_or(&self.n.shape.sheet);
        let (w, h) = self.pose.size;
        let here = own::pose_2d(sheet, &Affine::IDENTITY).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        let layer = self.diff.layers.of_shape(sheet);
        let (layer_text, layer_row) = match &self.asread {
            Some(r) => self.ed.read_layer(r.layer.as_deref(), sheet, &self.diff.layers)?,
            None => (Some(layer.name.clone()), layer.row),
        };
        self.here = here;
        self.w = w;
        self.h = h;
        self.layer_text = layer_text;
        self.layer_row = layer_row;
        Ok(())
    }

    fn native(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let native = crate::ext::native::Native {
            alt: Some((self.alt.0.as_str(), self.alt.1.as_str())),
            frame: own_frame(sheet, &self.here, (self.w, self.h))?,
            style: &self.style_names,
            display: self.display.as_ref(),
            // The rows the path is written from are the ones the reader gives back only in its own forms; otherwise they are carried beside the path. (The geometry element a
            // shape of a file kept is its own outline, and gives back its own rows.)
            geometry: self.held_geometry.is_some() || (self.outline_native && self.reader_form),
            outline_sections: self.subpaths,
            picture: false,
            connection: rebuilt_connection(sheet, self.ed.work.model_path) && !self.ed.kept.rows_ride,
            connector: false,
            route: None,
            glued: [None; 2],
            text: &self.plain,
            text_native: self.text_native,
            format: self.ed.format_written(self.diff, self.n, &self.plain, self.text_native),
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Shape,
            name: self.n.shape.name_u.as_deref(),
            layer: self.layer_row,
            outline: if self.held_geometry.is_some() { None } else { Some(crate::ext::fingerprint::new_custom_outline_fp(&self.path)) },
            object: false,
        };
        let (tier2, dia) = self.ed.extension_of(self.n, &native, self.tc)?;
        self.tier2 = tier2;
        self.dia = dia;
        Ok(())
    }

    /// Connection points that are not the four side middles are written as the geometry's own glue points, and the style says the rows start at 0 with the first of them
    /// (`diacraft:glue="own"`): LibreOffice draws them with the geometry, mirrored and turned with it, where the session has them. (The geometry
    /// element the file held has its own, and its numbering: a shape that writes it says its rows start at 0 only when they did, `rows_are_own`.)
    fn own_glue(&mut self) {
        let sheet = &*self.n.shape.sheet;
        let rows_own = self.held_own.unwrap_or_else(|| rows_are_own(sheet, None));
        self.own_glue = if rows_own && self.held_geometry.is_none() { crate::write::elements::geometry::glue_points_text(sheet) } else { None };
        if rows_own {
            self.dia.push(("glue".to_owned(), "own".to_owned()));
        }
    }

    fn styles(&mut self) -> Result<(), WriteError> {
        let ops = std::mem::take(&mut self.ops);
        let (graphic, paragraph) = match &self.asread {
            Some(read) => {
                let ops = self.ed.frame_held(read, self.holds_text, ops)?;
                (self.ed.graphic_style((Some(read), &self.n.shape), ops, &self.dia, self.parents.graphic.as_deref())?, None)
            }
            None => {
                let (graphic, paragraph) = self.ed.new_styles_on(ops, self.holds_text, &self.dia, &self.parents)?;
                (Some(graphic), Some(paragraph))
            }
        };
        self.graphic = graphic;
        self.paragraph = paragraph;
        Ok(())
    }

    fn tag(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let mut wrote = Vec::new();
        let mut tag = format!("<{0}:custom-shape{1}", self.pfx.draw, self.pfx.declare);
        let styles = (self.graphic.as_deref(), self.paragraph.as_deref(), self.layer_text.as_deref());
        tag.push_str(&self.ed.head_attrs(HeadAttrs { n: self.n, pfx: self.pfx, styles, z: self.z, id: self.id, wrote: &mut wrote }));
        // The turn the file holds beside one mirror is minus the model's (`read::turn_beside_mirrors`), so that LibreOffice draws the shape where the session has it.
        let turn = crate::read::turn_beside_mirrors(self.angle, self.flip.0, self.flip.1);
        if self.asread.is_some() {
            tag.push_str(&self.ed.frame_attrs(
                self.asread.as_ref(),
                (self.drawn.as_ref().unwrap_or(sheet), &self.pose, turn, false),
                self.pfx,
                &mut wrote,
            )?);
        } else {
            for (local, v) in [("width", self.w), ("height", self.h)] {
                tag.push_str(&self.pfx.attr(crate::read::values::names::Ns::Svg, local, &self.ed.length(v)?));
                wrote.push((crate::read::values::names::Ns::Svg, static_name(local)));
            }
            self.ed.place(&mut tag, &mut wrote, self.pfx, &self.pose, turn, self.diff.height)?;
        }
        self.tag = tag;
        self.wrote = wrote;
        Ok(())
    }

    fn kid(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        use crate::read::values::names::Ns;
        let mut kid = vec![(Ns::Svg, "viewBox"), (Ns::Draw, "type"), (Ns::Draw, "enhanced-path")];
        let mut mirrors = String::new();
        for (on, local) in [(self.flip.0, "mirror-horizontal"), (self.flip.1, "mirror-vertical")] {
            if on {
                mirrors.push_str(&self.pfx.attr(Ns::Draw, local, "true"));
                kid.push((Ns::Draw, local));
            }
        }
        // The text's own turn in the model (`TxtAngle`, radians) is the file's turn in degrees, minus it beside one mirror and half a turn more with `FlipY`
        // (`read::text_turn_beside_flips`); the inverse is what LibreOffice reads back as the session's turn ([`super::splice::shapes::mirrors::file_text_turn`]). Written as the
        // half turn of `FlipY` alone, a title turned a quarter on a container's strip stacked its letters in a column.
        let text_turn = own::cell_number(sheet, "TxtAngle")
            .map(f64::to_degrees)
            .filter(|t| t.is_finite())
            .ok_or(WriteError::Unsupported("a new shape whose text turn is not a number"))?;
        let file_turn = splice::shapes::mirrors::file_text_turn(text_turn, self.flip.0, self.flip.1);
        if file_turn != 0.0 {
            mirrors.push_str(&self.pfx.attr(Ns::Draw, "text-rotate-angle", &file_turn.to_string()));
            kid.push((Ns::Draw, "text-rotate-angle"));
        }
        if let Some(area) = self.area {
            mirrors.push_str(&self.pfx.attr(Ns::Draw, "text-areas", area));
            kid.push((Ns::Draw, "text-areas"));
        }
        if let Some((points, ways)) = &self.own_glue {
            mirrors.push_str(&self.pfx.attr(Ns::Draw, "glue-points", points));
            kid.push((Ns::Draw, "glue-points"));
            if let Some(ways) = ways {
                mirrors.push_str(&self.pfx.attr(Ns::Draw, "glue-point-leaving-directions", ways));
                kid.push((Ns::Draw, "glue-point-leaving-directions"));
            }
        }
        if let Some(made) = &self.extrusion {
            splice::shapes::extrude::new_attributes(made, self.pfx, &mut mirrors, &mut kid);
        }
        self.kid = kid;
        self.mirrors = mirrors;
        Ok(())
    }

    fn geometry_element(&mut self) {
        let geometry = match &self.held_geometry {
            Some(held) => {
                self.kid.clear();
                held.clone()
            }
            None => format!(
                "<{0}:enhanced-geometry{1}{2}{3}{4}/>",
                self.pfx.draw,
                self.pfx.attr(crate::read::values::names::Ns::Svg, "viewBox", "0 0 21600 21600"),
                self.pfx.attr(crate::read::values::names::Ns::Draw, "type", "non-primitive"),
                self.pfx.attr(crate::read::values::names::Ns::Draw, "enhanced-path", &self.path),
                self.mirrors
            ),
        };
        self.geometry = geometry;
    }

    fn finish(&mut self) -> Result<Element, WriteError> {
        self.ed.text_style_element(&self.n.shape.sheet, &self.parents)?;
        self.ed.kept_tag(&mut self.tag, self.pfx)?;
        self.ed.work.charge_attribute(self.ed.limits)?;
        let tier2_written = (!self.dia.is_empty()).then(|| std::sync::Arc::new(std::mem::take(&mut self.tier2)));
        Ok((
            format!(
                "{tag}>{before}{paragraphs}{words}{geometry}{body}</{}:custom-shape>",
                self.pfx.draw,
                tag = self.tag,
                before = self.kept_before,
                paragraphs = self.paragraphs,
                words = self.kept_words,
                geometry = self.geometry,
                body = self.kept_body
            ),
            NewWrote {
                attrs: std::mem::take(&mut self.wrote),
                paras: std::mem::take(&mut self.read),
                kid: std::mem::take(&mut self.kid),
                // A guide is written with the placeholder outline on a frame of no size: it draws nothing in another program, so there is nothing to say of it.
                outline_approximated: !self.outline_native && self.n.shape.kind != diacraft_doc::ShapeType::Guide,
                tier2: tier2_written,
                ..NewWrote::default()
            },
        ))
    }
}

/// A new custom shape written as its `draw:custom-shape` element.
pub(super) fn custom_text(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    diff: &PageDiff,
    pfx: &Pfx,
    (id, z): (Option<&str>, Option<i64>),
    tc: &TierCtx<'_>,
    area: Option<&str>,
) -> Result<Element, WriteError> {
    let mut custom = Custom::start(ed, n, diff, pfx, (id, z, area), tc)?;
    custom.outline()?;
    custom.geometry();
    custom.paragraphs()?;
    custom.style();
    custom.place()?;
    custom.native()?;
    custom.own_glue();
    custom.styles()?;
    custom.tag()?;
    custom.kid()?;
    custom.geometry_element();
    custom.finish()
}
