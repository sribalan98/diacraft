//! The languages of a run and of a drawing in an `.odg`, as the reader and the writers share them.
//!
//! ODF holds a triplet (`fo:language`, `fo:script`, `fo:country`) for each of three script types, with `style:rfc-language-tag` for what a triplet
//! cannot say, and the model holds one `LangID` for a run.
//! * A read takes the triplet of the script type most of the run's letters belong to ([`Letters`]): a tie goes to the Latin type, then the Asian one.
//! * A `LangID` that changed is written into the triplet of its script type ([`said`], [`attributes`]); the other two stay as the file has them.
//! * The drawing's language is [`declared`]: `DocLangID`, else the core properties' language.
//!
//! Nothing here recurses, indexes or allocates more than a tag's bytes ([`diacraft_doc::lang::MAX_TAG_BYTES`]).

use diacraft_doc::lang::{self, Tag};
use diacraft_doc::{Document, Value};
use diacraft_fonts::script::{FontSlot, script_of, slot_of_script};

use crate::read::values::names::Ns;

/// The letters of a text, counted by the script type each belongs to. A letter is a character of a script of its own: digits, punctuation and spaces are of none, and are no vote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Letters([usize; 3]);

/// The attributes a language is said by: the triplet's language, script and country, and the full tag beside them when they cannot say it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    pub language: Option<String>,
    pub script: Option<String>,
    pub country: Option<String>,
    pub rfc: Option<String>,
}

impl Letters {
    /// Counts the letters of `text`.
    pub(crate) fn add(&mut self, text: &str) {
        for c in text.chars() {
            self.add_char(c);
        }
    }

    /// Counts `c`, when it is a letter.
    pub(crate) fn add_char(&mut self, c: char) {
        if let Some(script) = script_of(c) {
            let at = match slot_of_script(script) {
                FontSlot::Latin => 0,
                FontSlot::Asian => 1,
                FontSlot::Complex => 2,
            };
            if let Some(n) = self.0.get_mut(at) {
                *n = n.saturating_add(1);
            }
        }
    }

    /// Whether the letters belong to more than one script type.
    pub(crate) fn are_of_several_types(self) -> bool {
        self.0.iter().filter(|n| **n > 0).count() > 1
    }

    /// The script type most of the letters belong to: the Latin type when the letters do not say (none, or a tie that holds it), then the Asian type.
    pub(crate) fn slot(self) -> FontSlot {
        let [latin, asian, complex] = self.0;
        if latin >= asian && latin >= complex {
            FontSlot::Latin
        } else if asian >= complex {
            FontSlot::Asian
        } else {
            FontSlot::Complex
        }
    }
}

/// Whether the reader may give the letters of `text`, written with the look of one run, more than one row: it reads a run's language from the triplet of the script type of its letters, so two
/// paragraphs in two scripts are two looks to it where a language is stated.
pub(crate) fn may_be_read_as_several_rows(text: &str) -> bool {
    let mut letters = Letters::default();
    letters.add(text);
    letters.are_of_several_types()
}

/// The attributes of the triplet of a script type, in the order language, script, country and full tag.
pub(crate) fn attributes(slot: FontSlot) -> [(Ns, &'static str); 4] {
    match slot {
        FontSlot::Latin => [(Ns::Fo, "language"), (Ns::Fo, "script"), (Ns::Fo, "country"), (Ns::Style, "rfc-language-tag")],
        FontSlot::Asian => {
            [(Ns::Style, "language-asian"), (Ns::Style, "script-asian"), (Ns::Style, "country-asian"), (Ns::Style, "rfc-language-tag-asian")]
        }
        FontSlot::Complex => {
            [(Ns::Style, "language-complex"), (Ns::Style, "script-complex"), (Ns::Style, "country-complex"), (Ns::Style, "rfc-language-tag-complex")]
        }
    }
}

/// The group of cells a run's language is, by the script type it is written for (`runs::owned`): each triplet is a group of its own, so that a changed language is written again into one
/// triplet and the others are left as the file has them.
pub(crate) fn group_id(slot: FontSlot) -> &'static str {
    match slot {
        FontSlot::Latin => "LangLatin",
        FontSlot::Asian => "LangAsian",
        FontSlot::Complex => "LangComplex",
    }
}

/// How an attribute of a triplet is written for `said`: its namespace, name and value, in the order language, script, country and full tag, for the script type `slot`.
pub(crate) fn pairs(said: &Said, slot: FontSlot) -> Vec<(Ns, &'static str, String)> {
    let [language, script, country, rfc] = attributes(slot);
    [(language, &said.language), (script, &said.script), (country, &said.country), (rfc, &said.rfc)]
        .into_iter()
        .filter_map(|((ns, local), value)| value.as_ref().map(|v| (ns, local, v.clone())))
        .collect()
}

/// How an `.odg` says the language `value` (a `LangID`): `None` for a value it cannot say, which is a number of the legacy XML and a text that is no well-formed tag.
///
/// * No language (empty, `x-none`, `zxx`, `none`) is `zxx` with the country `none`, as LibreOffice writes it.
/// * A tag of a language of two or three letters, with a script and a region of two letters at most, is those three attributes.
/// * Any other tag (a variant, an extension, private use, a region of digits, a language of other length) is the full tag, with the nearest triplet beside it where it has a language of two
///   or three letters (`de-CH-1996` is `de`, `CH` and the tag).
pub(crate) fn said(value: &str) -> Option<Said> {
    if lang::is_no_language(value) {
        return Some(Said { language: Some("zxx".to_owned()), script: None, country: Some("none".to_owned()), rfc: None });
    }
    let tag = lang::parse(value).ok()?;
    let primary = tag.primary();
    let letters = |s: &str, n: std::ops::RangeInclusive<usize>| n.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic());
    let language = letters(primary, 2..=3).then(|| primary.to_owned());
    let country = tag.region().filter(|r| letters(r, 2..=2)).map(str::to_owned);
    let script = tag.script().filter(|_| language.is_some()).map(str::to_owned);
    let mut plain = String::new();
    if let Some(language) = &language {
        plain.push_str(language);
        for part in [&script, &country].into_iter().flatten() {
            plain.push('-');
            plain.push_str(part);
        }
    }
    let exact = language.is_some() && plain == tag.as_str();
    Some(Said { language, script, country, rfc: (!exact).then(|| tag.as_str().to_owned()) })
}

/// The language the drawing says it is in: `DocLangID` when it is a language tag, else the core properties' language when it is one. A drawing that says none has no declared language
/// (the language it is then checked in is the person's, or English), and a new drawing of it is written with none.
pub(crate) fn declared(doc: &Document) -> Option<Tag> {
    let doc_lang_id = doc.sheet.cell("DocLangID").and_then(|cell| cell.value.as_ref()).map(Value::text);
    let core = doc.props.language.as_deref();
    [doc_lang_id, core].into_iter().flatten().find_map(|text| if lang::is_no_language(text) { None } else { lang::parse(text).ok() })
}

/// The language the root style holds for text with no style of its own (row 0 of `Character`), when it is a language tag.
fn root_language(doc: &Document) -> Option<Tag> {
    use diacraft_doc::{CellAddr, Lookup, RowKey};
    let text = match doc.style(0)?.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "LangID")) {
        Lookup::Found(cell) => cell.value.as_ref().map(Value::text)?,
        _ => return None,
    };
    (!lang::is_no_language(text)).then(|| lang::parse(text).ok()).flatten()
}

/// The number the root style holds in row 0 of `section`'s cell `name`, when it holds a finite number there.
fn root_number(doc: &Document, section: &str, name: &str) -> Option<f64> {
    use diacraft_doc::{CellAddr, Lookup, RowKey};
    match doc.style(0)?.sheet.lookup(&CellAddr::in_row(section, None, RowKey::Ix(0), name)) {
        Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number).filter(|v| v.is_finite()),
        _ => None,
    }
}

/// The `fo:text-align` word of the root's `HorzAlign` (0 left, 1 centre, 2 right, 3 justified).
fn text_align(align: f64) -> Option<&'static str> {
    [(0.0, "left"), (1.0, "center"), (2.0, "right"), (3.0, "justify")].into_iter().find(|(n, _)| (n - align).abs() < 1e-9).map(|(_, word)| word)
}

/// The attributes of the root style's paragraph defaults ([`default_style`]): the alignment and the line spacing of the first paragraph; each is left out when the root states none. **The size of
/// the first run is not said**: LibreOffice takes no size from the default graphic style (measured, 26.8.3.1: it draws such text at 18 points), and a default style that sets a text property
/// makes the reader build the root's `Character` row from that property alone, so DiaCraft's document file would have to carry the rest of the row.
fn root_properties(doc: &Document) -> String {
    let mut paragraph = String::new();
    if let Some(word) = root_number(doc, "Paragraph", "HorzAlign").and_then(text_align) {
        paragraph.push_str(&format!(" fo:text-align=\"{word}\""));
    }
    // A negative `SpLine` is a share of a line: -1.2 is 120 %.
    if let Some(line) = root_number(doc, "Paragraph", "SpLine").filter(|v| *v < 0.0) {
        let percent = ((-line) * 100.0 * 1e9).round() / 1e9;
        paragraph.push_str(&format!(" fo:line-height=\"{percent}%\""));
    }
    paragraph
}

/// The default graphic style a drawing with no default style of its own is written with: **the root style's text defaults** and the drawing's language.
///
/// DiaCraft's root style centres a paragraph that says nothing and spaces its lines 1.2 to the line (`diacraft_doc::root_text`). A shape's text with no row of its own says neither in the markup, and
/// LibreOffice draws such text left and at a single line (a plain rectangle's words, and a Class's keyword line, which DiaCraft centres). The reader makes the root from the default graphic style,
/// so saying the two there changes nothing that DiaCraft reads, and puts them on the page of a program that draws the markup: LibreOffice applies the paragraph properties of the default graphic
/// style to the text of every shape (measured, 26.8.3.1). The language is the triplet of the Latin type, which is where a run with no
/// letters, and every run that no style of its own says, reads its language from. `None` for a drawing that holds a default graphic style (it says its own), and for a drawing whose root states
/// neither and that declares no language.
pub(crate) fn default_style(doc: &Document) -> Option<String> {
    if doc.ext.get().is_some_and(|d| d.odf.styles.iter().any(|s| &*s.family == "common:graphic" && s.name.is_empty())) {
        return None;
    }
    // **A drawing read from an `.odg` keeps the file's styles as they were** (a visit through DiaCraft is no edit of `styles.xml`): its root is the one the reader makes from the file, DiaCraft's own
    // where the file says none, and a default graphic style the file lacks is not made for it. The root's defaults are said for a drawing that has no such file: a new one, and one read from
    // another format.
    let from_odg = doc.ext.get().is_some_and(|d| d.odf != diacraft_doc::OdfDoc::default());
    let paragraph = if from_odg { String::new() } else { root_properties(doc) };
    let mut text = String::new();
    // **A run no style of its own says reads the root style's language**, which is the drawing's when the drawing was made and stays where it was when the drawing's language is changed
    // (changing it rewrites no run): the default style says that one, and the drawing's where the root states none.
    if let Some(said) = root_language(doc).or_else(|| declared(doc)).and_then(|tag| said(tag.as_str())) {
        text.extend(
            pairs(&said, FontSlot::Latin)
                .into_iter()
                .map(|(ns, local, value)| format!(" {}:{local}=\"{value}\"", if ns == Ns::Fo { "fo" } else { "style" })),
        );
    }
    if paragraph.is_empty() && text.is_empty() {
        return None;
    }
    let mut style = String::from("<style:default-style style:family=\"graphic\">");
    if !paragraph.is_empty() {
        style.push_str(&format!("<style:paragraph-properties{paragraph}/>"));
    }
    if !text.is_empty() {
        style.push_str(&format!("<style:text-properties{text}/>"));
    }
    style.push_str("</style:default-style>");
    Some(style)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/lang/tests.rs"]
mod tests;
