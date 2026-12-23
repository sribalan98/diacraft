//! The styles of a drawing as ODF holds them: every `style:style` and `style:default-style` of the families the
//! model maps (`graphic`, `paragraph`, `text`), by family and name, with the properties of each that the model has a cell for, the common elements
//! those properties name (dashes, markers, gradients, list styles, font faces), the page layouts, and the layer set. What the model has no cell for
//! is counted (`kept`), and its bytes stay in the file.
//!
//! **Lookup**: a reference from `content.xml` is looked for in its automatic styles and then in `office:styles`, and one from `styles.xml` in
//! its own automatic styles and then in `office:styles`. A parent is looked for in `office:styles` and then, breaking the standard with a warning,
//! in the automatic styles of the style's own file; a name that finds no style resolves as if absent, with one warning per name.
//! **Chains** (`Resolver::resolved`): a style, its parent, the parent's parent, ..., with no value from further than [`MAX_CHAIN`] - 1 steps away and
//! never round a cycle, each step counted.
mod collect;
mod family;
mod kind;
mod odf_style;
mod p;
mod resolved;
mod resolver;
mod style_set;

use crate::read::Reader;
use crate::read::values::names::Ns;
use crate::read::values::units::Length;
use collect::Collect;
pub(crate) use family::Family;
pub(crate) use kind::Kind;
pub(crate) use odf_style::OdfStyle;
pub(crate) use p::P;
pub(crate) use resolved::Resolved;
pub(crate) use resolver::Resolver;
pub(crate) use style_set::{Dash, PageLayout, Run, StyleSet, mirrors_said};

/// Most styles a chain holds: the start and 64 parents (as for VSDX styles).
pub(crate) const MAX_CHAIN: usize = 65;

/// The properties of `style:paragraph-properties` the model maps.
const PARAGRAPH: &[(Ns, &str, P)] = &[
    (Ns::Fo, "text-align", P::TextAlign),
    (Ns::Fo, "text-align-last", P::TextAlignLast),
    (Ns::Style, "writing-mode", P::WritingMode),
    (Ns::Fo, "margin-left", P::MarginLeft),
    (Ns::Fo, "margin-right", P::MarginRight),
    (Ns::Fo, "text-indent", P::TextIndent),
    (Ns::Fo, "margin-top", P::MarginTop),
    (Ns::Fo, "margin-bottom", P::MarginBottom),
    (Ns::Fo, "line-height", P::LineHeight),
    (Ns::Style, "tab-stop-distance", P::TabStopDistance),
];

/// The properties of `style:text-properties` the model maps.
const TEXT: &[(Ns, &str, P)] = &[
    (Ns::Fo, "font-size", P::FontSize),
    (Ns::Fo, "font-weight", P::FontWeight),
    (Ns::Style, "font-weight-complex", P::FontWeightComplex),
    (Ns::Fo, "font-style", P::FontStyle),
    (Ns::Style, "font-style-complex", P::FontStyleComplex),
    (Ns::Style, "text-underline-style", P::UnderlineStyle),
    (Ns::Style, "text-underline-type", P::UnderlineType),
    (Ns::Style, "text-line-through-style", P::LineThroughStyle),
    (Ns::Style, "text-line-through-type", P::LineThroughType),
    (Ns::Style, "text-overline-style", P::OverlineStyle),
    (Ns::Fo, "font-variant", P::FontVariant),
    (Ns::Fo, "text-transform", P::TextTransform),
    (Ns::Style, "text-position", P::TextPosition),
    (Ns::Fo, "color", P::Color),
    (Ns::Fo, "letter-spacing", P::LetterSpacing),
    (Ns::Style, "text-scale", P::TextScale),
    (Ns::Style, "font-name", P::FontName),
    (Ns::Fo, "font-family", P::FontFamily),
    (Ns::Style, "font-name-asian", P::FontNameAsian),
    (Ns::Style, "font-family-asian", P::FontFamilyAsian),
    (Ns::Style, "font-name-complex", P::FontNameComplex),
    (Ns::Style, "font-family-complex", P::FontFamilyComplex),
    (Ns::Fo, "language", P::Language),
    (Ns::Fo, "script", P::Script),
    (Ns::Fo, "country", P::Country),
    (Ns::Style, "rfc-language-tag", P::RfcTag),
    (Ns::Style, "language-asian", P::LanguageAsian),
    (Ns::Style, "script-asian", P::ScriptAsian),
    (Ns::Style, "country-asian", P::CountryAsian),
    (Ns::Style, "rfc-language-tag-asian", P::RfcTagAsian),
    (Ns::Style, "language-complex", P::LanguageComplex),
    (Ns::Style, "script-complex", P::ScriptComplex),
    (Ns::Style, "country-complex", P::CountryComplex),
    (Ns::Style, "rfc-language-tag-complex", P::RfcTagComplex),
];

/// Which part a style is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum File {
    Styles,
    Content,
}

/// A tab stop of `style:tab-stops`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tab {
    pub position: Length,
    /// `Alignment`: 0 left, 1 centre, 2 right, 3 a character.
    pub alignment: u8,
}

/// What DiaCraft wrote on a style's `style:graphic-properties`, matched by namespace.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Dia {
    pub version: Option<String>,
    /// `diacraft:id`, when it reads as a number.
    pub id: Option<u32>,
    /// `diacraft:links`: the three `style:name` values, line, fill, text, until [`StyleSet::resolve`] looks them up and lets them go.
    pub links: Option<[String; 3]>,
    /// What the links found, once looked up: `None` when the style states none, and for one that does, the three common styles they name
    /// (`None` when any of them names no common style).
    pub linked: Option<Option<[usize; 3]>>,
    /// The attributes of the extension the writer owns (`ext::names::owned`) but `id` and `links`, as their local names and values: a shape's cells,
    /// sections, text and names, which `ext::payload::decode` reads when a shape that is not a copy names the style.
    pub tier2: Vec<(String, String)>,
    /// `diacraft:glue="own"`: the rows of the `Connection` section of a custom shape that names the style start at 0 with its
    /// first listed glue point.
    pub glue_own: bool,
    /// `diacraft:face`: a custom shape that names the style is a group's face, its own figure (`1`) or its words alone (`text`),
    /// which the reader folds into the group and makes no shape of.
    pub face: Option<crate::write::elements::groups::FaceMark>,
    /// `diacraft:box`, `diacraft:frame` and `diacraft:turn`, as the attributes have them: the frame a flat drawing keeps for a group on the group's own style, read as an
    /// entry's attributes are. Each at most `MOST_FRAME_TEXT` bytes; a longer one reads as none.
    pub group_frame: [Option<String>; 3],
}

/// An attribute of the `Style` group of a style sheet's text properties, as the file wrote it.
#[derive(Clone)]
pub(crate) struct Spelled {
    pub ns: Ns,
    pub local: &'static str,
    /// The name as written (its prefix is the file's).
    pub name: String,
    pub value: String,
}

/// A level of a `text:list-style`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ListLevel {
    pub level: u32,
    /// The bullet character, for a bullet level; `None` for a numbered or image level.
    pub bullet: Option<String>,
    pub numbered: bool,
    pub font_name: Option<String>,
    /// The family, cut of white space and quotes at its ends when the level is read, so that no run or list item cuts it again.
    pub font_family: Option<String>,
    pub font_size: Option<String>,
    /// What `font_size` reads as, when it is a length: read once, with the level.
    pub font_size_length: Option<Length>,
    pub margin_left: Option<Length>,
    pub text_indent: Option<Length>,
}

/// Where a property's value was found along a chain: which style, and how many parent steps from the style asked (0 for its own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub style: usize,
    pub depth: usize,
}

/// A key of [`Resolved`]: a property on one of the three elements.
type Key = (Kind, P);

/// Whether the reader reads the attribute `local` of `ns` into cells, on a style's `style:paragraph-properties` (`paragraph`) or its `style:text-properties`.
pub(crate) fn reads(paragraph: bool, ns: Ns, local: &str) -> bool {
    (if paragraph { PARAGRAPH } else { TEXT }).iter().any(|(owner, name, _)| *owner == ns && *name == local)
}

/// The attribute of `style:text-properties` the property `p` is, by namespace and local name, when the model maps it: what a held spelling names ([`crate::read::kept::held`]).
pub(crate) fn text_attribute(p: P) -> Option<(Ns, &'static str)> {
    TEXT.iter().find(|(_, _, q)| *q == p).map(|(ns, local, _)| (*ns, *local))
}

/// The attribute of `style:paragraph-properties` the property `p` is, by namespace and local name, when the model maps it.
pub(crate) fn paragraph_attribute(p: P) -> Option<(Ns, &'static str)> {
    PARAGRAPH.iter().find(|(_, _, q)| *q == p).map(|(ns, local, _)| (*ns, *local))
}

/// The level numbered `number` in a list style's `levels`, which are sorted by number (`StyleSet::add_list_style`): the first written of
/// that number. A binary search, so that a list style of any number of levels costs a list the logarithm of them and not all of them; the
/// most levels it can visit (`levels.len()` has this many bits) are counted before it searches.
pub(crate) fn list_level<'s>(r: &mut Reader, levels: &'s [ListLevel], number: u32) -> Option<&'s ListLevel> {
    r.list_levels(levels.len().checked_ilog2().map_or(0, |bits| u64::from(bits) + 1));
    let at = levels.partition_point(|l| l.level < number);
    levels.get(at).filter(|l| l.level == number)
}
