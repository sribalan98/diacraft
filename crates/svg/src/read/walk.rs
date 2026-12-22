//! The walk of a drawing: each element that shows something becomes items in viewport pixels. Anything visible that cannot become shapes is
//! put on the list of refusals; the walk goes on, so that the refusal names all of them, and then gives nothing.

mod context;

use std::collections::HashMap;

use diacraft_container::xml::El;
use kurbo::{Affine, Point, Rect, Shape as _, Vec2};

use super::Stretch;
use super::css;
use super::error::{Feature, Note, NoteKind, ReadError};
use super::geometry::{self, Frame, Segments};
use super::limits::{Limits, Work};
use super::paint::{Servers, Target};
use super::scene::{Alt, Axes, GroupItem, Item, Line, Paint, ShapeItem};
use super::style::{Cap, Join, Own, Props, Style};
use super::tidy;
use super::values::{Measure, affine, length, transform};
use super::viewport::{self, Viewport};
use super::xml::Scope;
pub(super) use context::Context;

/// The most levels of elements, `use` copies among them.
const MAX_LEVELS: usize = 96;
/// The most `use` copies inside one another.
const MAX_USES: usize = 32;
/// The most clip paths one `clip-path` leads to, each clip path naming the next.
const MAX_CLIPS: usize = 8;
/// The most characters of a title or a description.
const MAX_ALT_CHARS: usize = 4_096;
/// The farthest a point may be from the viewport's origin, in pixels.
const MAX_PX: f64 = 1.0e8;
/// How far from a curve its flattened arc may run, in pixels.
const ARC_TOLERANCE_PX: f64 = 0.02;

/// An element being drawn: its own style and the map from its own user units to viewport pixels.
pub(super) struct Placed<'t> {
    pub el: &'t El,
    pub context: Context,
    pub own: Own,
}

pub(super) struct Walker<'t> {
    pub(super) limits: Limits,
    pub(super) ids: HashMap<&'t str, &'t El>,
    pub(super) sheet: css::Sheet,
    pub(super) css_work: css::Budget,
    /// The bytes of elements read as they are drawn, again each time a `use` or a paint reads one.
    pub(super) walked: css::Budget,
    pub(super) segments: Segments,
    /// How the drawing is stretched (`read_stretched`); the map of every context holds it.
    pub(super) stretch: Stretch,
    pub(super) elements: u64,
    pub(super) text_chars: u64,
    /// Children looked at for titles and descriptions.
    alt_children: u64,
    shapes: u64,
    pub(super) notes: Vec<Note>,
    pub(super) unsupported: Vec<Feature>,
    /// The elements above the one being read, the outermost first; selectors match against them.
    pub(super) path: Vec<&'t El>,
    pub(super) scope: Scope<'t>,
    /// The namespaces declared around each element with an id, for a copy of it to read its names by.
    declared_around: HashMap<&'t str, Option<usize>>,
    /// The ids of the elements whose copies are being drawn.
    expanding: Vec<&'t str>,
    levels: usize,
}

impl<'t> Walker<'t> {
    pub(super) fn new(limits: Limits, root: &'t El) -> Result<Walker<'t>, ReadError> {
        let mut walker = Walker {
            ids: HashMap::new(),
            sheet: css::Sheet::default(),
            css_work: css::Budget::new(limits.max_css_work),
            walked: css::Budget::bytes(limits.max_walked_bytes),
            segments: Segments::new(limits.max_path_segments),
            stretch: Stretch::NONE,
            elements: 0,
            text_chars: 0,
            alt_children: 0,
            shapes: 0,
            notes: Vec::new(),
            unsupported: Vec::new(),
            path: Vec::new(),
            scope: Scope::default(),
            declared_around: HashMap::new(),
            expanding: Vec::new(),
            levels: 0,
            limits,
        };
        let mut css_bytes = 0usize;
        walker.collect(root, &mut css_bytes)?;
        if walker.sheet.unsupported_selector {
            walker.refuse(Feature::StyleSelector);
        }
        if walker.sheet.imports {
            walker.refuse(Feature::ExternalReference);
        }
        if walker.sheet.conditional {
            walker.note(NoteKind::ConditionalStyle);
        }
        Ok(walker)
    }

    /// The ids and the style sheets of the whole drawing.
    fn collect(&mut self, el: &'t El, css_bytes: &mut usize) -> Result<(), ReadError> {
        let around = self.scope.here();
        let mark = self.scope.declare(el);
        if let Some(id) = el.attr("id")
            && !self.ids.contains_key(id)
        {
            self.ids.insert(id, el);
            self.declared_around.insert(id, around);
        }
        if self.scope.svg_name(el) == Some("style")
            && let Some(text) = css::sheet_text(el)
        {
            *css_bytes = css_bytes.saturating_add(text.len());
            if *css_bytes > self.limits.max_style_bytes {
                return Err(ReadError::TooLarge { what: "bytes of style sheets", limit: self.limits.max_style_bytes as u64 });
            }
            self.sheet.add(&text)?;
        }
        for child in el.elements() {
            self.collect(child, css_bytes)?;
        }
        self.scope.keep(mark);
        Ok(())
    }

    pub(super) fn note(&mut self, kind: NoteKind) {
        count(&mut self.notes, kind);
    }

    pub(super) fn refuse(&mut self, feature: Feature) {
        if !self.unsupported.contains(&feature) {
            self.unsupported.push(feature);
        }
    }

    pub(super) fn work(&self) -> Work {
        Work {
            elements: self.elements,
            shapes: self.shapes,
            path_segments: self.segments.used,
            text_chars: self.text_chars,
            css_tests: self.css_work.used,
            walked_bytes: self.walked.used,
            alt_children: self.alt_children,
        }
    }

    /// Counts a shape or a group made.
    pub(super) fn made(&mut self) -> Result<(), ReadError> {
        self.shapes += 1;
        if self.shapes > self.limits.max_shapes as u64 {
            return Err(ReadError::TooLarge { what: "shapes", limit: self.limits.max_shapes as u64 });
        }
        Ok(())
    }

    /// The style of the last element of the path, given the context it stands in.
    pub(super) fn style_of(&mut self, el: &'t El, context: &Context) -> Result<(Style, Own), ReadError> {
        let inline = match el.attr("style") {
            Some(s) => css::declarations(s)?,
            None => Vec::new(),
        };
        let declared = self.sheet.declared(&self.path, &inline, &mut self.css_work)?;
        context.style.child(&Props { el, declared: &declared }, context.frame.diagonal())
    }

    /// Reads the element `el` of the context into `out`.
    pub(super) fn element(&mut self, el: &'t El, context: &Context, out: &mut Vec<Item>) -> Result<(), ReadError> {
        let mark = self.scope.declare(el);
        let read = self.element_in_scope(el, context, out);
        self.scope.leave(mark);
        read
    }

    fn element_in_scope(&mut self, el: &'t El, context: &Context, out: &mut Vec<Item>) -> Result<(), ReadError> {
        self.walked.take(super::xml::read_cost(el))?;
        let Some(name) = self.scope.svg_name(el) else { return Ok(()) };
        if el.attrs.iter().any(|(k, _)| k.starts_with("on")) {
            self.note(NoteKind::ScriptIgnored);
        }
        match name {
            "script" => self.note(NoteKind::ScriptIgnored),
            "animate" | "animateColor" | "animateMotion" | "animateTransform" | "set" | "discard" => self.note(NoteKind::AnimationIgnored),
            // These say something about others and draw nothing themselves.
            "title" | "desc" | "metadata" | "defs" | "symbol" | "clipPath" | "mask" | "marker" | "linearGradient" | "radialGradient" | "pattern"
            | "filter" | "style" | "view" | "cursor" | "font" | "font-face" | "color-profile" | "stop" | "mpath" | "solidcolor" | "solidColor" => {}
            _ => {
                self.enter()?;
                self.path.push(el);
                let drawn = self.drawn(el, name, context, out);
                self.path.pop();
                self.leave();
                drawn?;
            }
        }
        Ok(())
    }

    /// Counts an element to be drawn, one level deeper.
    pub(super) fn enter(&mut self) -> Result<(), ReadError> {
        self.elements += 1;
        if self.elements > self.limits.max_elements as u64 {
            return Err(ReadError::TooLarge { what: "elements to draw", limit: self.limits.max_elements as u64 });
        }
        self.levels += 1;
        if self.levels > MAX_LEVELS {
            return Err(ReadError::TooLarge { what: "levels of nesting", limit: MAX_LEVELS as u64 });
        }
        Ok(())
    }

    /// Back up one level.
    pub(super) fn leave(&mut self) {
        self.levels = self.levels.saturating_sub(1);
    }

    fn drawn(&mut self, el: &'t El, name: &'t str, context: &Context, out: &mut Vec<Item>) -> Result<(), ReadError> {
        let (style, own) = self.style_of(el, context)?;
        if own.hidden || !self.effects_allowed(&own) {
            return Ok(());
        }
        let Some(map) = self.placed_map(el, context)? else { return Ok(()) };
        let frame = context.frame_of(&style);
        let placed = Placed { el, context: Context { style, map, frame }, own };
        let before = out.len();
        // The map of the user units a clip of the element is in; a `use` puts them after its own `x` and `y`.
        let mut clip_map = placed.context.map;
        match name {
            "g" | "a" => self.group(&placed, out)?,
            "switch" => self.switch(&placed, out)?,
            "svg" => self.inner_svg(&placed, out)?,
            "use" => clip_map = self.copy_of(&placed, out)?.unwrap_or(clip_map),
            "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "path" => self.shape(&placed, name, out)?,
            "text" => self.text(&placed, out)?,
            // What `visibility` hides shows nothing, so leaving it out loses nothing.
            _ if !placed.context.style.visible => {}
            "image" => self.refuse(Feature::Image),
            "foreignObject" => self.refuse(Feature::ForeignContent),
            _ => self.refuse(Feature::UnknownElement),
        }
        if let Some(clip) = &placed.own.clip {
            self.clip(clip, clip_map, out.get(before..).unwrap_or_default())?;
        }
        Ok(())
    }

    /// Whether what the element says of itself can be drawn; the others are refused.
    pub(super) fn effects_allowed(&mut self, own: &Own) -> bool {
        for (set, feature) in [
            (own.mask, Feature::Mask),
            (own.filter, Feature::Filter),
            (own.blend, Feature::BlendMode),
            (own.style_transform, Feature::StyleTransform),
        ] {
            if set {
                self.refuse(feature);
            }
        }
        !(own.mask || own.filter || own.blend || own.style_transform)
    }

    /// The map from the element's own user units, after its `transform`. `None` for a map that flattens it to nothing.
    fn placed_map(&mut self, el: &El, context: &Context) -> Result<Option<Affine>, ReadError> {
        let map = match el.attr("transform") {
            Some(text) => {
                let own = transform(text).ok_or(ReadError::Malformed { element: "g", what: "an unreadable transform" })?;
                let c = (context.map * own).as_coeffs();
                affine(c).ok_or(ReadError::Malformed { element: "g", what: "a transform that leads too far" })?
            }
            None => context.map,
        };
        let det = map.determinant();
        Ok((det.is_finite() && det.abs() > 1.0e-18).then_some(map))
    }

    pub(super) fn children(&mut self, el: &'t El, context: &Context, out: &mut Vec<Item>) -> Result<(), ReadError> {
        for child in el.elements() {
            self.element(child, context, out)?;
        }
        Ok(())
    }

    /// Puts the items of a container in a group of `placed`'s alt text, when there are any.
    pub(super) fn grouped(&mut self, placed: &Placed<'t>, items: Vec<Item>, out: &mut Vec<Item>) -> Result<(), ReadError> {
        let mut items = tidy::merge(items);
        if items.is_empty() {
            return Ok(());
        }
        if placed.own.opacity < 1.0 && items.len() > 1 {
            self.note(NoteKind::GroupOpacity);
        }
        let alt = self.alt(placed.el);
        // A container with no attributes of its own that only names the one thing it holds is that thing's name (SVG's way to give a drawn
        // element a tooltip, and how DiaCraft's own export writes a shape): it makes no group.
        if placed.el.attrs.is_empty()
            && alt != Alt::default()
            && let [only] = items.as_mut_slice()
            && *only.alt_mut() == Alt::default()
        {
            *only.alt_mut() = alt;
            out.append(&mut items);
            return Ok(());
        }
        self.made()?;
        out.push(Item::Group(Box::new(GroupItem { items, alt })));
        Ok(())
    }

    fn group(&mut self, placed: &Placed<'t>, out: &mut Vec<Item>) -> Result<(), ReadError> {
        if placed.el.local() == "a" && self.scope.href(placed.el).is_some() {
            self.note(NoteKind::LinkIgnored);
        }
        let mut items = Vec::new();
        self.children(placed.el, &placed.context, &mut items)?;
        self.grouped(placed, items, out)
    }

    /// The first child that this reader can say it supports (it supports no extension, and reads English).
    fn switch(&mut self, placed: &Placed<'t>, out: &mut Vec<Item>) -> Result<(), ReadError> {
        let mut chosen = None;
        for child in placed.el.elements() {
            self.walked.take(super::xml::read_cost(child))?;
            let mark = self.scope.declare(child);
            let ours = self.scope.svg_name(child).is_some();
            self.scope.leave(mark);
            let able = child.attr("requiredExtensions").is_none_or(|v| v.trim().is_empty())
                && child.attr("systemLanguage").is_none_or(|v| v.split(',').any(|l| l.trim() == "en" || l.trim().starts_with("en-")));
            if ours && able {
                chosen = Some(child);
                break;
            }
        }
        match chosen {
            Some(child) => self.element(child, &placed.context, out),
            None => Ok(()),
        }
    }

    /// An `svg` inside the drawing: a viewport of its own.
    fn inner_svg(&mut self, placed: &Placed<'t>, out: &mut Vec<Item>) -> Result<(), ReadError> {
        let frame = placed.context.frame;
        let get = |name: &str, m| attr_length(placed.el, "svg", name, m);
        let size = |name: &str, m| side(placed.el, "svg", name, m);
        let area = Viewport {
            x: get("x", frame.x())?.unwrap_or(0.0),
            y: get("y", frame.y())?.unwrap_or(0.0),
            width: size("width", frame.x())?.unwrap_or(frame.width),
            height: size("height", frame.y())?.unwrap_or(frame.height),
        };
        self.viewport(placed, placed.el, area, (None, None), out)
    }

    /// Draws the children of `source` in the viewport `area`, mapped by its `viewBox`. `reference` is the point `refX` and `refY` name for a
    /// `symbol`, in its own units after that map: it is placed at the viewport's top left.
    fn viewport(
        &mut self,
        placed: &Placed<'t>,
        source: &'t El,
        area: Viewport,
        reference: (Option<f64>, Option<f64>),
        out: &mut Vec<Item>,
    ) -> Result<(), ReadError> {
        if area.width < 0.0 || area.height < 0.0 {
            return Err(ReadError::Malformed { element: "svg", what: "a negative size" });
        }
        if area.width == 0.0 || area.height == 0.0 {
            return Ok(());
        }
        let inner = viewport::map(source, area)?;
        let mut shift = Vec2::ZERO;
        if let Some(x) = reference.0 {
            shift.x = area.x - (inner.map * Point::new(x, 0.0)).x;
        }
        if let Some(y) = reference.1 {
            shift.y = area.y - (inner.map * Point::new(0.0, y)).y;
        }
        let Some(map) = affine((placed.context.map * Affine::translate(shift) * inner.map).as_coeffs()) else {
            return Err(ReadError::Malformed { element: "svg", what: "a view box that leads too far" });
        };
        let context =
            Context { style: placed.context.style.clone(), map, frame: Frame { width: inner.size.0, height: inner.size.1, ..placed.context.frame } };
        let mut items = Vec::new();
        self.children(source, &context, &mut items)?;
        let shown = area.rect();
        let shown = Rect::new(shown.x0 + shift.x, shown.y0 + shift.y, shown.x1 + shift.x, shown.y1 + shift.y);
        let shown = (placed.context.map * shown.to_path(0.1)).bounding_box();
        if items.iter().filter_map(tidy::bounds).any(|b| !tidy::holds(shown.inflate(0.5, 0.5), b)) {
            self.note(NoteKind::ViewportClip);
        }
        self.grouped(placed, items, out)
    }

    /// What a `use` copies, drawn where the `use` puts it: the map of its user units after `x` and `y`, or `None` when nothing is copied.
    fn copy_of(&mut self, placed: &Placed<'t>, out: &mut Vec<Item>) -> Result<Option<Affine>, ReadError> {
        let Some((id, target)) = self.target_of(placed) else { return Ok(None) };
        if self.expanding.len() >= MAX_USES {
            return Err(ReadError::TooLarge { what: "copies inside one another", limit: MAX_USES as u64 });
        }
        let frame = placed.context.frame;
        let get = |el: &El, name: &str, m| attr_length(el, "use", name, m);
        let x = get(placed.el, "x", frame.x())?.unwrap_or(0.0);
        let y = get(placed.el, "y", frame.y())?.unwrap_or(0.0);
        let Some(map) = affine((placed.context.map * Affine::translate((x, y))).as_coeffs()) else {
            return Err(ReadError::Malformed { element: "use", what: "a position that leads too far" });
        };
        self.expanding.push(id);
        let context = Context { map, ..placed.context.clone() };
        let mut items = Vec::new();
        // The target's names are read by what is declared round it, not round the `use`.
        let around = self.scope.enter(self.declared_around.get(id).copied().flatten());
        let own = self.scope.declare(target);
        let viewport_of_its_own = matches!(self.scope.svg_name(target), Some("symbol" | "svg"));
        let read =
            if viewport_of_its_own { self.copy_viewport(placed, target, context, &mut items) } else { self.element(target, &context, &mut items) };
        self.scope.leave(own);
        self.scope.leave(around);
        self.expanding.pop();
        read?;
        // A copy of one thing is that thing, with the copy's own name when it has none.
        if let [only] = items.as_mut_slice() {
            if *only.alt_mut() == Alt::default() {
                *only.alt_mut() = self.alt(placed.el);
            }
            out.append(&mut items);
            return Ok(Some(map));
        }
        self.grouped(placed, items, out)?;
        Ok(Some(map))
    }

    /// The element a `use` names, with its id, or `None` when it names none, an external one or a broken one, refusing as it goes.
    fn target_of(&mut self, placed: &Placed<'t>) -> Option<(&'t str, &'t El)> {
        let href = self.scope.href(placed.el)?;
        let Some(id) = href.trim().strip_prefix('#') else {
            self.refuse(Feature::ExternalReference);
            return None;
        };
        let Some(target) = self.ids.get(id).copied() else {
            self.refuse(Feature::BrokenReference);
            return None;
        };
        if self.expanding.contains(&id) || self.path.iter().any(|a| std::ptr::eq(*a, target)) {
            self.refuse(Feature::BrokenReference);
            return None;
        }
        Some((id, target))
    }

    /// Copies an `svg` or `symbol` target into `items` in its own viewport.
    fn copy_viewport(&mut self, placed: &Placed<'t>, target: &'t El, context: Context, items: &mut Vec<Item>) -> Result<(), ReadError> {
        let frame = placed.context.frame;
        let get = |el: &El, name: &str, m| attr_length(el, "use", name, m);
        let size = |name: &str, m, whole: f64| -> Result<f64, ReadError> {
            Ok(match side(placed.el, "use", name, m)? {
                Some(own) => own,
                None => side(target, "use", name, m)?.unwrap_or(whole),
            })
        };
        let width = size("width", frame.x(), frame.width)?;
        let height = size("height", frame.y(), frame.height)?;
        let (left, top) = match self.scope.svg_name(target) {
            Some("svg" | "symbol") => (get(target, "x", frame.x())?.unwrap_or(0.0), get(target, "y", frame.y())?.unwrap_or(0.0)),
            _ => (0.0, 0.0),
        };
        let area = Viewport { x: left, y: top, width, height };
        let placement = if target.local() == "svg" { self.placed_map(target, &context)? } else { Some(context.map) };
        let Some(map) = placement else { return Ok(()) };
        let inside = Placed { el: placed.el, context: Context { map, ..context }, own: placed.own.clone() };
        self.enter()?;
        self.path.push(target);
        let read = self.symbol(&inside, target, area, items);
        self.path.pop();
        self.leave();
        read
    }

    /// The children of a symbol, styled as the symbol says, in its viewport.
    fn symbol(&mut self, placed: &Placed<'t>, symbol: &'t El, area: Viewport, out: &mut Vec<Item>) -> Result<(), ReadError> {
        self.walked.take(super::xml::read_cost(symbol))?;
        let (style, own) = self.style_of(symbol, &placed.context)?;
        if own.hidden || !self.effects_allowed(&own) {
            return Ok(());
        }
        let inside = Placed { el: symbol, context: Context { style, ..placed.context.clone() }, own };
        let reference = viewport::reference(symbol, (area.width, area.height), placed.context.frame.font_size)?;
        self.viewport(&inside, symbol, area, reference, out)
    }

    /// The title and the description of an element, as alt text.
    pub(super) fn alt(&mut self, el: &'t El) -> Alt {
        let looked = &mut self.alt_children;
        let mut read = |name: &str| {
            let child = el.elements().inspect(|_| *looked = looked.saturating_add(1)).find(|c| c.local() == name)?;
            let text: String = child.text().trim().chars().take(MAX_ALT_CHARS).collect();
            (!text.is_empty()).then_some(text)
        };
        Alt { title: read("title"), description: read("desc") }
    }

    /// The axes of an element drawn with `map`.
    pub(super) fn axes(map: Affine) -> Axes {
        let [a, b, ..] = map.as_coeffs();
        Axes { x: Vec2::new(a, b), mirrored: map.determinant() < 0.0 }
    }

    /// Whether every point is within reach of the viewport.
    pub(super) fn within_reach(points: &[Point], element: &'static str) -> Result<(), ReadError> {
        if points.iter().all(|p| p.x.abs() <= MAX_PX && p.y.abs() <= MAX_PX) {
            Ok(())
        } else {
            Err(ReadError::Malformed { element, what: "a coordinate too large to draw" })
        }
    }

    fn shape(&mut self, placed: &Placed<'t>, name: &'t str, out: &mut Vec<Item>) -> Result<(), ReadError> {
        for child in placed.el.elements() {
            if child.local().starts_with("animate") || child.local() == "set" {
                self.note(NoteKind::AnimationIgnored);
            }
        }
        let map = placed.context.map;
        let [ua, ub, uc, ud, ..] = self.unstretched(map).as_coeffs();
        let reach = ((ua * ua + ub * ub + uc * uc + ud * ud).sqrt() * self.stretch.fine).max(1.0e-9);
        let outline = geometry::outline(placed.el, name, placed.context.frame, ARC_TOLERANCE_PX / reach, &mut self.segments)?;
        let Some(outline) = outline else { return Ok(()) };
        let style = &placed.context.style;
        if !style.visible {
            return Ok(());
        }
        let paint = self.paint(placed, name, &outline.path)?;
        if paint.fill.is_none() && paint.line.is_none() {
            return Ok(());
        }
        if paint.line.is_some() && style.markers.iter().any(|m| *m) && matches!(name, "path" | "line" | "polyline" | "polygon") {
            self.refuse(Feature::Marker);
        }
        if paint.fill.is_some()
            && !style.even_odd
            && matches!(name, "path" | "polygon" | "polyline")
            && geometry::rules_differ(&outline.path) != Some(false)
        {
            self.note(NoteKind::FillRule);
        }
        let path = map * outline.path;
        let covered = path.control_box();
        Self::within_reach(&[Point::new(covered.x0, covered.y0), Point::new(covered.x1, covered.y1)], "path")?;
        let [a, b, c, d, ..] = map.as_coeffs();
        let linear = Affine::new([a, b, c, d, 0.0, 0.0]);
        let ellipse = outline.ellipse.map(|(centre, rx, ry)| {
            let u = (linear * Point::new(rx, 0.0)).to_vec2();
            let v = (linear * Point::new(0.0, ry)).to_vec2();
            (map * centre, u, v)
        });
        self.made()?;
        let alt = self.alt(placed.el);
        out.push(Item::Shape(Box::new(ShapeItem { path, ellipse, axes: Self::axes(map), paint, alt })));
        Ok(())
    }

    /// The fill and the line of a shape element whose outline in its user units is `path`.
    fn paint(&mut self, placed: &Placed<'t>, name: &str, path: &kurbo::BezPath) -> Result<Paint, ReadError> {
        let style = &placed.context.style;
        let map = placed.context.map;
        let box_ = path.bounding_box();
        let frame = placed.context.frame;
        let fill = if name == "line" {
            None
        } else {
            let target = Target { style, box_, to_px: map, frame, alpha: style.fill_opacity * style.opacity };
            self.servers().ink(&style.fill, &target)?
        };
        let det = self.unstretched(map).determinant().abs().sqrt();
        let lengths = self.stretch.lengths;
        let (width, widest) = if placed.own.non_scaling {
            (style.stroke_width * lengths, style.stroke_width * lengths)
        } else {
            let width = style.stroke_width * det * lengths;
            (width, (style.stroke_width * longest(map)).max(width))
        };
        let line = if width > 0.0 {
            let target = Target { style, box_, to_px: map, frame, alpha: style.stroke_opacity * style.opacity };
            let ink = self.servers().ink(&style.stroke, &target)?;
            ink.map(|ink| {
                self.line_notes(placed, path.elements().len(), fill.is_some());
                let pattern = self.dash_pattern(style);
                let cap = match style.cap {
                    Cap::Round => 0,
                    Cap::Butt => 1,
                    Cap::Square => 2,
                };
                let corners = (style.join == Join::Miter).then(|| {
                    let half = style.stroke_width / 2.0;
                    // A line that does not scale is as wide on the page as its width says, round the outline where the page has it.
                    if placed.own.non_scaling {
                        tidy::corner_tips(&(map * path.clone()), half * self.stretch.lengths, style.miter_limit, style.miter_clips, Affine::IDENTITY)
                    } else {
                        tidy::corner_tips(path, half, style.miter_limit, style.miter_clips, map)
                    }
                });
                Line { ink, width, widest, cap, pattern, corners: corners.flatten() }
            })
        } else {
            None
        };
        Ok(Paint { fill, line })
    }

    /// `map`, the map of a context, as it is with the drawing not stretched: what the lengths that are not geometry are worked out from.
    pub(super) fn unstretched(&self, map: Affine) -> Affine {
        Affine::scale_non_uniform(1.0 / self.stretch.x, 1.0 / self.stretch.y) * map
    }

    pub(super) fn servers(&mut self) -> Servers<'_, 't> {
        Servers {
            ids: &self.ids,
            sheet: &self.sheet,
            work: &mut self.css_work,
            walked: &mut self.walked,
            notes: &mut self.notes,
            unsupported: &mut self.unsupported,
        }
    }

    /// What a line of the element cannot be drawn as.
    fn line_notes(&mut self, placed: &Placed<'t>, elements: usize, filled: bool) {
        let style = &placed.context.style;
        let [a, b, c, d, ..] = self.unstretched(placed.context.map).as_coeffs();
        // Stretched unevenly: the two columns are not of one length and square to one another.
        let (x, y) = (Vec2::new(a, b).hypot(), Vec2::new(c, d).hypot());
        let skew = (a * c + b * d).abs() > 0.01 * x * y;
        if !placed.own.non_scaling && ((x - y).abs() > 0.01 * x.max(y) || skew) {
            self.note(NoteKind::UnevenLine);
        }
        // The cap decides the corners: a round cap rounds them, the others mitre them.
        let drawn = if style.cap == Cap::Round { Join::Round } else { Join::Miter };
        if elements > 2 && style.join != drawn {
            self.note(NoteKind::LineJoin);
        }
        if style.line_first && filled {
            self.note(NoteKind::PaintOrder);
        }
    }

    /// The nearest of the shape's dash patterns to the element's dashes.
    fn dash_pattern(&mut self, style: &Style) -> u8 {
        if style.dashes.is_empty() {
            return 1;
        }
        self.note(NoteKind::Dashes);
        Line::nearest_pattern(&style.dashes, style.stroke_width)
    }

    /// Refuses a clip that cuts what the element draws; one that holds all of it changes nothing. `map` takes the units the clip is in to viewport
    /// pixels. CSS Masking 1, "Clipping Shape: the clip-path property": "If the URI reference is not valid (e.g it points to an object that
    /// doesn't exist or the object is not a clipPath element), no clipping is applied."
    fn clip(&mut self, value: &str, map: Affine, drawn: &[Item]) -> Result<(), ReadError> {
        if !self.clip_holds_all(value, map, drawn)? {
            self.refuse(Feature::ClipPath);
        }
        Ok(())
    }

    /// Whether the clip path `value` names, and each clip path that its own `clip-path` leads to, holds all of `drawn`: the clip is where they
    /// all overlap, so each must hold all of it. A chain of more than [`MAX_CLIPS`], or one that comes back to itself, is not known to.
    fn clip_holds_all(&mut self, value: &str, map: Affine, drawn: &[Item]) -> Result<bool, ReadError> {
        let all = drawn.iter().filter_map(tidy::painted).reduce(|a, b| a.union(b));
        let mut value = value.to_owned();
        // A nested clip path is in the units of the one that names it. Viewers differ in whether that one's `transform` moves them, so both
        // are held: without the transforms along the chain, and with them.
        let mut moved = map;
        for _ in 0..MAX_CLIPS {
            // A URI reference that names nothing, or names what is no clipPath, clips nothing (CSS Masking 1). A basic shape, a geometry box
            // and a reference that cannot be read still clip, and are refused below.
            if viewport::names_no_clip_path(&self.ids, &value) {
                return Ok(true);
            }
            let Some(clip) = viewport::clip_path(&self.ids, &value) else { return Ok(false) };
            for el in std::iter::once(clip).chain(clip.elements()) {
                self.walked.take(super::xml::read_cost(el))?;
            }
            if let Some(only) = viewport::clip_child(clip)
                && self.child_cuts_itself(clip, only)?
            {
                return Ok(false);
            }
            if !viewport::clip_changes_nothing(clip, map, drawn, all) || (moved != map && !viewport::clip_changes_nothing(clip, moved, drawn, all)) {
                return Ok(false);
            }
            let Some(next) = self.own_clip(clip)?.filter(|next| !viewport::names_no_clip_path(&self.ids, next)) else { return Ok(true) };
            if let Some(own) = clip.attr("transform").and_then(transform) {
                moved *= own;
            }
            value = next;
        }
        Ok(false)
    }

    /// What the `clip-path` of the clip path `clip` names, as it declares it or as its attribute has it: `None` when it has none.
    fn own_clip(&mut self, clip: &'t El) -> Result<Option<String>, ReadError> {
        let inline = clip.attr("style").map_or_else(|| Ok(Vec::new()), css::declarations)?;
        let declared = self.sheet.declared(&[clip], &inline, &mut self.css_work)?;
        let value = declared.get("clip-path").copied().or_else(|| clip.attr("clip-path")).map(str::trim);
        Ok(value.filter(|v| !v.is_empty() && *v != "none").map(str::to_owned))
    }

    /// Whether the shape of a clip path is made invisible by `display` or `visibility`, so that it takes no part in the clip, which then keeps
    /// nothing, or is clipped itself.
    fn child_cuts_itself(&mut self, clip: &'t El, only: &'t El) -> Result<bool, ReadError> {
        let inline = |el: &El| el.attr("style").map_or_else(|| Ok(Vec::new()), css::declarations);
        let (own_inline, clip_inline) = (inline(only)?, inline(clip)?);
        let own = self.sheet.declared(&[clip, only], &own_inline, &mut self.css_work)?;
        let outer = self.sheet.declared(&[clip], &clip_inline, &mut self.css_work)?;
        let value = |el: &'t El, declared: &std::collections::HashMap<&str, &str>, name: &str| {
            declared.get(name).copied().or_else(|| el.attr(name)).map(str::trim).filter(|v| *v != "inherit").map(str::to_owned)
        };
        let display = value(only, &own, "display");
        // `visibility` is inherited, so a clip path that is hidden hides a shape that says nothing of it.
        let visibility = value(only, &own, "visibility").or_else(|| value(clip, &outer, "visibility"));
        let clipped = value(only, &own, "clip-path").is_some_and(|v| v != "none");
        Ok(clipped || display.as_deref() == Some("none") || matches!(visibility.as_deref(), Some("hidden" | "collapse")))
    }

    /// A rectangle of the viewport's pixels around everything in `items`.
    pub(super) fn extent(items: &[Item]) -> Option<Rect> {
        items.iter().filter_map(tidy::bounds).reduce(|a, b| a.union(b))
    }
}

/// Adds one to the note of `kind`.
pub(super) fn count(notes: &mut Vec<Note>, kind: NoteKind) {
    match notes.iter_mut().find(|n| n.kind == kind) {
        Some(note) => note.count = note.count.saturating_add(1),
        None => notes.push(Note { kind, count: 1 }),
    }
}

/// The larger singular value of `map`'s linear part: how far it stretches a length at most.
fn longest(map: Affine) -> f64 {
    let [a, b, c, d, ..] = map.as_coeffs();
    let (p, q, cross) = (a * a + b * b, c * c + d * d, a * c + b * d);
    let half = (p - q) / 2.0;
    (((p + q) / 2.0) + (half * half + cross * cross).sqrt()).max(0.0).sqrt()
}

/// A length attribute of a viewport or a copy: `None` when `el` has none.
fn attr_length(el: &El, element: &'static str, name: &str, m: Measure) -> Result<Option<f64>, ReadError> {
    el.attr(name).map(|v| length(v, m).ok_or(ReadError::Malformed { element, what: "an unreadable length" })).transpose()
}

/// A `width` or `height` of a viewport or a copy: `None` when `el` has none or says `auto`, which is all of what holds it (SVG 2).
fn side(el: &El, element: &'static str, name: &str, m: Measure) -> Result<Option<f64>, ReadError> {
    if el.attr(name).is_some_and(|v| v.trim() == "auto") {
        return Ok(None);
    }
    attr_length(el, element, name, m)
}
