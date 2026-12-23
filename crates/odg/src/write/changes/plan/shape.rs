//! The phases of applying one shape's changes to its element.

use super::super::compare::{Flip, FrameChange, PageDiff, ShapeDiff};
use crate::ext::fingerprint::Fp;
use crate::read::Affine;
use crate::write::elements::frame::Editor;
use crate::write::elements::geometry::PageWindow;
use crate::write::elements::own::{Tier2Delta, Tier2Edit};
use crate::write::markup::scan::{Kind, ScanPage, ScanShape};
use crate::write::splice::shapes::extrude::Extruded;
use crate::write::splice::shapes::flip::{self, Form, Rewritten};
use crate::write::splice::shapes::route::{self, Route};
use crate::write::styling::stylemap::{Op, StyleEdit};
use crate::write::{SaveNote, WriteError, elements, paragraphs, styling};

/// What applying one shape's edit carries from phase to phase.
struct ShapeEdit<'a, 'e, 'w> {
    ed: &'a mut Editor<'e, 'w>,
    scan: &'a ScanPage,
    diff: &'a PageDiff,
    change: &'a ShapeDiff,
    shape: &'a ScanShape,
    poly1d: bool,
    who: (usize, u32),
    form: Form,
    rewritten: Option<(Rewritten, bool)>,
    made: ScanShape,
    grow: bool,
    written_outline: Option<Fp>,
    path_written: Option<Fp>,
    whole_written: Option<Fp>,
    path_subpaths: Option<usize>,
    extruded: Option<Extruded>,
    mirror: Option<Op>,
    base: Option<&'a Tier2Edit>,
    segment: Option<Tier2Edit>,
    flipped: Option<Tier2Edit>,
    outlined: Option<Tier2Edit>,
    stamped: Option<Tier2Edit>,
    carried_onto: Option<Tier2Edit>,
    opens: bool,
    opening: (String, String),
}

impl ShapeEdit<'_, '_, '_> {
    /// Where the shape stands, for a line with no end.
    fn place(&mut self) -> Result<(), WriteError> {
        let rewritten = match self.form {
            Form::Rewrite { rename } => {
                let window = PageWindow::of(&self.change.sheet, &self.change.outer, (self.diff.width, self.diff.height));
                Some((self.ed.rewritten_outline(&self.change.sheet, window)?, rename))
            }
            _ => None,
        };
        self.rewritten = rewritten;
        self.made = ScanShape { kind: if self.rewritten.is_some() { Kind::Custom } else { self.shape.kind }, ..*self.shape };
        super::check_turned_glue(self.change, self.made.kind, self.rewritten.is_some(), self.form)?;
        Ok(())
    }

    /// The layer the save declares that the model put the shape on.
    fn layer(&mut self) -> Result<(), WriteError> {
        if let Some(name) = &self.change.layer {
            self.ed.set_layer(self.shape, name)?;
        }
        Ok(())
    }

    /// The `draw:name` of a shape the person renamed.
    fn name(&mut self) -> Result<(), WriteError> {
        if let Some(name) = self.change.tier2.as_ref().and_then(|t| t.delta.draw_name.as_deref()) {
            self.ed.set_name(self.shape, name)?;
        }
        Ok(())
    }

    /// The outline of a segment the file holds as a polyline is written from the model when its ends or its geometry changed: the box, the view box and the data. The tier 2 that carries the
    /// segment's frame is made again from the model with it, and the fingerprint of the outline written is stamped.
    fn outline(&mut self) -> Result<(), WriteError> {
        let mut written_outline: Option<Fp> = None;
        if self.poly1d {
            if !matches!(self.change.frame, FrameChange::None) || self.change.geo.is_some() {
                written_outline = Some(super::write_segment(self.ed, self.shape, self.change, self.diff.height)?);
            }
        } else {
            super::write_frame(self.ed, (self.shape, &self.made), self.change, self.form, self.who)?;
        }
        super::write_flip_form(self.ed, self.shape, self.change, self.form, self.rewritten.as_ref().map(|(_, rename)| *rename))?;
        self.written_outline = written_outline;
        Ok(())
    }

    /// A custom shape that holds text after a retext has `draw:auto-grow-height="false"` in its style (the retext row), and so does an element rewritten as one that holds text.
    fn auto_grow(&mut self) -> Result<(), WriteError> {
        self.grow = (self.shape.kind == Kind::Custom && self.change.text.as_ref().is_some_and(paragraphs::text::TextEdit::holds_text))
            || (self.rewritten.is_some() && super::holds_text(self.ed, self.shape, self.change));
        Ok(())
    }

    /// The outline is written before the style: the rows carried beside a path are stamped with the text written. The style, the frame's
    /// `draw:auto-grow-height`, and what DiaCraft's extension carries of the shape (a group's own style carries none).
    fn style_and_data(&mut self) -> Result<(), WriteError> {
        let (mut path_written, mut whole_written, mut path_subpaths) = (None, None, None);
        if let Some(geo) = self.change.geo.as_ref().filter(|_| !self.poly1d) {
            let window = PageWindow::of(&self.change.sheet, &self.change.outer, (self.diff.width, self.diff.height));
            let outlined = self.ed.outline(self.shape, geo, window)?;
            if !outlined.wrote.is_empty() {
                self.ed.kid_edits.push((self.change.ord, outlined.wrote));
            }
            (path_written, whole_written, path_subpaths) = (outlined.path, outlined.whole, outlined.subpaths);
        }
        self.path_written = path_written;
        self.whole_written = whole_written;
        self.path_subpaths = path_subpaths;
        self.extruded = super::extrude_shape(self.ed, self.shape, self.change, self.rewritten.is_some())?;
        self.base = self.change.tier2.as_ref().filter(|_| !self.change.group);
        Ok(())
    }

    /// A segment whose outline was not written (its ends did not move: an end lost its glue and kept its place) still carries its end cells.
    fn segment_style(&mut self) -> Result<(), WriteError> {
        if self.poly1d {
            // The model measures the cells of a shape in a group from the group, so a segment that is in one, or was, has its cells carried again.
            let in_group = self.shape.parent != 0 || self.change.outer != Affine::IDENTITY;
            match self.base {
                Some(t) if self.written_outline.is_some() || in_group => {
                    let mut edit = super::segment_edit(t, self.written_outline);
                    on_page(&mut edit.delta, &self.change.outer);
                    self.segment = Some(edit);
                }
                Some(t) if !t.rebuilt.is_empty() => self.segment = Some(super::whole_frame(t)),
                _ => {}
            }
        }
        self.mirror = super::picture_mirror(self.ed, self.shape, self.change, self.form)?;
        let flipped = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            edit.and_then(|edit| super::flip_data(self.change, edit, self.form, self.rewritten.as_ref().map(|(made, _)| made)))
        };
        self.flipped = flipped;
        Ok(())
    }

    /// What the save writes of a connector's path, for the stamp of the rows carried beside it: `None` when it writes none, so that the file's stamp stays, and for a figure.
    fn path_of_route(&self) -> Option<elements::own::OutlineWrite> {
        let routed = self.change.connector && !self.poly1d && route::is_routed(&self.change.sheet);
        let Some(Route::Path(segs)) = self.change.route.as_ref().filter(|_| routed) else { return None };
        let (path, _) = route::text(segs, self.diff.height)?;
        Some(elements::own::OutlineWrite::Route(crate::ext::tier3::route_fp(&path).filter(|_| !self.ed.legacy)))
    }

    /// The rows carried beside a path this save wrote are stamped with the text written (tier 3), and all of them are carried where a read of the path does not make a section for each.
    fn stamps(&mut self) -> Result<(), WriteError> {
        let route = self.path_of_route();
        let outlined = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            let wrote = self.path_written.is_some() || self.whole_written.is_some() || self.path_subpaths.is_some() || route.is_some();
            edit.filter(|_| wrote).map(|edit| {
                let mut edit = edit.clone();
                if let Some(route) = route {
                    edit.outline = route;
                }
                if let Some(subpaths) = self.path_subpaths {
                    flip::carry_outline(&mut edit.delta, &self.change.sheet, subpaths);
                }
                if edit.outline == elements::own::OutlineWrite::Path
                    && let Some(path) = self.path_written
                {
                    edit.outline = elements::own::OutlineWrite::Written(path);
                }
                if let Some(whole) = self.whole_written {
                    edit.outline = elements::own::OutlineWrite::Whole(whole);
                }
                edit
            })
        };
        self.outlined = outlined;
        let stamped = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            edit.zip(self.extruded.as_ref()).map(|(edit, done)| super::stamped_edit(edit, done))
        };
        self.stamped = stamped;
        Ok(())
    }

    /// Only the ends glued to a shape the save writes as a connector are carried in the data: an end glued to another shape is written with its glue, as before.
    fn carried_ends(&mut self) {
        let carried_onto = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            edit.filter(|edit| !edit.onto.is_empty()).map(|edit| {
                let mut edit = edit.clone();
                edit.onto.retain(|glue| self.ed.onto_targets.contains(&(glue.to_sheet, glue.to_part == Some(3))));
                edit
            })
        };
        self.carried_onto = carried_onto;
    }

    /// What the style says besides what the restyle does: a flipped picture's mirror, and the colour of an extrusion's sides.
    fn style_extras(&mut self) -> Result<(), WriteError> {
        let mut extra: Vec<Op> = self.mirror.take().into_iter().collect();
        extra.extend(self.extruded.take().and_then(|done| done.colour).map(styling::stylemap::secondary_colour));
        let tier2 = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
        if (self.change.style.is_some() || self.grow || tier2.is_some() || !extra.is_empty())
            && let Some(carried) = self.ed.restyle(
                &self.made,
                self.change.style.as_ref().unwrap_or(&StyleEdit::default()),
                self.grow,
                tier2,
                self.diff.page_at,
                extra,
            )?
        {
            self.ed.tier2_edited.push((self.change.ord, carried));
        }
        Ok(())
    }

    /// An element written empty that is written anew has its tag opened once, with its title, description and text beside its glue points and geometry (`flip::Editor::put_geometry`).
    fn text(&mut self) -> Result<(), WriteError> {
        self.opens = self.rewritten.is_some() && self.ed.is_empty_element(self.shape);
        if let Some(edit) = &self.change.text {
            let done = if self.opens {
                let (paragraphs, done) = self.ed.first_paragraphs(self.shape, edit)?;
                self.opening.1 = paragraphs;
                done
            } else if let Some(image) = self.ed.image_without_words(self.shape) {
                self.ed.first_words(self.shape, edit, image)?
            } else {
                self.ed.retext(self.shape, edit, self.who)?
            };
            if !done.styles.is_empty() {
                self.ed.inserted.push((self.change.ord, done.styles));
            }
            if !done.expect.is_empty() {
                self.ed.zero.push((self.change.ord, done.expect));
            }
        }
        Ok(())
    }

    /// The connection points the model changed, as glue points of the file. A rewritten element's are written with it (`flip::Editor::rewrite_element`).
    /// An element that says no flips of its own keeps the glue point elements it has through a flip that changes no row.
    fn glue(&mut self) -> Result<(), WriteError> {
        let kept_points = |glue: &super::super::compare::PointsEdit| {
            self.form.is_data() && self.change.flip.as_ref().is_some_and(Flip::changed) && glue.now == glue.was
        };
        if let Some(glue) = self.change.glue_rows.as_ref().filter(|glue| self.rewritten.is_none() && !kept_points(glue)) {
            let wrote = self.ed.glue_edit(self.scan, self.shape, self.change.ord, glue)?;
            if !wrote.attributes.is_empty() {
                self.ed.kid_edits.push((self.change.ord, wrote.attributes));
            }
            self.opening.1.push_str(&wrote.unplaced);
        }
        Ok(())
    }

    /// The title and the description: the elements `svg:title` and `svg:desc`.
    fn alt(&mut self) -> Result<(), WriteError> {
        if let Some(alt) = &self.change.alt {
            if self.ed.is_empty_element(self.shape) {
                self.opening.0 = self.ed.first_alt(self.shape, alt)?;
            } else {
                self.ed.alt_text(&self.made, alt)?;
            }
        }
        Ok(())
    }

    /// **The route is written from the cells when the connector was routed anew; otherwise the file's own path is kept, and a change of the page's height shifts it**.
    /// The height edit keeps `PinY`, so every end of the page moves down it by what the page grew, and the path, which is a fixed distance
    /// from the page's top, goes with them. A route the writer cannot write (a hop) is kept as the file has it and said, shifted too: the path and the ends
    /// then differ by the hop, as they did before the page changed, and not by the page. **It is said in the save that keeps the path for it, and not again** at the saves after
    /// it that only change the page's height (`classify` gives such a connector no route, so it reaches the shift below with none). A path the writer
    /// cannot place is another matter: it is not shifted, so the save that cannot shift it says so each time.
    fn route(&mut self) -> Result<(), WriteError> {
        let mut said = false;
        // (A segment the file holds as a polyline has no route: it is not a connector, whatever cells the model holds.)
        let route = self.change.route.as_ref().filter(|_| !self.poly1d);
        let written = match route {
            Some(Route::Path(segs)) => match route::text(segs, self.diff.height) {
                Some((path, view_box)) => {
                    self.ed.set_route(self.shape, &path, &view_box, self.who)?;
                    true
                }
                None => {
                    said = true;
                    self.note_unwritten_route()?;
                    false
                }
            },
            Some(Route::Unreadable) => {
                said = true;
                self.note_unwritten_route()?;
                false
            }
            None => false,
        };
        let grew = self.diff.grew_by();
        if self.change.connector
            && !self.poly1d
            && !written
            && grew != 0.0
            && !self.ed.shift_route(self.shape, grew * route::HUNDREDTHS_PER_INCH)?
            && !said
        {
            // The file's path cannot be placed: it stays as it is, and the save says the route was not written.
            self.ed.notes.push(SaveNote::RouteNotWritten { page: self.diff.page_at, shape: self.change.id });
        }
        Ok(())
    }

    /// Says that the connector's route is not written, and whether the file holds a path of its own for it.
    fn note_unwritten_route(&mut self) -> Result<(), WriteError> {
        let (page, shape) = (self.diff.page_at, self.change.id);
        let held = self.ed.holds_path(self.shape)?;
        self.ed.notes.push(if held { SaveNote::RouteNotWritten { page, shape } } else { SaveNote::RouteNotWrittenNoPath { page, shape } });
        Ok(())
    }

    /// **Last**: nothing put at the element's end may come after its geometry. An element written empty is opened here, once, for everything the phases have for it: a rewritten one with its
    /// geometry, any other with its title, description and glue points.
    fn geometry(&mut self) -> Result<(), WriteError> {
        if let Some((rewritten, _)) = &self.rewritten {
            let wrote = self.ed.put_geometry(self.shape, self.change, rewritten, (&self.opening.0, &self.opening.1))?;
            if !wrote.is_empty() {
                self.ed.kid_edits.push((self.change.ord, wrote));
            }
        } else if self.ed.is_empty_element(self.shape) {
            self.ed.open_with(self.shape, &[self.opening.0.as_str(), &self.opening.1].concat());
        }
        Ok(())
    }
}

/// The tier-2 edit in force after the phases that carried one.
fn current<'x>(
    base: Option<&'x Tier2Edit>,
    segment: &'x Option<Tier2Edit>,
    flipped: &'x Option<Tier2Edit>,
    outlined: &'x Option<Tier2Edit>,
    stamped: &'x Option<Tier2Edit>,
    carried_onto: &'x Option<Tier2Edit>,
) -> Option<&'x Tier2Edit> {
    carried_onto.as_ref().or(stamped.as_ref()).or(outlined.as_ref()).or(flipped.as_ref()).or(segment.as_ref()).or(base)
}

/// Applies one shape's changes, phase by phase.
pub(super) fn apply(ed: &mut Editor<'_, '_>, scan: &ScanPage, diff: &PageDiff, change: &ShapeDiff, shape: &ScanShape) -> Result<(), WriteError> {
    let poly1d = segment(change, shape)?;
    let form = flips(ed, shape, change)?;
    let mut edit = ShapeEdit {
        ed,
        scan,
        diff,
        change,
        shape,
        poly1d,
        who: (diff.page_at, change.id),
        form,
        rewritten: None,
        made: *shape,
        grow: false,
        written_outline: None,
        path_written: None,
        whole_written: None,
        path_subpaths: None,
        extruded: None,
        mirror: None,
        base: None,
        segment: None,
        flipped: None,
        outlined: None,
        stamped: None,
        carried_onto: None,
        opens: false,
        opening: (String::new(), String::new()),
    };
    edit.place()?;
    edit.layer()?;
    edit.name()?;
    edit.outline()?;
    edit.auto_grow()?;
    edit.style_and_data()?;
    edit.segment_style()?;
    edit.stamps()?;
    edit.carried_ends();
    edit.style_extras()?;
    edit.text()?;
    edit.glue()?;
    edit.alt()?;
    edit.route()?;
    edit.geometry()?;
    Ok(())
}

/// **A segment the file holds as a polyline or a path** (a one-dimensional shape of a geometry of its own is written as the outline it draws, and its frame rides in DiaCraft's
/// data over the box of the outline) is a segment of the model and a 2-D element of the file.
fn segment(change: &ShapeDiff, shape: &ScanShape) -> Result<bool, WriteError> {
    let poly1d = change.one_d && matches!(shape.kind, Kind::Polyline | Kind::Path);
    let kind_agrees = if poly1d {
        !change.group
    } else {
        shape.kind.one_d() == change.one_d && (shape.kind == Kind::Connector) == change.connector && (shape.kind == Kind::Group) == change.group
    };
    if !kind_agrees {
        return Err(WriteError::Mismatch("the part holds another kind of element than the model's shape"));
    }
    Ok(poly1d)
}

/// Carries the places of a segment's pin and ends as the page has them, in a group too: its element does not move when a group takes it or leaves it, and a read measures them
/// from the group's corner with what the markup says of the other members. What a read gives is the model's cells, which the check of the file made compares.
fn on_page(data: &mut Tier2Delta, outer: &Affine) {
    // (A turned or flipped group has no such measure: the cells stay, and the check of the file made refuses what does not read back.)
    if *outer == Affine::IDENTITY || [outer.a, outer.b, outer.c, outer.d] != [1.0, 0.0, 0.0, 1.0] {
        return;
    }
    for (names, by) in [(["PinX", "BeginX", "EndX"], outer.e), (["PinY", "BeginY", "EndY"], outer.f)] {
        for name in names {
            let Some(cell) = data.cells.get_mut(name) else { continue };
            let Some(value) = cell.value.as_ref().and_then(diacraft_doc::Value::number) else { continue };
            data.read_as.insert(diacraft_doc::CellName::new(name), cell.clone());
            cell.value = Some(crate::read::values::cells::number(value + by));
        }
    }
}

/// How the element says the shape's flips (the bullet on flips), and the element it is after this save.
fn flips(ed: &mut Editor<'_, '_>, shape: &ScanShape, change: &ShapeDiff) -> Result<Form, WriteError> {
    ed.flip_form(shape, change)
}
