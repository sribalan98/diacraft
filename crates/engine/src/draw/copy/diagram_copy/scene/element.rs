//! The elements of one shape: its outline, its text, and the ends of an arrow.

use diacraft_color::Rgba;
use diacraft_doc::Connect;
use diacraft_scenejson::Dash;
use diacraft_scenejson::write::{Ink, Kept, Look, Made, Of, arrowhead, corner_is_kept, is_a_dot, is_too_long};

use super::form::{Form, Outline, Part};
use super::picture;
use super::words::{Laid, is_level};
use super::{Bind, Item, Key, Mapper, case_of, refused};
use crate::draw::Problem;
use crate::draw::diagram_copy::edge::nearest;
use crate::draw::line_glue::held_on;

/// The line round a picture that the file cannot hold.
const PLACEHOLDER: Rgba = Rgba::rgb(0xbb, 0xbb, 0xbb);
/// How far, px, the middle of a connector's text may stand from its line and be on it.
const ON_THE_LINE: f64 = 1.0;

/// What every element of a shape is given, and what only the first is.
struct Common {
    of: Of,
    kept: Kept,
}

/// The element of a shape that its text belongs to.
enum Holder {
    /// None: the text is an element on its own.
    Nothing,
    /// A box element that takes the text in its middle.
    Box(Made),
    Arrow(Made, Vec<[f64; 2]>),
}

/// An end of a one-dimensional shape that is glued.
struct Glued {
    begin: bool,
    /// What it is glued to, `None` for what no element is made of.
    to: Option<(Key, bool)>,
}

impl Common {
    fn next(&mut self) -> Of {
        Of { kept: std::mem::take(&mut self.kept), ..self.of.clone() }
    }
}

impl<'d> Mapper<'_, 'd> {
    /// Writes the elements of a shape, the text last. A label that is written with its owner is passed over.
    pub(super) fn write(&mut self, item: &Item<'d>) -> Result<(), Problem> {
        if item.key.is_some_and(|key| self.with_their_owner.contains(&key)) {
            return Ok(());
        }
        let form = self.form(item.sheet, &item.node, self.shows_foreign(&item.node, item.shape));
        let mut common = self.common(item);
        let own = self.text(item);
        let label = item.key.and_then(|key| self.labels.get(&key)).copied();
        let before = self.writer.len();
        let unsaid =
            [("excalidraw_write_link_dropped", common.of.link.is_some()), ("excalidraw_write_lock_dropped", self.flag(&item.node, "LockSelect"))];
        // A text that its shape's element cannot hold is kept with it by a group, and so are the lines of an outline.
        let alone = matches!(&form, Form::Nothing)
            || match &form {
                Form::Outline(outline) => outline.parts.len() == 1 && (own.is_none() || self.arrow_route(item, outline).is_some()),
                Form::Box { .. } => own.is_none() || self.block_is_the_shapes(item.sheet, &item.node),
                _ => own.is_none(),
            };
        if !alone {
            let group = self.writer.group(item.stream);
            common.of.groups.insert(0, group);
        }
        let holder = match form {
            Form::Nothing => Holder::Nothing,
            Form::Box { kind, corner, fill, line } => {
                let look = self.look(item, fill, line);
                self.effects(item, false);
                let place = self.place(item.sheet, &item.node);
                if corner > 0.0 && kind != diacraft_scenejson::write::BoxKind::Ellipse && !corner_is_kept(kind, place.width, place.height, corner) {
                    self.count("excalidraw_write_corner_approximated", item.shape);
                }
                let made = self.writer.shape(kind, place, &look, Some(corner), common.next()).map_err(refused)?;
                self.hold(item, made);
                if alone { Holder::Box(made) } else { Holder::Nothing }
            }
            Form::Outline(outline) => self.outline(item, &outline, &mut common)?,
            Form::Picture => self.picture(item, &mut common)?,
        };
        if let Some(laid) = own {
            let made = self.words(item, &laid, holder, common.next())?;
            if self.writer.len() == before + 1 {
                self.hold(item, made);
            }
        } else if let Some(label) = label {
            let items = std::rc::Rc::clone(&self.items);
            if let Some(label) = items.get(label)
                && let Some(laid) = self.text(label)
            {
                let mut common = self.common(label);
                self.words(label, &laid, holder, common.next())?;
            }
        }
        if self.writer.len() == before {
            // A shape that draws nothing, as most groups, has no element to say these.
            for (class, _) in unsaid.into_iter().filter(|(_, held)| *held) {
                self.count(class, item.shape);
            }
        }
        Ok(())
    }

    /// Notes the element that arrows hold on to for a shape.
    fn hold(&mut self, item: &Item<'d>, made: Made) {
        if let Some(key) = item.key {
            self.made.entry(key).or_insert(made);
        }
    }

    /// What the elements of a shape have in common, what it loses beside its drawing counted.
    fn common(&mut self, item: &Item<'d>) -> Common {
        self.structure(&item.node, item.shape);
        let behind = self.sheets.get(item.sheet).is_some_and(|of| of.behind);
        let locked = self.locked(&item.node, item.shape) || behind;
        let link = self.link(&item.node, item.shape);
        let of = Of { stream: item.stream, groups: item.groups.clone(), link, locked, kept: Kept::default() };
        Common { of, kept: self.kept(&item.node) }
    }

    /// Writes a text: in its box, on its arrow, or where it stands.
    fn words(&mut self, item: &Item<'d>, laid: &Laid, holder: Holder, of: Of) -> Result<Made, Problem> {
        self.text_losses(item, laid);
        match holder {
            Holder::Box(made) => self.writer.text_in(made, &laid.words, of),
            Holder::Arrow(made, route) => {
                let (at, share) = on_route(&route, laid.centre);
                let moved = (laid.centre[0] - at[0]).hypot(laid.centre[1] - at[1]) > ON_THE_LINE;
                if moved || !is_level(laid.angle) {
                    self.count("excalidraw_write_text_moved", item.shape);
                }
                self.writer.text_on(made, &laid.words, at, share, of)
            }
            Holder::Nothing => self.writer.free_text(&laid.words, laid.centre, laid.angle, of),
        }
        .map_err(refused)
    }

    /// Writes an outline line by line. The route of a one-dimensional shape is an arrow when an end of it has a mark or something to hold on to.
    fn outline(&mut self, item: &Item<'d>, outline: &Outline, common: &mut Common) -> Result<Holder, Problem> {
        let any = |of: fn(&Part) -> bool| outline.parts.iter().any(of);
        let look = self.look(item, any(|part| part.fill), any(|part| part.line));
        let one_line = outline.route.is_some() && outline.parts.len() == 1;
        if !one_line {
            self.count("excalidraw_write_shape_as_outline", item.shape);
        }
        for (class, lost) in [("excalidraw_write_holes_filled", outline.pieces), ("excalidraw_write_outline_approximated", outline.rough)] {
            if lost {
                self.count(class, item.shape);
            }
        }
        let heads = ["BeginArrow", "EndArrow"].map(|name| self.number(&item.node, name));
        // Marks at the ends of an open line that is no connector are not kept.
        let marks = heads.iter().any(|head| arrowhead(*head).0.is_some());
        self.effects(item, marks && outline.route.is_none() && outline.parts.iter().any(|part| !part.closed));
        let arrow = self.arrow_route(item, outline);
        let mut holder = Holder::Nothing;
        let mut too_long = false;
        for (at, part) in outline.parts.iter().enumerate() {
            if is_too_long(&part.points) {
                too_long = true;
                continue;
            }
            let look = Look { line: look.line.filter(|_| part.line), fill: look.fill.filter(|_| part.fill), ..look };
            if arrow != Some(at) {
                self.writer.line(&part.points, &look, common.next()).map_err(refused)?;
                continue;
            }
            if is_a_dot(&part.points) {
                continue;
            }
            let heads = heads.map(|head| {
                let (name, nearest) = if part.closed { (None, false) } else { arrowhead(head) };
                if nearest {
                    self.count("excalidraw_write_line_end_approximated", item.shape);
                }
                name
            });
            let made = self.writer.arrow(&part.points, &look, heads, common.next()).map_err(refused)?;
            self.glue(item, made);
            holder = Holder::Arrow(made, part.points.clone());
        }
        if too_long {
            self.count("excalidraw_write_shape_dropped", item.shape);
        } else if arrow.is_none() && outline.route.is_some() {
            // A line has nothing to hold on to a shape with.
            for _ in self.glued_ends(item) {
                self.count("excalidraw_write_glue_dropped", item.shape);
            }
        }
        Ok(holder)
    }

    /// Which part of the outline of a shape is written as an arrow.
    fn arrow_route(&mut self, item: &Item<'d>, outline: &Outline) -> Option<usize> {
        let at = outline.route?;
        let route = outline.parts.get(at)?;
        self.is_an_arrow(item, route).then_some(at)
    }

    /// Whether `route`, the line of a one-dimensional shape, is an arrow: one end of it has a mark, or is glued to a shape that an arrow can hold on to.
    pub(super) fn is_an_arrow(&mut self, item: &Item<'d>, route: &Part) -> bool {
        if is_too_long(&route.points) {
            return false;
        }
        let marked = !route.closed && ["BeginArrow", "EndArrow"].iter().any(|name| arrowhead(self.number(&item.node, name)).0.is_some());
        marked || self.glued_ends(item).iter().any(|end| end.to.is_some_and(|(key, _)| self.can_be_held(key)))
    }

    /// Asks for the ends of `arrow` to be held, once every element is made.
    fn glue(&mut self, item: &Item<'d>, arrow: Made) {
        for Glued { begin, to } in self.glued_ends(item) {
            match to {
                Some((target, inside)) => self.binds.push(Bind { arrow, begin, target, inside, case: case_of(item.shape) }),
                None => self.count("excalidraw_write_glue_dropped", item.shape),
            }
        }
    }

    /// The glued ends of a one-dimensional shape, the begin first: those of its `Connect` rows, and those a formula holds on a line.
    fn glued_ends(&self, item: &Item<'d>) -> Vec<Glued> {
        const WHOLE_SHAPE: u32 = 3;
        const FIRST_POINT: u32 = 100;
        let Some((sheet, id)) = item.key else { return Vec::new() };
        let rows: &[Connect] = self.sheets.get(sheet).and_then(|of| of.glue.get(&id)).map(Vec::as_slice).unwrap_or_default();
        let end = |begin: bool| {
            let cell = if begin { "Begin" } else { "End" };
            let row = rows.iter().find(|row| row.from_cell.as_deref().is_some_and(|from| from.starts_with(cell)));
            if let Some(row) = row {
                let part = row.to_part.unwrap_or(0);
                let to = (part == WHOLE_SHAPE || part >= FIRST_POINT).then_some(((sheet, row.to_sheet), part >= FIRST_POINT));
                return Some(Glued { begin, to });
            }
            let [x, y] = ["X", "Y"].map(|axis| item.shape.sheet.cell(&format!("{cell}{axis}")).and_then(|cell| cell.formula.text()));
            held_on(x?, y?).map(|_| Glued { begin, to: None })
        };
        [true, false].into_iter().filter_map(end).collect()
    }

    /// Writes a picture, or the box it stood in where the file cannot hold it.
    fn picture(&mut self, item: &Item<'d>, common: &mut Common) -> Result<Holder, Problem> {
        let node = &item.node;
        let place = self.place(item.sheet, node);
        self.effects(item, false);
        if let Some((file, media)) = self.picture_of(&item.node, item.shape)? {
            let crop = match self.part_of(node, media) {
                picture::Part::Whole => None,
                picture::Part::Cropped(crop) => Some(crop),
                picture::Part::NotKept => {
                    self.count("excalidraw_write_picture_crop_dropped", item.shape);
                    None
                }
            };
            let made = self.writer.image(place, file, node.flips(self.reader), crop, common.next()).map_err(refused)?;
            self.hold(item, made);
            return Ok(Holder::Nothing);
        }
        self.count("excalidraw_write_picture_dropped", item.shape);
        let look = Look { line: Some(Ink { colour: PLACEHOLDER, transparency: 0.0 }), fill: None, width: 1.0, dash: Dash::Solid };
        let made = self.writer.shape(diacraft_scenejson::write::BoxKind::Rectangle, place, &look, None, common.next()).map_err(refused)?;
        self.hold(item, made);
        Ok(Holder::Nothing)
    }
}

/// The place of the route nearest to `at`, and the share of its length that leads there.
fn on_route(route: &[[f64; 2]], at: [f64; 2]) -> ([f64; 2], f64) {
    let points: Vec<(f64, f64)> = route.iter().map(|p| (p[0], p[1])).collect();
    let share = nearest(&points, (at[0], at[1])).map_or(0.5, |(share, _, _)| share);
    let length = |a: &(f64, f64), b: &(f64, f64)| (b.0 - a.0).hypot(b.1 - a.1);
    let legs = || points.iter().zip(points.iter().skip(1));
    let mut left = share * legs().map(|(a, b)| length(a, b)).sum::<f64>();
    let mut place = points.first().copied().unwrap_or((at[0], at[1]));
    for (a, b) in legs() {
        let leg = length(a, b);
        if leg <= 0.0 {
            continue;
        }
        let part = (left / leg).clamp(0.0, 1.0);
        place = (a.0 + (b.0 - a.0) * part, a.1 + (b.1 - a.1) * part);
        if left <= leg {
            break;
        }
        left -= leg;
    }
    ([place.0, place.1], share)
}
