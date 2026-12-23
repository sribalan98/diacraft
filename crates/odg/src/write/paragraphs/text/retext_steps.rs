//! The phases of carrying out a text edit on a shape, from the file's paragraphs to the bytes written.

use std::collections::HashMap;

use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{Kid, ScanShape};
use crate::write::paragraphs::runs::Step;
use crate::write::paragraphs::zero::{Target, Zero};

use super::{EditPlan, ItemAt, MEMORY_WORDS, NearCache, ParaAt, PendingList, Planned, Retexted, TextEdit, WORDS_ITEM};

/// The paragraphs of the shape in the file, and the soft page breaks before each.
pub(super) struct ShapeParas {
    pub(super) paras: Vec<ParaAt>,
    pub(super) breaks: Vec<(usize, usize)>,
}

/// What the text edit plans and lands before the second pass writes it.
pub(super) struct PlannedLanding {
    cache: NearCache,
    plans: Vec<Option<EditPlan>>,
    incoming: HashMap<Target, Vec<Zero>>,
    checking: bool,
}

/// The shape's own kids, and where their part-list places begin.
pub(super) fn own_kids(ed: &Editor<'_, '_>, shape: &ScanShape) -> (Vec<Kid>, usize) {
    let mut kids: Vec<Kid> = ed.kids.get(shape.kids.0 as usize..shape.kids.1 as usize).unwrap_or_default().to_vec();
    crate::write::elements::picture_words::keep_shown_image(&mut kids);
    // The places a kid names another by are of the part's list; `kids` is the shape's own.
    let base = shape.kids.0 as usize;
    (kids, base)
}

/// The paragraphs of the shape and the soft page breaks before each, from its kids.
pub(super) fn shape_paragraphs(kids: &[Kid], base: usize) -> Result<ShapeParas, WriteError> {
    let local = |at: usize| at.checked_sub(base).and_then(|k| kids.get(k));
    let mut paras: Vec<ParaAt> = Vec::new();
    // A soft page break between paragraphs is anchored at the start of the paragraph after it (R10 item 1): the breaks before each paragraph are a range of one list.
    let mut brk: Option<usize> = None;
    let mut breaks: Vec<(usize, usize)> = Vec::new();
    let mut brk_from = 0usize;
    for kid in kids {
        if let Kid::Break { lead, end } = kid {
            breaks.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the soft page breaks of a shape", max: breaks.len() as u64 })?;
            breaks.push((*lead, *end));
            brk.get_or_insert(*lead);
        }
        if let Kid::Para { open, empty, close_start, end, scope, lead, item, list } = kid {
            let item = (*item).and_then(local).and_then(|k| match k {
                Kid::Item { lead, end, children, header, .. } => Some(ItemAt { lead: *lead, end: *end, alone: *children == 1, header: *header }),
                _ => None,
            });
            let list = (*list).and_then(local).and_then(|k| match k {
                Kid::List { lead, end } => Some((*lead, *end)),
                _ => None,
            });
            paras.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: paras.len() as u64 })?;
            paras.push(ParaAt {
                open: *open,
                empty: *empty,
                close_start: *close_start,
                end: *end,
                scope: *scope,
                lead: *lead,
                item,
                list,
                brk: brk.take(),
                brks: (brk_from, breaks.len()),
            });
            brk_from = breaks.len();
        }
    }
    Ok(ShapeParas { paras, breaks })
}

/// For each step, the paragraph of the file at or after it that is kept or edited (the one an insertion is put before when none comes first).
pub(super) fn following_paragraphs(edit: &TextEdit) -> Vec<Option<usize>> {
    // For each step, the paragraph of the file at or after it that is kept or edited (the one an insertion is put before when none comes first).
    let mut following: Vec<Option<usize>> = vec![None; edit.steps.len() + 1];
    for (k, step) in edit.steps.iter().enumerate().rev() {
        following[k] = match *step {
            Step::Keep { old, .. } | Step::Edit { old, .. } => Some(old),
            _ => following[k + 1],
        };
    }
    following
}

/// What each paragraph of the file says of the styles of its runs, and the style each names, **found once for each paragraph** however many of the model's
/// paragraphs are put beside it (a paragraph tokenized again for every neighbour it has is the cost of the edits times its size).
pub(super) fn plan_and_land(
    ed: &mut Editor<'_, '_>,
    paras: &[ParaAt],
    edit: &TextEdit,
    breaks: Vec<(usize, usize)>,
    following: &[Option<usize>],
    who: (usize, u32),
) -> Result<PlannedLanding, WriteError> {
    let mut cache = NearCache { breaks, ..NearCache::default() };
    cache.near_inserted.try_reserve_exact(paras.len()).map_err(|_| WriteError::Limit { what: MEMORY_WORDS, max: paras.len() as u64 })?;
    cache.near_inserted.resize(paras.len(), false);
    {
        let mut prior: Option<usize> = None;
        for (k, step) in edit.steps.iter().enumerate() {
            match *step {
                Step::Keep { old, .. } | Step::Edit { old, .. } => prior = Some(old),
                Step::Insert { .. } => {
                    for beside in [prior, following.get(k).copied().flatten()].into_iter().flatten() {
                        if let Some(slot) = cache.near_inserted.get_mut(beside) {
                            *slot = true;
                        }
                    }
                }
                Step::Remove { .. } => {}
            }
        }
    }
    let Planned { plans, found } = ed.plan_paragraphs(paras, edit, &mut cache)?;
    let incoming = ed.land_all(edit, &plans, &found, who)?;
    let checking = !found.is_empty();
    Ok(PlannedLanding { cache, plans, incoming, checking })
}

/// The second pass: writes each step of the plan, as the first pass found it, and gives what the check of the bytes made looks for.
pub(super) fn write_steps(
    ed: &mut Editor<'_, '_>,
    paras: &[ParaAt],
    edit: &TextEdit,
    following: &[Option<usize>],
    landing: PlannedLanding,
) -> Result<Retexted, WriteError> {
    let PlannedLanding { mut cache, mut plans, mut incoming, checking } = landing;
    // A text that holds no element has none to put back, and a paragraph written is not checked for any.
    cache.checking = checking;
    let mut before: Option<usize> = None;
    let mut pending: Option<PendingList> = None;
    for (k, step) in edit.steps.iter().enumerate() {
        if !matches!(step, Step::Insert { .. }) {
            ed.flush_list(&mut pending)?;
            cache.last = None;
        }
        match *step {
            Step::Keep { old, new } => {
                if !incoming.is_empty() {
                    let at = ed.para_at(paras, old)?;
                    ed.put_edges(&at, (old, new), &mut incoming, None, &mut cache.expect)?;
                }
                before = Some(old);
            }
            Step::Edit { old, new } => {
                let (at, o, n) = (ed.para_at(paras, old)?, edit.old.get(old), edit.new.get(new));
                let (Some(o), Some(n)) = (o, n) else { return Err(WriteError::Mismatch("a plan names a paragraph the text does not have")) };
                let plan = plans.get_mut(k).and_then(Option::take).ok_or(WriteError::Mismatch("a plan names a paragraph that was not read"))?;
                ed.write_edit(&at, (old, new), (o, n), plan, &mut incoming, &mut cache)?;
                before = Some(old);
            }
            Step::Remove { old } => {
                let at = ed.para_at(paras, old)?;
                let (lead, end) = at.unit().ok_or(WriteError::Unsupported(WORDS_ITEM))?;
                ed.work.charge_attribute(ed.limits)?;
                if let Some(book) = ed.book.as_mut() {
                    book.unit_removed(lead, end, ed.work);
                }
                ed.splicer.remove(lead, end);
                ed.texts.restructured = true;
            }
            Step::Insert { new } => {
                let n = edit.new.get(new).ok_or(WriteError::Mismatch("a plan names a paragraph the text does not have"))?;
                let (prev, next) = (before, following.get(k).copied().flatten());
                let mut zeros = incoming.remove(&Target::New(new)).unwrap_or_default();
                ed.insert_para(paras, edit, (new, n, &mut zeros), (prev, next), &mut cache, &mut pending)?;
                ed.texts.restructured = true;
            }
        }
    }
    ed.flush_list(&mut pending)?;
    if !incoming.is_empty() {
        return Err(WriteError::Mismatch("a zero-width element a text edit carries over was put in no paragraph"));
    }
    Ok(Retexted { styles: cache.inserted, expect: cache.expect })
}
