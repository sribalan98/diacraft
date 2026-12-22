//! A label as a text shape, the form of the engine's text box: no fill and no line of its own, a text block that is the whole shape with no
//! margins, and the box placed so that the first baseline lies where the SVG put it (a line's baseline is three quarters down its height).

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Sheet, Text, TextPart, Value, root_text};
use kurbo::{Affine, Point, Vec2};

use super::cells::colour;
use super::{Builder, Built, Pose, ROOT_LINKS, turn};
use crate::read::error::ReadError;
use crate::read::scene::{Run, TextItem};
use crate::read::style::Anchor;
use crate::read::text::{LINE, line_size, line_width};
use crate::read::values::PX_PER_IN;

/// How much room past the likely width of its widest line a box is given, so that the face's own widths never wrap it.
const ROOM: f64 = 1.15;

/// The rows of a text section: each look once, in the order first met.
struct Rows<K> {
    keys: Vec<K>,
}

/// What makes one `Character` row differ from another.
#[derive(PartialEq)]
struct CharKey {
    family: Option<std::rc::Rc<str>>,
    size: u64,
    style: u8,
    strike: bool,
    colour: [u8; 3],
    trans: u64,
}

/// What makes one `Paragraph` row differ from another.
#[derive(PartialEq)]
struct ParaKey {
    align: u8,
    right_to_left: bool,
    spacing: u64,
}

impl<K: PartialEq> Rows<K> {
    fn row(&mut self, key: K) -> u32 {
        let at = self.keys.iter().position(|k| *k == key).unwrap_or_else(|| {
            self.keys.push(key);
            self.keys.len() - 1
        });
        u32::try_from(at).unwrap_or(u32::MAX)
    }
}

impl Builder<'_> {
    /// A label as a text shape.
    pub(super) fn label(&mut self, item: TextItem) -> Result<Built, ReadError> {
        let id = self.id()?;
        let angle = turn(item.axes);
        let scale = item.measured.map_or(1.0, |m| m.scale);
        let sizes: Vec<f64> = item.lines.iter().map(|l| line_size(l) / PX_PER_IN).collect();
        let below: Vec<f64> = item.lines.iter().map(|l| l.below / scale).collect();
        // The heights are the letters', on paper; the box is the drawing's.
        let lines = heights(&sizes, &below);
        let height: f64 = lines.iter().map(|l| l.0).sum::<f64>() * scale;
        let size = sizes.iter().copied().fold(0.0, f64::max);
        let widest = item.lines.iter().map(|l| line_width(l) / PX_PER_IN).fold(0.0, f64::max);
        let mut width = widest * ROOM + 0.5 * size;
        if let Some(letters) = item.letters.filter(|l| l.several && item.anchor == Anchor::Start) {
            let unit = item.axes.x / item.axes.x.hypot().max(f64::MIN_POSITIVE);
            let reach = (letters.end - item.origin.to_vec2().dot(unit)) / PX_PER_IN;
            width = width.max(reach + 1.25 * size);
        }
        if let Some(measured) = item.measured {
            width = measured.width / PX_PER_IN;
        }
        // Where the anchor is on the box: the start of a right-to-left line is its right side.
        let side = match (item.anchor, item.right_to_left) {
            (Anchor::Middle, _) => 0.5,
            (Anchor::Start, false) | (Anchor::End, true) => 0.0,
            (Anchor::End, false) | (Anchor::Start, true) => 1.0,
        };
        let first = lines.first().map_or(0.0, |l| l.0) * scale;
        let anchor_in_box = Vec2::new(side * width, height - 0.75 * first);
        let middle = Vec2::new(width / 2.0, height / 2.0);
        let origin: Point = self.to_page * item.origin;
        let pin = origin + (Affine::rotate(angle) * (middle - anchor_in_box).to_point()).to_vec2();
        let pose = Pose { width, height, pin, angle };
        let mut sheet = Sheet { links: ROOT_LINKS, ..Sheet::default() };
        self.frame(&mut sheet, pose);
        block_cells(self, &mut sheet, width, height);
        if item.measured.is_some() {
            keep_lines(self, &mut sheet, width, side);
        }
        sheet.sections.push(Arc::new(box_path()));
        let align = match item.anchor {
            Anchor::Start => 0,
            Anchor::Middle => 1,
            Anchor::End => 2,
        };
        let mut chars: Rows<CharKey> = Rows { keys: Vec::new() };
        let mut paragraphs: Rows<ParaKey> = Rows { keys: Vec::new() };
        let runs: Vec<Vec<(u32, &str)>> =
            item.lines.iter().map(|l| l.runs.iter().map(|r| (chars.row(char_key(r)), r.text.as_str())).collect()).collect();
        let named: Vec<u32> = lines
            .iter()
            .map(|(_, spacing)| paragraphs.row(ParaKey { align, right_to_left: item.right_to_left, spacing: spacing.to_bits() }))
            .collect();
        let text = Text { parts: parts(&runs, &named, chars.keys.len() > 1, paragraphs.keys.len() > 1), ..Text::default() };
        sheet.sections.push(Arc::new(character_section(&chars.keys)));
        sheet.sections.push(Arc::new(paragraph_section(&paragraphs.keys)));
        let mut shape = Builder::finish(id, sheet, &item.alt);
        shape.text = Some(Arc::new(text));
        Ok(Built { shape, corners: pose.corners() })
    }
}

fn char_key(run: &Run) -> CharKey {
    CharKey {
        family: run.family.clone(),
        size: (run.size / PX_PER_IN).to_bits(),
        style: u8::from(run.bold) | u8::from(run.italic) << 1 | u8::from(run.underline) << 2,
        strike: run.strike,
        colour: [run.colour.rgb.r, run.colour.rgb.g, run.colour.rgb.b],
        trans: run.colour.trans.to_bits(),
    }
}

/// The height of each line, and the spacing each paragraph states: a label of one line takes the engine's default; lines the same
/// distance apart state it, and others the height that puts the baseline where it belongs.
fn heights(sizes: &[f64], below: &[f64]) -> Vec<(f64, f64)> {
    let deltas: Vec<f64> = below.windows(2).filter_map(|w| Some((w.get(1)? - w.first()?) / PX_PER_IN)).collect();
    let first = sizes.first().copied().unwrap_or(0.0) * LINE;
    let Some(&step) = deltas.first() else { return vec![(first, -LINE)] };
    if deltas.iter().all(|d| (d - step).abs() < 1.0e-6) {
        return sizes.iter().map(|_| (step, step)).collect();
    }
    let mut out = vec![(first, -LINE)];
    let mut before = first;
    for (size, delta) in sizes.iter().skip(1).zip(deltas) {
        let height = (delta - 0.25 * before) / 0.75;
        let height = if height > 0.0 { height } else { size * LINE };
        out.push((height, height));
        before = height;
    }
    out
}

/// A cell of the text block, a share of the shape or of the block.
fn block_cells(builder: &mut Builder<'_>, sheet: &mut Sheet, width: f64, height: f64) {
    let m = &mut builder.cells;
    let cells = [
        ("TxtPinX", m.formula("Width*0.5", width * 0.5)),
        ("TxtPinY", m.formula("Height*0.5", height * 0.5)),
        ("TxtLocPinX", m.formula("TxtWidth*0.5", width * 0.5)),
        ("TxtLocPinY", m.formula("TxtHeight*0.5", height * 0.5)),
        ("TxtWidth", m.formula("Width*1", width)),
        ("TxtHeight", m.formula("Height*1", height)),
        ("TxtAngle", Cell::number(0.0)),
    ];
    for (name, cell) in cells {
        sheet.cells.put(name, cell);
    }
    for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        sheet.cells.put(name, Cell::inches(0.0));
    }
    for name in
        ["VerticalAlign", "TextBkgnd", "FillPattern", "LinePattern", "ShdwPattern", "FillGradientEnabled", "LineGradientEnabled", "ResizeMode"]
    {
        sheet.cells.put(name, Cell::number(0.0));
    }
}

/// Makes the text block of a label whose width is measured never narrower than its text, in whatever face it is set and however it is edited, so that no line of it is broken: the block grows from
/// the side of the box its lines are held to, `side` a share of the width.
fn keep_lines(builder: &mut Builder<'_>, sheet: &mut Sheet, width: f64, side: f64) {
    let (pin, own) = match side {
        s if s > 0.75 => ("Width*1", "TxtWidth*1"),
        s if s > 0.25 => ("Width*0.5", "TxtWidth*0.5"),
        _ => ("Width*0", "TxtWidth*0"),
    };
    let m = &mut builder.cells;
    let cells = [
        ("TxtPinX", m.formula(pin, width * side)),
        ("TxtLocPinX", m.formula(own, width * side)),
        ("TxtWidth", m.formula("MAX(Width*1,TEXTWIDTH(TheText))", width)),
    ];
    for (name, cell) in cells {
        sheet.cells.put(name, cell);
    }
}

/// The path of the box, which takes a fill or a line when one is chosen.
fn box_path() -> Section {
    let mut section = Section::new("Geometry", Some(0));
    for (name, value) in [("NoFill", 0.0), ("NoLine", 0.0), ("NoShow", 0.0), ("NoSnap", 0.0)] {
        section.cells.put(name, Cell::number(value));
    }
    for (ix, (kind, x, y)) in
        (1u32..).zip([("RelMoveTo", 0.0, 0.0), ("RelLineTo", 1.0, 0.0), ("RelLineTo", 1.0, 1.0), ("RelLineTo", 0.0, 1.0), ("RelLineTo", 0.0, 0.0)])
    {
        section.rows.push(Row::indexed(ix, Some(kind), vec![("X", Cell::number(x)), ("Y", Cell::number(y))]));
    }
    section
}

/// A row of a text section. A row after the first also holds every cell the root style states for the section, as the engine's rows do.
fn text_row(ix: u32, section: &str, own: Vec<(&str, Cell)>) -> Arc<diacraft_doc::Row> {
    let rest: Vec<(&str, Cell)> = root_text::CELLS
        .iter()
        .filter(|c| ix > 0 && c.section == Some(section) && !own.iter().any(|(name, _)| *name == c.name))
        .map(|c| (c.name, Cell::constant(Value::from_text(c.value))))
        .collect();
    Row::indexed(ix, None, own.into_iter().chain(rest).collect())
}

fn character_section(keys: &[CharKey]) -> Section {
    let mut section = Section::new("Character", None);
    for (ix, k) in (0u32..).zip(keys) {
        let size = Cell::number(f64::from_bits(k.size)).with_unit("PT");
        let rgb = diacraft_color::Rgba { r: k.colour[0], g: k.colour[1], b: k.colour[2], a: 255 };
        let mut cells = vec![
            ("Size", size),
            ("Style", Cell::number(f64::from(k.style))),
            ("Color", colour(rgb)),
            ("ColorTrans", Cell::number(f64::from_bits(k.trans))),
            ("Strikethru", Cell::number(if k.strike { 1.0 } else { 0.0 })),
        ];
        if let Some(family) = &k.family {
            cells.push(("Font", Cell::text_constant(family)));
        }
        section.rows.push(text_row(ix, "Character", cells));
    }
    section
}

fn paragraph_section(keys: &[ParaKey]) -> Section {
    let mut section = Section::new("Paragraph", None);
    for (ix, k) in (0u32..).zip(keys) {
        let spacing = f64::from_bits(k.spacing);
        let spacing = if spacing < 0.0 { Cell::number(spacing) } else { Cell::inches(spacing) };
        let mut cells = vec![("HorzAlign", Cell::number(f64::from(k.align))), ("SpLine", spacing)];
        if k.right_to_left {
            cells.push(("Flags", Cell::number(1.0)));
        }
        section.rows.push(text_row(ix, "Paragraph", cells));
    }
    section
}

/// The parts of the text: the runs of each line, a line feed between lines, and the markers that name the rows where there is more than
/// one.
fn parts(runs: &[Vec<(u32, &str)>], paragraphs: &[u32], many_chars: bool, many_paragraphs: bool) -> Vec<TextPart> {
    let mut out = Vec::new();
    let mut buffer = String::new();
    let (mut char_at, mut para_at) = (None, None);
    let flush = |buffer: &mut String, out: &mut Vec<TextPart>| {
        if !buffer.is_empty() {
            out.push(TextPart::Chars(Arc::from(std::mem::take(buffer).as_str())));
        }
    };
    for (i, (line, paragraph)) in runs.iter().zip(paragraphs).enumerate() {
        if i > 0 {
            buffer.push('\n');
        }
        for (k, (character, text)) in line.iter().enumerate() {
            if many_chars && char_at != Some(*character) {
                flush(&mut buffer, &mut out);
                out.push(TextPart::Cp(*character));
                char_at = Some(*character);
            }
            if k == 0 && many_paragraphs && para_at != Some(*paragraph) {
                flush(&mut buffer, &mut out);
                out.push(TextPart::Pp(*paragraph));
                para_at = Some(*paragraph);
            }
            buffer.push_str(text);
        }
    }
    flush(&mut buffer, &mut out);
    out
}
