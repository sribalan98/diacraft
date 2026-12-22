//! What a package says twice, taken out of one package's copy before the content check compares it with the other.
//!
//! The rules are `docs/diacraft-format.md` 4.4: a content type given where a part had none, a property part typed as the drawing and a
//! relationships part typed by an `Override` ("A part's content type given where it had none"), and a page's `master` and `page` rows
//! that its shapes' `Master` and its `BackPage` imply ("A relationship row that the page's parts imply"). Whether a row is implied needs
//! the parts the row is about, and not the one part, so this reads both packages first and takes out of one package's copy of a stream
//! only the rows its own parts imply and the other package lacks. Nothing is added and nothing but rows and one value is changed: a row
//! that is not shown to be implied stays, so a doubt leaves a difference and never hides one. The reading never refuses: a stream or a
//! part that does not parse, is past the limits or does not say what the rule needs is left as it is.

mod index;
mod stream;

use index::Index;
use stream::content_types;

use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::limits::XML_DEPTH_CEILING;
use diacraft_container::xml::{El, Node, XmlLimits, parse_counted, to_bytes};
use diacraft_opc::Package;
use diacraft_opc::name::{fold, is_rels_part, rels_source, resolve};

use crate::ns::Scope;
use crate::passthrough::read_u32;

const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines
const OD: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const PK: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/";
/// The largest relationships part this reads: a page's holds a handful of rows, and one larger is compared as it is.
const MAX_RELS_BYTES: usize = 1 << 20;

/// What was taken out of one package's copy of what the check compares: bytes in place of a stream's or a part's own.
#[derive(Default)]
pub(super) struct Adjusted {
    /// `[Content_Types].xml`, when rows were taken out of it or a value set.
    pub content_types: Option<Vec<u8>>,
    /// Parts by their folded names, whose bytes are these in place of the package's own.
    pub parts: HashMap<String, Vec<u8>>,
}

// ------------------------------------------------------------------------------------------------------------------- F4: the content types

// ----------------------------------------------------------------------------------------------------------- F3: the rows of a page's relationships

/// A relationship row: its place among the children of the root, and what it says. `target` is the part it leads to, folded, for an internal one.
struct RelRow {
    child: usize,
    id: String,
    ty: String,
    target: Option<String>,
}

/// What is taken out of each package's copy before `a` and `b` are compared. Never refuses: what it cannot read it leaves as it is. The same part typed
/// by an `Override` in one package and a `Default` in the other stays a difference: the model does not record which a file used.
///
/// **What it costs.** The content types: one parse of each stream and a pass over the parts and the rows, `O(parts + rows)`. The relationships: only the
/// relationships parts the two packages hold differently, each of at most [`MAX_RELS_BYTES`], are parsed (twice at most: the part and its twin), and a
/// page's part is parsed once, only when one of its rows may be implied. Every parse is counted in `work` and bounded by the comparison's limits.
pub(super) fn adjust(a: &Package, b: &Package, limits: &XmlLimits, work: &mut Work) -> (Adjusted, Adjusted) {
    let mut out = (Adjusted::default(), Adjusted::default());
    content_types(a, b, limits, work, &mut out);
    relationships(a, b, limits, work, &mut out.0);
    relationships(b, a, limits, work, &mut out.1);
    out
}

fn count(work: &mut Work, steps: usize) {
    work.canon_steps = work.canon_steps.saturating_add(u64::try_from(steps).unwrap_or(u64::MAX));
}

/// The rows of a relationships part whose source is `source`, in order: the rows that have an `Id`, a `Type` and a `Target`.
fn rel_rows(root: &El, source: &str) -> Vec<RelRow> {
    let mut rows = Vec::new();
    for (child, node) in root.children.iter().enumerate() {
        let Node::El(row) = node else { continue };
        if !row.is("Relationship") {
            continue;
        }
        let (Some(id), Some(ty), Some(target)) = (row.attr("Id"), row.attr("Type"), row.attr("Target")) else { continue };
        let external = row.attr("TargetMode").is_some_and(|m| m.eq_ignore_ascii_case("External"));
        let target = if external { None } else { resolve(source, target).map(|t| fold(&t)) };
        rows.push(RelRow { child, id: id.to_owned(), ty: ty.to_owned(), target });
    }
    rows
}

/// The masters the shapes of a page part use, by `ID`: the `Master` of each `Shape` found through `Shapes` and `Shape`, as the reader finds shapes.
fn masters_used(bytes: &[u8], limits: &XmlLimits, work: &mut Work) -> Option<HashSet<u32>> {
    let tree = parse_counted(bytes, limits, work).ok()?;
    let scope = Scope::empty().enter(&tree);
    let mut used = HashSet::new();
    for child in tree.elements() {
        let sc = scope.enter(child);
        if sc.is(child, "Shapes") {
            shapes_used(child, &sc, &mut used, work, 0);
        }
    }
    Some(used)
}

fn shapes_used(shapes: &El, scope: &Scope, used: &mut HashSet<u32>, work: &mut Work, depth: usize) {
    // A tree the parser gave is never deeper than its ceiling: this is the same bound for the recursion, not a limit a file can reach.
    if depth > XML_DEPTH_CEILING {
        return;
    }
    for shape in shapes.elements() {
        count(work, 1);
        let sc = scope.enter(shape);
        if !sc.is(shape, "Shape") {
            continue;
        }
        if let Some(id) = shape.attr("Master").and_then(|v| read_u32(v).0) {
            used.insert(id);
        }
        for inner in shape.elements() {
            let isc = sc.enter(inner);
            if isc.is(inner, "Shapes") {
                shapes_used(inner, &isc, used, work, depth + 1);
            }
        }
    }
}

/// Takes out of `out` the rows of each page's relationships part in `x` that `x` implies and `y` has no row for.
fn relationships(x: &Package, y: &Package, limits: &XmlLimits, work: &mut Work, out: &mut Adjusted) {
    let (master_ty, page_ty) = (format!("{VIS}master"), format!("{VIS}page"));
    // Read when a row may be implied, once.
    let mut index: Option<Option<Index>> = None;
    for name in x.parts() {
        if !is_rels_part(name) {
            continue;
        }
        let Some(source) = rels_source(name).filter(|s| s != "/") else { continue };
        let (Some(mine), theirs) = (x.part(name), y.part(name)) else { continue };
        // The same bytes are the same rows; a page that the other package does not hold is a part it lacks.
        if theirs == Some(mine) || mine.len() > MAX_RELS_BYTES || x.part(&source).is_none() || y.part(&source).is_none() {
            continue;
        }
        count(work, 1);
        let Ok(root) = parse_counted(mine, limits, work) else { continue };
        if !root.is("Relationships") {
            continue;
        }
        let mine_rows = rel_rows(&root, &source);
        let their_rows = match theirs {
            None => Vec::new(),
            Some(t) if t.len() > MAX_RELS_BYTES => continue,
            Some(t) => match parse_counted(t, limits, work) {
                Ok(r) if r.is("Relationships") => rel_rows(&r, &source),
                _ => continue,
            },
        };
        let ids: HashSet<&str> = their_rows.iter().map(|r| r.id.as_str()).collect();
        let same: HashSet<(&str, &str)> = their_rows.iter().filter_map(|r| Some((r.ty.as_str(), r.target.as_deref()?))).collect();
        // The rows the other package has nothing like.
        let candidates: Vec<&RelRow> = mine_rows
            .iter()
            .filter(|r| (r.ty == master_ty || r.ty == page_ty) && !ids.contains(r.id.as_str()))
            .filter(|r| r.target.as_deref().is_some_and(|t| !same.contains(&(r.ty.as_str(), t))))
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let Some(index) = index.get_or_insert_with(|| Index::read(x, limits, work)).as_ref() else { continue };
        let key = fold(&source);
        let Some(&back) = index.back_of.get(&key) else { continue };
        let back_part = back.and_then(|id| index.page_part.get(&id));
        let used = if candidates.iter().any(|r| r.ty == master_ty) {
            let Some(ids) = x.part(&source).and_then(|bytes| masters_used(bytes, limits, work)) else { continue };
            ids.iter().filter_map(|id| index.master_part.get(id)).cloned().collect::<HashSet<String>>()
        } else {
            HashSet::new()
        };
        let implied: HashSet<usize> = candidates
            .iter()
            .filter(|r| {
                let target = r.target.as_deref();
                if r.ty == master_ty { target.is_some_and(|t| used.contains(t)) } else { target.is_some() && target == back_part.map(String::as_str) }
            })
            .map(|r| r.child)
            .collect();
        if implied.is_empty() {
            continue;
        }
        let mut root = root;
        let mut at = 0usize;
        root.children.retain(|_| {
            at += 1;
            !implied.contains(&(at - 1))
        });
        if let Ok(bytes) = to_bytes(&root, &[], &[], false) {
            out.parts.insert(fold(name), bytes);
        }
    }
}
