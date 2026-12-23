//! A page, or some of its shapes, as the elements of an Excalidraw scene. The shapes are read from the model here, and
//! `diacraft_scenejson::write` makes the elements. The drawing is not changed.
//!
//! The walk is the renderer's: back to front, a group's own drawing before its members or after them as its `DisplayMode` says, so that the scene is stacked as the page is. One paper inch is
//! 96 px, y down from the page's top. What the file has no place for is counted in [`Written`].

mod element;
mod form;
mod label;
mod look;
mod page_of;
pub(super) mod path;
mod picture;
mod words;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Document, Owner, Page, Shape, ShapeRef, ShapeType};
use diacraft_render::Renderer;
use diacraft_render::limits::MAX_BACKGROUNDS;
use diacraft_scenejson::Limits;
use diacraft_scenejson::write::{Group, Ink, Made, Scene, Stream, WriteError, Writer};

use super::outline::{DRAWING_ROWS, RowBudget};
use super::pages;
use super::shape::{Node, paint};
use crate::draw::Problem;
use crate::draw::layers::{Layer, MemberBudget, shape_layers_worked};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::drawiofile::Written;
use crate::shown;
use page_of::PageOf;

/// Scene pixels to a paper inch.
const PX: f64 = 96.0;

/// The most shapes the walk looks at, the members that instances repeat counted: more give more elements than a scene holds.
const MAX_NODES: usize = 400_000;

/// The longest name of a shape in a note, in characters.
const CASE_CHARS: usize = 120;

/// What a scene is made of.
pub struct SceneRequest<'a> {
    /// The page, with the background pages it shows.
    pub page: u32,
    /// Of the page only these shapes, with all inside them, and no background page.
    pub only: Option<&'a [u32]>,
    /// The budgets the scene stays within: the reader's.
    pub limits: &'a Limits,
    /// The time it is written at, milliseconds since 1970.
    pub now: i64,
}

/// A scene, the colour of its page, and what it could not keep.
pub struct SceneMade {
    pub scene: Scene,
    pub paper: Rgba,
    pub written: Written,
}

/// A shape to write, as the walk reaches it.
struct Item<'d> {
    /// Which of [`Mapper::sheets`] it is on.
    sheet: usize,
    /// How the rest of its page names it: `None` for a member of a master that an instance leaves out, which nothing on the page names.
    key: Option<Key>,
    node: Node,
    shape: &'d Arc<Shape>,
    /// The groups it is in, the deepest first.
    groups: Vec<Group>,
    stream: Stream,
    /// The colour of the one layer it is on, which lies over its own.
    tint: Option<Ink>,
}

/// An end of an arrow, to be held when every element is made.
struct Bind {
    arrow: Made,
    begin: bool,
    target: Key,
    /// Whether it is held at a point of the target, and not by the whole of it.
    inside: bool,
    /// The name of the arrow's shape.
    case: String,
}

/// What the walk of the pages keeps.
struct Mapper<'a, 'd> {
    reader: &'a Reader<'d>,
    renderer: &'a mut Renderer,
    writer: Writer<'a>,
    limits: &'a Limits,
    written: Written,
    /// The `Geometry` rows the write may still read.
    rows: &'a RowBudget,
    sheets: Vec<PageOf<'d>>,
    /// How high the page is, px.
    height: f64,
    members: MemberBudget,
    items: Rc<[Item<'d>]>,
    /// The place of each shape of the pages in `items`.
    at: HashMap<Key, usize>,
    /// The element an arrow can hold on to, for each shape that gave one.
    made: HashMap<Key, Made>,
    binds: Vec<Bind>,
    /// Whether a shape will give an element an arrow can hold on to, found once.
    holds: HashMap<Key, bool>,
    /// The label shape that is written as the text of a shape, by that shape: its place in `items`.
    labels: HashMap<Key, usize>,
    /// Those label shapes.
    with_their_owner: HashSet<Key>,
    pictures: picture::Known,
}

/// A step of the walk.
enum Step<'d> {
    Enter(Node, Vec<Group>),
    Draw(Item<'d>),
}

/// A shape of a page: which of [`Mapper::sheets`], and its `ID`.
type Key = (usize, u32);

impl<'d> Mapper<'_, 'd> {
    /// The shapes to begin at, in the order of the page: all of every page, or the shapes `only` names, each once and none inside another of them. A label shape that is the text of a shape
    /// named comes with it.
    fn tops(&self, only: Option<&[u32]>) -> Result<Vec<(usize, Node)>, Problem> {
        let Some(only) = only else {
            let of_page = |(sheet, of): (usize, &PageOf<'d>)| {
                let owner = Owner::Page(of.page.id);
                (0..u32::try_from(of.page.shapes.len()).unwrap_or(u32::MAX)).map(move |at| (sheet, Node::of(ShapeRef { owner, path: vec![at] })))
            };
            return Ok(self.sheets.iter().enumerate().flat_map(of_page).collect());
        };
        let Some((sheet, of)) = self.sheets.iter().enumerate().next_back() else { return Ok(Vec::new()) };
        let mut paths: Vec<&Vec<u32>> = Vec::new();
        for id in only {
            paths.push(&of.refs.get(id).ok_or_else(|| Problem::bad(format!("no shape {id} on the page")))?.path);
        }
        let named: HashSet<u32> = only.iter().copied().collect();
        paths.extend(of.refs.values().filter(|at| self.labelled_by(at).is_some_and(|owner| named.contains(&owner))).map(|at| &at.path));
        paths.sort_unstable();
        paths.dedup();
        let mut kept: Vec<&Vec<u32>> = Vec::new();
        for path in paths {
            // In this order a shape stands right after the one it is inside of, or after others inside of it.
            if kept.last().is_none_or(|outer| !path.starts_with(outer)) {
                kept.push(path);
            }
        }
        Ok(kept.into_iter().map(|path| (sheet, Node::of(ShapeRef { owner: Owner::Page(of.page.id), path: path.clone() }))).collect())
    }

    /// Every shape that draws something of its own, back to front.
    fn walk(&mut self, tops: Vec<(usize, Node)>) -> Result<Vec<Item<'d>>, Problem> {
        let mut items = Vec::new();
        let mut nodes = 0usize;
        for (sheet, top) in tops {
            let mut stack = vec![Step::Enter(top, Vec::new())];
            while let Some(step) = stack.pop() {
                match step {
                    Step::Draw(item) => items.push(item),
                    Step::Enter(node, groups) => {
                        nodes += 1;
                        if nodes > MAX_NODES {
                            let words = format!("it has more than {MAX_NODES} shapes");
                            return Err(refused(WriteError { class: "scenejson_too_complex", words }));
                        }
                        self.enter(sheet, node, groups, &mut stack)?;
                    }
                }
            }
        }
        Ok(items)
    }

    /// Queue a shape's own drawing and its members, what is drawn last first.
    fn enter(&mut self, sheet: usize, node: Node, groups: Vec<Group>, stack: &mut Vec<Step<'d>>) -> Result<(), Problem> {
        let reader = self.reader;
        let Some(shape) = reader.resolver().shape(node.at()) else { return Ok(()) };
        if shape.del || shape.kind == ShapeType::Guide {
            return Ok(());
        }
        let Some(page) = self.sheets.get(sheet).map(|of| of.page.id) else { return Ok(()) };
        let stream = Stream::of(page, shape.id);
        let members = reader.resolver().effective_members(node.at()).unwrap_or_default();
        let (hidden, tint) = self.layer_of(sheet, &node, shape)?;
        let inner = if members.is_empty() {
            groups
        } else {
            let mut inner = vec![self.writer.group(stream)];
            inner.extend(groups);
            inner
        };
        let mode = {
            let addr = diacraft_doc::CellAddr::direct("DisplayMode");
            if reader.is_set(&node.sheet(), &addr) { reader.addr_number(&node.sheet(), &addr) } else { 2.0 }
        };
        let key = node.left_out.is_empty().then_some((sheet, shape.id));
        let own = Step::Draw(Item { sheet, key, node: node.clone(), shape, groups: inner.clone(), stream, tint });
        // A group hides its own drawing at 0, and draws it behind its members at 1.
        let (behind, in_front) = match (hidden, mode) {
            (true, _) => (None, None),
            (false, mode) if members.is_empty() || mode >= 1.5 => (None, Some(own)),
            (false, mode) if mode >= 0.5 => (Some(own), None),
            _ => (None, None),
        };
        if hidden && members.is_empty() {
            self.count("excalidraw_write_hidden_left_out", shape);
        }
        stack.extend(in_front);
        stack.extend(members.into_iter().rev().map(|member| Step::Enter(node.child(member), inner.clone())));
        stack.extend(behind);
        Ok(())
    }

    /// Whether the layers of a shape hide it, and the colour that the one layer it is on lays over it.
    fn layer_of(&mut self, sheet: usize, node: &Node, shape: &Shape) -> Result<(bool, Option<Ink>), Problem> {
        let Some(of) = self.sheets.get(sheet).filter(|of| !of.layers.is_empty()) else { return Ok((false, None)) };
        let list = shape_layers_worked(self.reader.worked(), || node.sheet(), shape, &mut self.members)?;
        let on: Vec<&Layer> = of.layers.iter().filter(|layer| list.contains(&layer.ix)).collect();
        let tint = match on.as_slice() {
            [only] => only.colour.map(|(r, g, b)| Ink { colour: Rgba::rgb(r, g, b), transparency: only.transparency }),
            _ => None,
        };
        Ok((!on.is_empty() && on.iter().all(|layer| !layer.visible), tint))
    }

    /// A point of the page (drawing units, y up) in px, y down from the page's top.
    fn px(&self, sheet: usize, p: P) -> [f64; 2] {
        let scale = self.sheets.get(sheet).map_or(1.0, |of| of.scale);
        [PX * p.0 / scale, self.height - PX * p.1 / scale]
    }

    /// A length of the page, drawing units, in px.
    fn length(&self, sheet: usize, n: f64) -> f64 {
        PX * n / self.sheets.get(sheet).map_or(1.0, |of| of.scale)
    }

    fn number(&self, node: &Node, name: &str) -> f64 {
        let n = self.reader.number(&node.sheet(), name);
        if n.is_finite() { n } else { 0.0 }
    }

    /// The colour a cell of a shape holds.
    fn colour(&self, node: &Node, name: &str) -> Option<Rgba> {
        paint(self.reader, &node.sheet(), name).as_deref().and_then(Rgba::from_hex)
    }

    /// Counts one case of `class` for `shape`.
    fn count(&mut self, class: &'static str, shape: &Shape) {
        self.written.note(class, || case_of(shape));
    }

    /// Hold the ends of the arrows, every element being made. An end whose shape gave nothing to hold on to stays free, counted.
    fn bind(&mut self) {
        for Bind { arrow, begin, target, inside, case } in std::mem::take(&mut self.binds) {
            match self.made.get(&target) {
                Some(made) => self.writer.bind(arrow, begin, *made, inside),
                None => self.written.note("excalidraw_write_glue_dropped", || case),
            }
        }
    }
}

/// The elements of a page as [`SceneRequest`] asks for them.
pub fn make_scene(doc: &Document, renderer: &mut Renderer, request: &SceneRequest<'_>) -> Result<SceneMade, Problem> {
    let page = doc.page(request.page).ok_or_else(|| Problem::bad(format!("no page has id {}", request.page)))?;
    let reader = Reader::new(doc);
    let rows = RowBudget::new(DRAWING_ROWS);
    let height = {
        let sheet = pages::sheet(&reader, page.id);
        PX * sheet.height / sheet.scale
    };
    let mut written = Written { scene: true, pages: 1, ..Written::default() };
    let mut paper = Rgba::WHITE;
    let mut sheets: Vec<PageOf<'_>> = Vec::new();
    if request.only.is_none() {
        let behind: Vec<&Arc<Page>> = doc.background_chain(page.id).into_iter().take(MAX_BACKGROUNDS).collect();
        for left_out in doc.pages.iter().filter(|other| other.id != page.id && !behind.iter().any(|back| back.id == other.id)) {
            written.note("excalidraw_write_pages_left_out", || left_out.name.to_string());
        }
        for back in behind.into_iter().rev() {
            if let Some(colour) = pages::page_colour(&reader, back, &rows).as_deref().and_then(Rgba::from_hex) {
                // It covers what is behind it.
                paper = colour;
                sheets.clear();
            } else {
                sheets.push(PageOf::of(&reader, back, true)?);
            }
        }
    }
    sheets.push(PageOf::of(&reader, page, false)?);
    let mut mapper = Mapper {
        reader: &reader,
        renderer,
        writer: Writer::new(request.limits),
        limits: request.limits,
        written,
        rows: &rows,
        sheets,
        height,
        members: MemberBudget::default(),
        items: Rc::from([]),
        at: HashMap::new(),
        made: HashMap::new(),
        binds: Vec::new(),
        holds: HashMap::new(),
        labels: HashMap::new(),
        with_their_owner: HashSet::new(),
        pictures: picture::Known::default(),
    };
    let tops = mapper.tops(request.only)?;
    let items: Rc<[Item<'_>]> = mapper.walk(tops)?.into();
    mapper.at = items.iter().enumerate().filter_map(|(at, item)| Some((item.key?, at))).collect();
    mapper.items = Rc::clone(&items);
    mapper.find_labels();
    for item in items.iter() {
        mapper.write(item)?;
    }
    mapper.bind();
    let Mapper { writer, written, .. } = mapper;
    let scene = writer.finish(request.now).map_err(refused)?;
    Ok(SceneMade { scene, paper, written })
}

/// The words of a scene that is not written: the class of the reader's own refusal, and why.
pub(crate) fn refused(error: WriteError) -> Problem {
    let WriteError { class, words } = error;
    match class {
        "scenejson_too_complex" | "scenejson_too_large" | "scenejson_out_of_memory" => {
            Problem::too_large(format!("this page is too big to save safely ({class}): {words}"))
        }
        _ => Problem::failed(format!("this page could not be saved ({class}): {words}")),
    }
}

/// How a note names a shape.
fn case_of(shape: &Shape) -> String {
    let name = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
    name.map_or_else(|| format!("Sheet.{}", shape.id), |name| shown(name, CASE_CHARS))
}
