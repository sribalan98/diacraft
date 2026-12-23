//! Formatting: `shape.format`, `text.format`, `shape.formatting` and `text.settings`.
//!
//! The commands check their parameters and turn them into the types of [`crate::formatting`], which writes the cells. Lengths on the command
//! follow the other editing commands: paper inches, turned into the page's drawing units at the edge (only `rounding` is one; a weight and a size are
//! in points on paper, and the cells hold them as inches on paper whatever the page's scale).

pub(super) mod effects;
pub(super) mod next_shape;
pub(super) mod shape_effects;
mod text_format;
mod validate;

use diacraft_doc::round6;
use serde_json::{Value, json};

use super::effects::{CAPS, COMPOUNDS};
use super::params::{
    known_keys, optional_bool, optional_colour, optional_number, optional_range, optional_whole, page_scale, required_ids, target_page,
};
use super::{CommandSpec, always, has_document, optional_text};
use crate::Session;
use crate::error::{Result, bad, shown};
use crate::formatting::{
    BulletSize, LineSpacing, MAX_TAB_STOPS, RangeLook, Rgb, ShapeFormat, ShapeLook, TabAlign, TabSlots, TabStop, TextFormat, TextSettings,
    format_shapes, format_text, look_of, look_of_range,
};
use crate::line_styles::{dash_style, end_design};
use crate::undo_label;
use validate::{
    optional_design, optional_paint, optional_pattern, optional_pattern_master, optional_percent, optional_text_paint, optional_up_to, optional_word,
};

/// The most a weight may be, in points: past any line a page holds.
const MAX_WEIGHT_POINTS: f64 = 1_000.0;
/// The most a corner radius may be, in paper inches.
const MAX_ROUNDING_INCHES: f64 = 100.0;
/// The highest line pattern and line end numbers that are drawn by a number alone (254 names a master).
const MAX_LINE_PATTERN: u32 = 23;
const MAX_LINE_END: u32 = 45;
/// The largest size class of a line end (`BeginArrowSize`, `EndArrowSize`: 0 to 6).
const MAX_ARROW_SIZE: u32 = 6;

/// What a property holds in a reply when the runs of the range differ in it.
const MIXED: &str = "mixed";

#[expect(clippy::too_many_lines, reason = "command table")]
pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.format",
            "Format Shapes",
            ["Home", "Shape"],
            None,
            "ids: array of whole numbers, the shapes to format (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is \
             listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a member with LockFromGroupFormat is \
             passed over by a format given to its group; page: whole number, optional. The id of the page (default: the first page holding all the shapes); fill: \
             text, optional. The fill as a colour #RRGGBB, none, a colour of the page's theme as theme:accent2, or default. A theme colour may have a shade as \
             theme:accent2:40 lighter or theme:accent2:-25 darker, from -100 to 100, and the names are light, dark, background, accent1 to accent6 and variant1 to \
             variant7. It follows the theme when it changes, and default hands the fill to the theme (see theme.colors); line: text, optional. The line as a colour \
             #RRGGBB, none, a theme colour as for fill, or default; weight: number, optional, the thickness of the line in points on the paper, more than 0 and at \
             most 1000; pattern: whole number, optional. The line pattern from 0 (no line) to 23; begin_arrow: whole number, optional, the line end at the start of \
             the line from 0 (none) to 45; end_arrow: whole number, optional. The line end at the end of the line from 0 (none) to 45; begin_arrow_size: whole \
             number, optional. How big the line end at the start is, from 0 (very small) to 6 (colossal), 2 being medium; end_arrow_size: whole number, optional. \
             How big the line end at the end is, from 0 (very small) to 6 (colossal), 2 being medium; begin_marker: text, optional. One of DiaCraft's line ends at \
             the start of the line by its id (see shape.line_styles), not with begin_arrow; end_marker: text, optional. One of DiaCraft's line ends at the finish \
             of the line by its id, not with end_arrow; dash_style: text, optional, one of DiaCraft's dash styles by its id (see shape.line_styles), not with \
             pattern; rounding: number, optional. The radius that rounds the corners in inches, from 0 to 100; fill_transparency: number, optional. How see-through \
             the fill is, from 0 (opaque) to 100 (clear) percent, on half-percent steps (with a gradient on, the same on every stop); line_transparency: number, \
             optional. How see-through the line is, from 0 to 100 percent; fill_pattern: whole number, optional, the fill pattern from 1 (solid) to 24 (hatches and \
             stipples, the gradients are set by shape.gradient), which turns a gradient off; fill_background: text, optional. The colour between the marks of a \
             pattern as #RRGGBB; fill_pattern_master: text, optional. The id or the name of a built-in fill pattern master (stencil.list says pattern fill), which \
             is copied into the drawing and named by FillPattern as USE with the value 254. It turns a gradient off, and is not given with fill_pattern; \
             line_pattern_master: text, optional. The id or the name of a built-in line pattern master (stencil.list says pattern line), which is copied into the \
             drawing and named by LinePattern as USE with the value 254, not with pattern or dash_style; line_cap: text, optional. How the ends of the line finish: \
             round, flat or square; compound: text, optional. The compound line: single, double, thick_thin, thin_thick or triple",
            has_document,
            shape_format
        ),
        cmd!(
            "text.format",
            "Format Text",
            ["Home", "Font"],
            None,
            "ids: array of whole numbers, the shapes whose text to format (a group is formatted through the shapes inside it, and its own words with them when it shows any, as \
             an org chart position does). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes \
             is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; page: whole number, optional. The id of the page \
             (default: the first page holding all the shapes); start: whole number, optional, and with end. It formats only the characters from start up to end of the one shape \
             named (a shape, or a group that shows words of its own). They are counted in characters from 0, not counting its fields, and it keeps its runs and fields. A start \
             equal to end is a point, which formats no character; end: whole number, optional, see start; font: text, optional. The name of the face; size: number, optional, \
             the size in points, more than 0 and at most 1000; bold: boolean, optional; italic: boolean, optional; underline: boolean, optional; strike: boolean, optional; \
             color: text, optional. The colour of the text as #RRGGBB, a colour of the page's theme as theme:accent2 (with a shade as theme:accent2:40, as for shape.format's \
             fill), or default, which hands the colour to the theme; align: text, optional. How the lines of the paragraphs sit: left, center, right, justify (every line but \
             the last of a paragraph fills the margins) or distributed (every line fills them, the last too); valign: text, optional. Where the text sits in its block: top, \
             middle or bottom; bullet: whole number, optional. The bullet of the paragraphs: 0 for none and 1 to 7 for the marks of the table. A paragraph with no indent is \
             also given the hanging form a bulleted paragraph has, `IndLeft` 0.25 and `IndFirst` -0.25 inch, and a bullet taken off takes that away again; indent: text, \
             optional, increase or decrease. The left indent of each paragraph moves to the next multiple of a quarter inch, up or down, and not below 0; case: text, optional. \
             How the letters show (Change Case): normal, all_caps, initial_caps or small_caps (the text itself is not changed, only how it shows); direction: text, optional. \
             The reading direction of the paragraphs: ltr or rtl; vertical: boolean, optional, true to run the text down the block (`TextDirection` 1) and false to run it \
             across; position: text, optional. Where the characters sit against the baseline (`Pos`): normal, superscript or subscript; language: text, optional. The language \
             of the characters (`LangID`) as a language tag such as en-US or fr-FR, written in its canonical case, or x-none for no language, which is never checked, marked or \
             corrected. A shape with no text is given the language on its row 0 so that text typed there takes it. A range splits the runs it starts or ends in, each run made \
             keeping the other cells of the run it came from; no_proofing: boolean, optional, true for Do not check spelling and false to clear it (`NoProofing`). It is one \
             cell of each shape named, written as a local cell and never on its runs, so with start and end it is the shape's; transparency: number, optional. How see-through \
             the colour of the text is (`ColorTrans`), from 0 (opaque) to 100 (clear) percent; scale: number, optional, how wide the characters are (`FontScale`), from 1 to 600 \
             percent of their width, 100 being normal; spacing: number, optional. The space added between letters (`Letterspace`) in points, from -1584 (condensed) to 1584 \
             (expanded), 0 being normal; ind_left: number, optional. The indent of every line of the paragraphs from the left margin (`IndLeft`) in inches on the paper, from \
             -100 to 100, not with indent; ind_right: number, optional. The indent from the right margin (`IndRight`) in inches on the paper, from -100 to 100; ind_first: \
             number, optional. The indent of the first line from ind_left (`IndFirst`) in inches on the paper, negative for a hanging indent, from -100 to 100; space_before: \
             number, optional. The space before each paragraph but the first (`SpBefore`) in points, from 0 to 7200; space_after: number, optional, the space after each \
             paragraph but the last (`SpAfter`) in points, from 0 to 7200; line_spacing: number, optional. The space between lines as a percentage of the largest size on the \
             line (`SpLine` negative), more than 0 and at most 1000, 120 being normal, not with line_height; line_height: number, optional. An exact space between lines in \
             points (`SpLine` positive), more than 0 and at most 7200; bullet_chars: text, optional. The characters of a custom bullet (`BulletStr`), at most 32, which stand \
             for the mark of bullet, and empty for the mark; bullet_size: number, optional. The size of the bullet as a percentage of the paragraph's first character \
             (`BulletFontSize` negative), more than 0 and at most 1000, not with bullet_points; bullet_points: number, optional. The size of the bullet in points \
             (`BulletFontSize` positive), more than 0 and at most 7200; text_position: number, optional. Where the text after a bullet starts, from the bullet's start \
             (`TextPosAfterBullet`), in inches on the paper, from 0 to 100; tabs: array, optional. The tab stops of the whole text with or without a range. They are objects of \
             position (inches on the paper from the edge of the block, from 0 to 100) and alignment (left, center, right or decimal, left when left out). There are at most 60 \
             and no place twice, and an empty array is for no stop. They replace the stops the text has, which are then one row that every paragraph names, and a group named \
             gives them to itself and to every shape inside it, at every depth; tabs_add: array, optional, not with tabs. These are stops each shape gains beside those its own \
             text has, with or without a range, as objects of position and alignment as tabs takes them, at most 60 and no place twice. A stop at a place a shape holds takes \
             that stop's place on it, and a shape that would then hold more than 60 refuses the command with nothing changed. For a group named its own stops and these are the \
             whole list of the group and of every shape inside it; tabs_slots: object, optional, not with tabs or tabs_add. It is the slot change the Text dialog's Tabs tab \
             makes (the slot law). Its from is the array of stops the dialog opened with and its to the array at OK, each as tabs takes it. The stops of each list are numbered \
             from the left in order of place, slot 1, slot 2 and so on. Every shape the call reaches (a group named and every shape inside it) takes to's stop in each slot \
             where to differs from from or has a stop from had not. It loses the stop of each slot past to's end that from had, and keeps its own stop in every other slot. Then \
             it holds its stops in order of place with one stop at a place (the stop written takes the place of one it kept there). A text with several rows ends with one row \
             as for tabs. A call with from and to alike changes nothing, and a row that names more than 60 stops refuses the command with nothing changed; default_tab: number, \
             optional. The distance between the default tab stops (`DefaultTabStop`) in inches on the paper, more than 0 and at most 100; margin_left: number, optional, the \
             left margin of the text block (`LeftMargin`) in points, from 0 to 7200; margin_right: number, optional. The right margin (`RightMargin`) in points, from 0 to 7200; \
             margin_top: number, optional, the top margin (`TopMargin`) in points, from 0 to 7200; margin_bottom: number, optional. The bottom margin (`BottomMargin`) in \
             points, from 0 to 7200; label: text, optional, the name of the undo step (default Format text, and the window's Text dialog gives Character Properties)",
            has_document,
            text_format
        ),
        cmd!(
            query "text.settings",
            "Show Text Settings",
            ["Home", "Font"],
            None,
            "ids: array of whole numbers, the shapes to describe (for a group, the first shape inside it, except the tab stops, which are the group's own); \
             page: whole number, optional. The id of the page (default: the first page holding all the shapes); \
             start: whole number, optional. The character whose run, paragraph and tab stops are read, counted from 0 as text.format counts them (default: the first)",
            has_document,
            text_settings
        ),
        cmd!(
            query "shape.line_styles",
            "Show Line Styles",
            ["Home", "Shape"],
            None,
            "none",
            always,
            shape_line_styles
        ),
        cmd!(
            query "shape.formatting",
            "Show Formatting",
            ["Home", "Font"],
            None,
            "ids: array of whole numbers, the shapes to describe (for a group, the first shape inside it, and for the text the \
             group's own words when it shows any); page: whole number, optional. The id of the page (default: the first page \
             holding all the shapes); start: whole number, optional, and with end. It describes the text of the one shape named \
             for the characters from start up to end, counted in characters from 0 and not counting its fields, as text.format \
             counts them. Each of font, size, bold, italic, underline, strike, color, align, bullet, case and direction is then \
             one value or the word mixed when the runs or paragraphs the range touches differ, and mixed lists those. A start \
             equal to end is a point: the run before it, the one typing there joins; end: whole number, optional, see start",
            has_document,
            shape_formatting
        ),
    ]
}

/// What DiaCraft's own line ends and dash styles are → [`crate::line_styles::list`].
fn shape_line_styles(_: &mut Session, _: &Value) -> Result<Value> {
    Ok(crate::line_styles::list())
}

/// Sets the fill and line cells of shapes → `{page, formatted}`: how many shapes were written to (a group counts the shapes inside it).
fn shape_format(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.format";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let format = shape_format_of(s, p, page, ID)?;
    if format == ShapeFormat::default() {
        return Err(bad(
            ID,
            "nothing to format: give at least one of fill, line, weight, pattern, begin_arrow, end_arrow, begin_arrow_size, end_arrow_size, begin_marker, end_marker, dash_style, rounding, fill_transparency, line_transparency, fill_pattern, fill_background, fill_pattern_master, line_pattern_master, line_cap or compound",
        ));
    }
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    let mut out = s.edit_if(undo_label::FORMAT_SHAPES, |doc| {
        let formatted = format_shapes(doc, page, &ids, &format).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "formatted": formatted }), formatted > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

/// What the keys of `shape.format` in `p` ask for (a key left out is left alone): checked, the line ends and dash styles found, and `rounding` turned into `page`'s drawing units. Shared by
/// `shape.format` and `document.next_format`, whose `cmd` the refusals name.
pub(super) fn shape_format_of(s: &Session, p: &Value, page: u32, cmd: &str) -> Result<ShapeFormat> {
    let mut format = ShapeFormat {
        fill: optional_paint(p, "fill", cmd)?,
        line: optional_paint(p, "line", cmd)?,
        pattern: optional_up_to(p, "pattern", MAX_LINE_PATTERN, cmd)?,
        begin_arrow: optional_up_to(p, "begin_arrow", MAX_LINE_END, cmd)?,
        end_arrow: optional_up_to(p, "end_arrow", MAX_LINE_END, cmd)?,
        begin_arrow_size: optional_up_to(p, "begin_arrow_size", MAX_ARROW_SIZE, cmd)?,
        end_arrow_size: optional_up_to(p, "end_arrow_size", MAX_ARROW_SIZE, cmd)?,
        fill_transparency: optional_percent(p, "fill_transparency", cmd)?,
        line_transparency: optional_percent(p, "line_transparency", cmd)?,
        fill_pattern: optional_pattern(p, cmd)?,
        fill_background: optional_colour(p, "fill_background", cmd)?,
        line_cap: optional_word(p, "line_cap", &CAPS, "round, flat or square", cmd)?,
        compound: optional_word(p, "compound", &COMPOUNDS, "single, double, thick_thin, thin_thick or triple", cmd)?,
        begin_marker: optional_design(p, "begin_marker", end_design, "line end", cmd)?,
        end_marker: optional_design(p, "end_marker", end_design, "line end", cmd)?,
        dash_style: optional_design(p, "dash_style", dash_style, "dash style", cmd)?,
        fill_pattern_master: optional_pattern_master(p, "fill_pattern_master", "fill", cmd)?,
        line_pattern_master: optional_pattern_master(p, "line_pattern_master", "line", cmd)?,
        ..ShapeFormat::default()
    };
    for (own, number, given) in [
        ("begin_marker", "begin_arrow", format.begin_marker.is_some() && format.begin_arrow.is_some()),
        ("end_marker", "end_arrow", format.end_marker.is_some() && format.end_arrow.is_some()),
        ("dash_style", "pattern", format.dash_style.is_some() && format.pattern.is_some()),
        ("fill_pattern_master", "fill_pattern", format.fill_pattern_master.is_some() && format.fill_pattern.is_some()),
        ("line_pattern_master", "pattern", format.line_pattern_master.is_some() && format.pattern.is_some()),
        ("line_pattern_master", "dash_style", format.line_pattern_master.is_some() && format.dash_style.is_some()),
    ] {
        if given {
            return Err(bad(cmd, format!("give `{own}` or `{number}`, not both")));
        }
    }
    if let Some(weight) = optional_number(p, "weight", cmd)? {
        if weight <= 0.0 || weight > MAX_WEIGHT_POINTS {
            return Err(bad(cmd, format!("`weight` must be more than 0 and at most {MAX_WEIGHT_POINTS} points")));
        }
        format.weight = Some(weight);
    }
    if let Some(rounding) = optional_number(p, "rounding", cmd)? {
        if !(0.0..=MAX_ROUNDING_INCHES).contains(&rounding) {
            return Err(bad(cmd, format!("`rounding` must be from 0 to {MAX_ROUNDING_INCHES} inches")));
        }
        // Rounding is a length of the drawing, in the page's units.
        let k = page_scale(s, page);
        format.rounding = Some(rounding * k);
    }
    Ok(format)
}

/// Sets the character, paragraph and block cells of the text of shapes, or of a range of the characters of one → `{page, formatted}`.
fn text_format(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.format";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let range = optional_range(p, ID)?;
    let mut format = text_format_of(p, ID)?;
    format.no_proofing = optional_bool(p, "no_proofing", ID)?;
    if format.is_empty() {
        return Err(bad(
            ID,
            "nothing to format: give at least one of font, size, bold, italic, underline, strike, color, align, valign, bullet, indent, case, direction, vertical, position, language, no_proofing, transparency, scale, spacing, ind_left, ind_right, ind_first, space_before, space_after, line_spacing, line_height, bullet_chars, bullet_size, bullet_points, text_position, tabs, tabs_add, tabs_slots, default_tab or a margin",
        ));
    }
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    // A range of a design container's heading is a range of its title member's text; the whole text of a design container is its members'.
    let ids = match (range, ids.as_slice()) {
        (Some(_), &[id]) => vec![super::container::text_shape(s, page, id)],
        _ => ids,
    };
    // The name of the step: the caller's (the Text dialog's OK sends Character Properties), else the command's own.
    let label = match optional_text(p, "label", ID)? {
        Some(given) => {
            diacraft_doc::check_text(given).map_err(|problem| bad(ID, format!("`label` {problem}")))?;
            given.to_owned()
        }
        None => undo_label::FORMAT_TEXT.to_owned(),
    };
    let mut out = s.edit_if(&label, |doc| {
        let formatted = format_text(doc, page, &ids, range, &format).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "formatted": formatted }), formatted > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

/// What the keys of `text.format` in `p` ask for (a key left out is left alone), checked. Shared by `text.format` and `document.next_format`, whose `cmd` the refusals name.
pub(super) fn text_format_of(p: &Value, cmd: &str) -> Result<TextFormat> {
    let align = text_format::align_of(p, cmd)?;
    let valign = text_format::valign_of(p, cmd)?;
    let bullet = text_format::bullet_of(p, cmd)?;
    let indent = text_format::indent_of(p, cmd)?;
    let case = text_format::case_of(p, cmd)?;
    let direction = text_format::direction_of(p, cmd)?;
    let position = text_format::position_of(p, cmd)?;
    let language = text_format::language_of(p, cmd)?;
    let (line, bullet_size) = text_format::spacing_of(p, cmd)?;
    let format = TextFormat {
        position,
        language,
        // Do not check spelling is `text.format`'s own key: `document.next_format` shares this reading and takes no `no_proofing`.
        no_proofing: None,
        transparency: optional_number(p, "transparency", cmd)?,
        scale: optional_number(p, "scale", cmd)?,
        spacing: optional_number(p, "spacing", cmd)?,
        ind_left: optional_number(p, "ind_left", cmd)?,
        ind_right: optional_number(p, "ind_right", cmd)?,
        ind_first: optional_number(p, "ind_first", cmd)?,
        space_before: optional_number(p, "space_before", cmd)?,
        space_after: optional_number(p, "space_after", cmd)?,
        line,
        bullet_chars: optional_text(p, "bullet_chars", cmd)?.map(str::to_owned),
        bullet_size,
        text_position: optional_number(p, "text_position", cmd)?,
        tabs: optional_stops(p, "tabs", cmd)?,
        tabs_add: optional_stops(p, "tabs_add", cmd)?,
        tabs_slots: optional_slots(p, cmd)?,
        default_tab: optional_number(p, "default_tab", cmd)?,
        margins: [
            optional_number(p, "margin_left", cmd)?,
            optional_number(p, "margin_right", cmd)?,
            optional_number(p, "margin_top", cmd)?,
            optional_number(p, "margin_bottom", cmd)?,
        ],
        font: optional_text(p, "font", cmd)?.map(str::to_owned),
        size: optional_number(p, "size", cmd)?,
        bold: optional_bool(p, "bold", cmd)?,
        italic: optional_bool(p, "italic", cmd)?,
        underline: optional_bool(p, "underline", cmd)?,
        strike: optional_bool(p, "strike", cmd)?,
        color: optional_text_paint(p, "color", cmd)?,
        align,
        valign,
        bullet,
        indent,
        case,
        direction,
        vertical: optional_bool(p, "vertical", cmd)?,
    };
    Ok(format)
}

/// One of two numbers that say the same thing two ways (a percentage, or points), made into `percent` or `points`; both is refused.
fn both_or_one<T>(p: &Value, (share, length): (&str, &str), percent: fn(f64) -> T, points: fn(f64) -> T, cmd: &str) -> Result<Option<T>> {
    match (optional_number(p, share, cmd)?, optional_number(p, length, cmd)?) {
        (Some(_), Some(_)) => Err(bad(cmd, format!("give `{share}` or `{length}`, not both"))),
        (Some(n), None) => Ok(Some(percent(n))),
        (None, Some(n)) => Ok(Some(points(n))),
        (None, None) => Ok(None),
    }
}

/// The tab stops `key` (`tabs` or `tabs_add`) gives: an array of at most 60 objects, each with a `position` and an `alignment` (left when left out).
fn optional_stops(p: &Value, key: &str, cmd: &str) -> Result<Option<Vec<TabStop>>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(list) => stops_of(list, key, cmd).map(Some),
    }
}

/// The stops `list` gives, `key` being the parameter that gave it: an array of at most 60 objects, each with a `position` and an `alignment`.
fn stops_of(list: &Value, key: &str, cmd: &str) -> Result<Vec<TabStop>> {
    let Value::Array(list) = list else {
        return Err(bad(cmd, format!("`{key}` must be an array of stops, each {{position, alignment}}")));
    };
    if list.len() > MAX_TAB_STOPS {
        return Err(bad(cmd, format!("`{key}` holds at most {MAX_TAB_STOPS} stops, not {}", list.len())));
    }
    let mut out = Vec::with_capacity(list.len());
    for stop in list {
        if let Some(map) = stop.as_object() {
            known_keys(map, &["position", "alignment"], format_args!("a stop of `{key}`"), "it takes position and alignment", cmd)?;
        }
        let Some(position) = stop.get("position").and_then(Value::as_f64).filter(|n| n.is_finite()) else {
            return Err(bad(cmd, format!("each stop of `{key}` must have a `position`, a number of inches")));
        };
        let align = match stop.get("alignment") {
            None | Some(Value::Null) => TabAlign::Left,
            Some(Value::String(word)) => TabAlign::from_word(word)
                .ok_or_else(|| bad(cmd, format!("the `alignment` of a stop must be left, center, right or decimal; not `{}`", shown(word))))?,
            Some(_) => return Err(bad(cmd, "the `alignment` of a stop must be left, center, right or decimal")),
        };
        out.push(TabStop { position, align });
    }
    Ok(out)
}

/// The slot change `tabs_slots` gives: an object with the stops the dialog opened with, `from`, and the stops at OK, `to`, each as `tabs` takes its list.
fn optional_slots(p: &Value, cmd: &str) -> Result<Option<TabSlots>> {
    let object = match p.get("tabs_slots") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(object)) => object,
        Some(_) => return Err(bad(cmd, "`tabs_slots` must be an object, {from, to}: the stops the dialog opened with and the stops at OK")),
    };
    known_keys(object, &["from", "to"], "`tabs_slots`", "it takes from and to", cmd)?;
    let side = |name: &str| match object.get(name) {
        None | Some(Value::Null) => Err(bad(cmd, format!("`tabs_slots` must have a `{name}`, an array of stops"))),
        Some(list) => stops_of(list, &format!("tabs_slots.{name}"), cmd),
    };
    Ok(Some(TabSlots { from: side("from")?, to: side("to")? }))
}

/// What the text of shapes holds for the boxes of the Text dialog that `shape.formatting` does not give → `{page, shapes: [{id, position, language,
/// transparency, scale, spacing, ind_left, ind_right, ind_first, space_before, space_after, line_spacing, line_height, bullet, bullet_chars, bullet_size,
/// bullet_points, text_position, tabs: [{position, alignment}], default_tab, margin_left, margin_right, margin_top, margin_bottom}]}`:
/// percentages, points and paper inches as `text.format` takes them; `line_spacing` or `line_height` is null, and `bullet_size` or `bullet_points`, as the
/// cell is a share or a length.
fn text_settings(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.settings";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let start = optional_whole(p, "start", ID)?.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
    let doc = s.document_or(ID)?;
    let all = crate::formatting::text_settings(doc, page, &ids, start).map_err(|problem| problem.into_engine(ID))?;
    let shapes: Vec<Value> = all.iter().map(settings_json).collect();
    Ok(json!({ "page": page, "shapes": shapes }))
}

fn settings_json(t: &TextSettings) -> Value {
    let (line_spacing, line_height) = match t.line {
        LineSpacing::Percent(n) => (json!(round6(n)), Value::Null),
        LineSpacing::Points(n) => (Value::Null, json!(round6(n))),
    };
    let (bullet_size, bullet_points) = match t.bullet_size {
        BulletSize::Percent(n) => (json!(round6(n)), Value::Null),
        BulletSize::Points(n) => (Value::Null, json!(round6(n))),
    };
    let tabs: Vec<Value> = t.tabs.iter().map(|stop| json!({ "position": round6(stop.position), "alignment": stop.align.word() })).collect();
    let [left, right, top, bottom] = t.margins.map(round6);
    json!({
        "id": t.id,
        "position": t.position.word(),
        "language": t.language,
        "transparency": round6(t.transparency),
        "scale": round6(t.scale),
        "spacing": round6(t.spacing),
        "ind_left": round6(t.ind_left),
        "ind_right": round6(t.ind_right),
        "ind_first": round6(t.ind_first),
        "space_before": round6(t.space_before),
        "space_after": round6(t.space_after),
        "line_spacing": line_spacing,
        "line_height": line_height,
        "bullet": t.bullet,
        "bullet_chars": t.bullet_chars,
        "bullet_size": bullet_size,
        "bullet_points": bullet_points,
        "text_position": round6(t.text_position),
        "tabs": tabs,
        "default_tab": round6(t.default_tab),
        "margin_left": left,
        "margin_right": right,
        "margin_top": top,
        "margin_bottom": bottom,
    })
}

/// A shape's resolved formatting as the reply holds it.
pub(super) fn look_json(look: &ShapeLook, k: f64) -> Value {
    let paint = |c: Option<Rgb>| c.map_or_else(|| "none".to_owned(), Rgb::hex);
    let mut out = json!({
        "id": look.id,
        "fill": paint(look.fill),
        "line": paint(look.line),
        "weight": round6(look.weight),
        "pattern": look.pattern,
        "begin_arrow": look.begin_arrow,
        "end_arrow": look.end_arrow,
        "begin_arrow_size": look.begin_arrow_size,
        "end_arrow_size": look.end_arrow_size,
        "rounding": round6(look.rounding / k),
        "font": look.font,
        "size": round6(look.size),
        "bold": look.bold,
        "italic": look.italic,
        "underline": look.underline,
        "strike": look.strike,
        "color": look.color.hex(),
        "align": look.align.word(),
        "valign": look.valign.word(),
        "bullet": look.bullet,
        "ind_left": round6(look.ind_left),
        "case": look.case.word(),
        "direction": look.direction.word(),
        "vertical": look.vertical,
    });
    if let Some(map) = out.as_object_mut() {
        for (key, value) in super::effects::fx_json(&look.fx) {
            map.insert(key.to_owned(), value);
        }
        // DiaCraft's own styles are named only where a shape wears one.
        for (key, worn) in [("dash_style", look.dash_style), ("begin_marker", look.begin_marker), ("end_marker", look.end_marker)] {
            if let Some(id) = worn {
                map.insert(key.to_owned(), json!(id));
            }
        }
        // The master a pattern of 254 names, by its `NameU`, only where there is one.
        for (key, named) in [("fill_pattern_master", &look.fx.fill_pattern_master), ("line_pattern_master", &look.fx.line_pattern_master)] {
            if let Some(name) = named {
                map.insert(key.to_owned(), json!(name));
            }
        }
    }
    out
}

/// The reply for a range: the shape's look, with the word `mixed` for each character property the range's runs do not share, and `mixed` listing them
/// (a face may be called `mixed`, so a program tells a mixed font by the list and not by the word).
fn range_json(seen: &RangeLook, k: f64) -> Value {
    let mut out = look_json(&seen.look, k);
    let names = seen.mixed.names();
    if let Some(map) = out.as_object_mut() {
        for name in &names {
            map.insert((*name).to_owned(), json!(MIXED));
        }
        map.insert("mixed".to_owned(), json!(names));
    }
    out
}

/// What the cells of shapes resolve to, for the controls that show it → `{page, shapes: [{id, fill, line, weight, ...}]}`, in the order of `ids`:
/// the colours as `#rrggbb` or `none`; the weight and the size in points; `rounding` in inches; the face, size, style, colour and alignment of the
/// first run of the text; `bullet`, `ind_left` (inches), `case`, `direction` and `vertical` of its first paragraph and block. With `start` and `end` (one
/// shape that is not a group) the face, size, bold, italic, underline, strike, colour, alignment, bullet, case and direction
/// are those of the characters in the range, each the one value the runs share or `"mixed"`, and the shape's entry holds `mixed`, the list of the
/// properties that are. Nothing is changed and nothing is recorded.
fn shape_formatting(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.formatting";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let range = optional_range(p, ID)?;
    let doc = s.document_or(ID)?;
    let k = super::params::units_per_inch(doc, page);
    if let Some((start, end)) = range {
        let seen = look_of_range(doc, page, &ids, start, end).map_err(|problem| problem.into_engine(ID))?;
        return Ok(json!({ "page": page, "shapes": [range_json(&seen, k)] }));
    }
    let looks = look_of(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({ "page": page, "shapes": looks.iter().map(|look| look_json(look, k)).collect::<Vec<_>>() }))
}
