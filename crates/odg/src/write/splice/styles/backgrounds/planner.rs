//! The plan of the background pages of a save: which master page each page names, and the names already used.
mod place;

use super::super::super::super::changes::compare::PageDiff;

use super::super::super::super::markup::scan::Fam;

use super::super::super::super::styling::stylemap::{CellVal, PAGE_CELLS, page_ops};

use super::super::super::super::styling::styles::Names;

use super::super::super::super::{WriteError, WriteWork};

use crate::index::PageSource;

use crate::limits::Limits;

use crate::read::{LayoutSize, MasterInfo};

use crate::write::Entries;

use crate::write::splice::styles::backgrounds::BackPlan;

use crate::write::splice::styles::backgrounds::Inputs;

use crate::write::splice::styles::backgrounds::NewLayout;

use crate::write::splice::styles::backgrounds::NewMaster;

use diacraft_doc::{Page, RawAttrs, RawNode, Shape, Sheet, Value};

use std::collections::{BTreeSet, HashMap, HashSet};

use std::sync::Arc;

const WORDS_BACK_COMMENT: &str = "a comment on a background page that is written anew (an .odg master page holds no comment)";

const WORDS_BACK_SIZE: &str = "a background page with no width or no height";

pub(super) struct Planner<'a, 'w> {
    pub(super) i: &'w Inputs<'a>,
    pub(super) namer: &'a mut Names,
    pub(super) work: &'w mut WriteWork,
    pub(super) limits: &'w Limits,
    /// The place in the model of each page `ID`.
    pub(super) place_of: HashMap<u32, usize>,
    /// The master pages of the file by name, the first of a name.
    pub(super) by_name: HashMap<&'a str, usize>,
    /// The names of the master pages the file keeps and the ones the plan makes.
    pub(super) taken: HashSet<String>,
    pub(super) removed: BTreeSet<usize>,
    pub(super) gone: BTreeSet<usize>,
    /// The layouts a master page of the file keeps or the plan makes, with their cells.
    pub(super) layouts: Vec<(LayoutSize, String)>,
    /// The name each background page (by place) has after the save.
    pub(super) names: HashMap<usize, String>,
    /// The master pages the plan makes for a background page at a layout other than its own: (place of the background page, layout, name).
    pub(super) copies: Vec<CopyMade>,
    /// The master pages with no shapes the plan makes.
    pub(super) blanks: Vec<(LayoutSize, String)>,
    /// The next free number for a copy of each name.
    pub(super) next_number: HashMap<String, u64>,
    pub(super) out: BackPlan,
}

/// A copy of a master page the plan makes for a size: the background page's place, the size, the copy's name, and the place of the page whose layout it was made for.
type CopyMade = (usize, LayoutSize, String, usize);

impl Planner<'_, '_> {
    fn page(&self, at: usize) -> Result<&Arc<Page>, WriteError> {
        self.i.doc.pages.get(at).ok_or(WriteError::Mismatch("a page the plan names is not in the drawing"))
    }

    /// The place in the model of the background page the page at `at` names, when it names one that is a background page.
    fn target(&self, at: usize) -> Option<usize> {
        let id = self.i.doc.pages.get(at)?.back_page?;
        let t = *self.place_of.get(&id)?;
        self.i.doc.pages.get(t).filter(|page| page.background && t != at).map(|_| t)
    }

    /// The master page of the file the background page at `at` is read from.
    fn held_master(&self, at: usize) -> Option<usize> {
        let h = self.i.diff.structure.matched.get(at).copied().flatten()?;
        match self.i.held.page(h)?.source {
            PageSource::MasterPage(m) => Some(m),
            PageSource::Page(_) => None,
        }
    }

    /// The place in the content part's scan of the foreground page at `at`.
    fn content_place(&self, at: usize) -> Option<usize> {
        let h = self.i.diff.structure.matched.get(at).copied().flatten()?;
        match self.i.held.page(h)?.source {
            PageSource::Page(k) => Some(k),
            PageSource::MasterPage(_) => None,
        }
    }

    /// The master page the foreground page at `at` names in the file.
    fn current_master(&self, at: usize) -> Option<usize> {
        let name = self.i.content.pages.get(self.content_place(at)?)?.master.as_deref()?;
        self.by_name.get(name).copied()
    }

    /// The master page of the file of the background page the page at `at` is read with.
    fn base_back(&self, at: usize) -> Option<usize> {
        let current = self.current_master(at)?;
        let own = self.i.masters.get(current)?.copy_of.unwrap_or(current);
        self.i.masters.get(own).filter(|m| m.page.is_some()).map(|_| own)
    }

    fn back_changed(&self, at: usize) -> bool {
        match (self.target(at), self.base_back(at)) {
            (None, None) => false,
            (Some(t), Some(b)) => self.held_master(t) != Some(b),
            _ => true,
        }
    }

    /// Whether the background page at `at` changed the shapes it holds (what a copy of its master page paints).
    fn shapes_changed(&self, at: usize) -> bool {
        self.i.diff.pages.get(at).is_some_and(|p| {
            !p.shapes.is_empty()
                || !p.deleted.is_empty()
                || !p.levels.is_empty()
                || !p.new.is_empty()
                || !p.glue.is_empty()
                || !p.faces.is_empty()
                || p.regroup.is_some()
        })
    }

    fn resized(&self, at: usize) -> bool {
        self.i.diff.pages.get(at).is_some_and(|p| p.size.is_some())
    }

    fn name_of(&self, at: usize) -> Result<String, WriteError> {
        self.names.get(&at).cloned().ok_or(WriteError::Mismatch("a background page with no master page"))
    }

    fn size(&self, at: usize) -> Result<LayoutSize, WriteError> {
        layout_of(&self.page(at)?.sheet).ok_or(WriteError::Unsupported(WORDS_BACK_SIZE))
    }

    /// A name no master page has: `base`, or `base_n` with the lowest free number from 2.
    fn unique(&mut self, base: &str) -> Result<String, WriteError> {
        if self.taken.insert(base.to_owned()) {
            return Ok(base.to_owned());
        }
        let mut n = self.next_number.get(base).copied().unwrap_or(2);
        loop {
            self.work.master_name_tries += 1;
            self.work.charge_steps(1)?;
            let name = format!("{base}_{n}");
            n = n.saturating_add(1);
            if self.taken.insert(name.clone()) {
                self.next_number.insert(base.to_owned(), n);
                return Ok(name);
            }
        }
    }

    /// The name of a new master page of the background page at `at`: the one its data says it had, else the one its `Name` makes.
    fn wanted_name(&self, at: usize) -> Result<String, WriteError> {
        let page = self.page(at)?;
        let held = page.ext.get().and_then(|d| d.odf.master_page.as_deref()).filter(|n| crate::write::markup::kept::is_ncname(n));
        let made = match held {
            Some(name) => name.to_owned(),
            None => super::super::newstyles::style_name(&page.name),
        };
        Ok(if made.is_empty() { "Background".to_owned() } else { made })
    }

    /// The page layout of `size`: one a master page keeps or the plan makes, else a new one whose cells are `sheet`'s.
    fn layout_for(&mut self, size: &LayoutSize, page: &Page) -> Result<String, WriteError> {
        self.work.charge_steps(self.layouts.len())?;
        if let Some((_, name)) = self.layouts.iter().find(|(s, _)| same_layout(s, size)) {
            return Ok(name.clone());
        }
        let mut changes = Vec::new();
        for name in PAGE_CELLS {
            let Some(cell) = page.sheet.cell(name) else { continue };
            let value = CellVal::of(cell).map_err(WriteError::Unsupported)?;
            if name == "PrintPageOrientation" && !matches!(value.number, Some(1.0) | Some(2.0)) {
                continue;
            }
            changes.push((name, Some(value)));
        }
        let ops = page_ops(&changes).map_err(WriteError::Unsupported)?;
        let name = self.namer.next(Fam::Layout);
        self.out.layouts.push(NewLayout { name: name.clone(), ops, unit: super::super::super::super::changes::compare::page_unit(page) });
        self.layouts.push((size.clone(), name.clone()));
        Ok(name)
    }

    pub(super) fn run(&mut self, users: &mut HashMap<String, usize>) -> Result<(), WriteError> {
        let doc = self.i.doc;
        let backgrounds: Vec<usize> = doc.pages.iter().enumerate().filter(|(_, p)| p.background).map(|(at, _)| at).collect();
        let held: HashSet<usize> = backgrounds.iter().filter_map(|&at| self.held_master(at)).collect();
        // The background pages the model took away: their master pages and the copies of them.
        for (m, info) in self.i.masters.iter().enumerate() {
            let gone_own = info.page.is_some() && !held.contains(&m);
            let gone_copy = info.copy_of.is_some_and(|o| self.i.masters.get(o).is_some_and(|o_info| o_info.page.is_some()) && !held.contains(&o));
            if gone_own || gone_copy {
                self.take_out(m, true);
            }
        }
        self.resize_in_place(&backgrounds)?;
        self.name_backgrounds(&backgrounds)?;
        let named = self.place_pages(users)?;
        self.copies_kept(&named)?;
        self.write_backgrounds(&backgrounds)?;
        self.entries(&backgrounds)?;
        self.out.removed = self.removed.iter().copied().collect();
        self.out.gone = self.gone.iter().copied().collect();
        Ok(())
    }

    /// Takes the master page `m` out; `gone` says its page is gone for good, and its name is free.
    fn take_out(&mut self, m: usize, gone: bool) {
        self.removed.insert(m);
        if gone {
            self.gone.insert(m);
            if let Some(info) = self.i.masters.get(m) {
                self.taken.remove(&info.name);
                self.layouts.retain(|(_, l)| {
                    Some(l.as_str()) != info.layout.as_deref()
                        || self.i.masters.iter().enumerate().any(|(o, i)| o != m && !self.gone.contains(&o) && i.layout == info.layout)
                });
            }
        }
    }

    /// A background page whose size was edited has its own layout edited, or, when another master page names the layout too, a new one.
    fn resize_in_place(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        for &at in backgrounds {
            let Some(m) = self.held_master(at) else { continue };
            if !self.resized(at) {
                continue;
            }
            let layout =
                self.i.masters.get(m).and_then(|i| i.layout.clone()).ok_or(WriteError::Unsupported("a master page that names no page layout"))?;
            let shared =
                self.i.masters.iter().enumerate().any(|(o, i)| o != m && !self.gone.contains(&o) && i.layout.as_deref() == Some(layout.as_str()));
            let size = self.size(at)?;
            let page = Arc::clone(self.page(at)?);
            if shared {
                let new = self.layout_for(&size, &page)?;
                self.out.relayout.push((m, new));
            } else {
                let changes = &self
                    .i
                    .diff
                    .pages
                    .get(at)
                    .and_then(|p| p.size.as_ref())
                    .ok_or(WriteError::Mismatch("a page plan for a page whose size was not edited"))?
                    .changes;
                let ops = page_ops(changes).map_err(WriteError::Unsupported)?;
                self.out.layout_ops.push((layout.clone(), ops, super::super::super::super::changes::compare::page_unit(&page)));
                self.layouts.retain(|(_, l)| *l != layout);
                self.layouts.push((size, layout));
            }
        }
        Ok(())
    }

    /// The name each background page's master page has after the save: the file's, or one for a new page.
    fn name_backgrounds(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        for &at in backgrounds {
            if let Some(m) = self.held_master(at) {
                let name = self.i.masters.get(m).map(|i| i.name.clone()).ok_or(WriteError::Mismatch("a master page the file lacks"))?;
                self.names.insert(at, name);
            }
        }
        for &at in backgrounds {
            if self.held_master(at).is_some() {
                continue;
            }
            let wanted = self.wanted_name(at)?;
            self.reclaim(&wanted)?;
            let name = self.unique(&wanted)?;
            self.names.insert(at, name);
        }
        Ok(())
    }

    /// A master page with no shapes that only pages which move to a background page's master page name is taken out, and its name is free for the background page's own: a drawing read from an
    /// `.odg` keeps the name its master page had.
    fn reclaim(&mut self, wanted: &str) -> Result<(), WriteError> {
        let Some(&m) = self.by_name.get(wanted) else { return Ok(()) };
        if self.removed.contains(&m) || !self.i.masters.get(m).is_some_and(is_blank) {
            return Ok(());
        }
        self.work.charge_steps(self.i.doc.pages.len())?;
        let mut used = false;
        for at in 0..self.i.doc.pages.len() {
            if !self.page(at)?.background && self.current_master(at) == Some(m) {
                used = true;
                if self.target(at).is_none() {
                    return Ok(());
                }
            }
        }
        if used {
            self.take_out(m, true);
        }
        Ok(())
    }

    /// **A page of another size than its background page's**: the master page of the background page at `t` made for the layout of the page at `at`: one the file has for it, or one the plan makes.
    fn copy_for(&mut self, t: usize, size: &LayoutSize, at: usize) -> Result<String, WriteError> {
        if let Some(m) = self.held_master(t) {
            self.work.charge_steps(self.i.masters.len())?;
            if let Some(found) = self
                .i
                .masters
                .iter()
                .enumerate()
                .find(|(c, i)| i.copy_of == Some(m) && !self.gone.contains(c) && i.size.as_ref().is_some_and(|s| one_size(s, size)))
            {
                return Ok(found.1.name.clone());
            }
        }
        if let Some((_, _, name, _)) = self.copies.iter().find(|(p, s, ..)| *p == t && one_size(s, size)) {
            return Ok(name.clone());
        }
        let own = self.name_of(t)?;
        // A copy's name is the background page's master page name followed by `_` and the lowest number from 2 that is free.
        self.taken.insert(own.clone());
        let name = self.unique(&own)?;
        self.copies.push((t, size.clone(), name.clone(), at));
        let page = Arc::clone(self.page(at)?);
        let layout = self.layout_for(size, &page)?;
        let display = format!("{} {}", self.page(t)?.name, name.rsplit_once('_').map_or("2", |(_, n)| n));
        let contents = Some(self.contents(t, size.height, &page, true)?);
        let style = self.style_of(self.held_master(t));
        let kept = self.kept_children(t)?;
        self.out.masters.push(NewMaster { name: name.clone(), display: Some(display), layout, style, page_at: None, contents, kept, before: None });
        Ok(name)
    }

    /// A master page with no shapes of the layout of the page at `at`: the page's own when it is one, one the file or the plan has, or a new one.
    fn blank_for(&mut self, size: &LayoutSize, at: usize, current: Option<usize>) -> Result<String, WriteError> {
        let fits = |p: &Planner<'_, '_>, m: usize| {
            !p.removed.contains(&m) && p.i.masters.get(m).is_some_and(|i| is_blank(i) && i.size.as_ref().is_some_and(|s| same_layout(s, size)))
        };
        if let Some(c) = current.filter(|&c| fits(self, c)) {
            return Ok(self.i.masters[c].name.clone());
        }
        self.work.charge_steps(self.i.masters.len())?;
        if let Some(m) = (0..self.i.masters.len()).find(|&m| fits(self, m)) {
            return Ok(self.i.masters[m].name.clone());
        }
        if let Some((_, name)) = self.blanks.iter().find(|(s, _)| same_layout(s, size)) {
            return Ok(name.clone());
        }
        let name = self.unique("Default")?;
        self.blanks.push((size.clone(), name.clone()));
        let page = Arc::clone(self.page(at)?);
        let layout = self.layout_for(size, &page)?;
        let style = self.style_of(None);
        self.out.masters.push(NewMaster {
            name: name.clone(),
            display: None,
            layout,
            style,
            page_at: None,
            contents: None,
            kept: Vec::new(),
            before: None,
        });
        Ok(name)
    }

    /// The drawing-page style a master page the plan makes names: that of the master page `of` it replaces, else the first of any master page.
    fn style_of(&self, of: Option<usize>) -> Option<String> {
        of.and_then(|m| self.i.masters.get(m)).and_then(|i| i.style.clone()).or_else(|| self.i.masters.iter().find_map(|i| i.style.clone()))
    }

    /// The copies of the master pages of background pages that the file has: those no page names are taken out, and those of a page that changed are written again.
    fn copies_kept(&mut self, named: &HashMap<usize, String>) -> Result<(), WriteError> {
        let wanted: HashSet<&str> = named.values().map(String::as_str).collect();
        for c in 0..self.i.masters.len() {
            let Some(info) = self.i.masters.get(c) else { break };
            let Some(of) = info.copy_of else { continue };
            if self.gone.contains(&c) {
                continue;
            }
            self.work.charge_steps(self.i.doc.pages.len())?;
            let own =
                (0..self.i.doc.pages.len()).find(|&at| self.i.doc.pages.get(at).is_some_and(|p| p.background) && self.held_master(at) == Some(of));
            let Some(own) = own else { continue };
            // A page the plan does not place still names its master page.
            let unplaced = (0..self.i.doc.pages.len()).any(|at| !named.contains_key(&at) && self.current_master(at) == Some(c));
            // A copy a page of the file named, which none names after the save, is taken out; one the file keeps unnamed stays as it is.
            self.work.charge_steps(self.i.content.pages.len())?;
            let named_before = self.i.content.pages.iter().any(|p| p.master.as_deref() == Some(info.name.as_str()));
            if !wanted.contains(info.name.as_str()) && !unplaced && named_before {
                self.take_out(c, true);
            } else if self.shapes_changed(own) {
                let (name, layout, size) = (info.name.clone(), info.layout.clone(), info.size.clone());
                let (Some(layout), Some(size)) = (layout, size) else {
                    return Err(WriteError::Unsupported("a master page that names no page layout"));
                };
                self.removed.insert(c);
                let page = self.sized_page(own, &size)?;
                let contents = Some(self.contents(own, size.height, &page, true)?);
                let style = self.style_of(Some(c));
                let kept = self.kept_children(own)?;
                let display = Some(format!("{} {}", self.page(own)?.name, name.rsplit_once('_').map_or("2", |(_, n)| n)));
                self.out.masters.push(NewMaster { name, display, layout, style, page_at: None, contents, kept, before: Some(c) });
            }
        }
        Ok(())
    }

    /// The background page at `at` with the size of `size` (what a copy made for a size has).
    fn sized_page(&self, at: usize, size: &LayoutSize) -> Result<Arc<Page>, WriteError> {
        let mut page = (**self.page(at)?).clone();
        set_number(&mut page, "PageWidth", size.width)?;
        set_number(&mut page, "PageHeight", size.height)?;
        Ok(Arc::new(page))
    }

    /// **What a master page of the background page at `at`, `height` tall, holds**: its own shapes alone (no copies of the shapes of the pages it is painted over, which the entry's `back`
    /// keeps for DiaCraft). `copy` says the master page is itself a copy, whose shapes take new ids.
    pub(super) fn contents(&mut self, at: usize, height: f64, like: &Page, copy: bool) -> Result<PageDiff, WriteError> {
        self.as_new(at, height, like, copy)
    }

    /// The shapes of the background page at `at` as new shapes of a page `height` tall; with `strip` they hold none of the ids the file gave them.
    fn as_new(&mut self, at: usize, height: f64, like: &Page, strip: bool) -> Result<PageDiff, WriteError> {
        let mut page = (**self.page(at)?).clone();
        set_number(&mut page, "PageHeight", height)?;
        if let Some(width) = like.sheet.cell("PageWidth").cloned() {
            put_cell(&mut page, "PageWidth", width)?;
        }
        if strip {
            page.shapes = stripped(&page.shapes, 0, self.work)?;
        }
        super::super::super::super::changes::compare::page_as_new(self.i.doc, at, &page, &self.i.diff.new_layers, self.limits, self.work)
    }

    /// The children of the master page the model keeps for the background page at `at` (`.odg` data of a page read from one).
    fn kept_children(&mut self, at: usize) -> Result<Vec<RawNode>, WriteError> {
        let page = self.page(at)?;
        let Some(odf) = page.ext.get().map(|d| &d.odf) else { return Ok(Vec::new()) };
        Ok(odf.kept.kept.iter().map(|placed| placed.node.clone()).collect())
    }

    /// The master pages of the new background pages.
    fn write_backgrounds(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        for (order, &at) in backgrounds.iter().enumerate() {
            if self.held_master(at).is_some() {
                continue;
            }
            let id = self.page(at)?.id;
            if self.i.doc.comments.iter().any(|c| c.page == id) {
                return Err(WriteError::Unsupported(WORDS_BACK_COMMENT));
            }
            let size = self.size(at)?;
            let page = Arc::clone(self.page(at)?);
            let layout = self.layout_for(&size, &page)?;
            let contents = Some(self.contents(at, size.height, &page, false)?);
            // A new page's master page goes before the next background page of the file after it, so that the file reads the background pages in the order the model has them.
            let before = backgrounds.iter().skip(order + 1).find_map(|&n| self.held_master(n));
            let name = self.name_of(at)?;
            let style = self.style_of(None);
            let kept = self.kept_children(at)?;
            self.out.masters.push(NewMaster { name, display: Some(page.name.to_string()), layout, style, page_at: Some(at), contents, kept, before });
        }
        Ok(())
    }

    fn entries(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        let mut entries = Entries { papers: std::mem::take(&mut self.out.entries.papers), ..Entries::default() };
        for &at in backgrounds {
            let back = match self.target(at) {
                Some(t) => Some(self.name_of(t)?),
                None => None,
            };
            entries.backgrounds.insert(at, (self.name_of(at)?, back));
        }
        for (c, info) in self.i.masters.iter().enumerate() {
            let Some(of) = info.copy_of else { continue };
            if !self.gone.contains(&c)
                && let Some(of) = self.i.masters.get(of)
            {
                entries.copies.push((info.name.clone(), of.name.clone()));
            }
        }
        for (t, _, name, _) in &self.copies {
            let own = self.name_of(*t)?;
            entries.copies.push((name.clone(), own));
        }
        self.out.entries = entries;
        Ok(())
    }
}

/// The layout cells of the page `sheet`; `None` when the sheet gives no width and height.
pub(crate) fn layout_of(sheet: &Sheet) -> Option<LayoutSize> {
    let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|n| n.is_finite());
    Some(LayoutSize {
        width: number("PageWidth")?,
        height: number("PageHeight")?,
        margins: [number("PageLeftMargin"), number("PageRightMargin"), number("PageTopMargin"), number("PageBottomMargin")],
        orientation: number("PrintPageOrientation").and_then(|n| {
            if n == 1.0 {
                Some(1)
            } else if n == 2.0 {
                Some(2)
            } else {
                None
            }
        }),
    })
}

/// Two lengths that are one.
fn near(x: f64, y: f64) -> bool {
    (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0)
}

/// **The one place that checks whether pages of the layouts `a` and `b` are of one size**, which is their width and height alone. A page of one size with its
/// background page names that page's master page, and pages of one size share one copy of it; the margins and the orientation of a page whose master page has others are in DiaCraft's data, and
/// another program shows the master page's.
fn one_size(a: &LayoutSize, b: &LayoutSize) -> bool {
    near(a.width, b.width) && near(a.height, b.height)
}

/// Whether two layouts are one: the same size, margins and orientation. What a page layout of the file or a master page with no shapes is taken again for.
pub(crate) fn same_layout(a: &LayoutSize, b: &LayoutSize) -> bool {
    one_size(a, b)
        && a.margins.iter().zip(&b.margins).all(|(x, y)| match (x, y) {
            (Some(x), Some(y)) => near(*x, *y),
            (None, None) => true,
            _ => false,
        })
        && a.orientation == b.orientation
}

/// A master page with no shapes: no background page, no copy.
pub(in crate::write) fn is_blank(m: &MasterInfo) -> bool {
    !m.shapes && m.page.is_none() && m.copy_of.is_none()
}

/// Puts `value` as the number of the cell `name` of `page`, keeping its unit.
fn set_number(page: &mut Page, name: &str, value: f64) -> Result<(), WriteError> {
    let mut cell = page.sheet.cell(name).cloned().unwrap_or_default();
    cell.value = Value::from_number(value);
    put_cell(page, name, cell)
}

/// Puts `cell` under `name` on the sheet of `page`.
fn put_cell(page: &mut Page, name: &str, cell: diacraft_doc::Cell) -> Result<(), WriteError> {
    let address = diacraft_doc::CellAddr::direct(name);
    Arc::make_mut(&mut page.sheet).set_cell(&address, cell).map_err(|_| WriteError::Mismatch("a page sheet that takes no cell"))?;
    Ok(())
}

/// The shapes without the ids an `.odg` read gave them, so that a copy of a shape is written with ids of its own.
fn stripped(shapes: &diacraft_doc::ShapeList, depth: usize, work: &mut WriteWork) -> Result<diacraft_doc::ShapeList, WriteError> {
    let mut out = diacraft_doc::ShapeList::new();
    for shape in shapes.iter() {
        work.charge_steps(1)?;
        let mut copy: Shape = (**shape).clone();
        if copy.ext.get().is_some() {
            let data = copy.ext.make_mut();
            let kept: Vec<(String, String)> = data
                .odf
                .kept
                .raw
                .iter()
                .filter(|(name, _)| !matches!(*name, "xml:id" | "draw:id" | "draw:text-style-name"))
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect();
            data.odf.kept.raw = RawAttrs::from_pairs(kept);
            data.odf.style_name = None;
        }
        if depth < diacraft_doc::MAX_SHAPE_DEPTH && !copy.children.is_empty() {
            copy.children = stripped(&copy.children, depth + 1, work)?;
        }
        out.push(Arc::new(copy));
    }
    Ok(out)
}
