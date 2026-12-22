//! The splice writer's styles: line-end markers and their art, new style sheets, pattern tiles, page layouts and background pages.

pub(crate) mod backgrounds;
pub(crate) mod marker_art;
pub(crate) mod markers;
pub(crate) mod newstyles;
pub(crate) mod pages;
pub(crate) mod tiles;

use std::collections::HashMap;

use diacraft_doc::Document;

use crate::read::MasterInfo;
use crate::write::WriteWork;
use crate::write::changes::compare::{Diff, PageDiff};
use crate::write::changes::structure::Slot;
use crate::write::markup::scan::{LayoutDef, Scan};

use self::pages::{Namer, PagePlan};

/// The arguments of `pages::plan_added`.
struct PlanAdded<'a> {
    added: &'a [&'a PageDiff],
    diff: &'a Diff,
    doc: &'a Document,
    content: &'a Scan,
    styles: (&'a Scan, &'a [MasterInfo]),
    layouts: (&'a HashMap<&'a str, usize>, &'a HashMap<&'a str, &'a LayoutDef>),
    namer: &'a mut Namer,
    plans: &'a mut Vec<PagePlan>,
    made_page: &'a HashMap<Slot, usize>,
    work: &'a mut WriteWork,
}
