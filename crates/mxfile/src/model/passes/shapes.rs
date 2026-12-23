//! Shapes: the second pass over a page's cells, children before their parents, makes each vertex a [`Shape`] of the model.
//!
//! * **Its frame** is in its group's frame ([`groups`]); a group has no flip cells, as its outline is mirrored. **Its look** is
//!   [`fill`], [`outlines`] and [`protect`], and **a picture** is [`images`]'s.
//! * **A turned annotation** (S-R57) has its frame turned by its `direction` ([`Turned`]), kept in `User.drawio_turned`; its box stays where it is.
//! * **A hidden cell** is kept hidden, unless it is a child of a container that was folded.
//! * **A group** is drawn behind its members (`DisplayMode` 1), its words with it: a label's are under its picture where they overlap.
//! * **A stand-in** (S-R13, M-KEEP): a shape the table does not name is the box, counted by its name (`drawio_shape_approximated`), with its name, its icon and
//!   the values a save needs kept in `User` rows. The effects that have no place are counted, and the shape is drawn plain.
//!
//! Each shape is charged to the model after it is made, before the next is begun: the read passes its budget of memory by one shape at the most.

mod cx;
mod turned;

use cx::Cx;
use std::sync::Arc;
pub(in crate::model) use turned::Turned;

use diacraft_doc::{Cell as DocCell, Links, Shape, ShapeList, ShapeType, Sheet, round9};

use super::kit;
use super::walk::Place;
use crate::error::DrawioError;
use crate::model::connectors::points::{self, Added};
use crate::model::contents::text::{self, Block, TextIn, Turn};
use crate::model::drawing::groups::{self, Frame};
use crate::model::figures::fill::{self, Opts};
use crate::model::figures::library::{
    self, DIRECTION_ROW, MARK_MASTER, MARK_POINTS, MARK_STANDARD_POINTS, MARK_TEXT, MARK_TEXT_INSIDE, MARK_TEXT_OWN, TURNED_ROW,
};
use crate::model::figures::outlines::{self, Box2, Ctx, Family, Marks};
use crate::model::{Builder, PageFacts, ShapeOut, contents::data, figures::images, figures::protect, figures::stencil, passes::cost};
use crate::read::cells::{Cell, CellId};
use crate::read::decode::keep_char;
use crate::read::geom::PX_PER_IN;
use crate::report::{Reading, Unit};
use crate::style::{Colour, Direction, Key, Paints, Style};

/// Every shape is linked to the root style, as the shapes of real files are, so that the look it does not set is read from it (a shape with no link reads none).
pub(in crate::model) const ROOT_LINKS: Links = Links { line: Some(0), fill: Some(0), text: Some(0) };

/// The most characters of a shape's name that a `User` row keeps.
const KEPT_NAME_CHARS: usize = 256;

/// What a shape is made from.
pub(in crate::model) struct Input<'a> {
    pub(in crate::model) cell: &'a Cell,
    /// The front cell of the group, whose label is its text; `None` for any other shape.
    pub(in crate::model) words: Option<&'a Cell>,
    /// The cell's place in the page's list.
    pub(in crate::model) cid: CellId,
    pub(in crate::model) style: &'a Style,
    pub(in crate::model) paints: Paints,
    pub(in crate::model) place: Place,
    /// The group whose frame the shape is measured in, with its box and turn; `None` for a shape on the page.
    pub(in crate::model) parent: Option<Frame>,
    /// The members the shape holds, built already.
    pub(in crate::model) members: Vec<Arc<Shape>>,
    /// Whether any child of the shape is a connector: a connector is a member, so the shape is a group.
    pub(in crate::model) connectors: bool,
    /// The connection points the connectors of the page add to the shape, for the fixed ends that name a place it has no row at.
    pub(in crate::model) added: Vec<Added>,
    /// `PinX` and `PinY` of a figure on a connector, which stand in place of the pin its box gives; `None` for any other shape.
    pub(in crate::model) figure: Option<(DocCell, DocCell)>,
}

impl Builder {
    /// Makes the shape of `input` (M-GEO, M-FILL, M-PROTECT), charges it and its place to the model, and gives it.
    pub(in crate::model) fn make_shape(
        &mut self,
        reading: &mut Reading<'_>,
        input: Input<'_>,
        page: &PageFacts<'_>,
    ) -> Result<Arc<Shape>, DrawioError> {
        let Input { cell, words, cid, style, paints, place, parent, mut members, connectors, added, figure } = input;
        let inner = !members.is_empty() || connectors;
        let picture = images::plan(self, reading, cell, style, page.defs)?;
        // A picture shape that holds nothing is the picture itself; any other cell with a picture is a group of itself and the picture.
        let whole = picture.is_some() && !inner && Family::of(style.text(Key::Shape)) == Family::Image;
        let group = inner || (picture.is_some() && !whole);
        // A hidden front cell hides the outline and the text of its group, and not the group's members.
        let hidden = page.hidden_sole_layer || place.hidden || words.is_some_and(|front| !front.visible);
        let turned = Turned::of(style, group);
        let cx = Cx { cell, style, paints, place, parent, page, group, hidden, turned, figure };
        let mut out = ShapeOut {
            id: place.id,
            sheet: Sheet { links: ROOT_LINKS, ..Sheet::default() },
            text: None,
            foreign: None,
            props: data::Props::default(),
        };
        self.frame(&mut out.sheet, &cx)?;
        if group {
            // draw.io draws a cell and its label, then what it holds over them, but for a front cell; a group whose sheet says nothing draws its own figure over its members.
            out.sheet.cells.put("DisplayMode", DocCell::number(if words.is_some() { 2.0 } else { 1.0 }));
        }
        if page.layered {
            out.sheet.cells.put("LayerMember", DocCell::text_constant(&place.layer.to_string()));
        }
        self.look(reading, &mut out.sheet, &cx)?;
        self.connection_points(reading, &mut out.sheet, &cx, &added)?;
        protect::write(&mut out.sheet, style);
        if hidden {
            out.sheet.cells.put("HideText", DocCell::number(1.0));
        }
        self.count_effects(style);
        self.keep_label_border(&mut out.sheet, &cx.paints);
        if cx.figure.is_some() {
            // By which a save knows it and writes it under its connector.
            kit::user_row(&mut out.sheet, "drawio_edge_figure", "1");
        }
        // The data, then the picture, whose address joins the data's link, and the text, whose fields read the rows the data made.
        data::write(self, reading, &mut out, page, (cell, cid))?;
        if let Some(picture) = picture {
            let size = (round9(place.rect.width / PX_PER_IN), round9(place.rect.height / PX_PER_IN));
            let how = images::Placing { whole, hidden, layer: page.layered.then_some(place.layer) };
            images::apply(self, reading, &mut out, images::Placement(picture, style, size, how), &mut members)?;
        }
        self.write_text(reading, &mut out, page, &cx, (words.unwrap_or(cell), cid))?;
        // A text a cell holds says `STR`, as every cell the engine writes does (a program that reads the unit takes a text with none for a number).
        out.sheet.fit_string_units();
        let (bytes, items) = cost::sheet(&out.sheet);
        reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
        let paid = std::mem::take(&mut self.paid);
        self.tally.charge(bytes.saturating_sub(paid).saturating_add(cost::shape(members.len())))?;
        self.let_go(&mut out.sheet, bytes, false)?;
        let kind = match (&out.foreign, group) {
            (Some(_), _) => ShapeType::Foreign,
            (None, true) => ShapeType::Group,
            (None, false) => ShapeType::Shape,
        };
        Ok(Arc::new(Shape {
            kind,
            sheet: Arc::new(out.sheet),
            text: out.text,
            foreign: out.foreign,
            children: ShapeList::from_vec(members),
            ..Shape::new(out.id)
        }))
    }

    /// The text of the shape (M-TEXT), the label of `cell`: its own box is the text block, or the header of a swimlane.
    fn write_text(
        &mut self,
        reading: &mut Reading<'_>,
        out: &mut ShapeOut,
        page: &PageFacts<'_>,
        cx: &Cx<'_>,
        (cell, cid): (&Cell, CellId),
    ) -> Result<(), DrawioError> {
        let rect = cx.place.rect;
        let header = text::Header::of(cx.style, cx.direction(), cx.group);
        // The label is placed in the cell's box, in the frame the box is turned and mirrored into.
        let turn = Turn { quarters: cx.turned.map_or(0, Turned::quarters), flip: cx.flips() };
        let block = Block::Own { w: round9(rect.width / PX_PER_IN), h: round9(rect.height / PX_PER_IN), header, turn };
        text::write(self, reading, out, page, TextIn { cell, cid, style: cx.style, paints: &cx.paints, block, own: true })
    }

    /// The `Connection` section: the four standard rows, or a row for each point of `points`, or none, and the rows the connectors add. A shape of more rows than the model's budget
    /// has room for is refused before its rows are made.
    fn connection_points(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>, added: &[Added]) -> Result<(), DrawioError> {
        let base = stencil::base(self, reading, cx.style, cx.cell.connectable)?.mirrored(cx.style.group_flip(cx.group));
        let rows = base.count().saturating_add(added.len());
        if rows == 0 {
            return Ok(());
        }
        // A `points` list is read in one pass over its text, which is charged; its rows are checked against the budget before they are made.
        let text_len = cx.style.text(Key::Points).map_or(0, str::len);
        reading.charge(Unit::StyleBytes, u64::try_from(text_len).unwrap_or(u64::MAX))?;
        if !self.tally.fits(rows.saturating_mul(cost::POINT_ROW_BYTES)) {
            return Err(DrawioError::too_much_memory(self.tally.max()));
        }
        let (frame_w, frame_h) = cx.frame_px();
        let (w, h) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        if let Some(section) = points::section(&mut self.forms(), &base, added, w, h)? {
            sheet.sections.push(section);
        }
        Ok(())
    }

    /// The frame cells: the size, the pin and the turn.
    fn frame(&mut self, sheet: &mut Sheet, cx: &Cx<'_>) -> Result<(), DrawioError> {
        let rect = cx.place.rect;
        let (frame_w, frame_h) = cx.frame_px();
        let (w, h) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        let (pin_x, pin_y) = cx.figure.clone().unwrap_or_else(|| {
            let (x, y) = match &cx.parent {
                Some(group) => groups::member_pin(group, &rect),
                None => groups::page_pin(cx.page.layout.origin, cx.page.layout.height, &rect),
            };
            (DocCell::inches(x), DocCell::inches(y))
        });
        sheet.cells.put("Width", DocCell::inches(w));
        sheet.cells.put("Height", DocCell::inches(h));
        sheet.cells.put("LocPinX", self.forms().length("Width*0.5", w * 0.5)?);
        sheet.cells.put("LocPinY", self.forms().length("Height*0.5", h * 0.5)?);
        sheet.cells.put("PinX", pin_x);
        sheet.cells.put("PinY", pin_y);
        // A member's turn is its own less its group's; a turn the other way on the model's y-up page.
        let turn = cx.place.rotation - cx.parent.map_or(0.0, |g| g.rotation);
        match cx.turned {
            // The direction's turn is added to the file's, and `Angle` is held as a turned frame's is.
            Some(turned) => {
                let total = held(-(turn + turned.degrees()));
                if total != 0.0 && total.is_finite() {
                    sheet.cells.put("Angle", DocCell::angle(total.to_radians()));
                }
            }
            None if turn != 0.0 && turn.is_finite() => {
                sheet.cells.put("Angle", DocCell::angle((-turn).to_radians()));
            }
            None => {}
        }
        // A group's flips are in its outline.
        let (flip_x, flip_y) = cx.flips();
        for (on, name) in [(flip_x, "FlipX"), (flip_y, "FlipY")] {
            if on {
                sheet.cells.put(name, DocCell::number(1.0));
            }
        }
        Ok(())
    }

    /// Fill, line and shadow, the outline and the corner of the shape (M-GEO, M-FILL).
    fn look(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>) -> Result<(), DrawioError> {
        let style = cx.style;
        // A library shape that a `figure` row of the key table draws is that outline, and no stand-in.
        let figure = figure_of(style, cx.group);
        let family = figure.map_or_else(|| stencil::family(self, style), |(_, family)| family);
        let look = fill::write(sheet, style, &cx.paints, Opts { page_shadow: cx.page.shadow, dot: family == Family::Waypoint });
        let (frame_w, frame_h) = cx.frame_px();
        let (w_in, h_in) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        let (paths, drawn_as) = self.paths(reading, cx, family, look)?;
        if paths.is_empty() {
            return Ok(());
        }
        let marks = Marks { no_fill: !look.fill, no_line: !look.line, hidden: cx.hidden };
        let size = Box2 { w: w_in, h: h_in, quarter: matches!(cx.direction(), Direction::South | Direction::North) };
        sheet.sections.extend(outlines::sections(&mut self.forms(), &paths, size, marks)?);
        if let Some(rounding) = outlines::rounding(&mut self.forms(), drawn_as, style, w_in, h_in)? {
            sheet.cells.put("Rounding", rounding);
        }
        if family == Family::Stand {
            self.stand_in(sheet, cx);
        } else if style.text(Key::Shape) == Some("tableRow") {
            // Drawn as a partial rectangle, and saved back as a table's row (M-KEEP).
            keep_names(sheet, style);
        } else if let Some((row, _)) = figure {
            // Drawn, and saved back under its name.
            self.drawn.add(row.key);
            keep_names(sheet, style);
        }
        Ok(())
    }

    /// The paths of the shape: the table's for its name or its stencil's (M-STENCIL), the box for a stand-in, a picture's frame and a stencil that cannot be drawn; none for a group that draws nothing, which has
    /// no `Geometry` section. A swimlane whose body has a colour of its own loses it, and says so. Beside them, the family whose corners the outline has: a
    /// stencil that cannot be drawn is the default shape (S-R14), which `rounded=1` rounds as a stand-in's box.
    fn paths(
        &mut self,
        reading: &mut Reading<'_>,
        cx: &Cx<'_>,
        family: Family,
        look: fill::Look,
    ) -> Result<(Vec<outlines::Path>, Family), DrawioError> {
        let style = cx.style;
        let (frame_w, frame_h) = cx.frame_px();
        let body_filled = family == Family::Swimlane && cx.paints.swimlane_fill.is_some() && cx.paints.swimlane_fill == cx.paints.fill;
        if family == Family::Swimlane && cx.paints.swimlane_fill.is_some() && !body_filled {
            let label = &self.label;
            reading.note_lazy(crate::model::warn::SWIMLANE_FILL_DROPPED, || crate::report::page_case(label, &cx.cell.id));
        }
        let ctx = Ctx { style, w: frame_w, h: frame_h, direction: cx.direction(), body_filled };
        let flip = style.group_flip(cx.group);
        let drawn = if family == Family::Stencil { stencil::outline(self, reading, cx.cell, &ctx, flip)? } else { None };
        let drawn_as = if family == Family::Stencil && drawn.is_none() { Family::Stand } else { family };
        let paths = drawn.unwrap_or_else(|| outlines::paths(family, &ctx, flip));
        // A group whose style removes fill and line draws nothing: it has no Geometry section.
        if cx.group && family == Family::Box && !look.fill && !look.line {
            return Ok((Vec::new(), drawn_as));
        }
        Ok((paths, drawn_as))
    }

    /// Keeps the name of a stand-in beside it (M-KEEP) and counts it (S-R13). A library shape that has a `master` row of the key table ([`library`]) and meets S-R50's conditions is marked
    /// for the engine's step after the read, which makes it an instance of the row's master (S-R50): it is counted as drawn, not as a stand-in, and keeps the same `User` rows, with the
    /// marks that step reads (transient: it removes them).
    fn stand_in(&mut self, sheet: &mut Sheet, cx: &Cx<'_>) {
        let style = cx.style;
        let Some(name) = style.text(Key::Shape) else { return };
        // A figure on a connector stays the stand-in: no master takes its place.
        let mapped = library_row(style, cx.group || cx.figure.is_some()).filter(|row| row.kind == library::Kind::Master);
        match mapped {
            Some(row) => self.drawn.add(row.key),
            None => self.approx.add(name),
        }
        keep_names(sheet, style);
        // A frame turned by `direction` keeps the word, so that a save says it again.
        if let Some(turned) = cx.turned {
            kit::user_row(sheet, TURNED_ROW, turned.word());
        }
        // What a save needs of the style beside the name: of a block arrow, a BPMN or a C4 shape that stays a box, what drew it; of one drawn as a master, the word that chose it where
        // several would have.
        let kept = match mapped {
            Some(row) => row.kept_values(|key| library_value(style, key)).map(|values| (library::VALUES_ROW, values)),
            None => library::arrow_values(name, |key| library_value(style, key))
                .map(|values| (library::ARROW_VALUES_ROW, values))
                .or_else(|| library::box_values(name, |key| box_value(style, key)).map(|values| (library::VALUES_ROW, values))),
        };
        if let Some((row, values)) = kept {
            kit::user_row(sheet, row, &values);
        } else if mapped.is_none()
            && cx.turned.is_none()
            && let Some(word) = turned_word(style.direction())
        {
            kit::user_row(sheet, DIRECTION_ROW, word);
        }
        if let Some(row) = mapped {
            kit::user_row(sheet, MARK_MASTER, row.target);
            let rows = match points::Base::of(style, cx.cell.connectable) {
                points::Base::Standard => MARK_STANDARD_POINTS.to_owned(),
                other => other.count().to_string(),
            };
            kit::user_row(sheet, MARK_POINTS, &rows);
            kit::user_row(sheet, MARK_TEXT, if text::label_in_box(style) { MARK_TEXT_INSIDE } else { MARK_TEXT_OWN });
        }
    }

    /// Keeps and counts the shape name of a connector that is not draw.io's own `connector` (M-KEEP, S-R13): the connector is drawn plain, and the name, the colour its style
    /// fills it with and the widths a save needs are kept in `User` rows. A `link` is drawn with no arrowheads, which the caller sees to.
    pub(in crate::model) fn keep_connector_shape(&mut self, sheet: &mut Sheet, style: &Style, fill: Option<Colour>) {
        let Some(name) = style.text(Key::Shape).filter(|name| *name != "connector") else { return };
        self.approx.add(name);
        kit::user_row(sheet, "drawio_shape", &kept(name));
        if let Some(values) = library::connector_values(|key| style.own_value(key)) {
            kit::user_row(sheet, library::ARROW_VALUES_ROW, &values);
        }
        if let Some(fill) = fill.filter(|_| style.is_set(Key::FillColor)) {
            sheet.cells.put("FillForegnd", DocCell::text_constant(&fill.to_hex()));
        }
    }

    /// Keeps the border round a cell's own label, which is not drawn (M-KEEP): counted as a key of the style that is not read, and kept as `#RRGGBB` for a save.
    pub(in crate::model) fn keep_label_border(&mut self, sheet: &mut Sheet, paints: &Paints) {
        let Some(border) = paints.label_border.filter(|colour| colour.a > 0) else { return };
        self.unkept_borders = self.unkept_borders.saturating_add(1);
        kit::user_row(sheet, "drawio_label_border", &format!("#{:02X}{:02X}{:02X}", border.r, border.g, border.b));
    }

    /// Counts each effect key a cell turns on.
    fn count_effects(&mut self, style: &Style) {
        for (slot, key) in self.effects.iter_mut().zip([Key::Glass, Key::Sketch, Key::Comic, Key::Rough]) {
            if style.flag(key) {
                *slot = slot.saturating_add(1);
            }
        }
    }
}

/// The word of a `direction` that turns a shape in draw.io; `None` for `east`, which turns nothing.
fn turned_word(direction: Direction) -> Option<&'static str> {
    match direction {
        Direction::East => None,
        Direction::South => Some("south"),
        Direction::West => Some("west"),
        Direction::North => Some("north"),
    }
}

/// An angle in degrees held to above −180 and up to 180, the way a frame's `Angle` is held when a direction turns it.
fn held(degrees: f64) -> f64 {
    let turn = degrees.rem_euclid(360.0);
    if turn > 180.0 { turn - 360.0 } else { turn }
}

/// `text` as a `User` row keeps it: at most [`KEPT_NAME_CHARS`] characters, none that XML cannot hold.
fn kept(text: &str) -> String {
    text.chars().take(KEPT_NAME_CHARS).filter(|c| keep_char(*c)).collect()
}

/// The icon a style names by `resIcon`, `prIcon` or `grIcon`, with the key that names it.
fn icon_of(style: &Style) -> Option<(Key, &str)> {
    [Key::ResIcon, Key::PrIcon, Key::GrIcon].into_iter().find_map(|key| style.text(key).map(|icon| (key, icon)))
}

/// Keeps the draw.io name of a library shape beside its cells (M-KEEP): `User.drawio_shape`, and the icon that names it with the key that held it.
fn keep_names(sheet: &mut Sheet, style: &Style) {
    let Some(name) = style.text(Key::Shape) else { return };
    kit::user_row(sheet, "drawio_shape", &kept(name));
    if let Some((key, icon)) = icon_of(style) {
        kit::user_row(sheet, "drawio_icon", &kept(icon));
        kit::user_row(sheet, "drawio_icon_key", key.name());
    }
}

/// The row of the key table that the vertex of `style` is drawn by, or `None` (S-R50): its shape, with the icon it names if any, has a row whose condition the
/// style's values meet (a row with none asks that `direction` not turn the shape inside its box), and the cell holds no member (`group`) and no picture.
fn library_row(style: &Style, group: bool) -> Option<&'static library::Row> {
    if group || style.text(Key::Image).is_some() {
        return None;
    }
    library::choose(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon), |name| library_value(style, name))
}

/// What the style of a library shape gives the key `name`, of those that choose its master or draw it (`direction`, `dy`, `notch`, `outline`, `symbol`, `bpmnShapeType`).
fn library_value<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    match name {
        // As the reader reads it: a word that is none of the four turns nothing.
        "direction" => style.text(Key::Direction),
        // The older form of a BPMN gateway is chosen by `outline=none`: the word is a value of its own.
        "outline" => style.written_value(name),
        _ => style.own_value(name),
    }
}

/// What a box keeps of the key `name` for the save: as [`library_value`], but a `none` as it was written.
fn box_value<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    match name {
        "direction" => style.text(Key::Direction),
        _ => style.written_value(name),
    }
}

/// The `figure` row that draws the vertex of `style`, and the family of the outline it names. The reader draws such a vertex as that family throughout: its
/// outline, and the outline a connector's end is moved to.
pub(in crate::model) fn figure_of(style: &Style, group: bool) -> Option<(&'static library::Row, Family)> {
    // A name with no `figure` row is left at once: this runs for each end of a connector too, and a name whose master the style's values choose costs a walk of the style.
    library::find(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon)).filter(|row| row.kind == library::Kind::Figure)?;
    let row = library_row(style, group).filter(|row| row.kind == library::Kind::Figure)?;
    let family = Family::of(Some(row.target));
    (family != Family::Stand).then_some((row, family))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/passes/shapes/tests.rs"]
mod tests;
