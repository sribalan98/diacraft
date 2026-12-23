//! A drawing with background pages written as `.odg` (item 4, the `diacraft:copy-of`).
//!
//! [`plan`] works out, before a byte is written: a background page is a `style:master-page` of `styles.xml` holding its shapes, on a page layout of
//! its size; a foreground page names its background's master page when the two have one size (`planner::one_size`), else a copy made for its size
//! ([`Planner::copy_for`]), and a master page with no shapes of its size when it names none. A background of a background is one level in the markup,
//! the chain kept in DiaCraft's document file ([`Planner::entries`]). A copy is written again whole when its page's shapes changed, an untouched
//! master page keeps its bytes, and a background page taken away takes its master page out. The shapes are written as a new page's
//! ([`super::super::super::changes::plan::apply_page`]), against the height of the master page's layout.
mod back_plan;
mod planner;

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::{Document, Kept, RawAttrs, RawNode};

use super::super::super::changes::compare::{Diff, PageDiff};
use super::super::super::elements::frame::Editor;
use super::super::super::markup::emit::Pfx;
use super::super::super::markup::kept::{self, Need};
use super::super::super::markup::scan::{Fam, LayoutDef, Scan, ScanPage};
use super::super::super::styling::stylemap::Op;
use super::super::super::styling::styles::{Ctx, Names};
use super::super::super::{WriteError, WriteWork};
use super::super::attrs::TagEdit;
use super::super::{WORDS_XML_CHAR, escape_value, has_bad_char};
use crate::index::{PageShapes, ShapeIndex};
use crate::limits::Limits;
use crate::ns::{DRAW as DRAW_URI, STYLE as STYLE_URI};
use crate::read::MasterInfo;
use crate::read::values::names::Ns;
use crate::read::values::units::LenUnit;
pub(crate) use back_plan::BackPlan;
use planner::Planner;
pub(super) use planner::is_blank;

const WORDS_BACK_NOWHERE: &str = "a page whose BackPage names no background page (an .odg page says its background only by the master page it names)";

/// A master page element the save writes.
#[derive(Debug)]
pub(crate) struct NewMaster {
    pub name: String,
    pub display: Option<String>,
    pub layout: String,
    /// The drawing-page style it names.
    pub style: Option<String>,
    /// The place of the background page in the model whose entry this is; `None` for a copy or a master page with no shapes.
    pub page_at: Option<usize>,
    /// The shapes it holds, as new shapes: the background page's own; `None` for a master page with no shapes.
    pub contents: Option<PageDiff>,
    /// What the model keeps of the master page's other children (`.odg` data of a page read from one), and the attributes it had when it was read.
    pub kept: Kept,
    /// The place among the styles part's master pages it is put before; `None` at the end of the master styles.
    pub before: Option<usize>,
}

/// A page layout the save adds.
#[derive(Debug)]
pub(crate) struct NewLayout {
    pub name: String,
    pub ops: Vec<Op>,
    pub unit: LenUnit,
    /// The properties of the old layout that no cell reads, as written: the new one holds them.
    pub held: RawAttrs,
}

/// What DiaCraft's document file says of the master pages of the drawing as the save leaves it (item 4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Entries {
    /// For each background page, by its place in the model: the name of its master page and of the master page of its own background page.
    pub backgrounds: HashMap<usize, (String, Option<String>)>,
    /// Each copy of a master page: its name and the name of the master page it is a copy of.
    pub copies: Vec<(String, String)>,
    /// For each page on a master page of a background page or a copy of one, by its place in the model: where the markup takes its margins and orientation from, which may not be the page's own
    /// (Q33B (b)).
    pub papers: HashMap<usize, Paper>,
}

/// Where the layout of the master page a page names has its margins and orientation from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paper {
    /// The page of the model at this place, whose cells the layout is written from.
    Model(usize),
    /// The page of the file at this place, which names the same master page: its markup says what the layout holds.
    Held(usize),
}

/// What the plan is made from: the drawing as the save is given it (its pages in the order a file reads them, [`super::super::super::changes::structure::file_order`]), what the comparison found, the file's index
/// and master pages as the file reads now, and the scan of the content part.
pub(in crate::write) struct Inputs<'a> {
    pub doc: &'a Document,
    pub diff: &'a Diff,
    pub held: &'a ShapeIndex,
    pub masters: &'a [MasterInfo],
    pub content: &'a Scan,
    /// The page layouts of the styles part, by name.
    pub part_layouts: &'a HashMap<&'a str, &'a LayoutDef>,
}

// ------------------------------------------------------------------------------------------------------------------------------ writing

/// What writing the master pages of a plan leaves: for each background page written (by its place in the model), the entry of its shapes and what the check reads back of them.
#[derive(Default)]
pub(in crate::write) struct Wrote {
    pub pages: Vec<(usize, super::super::super::changes::plan::Applied)>,
}

impl Editor<'_, '_> {
    /// Writes what the plan `back` says into `styles.xml`: the layouts edited and added, the master pages renamed to another layout, taken out and added.
    pub(in crate::write) fn write_backgrounds(
        &mut self,
        back: &BackPlan,
        masters: &[ScanPage],
        layouts: &[LayoutDef],
        master_styles: Option<&super::super::super::markup::scan::CommonStyles>,
    ) -> Result<Wrote, WriteError> {
        let mut wrote = Wrote::default();
        if !back.any() {
            return Ok(wrote);
        }
        let layout_at: HashMap<&str, usize> = layouts.iter().enumerate().rev().map(|(i, l)| (l.name.as_str(), i)).collect();
        self.apply_layout_ops(back, layouts, &layout_at)?;
        self.add_layouts(back, layouts)?;
        self.set_relayouts(back, masters)?;
        self.write_masters(back, masters, master_styles, &mut wrote)?;
        self.remove_masters_and_dead_layouts(back, masters, layouts, &layout_at)?;
        Ok(wrote)
    }

    /// Edits the properties of the page layouts the plan changes.
    fn apply_layout_ops(&mut self, back: &BackPlan, layouts: &[LayoutDef], layout_at: &HashMap<&str, usize>) -> Result<(), WriteError> {
        for (name, ops, unit) in &back.layout_ops {
            self.work.charge_steps(1)?;
            let layout = layout_at
                .get(name.as_str())
                .and_then(|i| layouts.get(*i))
                .ok_or(WriteError::Mismatch("a layout the plan names is not in the part"))?;
            let props = layout.props.ok_or(WriteError::Unsupported("a page layout with no properties element"))?;
            let mut tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
            let mut said = Vec::new();
            let mut ctx = Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: *unit };
            ctx.write_ops(&mut tag, &mut self.splicer, ops, &mut said)?;
        }
        Ok(())
    }

    /// Adds the page layouts the plan brings in after the last layout the part has.
    fn add_layouts(&mut self, back: &BackPlan, layouts: &[LayoutDef]) -> Result<(), WriteError> {
        if back.layouts.is_empty() {
            return Ok(());
        }
        // After the last layout the part has (one taken out ends where the new ones begin: the edits touch and share no byte).
        let last = layouts.iter().max_by_key(|l| l.end).ok_or(WriteError::Unsupported("a part with no page layout to put a new one by"))?;
        let scope = last.props.map(|p| p.scope).ok_or(WriteError::Unsupported("a page layout with no properties element"))?;
        for new in &back.layouts {
            self.work.charge_steps(1)?;
            let pfx = Pfx::of(&mut self.scopes, scope, self.work);
            let mut said = Vec::new();
            let attrs =
                Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: new.unit }.attributes(&pfx, &new.ops, &mut said)?;
            let mut text = format!(
                "<{0}:page-layout {0}:name=\"{1}\"{2}><{0}:page-layout-properties{attrs}",
                pfx.style,
                escape_value(&new.name, b'"'),
                pfx.declare
            );
            let page = ScanPage { open: (last.end, last.end), scope, ns: Some(Vec::new()), ..ScanPage::default() };
            self.master_attributes(&mut text, &new.held, &page, &pfx)?;
            text.push_str(&format!("/></{}:page-layout>", pfx.style));
            self.work.charge_copy(text.len(), self.limits)?;
            self.splicer.insert(last.end, text);
        }
        Ok(())
    }

    /// Names the layout of each master page the plan gives another.
    fn set_relayouts(&mut self, back: &BackPlan, masters: &[ScanPage]) -> Result<(), WriteError> {
        for (at, layout) in &back.relayout {
            let master = masters.get(*at).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?;
            let mut tag = TagEdit::untracked(self.bytes, master.open, master.scope, self.work)?;
            self.work.charge_attribute(self.limits)?;
            match tag.find(&mut self.scopes, Ns::Style, "page-layout-name", self.work) {
                Some(found) => tag.set(&mut self.splicer, found, layout)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Style, "page-layout-name", layout)?,
            }
        }
        Ok(())
    }

    /// Writes the master pages the plan adds into `office:master-styles`.
    fn write_masters(
        &mut self,
        back: &BackPlan,
        masters: &[ScanPage],
        master_styles: Option<&super::super::super::markup::scan::CommonStyles>,
        wrote: &mut Wrote,
    ) -> Result<(), WriteError> {
        let holder = master_styles.ok_or(WriteError::Unsupported("a styles.xml with no office:master-styles to put a master page in"))?;
        if holder.empty && !back.masters.is_empty() {
            return Err(WriteError::Unsupported("a styles.xml whose office:master-styles is empty"));
        }
        for new in &back.masters {
            let to = match new.before {
                Some(at) => masters.get(at).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?.lead,
                None => holder.close_start,
            };
            self.write_master(new, to, holder.scope, wrote)?;
        }
        Ok(())
    }

    /// Takes out the master pages the plan removes and the page layouts nothing names.
    fn remove_masters_and_dead_layouts(
        &mut self,
        back: &BackPlan,
        masters: &[ScanPage],
        layouts: &[LayoutDef],
        layout_at: &HashMap<&str, usize>,
    ) -> Result<(), WriteError> {
        for &at in &back.removed {
            let master = masters.get(at).ok_or(WriteError::Mismatch("a master page the plan takes out is not in the part"))?;
            self.splicer.remove(master.lead, master.end);
            if let Some(book) = self.book.as_mut() {
                book.unit_removed(master.lead, master.end, self.work);
            }
        }
        for name in &back.dead_layouts {
            self.work.charge_steps(1)?;
            let layout = layout_at
                .get(name.as_str())
                .and_then(|i| layouts.get(*i))
                .ok_or(WriteError::Mismatch("a layout the plan takes out is not in the part"))?;
            self.splicer.remove(layout.lead, layout.end);
        }
        Ok(())
    }

    /// Writes the new master page `new` at `to`, in the scope of `office:master-styles`.
    fn write_master(&mut self, new: &NewMaster, to: usize, scope: u32, wrote: &mut Wrote) -> Result<(), WriteError> {
        self.work.charge_steps(1)?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let mut tag = format!("<{0}:master-page {0}:name=\"{1}\"", pfx.style, escape_value(&new.name, b'"'));
        if let Some(display) = &new.display {
            if has_bad_char(display) {
                return Err(WriteError::Unsupported(WORDS_XML_CHAR));
            }
            tag.push_str(&pfx.attr(Ns::Style, "display-name", display));
        }
        tag.push_str(&pfx.attr(Ns::Style, "page-layout-name", &new.layout));
        if let Some(style) = &new.style {
            tag.push_str(&pfx.attr(Ns::Draw, "style-name", style));
            // The master page it was on may be taken out: the style is named still.
            if let Some(book) = self.book.as_mut()
                && let Some(at) = book.find_def(style, Fam::DrawingPage)
            {
                book.add_reference(at);
            }
        }
        tag.push_str(&pfx.declare);
        self.work.charge_copy(tag.len(), self.limits)?;
        // The master page has no element in the part: its shapes are put after the start tag, in the order the model has them.
        let page = ScanPage { open: (to, to), scope, ns: Some(Vec::new()), ..ScanPage::default() };
        self.master_attributes(&mut tag, &new.kept.raw, &page, &pfx)?;
        tag.push('>');
        self.splicer.insert(to, tag);
        for placed in new.kept.kept.iter() {
            if let RawNode::Element(el) = &placed.node {
                match self.kept_element(el, &page, &pfx)? {
                    Some((text, _)) => self.splicer.insert(to, text),
                    None => self.notes.push(crate::SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: 1 }),
                }
            }
        }
        if let Some(diff) = &new.contents {
            let held = PageShapes::new(diff.source);
            let done = super::super::super::changes::plan::apply_page(self, &page, diff, &held)?;
            // New connectors take ids above the largest the part holds, and the next master page's go on from there.
            self.max_id = self.max_id.saturating_add(diff.new_connects.len() as u64);
            if let Some(at) = new.page_at {
                wrote.pages.push((at, done));
            }
        }
        self.splicer.insert(to, format!("</{}:master-page>", pfx.style));
        Ok(())
    }

    /// Puts on `tag`, the start tag of a new master page, the attributes the file's master page had that the tag does not say, each with the declaration its prefix needs there. One whose
    /// namespace is not known is left out, and the save says so.
    ///
    /// **The namespace of each prefix is found once**, and a name is told by the number of its namespace, so that a long one is not copied for every attribute.
    fn master_attributes(&mut self, tag: &mut String, attrs: &RawAttrs, page: &ScanPage, pfx: &Pfx) -> Result<(), WriteError> {
        self.work.charge_steps(attrs.len().saturating_mul(2))?;
        let bytes = attrs.iter().fold(0usize, |sum, (name, value)| sum.saturating_add(name.len()).saturating_add(value.len()));
        self.work.charge_copy(bytes, self.limits)?;
        let own: HashMap<&str, &str> = attrs.iter().filter_map(|(name, uri)| Some((kept::declared_by(name)?, uri))).collect();
        // A name with no prefix is in no namespace. The four names are those the writer has put on the tag.
        let mut spaces: HashMap<String, usize> = HashMap::from([(STYLE_URI.to_owned(), 0), (DRAW_URI.to_owned(), 1), (String::new(), 2)]);
        let mut space_of: HashMap<&str, Option<usize>> = HashMap::from([("", Some(2))]);
        let mut on_tag: HashSet<(usize, &str)> = HashSet::from([(0, "name"), (0, "display-name"), (0, "page-layout-name"), (1, "style-name")]);
        let mut left = 0usize;
        for (name, value) in attrs.iter().filter(|(name, _)| kept::declared_by(name).is_none()) {
            if !kept::is_qname(name) || has_bad_char(value) {
                return Err(WriteError::Unsupported(WORDS_XML_CHAR));
            }
            let (prefix, local) = name.split_once(':').unwrap_or(("", name));
            let space = match space_of.get(prefix) {
                Some(found) => *found,
                None => {
                    let need = self.need(page, prefix, pfx, (true, own.get(prefix).copied()));
                    let found = self.space_on_tag(tag, prefix, need, &mut spaces)?;
                    space_of.insert(prefix, found);
                    found
                }
            };
            match space {
                None => left = left.saturating_add(1),
                Some(space) if on_tag.insert((space, local)) => {
                    self.work.charge_attribute(self.limits)?;
                    tag.push_str(&format!(" {name}=\"{}\"", escape_value(value, b'"')));
                }
                Some(_) => {}
            }
        }
        if left > 0 {
            self.notes.push(crate::SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: left });
        }
        Ok(())
    }

    /// The number in `spaces` of the namespace `prefix` stands for on `tag`, declared there when the prefix needs it; `None` for one that is not known.
    fn space_on_tag(&mut self, tag: &mut String, prefix: &str, need: Need, spaces: &mut HashMap<String, usize>) -> Result<Option<usize>, WriteError> {
        let (uri, declare) = match need {
            Need::Bound(uri) => (uri, false),
            Need::Declare(uri) => (uri, true),
            Need::Unknown => return Ok(None),
        };
        self.work.charge_copy(uri.len(), self.limits)?;
        if declare {
            self.work.charge_attribute(self.limits)?;
            tag.push_str(&format!(" xmlns:{prefix}=\"{}\"", escape_value(&uri, b'"')));
        }
        let next = spaces.len();
        Ok(Some(*spaces.entry(uri).or_insert(next)))
    }
}

/// Refuses a drawing in which a page's `BackPage` names no page, a page that is not a background page, or the page itself: such a value has no place in an `.odg`, and
/// it is not dropped without a word.
pub(in crate::write) fn check_back_pages(doc: &Document, work: &mut WriteWork) -> Result<(), WriteError> {
    let pages = doc.pages.len();
    work.charge_steps(pages.saturating_mul(2))?;
    let mut backgrounds = HashSet::new();
    backgrounds.try_reserve(pages).map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: pages as u64 })?;
    backgrounds.extend(doc.pages.iter().filter(|p| p.background).map(|p| p.id));
    for page in doc.pages.iter() {
        if page.back_page.is_some_and(|back| back == page.id || !backgrounds.contains(&back)) {
            return Err(WriteError::Unsupported(WORDS_BACK_NOWHERE));
        }
    }
    Ok(())
}

/// Plans what a save does to the master pages of a drawing with background pages ([module documentation](self)). `users` counts the pages of the file that name each master page by name, the
/// pages the save takes away already out, and is brought to what it is after the save.
pub(in crate::write) fn plan<'a>(
    i: &Inputs<'a>,
    users: &mut HashMap<String, usize>,
    namer: &mut Names,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<BackPlan, WriteError> {
    let pages = i.doc.pages.len();
    let mut place_of = HashMap::new();
    place_of.try_reserve(pages).map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: pages as u64 })?;
    for (at, page) in i.doc.pages.iter().enumerate() {
        place_of.entry(page.id).or_insert(at);
    }
    let masters: &'a [MasterInfo] = i.masters;
    let mut by_name: HashMap<&'a str, usize> = HashMap::new();
    for (m, info) in masters.iter().enumerate() {
        by_name.entry(info.name.as_str()).or_insert(m);
    }
    work.charge_steps(pages.saturating_add(i.masters.len()))?;
    let taken = i.masters.iter().map(|m| m.name.clone()).collect();
    let layouts = i.masters.iter().filter_map(|m| Some((m.size.clone()?, m.layout.clone()?))).collect();
    let mut p = Planner {
        i,
        namer,
        work,
        limits,
        place_of,
        by_name,
        taken,
        removed: BTreeSet::new(),
        gone: BTreeSet::new(),
        layouts,
        names: HashMap::new(),
        copies: Vec::new(),
        blanks: Vec::new(),
        next_number: HashMap::new(),
        out: BackPlan::default(),
    };
    p.run(users)?;
    Ok(p.out)
}
