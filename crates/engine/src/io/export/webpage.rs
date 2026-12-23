//! A drawing as one web page: the engine's half of the export that `file.export` with an `.html` name and `diacraft-cli export --out x.html` both run
//! (`docs/commands/file.md` "Exporting a web page or a presentation").
//!
//! The SVG crate writes the file ([`diacraft_svg::export_html`]) and sits below the engine, so it cannot know which address a click follows or what a
//! shape's data shows. **This module decides both, and hands the writer only what it checked**: the pages ([`Pick`]), each shape's links by
//! the rule a click follows ([`links::resolve`](crate::draw::links::resolve)), a link of this drawing only when its page is in the
//! file, and the shape data as the reader every other route uses gives it ([`shapedata`](crate::draw::shapedata)).
//!
//! Every walk is bounded by the model's caps, a list of page ids by [`MAX_PAGE_LIST`], the data table by [`MAX_DATA_ROWS`] and [`MAX_DATA_BYTES`],
//! and the whole export by [`Request::max_time`]: what a bound leaves out is counted ([`WebPage::links_refused`], [`WebPage::data_rows_left_out`]).

mod walk;

pub use walk::{MAX_DATA_BYTES, MAX_DATA_ROWS};

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use walk::Walk;

use diacraft_color::Rgba;
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Page, Resolver, Shape, ShapeRef, SheetRef, TextPart};
use diacraft_render::export::{ExportError, TextMode, export_limits};
use diacraft_render::{Renderer, Skipped};
use diacraft_svg::{DataRow, HtmlLinks, HtmlOptions, HtmlPage, export_html};

use crate::draw::layers;
use crate::error::bug_in_drawing;

/// The most page ids a list may name: more than any drawing has pages.
pub const MAX_PAGE_LIST: usize = 100_000;

/// The longest a web page or a presentation may take in all, whatever its pages: ten minutes. It matches the print's own time bound.
pub const MAX_EXPORT_TIME: Duration = Duration::from_secs(600);

/// The most characters of the text a shape is named by in the data table, when it has neither an alt text title nor a name.
const NAME_FROM_TEXT_CHARS: usize = 80;

/// The most characters of a link's title or of a shape's name in the table.
const MAX_NAME_CHARS: usize = 256;

/// Which pages of the drawing go in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick<'a> {
    /// Every page that is not a background, in order.
    All,
    /// The pages with these ids, in the order the drawing numbers them.
    Only(&'a [u32]),
}

/// What a web page is made of.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub pick: Pick<'a>,
    /// The file's title and heading: the caller settles it ([`default_title`] is what a caller with no title of its own gives).
    pub title: &'a str,
    /// Whether each page has its "Shape data" table.
    pub details: bool,
    pub text: TextMode,
    /// The most time the whole export may take, read before each page is drawn: past it the export fails in words and writes nothing. The default is
    /// [`MAX_EXPORT_TIME`].
    pub max_time: Duration,
}

/// A finished web page and what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct WebPage {
    /// The file.
    pub bytes: Vec<u8>,
    /// The pages in the file, in order: each `ID` and name.
    pub pages: Vec<(u32, String)>,
    /// How many links the file holds: a shape's default link, and its other links that have a row in the data table (none with `details` off, or past the table's room).
    pub links_written: usize,
    /// How many links were not: an address no click follows, a link of this drawing to a page that is not in the file, or a row that could not be read.
    pub links_refused: usize,
    /// The rows of the data tables.
    pub data_rows: usize,
    /// The rows left out because the tables hold [`MAX_DATA_ROWS`], and one for each shape whose data cannot be read.
    pub data_rows_left_out: usize,
    /// What was left out or drawn by a stand-in, as the SVG export counts it.
    pub skipped: Vec<Skipped>,
}

/// Why no web page was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// What the caller asked for is wrong: the words say what.
    Bad(String),
    /// The drawing could not be written as asked.
    Failed(String),
    /// A bug in drawing: the words say what.
    Bug(String),
}

/// What the walk of the pages gathers.
#[derive(Default)]
struct Gathered {
    links: HtmlLinks,
    written: usize,
    refused: usize,
    rows: usize,
    /// The bytes of text the rows hold.
    bytes: usize,
    left_out: usize,
}

/// The name a shape has in the data table, worked out when the first row needs it.
struct Namer<'a, 'd> {
    res: &'a Resolver<'d>,
    at: &'a ShapeRef,
    shape: &'a Shape,
    named: Option<String>,
}

impl Namer<'_, '_> {
    fn get(&mut self) -> String {
        let (res, at, shape) = (self.res, self.at, self.shape);
        self.named.get_or_insert_with(|| shape_name(res, at, shape)).clone()
    }
}

/// The failure of a page the writer could not make: a bug it met stays a bug. `words` words the message.
pub(crate) fn export_failure(error: &ExportError, words: impl FnOnce(&str) -> String) -> Failure {
    match error {
        ExportError::Bug(why) => Failure::Bug(words(&bug_in_drawing(why))),
        other => Failure::Failed(words(&other.to_string())),
    }
}

/// The title of a web page whose caller gave none: the name of the drawing's file without its type (`plan` of `plan.vsdx`, and of `plan.drawio.svg`), else the drawing's own title when it has
/// one, else the name of the first page of the file.
pub fn default_title(path: Option<&Path>, doc: &Document, first_page: &str) -> String {
    let from_file = path.and_then(|p| p.file_name()).and_then(|n| n.to_str()).map(stem).filter(|s| !s.trim().is_empty());
    if let Some(name) = from_file {
        return crate::text::shown(name, MAX_NAME_CHARS);
    }
    let title = doc.title.trim();
    if !title.is_empty() && title != "Untitled" {
        return crate::text::shown(title, MAX_NAME_CHARS);
    }
    crate::text::shown(first_page, MAX_NAME_CHARS)
}

/// A file's name without its type: a diagram inside a picture (`.drawio.svg`, `.drawio.png`) has two dots in its type.
fn stem(name: &str) -> &str {
    for double in [".drawio.svg", ".drawio.png"] {
        if let Some(at) = name.len().checked_sub(double.len())
            && let Some(end) = name.get(at..)
            && end.eq_ignore_ascii_case(double)
        {
            return name.get(..at).unwrap_or(name);
        }
    }
    Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or(name)
}

/// The pages `pick` chooses: their `ID`s and names, in the order the drawing numbers them.
pub fn pick_pages(doc: &Document, pick: Pick<'_>) -> Result<Vec<(u32, String)>, Failure> {
    match pick {
        Pick::All => {
            let pages: Vec<(u32, String)> = doc.numbered_pages().filter(|p| !p.background).map(|p| (p.id, p.name.to_string())).collect();
            if !pages.is_empty() {
                return Ok(pages);
            }
            // Every page is a background page, so the first page stands in, as it does for a picture.
            doc.first_foreground_page().map(|p| vec![(p.id, p.name.to_string())]).ok_or_else(|| Failure::Bad("the drawing has no pages".to_owned()))
        }
        Pick::Only(ids) => {
            if ids.is_empty() {
                return Err(Failure::Bad("`pages` names no page: give page ids, or `all`".to_owned()));
            }
            if ids.len() > MAX_PAGE_LIST {
                return Err(Failure::Bad(format!("`pages` names more than {MAX_PAGE_LIST} pages")));
            }
            let wanted: HashSet<u32> = ids.iter().copied().collect();
            for id in ids {
                if doc.page(*id).is_none() {
                    return Err(Failure::Bad(format!("no page has id {id}")));
                }
            }
            let mut seen = HashSet::new();
            let pages: Vec<(u32, String)> =
                doc.numbered_pages().filter(|p| wanted.contains(&p.id) && seen.insert(p.id)).map(|p| (p.id, p.name.to_string())).collect();
            if pages.is_empty() { Err(Failure::Bad("`pages` names no page of the drawing".to_owned())) } else { Ok(pages) }
        }
    }
}

/// Writes the pages `request` picks of `doc` as one web page, drawn by `renderer` (its faces and its threads are the caller's).
pub fn make(doc: &Document, renderer: &mut Renderer, request: &Request<'_>) -> Result<WebPage, Failure> {
    let chosen = pick_pages(doc, request.pick)?;
    let in_file: HashSet<u32> = chosen.iter().map(|(id, _)| *id).collect();
    let mut gathered = Gathered::default();
    let mut pages: Vec<HtmlPage> = Vec::with_capacity(chosen.len());
    // One resolver for every shape of every page, so that what it builds is built once.
    let res = Resolver::new(doc);
    for (id, name) in &chosen {
        let data = match doc.page(*id) {
            Some(page) => gather_page(doc, &res, page, &in_file, request.details, &mut gathered),
            None => Vec::new(),
        };
        pages.push(HtmlPage { id: *id, name: name.clone(), data });
    }
    let options = HtmlOptions {
        title: request.title.to_owned(),
        lang: diacraft_doc::lang::stated_language(doc).map(|tag| tag.as_str().to_owned()),
        px_per_inch: 96.0,
        paper: Some(Rgba::WHITE),
        text: request.text,
        details: request.details,
        max_bytes: diacraft_render::export::MAX_EXPORT_BYTES,
        max_time: request.max_time,
    };
    let links = Arc::new(std::mem::take(&mut gathered.links));
    let made = export_html(renderer, doc, &pages, &links, &options, export_limits()).map_err(|e| export_failure(&e, str::to_owned))?;
    let refused = gathered.refused.saturating_add(made.dropped_links);
    let written = gathered.written.saturating_sub(made.dropped_links);
    Ok(WebPage {
        bytes: made.bytes,
        pages: chosen,
        links_written: written,
        links_refused: refused,
        data_rows: gathered.rows,
        data_rows_left_out: gathered.left_out,
        skipped: made.skipped,
    })
}

/// Reads the links and the shape data of every shape of `page` into `gathered`, and gives the page's table.
fn gather_page(doc: &Document, res: &Resolver<'_>, page: &Page, in_file: &HashSet<u32>, details: bool, gathered: &mut Gathered) -> Vec<DataRow> {
    let walk = Walk { doc, res, in_file, details };
    let owner = Owner::Page(page.id);
    // The shapes whose layers are all hidden are not drawn, so their rows are not in the table either; a group's members go by their own lists.
    let standing = layers::page_standing(doc, page.id).unwrap_or_default();
    let mut rows: Vec<DataRow> = Vec::new();
    // Depth first, in document order: the stack pops the last pushed first, so each level is pushed in reverse.
    let mut pending: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
    for (at, shape) in page.shapes.iter().enumerate().collect::<Vec<_>>().into_iter().rev() {
        pending.push((ShapeRef::top(owner, u32::try_from(at).unwrap_or(u32::MAX)), shape));
    }
    let mut visited = 0usize;
    while let Some((at, shape)) = pending.pop() {
        visited += 1;
        if visited > MAX_SHAPES_PER_PAGE {
            break;
        }
        if shape.del {
            continue;
        }
        if !standing.get(&shape.id).is_some_and(|standing| standing.hidden) {
            walk.shape(page.id, &at, shape, gathered, &mut rows);
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            for (i, child) in shape.children.iter().enumerate().collect::<Vec<_>>().into_iter().rev() {
                pending.push((at.child(u32::try_from(i).unwrap_or(u32::MAX)), child));
            }
        }
    }
    rows
}

/// What a shape is called in the data table: its alt text title, else its name, else the first characters of its text, else `Sheet.<id>`.
fn shape_name(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape) -> String {
    let alt = diacraft_doc::alt_text::read(res, &SheetRef::Shape(at.clone()));
    let title = alt.title.text.trim();
    if alt.title.has_text() && !title.is_empty() {
        return title.chars().take(MAX_NAME_CHARS).collect();
    }
    let named = shape.name.as_deref().filter(|n| !n.trim().is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.trim().is_empty()));
    if let Some(name) = named {
        return name.trim().chars().take(MAX_NAME_CHARS).collect();
    }
    let text = first_text(shape);
    if !text.is_empty() {
        return text;
    }
    format!("Sheet.{}", shape.id)
}

/// The first [`NAME_FROM_TEXT_CHARS`] characters of the shape's own text, with each run of white space (a line break too) as one space.
fn first_text(shape: &Shape) -> String {
    let Some(text) = &shape.text else { return String::new() };
    let mut out = String::new();
    let mut counted = 0usize;
    let mut space = false;
    'parts: for part in &text.parts {
        let piece: &str = match part {
            TextPart::Chars(s) => s,
            TextPart::Fld { text, .. } => text,
            _ => continue,
        };
        for c in piece.chars() {
            if c.is_whitespace() || c.is_control() {
                space = !out.is_empty();
                continue;
            }
            if space {
                out.push(' ');
                counted += 1;
                space = false;
            }
            if counted >= NAME_FROM_TEXT_CHARS {
                break 'parts;
            }
            out.push(c);
            counted += 1;
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/export/webpage/tests.rs"]
mod tests;
