//! What the writer does to one shape element for each change of the family *Transform*: the attributes of its frame, written from the cells.
//!
//! **A translation** moves the last translation of a `draw:transform` and keeps every other term, moves `svg:cx` and `svg:cy` of a circle or an
//! ellipse given by its centre, and else `svg:x` and `svg:y`; an attribute the move does not change keeps its bytes. **A reshape** writes
//! the frame whole in the canonical form (a circle or an ellipse given by its centre in that form again, and a turn of one refused), dropping a
//! transform that held a shear, a scale or a matrix, and the save says so. **The ends of a segment** (`draw:line`, `draw:connector`, `draw:measure`)
//! are `svg:x1` to `svg:y2` from the ends on the page, with `draw:transform` taken out. Every length keeps the unit its attribute was written
//! in, and one the element lacks takes the page's. Every write is counted ([`WriteWork::attributes_written`]) and charged before it is made.

use super::geometry::plain_form::circle_form;
use super::own::Pose;
use super::transform::{flips_the_frame, has_more_than_a_turn, has_more_than_a_turn_and_mirrors, parse_terms, placing, translated};
use crate::limits::Limits;
use crate::read::values::names::Ns;
use crate::read::values::units::{LenUnit, length};
use crate::write::changes::compare::{Flip, FrameChange};
use crate::write::markup::lengths::{length_text, same};
use crate::write::markup::scan::{Kind, ScanShape, Scopes};
use crate::write::splice::attrs::TagEdit;
use crate::write::splice::shapes::route;
use crate::write::splice::shapes::scene_turn::{Now, SceneIn, Was, turned_scene};
use crate::write::{SaveNote, WriteError, WriteWork};
use crate::write::{markup, model, paragraphs, splice, splice::Splicer, styling};
use diacraft_doc::Sheet;

/// The words of the refusal of an outline that is not of the kind of element the file holds a segment as.
pub(crate) const WORDS_POLY_KIND: &str = "a one-dimensional shape the file holds as a polyline or a path whose outline now needs the other (a curve where the file has a polyline, none where it has a path): a save does not change the element";

/// The words of the refusal of a line the model glued to a shape: ODF's `draw:line` has no attribute to name a shape in.
pub(crate) const WORDS_GLUED_LINE: &str =
    "a line glued to a shape (only a connector of an .odg can be: a draw:line has no attribute to say what it is glued to)";

/// What a frame written whole does with a term of the element's `draw:transform` that flips it (the reader's `FlipY`; the bullet on flips).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TransformFlip {
    /// A shape the save says nothing of the flips of: refused.
    Refused,
    /// The shape's flips are said elsewhere (the mirrors of its geometry, a picture's `style:mirror`): the term goes.
    SaidElsewhere,
    /// The element says no flips of its own: the list is written flipped as the page shows the shape now (`flips`, x and y), `turn` being the turn of its frame without them.
    Held { flips: (bool, bool), turn: f64 },
    /// The shape's flips are DiaCraft's data (item 6): the term is the file's own and stays, beside the turn of the frame without the data's flips.
    Stays,
}

/// What the edits of one part are made with: the part's bytes and splicer, its namespaces, the work and the limits, and the page being edited.
pub(crate) struct Editor<'a, 'w> {
    pub bytes: &'a [u8],
    pub splicer: Splicer<'a>,
    pub scopes: Scopes,
    pub work: &'w mut WriteWork,
    pub limits: &'w Limits,
    pub notes: &'w mut Vec<SaveNote>,
    /// The page: its height in inches (the y flip of R2) and the unit of its `fo:page-width`, for a length with no attribute to take one from.
    pub height: f64,
    pub unit: LenUnit,
    /// The automatic styles of the part, when the save edits styles or takes shapes out (their styles may be left with no one to name them).
    pub book: Option<styling::styles::StyleBook>,
    /// What the scan found inside the shapes it was asked to look inside: their paragraphs and enhanced geometry.
    pub kids: Vec<markup::scan::Kid>,
    /// The attributes written on the geometry element of a custom shape, by the element's ordinal before the save: what the check of the bytes made reads
    /// back (`outline.rs`).
    pub kid_edits: Vec<(u32, Vec<(Ns, &'static str)>)>,
    /// The name this save gave the start tag of each element it renames, by where that tag stands: the name of the end tag of one written empty ([`Editor::end_name`]).
    pub renamed: std::collections::BTreeMap<usize, String>,
    /// The paragraph style written for each paragraph a retext put in, by the paragraph's number in the model's text, and the shape's element ordinal before the
    /// save: what the check of the bytes made looks for (`text.rs`).
    pub inserted: Vec<(u32, crate::write::StyleNames)>,
    /// What a retext expects of the zero-width elements put in the paragraphs of a shape, by the shape's element ordinal before the save (`zero.rs`).
    pub zero: Vec<(u32, Vec<paragraphs::zero::Expect>)>,
    /// What DiaCraft's extension was written to carry of each shape an edit gave a tier 2, by the shape's element ordinal before the save: the check of
    /// the bytes made reads the file back and compares each, as it does the new shapes' (`check_tier2`).
    pub tier2_edited: Vec<(u32, std::sync::Arc<crate::ext::payload::Tier2>)>,
    /// The largest number in an id of the form `id` and digits that the part holds: a new id is one more.
    pub max_id: u64,
    /// The part declares ODF 1.0 or 1.1 (or none): what 1.2 added is not written in it (`scan::is_legacy`).
    pub legacy: bool,
    /// The markers (a number and a band class) of the line ends whose styles this save wrote: their `draw:marker` elements are the save's to add to
    /// `office:styles` of `styles.xml` (`markers.rs`).
    pub markers: std::collections::BTreeSet<splice::styles::markers::Def>,
    /// The faces the part declares and the text styles this save has made or found (`text.rs`).
    pub texts: paragraphs::text::TextStyles,
    /// `office:font-face-decls` of the part, when it has one and the scan was asked for the styles: where a declaration the save adds goes.
    pub fonts: Option<markup::scan::FaceDecls>,
    /// A flat drawing with no `office:font-face-decls`: where the save makes the element, before the first of the children R30 puts after it. `None` for a package.
    pub fonts_at: Option<usize>,
    /// The part being written: which of the model's kept styles its names find (`model/kept_styles.rs`).
    pub part: markup::scan::PartKind,
    /// The part is a flat drawing's: a new picture is written inline.
    pub flat: bool,
    /// The prefix of the office namespace the root's children are written under, in a flat drawing: where a new picture's `office:binary-data` is written.
    pub office: Option<String>,
    /// The new pictures of the save's package, shared by the parts written (`picture.rs`): a new picture names an entry of it. `None` in a flat drawing, whose
    /// pictures are inline.
    pub pictures: Option<&'w mut super::picture::PictureBook>,
    /// The `style:name` of each style sheet by its ID, for the parent of an automatic style a shape's links change (`newstyles.rs`).
    pub style_names: &'w std::collections::HashMap<u32, String>,
    /// The IDs of the style sheets the file holds as paragraph styles, which a new shape's paragraph style can name as its parent (`parents.rs`).
    pub paragraph_sheets: &'w std::collections::HashSet<u32>,
    /// What this save adds to `office:styles` of `styles.xml`, in the order it is added (the markers, then the new style sheets), put in by [`Editor::flush_common_styles`] **in one
    /// edit**: an `office:styles` that is an empty element (`<office:styles/>`) is rewritten whole to hold them, and two edits of the same bytes are
    /// refused, which would refuse a save that adds a marker and a style sheet at once (a connector with an end drawn after a theme).
    pub common_text: String,
    /// The markup of the file a new shape of the model path keeps, for the element being written: the attributes for its start tag, the children for its end and a custom shape's own
    /// geometry ([`Editor::kept_markup`]). Set before each new shape is written and taken by the function that writes its element.
    pub kept: super::shapes::KeptMarkup,
    /// The document being saved: its colour table and its font table, which the rows of a shape's text are read through.
    pub doc: &'w diacraft_doc::Document,
    /// The document's resolver, for the alt text a new shape takes from its master: its maps are built once for the save.
    pub resolver: diacraft_doc::Resolver<'w>,
    /// The layer names the file's own layer set declares, made once when a shape is first put on another layer ([`Editor::read_layer`]).
    pub declared_layers: Option<std::collections::HashSet<String>>,
    /// The names of the common styles of the package (the other part's and this one's own): a paragraph or run of the model path that names one names it by reference, and no automatic style is made under it.
    pub commons: std::collections::HashSet<String>,
    /// The text of the shape being written, made by the model writer before its element and taken by the function that writes it ([`Editor::rich_text`]).
    pub rich: Option<model::text_model::Rich>,
    /// The entries the model holds (`Document::parts`) by name, as an `href` of the markup a shape kept finds them (`package::href_entry`); made at the first kept `draw:image` that asks
    /// ([`Editor::is_the_frames_picture`]) and taken from the save's memory room for good.
    pub part_names: Option<std::collections::HashMap<String, usize>>,
    /// The names of the entries the model's pictures were read from (`Media::part`), shared with the model; made at the first kept `draw:image` link that the package has no entry of, to tell a link
    /// to the picture another frame shows (an entry the save has yet to write) from a link that names no entry ([`Editor::link_out_of_the_package`]).
    pub picture_names: Option<std::collections::HashSet<std::sync::Arc<str>>>,
    /// The `ID`s of the new shapes an end of a connector of the file may be glued to as to a connector, each with whether that is to the whole of it (`Editor::connector_targets`), found for a page whose connectors of the file are glued to
    /// one; empty for any other.
    pub onto_targets: std::collections::HashSet<(u32, bool)>,
}

/// A length attribute of a tag: where it is, what it reads as and the unit it was written in.
struct Held {
    at: usize,
    inches: f64,
    unit: LenUnit,
}

impl<'a> Editor<'a, '_> {
    fn tag(&mut self, shape: &ScanShape) -> Result<TagEdit<'a>, WriteError> {
        let bytes = self.bytes;
        TagEdit::new(bytes, shape.open, shape.scope, self.work)
    }

    /// Charges one attribute written.
    fn charge(&mut self) -> Result<(), WriteError> {
        self.work.charge_attribute(self.limits)
    }

    /// The length attribute `local` of `ns` on the tag, when it is there and reads as a length.
    fn held(&mut self, tag: &TagEdit<'_>, ns: Ns, local: &str) -> Option<Held> {
        let at = tag.find(&mut self.scopes, ns, local, self.work)?;
        let l = length(&tag.text(at))?;
        Some(Held { at, inches: l.inches, unit: l.unit })
    }

    /// Writes the length attribute `local` as `inches`: in its place and its unit when it is there (and not when it already reads as that, unless
    /// `force`), added in `fallback` when it is not. **An attribute that is there and reads as no length** (`svg:y="8(cmm"`, which the reader reads
    /// as absent) is replaced in its place, in `fallback`: adding another would make the tag name it twice, which is not XML and no read takes.
    fn put(&mut self, tag: &mut TagEdit<'_>, local: &str, inches: f64, fallback: LenUnit, force: bool) -> Result<(), WriteError> {
        let words = WriteError::Unsupported("a length too large to write");
        match self.held(tag, Ns::Svg, local) {
            Some(held) if !force && same(held.inches, inches) => Ok(()),
            Some(held) => {
                self.charge()?;
                tag.set(&mut self.splicer, held.at, &length_text(inches, held.unit).ok_or(words)?)
            }
            None => {
                self.charge()?;
                let text = length_text(inches, fallback).ok_or(words)?;
                match tag.find(&mut self.scopes, Ns::Svg, local, self.work) {
                    Some(at) => tag.set(&mut self.splicer, at, &text),
                    None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Svg, local, &text),
                }
            }
        }
    }

    /// Moves the length attribute `local` by `delta` inches: added, from 0, when it is not there.
    fn shift(&mut self, tag: &mut TagEdit<'_>, local: &str, delta: f64) -> Result<(), WriteError> {
        let now = self.held(tag, Ns::Svg, local).map_or(0.0, |h| h.inches);
        let fallback = self.unit;
        self.put(tag, local, now + delta, fallback, false)
    }

    /// The unit the frame of the tag is written in: that of the first of `svg:x`, `svg:y`, `svg:width` and `svg:height` it has, else the page's.
    fn frame_unit(&mut self, tag: &TagEdit<'_>) -> LenUnit {
        for local in ["x", "y", "width", "height"] {
            if let Some(held) = self.held(tag, Ns::Svg, local) {
                return held.unit;
            }
        }
        self.unit
    }

    /// Whether the element is a circle or an ellipse given by its centre: `svg:cx`, `svg:cy` and `svg:r`, or `svg:rx` and `svg:ry`.
    fn by_centre(&mut self, tag: &TagEdit<'_>, kind: Kind) -> bool {
        let has = |e: &mut Editor<'_, '_>, local: &str| e.held(tag, Ns::Svg, local).is_some();
        match kind {
            Kind::Circle => has(self, "cx") && has(self, "cy") && has(self, "r"),
            Kind::Ellipse => has(self, "cx") && has(self, "cy") && has(self, "rx") && has(self, "ry"),
            _ => false,
        }
    }

    /// Writes a translation of the frame by (`dx`, `dy`) inches, y down the page.
    pub(crate) fn translate(&mut self, shape: &ScanShape, dx: f64, dy: f64) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "transform", self.work) {
            let text = tag.text(at);
            if parse_terms(&text).is_some() {
                let new = translated(&text, dx, dy, self.unit).ok_or(WriteError::Unsupported("a length too large to write"))?;
                if new != text {
                    self.charge()?;
                    tag.set(&mut self.splicer, at, &new)?;
                }
                return Ok(());
            }
        }
        let locals: &[&str] = if self.by_centre(&tag, shape.kind) { &["cx", "cy"] } else { &["x", "y"] };
        for (local, delta) in locals.iter().zip([dx, dy]) {
            self.shift(&mut tag, local, delta)?;
        }
        Ok(())
    }

    /// Writes the frame whole, `pose` being the pose now and `angle` its turn; `flips` says what becomes of a term of its `draw:transform` that flips it.
    pub(crate) fn reshape(&mut self, shape: &ScanShape, pose: &Pose, angle: f64, who: (usize, u32), flips: TransformFlip) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        let (w, h) = pose.size;
        let centre = (pose.centre.0, self.height - pose.centre.1);
        let transform = tag.find(&mut self.scopes, Ns::Draw, "transform", self.work);
        let refused = WriteError::Unsupported("a flip, a scale or a shear of a shape's frame (the flip is in the shape's transform)");
        let (mut angle, mut flipped) = (angle, false);
        if let Some(at) = transform {
            let text = tag.text(at);
            if let Some(terms) = parse_terms(&text) {
                // A flip the transform holds is the reader's `FlipY`, and a frame written without it would lose it (the flips the file holds as mirrors of the
                // geometry stay, and the turn written is the turn of the frame without them: `compare::frame_change`).
                if flips_the_frame(&text, &terms) {
                    match flips {
                        TransformFlip::Refused => return Err(refused),
                        TransformFlip::SaidElsewhere => {}
                        // The flips of the shape now, said as a flip across the frame's own x axis and half a turn.
                        TransformFlip::Held { flips: (x, y), turn } => {
                            (angle, flipped) = (if x { turn + std::f64::consts::PI } else { turn }, x != y)
                        }
                        TransformFlip::Stays => flipped = true,
                    }
                }
                let dropped = match flips {
                    TransformFlip::Held { .. } | TransformFlip::Stays => has_more_than_a_turn_and_mirrors(&text, &terms),
                    TransformFlip::Refused | TransformFlip::SaidElsewhere => has_more_than_a_turn(&terms),
                };
                if dropped {
                    self.notes.push(SaveNote::ShearDropped { page: who.0, shape: who.1 });
                }
            }
        }
        if self.by_centre(&tag, shape.kind) {
            if flipped {
                return Err(refused);
            }
            return self.reshape_by_centre(&mut tag, shape.kind, pose, angle);
        }
        let unit = self.frame_unit(&tag);
        let unturned = angle == 0.0 && !flipped;
        self.put(&mut tag, "width", w, unit, false)?;
        self.put(&mut tag, "height", h, unit, false)?;
        if unturned {
            self.put(&mut tag, "x", centre.0 - w / 2.0, unit, false)?;
            self.put(&mut tag, "y", centre.1 - h / 2.0, unit, false)?;
            if let Some(at) = transform {
                self.charge()?;
                tag.remove(&mut self.splicer, at)?;
            }
            return Ok(());
        }
        let text = placing(angle, centre, (w, h), flipped, unit).ok_or(WriteError::Unsupported("a length too large to write"))?;
        self.charge()?;
        match transform {
            Some(at) => tag.set(&mut self.splicer, at, &text)?,
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "transform", &text)?,
        }
        for local in ["x", "y"] {
            if let Some(held) = self.held(&tag, Ns::Svg, local) {
                self.charge()?;
                tag.remove(&mut self.splicer, held.at)?;
            }
        }
        Ok(())
    }

    /// **A caption's own point, mirrored across its frame** along each axis of `toggled` (x, y) whose flip changed (the bullet on flips, item 6): `draw:caption-point-x` and
    /// `draw:caption-point-y` are from the frame's corner, 0 where there is none, and `size` is the frame's.
    pub(crate) fn mirror_caption(&mut self, shape: &ScanShape, toggled: (bool, bool), size: (f64, f64)) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        let fallback = self.frame_unit(&tag);
        for (on, local, extent) in [(toggled.0, "caption-point-x", size.0), (toggled.1, "caption-point-y", size.1)] {
            if !on {
                continue;
            }
            let words = WriteError::Unsupported("a length too large to write");
            let held = self.held(&tag, Ns::Draw, local);
            self.charge()?;
            let text = length_text(extent - held.as_ref().map_or(0.0, |h| h.inches), held.as_ref().map_or(fallback, |h| h.unit)).ok_or(words)?;
            match tag.find(&mut self.scopes, Ns::Draw, local, self.work) {
                Some(at) => tag.set(&mut self.splicer, at, &text)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, local, &text)?,
            }
        }
        Ok(())
    }

    /// **A 3-D scene written for the flips and the turn it has now** (the bullet on objects written again, items 5 and 6): `dr3d:transform` without the terms DiaCraft
    /// added for the turn the file had, with the mirrors of the flips that changed and the terms of the fit for the turn it has now, and the box ([`crate::write::splice::shapes::scene_turn::turned_scene`]). ODF gives
    /// `dr3d:scene` no `draw:transform`; any the element has goes with the frame written whole. `now` is the frame the scene has on the page (its flips undone).
    pub(crate) fn turn_scene(&mut self, shape: &ScanShape, flip: &Flip, now: &Pose, who: (usize, u32)) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        let [projection, vrp, vpn, vup, held] = ["projection", "vrp", "vpn", "vup", "transform"]
            .map(|local| tag.find(&mut self.scopes, Ns::Dr3d, local, self.work).map(|at| (at, tag.text(at))));
        let said = |slot: &Option<(usize, String)>| slot.as_ref().map(|(_, text)| text.clone());
        let attr = |name: &str| match name {
            "dr3d:projection" => said(&projection),
            "dr3d:vrp" => said(&vrp),
            "dr3d:vpn" => said(&vpn),
            "dr3d:vup" => said(&vup),
            _ => None,
        };
        let styles = self.kept_styles();
        let words = WriteError::Unsupported("a flip or a turn of a 3-D scene whose camera gives no axis to mirror it or turn it across");
        let scene = SceneIn::of(&attr, &flip.scene_children, styles).ok_or(words.clone())?;
        let was = held.as_ref().map_or("", |(_, text)| text.as_str());
        self.work.charge_copy(was.len(), self.limits)?;
        let (before, after) = (Was { turn: flip.was_turn, size: flip.was_size }, Now { centre: now.centre, size: now.size, turn: flip.turn });
        let turned = turned_scene(was, &scene, flip.toggled(), &before, &after).ok_or(words)?;
        self.work.charge_steps(turned.work)?;
        if turned.list != was {
            self.charge()?;
            match held {
                Some((at, _)) if turned.list.is_empty() => tag.remove(&mut self.splicer, at)?,
                Some((at, _)) => tag.set(&mut self.splicer, at, &turned.list)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Dr3d, "transform", &turned.list)?,
            }
        }
        if turned.unfit.is_some() {
            self.notes.push(SaveNote::SceneTurnApproximate { page: who.0, shape: who.1 });
        }
        // The box is written when the frame is: a turn (now or before) or a change of the frame. A flip alone leaves the file's own box as it is.
        if flip.turned() || !matches!(flip.bare, FrameChange::None) {
            let boxed = Pose { centre: turned.centre, lin: [1.0, 0.0, 0.0, 1.0], size: turned.size };
            self.reshape(shape, &boxed, 0.0, who, TransformFlip::SaidElsewhere)?;
        }
        Ok(())
    }

    /// **A circle that no longer draws a circle is an ellipse**: the two sides of a `draw:circle` are read as the smaller one, so an element whose outline
    /// has left that square is renamed. One whose sides differed already, and whose outline is round still, stays a circle.
    pub(crate) fn stretch_circle(&mut self, shape: &ScanShape, sheet: &Sheet, pose: &Pose) {
        let (w, h) = pose.size;
        if shape.kind == Kind::Circle && !same(w, h) && !circle_form(sheet) {
            self.rename(shape, "ellipse");
        }
    }

    /// A circle or an ellipse given by its centre, resized or moved: written in that form again (a turn has no such form).
    fn reshape_by_centre(&mut self, tag: &mut TagEdit<'_>, kind: Kind, pose: &Pose, angle: f64) -> Result<(), WriteError> {
        if angle != 0.0 {
            return Err(WriteError::Unsupported("a turn of a circle or an ellipse given by its centre"));
        }
        let (w, h) = pose.size;
        let unit = self.held(tag, Ns::Svg, "cx").map_or(self.unit, |h| h.unit);
        let (cx, cy) = (pose.centre.0, self.height - pose.centre.1);
        self.put(tag, "cx", cx, unit, false)?;
        self.put(tag, "cy", cy, unit, false)?;
        if kind == Kind::Circle {
            if !same(w, h) {
                return Err(WriteError::Unsupported("a circle given by its centre resized to another height than width"));
            }
            self.put(tag, "r", w / 2.0, unit, false)
        } else {
            self.put(tag, "rx", w / 2.0, unit, false)?;
            self.put(tag, "ry", h / 2.0, unit, false)
        }
    }

    /// Writes the ends of a segment, on the page (inches, y up), as `svg:x1` to `svg:y2`, and takes `draw:transform` out.
    pub(crate) fn set_ends(&mut self, shape: &ScanShape, ends: [(f64, f64); 2]) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        let transform = tag.find(&mut self.scopes, Ns::Draw, "transform", self.work).filter(|at| parse_terms(&tag.text(*at)).is_some());
        let unit = ["x1", "y1", "x2", "y2"].iter().find_map(|l| self.held(&tag, Ns::Svg, l)).map_or(self.unit, |h| h.unit);
        let force = transform.is_some();
        let values = [("x1", ends[0].0), ("y1", self.height - ends[0].1), ("x2", ends[1].0), ("y2", self.height - ends[1].1)];
        for (local, inches) in values {
            self.put(&mut tag, local, inches, unit, force)?;
        }
        if let Some(at) = transform {
            self.charge()?;
            tag.remove(&mut self.splicer, at)?;
        }
        Ok(())
    }

    /// Writes the outline of a segment the file holds as a polyline or a path from `placed`: the box on the page as `svg:x`, `svg:y`, `svg:width` and `svg:height` (each in
    /// the unit its attribute has, the page's where it has none), the view box, and the data (`draw:points` of a polyline, `svg:d` of a path). The element is not changed: a polyline whose outline
    /// has a curve now, or a path whose outline has none, is refused in words.
    pub(crate) fn set_poly(&mut self, shape: &ScanShape, placed: &splice::shapes::poly::Placed) -> Result<(), WriteError> {
        if (shape.kind == Kind::Path) != placed.path {
            return Err(WriteError::Unsupported(WORDS_POLY_KIND));
        }
        let mut tag = self.tag(shape)?;
        let unit = ["x", "y", "width", "height"].iter().find_map(|l| self.held(&tag, Ns::Svg, l)).map_or(self.unit, |h| h.unit);
        for (local, hundredths) in [("x", placed.left), ("y", placed.top), ("width", placed.width), ("height", placed.height)] {
            self.put(&mut tag, local, splice::shapes::poly::inches(hundredths), unit, false)?;
        }
        let (data_ns, data_local) = if placed.path { (Ns::Svg, "d") } else { (Ns::Draw, "points") };
        for (ns, local, text) in [(Ns::Svg, "viewBox", placed.view_box.as_str()), (data_ns, data_local, placed.data.as_str())] {
            self.charge()?;
            self.work.charge_copy(text.len(), self.limits)?;
            match tag.find(&mut self.scopes, ns, local, self.work) {
                Some(at) => tag.set(&mut self.splicer, at, text)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, ns, local, text)?,
            }
        }
        Ok(())
    }

    /// Writes `draw:z-index` as `value`: in its place when the element has one, added when it has not.
    pub(crate) fn set_z(&mut self, shape: &ScanShape, value: i64) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        self.charge()?;
        match tag.find(&mut self.scopes, Ns::Draw, "z-index", self.work) {
            Some(at) => tag.set(&mut self.splicer, at, &value.to_string()),
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "z-index", &value.to_string()),
        }
    }

    /// Writes `draw:layer` as `name`, a layer the save declares: in its place when the element has one, added when it has not.
    pub(crate) fn set_layer(&mut self, shape: &ScanShape, name: &str) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        self.charge()?;
        match tag.find(&mut self.scopes, Ns::Draw, "layer", self.work) {
            Some(at) => tag.set(&mut self.splicer, at, name),
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "layer", name),
        }
    }

    /// Writes `draw:name` as `name`, the name a person gave the shape: in its place when the element has one, added when it has not.
    pub(crate) fn set_name(&mut self, shape: &ScanShape, name: &str) -> Result<(), WriteError> {
        if crate::write::splice::has_bad_char(name) {
            return Err(WriteError::Unsupported(crate::write::splice::WORDS_XML_CHAR));
        }
        let mut tag = self.tag(shape)?;
        self.charge()?;
        match tag.find(&mut self.scopes, Ns::Draw, "name", self.work) {
            Some(at) => tag.set(&mut self.splicer, at, name),
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "name", name),
        }
    }

    /// Writes a connector's path and its view box: `svg:d` and `svg:viewBox`, in place, added where the element has none.
    ///
    /// **In a part of ODF 1.0 or 1.1** a connector has neither: the route is its ends, which the frame's write has made, and the schemas
    /// of those versions have no `svg:d` or `svg:viewBox` on a `draw:connector`. Neither is added; one the file has (a file that is not valid for its
    /// version) is taken out, since it describes the route the ends no longer say.
    ///
    /// **`draw:line-skew` goes with the route** (Connectors: "remove when DiaCraft routes the connector anew", kept until then): it describes the route the
    /// file had, and a consumer that computes its own from the type and the skew would draw this one differently. It is taken out
    /// whichever version the part is, since a route has been written (or, in ODF 1.0 and 1.1, the ends say it).
    ///
    /// **In a part of ODF 1.0 or 1.1 the save says so** ([`SaveNote::RouteDroppedForVersion`], naming the connector at `who`, its page and `ID`): the route the model has is
    /// not in the file, which draws the connector as its reader routes it from the ends.
    pub(crate) fn set_route(&mut self, shape: &ScanShape, path: &str, view_box: &str, who: (usize, u32)) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "line-skew", self.work) {
            self.charge()?;
            tag.remove(&mut self.splicer, at)?;
        }
        if self.legacy {
            for local in ["d", "viewBox"] {
                if let Some(at) = tag.find(&mut self.scopes, Ns::Svg, local, self.work) {
                    self.charge()?;
                    tag.remove(&mut self.splicer, at)?;
                }
            }
            self.notes.push(SaveNote::RouteDroppedForVersion { page: who.0, shape: who.1 });
            return Ok(());
        }
        for (local, text) in [("d", path), ("viewBox", view_box)] {
            self.charge()?;
            match tag.find(&mut self.scopes, Ns::Svg, local, self.work) {
                Some(at) => tag.set(&mut self.splicer, at, text)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Svg, local, text)?,
            }
        }
        Ok(())
    }

    /// Whether the connector's element holds a path (`svg:d`).
    pub(crate) fn holds_path(&mut self, shape: &ScanShape) -> Result<bool, WriteError> {
        let tag = self.tag(shape)?;
        Ok(tag.find(&mut self.scopes, Ns::Svg, "d", self.work).is_some())
    }

    /// Moves the path of a connector the save keeps `by` hundredths of a millimetre down the page: the connector no edit touched, through a change of the page's height.
    /// The page's height edit keeps `PinY`, so every end moves down the page by what the page grew, and the file's
    /// path, which is a fixed distance from the page's top, goes with them: **`svg:d` is shifted** ([`route::shifted`]: the first absolute `M` moves and the relative steps do not,
    /// in a path of absolute points every point moves), **`svg:viewBox` and `draw:line-skew` stay as they were**, and a connector with no `svg:d` has nothing to shift.
    ///
    /// Gives `false` when the file's path cannot be placed (it breaks SVG's syntax, does not begin with a move, or holds a number a path cannot): its bytes are left as
    /// they are and the caller says so. It is the same in a part of ODF 1.0 or 1.1, whose connector has no place for a path: one that holds a path is shifted as any other,
    /// and none is made.
    ///
    /// **The memory is charged before the text is made**: what the pass may hold, the path and up to twenty times as much text
    /// ([`route::shift_peak`]), is taken from the memory a save may hold first and given back once the text is known, and the text that stays until the part is written is
    /// charged as the splicer keeps it, escaped ([`TagEdit::written_len`]).
    pub(crate) fn shift_route(&mut self, shape: &ScanShape, by: f64) -> Result<bool, WriteError> {
        const WHAT: &str = "memory for the paths a save shifted";
        let tag = self.tag(shape)?;
        let Some(at) = tag.find(&mut self.scopes, Ns::Svg, "d", self.work) else { return Ok(true) };
        let path = tag.text(at);
        // **What the pass may hold is charged before it is made**: the text it makes is up to twenty times the path, and is reserved by the pass; the bound is given back once
        // the text is known, and what is kept for good (below) is charged in its place.
        let peak = route::shift_peak(path.len());
        self.work.hold(peak, WHAT)?;
        let moved = route::shifted(&path, by);
        match moved {
            Some(moved) if moved != path => {
                // The splicer keeps the value as it is written, **escaped** (a line feed is five bytes): that is what stays until the part is written, and is charged, with
                // the bound still held for the escaped text is made beside the text made.
                self.work.hold(tag.written_len(at, &moved), WHAT)?;
                self.work.release(peak);
                self.charge()?;
                tag.set(&mut self.splicer, at, &moved)?;
                Ok(true)
            }
            other => {
                self.work.release(peak);
                Ok(other.is_some())
            }
        }
    }

    /// Writes the glue of one end of a connector of the file (the rows for `draw:start-shape`, `draw:end-shape` and the glue points): the name of the shape the end is
    /// glued to, and the glue point it names, which a glue to the whole of a shape has none of. Each attribute is **replaced in its place** when the tag has it (and is left alone when it
    /// says already what is to be written), **added after the tag's last attribute** when it has not, and taken out when it is not to be written (an end glued to the whole of a shape
    /// loses the point it named). `name` is the name the reader finds the shape by (`xml:id`, else `draw:id`).
    ///
    /// **Only a `draw:connector` has these attributes** (ODF 1.4, 10.3.10): a line the model glued, which the writer cannot say with one, is refused in words and nothing is written.
    pub(crate) fn write_glue_end(&mut self, shape: &ScanShape, start: bool, name: &str, point: Option<u32>) -> Result<(), WriteError> {
        if shape.kind != Kind::Connector {
            return Err(WriteError::Unsupported(WORDS_GLUED_LINE));
        }
        let mut tag = self.tag(shape)?;
        let (shape_attr, point_attr) = if start { ("start-shape", "start-glue-point") } else { ("end-shape", "end-glue-point") };
        let point_text = point.map(|p| p.to_string());
        for (local, value) in [(shape_attr, Some(name)), (point_attr, point_text.as_deref())] {
            match (tag.find(&mut self.scopes, Ns::Draw, local, self.work), value) {
                (Some(at), Some(text)) => {
                    if tag.text(at) != text {
                        self.charge()?;
                        tag.set(&mut self.splicer, at, text)?;
                    }
                }
                (Some(at), None) => {
                    self.charge()?;
                    tag.remove(&mut self.splicer, at)?;
                }
                (None, Some(text)) => {
                    self.charge()?;
                    tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, local, text)?;
                }
                (None, None) => {}
            }
        }
        Ok(())
    }

    /// Writes the glue point of the end of a connector of the file again, the end glued where it was (the ids beside exactly one flip). An end with no glue point
    /// is glued to the whole shape and is left alone.
    pub(crate) fn number_glue_end(&mut self, shape: &ScanShape, start: bool, point: u32) -> Result<(), WriteError> {
        let tag = self.tag(shape)?;
        let local = if start { "start-glue-point" } else { "end-glue-point" };
        if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, local, self.work) {
            self.charge()?;
            tag.set(&mut self.splicer, at, &point.to_string())?;
        }
        Ok(())
    }

    /// Takes the glue of one end of a connector out (R9 delete): `draw:start-shape` or `draw:end-shape`, and its glue point.
    pub(crate) fn unglue(&mut self, shape: &ScanShape, start: bool) -> Result<(), WriteError> {
        let tag = self.tag(shape)?;
        let names = if start { ["start-shape", "start-glue-point"] } else { ["end-shape", "end-glue-point"] };
        for local in names {
            if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, local, self.work) {
                self.charge()?;
                tag.remove(&mut self.splicer, at)?;
            }
        }
        Ok(())
    }
}
