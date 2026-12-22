//! The part of SVG the icon importer reads: one outline icon of a pinned set, as runs of lines and Bezier curves.
//!
//! It is a closed subset: [`parse`] says what is read, and refuses everything else in words. The input is hostile: its size, its XML nodes, its runs
//! and rows and the size of every number are capped before anything is built, and no input makes the reader panic, loop or recurse.

mod builder;
mod path_data;
mod pen;
mod pt;
mod seg;

pub use builder::{MARGIN, MAX_ROWS, MAX_RUNS};
pub use pt::Pt;
pub use seg::Seg;

use builder::Builder;
use path_data::PathData;

/// The most bytes of one icon file.
pub const MAX_SVG_BYTES: usize = 16 * 1024;
/// The most XML nodes of one icon file.
const MAX_XML_NODES: u32 = 512;
/// The longest text of one number.
const MAX_NUMBER_BYTES: usize = 32;
/// The largest magnitude of a coordinate, a radius or a number of the view box, in the units of the view box.
const MAX_COORD: f64 = 10_000.0;
/// Two points this close are one.
const SAME: f64 = 1.0e-9;

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
/// What stands over a set's list of icons in the generated data, for both kinds of set. The engine's tests alone read the list.
pub(super) const LIST_HEAD: &str =
    "/// The icons of the pinned list, in its order.\n#[cfg_attr(not(test), expect(dead_code, reason = \"read by the icon data's tests\"))]\n";

/// A subpath that draws something: where it starts and the pieces from there, at least one.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub start: Pt,
    pub segs: Vec<Seg>,
}

/// One icon, read.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    /// The view box's width and height, in its units.
    pub width: f64,
    pub height: f64,
    /// The width of the stroke, in the same units.
    pub stroke: f64,
    /// What the file's metadata comment says its category is, when it says one.
    pub category: Option<String>,
    /// The runs in the order of the file, their points as shares of the view box.
    pub runs: Vec<Run>,
}

/// The view box a file's `viewBox` gives.
#[derive(Clone, Copy)]
struct ViewBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Reads one icon file. The error says in words what is wrong, with no path.
///
/// It reads an `svg` element drawn with a round stroke and no fill, and `path` elements that hold nothing but their data. No other element,
/// attribute, transform, style, clip, fill, `use`, text, DTD or processing instruction is read, because none of them could be turned into geometry
/// without saying something the file does not say. The path data is the SVG grammar (all the commands, with implicit repeats). Elliptical arcs become
/// cubic Beziers, which a resize of any proportion carries exactly.
///
/// One fill is read: a `path` filled with the stroke's own colour (`fill="currentColor"`) whose whole outline, control points included, fits in a
/// square as wide as the stroke. Its round stroke covers its inside, so the outline alone draws what the file draws (a dot).
pub fn parse(bytes: &[u8]) -> Result<Outline, String> {
    if bytes.len() > MAX_SVG_BYTES {
        return Err(format!("the file is too large ({} bytes, at most {MAX_SVG_BYTES})", bytes.len()));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "the file is not UTF-8 XML".to_owned())?;
    let options = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: MAX_XML_NODES, ..roxmltree::ParsingOptions::default() };
    let xml = roxmltree::Document::parse_with_options(text, options).map_err(|e| format!("not XML the importer reads: {e}"))?;
    let mut category = None;
    for node in xml.descendants() {
        if node.is_pi() {
            return Err("a processing instruction is not read".to_owned());
        }
        if node.is_comment() && category.is_none() {
            category = node.text().and_then(category_of);
        }
    }
    let root = xml.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NAMESPACE) {
        return Err("the root element is not an SVG `svg` element".to_owned());
    }
    let (view, stroke) = root_attributes(root)?;
    let mut builder = Builder::default();
    for child in root.children() {
        if child.is_element() {
            path_element(child, &mut builder, stroke)?;
        } else if child.is_text() && child.text().is_some_and(|t| !t.trim().is_empty()) {
            return Err("text between the elements is not read".to_owned());
        }
    }
    let runs = builder.finish(view)?;
    Ok(Outline { width: view.width, height: view.height, stroke, category, runs })
}

/// The `category:` line of a metadata comment.
fn category_of(comment: &str) -> Option<String> {
    comment.lines().find_map(|line| {
        let line = line.trim();
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case("category").then(|| value.trim().to_owned())
    })
}

/// The view box and the stroke width of the root element, whose attributes say an outline drawn with a round stroke and no fill.
fn root_attributes(root: roxmltree::Node<'_, '_>) -> Result<(ViewBox, f64), String> {
    let mut view = None;
    let mut stroke_width = None;
    let (mut fill, mut stroke, mut cap, mut join) = (None, None, None, None);
    for attribute in root.attributes() {
        if attribute.namespace().is_some() {
            return Err(format!("unsupported attribute `{}` on `svg`", clip(attribute.name())));
        }
        let value = attribute.value();
        match attribute.name() {
            "viewBox" => view = Some(view_box(value)?),
            "width" | "height" => {
                positive(value, attribute.name())?;
            }
            "stroke-width" => stroke_width = Some(positive(value, "stroke-width")?),
            "fill" => fill = Some(value),
            "stroke" => stroke = Some(value),
            "stroke-linecap" => cap = Some(value),
            "stroke-linejoin" => join = Some(value),
            other => return Err(format!("unsupported attribute `{}` on `svg`", clip(other))),
        }
    }
    for (name, got, want) in
        [("fill", fill, "none"), ("stroke", stroke, "currentColor"), ("stroke-linecap", cap, "round"), ("stroke-linejoin", join, "round")]
    {
        if got != Some(want) {
            return Err(format!("`{name}` must be `{want}`: the importer reads outline icons only"));
        }
    }
    let view = view.ok_or("`svg` has no `viewBox`")?;
    let stroke_width = stroke_width.ok_or("`svg` has no `stroke-width`")?;
    if stroke_width > view.width.min(view.height) {
        return Err("`stroke-width` is wider than the view box".to_owned());
    }
    Ok((view, stroke_width))
}

fn view_box(text: &str) -> Result<ViewBox, String> {
    let mut numbers = [0.0_f64; 4];
    let mut count = 0;
    for part in text.split([' ', '\t', '\r', '\n', ',']).filter(|p| !p.is_empty()) {
        let slot = numbers.get_mut(count).ok_or("`viewBox` has more than four numbers")?;
        *slot = decimal(part).ok_or("`viewBox` has a number the importer does not read")?;
        count += 1;
    }
    let [x, y, width, height] = numbers;
    if count != 4 || width <= 0.0 || height <= 0.0 {
        return Err("`viewBox` needs four numbers with a width and a height above 0".to_owned());
    }
    Ok(ViewBox { x, y, width, height })
}

/// A number above 0 in a plain attribute.
fn positive(text: &str, name: &str) -> Result<f64, String> {
    match decimal(text.trim()) {
        Some(n) if n > 0.0 => Ok(n),
        _ => Err(format!("`{name}` must be a number above 0")),
    }
}

/// A finite number of at most [`MAX_COORD`] written as the SVG grammar writes one (no `inf`, `nan` or hexadecimal).
fn decimal(text: &str) -> Option<f64> {
    if text.is_empty() || text.len() > MAX_NUMBER_BYTES || !text.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b)) {
        return None;
    }
    let n: f64 = text.parse().ok()?;
    (n.is_finite() && n.abs() <= MAX_COORD).then_some(n)
}

/// A name of the file as an error shows it: short, and with no control characters.
fn clip(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(40).collect()
}

/// Whether the whole of `data` is path data the reader reads, within the budgets of one icon. The export check asks it to tell a path's coordinates
/// from words.
pub fn is_path_data(data: &str) -> bool {
    data.len() <= MAX_SVG_BYTES && PathData::new(data).draw(&mut Builder::default()).is_ok()
}

/// The runs of one `d` attribute in the units of the file (y down), each with whether a close ended it, within the budgets of one path: the reader of
/// filled sets ([`super::filled`]) places them itself. A subpath that draws nothing is left out, as here.
pub(super) fn path_runs(data: &str) -> Result<Vec<(Run, bool)>, String> {
    let mut builder = Builder::default();
    PathData::new(data).draw(&mut builder)?;
    Ok(builder.runs.into_iter().zip(builder.closed).collect())
}

/// A finite number of at most [`MAX_COORD`], as the SVG grammar writes one: the reader of filled sets reads its attributes with it.
pub(super) fn plain_number(text: &str) -> Option<f64> {
    decimal(text)
}

/// Reads one child element of the root, which must be a `path` holding nothing but `d`, and a fill of the stroke's colour where the stroke covers the
/// fill (`stroke` is the stroke's width in the units of the view box).
fn path_element(node: roxmltree::Node<'_, '_>, builder: &mut Builder, stroke: f64) -> Result<(), String> {
    let tag = node.tag_name();
    if tag.name() != "path" || tag.namespace() != Some(SVG_NAMESPACE) {
        return Err(format!("unsupported element `{}`: only `path` is read", clip(tag.name())));
    }
    if node.children().any(|c| c.is_element() || (c.is_text() && c.text().is_some_and(|t| !t.trim().is_empty()))) {
        return Err("a `path` with content is not read".to_owned());
    }
    let mut data = None;
    let mut filled = false;
    for attribute in node.attributes() {
        let plain = attribute.namespace().is_none();
        if plain && attribute.name() == "fill" && attribute.value() == "currentColor" {
            filled = true;
            continue;
        }
        if !plain || attribute.name() != "d" {
            return Err(format!("unsupported attribute `{}` on `path`", clip(attribute.name())));
        }
        data = Some(attribute.value());
    }
    let first = builder.runs.len();
    PathData::new(data.ok_or("a `path` has no `d`")?).draw(builder)?;
    if filled && !covered(builder.runs.get(first..).unwrap_or_default(), stroke) {
        return Err("a filled `path` is read only when its stroke covers it: its outline fits in a square as wide as the stroke".to_owned());
    }
    Ok(())
}

/// Whether the box of `runs`, with every control point, is no wider and no taller than `stroke`: then a round stroke of that width along the outline
/// covers every point inside it, since no point inside a shape is farther from its outline than half the shorter side of its box.
fn covered(runs: &[Run], stroke: f64) -> bool {
    let points = runs.iter().flat_map(|run| std::iter::once(run.start).chain(run.segs.iter().flat_map(|seg| seg.points().into_iter().flatten())));
    let (mut low, mut high) = (Pt::new(f64::INFINITY, f64::INFINITY), Pt::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
    for p in points {
        low = Pt::new(low.x.min(p.x), low.y.min(p.y));
        high = Pt::new(high.x.max(p.x), high.y.max(p.y));
    }
    !runs.is_empty() && high.x - low.x <= stroke && high.y - low.y <= stroke
}
