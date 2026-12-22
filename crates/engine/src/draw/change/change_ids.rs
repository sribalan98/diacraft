//! Change Shape's new `ID`s: each changed shape takes one, and what reached the old shape by its `ID` reaches the new one in the same edit.
//! The rules, the names and the costs are in
//! `docs/commands/shapes.md`, "The shape's `ID`".
//!
//! `change_shapes` makes each change with the shape keeping its `ID`, and [`renumber`] gives the new `ID`s in one step at the end, so no evaluation
//! in between reads a reference to an `ID` that is gone. Each thing that follows the `ID` is a function of its own: [`give_ids`]; [`page_formulas`],
//! one walk of the page by the text rules of `remap.rs`, names included ([`resolved_names`],
//! [`InstanceScan`], [`Level::written`]); [`glue_rows`]; [`other_pages`], where a formula that names a changed shape becomes the constant of its
//! value; [`comment_anchors`]; [`follow_by_id`] for a rename; [`follow_names`] for the Org Chart's swaps, which keep the `ID`s; and
//! [`Follow::cell`] for a cell read before the change and written after it.

mod follow;
mod instance_scan;
mod level;

pub(in crate::draw) use follow::Follow;

use std::collections::{HashMap, HashSet};

use self::instance_scan::InstanceScan;
use self::level::Level;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Connect, Connects, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Page, Shape, ShapeList, ShapeRef, Sheet,
};
use diacraft_formula::{Index, Qualifier, Segment};
use diacraft_sort::SharedSort as _;

use crate::draw::remap::{cells, frozen, sheet_refs, splice, with_cells};
use crate::draw::{Problem, page_mut, shape_mut};

/// The longest `ID` in digits (`u32::MAX` has ten).
const MAX_DIGITS: usize = 10;

/// A shape a change replaced: where it is, the `ID` it had and the one it takes, and the name a formula reached it by before the change (its `NameU`, else its `Name`). The shape
/// at `at` holds the new name already. A shape with no name of its own, an instance of a master, was read by its master's stem and its `ID`: `stem` is that stem, as it was
/// before the change.
pub(in crate::draw) struct Move {
    pub(in crate::draw) at: ShapeRef,
    pub(in crate::draw) was: u32,
    pub(in crate::draw) now: u32,
    pub(in crate::draw) name: Option<Arc<str>>,
    pub(in crate::draw) stem: Option<Arc<str>>,
}

// ---------------------------------------------------------------------------------------------------------------------------- formulas

/// The pages by the names a formula's `Pages[..]` finds them by (`crates/calc/src/eval/references/names.rs` `page_named`): by `NameU` or `Name`, and by `NameU` alone for a number.
struct PageNames {
    any: HashMap<Arc<str>, u32>,
    universal: HashMap<Arc<str>, u32>,
}

/// The names that reached a changed shape, by level (the path of the parent, empty for the page's top level): each old name, and the name the shape has now (the same when it kept
/// its name). A name reaches the first shape of the level that holds it (`calc` `peer_names`: the `NameU`, else the `Name`), so a changed shape's old name is listed only when no
/// shape before it in its level held the name. **Each level that holds a changed shape is read once**, whatever the number of shapes changed in it.
type Reached = HashMap<Vec<u32>, Level>;

/// The changed shapes of one level: each one's place, its old name and new one, and its old `ID` and new one.
type Changed = Vec<(u32, Arc<str>, Arc<str>, u32, u32)>;

/// A changed shape of one level with no name of its own: its place, the stem of its master, its old `ID` and its new one.
type Instance = (u32, Arc<str>, u32, u32);

/// Sheets of a page that change: each by the path of its shape (`None` for the page's own sheet), and the sheet it becomes.
pub(in crate::draw) type Rewrites = Vec<(Option<Vec<u32>>, Arc<Sheet>)>;

impl PageNames {
    fn of(doc: &Document) -> PageNames {
        let (mut any, mut universal) = (HashMap::new(), HashMap::new());
        for p in doc.pages.iter() {
            if let Some(n) = &p.name_u {
                any.entry(Arc::clone(n)).or_insert(p.id);
                universal.entry(Arc::clone(n)).or_insert(p.id);
            }
            any.entry(Arc::clone(&p.name)).or_insert(p.id);
        }
        PageNames { any, universal }
    }

    fn page(&self, index: &Index) -> Option<u32> {
        match index {
            Index::Name(name) => self.any.get(name.as_ref()).copied(),
            Index::Number(n) => self.universal.get(n.to_string().as_str()).copied(),
        }
    }
}

/// The stem of the master of a shape that has no name of its own (what `<stem>.<ID>!` reads it by); `None` for a shape with a name, or none of a master.
pub(in crate::draw) fn stem_of(doc: &Document, shape: &Shape) -> Option<Arc<str>> {
    if shape.name_u.is_some() || shape.name.is_some() {
        return None;
    }
    diacraft_calc::master_stem(doc.master(shape.master?)?)
}

/// Gives the shapes `moves` names their new `ID`s, and makes everything listed in the module's documentation name them. `None` when there is nothing to give.
///
/// It costs one walk of each page whatever the number of shapes changed, one read of each level that holds a changed shape (its names), a test of
/// each formula's text before anything is read of it (`sheet.`, a `!` where a name changed, a `.<digits>!` where an `ID` did, and `pages[` on the
/// other pages), a lookup for each reference found, one pass over the page's `Connect` rows and one over the comments. A sheet, the list of rows and
/// a chunk of comments are copied only when something in them changes.
pub(in crate::draw) fn renumber(doc: &mut Document, page: u32, moves: &[Move]) -> Result<Option<Follow>, Problem> {
    if moves.is_empty() {
        return Ok(None);
    }
    let map: HashMap<u32, u32> = moves.iter().map(|m| (m.was, m.now)).collect();
    let reached = resolved_names(doc, page, moves)?;
    give_ids(doc, page, moves)?;
    let names = PageNames::of(doc);
    page_formulas(doc, page, &map, &names, &reached)?;
    glue_rows(doc, page, &map)?;
    other_pages(doc, page, &map, &names, reached.get(&Vec::new()))?;
    comment_anchors(doc, page, &map);
    Ok(Some(Follow { page, map, names, reached }))
}

/// Makes the formulas that named a shape of `moves` by its name name it by the name it has now, for a swap that keeps the `ID`s (the Org Chart's):
/// one walk of the page and of each other page, and none where no name changed. A shape keeps its `ID`, so a formula of another page still reaches it, and takes the new name.
pub(in crate::draw) fn follow_names(doc: &mut Document, page: u32, moves: &[Move]) -> Result<(), Problem> {
    let renamed = moves.iter().any(|m| {
        let now = doc.shape(&m.at).and_then(|shape| shape.name_u.as_ref().or(shape.name.as_ref()));
        m.name.is_some() && now != m.name.as_ref()
    });
    if !renamed {
        return Ok(());
    }
    let reached = resolved_names(doc, page, moves)?;
    rename_formulas(doc, page, &reached)
}

/// The formulas of the page, and of the other pages by `Pages[..]`, name each shape `reached` holds as it says.
fn rename_formulas(doc: &mut Document, page: u32, reached: &Reached) -> Result<(), Problem> {
    let names = PageNames::of(doc);
    let none = HashMap::new();
    page_formulas(doc, page, &none, &names, reached)?;
    let others: Vec<u32> = doc.pages.iter().map(|p| p.id).filter(|id| *id != page).collect();
    for on in others {
        let hits = walk(doc, on, |_, sheet| sheet_rewritten(sheet, page, &none, &names, None, reached.get(&Vec::new())))?;
        write_sheets(doc, on, hits)?;
    }
    Ok(())
}

/// Makes every formula of the drawing that read the shape of `moved` by its name, or by its master's stem and `ID`, read it by `Sheet.<ID>`; the shape holds its
/// new name already. `captured` is a whole name the shape takes and the `ID` of the shape of its level that read by it before: what read that shape goes on reading it by `Sheet.<ID>`.
/// The document's sheet and the styles are read too, which name a shape of a page by `Pages[..]`.
pub(in crate::draw) fn follow_by_id(doc: &mut Document, page: u32, moved: &Move, captured: Option<(Arc<str>, u32)>) -> Result<(), Problem> {
    let parent = moved.at.path.split_last().map(|(_, parent)| parent.to_vec()).unwrap_or_default();
    let mut reached = resolved_names(doc, page, std::slice::from_ref(moved))?;
    let level = reached.entry(parent).or_default();
    level.by_sheet_id = true;
    if let Some((name, id)) = captured {
        level.renames = true;
        level.captured.insert(name, id);
    }
    rename_formulas(doc, page, &reached)?;
    let names = PageNames::of(doc);
    let none = HashMap::new();
    let top = reached.get(&Vec::new());
    let next = |sheet: &Arc<Sheet>| sheet_rewritten(sheet, page, &none, &names, None, top);
    if let Some(sheet) = next(&doc.sheet) {
        doc.sheet = sheet;
    }
    let styles: Vec<(usize, Arc<Sheet>)> = doc.styles.iter().enumerate().filter_map(|(at, style)| next(&style.sheet).map(|s| (at, s))).collect();
    for (at, sheet) in styles {
        let style = doc.styles.get_mut(at).ok_or_else(|| Problem::failed("a style went away"))?;
        Arc::make_mut(style).sheet = sheet;
    }
    Ok(())
}

/// The next `ID` free on the page above `floor`: for a shape that is changed with no new instance (a connector), which takes no place of its own on the page.
pub(in crate::draw) fn next_free(doc: &Document, page: u32, floor: u32) -> Result<u32, Problem> {
    let highest = crate::draw::page_stats(doc, page).map_or(0, |(highest, _)| highest);
    highest.max(floor).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))
}

// ---------------------------------------------------------------------------------------------------------------------------- the shapes

fn give_ids(doc: &mut Document, page: u32, moves: &[Move]) -> Result<(), Problem> {
    for m in moves {
        shape_mut(doc, page, &m.at.path).ok_or_else(|| Problem::failed("a changed shape went away"))?.id = m.now;
    }
    Ok(())
}

fn resolved_names(doc: &Document, page: u32, moves: &[Move]) -> Result<Reached, Problem> {
    // The changed shapes of each level: their places, their old names and their new ones, and those with no name.
    let mut levels: HashMap<Vec<u32>, (Changed, Vec<Instance>)> = HashMap::new();
    for m in moves {
        let Some((place, parent)) = m.at.path.split_last() else { continue };
        match (m.name.clone(), m.stem.clone()) {
            (Some(old), _) => {
                let Some(shape) = doc.shape(&m.at) else { continue };
                let now = shape.name_u.clone().or_else(|| shape.name.clone()).unwrap_or_else(|| Arc::clone(&old));
                levels.entry(parent.to_vec()).or_default().0.push((*place, old, now, m.was, m.now));
            }
            (None, Some(stem)) => levels.entry(parent.to_vec()).or_default().1.push((*place, stem, m.was, m.now)),
            (None, None) => {}
        }
    }
    let mut out = Reached::new();
    for (parent, (mut changed, instances)) in levels {
        let list = if parent.is_empty() {
            &doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?.shapes
        } else {
            &doc.shape(&ShapeRef { owner: Owner::Page(page), path: parent.clone() }).ok_or_else(|| Problem::failed("a group went away"))?.children
        };
        // The names a formula may have read a changed shape by: its old name, and that name, a point and its old `ID`. And the names one may be written with after.
        let wholes: Vec<Arc<str>> = changed.iter().map(|(_, old, _, was, _)| Arc::from(format!("{old}.{was}"))).collect();
        let wanted: HashSet<Arc<str>> = changed.iter().map(|c| Arc::clone(&c.1)).chain(wholes.iter().map(Arc::clone)).collect();
        let written: HashSet<Arc<str>> =
            changed.iter().flat_map(|(_, old, now, _, id)| [Arc::clone(now), Arc::from(format!("{old}.{id}"))]).collect();
        let places: HashMap<u32, u32> = changed.iter().map(|c| (c.0, c.4)).collect();
        let mut scan = (!instances.is_empty()).then(|| InstanceScan::new(doc, &changed, &instances));
        // The first place a shape the change left alone holds each of the first names at, and the `ID` after the change of the first shape that holds each of the second.
        let mut first: HashMap<Arc<str>, u32> = HashMap::new();
        let mut after: HashMap<Arc<str>, u32> = HashMap::new();
        for at in 0..list.len().min(MAX_SHAPES_PER_PAGE) {
            crate::tally::draw::node_walked();
            let (Some(shape), Ok(place)) = (list.get(at), u32::try_from(at)) else { break };
            if let Some(scan) = scan.as_mut() {
                scan.note(place, shape);
            }
            let Some(name) = shape.name_u.as_ref().or(shape.name.as_ref()) else { continue };
            let id = match places.get(&place) {
                Some(new) => *new,
                None => {
                    if wanted.contains(name) {
                        first.entry(Arc::clone(name)).or_insert(place);
                    }
                    shape.id
                }
            };
            if written.contains(name) {
                after.entry(Arc::clone(name)).or_insert(id);
            }
        }
        changed.shared_sort_by_key(|c| c.0);
        let mut reached = Level { after, ..Level::default() };
        for (place, old, now, was, id) in changed {
            // The name alone reaches the first shape of the level that holds it.
            let alone = !reached.first.contains_key(&old) && first.get(&old).is_none_or(|p| *p >= place);
            reached.add(old, was, now, id, alone);
        }
        reached.others = wholes.into_iter().filter(|whole| !reached.first.contains_key(whole) && first.contains_key(whole)).collect();
        if let Some(scan) = scan {
            scan.finish(instances, &mut reached);
        }
        out.insert(parent, reached);
    }
    Ok(out)
}

/// Whether the text of a formula holds `needle` (lower-case ASCII) in any case.
pub(in crate::draw) fn holds(source: &str, needle: &[u8]) -> bool {
    source.as_bytes().windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle))
}

/// The `Pages[..]!Sheet.<id>!` references of a formula: the page the brackets name (as the parser reads them), where the digits start and end, and the `ID`. Not the ones in
/// a string or a quoted name (`diacraft_formula::page_index_spans` says where each `Pages[..]` is).
pub(crate) fn page_sheet_refs(source: &str) -> Vec<(Index, usize, usize, u32)> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    for span in diacraft_formula::page_index_spans(source) {
        // `]`, then `!`, then `Sheet.`, the digits and `!`.
        let bang = span.inside.end.saturating_add(1);
        if bytes.get(bang) != Some(&b'!') {
            continue;
        }
        let word = bang.saturating_add(1);
        let digits_at = word.saturating_add("Sheet.".len());
        if !bytes.get(word..digits_at).is_some_and(|w| w.eq_ignore_ascii_case(b"sheet.")) {
            continue;
        }
        let digits = bytes.get(digits_at..).map_or(0, |rest| rest.iter().take_while(|d| d.is_ascii_digit()).count());
        let end = digits_at.saturating_add(digits);
        let id = source.get(digits_at..end).filter(|_| (1..=MAX_DIGITS).contains(&digits)).and_then(|t| t.parse::<u32>().ok());
        if let (Some(id), Some(&b'!')) = (id, bytes.get(end)) {
            out.push((span.index, digits_at, end, id));
        }
    }
    out
}

/// The qualifier that names what the formula's `qualifier`, written `written`, reached among `level`, when the shape it reached has another name or, read by name and `ID`,
/// another `ID`: `None` for one that reaches no changed shape and one that needs no change.
fn new_qualifier(written: &str, qualifier: &Qualifier, level: &Level) -> Option<String> {
    if let Some(id) = level.captured_by(qualifier) {
        return Some(format!("Sheet.{id}"));
    }
    let read = level.read(qualifier)?;
    // An instance with no name of its own is read by its master's stem, which the change may have made another: it is named by its new `ID`.
    let Some(now) = read.now else { return Some(format!("Sheet.{}", read.new)) };
    if **now != *read.by {
        return Some(level.written(now, read.new));
    }
    // The name stays. A shape read by its name reads by it still; one read by name and `ID` takes the new `ID`, unless that makes another shape's whole name.
    if read.was? == read.new {
        return None;
    }
    let another = level.after.get(format!("{}.{}", read.by, read.new).as_str()).is_some_and(|holder| *holder != read.new);
    if another { Some(format!("Sheet.{}", read.new)) } else { with_id(written, read.new) }
}

/// `written`, a qualifier that ends in the `ID` a shape was read by (`Door.7`, `'Big disc.v2.7'`), with `new` in its place.
fn with_id(written: &str, new: u32) -> Option<String> {
    let text = written.trim_end();
    let (body, close) = text.strip_suffix('\'').map_or((text, ""), |body| (body, "'"));
    let (head, _) = body.rsplit_once('.')?;
    Some(format!("{head}.{new}{close}"))
}

/// Whether the segments of a qualifier are `Pages[<page>]`, naming page `page` as the calculation finds it.
fn names_page(on: &[Segment], page: u32, names: &PageNames) -> bool {
    matches!(on, [p] if p.name.eq_ignore_ascii_case("Pages") && p.index.as_ref().is_some_and(|i| names.page(i) == Some(page)))
}

/// Where the qualifier after `Pages[..]!` begins, for the reference that starts at `start`: `pages` is every `Pages[..]` of `source`, in the order of the text
/// (`diacraft_formula::page_index_spans`).
fn after_page(source: &str, pages: &[diacraft_formula::PageIndexSpan], start: usize) -> Option<usize> {
    let open = start.checked_add("Pages[".len())?;
    let found = pages.get(pages.binary_search_by_key(&open, |p| p.inside.start).ok()?)?;
    // `]`, then `!`, with blanks that the parser passes over.
    let rest = source.get(found.inside.end.checked_add(1)?..)?.trim_start().strip_prefix('!')?.trim_start();
    source.len().checked_sub(rest.len())
}

/// The formula of page `page` with each reference by name to a changed shape, `<old name>!`, naming it by the name it has now: a name of
/// `peers` (the names that reached a changed peer of the shape the formula is of), and a name after `Pages[<that page>]!`, which is looked for in `top` (those of the page's top
/// level). `None` when none does, and for a formula that does not parse.
fn renamed_refs(source: &str, page: u32, names: &PageNames, peers: Option<&Level>, top: Option<&Level>) -> Option<String> {
    let spans = diacraft_formula::reference_spans(source).ok()?;
    let pages = diacraft_formula::page_index_spans(source);
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for span in spans {
        // The qualifier that names the shape, where it begins, and the names it is looked for among.
        let (from, qualifier, level) = match span.reference.qualifiers.as_slice() {
            [one] => (Some(span.start), one, peers),
            [Qualifier::Path(on), shape] if names_page(on, page, names) => (after_page(source, &pages, span.start), shape, top),
            _ => continue,
        };
        // The qualifier is the text from `from` to the `!` before the path.
        let (Some(from), Some(bang)) = (from, span.segments.first().and_then(|s| s.name.start.checked_sub(1))) else { continue };
        if source.as_bytes().get(bang) != Some(&b'!') || from >= bang {
            continue;
        }
        if let Some(text) = source.get(from..bang).zip(level).and_then(|(written, level)| new_qualifier(written, qualifier, level)) {
            edits.push((from, bang, text));
        }
    }
    if edits.is_empty() { None } else { splice(source, edits) }
}

/// The formula of a cell of page `page` with each reference to a changed shape naming its new `ID`: `Sheet.<old>!`, and `Pages[<that page>]!Sheet.<old>!`. `None` when none
/// does.
fn rewritten(source: &str, page: u32, map: &HashMap<u32, u32>, names: &PageNames) -> Option<String> {
    let mut spans: Vec<(usize, usize, u32)> =
        sheet_refs(source).into_iter().filter_map(|(at, end, id)| map.get(&id).map(|new| (at, end, *new))).collect();
    for (index, at, end, id) in page_sheet_refs(source) {
        if let Some(new) = map.get(&id)
            && names.page(&index) == Some(page)
        {
            spans.push((at, end, *new));
        }
    }
    if spans.is_empty() {
        return None;
    }
    spans.sort_unstable_by_key(|s| s.0);
    let mut out = String::with_capacity(source.len().saturating_add(spans.len().saturating_mul(MAX_DIGITS)));
    let mut copied = 0_usize;
    for (at, end, new) in spans {
        out.push_str(source.get(copied..at)?);
        out.push_str(&new.to_string());
        copied = end;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// Whether a formula names a changed shape of page `page` by `Pages[<that page>]!Sheet.<old>!`, or by `Pages[<that page>]!<a name in top>!` (`top`: the names that reached
/// a changed shape of the page's top level).
fn names_changed(source: &str, page: u32, map: &HashMap<u32, u32>, names: &PageNames, top: Option<&Level>) -> bool {
    if page_sheet_refs(source).iter().any(|(index, _, _, id)| map.contains_key(id) && names.page(index) == Some(page)) {
        return true;
    }
    let Some(top) = top.filter(|t| !t.by_id.is_empty() || !t.instances.is_empty()) else { return false };
    let Ok(spans) = diacraft_formula::reference_spans(source) else { return false };
    spans.iter().any(|span| match span.reference.qualifiers.as_slice() {
        [Qualifier::Path(on), shape] => names_page(on, page, names) && top.reaches(shape),
        _ => false,
    })
}

/// A sheet of another page with each cell whose formula names a changed shape of page `page` made the constant of its value ([`other_pages`]); `None` when none is.
fn sheet_frozen(sheet: &Arc<Sheet>, page: u32, map: &HashMap<u32, u32>, names: &PageNames, top: Option<&Level>) -> Option<Arc<Sheet>> {
    let changed: Vec<(CellAddr, Cell)> = cells(sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            (holds(&formula.source, b"pages[") && names_changed(&formula.source, page, map, names, top))
                .then(|| frozen(cell))
                .flatten()
                .map(|c| (addr, c))
        })
        .collect();
    (!changed.is_empty()).then(|| with_cells(sheet, changed))
}

/// A formula of page `page` with its references to the changed shapes rewritten: by `ID` ([`rewritten`]), and by name where `peers` or `top` holds one ([`renamed_refs`]).
/// `None` when it does not change. A formula that holds no `sheet.`, and nothing a changed name or `ID` may be named by ([`Level::may_be_named_in`]), is not read further.
fn followed(source: &str, page: u32, map: &HashMap<u32, u32>, names: &PageNames, peers: Option<&Level>, top: Option<&Level>) -> Option<String> {
    let peers = peers.filter(|level| level.may_be_named_in(source));
    let top = top.filter(|level| level.may_be_named_in(source) && holds(source, b"pages["));
    let by_id = holds(source, b"sheet.");
    let by_name = peers.is_some() || top.is_some();
    if !by_id && !by_name {
        return None;
    }
    let ided = if by_id { rewritten(source, page, map, names) } else { None };
    let named = if by_name { renamed_refs(ided.as_deref().unwrap_or(source), page, names, peers, top) } else { None };
    named.or(ided)
}

/// A sheet of page `page` with its formulas that name the changed shapes rewritten ([`followed`]). `None` when no formula of it changes.
fn sheet_rewritten(
    sheet: &Arc<Sheet>,
    page: u32,
    map: &HashMap<u32, u32>,
    names: &PageNames,
    peers: Option<&Level>,
    top: Option<&Level>,
) -> Option<Arc<Sheet>> {
    let changed: Vec<(CellAddr, Cell)> = cells(sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            let source = followed(&formula.source, page, map, names, peers, top)?;
            let mut next = cell.clone();
            next.formula = Cell::with_formula(&source, None).formula;
            Some((addr, next))
        })
        .collect();
    if changed.is_empty() {
        return None;
    }
    Some(with_cells(sheet, changed))
}

/// The sheets of page `on` that change ([`Rewrites`]), found in one walk of it.
pub(in crate::draw) fn walk(
    doc: &Document,
    on: u32,
    mut rewrite: impl FnMut(Option<&[u32]>, &Arc<Sheet>) -> Option<Arc<Sheet>>,
) -> Result<Rewrites, Problem> {
    let p: &Page = doc.page(on).ok_or_else(|| Problem::failed("a page went away"))?;
    let mut hits: Rewrites = Vec::new();
    if let Some(sheet) = rewrite(None, &p.sheet) {
        hits.push((None, sheet));
    }
    let mut stack: Vec<(&ShapeList, usize)> = vec![(&p.shapes, 0)];
    let mut path: Vec<u32> = Vec::new();
    let mut nodes = 0_usize;
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        nodes = nodes.saturating_add(1);
        crate::tally::draw::node_walked();
        if nodes > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        if let Some(sheet) = rewrite(Some(&path), &shape.sheet) {
            hits.push((Some(path.clone()), sheet));
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    Ok(hits)
}

/// Writes the sheets [`walk`] found.
fn write_sheets(doc: &mut Document, on: u32, hits: Rewrites) -> Result<(), Problem> {
    for (path, sheet) in hits {
        match path {
            None => page_mut(doc, on).ok_or_else(|| Problem::failed("a page went away"))?.sheet = sheet,
            Some(path) => shape_mut(doc, on, &path).ok_or_else(|| Problem::failed("a shape went away"))?.sheet = sheet,
        }
    }
    Ok(())
}

/// The formulas of the page that name a changed shape name its new `ID`, in one walk of the page.
fn page_formulas(doc: &mut Document, page: u32, map: &HashMap<u32, u32>, names: &PageNames, reached: &Reached) -> Result<(), Problem> {
    let hits = walk(doc, page, |path, sheet| {
        // A name is looked for among the peers of the shape whose formula it is: the level of its parent.
        let peers = path.and_then(|p| p.split_last()).and_then(|(_, parent)| reached.get(parent));
        sheet_rewritten(sheet, page, map, names, peers, reached.get(&Vec::new()))
    })?;
    write_sheets(doc, page, hits)
}

/// The cells of every other page whose formulas name a changed shape through `Pages[..]` are made the constants of their values, one walk
/// of each page.
fn other_pages(doc: &mut Document, page: u32, map: &HashMap<u32, u32>, names: &PageNames, top: Option<&Level>) -> Result<(), Problem> {
    let others: Vec<u32> = doc.pages.iter().map(|p| p.id).filter(|id| *id != page).collect();
    for on in others {
        let hits = walk(doc, on, |_, sheet| sheet_frozen(sheet, page, map, names, top))?;
        write_sheets(doc, on, hits)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------- glue and comments

/// The page's `Connect` rows name the new `ID`s: one pass, and the list is made again only when a row changes.
fn glue_rows(doc: &mut Document, page: u32, map: &HashMap<u32, u32>) -> Result<(), Problem> {
    let p = doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?;
    if !p.connects.iter().any(|c| map.contains_key(&c.from_sheet) || map.contains_key(&c.to_sheet)) {
        return Ok(());
    }
    let rows: Vec<Connect> = p
        .connects
        .iter()
        .map(|c| {
            let mut row = c.clone();
            row.from_sheet = map.get(&c.from_sheet).copied().unwrap_or(c.from_sheet);
            row.to_sheet = map.get(&c.to_sheet).copied().unwrap_or(c.to_sheet);
            row
        })
        .collect();
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.connects = Connects::from_vec(rows);
    Ok(())
}

/// A comment on a changed shape is on the new one, and so is its link to data (Change Shape keeps the link).
fn comment_anchors(doc: &mut Document, page: u32, map: &HashMap<u32, u32>) {
    doc.comments.move_shapes(page, map);
    if doc.data_sets.names_shapes(page, |s| map.contains_key(&s)) {
        Arc::make_mut(&mut doc.data_sets).move_shapes(page, map);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/change/change_ids/tests.rs"]
mod tests;
