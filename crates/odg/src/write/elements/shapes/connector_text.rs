//! A new connector written as its `draw:connector` element.

mod route_type;
mod unseen_line;

use std::sync::Arc;

use diacraft_doc::Owner;

use crate::ext::connects::EndGlue;
use crate::ext::native::{Display, Native};
use crate::ext::payload;
use crate::read::values::names::Ns;
use crate::write::changes::compare::{NewShape, PageDiff};
use crate::write::elements::own;
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::{AsRead, HeadAttrs, route_of_type, type_agrees};
use crate::write::splice::shapes::route;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

use super::Parents;
use super::args::ConnectorText;
use super::{
    CONNECTOR_CELLS, Editor, Element, NewWrote, Targets, TierCtx, WriteError, is_drawn_line_outline, is_fixed_figure, is_line_outline,
    native_style_as, refuse, standard_connection, static_name,
};

/// What writing one connector carries from phase to phase.
struct Connector<'a, 'e, 'w, 't> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    diff: &'a PageDiff,
    pfx: &'a Pfx,
    connects: &'a [&'a diacraft_doc::Connect],
    id: Option<&'a str>,
    z: Option<i64>,
    tc: &'a TierCtx<'t>,
    targets: Targets<'a>,
    parents: Parents,
    kept_body: String,
    kept_before: String,
    alt: (String, String),
    asread: Option<AsRead>,
    draw_type: Option<String>,
    own: Option<Vec<route::Seg>>,
    route: Option<(f64, f64)>,
    ends: [(f64, f64); 2],
    file_route: Option<Vec<(String, String)>>,
    no_path: bool,
    unseen: bool,
    segs: Vec<route::Seg>,
    hops: bool,
    path: String,
    view_box: String,
    paragraphs: String,
    holds_text: bool,
    read: Vec<(usize, String)>,
    plain: String,
    text_native: bool,
    ops: Vec<Op>,
    style_names: Vec<&'static str>,
    display: Option<Display>,
    glued: [Option<EndGlue>; 2],
    layer_text: Option<String>,
    layer_row: Option<u32>,
    tier2: payload::Tier2,
    dia: Vec<(String, String)>,
    graphic: Option<String>,
    paragraph: Option<String>,
    tag: String,
    wrote: Vec<(Ns, &'static str)>,
}

impl<'a, 'e, 'w, 't> Connector<'a, 'e, 'w, 't> {
    fn start(ed: &'a mut Editor<'e, 'w>, args: ConnectorText<'a, 't>) -> Result<Connector<'a, 'e, 'w, 't>, WriteError> {
        let ConnectorText { n, diff, pfx, connects, id, z, tc, targets } = args;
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
        Ok(Connector {
            ed,
            n,
            diff,
            pfx,
            connects,
            id,
            z,
            tc,
            targets,
            parents,
            kept_body,
            kept_before,
            alt,
            asread,
            draw_type: None,
            own: None,
            route: None,
            ends: [(0.0, 0.0); 2],
            file_route: None,
            no_path: false,
            unseen: false,
            segs: Vec::new(),
            hops: false,
            path: String::new(),
            view_box: String::new(),
            paragraphs: String::new(),
            holds_text: false,
            read: Vec::new(),
            plain: String::new(),
            text_native: false,
            ops: Vec::new(),
            style_names: Vec::new(),
            display: None,
            glued: [None; 2],
            layer_text: None,
            layer_row: None,
            tier2: payload::Tier2::default(),
            dia: Vec::new(),
            graphic: None,
            paragraph: None,
            tag: String::new(),
            wrote: Vec::new(),
        })
    }

    /// **A route kind the standard's three types cannot say** (a kind of the VSDX application's own, any pair of the two cells that is no `standard`, `line` or `curve`) is written as the default type (it was
    /// refused, and `file.check_compatibility` gave the same refusal), and one that follows the page as the type of what that draws ([`route_type::drawn_kind`]): the reader makes a kind of the
    /// type, and the cells that say the kind the connector has ride in DiaCraft's data ([`Native::route`]), so that it reads back with them. The type the file wrote is written as written, while it
    /// says what the cells say (an edit of the cells wins, and the type is written from them).
    fn route_type(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let kind = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let page = if let Owner::Page(id) = self.n.at.owner { self.ed.resolver.page(id) } else { None };
        let of_page = |name: &str| page.and_then(|page| page.sheet.cell(name)?.value.as_ref()?.number());
        let drawn = |own: &str, page: &str| route_type::drawn_kind(kind(own), of_page(page));
        let draw_type: Option<String> = match (drawn("ShapeRouteStyle", "RouteStyle"), drawn("ConLineRouteExt", "LineRouteExt")) {
            (Some(2.0), Some(1.0)) => Some("line".to_owned()),
            (Some(1.0), Some(2.0)) => Some("curve".to_owned()),
            _ => None,
        };
        self.draw_type = match self.asread.as_ref().and_then(|r| r.conn_type.as_ref()) {
            Some(held) if type_agrees(held.as_deref(), (kind("ShapeRouteStyle"), kind("ConLineRouteExt"))) => held.clone(),
            _ => draw_type,
        };
        Ok(())
    }

    /// **A segment of a geometry of its own that is glued is a connector of the type `line`** (the Comm-link between two shapes): another program routes a connector by its type and
    /// keeps no path of the file's (`svg:d`), so `line` is the one that draws what the figure runs along, the straight line between the glue points (`standard` and `lines` would bend it, `curve`
    /// too), and it keeps the end glued when a shape moves. The points of the figure are the path all the same (the standard asks it of a producer), and its geometry, the cells and the master ride
    /// in DiaCraft's data: a read of the file gives the zigzag back as it was, to the last digit, and not the path's, in hundredths of a millimetre. (A connector draws no fill: an area's outline is
    /// its path as it is, and the area rides in DiaCraft's data with the rest of the geometry.) **So is a fixed figure whose geometry is the plain line between its ends** (an arrow
    /// of the Extras, glued, was a `standard` connector, which another program routes in right angles): its route cells are the fixed geometry's, which a reroute leaves alone, and the straight line
    /// between the glue points is what it draws. A drawn line that is glued is straight between its glue points too (the glued bullet): another program routes a connector of no type in right
    /// angles.
    fn own_route(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let own = self.ed.own_route(self.n)?.map(|outline| outline.segs);
        if own.is_some() || is_fixed_figure(sheet) || is_drawn_line_outline(sheet) {
            self.draw_type = Some("line".to_owned());
        }
        self.own = own;
        Ok(())
    }

    /// The cells the reader makes of the type that is written, which the model's are carried against.
    fn route_cells(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        self.route = Some(route_of_type(self.draw_type.as_deref()));
        self.ends = own::ends(sheet, &self.n.outer).ok_or(WriteError::Unsupported("a new connector whose ends are not numbers"))?;
        Ok(())
    }

    /// **A route with line jumps is written without them** (a new connector that crossed another, as connectors glued to a flipped shape often do, was refused): the file's path has
    /// no place for a hop and LibreOffice draws none, so the path is the route's corners, and the rows the session has (the hops) are tier 2, which DiaCraft reads back. **A curved route**
    /// (`NURBSTo` rows) is written as the cubics it is, and its rows are tier 2 as a hop's are. **A route of any other rows** (an arc, a rounded corner, a spline, rows in shares of the frame) is written as the
    /// one line it draws ([`route::one_path`]), its rows tier 2 too. **So are the rows of a connector in a frame of its own** (a VSDX connector's, upright and as wide as its run), which the reader does not
    /// give back: its path is where the frame puts them on the page. **One that draws more than one line is written with no path**: its ends and its glue are in the file, its rows are tier 2, and the
    /// save says that another program draws a line of its own ([`crate::SaveNote::PathNotWritten`]). **One that draws no line at all** has no path either, and its style says that it has no line
    /// ([`unseen_line`]), so that another program draws none. **The route the file held is written as it was** while the rows are as they were read and the ends are where the file had them; a
    /// connector the file wrote no path for, whose rows are still the straight line the reader makes of it, is written with none.
    fn route_path(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let file_route: Option<Vec<(String, String)>> =
            self.asread.as_ref().filter(|r| self.ed.ends_as_read(r, self.ends)).and_then(|r| r.route.clone());
        let no_path = self.asread.as_ref().is_some_and(|r| !r.route_held) && is_line_outline(sheet);
        self.no_path = no_path;
        if file_route.is_some() || no_path {
            self.file_route = file_route;
            return Ok(());
        }
        if route::draws_no_line(sheet) {
            (self.no_path, self.hops, self.unseen) = (true, true, true);
            return Ok(());
        }
        let steps = &mut self.ed.work.cells_compared;
        let outer = &self.n.outer;
        let (segs, hops) = match self.own.clone() {
            Some(figure) => (figure, false),
            None => match route::of(sheet, outer) {
                Some(segs) => (segs, !route::rows_read_back(sheet)),
                None => {
                    let segs = route::without_hops(sheet, outer, steps)
                        .or_else(|| route::curve(sheet, outer, steps))
                        .or_else(|| route::one_path(sheet, outer, steps));
                    (segs.unwrap_or_default(), true)
                }
            },
        };
        match route::text(&segs, self.diff.height) {
            Some((path, view_box)) => {
                self.segs = segs;
                self.hops = hops;
                self.path = path;
                self.view_box = view_box;
            }
            None => {
                self.no_path = true;
                self.hops = true;
                self.ed.notes.push(crate::SaveNote::PathNotWritten { page: self.diff.page_at, shape: self.n.shape.id });
            }
        }
        Ok(())
    }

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
        let (_, mut ops, mut style_names) = native_style_as(&look, &CONNECTOR_CELLS, self.asread.is_some(), true);
        crate::write::styling::held::graphic_ops_said(&self.n.shape, &mut ops, &mut style_names);
        let mut ops = if self.asread.is_some() { self.ed.in_cell_units(ops, sheet) } else { ops };
        let mut display = crate::write::styling::fx::display_of(sheet, &ops, self.asread.is_some());
        crate::write::styling::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        if self.unseen {
            unseen_line::say_none(sheet, &mut ops, &mut style_names, &mut display);
        }
        if self.holds_text && self.parents.graphic.is_none() {
            let new_style = self.asread.is_none();
            if new_style {
                ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-horizontal-align", val: Val::Text("center".to_owned()) });
            }
            let padding = if self.draw_type.is_none() && sheet.cell("TxtPinX").is_some() {
                self.ed.label_padding(sheet, &self.n.outer, &self.segs, self.asread.as_ref(), self.file_route.is_some())?
            } else {
                None
            };
            if (new_style || padding.is_some()) && sheet.cell("VerticalAlign").is_none() {
                ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-vertical-align", val: Val::Text("middle".to_owned()) });
                display.adds.push("VerticalAlign");
            }
            if let Some([left, right]) = padding {
                for (cell, local, value) in [("LeftMargin", "padding-left", left), ("RightMargin", "padding-right", right)] {
                    ops.retain(|op| (op.ns, op.local) != (Ns::Fo, local));
                    ops.push(Op { prop: GRAPHIC, ns: Ns::Fo, local, val: Val::Length(value) });
                    display.adds.push(cell);
                }
            }
        }
        self.ops = ops;
        self.style_names = style_names;
        self.display = Some(display);
        Ok(())
    }

    fn glued_ends(&mut self) {
        let (_, _, free) = self.targets;
        let glued_end = |begin: bool| {
            self.connects
                .iter()
                .filter(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin") == begin))
                .find(|c| c.to_part.is_some_and(|part| part != 3 && !free(c.to_sheet, part)))
                .map(|c| EndGlue::of(c))
        };
        self.glued = [glued_end(true), glued_end(false)];
    }

    fn layer(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let layer = self.diff.layers.of_shape(sheet);
        let (layer_text, layer_row) = match &self.asread {
            Some(r) => self.ed.read_layer(r.layer.as_deref(), sheet, &self.diff.layers)?,
            None => (Some(layer.name.clone()), layer.row),
        };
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
            // (The figure's own rows are carried: the reader makes rows of the path, which is in a coarser unit. So are a drawn line's, whose rows are formulas that no path says.)
            geometry: !self.hops && self.own.is_none() && !is_drawn_line_outline(sheet),
            outline_sections: 1,
            picture: false,
            connection: !sheet.sections.iter().any(|s| s.name.as_str() == "Connection") || standard_connection(sheet),
            connector: true,
            route: self.route,
            glued: self.glued,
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
        let (mut tier2, mut dia) = self.ed.extension_of(self.n, &native, self.tc)?;
        if let Some(path) = self.path_stamp() {
            crate::ext::tier3::stamp_encoded(&mut tier2, &mut dia, path);
        }
        self.tier2 = tier2;
        self.dia = dia;
        Ok(())
    }

    /// The stamp of the path the element is written with, for the rows carried beside it: the file's own route held as it was, or the route written now. `None` for a figure
    /// (`route::is_routed`) and for an element written with no path.
    fn path_stamp(&self) -> Option<crate::ext::fingerprint::Fp> {
        if !route::is_routed(&self.n.shape.sheet) {
            return None;
        }
        let path = match &self.file_route {
            Some(held) => held.iter().find(|(name, _)| name == "svg:d").map(|(_, value)| value.as_str()),
            None => (!self.no_path && !self.ed.legacy).then_some(self.path.as_str()),
        };
        path.and_then(crate::ext::tier3::route_fp)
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
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut tag = format!("<{0}:connector{1}", self.pfx.draw, self.pfx.declare);
        // **A connector another connector is glued to is named**: the end that names it was written with the id given it, and a connector written without one would leave that end
        // naming nothing, so that the file read back has it free (its glue lost, its ends values) where the drawing had it glued.
        let styles = (self.graphic.as_deref(), self.paragraph.as_deref(), self.layer_text.as_deref());
        tag.push_str(&self.ed.head_attrs(HeadAttrs { n: self.n, pfx: self.pfx, styles, z: self.z, id: self.id, wrote: &mut wrote }));
        if let Some(t) = &self.draw_type {
            tag.push_str(&self.pfx.attr(Ns::Draw, "type", t));
        }
        self.tag = tag;
        self.wrote = wrote;
        Ok(())
    }

    fn glue_attrs(&mut self) -> Result<(), WriteError> {
        let (id_of, glue_of, free) = self.targets;
        for (start, label) in [(true, "start"), (false, "end")] {
            let Some(c) = self.connects.iter().find(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin") == start)) else { continue };
            // An end glued to a connector is written free, where it is drawn: its glue is carried in DiaCraft's data.
            if c.to_part.is_some_and(|part| free(c.to_sheet, part)) {
                continue;
            }
            let target = id_of(c.to_sheet).ok_or(WriteError::Unsupported("a connector glued to a shape the writer cannot name"))?;
            self.tag.push_str(&self.pfx.attr(Ns::Draw, &format!("{label}-shape"), &target));
            match c.to_part {
                Some(3) => {}
                Some(p) if p >= 100 => {
                    let attr = format!("{label}-glue-point");
                    let id = glue_of(c.to_sheet, p - 100)
                        .ok_or(WriteError::Unsupported("a connector glued to a connection point past the ones a shape can hold"))?;
                    self.tag.push_str(&self.pfx.attr(Ns::Draw, &attr, &id.to_string()));
                    self.wrote.push((Ns::Draw, if start { "start-glue-point" } else { "end-glue-point" }));
                }
                _ => return refuse("a connection of a kind the writer does not know"),
            }
        }
        Ok(())
    }

    fn ends_and_path(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        if self.asread.is_some() {
            let ends = self.ed.ends_attrs(self.asread.as_ref(), sheet, self.ends, self.pfx, &mut self.wrote)?;
            self.tag.push_str(&ends);
        } else {
            let values = [
                ("x1", self.ends[0].0),
                ("y1", self.diff.height - self.ends[0].1),
                ("x2", self.ends[1].0),
                ("y2", self.diff.height - self.ends[1].1),
            ];
            for (local, v) in values {
                self.tag.push_str(&self.pfx.attr(Ns::Svg, local, &self.ed.length(v)?));
                self.wrote.push((Ns::Svg, static_name(local)));
            }
        }
        // The route as a path is ODF 1.2's: a connector of a part of ODF 1.0 or 1.1 is its ends (the schemas of those versions have neither `svg:d` nor `svg:viewBox` on a
        // `draw:connector`).
        if let Some(held) = &self.file_route {
            let held = self.ed.held_route(self.pfx, held)?;
            self.tag.push_str(&held);
        } else if self.no_path {
        } else if !self.ed.legacy {
            self.tag.push_str(&self.pfx.attr(Ns::Svg, "d", &self.path));
            self.tag.push_str(&self.pfx.attr(Ns::Svg, "viewBox", &self.view_box));
            self.wrote.push((Ns::Svg, "d"));
            self.wrote.push((Ns::Svg, "viewBox"));
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<Element, WriteError> {
        self.ed.work.charge_attribute(self.ed.limits)?;
        let tier2 = (!self.dia.is_empty()).then(|| Arc::new(std::mem::take(&mut self.tier2)));
        self.ed.text_style_element(&self.n.shape.sheet, &self.parents)?;
        self.ed.kept_tag(&mut self.tag, self.pfx)?;
        Ok((
            format!(
                "{tag}>{before}{paragraphs}{body}</{}:connector>",
                self.pfx.draw,
                tag = self.tag,
                before = self.kept_before,
                paragraphs = self.paragraphs,
                body = self.kept_body
            ),
            NewWrote { attrs: std::mem::take(&mut self.wrote), paras: std::mem::take(&mut self.read), tier2, ..NewWrote::default() },
        ))
    }
}

/// A new connector written as its `draw:connector` element: its type, its ends, its glue, its path, its text and its style.
pub(super) fn connector_text(ed: &mut Editor<'_, '_>, args: ConnectorText<'_, '_>) -> Result<Element, WriteError> {
    let mut connector = Connector::start(ed, args)?;
    connector.route_type()?;
    connector.own_route()?;
    connector.route_cells()?;
    connector.route_path()?;
    connector.text()?;
    connector.style()?;
    connector.glued_ends();
    connector.layer()?;
    connector.native()?;
    connector.styles()?;
    connector.tag()?;
    connector.glue_attrs()?;
    connector.ends_and_path()?;
    connector.finish()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connector_text/tests.rs"]
mod tests;
