//! The cells a conversion gives, by where they go.

use super::super::styles::{File, Kind, P, Tab};
use super::super::texts::StyleTexts;
use super::super::typed::{LineHeight, Size, Spacing, Typed};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::props::Base;
use crate::read::styling::props::Own;
use crate::read::styling::props::View;
use crate::read::values::cells;
use diacraft_doc::Cell;
use diacraft_fonts::script::FontSlot;
use std::rc::Rc;

/// The cells a conversion gives, by where they go.
#[derive(Default, Debug)]
pub(crate) struct Out {
    /// Cells directly under the sheet.
    pub direct: Vec<(&'static str, Cell)>,
    /// Cells of a `Paragraph` row.
    pub paragraph: Vec<(&'static str, Cell)>,
    /// Cells of a `Character` row.
    pub character: Vec<(&'static str, Cell)>,
    /// The rows of `FillGradient`: colour and position of each stop.
    pub stops: Option<Vec<(Cell, Cell)>>,
    /// How many rows of `FillGradient` the sheet holds in all when it holds `stops`: the rows past the stops up to this many are deleted (`Del`), so that a style under the sheet whose gradient
    /// has more rows lends it none. The most rows any gradient of the drawing stands in with (`StyleSet::most_stop_rows`).
    pub stops_through: usize,
    /// The stops of a `Tabs` row: shared with the style that gives them, so that a conversion that shows a style's stops copies none.
    pub tabs: Option<Rc<[Tab]>>,
    /// The arrow cells (`BeginArrow`, `EndArrow`) whose marker is not one of DiaCraft's own, so that the cell holds the stand-in 4: tier 3 tells such a marker from
    /// DiaCraft's own number 4, which the cell holds too.
    pub other_ends: Vec<&'static str>,
}

/// What the character cells are made from: the style texts, the view, the properties the conversion owns, the size, the base values, the
/// script type of the letters and the cells' output.
pub(crate) struct CharacterInput<'a, 'b, 'o> {
    pub(crate) texts: &'b mut StyleTexts<'a>,
    pub(crate) view: &'b View<'a>,
    pub(crate) own: Own<'o>,
    pub(crate) size: Option<f64>,
    pub(crate) base: &'b Base,
    pub(crate) slot: FontSlot,
    pub(crate) out: &'b mut Out,
}

impl Out {
    /// How many cells it gave.
    pub(crate) fn cells(&self) -> usize {
        self.direct.len()
            + self.paragraph.len()
            + self.character.len()
            + self.stops.as_ref().map_or(0, |s| s.len() * 2)
            + self.tabs.as_ref().map_or(0, |t| t.len() * 2)
    }
}

/// The paragraph cells, with the tab stops and `DefaultTabStop`.
pub(crate) fn paragraph(r: &mut Reader, view: &View<'_>, own: Own<'_>, out: &mut Out) {
    let k = Kind::Paragraph;
    let rtl = |mode: Option<&str>| mode.is_some_and(right_to_left);
    if own(k, P::TextAlign) || own(k, P::TextAlignLast) || own(k, P::WritingMode) {
        let mode = view.value(r, k, P::WritingMode);
        // `start` and `end` follow the paragraph's writing direction, so they are the line's first and last side whatever it is: 0 and 2. `left`
        // and `right` are the page's sides, which a right-to-left paragraph reads against: `left` is the line's end there, and `right` its start.
        let align = match view.value(r, k, P::TextAlign) {
            Some("left") => Some(if rtl(mode) { 2.0 } else { 0.0 }),
            Some("start") => Some(0.0),
            Some("center") => Some(1.0),
            Some("right") => Some(if rtl(mode) { 0.0 } else { 2.0 }),
            Some("end") => Some(2.0),
            Some("justify") => Some(if view.value(r, k, P::TextAlignLast) == Some("justify") { 4.0 } else { 3.0 }),
            Some(_) => {
                r.keep("property_value");
                None
            }
            None => None,
        };
        if let Some(align) = align {
            out.paragraph.push(("HorzAlign", cells::plain(align)));
        }
    }
    if own(k, P::WritingMode) {
        let mode = view.value(r, k, P::WritingMode);
        // A paragraph runs from the left or from the right: a vertical mode is held as written (`kept::held::found_text`), and counted.
        if !rtl(mode) && !matches!(mode, None | Some("lr-tb" | "lr")) {
            r.keep("property_value");
        }
        out.paragraph.push(("Flags", cells::plain(if rtl(mode) { 1.0 } else { 0.0 })));
    }
    for (p, cell) in [
        (P::MarginLeft, "IndLeft"),
        (P::MarginRight, "IndRight"),
        (P::TextIndent, "IndFirst"),
        (P::MarginTop, "SpBefore"),
        (P::MarginBottom, "SpAfter"),
    ] {
        if own(k, p)
            && let Some((typed, _)) = view.typed(r, k, p)
        {
            match typed {
                Typed::Length(Some(l)) => out.paragraph.push((cell, cells::length(l.inches, l.unit.word()))),
                _ => r.keep("property_value"),
            }
        }
    }
    if own(k, P::LineHeight)
        && let Some((typed, _)) = view.typed(r, k, P::LineHeight)
    {
        match typed {
            Typed::LineHeight(LineHeight::Percent(p)) => out.paragraph.push(("SpLine", cells::plain(-p / 100.0))),
            Typed::LineHeight(LineHeight::Length(l)) => out.paragraph.push(("SpLine", cells::length(l.inches, l.unit.word()))),
            Typed::LineHeight(LineHeight::Normal) => {}
            _ => r.keep("property_value"),
        }
    }
    if own(k, P::TabStopDistance)
        && let Some(l) = view.length(r, k, P::TabStopDistance)
    {
        out.direct.push(("DefaultTabStop", cells::length(l.inches, l.unit.word())));
    }
}

/// The language the triplet of the script type `slot` says, as the tag a `LangID` holds, read through the chain the view is: the type's `style:rfc-language-tag`
/// when it is there and as near as the language (it says the same and more), else its language with its script and its country, each from the nearest style that states it. A triplet whose
/// language is `zxx` or `none` is **no language** (`x-none`), and a country or a script that is `none` (as LibreOffice writes beside `zxx`) says nothing. `None` when the triplet says no
/// language, or says one that is no well-formed tag (RFC 5646): the run then keeps what it inherits.
pub(crate) fn language_of(r: &mut Reader, view: &View<'_>, slot: FontSlot) -> Option<String> {
    use diacraft_doc::lang;
    let [language, script, country, rfc] = P::triplet(slot);
    let k = Kind::Text;
    let language = view.get(r, k, language);
    // A full tag that a style states farther off than the language is overruled by the language.
    let full = view.get(r, k, rfc).filter(|(_, hit)| language.is_none_or(|(_, near)| hit.rank() <= near.rank())).map(|(text, _)| text);
    if let Some(text) = full
        && let Ok(tag) = lang::parse(text)
    {
        return Some(if lang::is_no_language(tag.as_str()) { "x-none".to_owned() } else { tag.as_str().to_owned() });
    }
    let (language, _) = language?;
    if language.eq_ignore_ascii_case("zxx") || language.eq_ignore_ascii_case("none") {
        return Some("x-none".to_owned());
    }
    let parts: Vec<&str> = [script, country]
        .into_iter()
        .filter_map(|part| view.value(r, k, part))
        .filter(|text| !text.is_empty() && !text.eq_ignore_ascii_case("none"))
        .collect();
    // A tag longer than a tag may be is no tag: it is not joined (a style may state a megabyte for each of the three).
    let length = parts.iter().fold(language.len(), |sum, part| sum.saturating_add(part.len()).saturating_add(1));
    if length > diacraft_doc::lang::MAX_TAG_BYTES {
        return None;
    }
    let mut joined = String::with_capacity(length);
    joined.push_str(language);
    for part in parts {
        joined.push('-');
        joined.push_str(part);
    }
    let tag = lang::parse(&joined).ok()?;
    Some(if lang::is_no_language(tag.as_str()) { "x-none".to_owned() } else { tag.as_str().to_owned() })
}

/// The character cells. `slot` is the script type of the run's letters, whose triplet its `LangID` is read from ([`script_type_of`]): the Latin one for a style sheet, which has no
/// letters.
pub(crate) fn character<'a>(r: &mut Reader, input: CharacterInput<'a, '_, '_>) -> Result<(), OdgError> {
    let CharacterInput { texts, view, own, size, base, slot, out } = input;
    font_size(r, view, own, size, out);
    style_bits(r, view, own, base, out);
    underline_strike_overline(r, view, own, out);
    case_and_position(r, view, own, out);
    colour_spacing_scale(r, view, own, out);
    language_cell(r, view, own, slot, out)?;
    font_names(r, view, own, texts, out)?;
    Ok(())
}

/// The font size, when it is the conversion's own.
fn font_size(r: &mut Reader, view: &View<'_>, own: Own<'_>, size: Option<f64>, out: &mut Out) {
    let k = Kind::Text;
    if own(k, P::FontSize)
        && let Some(size) = size
    {
        let unit = match view.typed(r, k, P::FontSize) {
            Some((Typed::Size(Size::Length(l)), _)) => l.unit.word(),
            _ => Some("PT"),
        };
        out.character.push(("Size", cells::length(size, unit)));
    }
}

/// The `Style` bits, when any of their properties is the conversion's own.
fn style_bits(r: &mut Reader, view: &View<'_>, own: Own<'_>, base: &Base, out: &mut Out) {
    let k = Kind::Text;
    let bits = [P::FontWeight, P::FontStyle, P::UnderlineStyle, P::UnderlineType, P::FontVariant, P::FontWeightComplex, P::FontStyleComplex];
    if bits.iter().any(|p| own(k, *p)) {
        let mut style = base.style_bits;
        let mut set = |bit: u32, on: Option<bool>| match on {
            Some(true) => style |= bit,
            Some(false) => style &= !bit,
            None => {}
        };
        set(1, view.value(r, k, P::FontWeight).and_then(bold));
        set(2, view.value(r, k, P::FontStyle).map(|s| matches!(s, "italic" | "oblique")));
        let underline = view.value(r, k, P::UnderlineStyle).map(|s| s != "none");
        let double = view.value(r, k, P::UnderlineType) == Some("double");
        set(4, underline.map(|u| u && !double));
        set(8, view.value(r, k, P::FontVariant).map(|v| v == "small-caps"));
        set(16, view.value(r, k, P::FontWeightComplex).and_then(bold));
        set(32, view.value(r, k, P::FontStyleComplex).map(|s| matches!(s, "italic" | "oblique")));
        out.character.push(("Style", cells::plain(f64::from(style))));
    }
}

/// The underline, line-through and overline cells.
fn underline_strike_overline(r: &mut Reader, view: &View<'_>, own: Own<'_>, out: &mut Out) {
    let k = Kind::Text;
    if own(k, P::UnderlineStyle) || own(k, P::UnderlineType) {
        let on = view.value(r, k, P::UnderlineStyle).is_some_and(|s| s != "none");
        let double = view.value(r, k, P::UnderlineType) == Some("double");
        out.character.push(("DblUnderline", cells::plain(if on && double { 1.0 } else { 0.0 })));
    }
    if own(k, P::LineThroughStyle) || own(k, P::LineThroughType) {
        let on = view.value(r, k, P::LineThroughStyle).is_some_and(|s| s != "none");
        let double = view.value(r, k, P::LineThroughType) == Some("double");
        out.character.push(("Strikethru", cells::plain(if on && !double { 1.0 } else { 0.0 })));
        out.character.push(("DoubleStrikethrough", cells::plain(if on && double { 1.0 } else { 0.0 })));
    }
    if own(k, P::OverlineStyle) {
        let on = view.value(r, k, P::OverlineStyle).is_some_and(|s| s != "none");
        out.character.push(("Overline", cells::plain(if on { 1.0 } else { 0.0 })));
    }
}

/// The case and position cells.
fn case_and_position(r: &mut Reader, view: &View<'_>, own: Own<'_>, out: &mut Out) {
    let k = Kind::Text;
    if own(k, P::TextTransform) {
        match view.value(r, k, P::TextTransform) {
            Some("uppercase") => out.character.push(("Case", cells::plain(1.0))),
            Some("capitalize") => out.character.push(("Case", cells::plain(2.0))),
            Some("none") => out.character.push(("Case", cells::plain(0.0))),
            Some(_) => r.keep("property_value"),
            None => {}
        }
    }
    if own(k, P::TextPosition)
        && let Some((Typed::Position { pos, percent_sign }, _)) = view.typed(r, k, P::TextPosition)
    {
        if *percent_sign {
            r.keep("text_position");
        }
        match pos {
            Some(pos) => out.character.push(("Pos", cells::plain(f64::from(*pos)))),
            None => r.keep("property_value"),
        }
    }
}

/// The colour, letter spacing and scale cells.
fn colour_spacing_scale(r: &mut Reader, view: &View<'_>, own: Own<'_>, out: &mut Out) {
    let k = Kind::Text;
    if own(k, P::Color)
        && let Some(c) = view.colour(r, k, P::Color)
    {
        out.character.push(("Color", cells::text(&c)));
    }
    if own(k, P::LetterSpacing)
        && let Some((typed, _)) = view.typed(r, k, P::LetterSpacing)
    {
        match typed {
            Typed::Spacing(Spacing::Normal) => out.character.push(("Letterspace", cells::plain(0.0))),
            Typed::Spacing(Spacing::Length(l)) => out.character.push(("Letterspace", cells::length(l.inches, l.unit.word()))),
            _ => {}
        }
    }
    if own(k, P::TextScale)
        && let Some(p) = view.percent(r, k, P::TextScale)
    {
        out.character.push(("FontScale", cells::plain(p / 100.0)));
    }
}

/// The language cell: a cell when any of the twelve attributes is the conversion's own, whichever triplet it is in, since the type the run's letters belong to picks the triplet.
fn language_cell(r: &mut Reader, view: &View<'_>, own: Own<'_>, slot: FontSlot, out: &mut Out) -> Result<(), OdgError> {
    let k = Kind::Text;
    if [FontSlot::Latin, FontSlot::Asian, FontSlot::Complex].into_iter().any(|s| P::triplet(s).into_iter().any(|p| own(k, p)))
        && let Some(tag) = language_of(r, view, slot)
    {
        // A tag of a cell's own short text is compared as it is; a longer one (a tag may be 255 bytes) is one shared value for each distinct tag, as a family is.
        let cell = if tag.len() <= cells::SHORT_TEXT { cells::text(&tag) } else { Cell::constant(r.shared_value(&tag)?) };
        out.character.push(("LangID", cell));
    }
    Ok(())
}

/// The three font name cells.
fn font_names<'a>(r: &mut Reader, view: &View<'a>, own: Own<'_>, texts: &mut StyleTexts<'a>, out: &mut Out) -> Result<(), OdgError> {
    let k = Kind::Text;
    for (name, family, cell) in [
        (P::FontName, P::FontFamily, "Font"),
        (P::FontNameAsian, P::FontFamilyAsian, "AsianFont"),
        (P::FontNameComplex, P::FontFamilyComplex, "ComplexScriptFont"),
    ] {
        if own(k, name) || own(k, family) {
            let declared = match view.get(r, k, name) {
                Some((n, hit)) => {
                    let file = view.set.get(hit.found.style).map_or(File::Content, |s| s.file);
                    texts.face(r, n, file)?
                }
                None => None,
            };
            let face = declared.or_else(|| match view.prop(r, k, family) {
                // Cut of its white space and quotes when its style was read.
                Some((prop, _)) => match prop.typed {
                    Typed::Family { from, to } => prop.text.get(from..to),
                    _ => None,
                },
                None => None,
            });
            // The family is the file's text: one shared value however many cells show it.
            if let Some(face) = face {
                let value = texts.value(r, face)?;
                out.character.push((cell, Cell::constant(value)));
            }
        }
    }
    Ok(())
}

/// Whether a paragraph's `style:writing-mode` runs from the right to the left.
pub(crate) fn right_to_left(mode: &str) -> bool {
    matches!(mode, "rl-tb" | "rl")
}

/// `fo:font-weight` as bold or not: `bold` or 600 to 900 bold, `normal` or 100 to 500 not.
pub(crate) fn bold(text: &str) -> Option<bool> {
    match text {
        "bold" | "600" | "700" | "800" | "900" => Some(true),
        "normal" | "100" | "200" | "300" | "400" | "500" => Some(false),
        _ => None,
    }
}
