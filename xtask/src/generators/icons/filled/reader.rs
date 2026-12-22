//! What the walk has read so far.

use super::{Anchor, EDITOR_NAMESPACES, Label, Paint, Rgb, SVG_NAMESPACE, XML_NAMESPACE, clip, colour, dashes, hex, length};
use crate::generators::icons::filled::own::Own;
use crate::generators::icons::filled::paints::Paints;
use crate::generators::icons::filled::style::Style;
use crate::generators::icons::svg;
use crate::generators::icons::svg::{Pt, Run, Seg};
use craft_geom::{FillRule, PathData};
use craft_pathops::try_outline_stroke;
use kurbo::{Affine, BezPath, Cap, Join, PathEl, Point};

/// The deepest an element may be.
const MAX_DEPTH: usize = 16;

/// The most parts a file paints (a fill and a stroke are a part each), and the most labels.
pub const MAX_PAINTS: usize = 64;

pub const MAX_LABELS: usize = 4;

/// The most characters of one label.
pub const MAX_LABEL_CHARS: usize = 32;

/// The most path elements of all the parts of a file before they are combined, the dashes of the strokes included.
const MAX_ELEMENTS: usize = 4_096;

/// The most outlines of the area of one paint, and the most rows they take (a run's first point counted with its segments).
pub const MAX_CONTOURS: usize = 64;

pub const MAX_LAYER_ROWS: usize = 400;

/// The largest number of the linear part of a transform, and the smallest area it may leave of a unit square.
const MAX_SCALE: f64 = 1.0e4;

const MIN_AREA: f64 = 1.0e-9;

/// How far two numbers of a transform may be and still be one (a share of its scale).
const SAME_SCALE: f64 = 1.0e-6;

/// The magic number of a quarter circle drawn as one cubic curve.
const KAPPA: f64 = 0.552_284_749_830_793_4;

/// How far a label advances per character, in ems: enough to keep a `tspan` without a position after the one before it.
const LABEL_ADVANCE: f64 = 0.6;

/// The properties that change nothing the importer draws, with the values they may have (`None`: any value).
const PASSED_OVER: &[(&str, Option<&[&str]>)] = &[
    ("color", None),
    ("font-family", None),
    ("-inkscape-font-specification", None),
    ("line-height", None),
    ("text-align", None),
    ("enable-background", None),
    ("shape-rendering", None),
    ("clip-rule", None),
    ("font-stretch", None),
    ("font-style", Some(&["normal"])),
    ("font-variant", Some(&["normal"])),
    ("writing-mode", Some(&["lr-tb", "lr", "horizontal-tb"])),
    ("direction", Some(&["ltr"])),
    ("baseline-shift", Some(&["baseline"])),
    ("text-indent", Some(&["0"])),
    ("text-decoration", Some(&["none"])),
    ("text-decoration-line", Some(&["none"])),
    ("text-transform", Some(&["none"])),
    ("marker", Some(&["none"])),
    ("marker-start", Some(&["none"])),
    ("marker-mid", Some(&["none"])),
    ("marker-end", Some(&["none"])),
    ("letter-spacing", Some(&["normal", "0", "0px"])),
    ("word-spacing", Some(&["normal", "0", "0px"])),
    ("overflow", Some(&["visible"])),
    ("isolation", Some(&["auto"])),
    ("mix-blend-mode", Some(&["normal"])),
    ("paint-order", Some(&["normal", "fill stroke markers", "fill stroke"])),
    ("vector-effect", Some(&["none"])),
];

/// The properties the reader reads.
const READ: [&str; 17] = [
    "fill",
    "fill-opacity",
    "fill-rule",
    "stroke",
    "stroke-opacity",
    "stroke-width",
    "stroke-dasharray",
    "stroke-dashoffset",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "opacity",
    "display",
    "visibility",
    "font-size",
    "font-weight",
    "text-anchor",
];

/// A part to combine: its outline in work units, the rule that says its inside, and the paint it is drawn in.
pub(super) struct Part {
    pub(super) path: BezPath,
    pub(super) rule: FillRule,
    pub(super) layer: usize,
}

/// What the walk has read so far.
pub(super) struct Reader<'a> {
    pub(super) paints: &'a Paints,
    /// The view box's width and height in work units: its longer side is [`WORK_SIDE`].
    pub(super) work: (f64, f64),
    pub(super) parts: Vec<Part>,
    pub(super) labels: Vec<Label>,
    pub(super) elements: usize,
}

/// The attributes of one element: what it sets of the style, its transform, and its geometry numbers.
pub(super) struct Attributes<'a> {
    style: Style,
    own: Own,
    transform: Affine,
    numbers: Vec<(&'a str, &'a str)>,
}

impl Reader<'_> {
    /// Counts `n` more path elements.
    fn spend(&mut self, n: usize) -> Result<(), String> {
        self.elements = self.elements.saturating_add(n);
        if self.elements > MAX_ELEMENTS {
            return Err(format!("too many path elements: an icon holds at most {MAX_ELEMENTS}"));
        }
        Ok(())
    }

    /// The attributes of `node`, of which `geometry` names the numbers it may have, on the style `inherited`.
    pub(super) fn attributes<'n>(&self, node: roxmltree::Node<'n, '_>, inherited: &Style, geometry: &[&str]) -> Result<Attributes<'n>, String> {
        let mut style = inherited.clone();
        let mut own = Own::default();
        let mut transform_at = Affine::IDENTITY;
        let mut numbers = Vec::new();
        let mut declared = None;
        let tag = clip(node.tag_name().name());
        for attribute in node.attributes() {
            match attribute.namespace() {
                Some(ns) if EDITOR_NAMESPACES.contains(&ns) || ns == XML_NAMESPACE => continue,
                Some(_) => return Err(format!("unsupported attribute `{}` on `{tag}`", clip(attribute.name()))),
                None => {}
            }
            let (name, value) = (attribute.name(), attribute.value());
            match name {
                "id" | "pointer-events" => {}
                "style" => declared = Some(value),
                "transform" => transform_at = transform(value)?,
                _ if geometry.contains(&name) => numbers.push((name, value)),
                _ if READ.contains(&name) || PASSED_OVER.iter().any(|(known, _)| *known == name) => {
                    property(&mut style, &mut own, name, value)?;
                }
                _ => return Err(format!("unsupported attribute `{}` on `{tag}`", clip(name))),
            }
        }
        // The `style` attribute outranks the presentation attributes.
        if let Some(text) = declared {
            for (name, value) in declarations(text)? {
                property(&mut style, &mut own, name, value)?;
            }
        }
        Ok(Attributes { style, own, transform: transform_at, numbers })
    }

    /// Reads the elements inside `node`, drawn with `style` and placed by `place` (from their units to work units), `depth` deep.
    pub(super) fn children(&mut self, node: roxmltree::Node<'_, '_>, style: &Style, place: Affine, depth: usize) -> Result<(), String> {
        if depth > MAX_DEPTH {
            return Err(format!("elements nested more than {MAX_DEPTH} deep are not read"));
        }
        for child in node.children() {
            if child.is_text() && child.text().is_some_and(|t| !t.trim().is_empty()) {
                return Err("text between the elements is not read".to_owned());
            }
            if !child.is_element() {
                continue;
            }
            let tag = child.tag_name();
            match tag.namespace() {
                Some(SVG_NAMESPACE) => {}
                Some(ns) if EDITOR_NAMESPACES.contains(&ns) && tag.name() == "namedview" && depth == 0 => continue,
                _ => return Err(format!("unsupported element `{}`", clip(tag.name()))),
            }
            match tag.name() {
                "metadata" | "title" | "desc" => {}
                "defs" => {
                    if child.children().any(|c| c.is_element()) {
                        return Err("a `defs` that defines something is not read".to_owned());
                    }
                }
                "g" | "a" => {
                    let read = self.attributes(child, style, &[])?;
                    if !read.own.hidden() {
                        let place = fit_transform(place * read.transform)?;
                        self.children(child, &read.style, place, depth + 1)?;
                    }
                }
                "path" | "rect" | "circle" | "ellipse" => self.shape(child, style, place)?,
                "text" => self.text(child, style, place)?,
                other => return Err(format!("unsupported element `{}`", clip(other))),
            }
        }
        Ok(())
    }

    /// One `path`, `rect`, `circle` or `ellipse`: its fill and its stroke, each a part.
    fn shape(&mut self, node: roxmltree::Node<'_, '_>, inherited: &Style, place: Affine) -> Result<(), String> {
        if node.children().any(|c| c.is_element() || (c.is_text() && c.text().is_some_and(|t| !t.trim().is_empty()))) {
            return Err(format!("a `{}` with content is not read", clip(node.tag_name().name())));
        }
        let geometry: &[&str] = match node.tag_name().name() {
            "path" => &["d"],
            "rect" => &["x", "y", "width", "height", "rx", "ry"],
            "circle" => &["cx", "cy", "r"],
            _ => &["cx", "cy", "rx", "ry"],
        };
        let read = self.attributes(node, inherited, geometry)?;
        let style = &read.style;
        let place = fit_transform(place * read.transform)?;
        let Some(local) = outline(node.tag_name().name(), &read.numbers)? else { return Ok(()) };
        if read.own.hidden() || !style.visible {
            return Ok(());
        }
        self.spend(local.elements().len())?;
        if let (Paint::Colour(c), true) = (style.fill, style.fill_shown) {
            self.add(place * local.clone(), style.fill_rule, c)?;
        }
        if let (Paint::Colour(c), true) = (style.stroke, style.stroke_shown)
            && style.stroke_width > 0.0
        {
            let scale = uniform_scale(place).ok_or("a stroke under a transform that stretches one way more than the other is not read")?;
            let placed = place * local;
            let spine = if style.dashes.is_empty() {
                placed
            } else {
                let dashes: Vec<f64> = style.dashes.iter().map(|d| d * scale).collect();
                let mut out = BezPath::new();
                for el in kurbo::dash(placed.iter(), style.dash_offset * scale, &dashes) {
                    if out.elements().len() >= MAX_ELEMENTS {
                        return Err(format!("a dashed stroke of more than {MAX_ELEMENTS} pieces is not read"));
                    }
                    out.push(el);
                }
                out
            };
            self.spend(spine.elements().len())?;
            let region = try_outline_stroke(&PathData::from_bezpath(&spine), style.stroke_width * scale, style.cap, style.join, style.miter);
            self.add(region.map_err(|e| format!("a stroke could not be outlined: {e}"))?.to_bezpath(), FillRule::NonZero, c)?;
        }
        Ok(())
    }

    /// A part painted with the colour `colour`.
    fn add(&mut self, path: BezPath, rule: FillRule, colour: Rgb) -> Result<(), String> {
        if self.parts.len() >= MAX_PAINTS {
            return Err(format!("too many parts: an icon paints at most {MAX_PAINTS}"));
        }
        let layer =
            self.paints.layer_of(colour).ok_or_else(|| format!("a part is painted #{}, a colour the list's `paints` do not name", hex(colour)))?;
        if !path.elements().is_empty() {
            self.parts.push(Part { path, rule, layer });
        }
        Ok(())
    }

    /// A `text` element: each of its lines (a `tspan`, or the words in it outside one) is a label.
    fn text(&mut self, node: roxmltree::Node<'_, '_>, inherited: &Style, place: Affine) -> Result<(), String> {
        let read = self.attributes(node, inherited, &["x", "y"])?;
        if read.own.hidden() {
            return Ok(());
        }
        let place = fit_transform(place * read.transform)?;
        let at = point_of(&read.numbers)?;
        let mut x_cursor = at.0;
        for child in node.children() {
            if child.is_text() {
                let words = child.text().unwrap_or_default();
                if !words.trim().is_empty() {
                    self.label(words, &read.style, place, at)?;
                }
                continue;
            }
            if !child.is_element() {
                continue;
            }
            if child.tag_name().namespace() != Some(SVG_NAMESPACE) || child.tag_name().name() != "tspan" {
                return Err(format!("unsupported element `{}` in a `text`", clip(child.tag_name().name())));
            }
            let line = self.attributes(child, &read.style, &["x", "y"])?;
            if line.own.hidden() {
                continue;
            }
            if line.transform != Affine::IDENTITY {
                return Err("a `tspan` with a transform is not read".to_owned());
            }
            let mut words = String::new();
            for part in child.children() {
                if part.is_element() {
                    return Err("a `tspan` inside a `tspan` is not read".to_owned());
                }
                if part.is_text() {
                    words.push_str(part.text().unwrap_or_default());
                }
            }
            let here = point_of(&line.numbers)?;
            // A line without an `x` starts where the line before it ended.
            let start = here.0.or(x_cursor).or(at.0).unwrap_or(0.0);
            self.label(&words, &line.style, place, (Some(start), here.1.or(at.1)))?;
            x_cursor = Some(start + line.style.font_size * words.trim().chars().count() as f64 * LABEL_ADVANCE);
        }
        Ok(())
    }

    /// One label of `words`, drawn with `style` at `at` (the file's units), placed by `place`.
    fn label(&mut self, words: &str, style: &Style, place: Affine, at: (Option<f64>, Option<f64>)) -> Result<(), String> {
        let words = words.trim();
        if words.is_empty() || !style.visible {
            return Ok(());
        }
        let (Paint::Colour(colour), true) = (style.fill, style.fill_shown) else { return Ok(()) };
        if words.chars().count() > MAX_LABEL_CHARS || words.chars().any(char::is_control) {
            return Err(format!("a label of more than {MAX_LABEL_CHARS} characters, or with control characters, is not read"));
        }
        if self.labels.len() >= MAX_LABELS {
            return Err(format!("too many labels: an icon holds at most {MAX_LABELS}"));
        }
        let [a, b, c, d, _, _] = place.as_coeffs();
        let scale = a;
        let upright = b.abs() <= SAME_SCALE * scale.abs() && c.abs() <= SAME_SCALE * scale.abs() && (a - d).abs() <= SAME_SCALE * scale.abs();
        if !(upright && scale > 0.0) {
            return Err("a label that is turned, mirrored or stretched is not read".to_owned());
        }
        let p = place * Point::new(at.0.unwrap_or(0.0), at.1.unwrap_or(0.0));
        let at = self.share(p).ok_or("a label far outside the view box is not read")?;
        let colour = self.paints.alike.iter().find(|(from, _)| *from == colour).map_or(colour, |(_, to)| *to);
        if !self.paints.colours.contains(&colour) {
            return Err(format!("a label is painted #{}, a colour the list's `paints` do not name", hex(colour)));
        }
        let size = style.font_size * scale / self.work.1;
        self.labels.push(Label { text: words.to_owned(), at, size, anchor: style.anchor, colour, bold: style.bold });
        Ok(())
    }

    /// A point in work units as a share of the view box, y up; `None` when it is far outside.
    fn share(&self, p: Point) -> Option<Pt> {
        let shared = Pt { x: p.x / self.work.0, y: 1.0 - p.y / self.work.1 };
        let inside = |v: f64| v.is_finite() && (-svg::MARGIN..=1.0 + svg::MARGIN).contains(&v);
        (inside(shared.x) && inside(shared.y)).then_some(shared)
    }
}

impl Reader<'_> {
    /// The closed outlines of an area, as shares of the view box: each ends exactly where it starts.
    pub(super) fn contours(&self, area: &BezPath, colour: Rgb) -> Result<Vec<Run>, String> {
        let too_many = || format!("the area painted #{} is more than {MAX_CONTOURS} outlines or {MAX_LAYER_ROWS} rows", hex(colour));
        let far = || format!("the area painted #{} reaches far outside the view box", hex(colour));
        let mut runs: Vec<Run> = Vec::new();
        let mut rows = 0_usize;
        let mut open: Option<Run> = None;
        let finish = |run: Option<Run>, runs: &mut Vec<Run>| {
            if let Some(mut run) = run.filter(|r| !r.segs.is_empty()) {
                close_run(&mut run);
                runs.push(run);
            }
        };
        for el in area.elements() {
            let seg = match *el {
                PathEl::MoveTo(p) => {
                    finish(open.take(), &mut runs);
                    open = Some(Run { start: self.share(p).ok_or_else(far)?, segs: Vec::new() });
                    rows += 1;
                    None
                }
                PathEl::LineTo(p) => Some(Seg::Line(self.share(p).ok_or_else(far)?)),
                PathEl::QuadTo(a, p) => Some(Seg::Quad(self.share(a).ok_or_else(far)?, self.share(p).ok_or_else(far)?)),
                PathEl::CurveTo(a, b, p) => {
                    Some(Seg::Cubic(self.share(a).ok_or_else(far)?, self.share(b).ok_or_else(far)?, self.share(p).ok_or_else(far)?))
                }
                PathEl::ClosePath => {
                    finish(open.take(), &mut runs);
                    None
                }
            };
            if let (Some(seg), Some(run)) = (seg, open.as_mut()) {
                run.segs.push(seg);
                rows += 1;
            }
            if runs.len() > MAX_CONTOURS || rows > MAX_LAYER_ROWS {
                return Err(too_many());
            }
        }
        finish(open.take(), &mut runs);
        // The closing lines are rows too.
        let rows: usize = runs.iter().map(|r| r.segs.len() + 1).sum();
        if runs.len() > MAX_CONTOURS || rows > MAX_LAYER_ROWS {
            return Err(too_many());
        }
        Ok(runs)
    }
}

/// An opacity, which must show a part whole (1) or not at all (0).
fn whole(text: &str, name: &str) -> Result<bool, String> {
    match svg::plain_number(text.trim()) {
        Some(1.0) => Ok(true),
        Some(0.0) => Ok(false),
        _ => Err(format!("`{name}: {}`: a part drawn half see-through is not read", clip(text))),
    }
}

/// A paint: `none` or a colour. The list must name a colour that paints something ([`Reader::add`]); one that a part names and does not paint (its
/// opacity 0) is no matter.
fn paint(text: &str, name: &str) -> Result<Paint, String> {
    let text = text.trim();
    if text == "none" {
        return Ok(Paint::None);
    }
    let found = colour(text).ok_or_else(|| format!("`{name}: {}`: only `none` and a colour written `#rrggbb` are read", clip(text)))?;
    Ok(Paint::Colour(found))
}

/// Sets the property `name` of `style` (or of `own`, for the two an element keeps to itself) to `value`.
fn property(style: &mut Style, own: &mut Own, name: &str, value: &str) -> Result<(), String> {
    let value = value.trim();
    let bad = || format!("`{name}: {}` is not read", clip(value));
    match name {
        "fill" => style.fill = paint(value, name)?,
        "stroke" => style.stroke = paint(value, name)?,
        "fill-opacity" => style.fill_shown = whole(value, name)?,
        "stroke-opacity" => style.stroke_shown = whole(value, name)?,
        "opacity" => own.hidden_by_opacity = !whole(value, name)?,
        "fill-rule" => {
            style.fill_rule = match value {
                "nonzero" => FillRule::NonZero,
                "evenodd" => FillRule::EvenOdd,
                _ => return Err(bad()),
            }
        }
        "stroke-width" => style.stroke_width = length(value).filter(|w| *w >= 0.0).ok_or_else(bad)?,
        "stroke-dasharray" => style.dashes = dashes(value)?,
        "stroke-dashoffset" => style.dash_offset = length(value).ok_or_else(bad)?,
        "stroke-linecap" => {
            style.cap = match value {
                "butt" => Cap::Butt,
                "round" => Cap::Round,
                "square" => Cap::Square,
                _ => return Err(bad()),
            }
        }
        "stroke-linejoin" => {
            style.join = match value {
                "miter" => Join::Miter,
                "round" => Join::Round,
                "bevel" => Join::Bevel,
                _ => return Err(bad()),
            }
        }
        "stroke-miterlimit" => style.miter = svg::plain_number(value).filter(|m| *m >= 1.0).ok_or_else(bad)?,
        "display" => match value {
            "inline" | "block" => own.hidden_by_display = false,
            "none" => own.hidden_by_display = true,
            _ => return Err(bad()),
        },
        "visibility" => {
            style.visible = match value {
                "visible" => true,
                "hidden" | "collapse" => false,
                _ => return Err(bad()),
            }
        }
        "font-size" => {
            style.font_size = match value {
                "medium" => 16.0,
                _ => length(value).filter(|s| *s > 0.0).ok_or_else(bad)?,
            }
        }
        "font-weight" => {
            style.bold = match value {
                "normal" | "lighter" => false,
                "bold" | "bolder" => true,
                _ => svg::plain_number(value).filter(|w| (1.0..=1000.0).contains(w)).ok_or_else(bad)? >= 600.0,
            }
        }
        "text-anchor" => {
            style.anchor = match value {
                "start" => Anchor::Start,
                "middle" => Anchor::Middle,
                "end" => Anchor::End,
                _ => return Err(bad()),
            }
        }
        _ => match PASSED_OVER.iter().find(|(known, _)| *known == name) {
            Some((_, None)) => {}
            Some((_, Some(values))) if values.contains(&value) => {}
            Some(_) => return Err(bad()),
            None => return Err(format!("the style property `{}` is not read", clip(name))),
        },
    }
    Ok(())
}

/// The declarations of a `style` attribute, in order.
fn declarations(text: &str) -> Result<Vec<(&str, &str)>, String> {
    let mut out = Vec::new();
    for part in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (name, value) = part.split_once(':').ok_or_else(|| format!("`{}` is not a style declaration", clip(part)))?;
        if value.contains("!important") || value.contains("url(") {
            return Err(format!("`{}` is not read", clip(part)));
        }
        out.push((name.trim(), value.trim()));
        if out.len() > 64 {
            return Err("a `style` attribute of more than 64 declarations is not read".to_owned());
        }
    }
    Ok(out)
}

/// The numbers of one transform function's argument list.
fn arguments(text: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for part in text.split([',', ' ', '\t', '\n', '\r']).filter(|p| !p.is_empty()) {
        if out.len() >= 6 {
            return Err("a transform function with more than six numbers is not read".to_owned());
        }
        out.push(svg::plain_number(part).ok_or_else(|| format!("`{}` is not a number of a transform", clip(part)))?);
    }
    Ok(out)
}

/// A `transform` attribute: its functions, the first applied last, as SVG composes them.
fn transform(text: &str) -> Result<Affine, String> {
    let mut out = Affine::IDENTITY;
    let mut rest = text.trim();
    let mut count = 0;
    while !rest.is_empty() {
        count += 1;
        if count > 16 {
            return Err("a transform of more than 16 functions is not read".to_owned());
        }
        let (name, after) = rest.split_once('(').ok_or_else(|| format!("`{}` is not a transform", clip(text)))?;
        let (inside, after) = after.split_once(')').ok_or_else(|| format!("`{}` is not a transform", clip(text)))?;
        let n = arguments(inside)?;
        let step = match (name.trim(), n.as_slice()) {
            ("matrix", [a, b, c, d, e, f]) => Affine::new([*a, *b, *c, *d, *e, *f]),
            ("translate", [x]) => Affine::translate((*x, 0.0)),
            ("translate", [x, y]) => Affine::translate((*x, *y)),
            ("scale", [s]) => Affine::scale(*s),
            ("scale", [x, y]) => Affine::scale_non_uniform(*x, *y),
            ("rotate", [a]) => Affine::rotate(a.to_radians()),
            ("rotate", [a, x, y]) => Affine::rotate_about(a.to_radians(), Point::new(*x, *y)),
            ("skewX", [a]) => Affine::skew(a.to_radians().tan(), 0.0),
            ("skewY", [a]) => Affine::skew(0.0, a.to_radians().tan()),
            (other, _) => return Err(format!("the transform `{}` with {} numbers is not read", clip(other.trim()), n.len())),
        };
        out *= step;
        rest = after.trim_start_matches([',', ' ', '\t', '\n', '\r']);
    }
    Ok(out)
}

/// Whether a transform is one the reader places parts with: finite, not too large, and leaving an area of a unit square.
fn fit_transform(t: Affine) -> Result<Affine, String> {
    let c = t.as_coeffs();
    let linear_ok = c.iter().take(4).all(|v| v.is_finite() && v.abs() <= MAX_SCALE);
    let moved_ok = c.iter().skip(4).all(|v| v.is_finite() && v.abs() <= MAX_SCALE * 100.0);
    if !(linear_ok && moved_ok) || t.determinant().abs() < MIN_AREA {
        return Err("a transform out of range, or one that flattens a part, is not read".to_owned());
    }
    Ok(t)
}

/// The scale of a transform that keeps shapes (a turn, a uniform scale and a move, a mirror allowed); `None` for one that stretches one way more.
fn uniform_scale(t: Affine) -> Option<f64> {
    let [a, b, c, d, _, _] = t.as_coeffs();
    let scale = t.determinant().abs().sqrt();
    let near = |x: f64, y: f64| (x - y).abs() <= SAME_SCALE * scale.max(1.0);
    ((near(a, d) && near(b, -c)) || (near(a, -d) && near(b, c))).then_some(scale)
}

/// The `x` and `y` of a label's line, where it says them: one number each.
fn point_of(numbers: &[(&str, &str)]) -> Result<(Option<f64>, Option<f64>), String> {
    let mut at = (None, None);
    for (name, value) in numbers {
        let n = length(value).ok_or_else(|| format!("`{name}=\"{}\"`: a label's line stands at one point", clip(value)))?;
        if *name == "x" {
            at.0 = Some(n);
        } else {
            at.1 = Some(n);
        }
    }
    Ok(at)
}

/// The number `name` of an element, `default` where it has none.
fn number_of(numbers: &[(&str, &str)], name: &str, default: Option<f64>) -> Result<f64, String> {
    match numbers.iter().find(|(n, _)| *n == name) {
        Some((_, value)) => length(value).ok_or_else(|| format!("`{name}=\"{}\"` is not a length the importer reads", clip(value))),
        None => default.ok_or_else(|| format!("`{name}` is missing")),
    }
}

/// The outline of a `path`, `rect`, `circle` or `ellipse` in its own units; `None` for one that draws nothing (a side or a radius of 0).
fn outline(tag: &str, numbers: &[(&str, &str)]) -> Result<Option<BezPath>, String> {
    let n = |name: &str, default: Option<f64>| number_of(numbers, name, default);
    let negative = |v: f64, name: &str| if v < 0.0 { Err(format!("a negative `{name}` is not read")) } else { Ok(v) };
    match tag {
        "path" => {
            let data = numbers.iter().find(|(name, _)| *name == "d").map(|(_, d)| *d).ok_or("a `path` has no `d`")?;
            let runs = svg::path_runs(data)?;
            Ok((!runs.is_empty()).then(|| path_of(&runs)))
        }
        "rect" => {
            let (x, y) = (n("x", Some(0.0))?, n("y", Some(0.0))?);
            let (w, h) = (negative(n("width", None)?, "width")?, negative(n("height", None)?, "height")?);
            let rx = numbers.iter().any(|(k, _)| *k == "rx").then(|| n("rx", None)).transpose()?;
            let ry = numbers.iter().any(|(k, _)| *k == "ry").then(|| n("ry", None)).transpose()?;
            let (rx, ry) = match (rx, ry) {
                (Some(a), Some(b)) => (a, b),
                (Some(a), None) | (None, Some(a)) => (a, a),
                (None, None) => (0.0, 0.0),
            };
            let (rx, ry) = (negative(rx, "rx")?.min(w / 2.0), negative(ry, "ry")?.min(h / 2.0));
            Ok((w > 0.0 && h > 0.0).then(|| rounded_rect(x, y, w, h, rx, ry)))
        }
        "circle" => {
            let r = negative(n("r", None)?, "r")?;
            let (cx, cy) = (n("cx", Some(0.0))?, n("cy", Some(0.0))?);
            Ok((r > 0.0).then(|| ellipse(cx, cy, r, r)))
        }
        _ => {
            let (rx, ry) = (negative(n("rx", None)?, "rx")?, negative(n("ry", None)?, "ry")?);
            let (cx, cy) = (n("cx", Some(0.0))?, n("cy", Some(0.0))?);
            Ok((rx > 0.0 && ry > 0.0).then(|| ellipse(cx, cy, rx, ry)))
        }
    }
}

/// The runs of path data as a path: a close where the data closed a run.
fn path_of(runs: &[(Run, bool)]) -> BezPath {
    let p = |pt: Pt| Point::new(pt.x, pt.y);
    let mut out = BezPath::new();
    for (run, closed) in runs {
        out.move_to(p(run.start));
        for seg in &run.segs {
            match *seg {
                Seg::Line(to) => out.line_to(p(to)),
                Seg::Quad(a, to) => out.quad_to(p(a), p(to)),
                Seg::Cubic(a, b, to) => out.curve_to(p(a), p(b), p(to)),
            }
        }
        if *closed {
            out.close_path();
        }
    }
    out
}

/// An ellipse of centre `(cx, cy)` and radii `rx`, `ry` as four cubic curves, from its right going down first, as SVG draws it.
fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> BezPath {
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let mut out = BezPath::new();
    out.move_to((cx + rx, cy));
    out.curve_to((cx + rx, cy + ky), (cx + kx, cy + ry), (cx, cy + ry));
    out.curve_to((cx - kx, cy + ry), (cx - rx, cy + ky), (cx - rx, cy));
    out.curve_to((cx - rx, cy - ky), (cx - kx, cy - ry), (cx, cy - ry));
    out.curve_to((cx + kx, cy - ry), (cx + rx, cy - ky), (cx + rx, cy));
    out.close_path();
    out
}

/// A rectangle whose corners are quarters of an ellipse of radii `rx`, `ry` (square corners for 0).
fn rounded_rect(x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64) -> BezPath {
    let mut out = BezPath::new();
    if rx <= 0.0 || ry <= 0.0 {
        out.move_to((x, y));
        out.line_to((x + w, y));
        out.line_to((x + w, y + h));
        out.line_to((x, y + h));
        out.close_path();
        return out;
    }
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let (r, b) = (x + w, y + h);
    out.move_to((x + rx, y));
    out.line_to((r - rx, y));
    out.curve_to((r - rx + kx, y), (r, y + ry - ky), (r, y + ry));
    out.line_to((r, b - ry));
    out.curve_to((r, b - ry + ky), (r - rx + kx, b), (r - rx, b));
    out.line_to((x + rx, b));
    out.curve_to((x + rx - kx, b), (x, b - ry + ky), (x, b - ry));
    out.line_to((x, y + ry));
    out.curve_to((x, y + ry - ky), (x + rx - kx, y), (x + rx, y));
    out.close_path();
    out
}

/// A run that ends exactly where it starts: its last point is the start where it is within a hair of it, and a line goes back where it is not.
fn close_run(run: &mut Run) {
    const HAIR: f64 = 1.0e-9;
    let start = run.start;
    let end = match run.segs.last_mut() {
        Some(Seg::Line(p) | Seg::Quad(_, p) | Seg::Cubic(_, _, p)) => p,
        None => return,
    };
    if (end.x - start.x).abs() <= HAIR && (end.y - start.y).abs() <= HAIR {
        *end = start;
    } else {
        run.segs.push(Seg::Line(start));
    }
}
