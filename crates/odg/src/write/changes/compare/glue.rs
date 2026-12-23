//! The phases of comparing the glue of a page's connections with the file's.

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::{Connect, Page, Shape};

use super::{GlueChanges, GlueEdit, GlueTo, Join, Joined, NewShape, Nodes, end_named, glue_part};
use crate::index::PageShapes;
use crate::write::{WriteError, WriteWork};

/// The groups of a page that are one-dimensional shapes, by `ID`, in the model and in the file: the connections from them are DiaCraft's data and no element's.
#[derive(Default)]
pub(super) struct LineGroups {
    pub(super) doc: HashSet<u32>,
    pub(super) base: HashSet<u32>,
}

/// What each end is glued to in the model: the joined element, its part and the shape's `ID`.
type GluedNow = HashMap<(u32, bool), (Joined, u32, u32)>;

/// What each end is glued to in the file: the joined element and its part.
type GluedBefore = HashMap<(u32, bool), (Joined, u32)>;

impl LineGroups {
    /// Those of a page whose model or file has a connection, a step for each shape looked at; none for any other page.
    pub(super) fn of(doc: &Page, base: &Page, (nodes, new): (&Nodes<'_>, &[NewShape]), work: &mut WriteWork) -> Result<LineGroups, WriteError> {
        if doc.connects.is_empty() && base.connects.is_empty() {
            return Ok(LineGroups::default());
        }
        work.charge_steps(nodes.doc.len().saturating_add(nodes.base.len()).saturating_add(new.len()))?;
        let is_one = |shape: &Shape| !shape.children.is_empty() && shape.sheet.cell("BeginX").is_some();
        let of_file = nodes.doc.iter().filter(|n| is_one(n.shape)).map(|n| n.id);
        let made = new.iter().filter(|n| is_one(&n.shape)).map(|n| n.shape.id);
        Ok(LineGroups { doc: of_file.chain(made).collect(), base: nodes.base.iter().filter(|n| is_one(n.shape)).map(|n| n.id).collect() })
    }
}

fn starved(held: usize) -> WriteError {
    WriteError::Limit { what: "memory for the connections of a page", max: held as u64 }
}

/// The model's connections, with the `ID` of the shape each joins to.
pub(super) fn model_joins(held: &PageShapes, new_ids: &HashSet<u32>, mine: &[&Connect]) -> Result<Vec<(Join, u32)>, WriteError> {
    let mut now: Vec<(Join, u32)> = Vec::new();
    now.try_reserve_exact(mine.len()).map_err(|_| starved(mine.len()))?;
    for c in mine {
        let Some(from) = held.ordinal(c.from_sheet) else {
            return Err(WriteError::Unsupported("a connection from a shape the file does not hold"));
        };
        let to = match held.ordinal(c.to_sheet).filter(|_| !new_ids.contains(&c.to_sheet)) {
            Some(ord) => Joined::Ord(ord),
            None if new_ids.contains(&c.to_sheet) => Joined::New(c.to_sheet),
            None => return Err(WriteError::Unsupported("a connection to a shape the file does not hold")),
        };
        now.push(((from, c.from_cell.clone(), c.from_part, to, c.to_cell.clone(), c.to_part), c.to_sheet));
    }
    Ok(now)
}

/// The file's connections whose two shapes the reader models.
pub(super) fn file_joins(fresh: &PageShapes, of_file: &[&Connect]) -> Result<HashSet<Join>, WriteError> {
    let mut before: HashSet<Join> = HashSet::new();
    before.try_reserve(of_file.len()).map_err(|_| starved(of_file.len()))?;
    for c in of_file {
        if let (Some(from), Some(to)) = (fresh.ordinal(c.from_sheet), fresh.ordinal(c.to_sheet)) {
            before.insert((from, c.from_cell.clone(), c.from_part, Joined::Ord(to), c.to_cell.clone(), c.to_part));
        }
    }
    Ok(before)
}

/// The ends a connection was lost from or gained on, by the connector's ordinal and the end (the begin first).
pub(super) fn touched_ends(now: &[(Join, u32)], before: &HashSet<Join>, deleted: &[u32]) -> Result<BTreeSet<(u32, bool)>, WriteError> {
    let kept: HashSet<&Join> = now.iter().map(|(join, _)| join).collect();
    let dead: HashSet<u32> = deleted.iter().copied().collect();
    let mut touched: BTreeSet<(u32, bool)> = BTreeSet::new();
    let unknown = || WriteError::Unsupported("a connection of a kind the writer does not know");
    for join in before.iter().filter(|join| !kept.contains(join)) {
        if !dead.contains(&join.0) {
            touched.insert((join.0, end_named(join.1.as_deref()).ok_or_else(unknown)?));
        }
    }
    for (join, _) in now.iter().filter(|(join, _)| !before.contains(join)) {
        touched.insert((join.0, end_named(join.1.as_deref()).ok_or_else(unknown)?));
    }
    Ok(touched)
}

/// What each end is glued to, in the file and in the model, by the connector's ordinal and the end.
pub(super) fn glued_ends(
    now: &[(Join, u32)],
    before: &HashSet<Join>,
    touched: &BTreeSet<(u32, bool)>,
) -> Result<(GluedNow, GluedBefore), WriteError> {
    let unknown = || WriteError::Unsupported("a connection of a kind the writer does not know");
    let mut glued_now: GluedNow = HashMap::new();
    glued_now.try_reserve(touched.len()).map_err(|_| starved(touched.len()))?;
    for (join, id) in now {
        let Some(start) = end_named(join.1.as_deref()) else { continue };
        if !touched.contains(&(join.0, start)) {
            continue;
        }
        let part = glue_part(join.5).ok_or_else(unknown)?;
        let here = (join.3, part, *id);
        if glued_now.insert((join.0, start), here).is_some_and(|earlier| (earlier.0, earlier.1) != (here.0, here.1)) {
            return Err(WriteError::Unsupported("a connector end glued to two places (the file says one shape and one point for an end)"));
        }
    }
    let mut glued_before: GluedBefore = HashMap::new();
    glued_before.try_reserve(touched.len()).map_err(|_| starved(touched.len()))?;
    for join in before {
        let Some(start) = end_named(join.1.as_deref()) else { continue };
        if touched.contains(&(join.0, start))
            && let Some(part) = glue_part(join.5)
        {
            glued_before.entry((join.0, start)).or_insert((join.3, part));
        }
    }
    Ok((glued_now, glued_before))
}

/// The edits of the ends a connection was lost from or gained on.
pub(super) fn glued_edits(touched: &BTreeSet<(u32, bool)>, glued_now: &GluedNow, glued_before: &GluedBefore) -> Result<Vec<GlueEdit>, WriteError> {
    let mut out = Vec::new();
    out.try_reserve_exact(touched.len()).map_err(|_| starved(touched.len()))?;
    for &(ord, start) in touched {
        match glued_now.get(&(ord, start)) {
            None => out.push(GlueEdit { ord, start, to: None }),
            Some(&(joined, part, target)) => {
                if glued_before.get(&(ord, start)) == Some(&(joined, part)) {
                    // The same shape and part: only a spelling of the connection changed.
                    continue;
                }
                // (A shape the model made is named, and its points numbered, as for a new connector's end: the writer has made it by then.)
                out.push(GlueEdit { ord, start, to: Some(GlueTo { target, part, at: joined }) });
            }
        }
    }
    Ok(out)
}

/// A connector's begin before its end, as a new connector's ends are named.
pub(super) fn begin_before_end(mut edits: Vec<GlueEdit>) -> Vec<GlueEdit> {
    edits.sort_unstable_by_key(|e| (e.ord, !e.start));
    edits
}

/// The ends of connectors of the file that the model glues otherwise than the file does, and the connections of the new connectors.
///
/// The model's connections that come from a connector the model made are that connector's own, written with it. The others are compared with the file's, **by the elements they join**
/// (the index maps a shape of the model to its element, and the file read again maps the baseline's shapes to theirs), end by end: an end whose connections are the file's is as it was;
/// one that has none now was taken off its shape (a shape the model deleted among them: its connector ends free); one that has one now, other than the file's, is glued to a new
/// place. **Two places for one end** (two rows for the begin that name different shapes or parts) is no glue the file can say and is refused in words. **A group of the file written anew**
/// (`replaced::groups`) is in `new_ids` although the index holds it: its element goes and another is made in its place, so an end glued to it is glued anew, to the new one (the file's connections are the model's even when only that changed).
///
/// **A connection from a group that is a one-dimensional shape is none of these**: no element says it, and the group's entry in DiaCraft's document file is made from the model whatever changed.
///
/// The work is a pass over the model's connections and the file's, each end a look in an index made once, and **counted** in the page's steps.
pub(super) fn glue_edits(
    (doc, base, line_groups): (&Page, &Page, &LineGroups),
    indexes: (&PageShapes, &PageShapes),
    deleted: &[u32],
    new_ids: &HashSet<u32>,
    work: &mut WriteWork,
) -> Result<GlueChanges, WriteError> {
    work.charge_steps(doc.connects.len())?;
    let new_connects: Vec<Connect> = doc.connects.iter().filter(|c| new_ids.contains(&c.from_sheet)).cloned().collect();
    let mine: Vec<&Connect> = doc.connects.iter().filter(|c| !new_ids.contains(&c.from_sheet) && !line_groups.doc.contains(&c.from_sheet)).collect();
    let of_file: Vec<&Connect> = base.connects.iter().filter(|c| !line_groups.base.contains(&c.from_sheet)).collect();
    let onto_new = mine.iter().any(|c| new_ids.contains(&c.to_sheet));
    if !onto_new && mine == of_file {
        return Ok((Vec::new(), new_connects));
    }
    work.charge_steps(mine.len().saturating_add(of_file.len()).saturating_mul(2))?;
    let (held, fresh) = indexes;
    let now = model_joins(held, new_ids, &mine)?;
    let before = file_joins(fresh, &of_file)?;
    let touched = touched_ends(&now, &before, deleted)?;
    let (glued_now, glued_before) = glued_ends(&now, &before, &touched)?;
    let out = glued_edits(&touched, &glued_now, &glued_before)?;
    Ok((begin_before_end(out), new_connects))
}
