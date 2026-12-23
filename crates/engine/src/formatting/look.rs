//! What a shape's formatting cells resolve to, for the window's controls (`shape.formatting`), and the reading the format commands use to decide what
//! to write.
//!
//! **Read as the renderer reads** (`crates/render/src/cells/read.rs`): the value saved, found by inheritance; a shape
//! with no style link reads the root style's cell (the renderer's assumption); a theme marker, or a formula with no value saved anywhere on the way,
//! is worked out by `calc` running the cell's own formula on the sheet that asked, and a theme that cannot answer leaves the root style's cell.
//! So the controls show what the picture draws, and a run's face is read by
//! the renderer's own function (`face.rs`). `docs/commands/format.md`, "What `shape.formatting` reads", states the answers. A
//! weight and a size are points on paper (the cells hold inches on paper); `rounding` is in the page's drawing units, as the
//! cell holds it, and the command turns it into paper inches.

mod align;
mod case;
mod direction;
mod indent;
mod reader;
mod run_props;
mod unsaved_budget;
mod v_align;

pub use direction::Direction;

pub use indent::Indent;

pub use case::Case;
pub use v_align::VAlign;

pub use align::Align;

pub(crate) use case::SMALL_CAPS_BIT;
pub(crate) use reader::{Reader, Val};

pub(crate) use unsaved_budget::UnsavedBudget;

use run_props::RunProps;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_calc::{Budget, EvalCtx, EvalOptions, OperandMode};

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, ShapeRef, SheetRef, Text, TextPart};
use diacraft_fonts::FontDb;
use diacraft_render::limits::MAX_THEME_STEPS_PER_SHAPE;
use diacraft_render::with_face_reader;

use super::effects::{GradientLook, ShadowLook, fx_look};
use super::face::{Faces, query_fonts};
use super::fx_read::{EffectLooks, effect_looks};
use super::runs::{Kind, paragraph_rows, rows_in_range, rows_when_empty};
use super::sketch::{SketchHeld, SketchLook};
use super::text::{check_range, single, total_chars};
use super::theme_link::{ThemeLink, ThemedEffect, link_of};
use super::{Rgb, holds_words, leaf_below};
use crate::draw::{Problem, shown_parts};

/// The steps `calc` may spend on the formulas of the themed cells of one reading, which may be of every shape of a drawing (an `.odg` save) and has no clock: as many as a frame has for one shape. The
/// theme's own answers, which most themed cells are, have more beside them ([`Reader`]).
const THEME_STEPS: u64 = MAX_THEME_STEPS_PER_SHAPE;

/// The default text size of a run no cell sets: 12 points.
const DEFAULT_SIZE_INCHES: f64 = 1.0 / 6.0;

/// A shape's formatting, resolved: what the window's controls show. Sizes and weights in points on paper.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeLook {
    pub id: u32,
    /// The fill colour; `None` when the fill paints nothing (`FillPattern` 0).
    pub fill: Option<Rgb>,
    /// The line colour; `None` when the line is not drawn (`LinePattern` 0).
    pub line: Option<Rgb>,
    /// `LineWeight` in points.
    pub weight: f64,
    pub pattern: u32,
    pub begin_arrow: u32,
    pub end_arrow: u32,
    /// `BeginArrowSize` and `EndArrowSize`, 0 to 6 (2, medium, where a shape holds none: the root style's value).
    pub begin_arrow_size: u32,
    pub end_arrow_size: u32,
    /// The id of DiaCraft's dash style the line is drawn in, if it wears one (`line_styles`); `pattern` is then its stand-in.
    pub dash_style: Option<&'static str>,
    /// The ids of DiaCraft's line ends at the start and the finish of the line, where the end is one (`begin_arrow` is then 254).
    pub begin_marker: Option<&'static str>,
    pub end_marker: Option<&'static str>,
    /// `Rounding`, in the page's drawing units.
    pub rounding: f64,
    /// The face the first run is drawn in, named as the document or the theme gives it, and when no cell names one the family of the font database's
    /// default (`face.rs`). `None` only where a database with no face at all has no name to give.
    pub font: Option<String>,
    /// The first run's size, in points.
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: Rgb,
    pub align: Align,
    pub valign: VAlign,
    /// The first paragraph's `Bullet`: 0 for none, 1 to 7 a mark.
    pub bullet: u8,
    /// The first paragraph's `IndLeft`, in paper inches.
    pub ind_left: f64,
    /// How the first run's letters show: Change Case.
    pub case: Case,
    /// The first paragraph's reading direction (`Flags`).
    pub direction: Direction,
    /// Whether the text runs down the block (`TextDirection` 1).
    pub vertical: bool,
    /// The fill's and line's transparency, patterns, gradients and the shadow.
    pub fx: FxLook,
}

/// What the controls of transparency, patterns, gradients and shadows show of a shape (`shape.formatting`). Percentages are 0 to 100.
#[derive(Clone, Debug, PartialEq)]
pub struct FxLook {
    /// `FillPattern` as it reads: 0 none, 1 solid, 2 to 24 a hatch or stipple, 25 to 40 a gradient the old way, 254 a master.
    pub fill_pattern: u32,
    /// The fill's transparency in percent (`FillForegndTrans`).
    pub fill_transparency: f64,
    /// `FillBkgnd`: what lies between the marks of a pattern; none for a fill that is not one.
    pub fill_background: Option<Rgb>,
    pub line_transparency: f64,
    /// 0 round, 1 flat, 2 square.
    pub line_cap: u8,
    /// 0 to 4.
    pub compound: u8,
    /// The fill's gradient, when the fill paints one.
    pub gradient: Option<GradientLook>,
    pub line_gradient: Option<GradientLook>,
    /// The shadow the shape shows, when it shows one.
    pub shadow: Option<ShadowLook>,
    /// How that shadow follows the theme, when any cell of it does: what the Format Painter passes on as a link and not as constants.
    pub shadow_theme: Option<ThemeLink>,
    /// The hand-drawn sketch the shape shows, while it is active.
    pub sketch: Option<SketchLook>,
    /// The sketch cells the shape holds itself or through its master, which the Format Painter copies.
    pub sketch_held: SketchHeld,
    /// The `NameU` of the master the fill's pattern (254) and the line's pattern name by `USE`; `None` where the pattern is no master.
    pub fill_pattern_master: Option<String>,
    pub line_pattern_master: Option<String>,
    /// The reflection, glow, soft edges, bevel and 3-D rotation, each while it is active. Of a group they are the group's own, unlike every other field.
    pub effects: EffectLooks,
    /// How the cells of the glow, the reflection, the soft edges, the bevel and the sketch follow the theme, each effect that does, drawn or not.
    pub effect_themes: Vec<(ThemedEffect, ThemeLink)>,
}

/// What one `Paragraph` row says that the window's Paragraph group shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ParaProps {
    pub(super) align: Align,
    bullet: u8,
    /// Paper inches.
    ind_left: f64,
    pub(super) direction: Direction,
}

/// The words a look reads: the shape whose text they are (the shape itself, or a group that shows words of its own), its first run and its first paragraph.
struct Words<'a> {
    at: &'a ShapeRef,
    run: &'a RunProps,
    para: &'a ParaProps,
}

/// Which of the properties a range shows differ between the runs (or paragraphs) it touches. A property that differs has no one value to show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mixed {
    pub font: bool,
    pub size: bool,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: bool,
    pub align: bool,
    pub bullet: bool,
    pub case: bool,
    pub direction: bool,
}

/// A shape's formatting over a range of its characters: [`ShapeLook`] with the character properties of the **first** run the range touches, and
/// `mixed` saying which of them the range's runs do not share (the value in `look` is not the range's then).
#[derive(Clone, Debug, PartialEq)]
pub struct RangeLook {
    pub look: ShapeLook,
    pub mixed: Mixed,
}

impl Mixed {
    /// The names of the mixed properties, in the order of the reply: `font`, `size`, `bold`, `italic`, `underline`, `strike`, `color`, `align`, `bullet`,
    /// `case`, `direction`.
    pub fn names(self) -> Vec<&'static str> {
        let all = [
            ("font", self.font),
            ("size", self.size),
            ("bold", self.bold),
            ("italic", self.italic),
            ("underline", self.underline),
            ("strike", self.strike),
            ("color", self.color),
            ("align", self.align),
            ("bullet", self.bullet),
            ("case", self.case),
            ("direction", self.direction),
        ];
        all.into_iter().filter_map(|(name, mixed)| mixed.then_some(name)).collect()
    }

    /// Whether every property of a run is mixed already: no row read after this can change the answer.
    fn all_of_a_run(self) -> bool {
        self.font && self.size && self.bold && self.italic && self.underline && self.strike && self.color && self.case
    }
}

/// The state `calc`'s evaluator borrows for a reading: cached operands, which is all a themed cell's formula needs (it names no cell).
pub(crate) fn eval_ctx() -> EvalCtx {
    EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(THEME_STEPS))
}

/// A cell of a row of a section.
pub(crate) fn row_addr(section: &str, ix: u32, name: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::Ix(ix), name)
}

/// The text a shape shows: its own `Text`, or when it has none its master shape's.
pub(crate) fn text_of(res: &Resolver<'_>, at: &ShapeRef) -> Option<Arc<Text>> {
    let shape = res.shape(at)?;
    if let Some(own) = &shape.text {
        return Some(Arc::clone(own));
    }
    match res.master_step(at) {
        Ok(Some(step)) => res.shape(&step.shape).and_then(|m| m.text.clone()),
        _ => None,
    }
}

/// The first `Character` and `Paragraph` rows a text uses: those of its first `cp` and `pp` markers, else row 0.
pub(crate) fn first_rows(text: Option<&Text>) -> (u32, u32) {
    let first = |pick: fn(&TextPart) -> Option<u32>| text.and_then(|t| t.parts.iter().find_map(pick)).unwrap_or(0);
    (first(|p| if let TextPart::Cp(ix) = p { Some(*ix) } else { None }), first(|p| if let TextPart::Pp(ix) = p { Some(*ix) } else { None }))
}

/// The resolved formatting of the shapes `ids` of a page, in the order named: for a group, its first member with no members of its own,
/// and for the five effects beside the shadow the group itself. Shapes that are not on the page are refused. The font, size, style, colour
/// and alignment are the first run's and paragraph's.
pub fn look_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<ShapeLook>, Problem> {
    look_of_in(doc, page, ids, &query_fonts())
}

/// [`look_of`] with the font database the renderer draws in, which names the face of a run no cell gives one (`face.rs`).
pub fn look_of_in(doc: &Document, page: u32, ids: &[u32], fonts: &FontDb) -> Result<Vec<ShapeLook>, Problem> {
    let mut ctx = eval_ctx();
    let reader = Reader::new(doc, &mut ctx);
    with_face_reader(doc, |names| {
        let named = |at: &ShapeRef, run: u32| names.named_font(at, run);
        let faces = Faces::new(&named, fonts);
        let mut out = Vec::with_capacity(ids.len());
        // Where each shape named is, in one walk of the page, where a search for each walked the page from its top for each; the first one named that is missing is refused.
        let named = crate::draw::Named::of(doc, page, ids.iter().copied())?;
        for id in ids {
            let top = named.require(*id)?;
            // A group that shows words of its own answers for its words with its own text, for its look with its first member.
            let words_at = holds_words(doc, &top).then(|| top.clone());
            let own = top.clone();
            let at = leaf_below(doc, top);
            let words_at = words_at.unwrap_or_else(|| at.clone());
            let sheet = SheetRef::Shape(words_at.clone());
            let text = text_of(&reader.res, &words_at);
            let (run, para) = first_rows(text.as_deref());
            let words = Words { at: &words_at, run: &run_props(&reader, &faces, &words_at, run), para: &paragraph_props(&reader, &sheet, para) };
            out.push(look_at(&reader, *id, (&own, &at), page, &words));
        }
        Ok(out)
    })
}

/// The cells of the `Character` row `run` of a shape, as the renderer reads them. The face is the one the renderer sets the run in.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the style bits are clamped to 0 to 255")]
pub(super) fn run_props(r: &Reader<'_, '_>, faces: &Faces<'_>, at: &ShapeRef, run: u32) -> RunProps {
    crate::tally::core::row_read(Kind::Run);
    let sheet = &SheetRef::Shape(at.clone());
    let in_run = |name: &str| row_addr("Character", run, name);
    RunProps {
        font: faces.font_of(at, run),
        size: r.num(sheet, &in_run("Size"), DEFAULT_SIZE_INCHES) * 72.0,
        style: r.num(sheet, &in_run("Style"), 0.0).clamp(0.0, 255.0) as u32,
        strike: r.num(sheet, &in_run("Strikethru"), 0.0) != 0.0,
        color: r.colour(sheet, &in_run("Color")).unwrap_or(Rgb(0, 0, 0)),
        case: Case::from_cells(r.num(sheet, &in_run("Case"), 0.0), r.num(sheet, &in_run("Style"), 0.0).clamp(0.0, 255.0) as u32),
    }
}

/// The cells of the `Paragraph` row `para` of a shape (a missing `HorzAlign` is centred).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the bullet number is clamped to 0 to 255")]
pub(super) fn paragraph_props(r: &Reader<'_, '_>, sheet: &SheetRef, para: u32) -> ParaProps {
    crate::tally::core::row_read(Kind::Paragraph);
    let cell = |name: &str, default: f64| r.num(sheet, &row_addr("Paragraph", para, name), default);
    ParaProps {
        align: Align::from_cell(cell("HorzAlign", 1.0)),
        bullet: cell("Bullet", 0.0).clamp(0.0, 255.0).round() as u8,
        ind_left: cell("IndLeft", 0.0),
        direction: Direction::from_cell(cell("Flags", 0.0)),
    }
}

/// The look of the shape `id`: its cells are read at `at` (a group's first member), its effects beside the shadow at `own`, the shape itself.
#[expect(clippy::cast_possible_truncation, reason = "a text direction cell is rounded to a whole number")]
fn look_at(r: &Reader<'_, '_>, id: u32, (own, at): (&ShapeRef, &ShapeRef), page: u32, words: &Words<'_>) -> ShapeLook {
    let sheet = SheetRef::Shape(at.clone());
    let direct = CellAddr::direct;
    let number = |name: &str, default: f64| r.num(&sheet, &direct(name), default);
    let text_sheet = SheetRef::Shape(words.at.clone());
    let text_number = |name: &str, default: f64| r.num(&text_sheet, &direct(name), default);
    let (run, para) = (words.run, words.para);
    let fill_pattern = pattern_shown(number("FillPattern", 0.0));
    let line_pattern = pattern_shown(number("LinePattern", 0.0));
    ShapeLook {
        id,
        fill: (fill_pattern != 0.0).then(|| r.colour(&sheet, &direct("FillForegnd")).unwrap_or(Rgb(255, 255, 255))),
        line: (line_pattern != 0.0).then(|| r.colour(&sheet, &direct("LineColor")).unwrap_or(Rgb(0, 0, 0))),
        weight: number("LineWeight", 0.01) * 72.0,
        pattern: whole(line_pattern),
        begin_arrow: whole(number("BeginArrow", 0.0)),
        end_arrow: whole(number("EndArrow", 0.0)),
        begin_arrow_size: whole(number("BeginArrowSize", 2.0)),
        end_arrow_size: whole(number("EndArrowSize", 2.0)),
        dash_style: crate::line_styles::dash_of(&r.res, &sheet, line_pattern).map(|s| s.id),
        begin_marker: crate::line_styles::marker_of(r.doc(), &r.res, &sheet, "BeginArrow").map(|d| d.id),
        end_marker: crate::line_styles::marker_of(r.doc(), &r.res, &sheet, "EndArrow").map(|d| d.id),
        rounding: number("Rounding", 0.0),
        font: run.font.clone(),
        size: run.size,
        bold: run.style & 1 != 0,
        italic: run.style & 2 != 0,
        underline: run.style & 4 != 0,
        strike: run.strike,
        color: run.color,
        align: para.align,
        valign: VAlign::from_cell(text_number("VerticalAlign", 1.0)),
        bullet: para.bullet,
        ind_left: para.ind_left,
        case: run.case,
        direction: para.direction,
        vertical: text_number("TextDirection", 0.0).round() as i64 == 1,
        fx: FxLook {
            effects: effect_looks(r, own),
            effect_themes: effect_links(r, &SheetRef::Shape(own.clone()), &sheet),
            ..fx_look(r, &sheet, page)
        },
    }
}

/// How the cells of the reflection, the glow, the soft edges, the bevel and the sketch follow the theme, each effect that does. The first four are read where
/// they are written, on the shape named itself; the sketch is read with the rest of the look, a group's first member.
fn effect_links(r: &Reader<'_, '_>, own: &SheetRef, leaf: &SheetRef) -> Vec<(ThemedEffect, ThemeLink)> {
    [
        (ThemedEffect::Glow, own),
        (ThemedEffect::Reflection, own),
        (ThemedEffect::SoftEdges, own),
        (ThemedEffect::Bevel, own),
        (ThemedEffect::Sketch, leaf),
    ]
    .into_iter()
    .filter_map(|(effect, sheet)| link_of(r, sheet, effect).map(|link| (effect, link)))
    .collect()
}

/// The rows of `Character` and of `Paragraph` the characters `start..end` of a text are in: the runs the range touches, with a
/// point read as the one character it stands after (the first character, at the start of the text), which is the run typing there joins;
/// the paragraphs `text.format` takes for `align`, each in the row in force at its end ([`paragraph_rows`]). A text with no
/// characters has the rows its first characters would join.
pub(super) fn rows_of_range(own: &[TextPart], start: usize, end: usize, total: usize) -> (Vec<u32>, Vec<u32>) {
    if total == 0 {
        let (run, para) = rows_when_empty(own);
        return (vec![run], vec![para]);
    }
    let (from, to) = if start < end {
        (start, end)
    } else {
        let home = start.saturating_sub(1);
        (home, home.saturating_add(1))
    };
    let runs = rows_in_range(own, Kind::Run, from, to);
    let mut seen = HashSet::new();
    let paragraphs = paragraph_rows(own, start, end, usize::MAX).into_iter().filter(|row| seen.insert(*row)).collect();
    (runs, paragraphs)
}

/// The formatting of the characters `start..end` of the one shape `ids` names: the shape's own cells as [`look_of`] gives
/// them and, for the character properties and the paragraph's alignment, the state of the runs and paragraphs the range touches, each property one
/// value or [`Mixed`]. The offsets are checked as `text.format` checks them, and a range is of one shape that is not a group. **Cost:** one pass over
/// the text's parts that stops where the range ends, one read of each distinct row the range touches (and none after every property is mixed).
pub fn look_of_range(doc: &Document, page: u32, ids: &[u32], start: usize, end: usize) -> Result<RangeLook, Problem> {
    look_of_range_in(doc, page, ids, start, end, &query_fonts())
}

/// [`look_of_range`] with the font database the renderer draws in (`face.rs`).
pub fn look_of_range_in(doc: &Document, page: u32, ids: &[u32], start: usize, end: usize, fonts: &FontDb) -> Result<RangeLook, Problem> {
    let at = single(doc, page, ids)?;
    // The characters the shape shows: its own text, or its master's when it holds none.
    let shown = shown_parts(doc, &at);
    let own: &[TextPart] = &shown;
    let total = total_chars(own);
    check_range(start, end, total)?;
    let (run_rows, para_rows) = rows_of_range(own, start, end, total);
    let mut ctx = eval_ctx();
    let reader = Reader::new(doc, &mut ctx);
    let sheet = SheetRef::Shape(at.clone());
    with_face_reader(doc, |names| {
        let named = |shape: &ShapeRef, run: u32| names.named_font(shape, run);
        let faces = Faces::new(&named, fonts);
        let mut mixed = Mixed::default();
        let mut runs = run_rows.iter();
        let first = run_props(&reader, &faces, &at, runs.next().copied().unwrap_or(0));
        for row in runs {
            if mixed.all_of_a_run() {
                break;
            }
            first.compare(&run_props(&reader, &faces, &at, *row), &mut mixed);
        }
        let mut paragraphs = para_rows.iter();
        let para = paragraph_props(&reader, &sheet, paragraphs.next().copied().unwrap_or(0));
        for row in paragraphs {
            if mixed.align && mixed.bullet && mixed.direction {
                break;
            }
            let other = paragraph_props(&reader, &sheet, *row);
            mixed.align |= other.align != para.align;
            mixed.bullet |= (other.bullet == 0) != (para.bullet == 0);
            mixed.direction |= other.direction != para.direction;
        }
        let id = ids.first().copied().unwrap_or(0);
        Ok(RangeLook { look: look_at(&reader, id, (&at, &at), page, &Words { at: &at, run: &first, para: &para }), mixed })
    })
}

/// A cell's number as a whole number: 0 for one that is negative or not a number.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked from 0 to u32::MAX before rounding")]
fn whole(n: f64) -> u32 {
    if n.is_finite() && (0.0..=f64::from(u32::MAX)).contains(&n) { n.round() as u32 } else { 0 }
}

/// The number of a pattern cell (`LinePattern`, `FillPattern`) as the controls show it. **A fraction is drawn solid** (the line is solid; the fill paints the foreground),
/// so it reads 1, and is not rounded to the pattern beside it (2.5 was shown as pattern 3 and 0.4 as none, where the picture is a solid line). Any other
/// number is the cell's.
pub(super) fn pattern_shown(n: f64) -> f64 {
    if n.is_finite() && n.fract() != 0.0 { 1.0 } else { n }
}
