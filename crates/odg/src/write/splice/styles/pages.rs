//! A page's size, margins and orientation: they live in
//! the page layout of the page's master page, not in the page.
//!
//! A page whose master page and layout no other page uses has its layout edited in place, its own size never swapped for landscape. One whose master
//! page or layout another page uses gets a copy of both: the master page under its name with `_` and the lowest free number from 2, the layout under
//! the next free name in its prefix (`PM1` after `PM0`), and the page names the copy. A master page a page named before the save and
//! none names after is taken out; a page taken away leaves its master page and layout in the file, a project rule against R13. A background
//! page, and every page that names one, is planned by `backgrounds.rs`. A page whose master page or layout the file lacks is refused in words;
//! a resized page's shapes are placed against its height.

mod plan_added;

use std::collections::{HashMap, HashSet};

use super::super::super::changes::compare::{Diff, PageDiff};
use super::super::super::changes::structure::Slot;
use super::super::super::elements::frame::Editor;
use super::super::super::markup::scan::{Ask, Fam, LayoutDef, PartKind, Scan, ScanPage, scan_part_asking};
use super::super::super::styling::stylemap::{CellVal, Op, page_ops};
use super::super::super::styling::styles::{Ctx, Names};
use super::super::attrs::TagEdit;
use super::super::package::parts::Source;
use super::super::styles::backgrounds::{self, BackPlan, is_blank};
use super::super::{Splicer, escape_value};
use diacraft_doc::Document;

use super::super::super::{WriteError, WriteWork};
use crate::index::{PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::read::MasterInfo;
use crate::read::values::names::Ns;

use plan_added::plan_added;

/// The words of a new page for which the file has no master page without shapes to take the size from.
const NO_MASTER: &str = "a new page in a file whose pages all name a master page that holds shapes (a background page): the new page needs a master page with no shapes to take its size from";

/// The master page a page's edit writes into: a copy of its master page and layout, or the layout where it is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PagePlan {
    /// The page's place in the content part's scan: its `draw:page` element before the save. `None` for a page the save adds, which is written with the
    /// master page its plan makes.
    pub scan_page: Option<usize>,
    /// The place of the page's element among those of the part made (what the check of the bytes made looks at).
    pub made_page: usize,
    /// The page's master page (by name) and the layout it names.
    pub master: String,
    pub layout: String,
    /// The copies to make: the master page's new name and display name, and the new layout's name.
    pub split: Option<Split>,
    /// What is written into the layout (the copy's, or the one the page has).
    pub ops: Vec<Op>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Split {
    pub master: String,
    pub display: String,
    pub layout: String,
}

/// What the pages' size edits come to: where each is written, and the master pages the save leaves unnamed.
#[derive(Clone, Debug, Default)]
pub(crate) struct PagesPlan {
    pub plans: Vec<PagePlan>,
    /// The master pages (by their place among the master pages of `styles.xml`, and name) that no page names after the save, taken out.
    pub unnamed_masters: Vec<(usize, String)>,
    /// The master page each page the save adds names, by the page's place in the model, with the place of its element among those of the part made.
    pub new_masters: HashMap<usize, (usize, String)>,
    /// What the save does to the master pages of background pages, and which pages that touches.
    pub back: std::sync::Arc<BackPlan>,
    /// The names of the master pages of `styles.xml` in the order the part made has them, when the plan changed which there are: what the index of the save finds each background page by.
    pub order: Vec<String>,
}

/// What a copy of a master page needs named: the names in use and a cursor for each master page that only moves on.
pub(super) struct Namer {
    taken: HashSet<String>,
    suffixes: HashMap<String, HashSet<u64>>,
    cursor: HashMap<String, u64>,
    names: Names,
}

impl Namer {
    /// The names of the master pages and layouts of `styles.xml`: found once, so that a name is the lowest number from 2 that is not in use by a cursor that only moves
    /// on, and not by a walk from 2 for each split (a part of many `Default_2` to `Default_k` made each split walk k names). Each name looked at and each number tried is a
    /// step, and the steps are capped.
    fn of(styles: &super::super::super::markup::scan::Scan, work: &mut WriteWork) -> Result<Namer, WriteError> {
        let taken: HashSet<String> = styles.pages.iter().filter_map(|m| m.name.clone()).collect();
        let mut suffixes: HashMap<String, HashSet<u64>> = HashMap::new();
        for name in taken.iter() {
            work.master_name_tries += 1;
            if !work.step() {
                work.check_steps()?;
            }
            if let Some((base, n)) = name.rsplit_once('_').and_then(|(b, n)| Some((b, n.parse::<u64>().ok()?))) {
                suffixes.entry(base.to_owned()).or_default().insert(n);
            }
        }
        let mut names = Names::default();
        names.add_all(styles.layouts.iter().map(|l| (Fam::Layout, l.name.as_str())).chain(styles.defs.iter().map(|d| (d.family, d.name.as_str()))));
        Ok(Namer { taken, suffixes, cursor: HashMap::new(), names })
    }

    /// The copy of the master page `master` (shown as `master_page`) that the next split makes: its name (the lowest number from 2 not in use after the name), its
    /// display name and the new layout's name.
    fn copy(&mut self, master: &str, master_page: &ScanPage, work: &mut WriteWork) -> Result<Split, WriteError> {
        let next = self.cursor.entry(master.to_owned()).or_insert(2);
        let none = HashSet::new();
        let used = self.suffixes.get(master).unwrap_or(&none);
        while used.contains(next) {
            work.master_name_tries += 1;
            if !work.step() {
                work.check_steps()?;
            }
            *next += 1;
        }
        work.master_name_tries += 1;
        if !work.step() {
            work.check_steps()?;
        }
        let new_master = (*next, format!("{master}_{next}"));
        *next += 1;
        if !self.taken.insert(new_master.1.clone()) {
            return Err(refuse("master pages whose names the copy of a master page would repeat"));
        }
        let display = format!("{} {}", master_page.display.as_deref().unwrap_or(master), new_master.0);
        Ok(Split { master: new_master.1, display, layout: self.names.next(Fam::Layout) })
    }
}

impl Editor<'_, '_> {
    /// Points the `draw:page` at `page` to the master page `name`.
    pub(crate) fn set_master(&mut self, page: &ScanPage, name: &str) -> Result<(), WriteError> {
        let mut tag = TagEdit::untracked(self.bytes, page.open, page.scope, self.work)?;
        self.work.charge_attribute(self.limits)?;
        match tag.find(&mut self.scopes, Ns::Draw, "master-page-name", self.work) {
            Some(at) => tag.set(&mut self.splicer, at, name),
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "master-page-name", name),
        }
    }

    /// Writes the plans into `styles.xml`: for each, the layout where it is, or the copies of the master page and the layout; and takes out the master
    /// pages the save leaves unnamed. Gives the places of the master pages (by their order among the part's) that a copy was put
    /// after and those taken out, which shift those after them.
    pub(crate) fn write_pages(
        &mut self,
        pages: &PagesPlan,
        masters: &[ScanPage],
        layouts: &[LayoutDef],
    ) -> Result<(Vec<usize>, Vec<usize>), WriteError> {
        let plans = &pages.plans;
        let mut inserted = Vec::new();
        // The layouts and the master pages are indexed by name once, and each plan is one look in each, charged as a step.
        let layout_at: HashMap<&str, usize> = layouts.iter().enumerate().rev().map(|(i, l)| (l.name.as_str(), i)).collect();
        let master_at: HashMap<&str, usize> = masters.iter().enumerate().rev().filter_map(|(i, m)| Some((m.name.as_deref()?, i))).collect();
        for plan in plans {
            if !self.work.step() || !self.work.step() {
                self.work.check_steps()?;
            }
            let layout = layout_at
                .get(plan.layout.as_str())
                .and_then(|i| layouts.get(*i))
                .ok_or(WriteError::Mismatch("a layout the plan names is not in the part"))?;
            let props = layout.props.ok_or(refuse("a page layout with no properties element"))?;
            let mut wrote = Vec::new();
            let Some(split) = &plan.split else {
                let source = self.bytes;
                let mut tag = TagEdit::untracked(source, props.open, props.scope, self.work)?;
                let mut ctx = Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: self.unit };
                ctx.write_ops(&mut tag, &mut self.splicer, &plan.ops, &mut wrote)?;
                continue;
            };
            // The layout's copy, with the edit made in it, put after the layout.
            let unit = self.bytes.get(layout.lead..layout.end).ok_or(WriteError::Mismatch("a layout that is not in the part"))?;
            let shift = |p: (usize, usize)| (p.0.saturating_sub(layout.lead), p.1.saturating_sub(layout.lead));
            let mut sub = Splicer::new(unit);
            let name_at = shift(layout.name_value);
            sub.replace(name_at.0, name_at.1, escape_value(&split.layout, b'"'));
            let mut tag = TagEdit::untracked(unit, shift(props.open), props.scope, self.work)?;
            self.ctx().write_ops(&mut tag, &mut sub, &plan.ops, &mut wrote)?;
            let copy = String::from_utf8(sub.apply(self.work, self.limits)?).map_err(|_| WriteError::Mismatch("a layout that is not text"))?;
            self.splicer.insert(layout.end, copy);
            // The master page's copy, naming the new layout, put after the master page.
            let at = *master_at.get(plan.master.as_str()).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?;
            let master = masters.get(at).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?;
            let unit = self.bytes.get(master.lead..master.end).ok_or(WriteError::Mismatch("a master page that is not in the part"))?;
            let shift = |p: (usize, usize)| (p.0.saturating_sub(master.lead), p.1.saturating_sub(master.lead));
            let mut sub = Splicer::new(unit);
            let mut tag = TagEdit::untracked(unit, shift(master.open), master.scope, self.work)?;
            for (local, value) in
                [("name", split.master.as_str()), ("display-name", split.display.as_str()), ("page-layout-name", split.layout.as_str())]
            {
                self.work.charge_attribute(self.limits)?;
                match tag.find(&mut self.scopes, Ns::Style, local, self.work) {
                    Some(found) => tag.set(&mut sub, found, value)?,
                    None => tag.add(&mut sub, &mut self.scopes, self.work, Ns::Style, local, value)?,
                }
            }
            let copy = String::from_utf8(sub.apply(self.work, self.limits)?).map_err(|_| WriteError::Mismatch("a master page that is not text"))?;
            self.splicer.insert(master.end, copy);
            inserted.push(at);
        }
        let mut removed = Vec::new();
        for (i, _) in &pages.unnamed_masters {
            let master = masters.get(*i).ok_or(WriteError::Mismatch("a master page the plan takes out is not in the part"))?;
            self.splicer.remove(master.lead, master.end);
            removed.push(*i);
        }
        Ok((inserted, removed))
    }
}

fn refuse(words: &'static str) -> WriteError {
    WriteError::Unsupported(words)
}

/// The page layout's cells of a page as text, in the order of the cells: what two pages that a master page serves have in common (a formula as what it came to).
/// `Err` for a cell with no value a layout says.
fn layout_key(sheet: &diacraft_doc::Sheet) -> Result<String, &'static str> {
    let mut key = String::new();
    for name in super::super::super::styling::stylemap::PAGE_CELLS {
        match sheet.cell(name) {
            Some(cell) => {
                let v = CellVal::of_page(cell)?;
                key.push_str(&format!("{name}={}|{:?}|{:?};", v.text, v.number.map(f64::to_bits), v.unit));
            }
            None => key.push_str(&format!("{name}=;")),
        }
    }
    Ok(key)
}

/// Works out, for each page whose size was edited and for each page the model added, what is written where. Scans both parts of the original: the pages' master pages in
/// `content.xml`, the master pages and layouts in `styles.xml`.
///
/// **A page the model adds names a master page**: one a page of the drawing already has, as the save leaves it, when that page has the same
/// layout cells (a page copied from another, which is the common case, names the other's master page); else a copy of a master page with no shapes and its layout, made as R13 says
/// for a page resized, with the layout edited to the new page's size. The copy is made from the master page of the nearest page before the new one that has one with no shapes (else
/// the first), and what it is edited by is the new page's cells against that page's in the file; a copy made for one new page is the one another new page of the same size names.
///
/// **Which pages share a layout** is counted through every master page that names it: a layout two master pages name serves the pages of both. A page
/// that moves to a copy is taken from the count of the master page it left and of the layout that master page names, and from no other, so a page of
/// another master page that names the same layout still reaches it. A layout is never left unnamed: the last page that reaches it is edited in place,
/// and its master page keeps naming it. A layout a background's master page names is never edited in place under a page that is not planned there.
pub(crate) fn plan(
    source: &mut Source<'_, '_>,
    diff: &Diff,
    doc: &Document,
    (held, masters): (&ShapeIndex, &[MasterInfo]),
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<PagesPlan, WriteError> {
    backgrounds::check_back_pages(doc, work)?;
    // Whether the drawing or the file has a background page, whose master pages `backgrounds.rs` plans.
    let backed = doc.pages.iter().any(|p| p.background) || masters.iter().any(|m| m.page.is_some() || m.copy_of.is_some());
    let edited: Vec<&PageDiff> =
        diff.pages.iter().filter(|p| p.held_at.is_some() && p.size.is_some() && matches!(p.source, PageSource::Page(_))).collect();
    let added: Vec<&PageDiff> = diff.pages.iter().filter(|p| p.held_at.is_none() && matches!(p.source, PageSource::Page(_))).collect();
    if !backed && edited.is_empty() && added.is_empty() {
        return Ok(PagesPlan::default());
    }
    let (content, styles) = scan_parts(source, limits, work)?;
    let made_page = made_pages(diff, work)?;
    // The pages the save takes away name no master page after it.
    let deleted: HashSet<usize> = diff.structure.deleted.iter().copied().collect();
    let mut users = master_users(&content, &deleted);
    // **A project rule against R13**: a master page or layout that only a page taken away named is **kept**. R13 says a master page or layout that no
    // page names after a save is removed, which is written for a resize; here the count with the pages taken away already out is what the master pages were "named by
    // before", so a master page only a deleted page named reads as one nothing named before, an orphaned style that stays as it was. (A row of the check list is owed
    // for what the application does.)
    let before_users = users.clone();
    let (mut layout_pages, by_name) = layout_reach(&styles, &users);
    let mut namer = Namer::of(&styles, work)?;
    // A layout is looked up by name, and the layouts' count by the same.
    let layouts: HashMap<&str, &LayoutDef> = styles.layouts.iter().map(|l| (l.name.as_str(), l)).collect();
    let mut plans = Vec::new();
    let mut back = BackPlan::default();
    if backed {
        let inputs = backgrounds::Inputs { doc, diff, held, masters, content: &content, part_layouts: &layouts };
        back = backgrounds::plan(&inputs, &mut users, &mut namer.names, limits, work)?;
    }
    // The layouts the master pages of background pages name: none is edited in place under a page planned here.
    let backing: HashSet<&str> = masters.iter().filter(|m| m.page.is_some() || m.copy_of.is_some()).filter_map(|m| m.layout.as_deref()).collect();
    let edited: Vec<&PageDiff> = edited.into_iter().filter(|p| !back.handled.contains(&p.page_at)).collect();
    let added: Vec<&PageDiff> = added.into_iter().filter(|p| !back.handled.contains(&p.page_at)).collect();
    for page in edited {
        let (scan_at, master, layout, master_page) = edited_master(page, &content, &styles, &by_name, &layouts)?;
        let size = page.size.as_ref().ok_or(WriteError::Mismatch("a page plan for a page whose size was not edited"))?;
        let ops = page_ops(&size.changes).map_err(WriteError::Unsupported)?;
        // Another page reaches the layout, by this master page or by another that names it, or a master page of a background page does.
        let shared = layout_pages.get(layout.as_str()).copied().unwrap_or(0) > 1 || backing.contains(layout.as_str());
        let split = if shared {
            let split = namer.copy(&master, master_page, work)?;
            // The page leaves this master page and, with it, this master page's way to the layout; the pages of the others still reach it.
            if let Some(n) = users.get_mut(master.as_str()) {
                *n = n.saturating_sub(1);
            }
            if let Some(n) = layout_pages.get_mut(layout.as_str()) {
                *n = n.saturating_sub(1);
            }
            Some(split)
        } else {
            None
        };
        plans.push(PagePlan {
            scan_page: Some(scan_at),
            made_page: made_page
                .get(&Slot::Old(scan_at))
                .copied()
                .ok_or(WriteError::Mismatch("a page that was edited is not among the pages the save leaves"))?,
            master,
            layout,
            split,
            ops,
        });
    }
    let new_masters = added_masters(
        super::PlanAdded {
            added: &added,
            diff,
            doc,
            content: &content,
            styles: (&styles, masters),
            layouts: (&by_name, &layouts),
            namer: &mut namer,
            plans: &mut plans,
            made_page: &made_page,
            work,
        },
        &back,
    )?;
    // What the save leaves unnamed: a master page a page named and none names now, shapeless, and no master page of a background page.
    // The model writer makes its package with a master page `Default` for the pages to name. It is taken out too when each page names another.
    let made_default = backed && work.model_path && crate::write::model::slot_pages(doc).is_empty();
    let unnamed_masters = unnamed_masters(&styles, masters, &before_users, &users, &by_name, &back, made_default);
    if backed {
        back.dead_layouts = dead_layouts(&styles, &back, &plans, &unnamed_masters, work)?;
    }
    let order = if back.any() { master_order(&styles, &back, &plans, &unnamed_masters, work)? } else { Vec::new() };
    Ok(PagesPlan { plans, unnamed_masters, new_masters, back: std::sync::Arc::new(back), order })
}

fn scan_parts(source: &mut Source<'_, '_>, limits: &Limits, work: &mut WriteWork) -> Result<(Scan, Scan), WriteError> {
    let ask = Ask { styles: true, ..Ask::default() };
    let mut scanned = Vec::new();
    for (name, kind) in [("content.xml", PartKind::Content), ("styles.xml", PartKind::Styles)] {
        let bytes = source.part(name, work)?.ok_or(refuse("a page whose master page is in a part the package lacks"))?;
        if diacraft_container::xml_scan::is_utf16(&bytes) {
            return Err(refuse("a change to a part written in UTF-16"));
        }
        scanned.push(scan_part_asking(&bytes, kind, &ask, limits, work)?);
    }
    let (Some(styles), Some(content)) = (scanned.pop(), scanned.pop()) else {
        return Err(refuse("a page whose master page is in a part the package lacks"));
    };
    Ok((content, styles))
}

fn made_pages(diff: &Diff, work: &mut WriteWork) -> Result<HashMap<Slot, usize>, WriteError> {
    // Where each element of the file is after the save.
    let mut made_page: HashMap<Slot, usize> = HashMap::new();
    made_page
        .try_reserve(diff.structure.order.len())
        .map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: diff.structure.order.len() as u64 })?;
    for (place, slot) in diff.structure.order.iter().enumerate() {
        made_page.insert(*slot, place);
    }
    work.page_steps = work.page_steps.saturating_add(diff.structure.order.len() as u64);
    work.check_steps()?;
    Ok(made_page)
}

fn master_users(content: &Scan, deleted: &HashSet<usize>) -> HashMap<String, usize> {
    let mut users: HashMap<String, usize> = HashMap::new();
    for (i, page) in content.pages.iter().enumerate() {
        if deleted.contains(&i) {
            continue;
        }
        if let Some(m) = page.master.as_deref() {
            *users.entry(m.to_owned()).or_insert(0) += 1;
        }
    }
    users
}

fn layout_reach<'a>(styles: &'a Scan, users: &HashMap<String, usize>) -> (HashMap<&'a str, usize>, HashMap<&'a str, usize>) {
    // The pages that reach each layout, through every master page that names it.
    let mut layout_pages: HashMap<&str, usize> = HashMap::new();
    let mut by_name: HashMap<&str, usize> = HashMap::new();
    for (i, m) in styles.pages.iter().enumerate() {
        if let Some(l) = m.layout.as_deref() {
            let reach = m.name.as_deref().and_then(|n| users.get(n)).copied().unwrap_or(0);
            *layout_pages.entry(l).or_insert(0) += reach;
        }
        if let Some(n) = m.name.as_deref() {
            by_name.entry(n).or_insert(i);
        }
    }
    (layout_pages, by_name)
}

fn edited_master<'a>(
    page: &PageDiff,
    content: &Scan,
    styles: &'a Scan,
    by_name: &HashMap<&str, usize>,
    layouts: &HashMap<&str, &LayoutDef>,
) -> Result<(usize, String, String, &'a ScanPage), WriteError> {
    let (PageSource::Page(scan_at) | PageSource::MasterPage(scan_at)) = page.source;
    let scan_page = content.pages.get(scan_at).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
    let master = scan_page.master.clone().ok_or(refuse("a page that names no master page"))?;
    let at = *by_name.get(master.as_str()).ok_or(refuse("a page whose master page the file lacks"))?;
    let master_page: &ScanPage = styles.pages.get(at).ok_or(refuse("a page whose master page the file lacks"))?;
    let layout = master_page.layout.clone().ok_or(refuse("a master page that names no page layout"))?;
    if !layouts.contains_key(layout.as_str()) {
        return Err(refuse("a master page whose page layout the file lacks"));
    }
    Ok((scan_at, master, layout, master_page))
}

fn added_masters(args: super::PlanAdded<'_>, back: &BackPlan) -> Result<HashMap<usize, (usize, String)>, WriteError> {
    let made_page = args.made_page;
    let mut new_masters = if args.added.is_empty() { HashMap::new() } else { plan_added(args)? };
    for (&page_at, name) in &back.added {
        let made = made_page
            .get(&Slot::New(page_at))
            .copied()
            .ok_or(WriteError::Mismatch("a page that was added is not among the pages the save leaves"))?;
        new_masters.insert(page_at, (made, name.clone()));
    }
    Ok(new_masters)
}

fn unnamed_masters(
    styles: &Scan,
    masters: &[MasterInfo],
    before_users: &HashMap<String, usize>,
    users: &HashMap<String, usize>,
    by_name: &HashMap<&str, usize>,
    back: &BackPlan,
    made_default: bool,
) -> Vec<(usize, String)> {
    let mut unnamed_masters = Vec::new();
    for (i, m) in styles.pages.iter().enumerate() {
        let Some(name) = m.name.as_deref() else { continue };
        let named_before = before_users.get(name).copied().unwrap_or(0) > 0 || (made_default && i == 0 && name == "Default");
        let named_now = users.get(name).copied().unwrap_or(0) > 0;
        let blank = m.shapes.is_empty() && masters.get(i).is_none_or(is_blank);
        if named_before && !named_now && blank && by_name.get(name) == Some(&i) && !back.removed.contains(&i) {
            unnamed_masters.push((i, name.to_owned()));
        }
    }
    unnamed_masters
}

/// The page layouts that a master page the save takes out named, and no master page names after the save ("a master page or layout that no page names after a save is removed"). A layout that
/// no master page named before the save stays, as an orphan of the file's own does.
fn dead_layouts(
    styles: &super::super::super::markup::scan::Scan,
    back: &BackPlan,
    plans: &[PagePlan],
    unnamed: &[(usize, String)],
    work: &mut WriteWork,
) -> Result<Vec<String>, WriteError> {
    work.charge_steps(styles.pages.len().saturating_add(back.masters.len()).saturating_add(plans.len()))?;
    let gone: HashSet<usize> = back.removed.iter().copied().chain(unnamed.iter().map(|(i, _)| *i)).collect();
    let relayout: HashMap<usize, &str> = back.relayout.iter().map(|(at, layout)| (*at, layout.as_str())).collect();
    let mut kept: HashSet<&str> = HashSet::new();
    let mut lost: Vec<&str> = Vec::new();
    for (i, master) in styles.pages.iter().enumerate() {
        let Some(layout) = master.layout.as_deref() else { continue };
        if gone.contains(&i) {
            lost.push(layout);
        } else {
            kept.insert(relayout.get(&i).copied().unwrap_or(layout));
        }
    }
    kept.extend(back.masters.iter().map(|m| m.layout.as_str()));
    kept.extend(plans.iter().filter_map(|p| p.split.as_ref().map(|s| s.layout.as_str())));
    lost.sort_unstable();
    lost.dedup();
    Ok(lost.into_iter().filter(|l| !kept.contains(l)).map(str::to_owned).collect())
}

/// The names of the master pages of `styles.xml` in the order the part has them after the save: the file's, less those taken out, with a page's own copy of a master page after it and the
/// master pages of `back` where it puts them.
fn master_order(
    styles: &super::super::super::markup::scan::Scan,
    back: &BackPlan,
    plans: &[PagePlan],
    unnamed: &[(usize, String)],
    work: &mut WriteWork,
) -> Result<Vec<String>, WriteError> {
    work.page_steps = work.page_steps.saturating_add(styles.pages.len() as u64 + back.masters.len() as u64 + plans.len() as u64);
    work.check_steps()?;
    let mut before: HashMap<usize, Vec<&str>> = HashMap::new();
    for new in &back.masters {
        if let Some(at) = new.before {
            before.entry(at).or_default().push(new.name.as_str());
        }
    }
    let mut after: HashMap<&str, Vec<&str>> = HashMap::new();
    for split in plans.iter().filter_map(|p| p.split.as_ref().map(|s| (p.master.as_str(), s))) {
        after.entry(split.0).or_default().push(split.1.master.as_str());
    }
    let gone: HashSet<usize> = back.removed.iter().copied().chain(unnamed.iter().map(|(i, _)| *i)).collect();
    let mut order = Vec::new();
    for (i, m) in styles.pages.iter().enumerate() {
        order.extend(before.get(&i).into_iter().flatten().map(|n| (*n).to_owned()));
        let name = m.name.clone().unwrap_or_default();
        if !gone.contains(&i) {
            order.push(name.clone());
        }
        order.extend(after.get(name.as_str()).into_iter().flatten().map(|n| (*n).to_owned()));
    }
    order.extend(back.masters.iter().filter(|m| m.before.is_none()).map(|m| m.name.clone()));
    Ok(order)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/styles/pages/tests.rs"]
mod tests;
