//! Text elements as labels. A `text` element and its `tspan`s become runs of one look each; a run that gives itself a position starts a
//! piece, and pieces set one below another at the same x become the lines of one label. A piece set anywhere else becomes a label of its
//! own. The letters keep the font's own spacing, so a label stays one that can be typed in.

mod ask;
mod gathered;

use diacraft_container::xml::{El, Node};
use kurbo::{Affine, Point, Rect, Vec2};

use super::error::{Feature, NoteKind, ReadError};
use super::geometry::Frame;
use super::paint::Target;
use super::scene::{Alt, Colour, GroupItem, Ink, Item, Letters, Run, TextItem, TextLine};
use super::style::{Anchor, Baseline, PaintSpec, Style};
use super::values::lengths;
use super::walk::{Context, Placed, Walker};
use ask::Ask;
use gathered::Gathered;

/// The most positions one list of an `x`, `y`, `dx` or `dy` attribute may hold.
const MAX_POSITIONS: usize = 100_000;
/// The line height of a label of one line, in sizes (`SpLine` -1.2).
pub(super) const LINE: f64 = 1.2;

/// A run as the walk finds it, in user units.
struct Found {
    text: String,
    style: Style,
}

/// Runs that start at one position.
struct Piece {
    ask: Ask,
    runs: Vec<Found>,
}

/// A block of lines being put together, in the element's user units.
struct Block {
    x: f64,
    y: f64,
    anchor: Anchor,
    lines: Vec<(f64, Vec<Found>)>,
    letters: Option<(f64, bool)>,
}

impl<'t> Walker<'t> {
    /// The `text` element `placed` as labels.
    pub(super) fn text(&mut self, placed: &Placed<'t>, out: &mut Vec<Item>) -> Result<(), ReadError> {
        let mut gathered = Gathered { after_space: true, ..Gathered::default() };
        self.gather(placed.el, &placed.context, Ask::default(), &mut gathered)?;
        let mut pieces = gathered.pieces;
        trim_end(&mut pieces);
        // Looked for once, however many labels the element makes.
        let alt = self.alt(placed.el);
        let mut labels = Vec::new();
        for block in blocks(pieces) {
            if let Some(label) = self.label(placed, block, &alt)? {
                labels.push(Item::Text(Box::new(label)));
            }
        }
        if labels.len() > 1 {
            self.made()?;
            out.push(Item::Group(Box::new(GroupItem { items: labels, alt })));
        } else {
            out.append(&mut labels);
        }
        Ok(())
    }

    /// The positions `el` asks for its first letters.
    fn ask(&mut self, el: &El, frame: Frame) -> Result<Ask, ReadError> {
        let bad = || ReadError::Malformed { element: "text", what: "an unreadable position" };
        let list = |name: &str, m| match el.attr(name) {
            None => Ok(None),
            Some(v) => lengths(v, m, MAX_POSITIONS).ok_or_else(bad).map(Some),
        };
        let x = list("x", frame.x())?;
        let y = list("y", frame.y())?;
        let dx = list("dx", frame.x())?;
        let dy = list("dy", frame.y())?;
        if [&x, &y, &dx, &dy].into_iter().flatten().any(|l| l.len() > 1) {
            self.note(NoteKind::LetterPositions);
        }
        if let Some(turns) = el.attr("rotate")
            && turns.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|w| !w.is_empty()).any(|w| w.parse::<f64>() != Ok(0.0))
        {
            self.refuse(Feature::TurnedLetters);
        }
        let first = |l: &Option<Vec<f64>>| l.as_ref().and_then(|l| l.first().copied());
        Ok(Ask { x: first(&x), y: first(&y), dx: first(&dx), dy: first(&dy), last: x.as_ref().and_then(|l| Some((*l.last()?, l.len() > 1))) })
    }

    /// The text of `el` and of the spans in it.
    fn gather(&mut self, el: &'t El, context: &Context, outer: Ask, gathered: &mut Gathered) -> Result<(), ReadError> {
        let frame = context.frame_of(&context.style);
        gathered.pending = outer.then(self.ask(el, frame)?);
        for node in &el.children {
            match node {
                Node::Text(t) | Node::CData(t) => {
                    let text = spaced(t, context.style.preserve_space, &mut gathered.after_space);
                    self.text_chars += text.chars().count() as u64;
                    if self.text_chars > self.limits.max_text_chars as u64 {
                        return Err(ReadError::TooLarge { what: "characters of text", limit: self.limits.max_text_chars as u64 });
                    }
                    if !text.is_empty() {
                        gathered.runs_met = gathered.runs_met.saturating_add(1);
                    }
                    if context.style.visible {
                        gathered.push(text, &context.style);
                    }
                }
                Node::El(child) => self.span(child, context, gathered)?,
                Node::Comment(_) | Node::Pi { .. } => {}
            }
        }
        Ok(())
    }

    /// An element inside a text element.
    fn span(&mut self, el: &'t El, context: &Context, gathered: &mut Gathered) -> Result<(), ReadError> {
        self.walked.take(super::xml::read_cost(el))?;
        let mark = self.scope.declare(el)?;
        let name = self.scope.svg_name(el);
        let read = match name {
            Some("tspan" | "a") => {
                self.enter()?;
                self.path.push(el);
                let read = self.span_in(el, context, gathered);
                self.path.pop();
                self.leave();
                read
            }
            Some("textPath") => {
                self.refuse(Feature::TextPath);
                Ok(())
            }
            Some("tref") => {
                self.refuse(Feature::BrokenReference);
                Ok(())
            }
            Some("animate" | "set") => {
                self.note(NoteKind::AnimationIgnored);
                Ok(())
            }
            _ => Ok(()),
        };
        self.scope.leave(mark);
        read
    }

    fn span_in(&mut self, el: &'t El, context: &Context, gathered: &mut Gathered) -> Result<(), ReadError> {
        let (style, own) = self.style_of(el, context)?;
        if own.hidden || !self.effects_allowed(&own) {
            return Ok(());
        }
        if own.clip.is_some() {
            self.refuse(Feature::ClipPath);
        }
        let inner = Context { style, ..context.clone() };
        let (pending, runs_met) = (gathered.pending, gathered.runs_met);
        self.gather(el, &inner, pending, gathered)?;
        // The positions of a span are its letters': one with none leaves what was asked before it for the letters after it.
        if gathered.runs_met == runs_met {
            gathered.pending = pending;
        }
        Ok(())
    }

    /// The colour of a run, and whether it shows at all.
    fn run_colour(&mut self, style: &Style, map: Affine, frame: Frame) -> Result<Option<Colour>, ReadError> {
        let target = |alpha| Target { style, box_: Rect::new(0.0, 0.0, 1.0, 1.0), to_px: map, frame, alpha };
        let fill = self.servers().ink(&style.fill, &target(style.fill_opacity * style.opacity))?;
        let lined = style.stroke != PaintSpec::None && style.stroke_width > 0.0;
        let ink = match fill {
            Some(ink) => {
                if lined {
                    self.note(NoteKind::TextOutline);
                }
                Some(ink)
            }
            None if lined => {
                self.note(NoteKind::TextOutline);
                self.servers().ink(&style.stroke, &target(style.stroke_opacity * style.opacity))?
            }
            None => None,
        };
        match ink {
            Some(Ink::Solid(c)) => Ok(Some(c)),
            Some(Ink::Linear { .. } | Ink::Radial { .. }) => {
                self.refuse(Feature::Gradient);
                Ok(None)
            }
            None => Ok(None),
        }
    }

    /// One block of lines as a label of the element's `alt` text, or `None` when nothing of it shows.
    fn label(&mut self, placed: &Placed<'t>, block: Block, alt: &Alt) -> Result<Option<TextItem>, ReadError> {
        let map = placed.context.map;
        let [a, b, ..] = map.as_coeffs();
        let across = Vec2::new(a, b).hypot();
        // The letters are scaled by the drawing's own transforms, and by the lengths' scale of a stretched drawing, not by its stretch.
        let own = self.unstretched(map);
        let [oa, ob, oc, od, ..] = own.as_coeffs();
        let wide = Vec2::new(oa, ob).hypot();
        if !(across > 0.0 && wide > 0.0) {
            return Ok(None);
        }
        // The height a letter keeps: what the transform makes of the y axis, measured square to the x axis.
        let high = own.determinant().abs() / wide;
        let skew = (oa * oc + ob * od).abs() > 0.01 * wide * Vec2::new(oc, od).hypot();
        if (wide - high).abs() > 0.01 * high.max(wide) || skew || map.determinant() < 0.0 {
            self.note(NoteKind::TextTransform);
        }
        let down = high * self.stretch.lengths;
        let first = block.lines.first().and_then(|l| l.1.first()).map(|r| r.style.clone());
        let Some(first) = first else { return Ok(None) };
        let drop = baseline_drop(first.baseline) * first.font_size;
        if first.baseline != Baseline::Alphabetic {
            self.note(NoteKind::Baseline);
        }
        if first.vertical {
            self.refuse(Feature::VerticalText);
        }
        let frame = placed.context.frame;
        let mut lines = Vec::new();
        for (y, found) in block.lines {
            let mut runs = Vec::new();
            for run in found {
                let s = &run.style;
                if s.spaced {
                    self.note(NoteKind::TextSpacing);
                }
                let Some(colour) = self.run_colour(s, map, frame)? else { continue };
                if s.font_size * down <= 0.0 {
                    continue;
                }
                runs.push(Run {
                    text: run.text,
                    family: s.family.clone(),
                    size: s.font_size * down,
                    bold: s.weight >= 600,
                    italic: s.italic,
                    underline: s.underline,
                    strike: s.strike,
                    colour,
                });
            }
            if !runs.is_empty() {
                lines.push(TextLine { runs, below: (y - block.y) * down });
            }
        }
        if lines.iter().all(|l| l.runs.iter().all(|r| r.text.trim().is_empty())) {
            return Ok(None);
        }
        // The first line that shows is the label's origin.
        let shift = lines.first().map_or(0.0, |l| l.below);
        for line in &mut lines {
            line.below -= shift;
        }
        // Down the letters is a quarter turn on from their x axis, and the other way round when the map mirrors them.
        let down_side = if map.determinant() < 0.0 { -1.0 } else { 1.0 };
        let origin = map * Point::new(block.x, block.y + drop) + Vec2::new(-b, a) / across * (down_side * shift);
        Self::within_reach(&[origin], "text")?;
        let axes = Walker::axes(map);
        let unit = axes.x / across;
        let letters = block.letters.map(|(x, several)| Letters { end: (map * Point::new(x, block.y)).to_vec2().dot(unit), several });
        self.made()?;
        let label =
            TextItem { lines, anchor: block.anchor, origin, axes, right_to_left: first.right_to_left, letters, measured: None, alt: alt.clone() };
        // Its letters' size and its lines' places are held to the same reach as a shape's points.
        let covered = bounds(&label);
        Self::within_reach(&[Point::new(covered.x0, covered.y0), Point::new(covered.x1, covered.y1)], "text")?;
        Ok(Some(label))
    }
}

/// The white space of `text` as the element keeps it: every tab and line break a space, and (unless the space is preserved) runs of them
/// one, with none at the start.
fn spaced(text: &str, preserve: bool, after_space: &mut bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let c = if matches!(c, '\t' | '\n' | '\r') { ' ' } else { c };
        if c.is_control() {
            continue;
        }
        if c == ' ' && !preserve && *after_space {
            continue;
        }
        *after_space = c == ' ';
        out.push(c);
    }
    out
}

/// How wide a letter is likely to be, in sizes. It only places the next piece and sizes the box of a label, which the layout then sets with
/// the face's own widths.
fn advance(c: char, mono: bool) -> f64 {
    use unicode_width::UnicodeWidthChar as _;
    match c.width() {
        Some(0) => 0.0,
        Some(2) => 1.05,
        _ if mono => 0.62,
        _ if "iIjl.,:;|!'`".contains(c) => 0.33,
        _ if "fjrt()[]{}- /\\\"".contains(c) => 0.42,
        _ if "mwMW@%".contains(c) => 0.98,
        _ if c.is_uppercase() => 0.76,
        _ if c.is_ascii() => 0.6,
        _ => 0.68,
    }
}

/// The likely width of `text` at `size`.
pub(super) fn width(text: &str, size: f64, bold: bool, family: Option<&str>) -> f64 {
    let mono = family.is_some_and(|f| {
        let f = f.to_ascii_lowercase();
        ["mono", "courier", "consol", "typewriter"].iter().any(|m| f.contains(m))
    });
    text.chars().map(|c| advance(c, mono)).sum::<f64>() * size * if bold { 1.08 } else { 1.0 }
}

/// The width of a line of runs.
pub(super) fn line_width(line: &TextLine) -> f64 {
    line.runs.iter().map(|r| width(&r.text, r.size, r.bold, r.family.as_deref())).sum()
}

/// The size of a line: its largest run's.
pub(super) fn line_size(line: &TextLine) -> f64 {
    line.runs.iter().map(|r| r.size).fold(0.0, f64::max)
}

/// The box a label is likely to cover, in viewport pixels.
pub(super) fn bounds(t: &TextItem) -> Rect {
    let size = t.lines.iter().map(line_size).fold(0.0, f64::max);
    let wide = t.lines.iter().map(line_width).fold(0.0, f64::max);
    let below = t.lines.last().map_or(0.0, |l| l.below);
    let x = t.axes.x / t.axes.x.hypot().max(f64::MIN_POSITIVE);
    let down = Vec2::new(-x.y, x.x) * if t.axes.mirrored { -1.0 } else { 1.0 };
    let start = match t.anchor {
        Anchor::Start => 0.0,
        Anchor::Middle => -wide / 2.0,
        Anchor::End => -wide,
    };
    let corners = [(start, -size), (start + wide, -size), (start + wide, below + size * 0.3), (start, below + size * 0.3)];
    corners
        .into_iter()
        .map(|(a, d)| t.origin + x * a + down * d)
        .fold(None, |r: Option<Rect>, p| Some(r.map_or(Rect::from_points(p, p), |r| r.union_pt(p))))
        .unwrap_or(Rect::ZERO)
}

/// How far down from the y of a run its baseline is, in sizes.
fn baseline_drop(baseline: Baseline) -> f64 {
    match baseline {
        Baseline::Alphabetic => 0.0,
        Baseline::Middle => 0.3,
        Baseline::Central => 0.35,
        Baseline::Hanging => 0.8,
        Baseline::Bottom => -0.2,
    }
}

/// Pieces set at the same x, one below another, are the lines of one block.
fn blocks(pieces: Vec<Piece>) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    for piece in pieces {
        let anchor = piece.runs.first().map_or(Anchor::Start, |r| r.style.anchor);
        let size = piece.runs.iter().map(|r| r.style.font_size).fold(0.0, f64::max);
        let px = piece.ask.x.unwrap_or(x) + piece.ask.dx.unwrap_or(0.0);
        let py = piece.ask.y.unwrap_or(y) + piece.ask.dy.unwrap_or(0.0);
        x = px + piece.runs.iter().map(|r| width(&r.text, r.style.font_size, r.style.weight >= 600, r.style.family.as_deref())).sum::<f64>();
        y = py;
        let joins = out.last().is_some_and(|b| {
            let last = b.lines.last().map_or(b.y, |l| l.0);
            piece.ask.x.is_some() && (px - b.x).abs() < 0.01 * size.max(1.0) && b.anchor == anchor && py - last >= 0.5 * size && size > 0.0
        });
        match out.last_mut() {
            Some(block) if joins => block.lines.push((py, piece.runs)),
            _ => out.push(Block { x: px, y: py, anchor, lines: vec![(py, piece.runs)], letters: piece.ask.last }),
        }
    }
    out
}

/// Takes the white space off the end of the last run, where the space is not preserved.
fn trim_end(pieces: &mut Vec<Piece>) {
    while let Some(piece) = pieces.last_mut() {
        while let Some(run) = piece.runs.last_mut() {
            if run.style.preserve_space {
                return;
            }
            let kept = run.text.trim_end_matches(' ').len();
            run.text.truncate(kept);
            if run.text.is_empty() {
                piece.runs.pop();
            } else {
                return;
            }
        }
        pieces.pop();
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/text/tests.rs"]
mod tests;
