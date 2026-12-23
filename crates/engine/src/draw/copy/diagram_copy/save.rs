//! Save As draw.io: every page of a drawing as a draw.io file (M-OUT), by the mapping Copy as draw.io Diagram shares (`shape.rs`, `edge.rs`).
//!
//! The drawing is not changed. Pages are written in the drawing's order, background pages too, but a colour page goes back to a colour (`pages.rs`). A page's cells are written layer cell by
//! layer cell (`layers.rs`, and `stacking.rs` where the page's stacking needs a layer in several), each cell's in drawing order, a group's members right after it and its front cell (`front.rs`) after them. Nothing is written when the
//! writer refuses (W-R12).

mod drawing_budgets;

pub use drawing_budgets::DrawingBudgets;

use std::cell::RefCell;
use std::collections::HashMap;

use diacraft_doc::{Connect, Document, Owner, Page, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_mxfile::embed::Image;
use diacraft_mxfile::write_file::{BackgroundPage, File, FileCell, FileLimits, FileWriteError, Page as FilePage, write_file, write_image_file};
use diacraft_sort::SharedSort as _;

use super::front::{self, Entry};
use super::layers::Layers;
use super::outline;
use super::pages::{self, Sheet};
use super::shape::{Mapper, Node};
use super::stacking::{self, Stacking};
use super::{PX, data, picture, shape_refs};
use crate::draw::Problem;
use crate::draw::page_setup::measurement_units;
use crate::draw::read::Reader;
use crate::drawiofile::Written;
use crate::shown;

/// The most bytes of addresses the pictures of a file come to together: the reader's budget for pictures (S-R37).
const PICTURE_BYTES: usize = 256 * 1024 * 1024;

/// The choices of a save.
#[derive(Clone, Debug, Default)]
pub struct DrawioOptions {
    pub compressed: bool,
    pub agent: String,
}

/// What a save gives.
#[derive(Clone, Debug)]
pub struct DrawioSave {
    pub bytes: Vec<u8>,
    /// The summary; `name` is left empty for the route to set (the file's name as the person typed it).
    pub written: Written,
    pub pages: usize,
    pub cells: usize,
}

/// Of each top-level shape of a page: the place of its layer in the rows' order, and of the layer cell it is written on.
struct Places<'a> {
    layer: &'a [usize],
    cell: &'a [usize],
}

/// The cell ids of the shapes of one page: `s<ID>`, and `s<ID>_<n>` for the n-th that repeats an `ID`, as instances that inherit their members repeat each one's.
#[derive(Default)]
struct CellIds {
    /// The shapes of each `ID` that have an id.
    taken: HashMap<u32, u32>,
}

type Made = (Vec<diacraft_mxfile::write_file::Layer>, Vec<FileCell>);

impl CellIds {
    fn take(&mut self, shape: u32) -> String {
        let n = self.taken.entry(shape).or_insert(0);
        *n = n.saturating_add(1);
        crate::tally::draw::id_made();
        if *n == 1 { format!("s{shape}") } else { format!("s{shape}_{n}") }
    }
}

/// Every page of `doc` as a draw.io file (M-OUT), within the writer's caps `limits`. The drawing is not changed.
#[doc(hidden)]
pub fn save_drawio_within(doc: &Document, options: &DrawioOptions, limits: &FileLimits) -> Result<DrawioSave, Problem> {
    save_drawio_within_budgets(doc, options, limits, DrawingBudgets::default())
}

/// [`save_drawio_within`] written inside a picture of one of its pages (W-R14): the whole drawing in an SVG's `content` or a PNG's text chunk, `picture` being the export of that page.
#[doc(hidden)]
pub(crate) fn save_drawio_in_picture(
    doc: &Document,
    options: &DrawioOptions,
    limits: &FileLimits,
    picture: Image<'_>,
) -> Result<DrawioSave, Problem> {
    written_drawing(doc, options, limits, DrawingBudgets::default(), Some(picture))
}

/// [`save_drawio_within`] with all three drawing budgets given: for the tests that hold them small.
#[doc(hidden)]
pub fn save_drawio_within_budgets(
    doc: &Document,
    options: &DrawioOptions,
    limits: &FileLimits,
    budgets: DrawingBudgets,
) -> Result<DrawioSave, Problem> {
    written_drawing(doc, options, limits, budgets, None)
}

/// Every page of `doc` mapped to a file's cells and written, as a file or inside `picture`.
fn written_drawing(
    doc: &Document,
    options: &DrawioOptions,
    limits: &FileLimits,
    budgets: DrawingBudgets,
    picture: Option<Image<'_>>,
) -> Result<DrawioSave, Problem> {
    // A stencil holds masters and no page.
    if doc.pages.is_empty() && !doc.masters.is_empty() {
        return Err(Problem::failed("a stencil is not saved as a draw.io diagram"));
    }
    let reader = Reader::new(doc);
    let rows = outline::RowBudget::new(budgets.geometry);
    let point_rows = outline::RowBudget::new(budgets.points);
    let data_rows = outline::RowBudget::new(budgets.data);
    let colours: HashMap<u32, String> = doc.pages.iter().filter_map(|page| Some((page.id, pages::colour_page(&reader, page, &rows)?))).collect();
    let written_pages: Vec<&Page> = doc.pages.iter().map(|p| &**p).filter(|p| !colours.contains_key(&p.id)).collect();
    if written_pages.len() > limits.max_pages {
        return Err(Problem::too_large(format!("the drawing has {} pages, and the file holds at most {}", written_pages.len(), limits.max_pages)));
    }
    let page_ids = data::page_ids_of(doc, &written_pages);
    let mut written = Written::default();
    let mut pictures = picture::Pictures::new(PICTURE_BYTES);
    // The time is the drawing's own, which a save has just given it and an export has not (W-R2).
    let modified = doc.props.modified.as_deref().map(str::to_owned);
    let mut file = File { agent: options.agent.clone(), modified, compressed: options.compressed, vars: data::vars(doc), pages: Vec::new() };
    let mut cells = 0usize;
    for page in &written_pages {
        let sheet = pages::sheet(&reader, page.id);
        if sheet.scale_lost {
            let name = shown(&page.name, 120);
            written.note("drawio_write_scale_dropped", || name);
        }
        let mapper = Mapper {
            reader: &reader,
            height: sheet.height,
            ids: HashMap::new(),
            refs: shape_refs(page),
            glue: HashMap::new(),
            glued_to: page.connects.iter().map(|connect| connect.to_sheet).collect(),
            boxes: HashMap::new(),
            page_ids: page_ids.clone(),
            pictures,
            written,
            rows: &rows,
            point_rows: &point_rows,
            data_rows: &data_rows,
            hidden: RefCell::new(HashMap::new()),
        };
        let ((mut layers, page_cells), back) = one_page(doc, page, mapper, limits)?;
        (pictures, written) = back;
        let (background, background_page) = backgrounds(&reader, page, &colours, &page_ids);
        let page_data = data::page_data(&reader, page.id, &mut written, &data_rows, &mut layers)?;
        cells = cells.saturating_add(page_cells.len());
        file.pages.push(FilePage {
            id: format!("p{}", page.id),
            name: page.name.to_string(),
            units: measurement_units(&reader, page.id).code().to_owned(),
            width: PX * sheet.width / sheet.scale,
            height: PX * sheet.height / sheet.scale,
            scale: sheet.scale,
            background,
            background_page,
            data: page_data.properties,
            tags: page_data.tags,
            layers,
            cells: page_cells,
        });
    }
    if file.pages.is_empty() {
        // Never a file without a `diagram`.
        file.pages.push(FilePage { id: "p0".to_owned(), name: "Page-1".to_owned(), width: 850.0, height: 1100.0, scale: 1.0, ..FilePage::default() });
    }
    super::paper::hold_shapes(&mut file);
    for comment in doc.comments.iter() {
        let text = shown(&comment.text, 120);
        written.note("drawio_write_comment_dropped", || text);
    }
    written.pages = file.pages.len() as u64;
    let pages = file.pages.len();
    let bytes = match picture {
        Some(picture) => write_image_file(&file, picture, limits),
        None => write_file(&file, limits),
    }
    .map_err(|e| match e {
        // Every other refusal of the writer is of a size.
        FileWriteError::PictureUnreadable => Problem::failed(e.to_string()),
        _ => Problem::too_large(e.to_string()),
    })?;
    Ok(DrawioSave { bytes, written, pages, cells })
}

/// The background of a page: the colour of a colour page it names, or a link to the background page it names.
fn backgrounds(
    reader: &Reader<'_>,
    page: &Page,
    colours: &HashMap<u32, String>,
    page_ids: &data::PageIds,
) -> (Option<String>, Option<BackgroundPage>) {
    let Some(back) = page.back_page.filter(|back| *back != page.id) else { return (None, None) };
    if let Some(colour) = colours.get(&back) {
        return (Some(colour.clone()), None);
    }
    let link = page_ids.written.get(&back).map(|id| {
        let sheet: Sheet = pages::sheet(reader, back);
        BackgroundPage { id: id.clone(), width: PX * sheet.width / sheet.scale, height: PX * sheet.height / sheet.scale }
    });
    (None, link)
}

/// The layer cells and the cells of one page, and what the walk keeps between pages.
fn one_page<'d>(
    doc: &'d Document,
    page: &'d Page,
    mut mapper: Mapper<'_, 'd>,
    limits: &FileLimits,
) -> Result<(Made, (picture::Pictures<'d>, Written)), Problem> {
    let reader = mapper.reader;
    let owner = Owner::Page(page.id);
    let page_name = shown(&page.name, 120);
    let tops: Vec<(Node, &Shape)> = page
        .shapes
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.del && s.kind != ShapeType::Guide)
        .filter_map(|(k, s)| Some((Node::of(ShapeRef { owner, path: vec![u32::try_from(k).ok()?] }), &**s)))
        .collect();
    let sheets: Vec<(SheetRef, &Shape)> = tops.iter().map(|(node, s)| (node.sheet(), *s)).collect();
    let mut layers = Layers::read(doc, reader, page.id, &sheets, &mut mapper.written, &page_name)?;
    let mut places = Vec::with_capacity(tops.len());
    for (node, shape) in &tops {
        let (place, several) = layers.of(reader, &node.sheet(), shape)?;
        if several {
            mapper.count("drawio_write_layer_merged", shape);
        }
        places.push(place);
    }
    // The `Connect` rows first: a one-dimensional group that is glued is an edge, whose members are not written.
    glue_rows(&mut mapper, page);
    let stacked = stacked(&mapper, &tops, &places, layers.cells.len());
    if stacked.exceeded {
        let name = page_name.clone();
        mapper.written.note("drawio_write_order_changed", || name);
    }
    layers.stack(&stacked.cells);
    // Every cell and its id first, so that a connector names a shape written after it.
    let entries = page_entries(&mut mapper, &tops, Places { layer: &places, cell: &stacked.of }, &mut layers, limits, &page_name)?;
    let cells = front::cells(&mut mapper, entries)?;
    Ok(((layers.cells, cells), (mapper.pictures, mapper.written)))
}

/// The layer cells and each top-level shape's cell, for a page of `count` layer cells.
fn stacked(mapper: &Mapper<'_, '_>, tops: &[(Node, &Shape)], places: &[usize], count: usize) -> Stacking {
    stacking::stacking(places, count, || {
        // The rows looked through for where the shapes are do not come out of the write's own budget.
        let rows = outline::RowBudget::new(outline::DRAWING_ROWS);
        tops.iter().map(|(node, _)| stacking::extent(mapper, node, &rows)).collect()
    })
}

/// Copies the page's `Connect` rows into the mapper's glue.
fn glue_rows(mapper: &mut Mapper<'_, '_>, page: &Page) {
    for connect in page.connects.iter() {
        mapper.glue.entry(connect.from_sheet).or_default().push(Connect::clone(connect));
    }
}

/// The cells of the page's top-level shapes and their members, in writing order, with their ids.
fn page_entries<'d>(
    mapper: &mut Mapper<'_, 'd>,
    tops: &[(Node, &'d Shape)],
    places: Places<'_>,
    layers: &mut Layers,
    limits: &FileLimits,
    page_name: &str,
) -> Result<Vec<Entry>, Problem> {
    let reader = mapper.reader;
    let mut entries: Vec<Entry> = Vec::new();
    let mut fronts = front::Fronts::new();
    let mut ids = CellIds::default();
    let mut order: Vec<usize> = (0..tops.len()).collect();
    order.shared_sort_by_key(|i| places.cell.get(*i).copied().unwrap_or(0));
    for i in order {
        let (Some((node, _)), Some(place), Some(cell)) = (tops.get(i), places.layer.get(i), places.cell.get(i)) else { continue };
        // `None` is where the front cell of a group goes, after its members.
        let mut stack: Vec<Option<(Node, String)>> = vec![Some((node.clone(), layers.parent(*cell)))];
        while let Some(waiting) = stack.pop() {
            let Some((node, parent)) = waiting else {
                entries.push(Entry::Front);
                continue;
            };
            let Some(shape) = reader.resolver().shape(node.at()) else { continue };
            if shape.del || shape.kind == ShapeType::Guide {
                continue;
            }
            if entries.len() >= limits.max_cells_per_page {
                return Err(Problem::too_large(format!(
                    "the page \"{page_name}\" has more than the {} shapes a page of the file holds",
                    limits.max_cells_per_page
                )));
            }
            let id = ids.take(shape.id);
            if node.left_out.is_empty() {
                mapper.ids.entry(shape.id).or_insert_with(|| id.clone());
            }
            if node.base.path.len() > 1 || !node.left_out.is_empty() {
                // A member's own layer that is not its group's is not kept.
                let (own, several) = layers.of(reader, &node.sheet(), shape)?;
                let listed = shape.sheet.cell("LayerMember").is_some();
                if several || (listed && own != *place) {
                    mapper.count("drawio_write_layer_merged", shape);
                }
            }
            let fronted = fronts.needed(mapper, &node, shape);
            if fronted {
                stack.push(None);
            }
            stack.extend(stacking::members_written(mapper, &node, shape).into_iter().rev().map(|member| Some((member, id.clone()))));
            entries.push(Entry::Shape { node, id, parent, fronted });
        }
    }
    Ok(entries)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/save/tests.rs"]
mod tests;
