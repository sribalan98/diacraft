//! A drawing as a presentation: the engine's half of the export, which `file.export` with a `.pptx` name and `diacraft-cli export --out x.pptx`
//! both run.
//!
//! `diacraft-pptx` writes the file and knows nothing of a drawing. This module decides what it is given: which pages, each page's picture, its description and whether it is marked hidden,
//! and the document's properties. The pages are drawn one after another, as the PNG export draws a page, so one picture at a time is held as pixels. What can be refused is refused before the
//! first page is drawn; the slides, the bytes of the file, the time of the whole export (read before each page) and each page's own limits bound it.

use std::borrow::Cow;
use std::time::Duration;

use diacraft_color::Rgba;
use diacraft_container::xml::{El, parse};
use diacraft_doc::{CellAddr, Document, Format, MAX_PAGES, Resolver, SheetRef, alt_text, is_program_property};
use diacraft_pptx::{CustomKind, CustomProperty, Deck, MAX_SLIDES, Properties, SLIDE_HEIGHT, SLIDE_WIDTH, Slide};
use diacraft_render::export::{ExportError, export_png_on_white};
use diacraft_render::{Renderer, Skipped, merge_skipped, page_paper_size};
use serde_json::{Value, json};
use web_time::Instant;

use crate::cmd::properties::{held_custom, kind_of};
use crate::draw::worked::Worked;
use crate::text::shown;
use crate::webpage::{Failure, Pick, export_failure, pick_pages};

const _: () = assert!(MAX_SLIDES == MAX_PAGES, "a drawing of any number of pages is a presentation");

/// The pixels of the longer side of every picture: about 195 to the inch on the slide.
const LONGER_SIDE: f64 = 2_400.0;

/// The custom properties that steer the program opening a `.vsdx` file and say nothing of the drawing, beside those a program writes for itself
/// ([`is_program_property`]).
const NOT_OF_THE_DRAWING: [&str; 4] = ["RequiredEditVersion", "RequiredMinorEditVersion", "_TemplateID", "_VPID_ALTERNATENAMES"];

/// The most characters of a name, a path or a note the answer repeats.
const MOST_SHOWN: usize = 300;

/// What a presentation is made of.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub pick: Pick<'a>,
    /// The time of the export, in seconds since 1970; `None` when there is no clock.
    pub at: Option<i64>,
    /// The most time the whole export may take, read before each page is drawn: past it the export fails in words and writes nothing. The default is
    /// [`MAX_EXPORT_TIME`](crate::webpage::MAX_EXPORT_TIME).
    pub max_time: Duration,
}

/// A finished presentation and what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Presentation {
    /// The file.
    pub bytes: Vec<u8>,
    /// The page of each slide, in order: its `ID` and name.
    pub pages: Vec<(u32, String)>,
    /// Those of them that are marked hidden, whose slides are skipped when the deck is presented.
    pub hidden: Vec<(u32, String)>,
    /// The names of the custom properties a presentation has no place for, at most 20.
    pub properties_left_out: Vec<String>,
    /// What was left out of the pictures or drawn by a stand-in, over all the pages.
    pub skipped: Vec<Skipped>,
}

/// A custom property of the drawing: its name, what it holds (`None` for what a presentation has no place for) and its value.
type Custom<'a> = (Cow<'a, str>, Option<CustomKind>, Cow<'a, str>);

impl Presentation {
    /// What an export answers for the file it wrote at `out`.
    pub fn answer(&self, out: &str) -> Value {
        let named =
            |pages: &[(u32, String)]| -> Vec<Value> { pages.iter().map(|(id, name)| json!({ "id": id, "name": shown(name, MOST_SHOWN) })).collect() };
        let skipped: Vec<Value> =
            self.skipped.iter().map(|s| json!({ "kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first, MOST_SHOWN) })).collect();
        json!({
            "out": shown(out, MOST_SHOWN),
            "format": "pptx",
            "bytes": self.bytes.len(),
            "slides": self.pages.len(),
            "pages": named(&self.pages),
            "hidden": named(&self.hidden),
            "width": SLIDE_WIDTH,
            "height": SLIDE_HEIGHT,
            "properties_left_out": self.properties_left_out.iter().map(|name| shown(name, MOST_SHOWN)).collect::<Vec<_>>(),
            "skipped": skipped,
        })
    }
}

/// Writes the pages `request` picks of `doc` as a presentation, drawn by `renderer` (its faces and its threads are the caller's).
pub fn make(doc: &Document, renderer: &mut Renderer, request: &Request<'_>) -> Result<Presentation, Failure> {
    let deadline = Instant::now().checked_add(request.max_time);
    let pages = pick_pages(doc, request.pick)?;
    let sizes = pages
        .iter()
        .map(|(id, name)| page_paper_size(doc, *id).ok_or_else(|| not_drawn(name, &ExportError::NoPageSize)))
        .collect::<Result<Vec<_>, _>>()?;
    let at = request.at.and_then(diacraft_calc::utc_iso);
    let custom = custom_properties(doc);
    let mut deck = Deck::new(pages.len(), &properties(doc, &custom, at.as_deref())).map_err(refused)?;
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let (mut hidden, mut skipped) = (Vec::new(), Vec::new());
    renderer.set_paper(Some(Rgba::WHITE));
    for ((id, name), size) in pages.iter().zip(sizes) {
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return Err(Failure::Failed(format!("the presentation took more than {} seconds", request.max_time.as_secs())));
        }
        let drawn = export_png_on_white(renderer, doc, *id, resolution(size)).map_err(|why| not_drawn(name, &why))?;
        let sheet = SheetRef::Page(*id);
        let marked = worked.number_at(&res, &sheet, &CellAddr::direct("UIVisibility")).is_some_and(|mark| mark != 0.0);
        let alt = alt_text::read(&res, &sheet);
        let description = [&alt.description, &alt.title].into_iter().find(|text| text.has_text()).map_or(name.as_str(), |text| text.text);
        deck.add(&Slide { title: name, description, size, hidden: marked, png: &drawn.bytes }).map_err(refused)?;
        if marked {
            hidden.push((*id, name.clone()));
        }
        merge_skipped(&mut skipped, drawn.skipped);
    }
    let properties_left_out = deck.properties_left_out().to_vec();
    Ok(Presentation { bytes: deck.finish().map_err(refused)?, pages, hidden, properties_left_out, skipped })
}

/// The pixels to the inch that make the longer side of a page [`LONGER_SIDE`] pixels.
fn resolution((width, height): (f64, f64)) -> f64 {
    // A hair under, since the renderer rounds a side up: a quotient rounded the other way would be a pixel more.
    LONGER_SIDE * (1.0 - 1e-12) / width.max(height)
}

fn refused(why: diacraft_pptx::Error) -> Failure {
    Failure::Failed(why.to_string())
}

/// A deck with a slide missing would pass for a whole one, so one page that fails ends the export, and is named.
fn not_drawn(name: &str, why: &ExportError) -> Failure {
    export_failure(why, |why| format!("the page \"{}\" could not be drawn: {why}", shown(name, MOST_SHOWN)))
}

/// The custom properties a save as `.vsdx` writes, without those that are not of the drawing: the model's list, or those of the file's own part when it says more than the list can.
fn custom_properties(doc: &Document) -> Vec<Custom<'_>> {
    let listed = doc.props.custom.iter().filter(|property| property.format == Format::Vsdx);
    let mut custom: Vec<Custom<'_>> =
        listed.map(|property| (Cow::from(&*property.name), custom_kind(&property.value_type), Cow::from(&*property.value))).collect();
    // The reader of the file parsed the part within the same limits, so it parses here.
    if let Some(root) = held_custom(doc).and_then(|part| parse(&part.bytes).ok()) {
        for property in root.children_named("property") {
            let value = property.elements().next();
            // A value made of more values is of a kind no presentation holds.
            let kind = value.filter(|value| value.elements().next().is_none()).and_then(|value| custom_kind(&value.name));
            let name = property.attr("name").unwrap_or_default().to_owned();
            custom.push((Cow::from(name), kind, Cow::from(value.map(El::text).unwrap_or_default())));
        }
    }
    custom.retain(|(name, ..)| !is_program_property(name) && !NOT_OF_THE_DRAWING.contains(&&**name));
    custom
}

/// The drawing's properties as a save as `.vsdx` writes them.
fn properties<'a>(doc: &'a Document, custom: &'a [Custom<'_>], exported_at: Option<&'a str>) -> Properties<'a> {
    let props = &*doc.props;
    let custom = custom.iter().map(|(name, kind, value)| CustomProperty { name, kind: *kind, value }).collect();
    Properties {
        title: &doc.title,
        subject: props.subject.as_deref(),
        author: props.creator.as_deref(),
        keywords: props.keywords.as_deref(),
        comments: props.description.as_deref(),
        category: props.category.as_deref(),
        language: props.language.as_deref(),
        last_editor: props.last_modified_by.as_deref(),
        last_printed: props.last_printed.as_deref(),
        created: props.created.as_deref(),
        manager: props.manager.as_deref(),
        company: props.company.as_deref(),
        hyperlink_base: props.hyperlink_base.as_deref(),
        custom,
        exported_at,
    }
}

/// The kind of a custom property by its type, as `document.properties` tells them apart.
fn custom_kind(value_type: &str) -> Option<CustomKind> {
    match kind_of(value_type)? {
        "number" => Some(CustomKind::Number),
        "date" => Some(CustomKind::Date),
        "yes_no" => Some(CustomKind::YesNo),
        _ => Some(CustomKind::Text),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/export/presentation/tests.rs"]
mod tests;
