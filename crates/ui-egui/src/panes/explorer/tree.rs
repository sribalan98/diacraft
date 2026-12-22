//! The rows Drawing Explorer's open folders hold, as one flat list in the order they are shown.
//!
//! Names are read only for an open folder, which sorts its rows by name, and a caption is built only for a row drawn.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::doc::{Document, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, ShapeType};
use diacraft_engine::draw::layers::{Layer, read_layers};
use diacraft_sort::SharedSort as _;

use super::Branch;
use crate::work;

/// What a row stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Node {
    Branch(Branch),
    Page(u32),
    /// A page's Shapes folder.
    Shapes(u32),
    /// A page's Layers folder.
    Layers(u32),
    Layer {
        page: u32,
        ix: u32,
    },
    Shape {
        page: u32,
        id: u32,
    },
    /// A group's Shapes folder, which holds its members.
    Members {
        page: u32,
        id: u32,
    },
    Style(u32),
    Master(u32),
}

/// Where a list of shapes is: the page, and the places of the groups that hold it (none for the page's own list).
struct Level {
    page: u32,
    path: Vec<u32>,
}

/// One row shown.
#[derive(Clone, Copy, Debug)]
pub(super) struct Line {
    pub node: Node,
    pub depth: usize,
    /// Whether the row opens: it has something to show under it.
    pub folder: bool,
    pub open: bool,
    /// For a shape, the list it is in (an index of [`Tree::levels`]) and its place there.
    at: Option<(usize, u32)>,
}

/// What the document says once for one revision of the drawing: the count of each branch, and the orders and captions worked out so far.
struct Facts {
    counts: [usize; 7],
    layers: HashMap<u32, Arc<Vec<Layer>>>,
    masters: HashMap<Branch, Arc<Vec<usize>>>,
    styles: Option<Arc<Vec<usize>>>,
    shapes: HashMap<(u32, Vec<u32>), Arc<Vec<u32>>>,
    captions: HashMap<(Node, Vec<u32>), String>,
}

/// The tree of one revision of the drawing with one set of folders open.
pub(super) struct Tree {
    /// The drawing's generation and revision it was made for: a file that is opened starts its revision at 1 again, so the revision alone is not the drawing.
    pub key: (u64, u64),
    /// The folds and unfolds it was made after.
    version: u64,
    facts: Facts,
    levels: Vec<Level>,
    pub lines: Vec<Line>,
}

impl Tree {
    /// A tree of `doc` with no rows yet: the branches are counted in one pass that builds no name.
    pub fn counted(doc: &Document, key: (u64, u64)) -> Tree {
        let mut counts = [0usize; 7];
        for page in doc.pages.iter() {
            counts[if page.background { Branch::BackgroundPages } else { Branch::ForegroundPages }.at()] += 1;
        }
        for master in doc.masters.iter() {
            counts[Branch::of_master(master.pattern_flags).at()] += 1;
        }
        counts[Branch::Styles.at()] = doc.styles.len();
        work::count(|w| w.explorer_scans += 1);
        let facts = Facts { counts, layers: HashMap::new(), masters: HashMap::new(), styles: None, shapes: HashMap::new(), captions: HashMap::new() };
        Tree { key, version: u64::MAX, facts, levels: Vec::new(), lines: Vec::new() }
    }

    /// Makes the rows again when a folder was opened or closed since they were made.
    pub fn lay_out(&mut self, doc: &Document, version: u64, open: &dyn Fn(Node) -> bool) {
        if self.version == version {
            return;
        }
        self.version = version;
        self.lines.clear();
        self.levels.clear();
        for branch in Branch::ALL {
            // A branch with nothing in it is not listed, except the foreground pages, which a drawing always has.
            let count = self.facts.counts[branch.at()];
            if count == 0 && branch != Branch::ForegroundPages {
                continue;
            }
            let node = Node::Branch(branch);
            let unfolded = open(node);
            self.push(node, 0, true, unfolded, None);
            if unfolded {
                self.branch_rows(doc, branch, open);
            }
        }
    }

    fn push(&mut self, node: Node, depth: usize, folder: bool, open: bool, at: Option<(usize, u32)>) {
        self.lines.push(Line { node, depth, folder, open, at });
    }

    fn branch_rows(&mut self, doc: &Document, branch: Branch, open: &dyn Fn(Node) -> bool) {
        match branch {
            Branch::ForegroundPages | Branch::BackgroundPages => {
                let background = branch == Branch::BackgroundPages;
                let pages: Vec<u32> = doc.pages.iter().filter(|p| p.background == background).map(|p| p.id).collect();
                for page in pages {
                    let node = Node::Page(page);
                    let unfolded = open(node);
                    self.push(node, 1, true, unfolded, None);
                    if unfolded {
                        self.page_folders(doc, page, open);
                    }
                }
            }
            Branch::Styles => {
                for at in self.style_order(doc).iter() {
                    if let Some(style) = doc.styles.get(*at) {
                        self.push(Node::Style(style.id), 1, false, false, None);
                    }
                }
            }
            kind => {
                for at in self.master_order(doc, kind).iter() {
                    if let Some(master) = doc.masters.get(*at) {
                        self.push(Node::Master(master.id), 1, false, false, None);
                    }
                }
            }
        }
    }

    /// A page's Shapes and Layers folders.
    fn page_folders(&mut self, doc: &Document, page: u32, open: &dyn Fn(Node) -> bool) {
        let Some(shapes) = doc.page(page).map(|p| &p.shapes) else { return };
        let any = shapes.iter().any(|s| !s.del);
        let unfolded = any && open(Node::Shapes(page));
        self.push(Node::Shapes(page), 2, any, unfolded, None);
        if unfolded {
            self.members(shapes, page, Vec::new(), 3, open);
        }
        let layers = self.layers_of(doc, page);
        let unfolded = !layers.is_empty() && open(Node::Layers(page));
        self.push(Node::Layers(page), 2, !layers.is_empty(), unfolded, None);
        if unfolded {
            for layer in layers.iter() {
                self.push(Node::Layer { page, ix: layer.ix }, 3, false, false, None);
            }
        }
    }

    /// The rows of the list `list`, which the groups at `path` hold, and of the groups in it that are open. A list is nested no deeper than a shape may be.
    fn members(&mut self, list: &ShapeList, page: u32, path: Vec<u32>, depth: usize, open: &dyn Fn(Node) -> bool) {
        if path.len() >= MAX_SHAPE_DEPTH {
            return;
        }
        let order = self.shape_order(list, page, &path);
        let level = self.levels.len();
        self.levels.push(Level { page, path: path.clone() });
        for place in order.iter().copied() {
            let Some(shape) = usize::try_from(place).ok().and_then(|at| list.get(at)) else { continue };
            let has_members = shape.kind == ShapeType::Group && shape.children.iter().any(|c| !c.del);
            let node = Node::Shape { page, id: shape.id };
            let unfolded = has_members && open(node);
            self.push(node, depth, has_members, unfolded, Some((level, place)));
            if !unfolded {
                continue;
            }
            let folder = Node::Members { page, id: shape.id };
            let unfolded = open(folder);
            self.push(folder, depth + 1, true, unfolded, None);
            if unfolded {
                let mut inner = path.clone();
                inner.push(place);
                self.members(&shape.children, page, inner, depth + 2, open);
            }
        }
    }

    /// The places of the shapes of a list that are not deleted, sorted by the name each row shows.
    fn shape_order(&mut self, list: &ShapeList, page: u32, path: &[u32]) -> Arc<Vec<u32>> {
        let key = (page, path.to_vec());
        if let Some(order) = self.facts.shapes.get(&key) {
            return Arc::clone(order);
        }
        let mut found: Vec<(u32, u32, Option<&str>)> = list
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.del)
            .filter_map(|(place, s)| u32::try_from(place).ok().map(|place| (place, s.id, name_of(s))))
            .collect();
        work::count(|w| w.explorer_sorted += found.len());
        found.shared_sort_by(|a, b| by_name((a.2, "sheet.", a.1), (b.2, "sheet.", b.1)));
        let order = Arc::new(found.into_iter().map(|(place, _, _)| place).collect::<Vec<_>>());
        self.facts.shapes.insert(key, Arc::clone(&order));
        order
    }

    /// The places in the document of the style sheets, sorted by name.
    fn style_order(&mut self, doc: &Document) -> Arc<Vec<usize>> {
        if let Some(order) = &self.facts.styles {
            return Arc::clone(order);
        }
        let mut found: Vec<(usize, u32, Option<&str>)> =
            doc.styles.iter().enumerate().map(|(at, s)| (at, s.id, nonempty(s.name.as_deref(), s.name_u.as_deref()))).collect();
        work::count(|w| w.explorer_sorted += found.len());
        found.shared_sort_by(|a, b| by_name((a.2, "style.", a.1), (b.2, "style.", b.1)));
        let order = Arc::new(found.into_iter().map(|(at, _, _)| at).collect::<Vec<_>>());
        self.facts.styles = Some(Arc::clone(&order));
        order
    }

    /// The places in the document of the masters of the branch `kind`, sorted by name.
    fn master_order(&mut self, doc: &Document, kind: Branch) -> Arc<Vec<usize>> {
        if let Some(order) = self.facts.masters.get(&kind) {
            return Arc::clone(order);
        }
        let mut found: Vec<(usize, u32, Option<&str>)> = doc
            .masters
            .iter()
            .enumerate()
            .filter(|(_, m)| Branch::of_master(m.pattern_flags) == kind)
            .map(|(at, m)| (at, m.id, nonempty(m.name.as_deref(), m.name_u.as_deref())))
            .collect();
        work::count(|w| w.explorer_sorted += found.len());
        found.shared_sort_by(|a, b| by_name((a.2, "master.", a.1), (b.2, "master.", b.1)));
        let order = Arc::new(found.into_iter().map(|(at, _, _)| at).collect::<Vec<_>>());
        self.facts.masters.insert(kind, Arc::clone(&order));
        order
    }

    /// The layers of a page, sorted by name.
    fn layers_of(&mut self, doc: &Document, page: u32) -> Arc<Vec<Layer>> {
        if let Some(layers) = self.facts.layers.get(&page) {
            return Arc::clone(layers);
        }
        // A table too long to read lists no layers, as the engine's commands refuse it in words.
        let mut layers = read_layers(doc, page).unwrap_or_default();
        work::count(|w| w.explorer_sorted += layers.len());
        layers.shared_sort_by(|a, b| by_name((Some(&a.name), "", a.ix), (Some(&b.name), "", b.ix)));
        let layers = Arc::new(layers);
        self.facts.layers.insert(page, Arc::clone(&layers));
        layers
    }

    /// The shape a row stands for, and the place of its list.
    pub fn shape_of<'d>(&self, doc: &'d Document, line: &Line) -> Option<&'d Arc<Shape>> {
        let (level, place) = line.at?;
        let level = self.levels.get(level)?;
        let list = if level.path.is_empty() {
            &doc.page(level.page)?.shapes
        } else {
            &doc.shape(&ShapeRef { owner: Owner::Page(level.page), path: level.path.clone() })?.children
        };
        list.get(usize::try_from(place).ok()?)
    }

    /// The shape's place in the document, for a shape's row.
    pub fn shape_ref(&self, line: &Line) -> Option<ShapeRef> {
        let (level, place) = line.at?;
        let level = self.levels.get(level)?;
        let mut path = level.path.clone();
        path.push(place);
        Some(ShapeRef { owner: Owner::Page(level.page), path })
    }

    /// The places of the list a shape's row is in and of the shape in it: what tells two shapes of one `ID` apart. Empty for any other row.
    fn place_of(&self, line: &Line) -> Vec<u32> {
        let Some((level, place)) = line.at else { return Vec::new() };
        let mut places = self.levels.get(level).map(|l| l.path.clone()).unwrap_or_default();
        places.push(place);
        places
    }

    /// The name of the layer a row stands for, as the document writes it.
    pub fn layer_name(&self, page: u32, ix: u32) -> Option<&str> {
        self.facts.layers.get(&page)?.iter().find(|l| l.ix == ix).map(|l| l.name.as_str())
    }

    /// The words of a row: built once for each revision, for the rows drawn alone.
    pub fn caption(&mut self, doc: &Document, line: &Line) -> String {
        let key = (line.node, self.place_of(line));
        if let Some(words) = self.facts.captions.get(&key) {
            return words.clone();
        }
        let words = match line.node {
            Node::Branch(branch) => format!("{} ({})", branch.title(), self.facts.counts[branch.at()]),
            Node::Shapes(_) | Node::Members { .. } => "Shapes".to_owned(),
            Node::Layers(_) => "Layers".to_owned(),
            node => full_name(self, doc, line).map_or_else(String::new, |name| {
                let cut = if matches!(node, Node::Layer { .. }) { 64 } else { 48 };
                diacraft_engine::shown(&name, cut)
            }),
        };
        if !matches!(line.node, Node::Branch(_) | Node::Shapes(_) | Node::Members { .. } | Node::Layers(_)) {
            work::count(|w| w.explorer_names += 1);
        }
        self.facts.captions.insert(key, words.clone());
        words
    }
}

/// The whole name of what a row stands for, as a rename box begins with it: a shape, a master or a style with no name by its `Sheet.<ID>`, `Master.<ID>` or `Style.<ID>`.
pub(super) fn full_name(tree: &Tree, doc: &Document, line: &Line) -> Option<String> {
    match line.node {
        Node::Page(id) => doc.page(id).map(|p| p.name.to_string()),
        Node::Shape { id, .. } => tree.shape_of(doc, line).map(|s| name_of(s).map_or_else(|| format!("Sheet.{id}"), str::to_owned)),
        Node::Layer { page, ix } => tree.layer_name(page, ix).map(str::to_owned),
        Node::Style(id) => doc
            .styles
            .iter()
            .find(|s| s.id == id)
            .map(|s| nonempty(s.name.as_deref(), s.name_u.as_deref()).map_or_else(|| format!("Style.{id}"), str::to_owned)),
        Node::Master(id) => {
            doc.master(id).map(|m| nonempty(m.name.as_deref(), m.name_u.as_deref()).map_or_else(|| format!("Master.{id}"), str::to_owned))
        }
        Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => None,
    }
}

/// The name, else the universal name, when it holds any text.
fn nonempty<'a>(name: Option<&'a str>, name_u: Option<&'a str>) -> Option<&'a str> {
    name.or(name_u).filter(|n| !n.is_empty())
}

fn name_of(shape: &Shape) -> Option<&str> {
    nonempty(shape.name.as_deref(), shape.name_u.as_deref())
}

/// The order of two rows: by name as text, letter by letter, letter case left out, a row with no name under `<word><ID>`, and rows of one name by `ID`.
fn by_name(a: (Option<&str>, &str, u32), b: (Option<&str>, &str, u32)) -> Ordering {
    letters(a).cmp(letters(b)).then_with(|| a.2.cmp(&b.2))
}

/// The letters a row is sorted by, without building its name.
fn letters<'a>((name, word, id): (Option<&'a str>, &'a str, u32)) -> impl Iterator<Item = char> + 'a {
    let unnamed = name.is_none();
    let digits = digits_of(id);
    name.into_iter()
        .flat_map(|n| n.chars().flat_map(char::to_lowercase))
        .chain(word.chars().filter(move |_| unnamed))
        .chain(digits.into_iter().skip_while(|d| *d == '\0').filter(move |_| unnamed))
}

/// The digits of a number, right-aligned, the places before them `\0`.
fn digits_of(mut number: u32) -> [char; 10] {
    let mut digits = ['\0'; 10];
    for slot in digits.iter_mut().rev() {
        *slot = char::from_digit(number % 10, 10).unwrap_or('0');
        number /= 10;
        if number == 0 {
            break;
        }
    }
    digits
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/explorer/tree/tests.rs"]
mod tests;
