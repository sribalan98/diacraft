//! The pools of a page: each the structure a Pool's drop makes, with the lanes the file gives it, behind everything else.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_bpmn::Notes;
use diacraft_bpmn::model::{Frame, Label, Page};
use diacraft_bpmn::notes::class;
use diacraft_doc::{Document, Shape};

use super::grid::{Frames, PoolFrame};
use super::rows::{self, Datum, Rows};
use crate::draw::container::swimlane::Created;
use crate::draw::container::swimlane_pool::{self, Pool};
use crate::draw::container::{Dir, tie_members};
use crate::draw::{page_mut, page_stats};
use crate::graphpage::{Meter, NoMemory};

/// What the model holds for a frame, a list or a lane beside its texts.
const PART_BYTES: usize = 131_072;

/// How often the model holds each text of a pool or a lane: as the heading, and as Shape Data.
const TEXT_COPIES: usize = 4;

fn bytes(label: &Label) -> usize {
    [&label.id, &label.name, &label.documentation].iter().map(|text| text.len()).fold(0, usize::saturating_add).saturating_mul(TEXT_COPIES)
}

fn text(text: &Arc<str>) -> Datum<'_> {
    Datum::Text(Cow::Borrowed(text))
}

/// The rows every element has.
pub(super) fn common(label: &Label) -> Rows<'_> {
    vec![("BpmnId", text(&label.id)), ("BpmnName", text(&label.name)), ("BpmnDocumentation", text(&label.documentation))]
}

/// Charges `meter` for all the pools of `page`, before one of them is made.
pub(super) fn charge(page: &Page, meter: &mut Meter) -> Result<(), NoMemory> {
    page.pools.iter().try_for_each(|pool| {
        let lanes = pool.lanes.iter().map(|lane| bytes(&lane.label).saturating_add(bytes(&pool.label)));
        let parts = pool.lanes.len().saturating_add(2).saturating_mul(PART_BYTES);
        meter.charge(lanes.fold(parts.saturating_add(bytes(&pool.label)), usize::saturating_add))
    })
}

/// Puts the pools of `page` on the page `id`. → what each is made of, in the order of the page's list. [`charge`] has charged for them.
pub(super) fn make(doc: &mut Document, id: u32, page: &Page, frames: &Frames) -> Result<Vec<Created>, NoMemory> {
    let mut made = Vec::with_capacity(page.pools.len());
    for (pool, frame) in page.pools.iter().zip(&frames.pools) {
        let first = page_stats(doc, id).and_then(|(highest, _)| highest.checked_add(1)).ok_or(NoMemory)?;
        let wanted = Pool {
            dir: if frame.is_vertical { Dir::Across } else { Dir::Down },
            left: frame.frame.left(),
            top: frame.frame.top(),
            width: frame.frame.size.0,
            height: frame.frame.size.1,
            strip: frame.strip,
            name: &pool.label.text,
            lanes: pool.lanes.iter().zip(&frame.lanes).map(|(lane, thickness)| (lane.label.text.as_ref(), *thickness)).collect(),
            inch: 1.0,
        };
        let (mut shapes, created) = swimlane_pool::shapes(&wanted, first).ok_or(NoMemory)?;
        // The frame, the list, which shows nothing of the file, and the lanes.
        if let Some(frame) = shapes.first_mut() {
            write(frame, &common(&pool.label));
        }
        for (shape, lane) in shapes.iter_mut().skip(2).zip(&pool.lanes) {
            let mut rows = common(&lane.label);
            rows.extend([
                ("BpmnPoolId", text(&pool.label.id)),
                ("BpmnPoolName", text(&pool.label.name)),
                ("BpmnPoolDocumentation", text(&pool.label.documentation)),
                ("BPMNPoolLanes", Datum::Count(pool.lanes.len())),
                ("BpmnMultiInstance", Datum::Truth(pool.many)),
            ]);
            write(shape, &rows);
        }
        let held = page_mut(doc, id).ok_or(NoMemory)?;
        shapes.into_iter().for_each(|shape| held.push_shape(Arc::new(shape)));
        made.push(created);
    }
    Ok(made)
}

fn write(shape: &mut Shape, rows: &Rows<'_>) {
    rows::write(Arc::make_mut(&mut shape.sheet), rows);
}

/// Whether the point `at` is in `frame`.
fn holds(frame: &Frame, at: (f64, f64)) -> bool {
    (at.0 - frame.centre.0).abs() <= frame.size.0 / 2.0 && (at.1 - frame.centre.1).abs() <= frame.size.1 / 2.0
}

/// The lane the point `at` is in, the foremost pool first: the places of the pool and the lane.
fn lane_at(pools: &[PoolFrame], at: (f64, f64)) -> Option<(usize, usize)> {
    let of_pool = |pool: &PoolFrame| (0..pool.lanes.len()).find(|lane| pool.lane(*lane).is_some_and(|frame| holds(&frame, at)));
    pools.iter().enumerate().rev().filter(|(_, pool)| holds(&pool.frame, at)).find_map(|(place, pool)| Some((place, of_pool(pool)?)))
}

/// Makes each shape whose middle is in a lane a member of it, as a drop into the lane does. Nothing is moved or fitted: the sizes are the file's.
pub(super) fn join(doc: &mut Document, id: u32, page: &Page, frames: &Frames, pools: &[Created], nodes: &[u32], notes: &mut Notes) {
    if pools.is_empty() {
        return;
    }
    let ties: Vec<(u32, u32)> = nodes
        .iter()
        .zip(&frames.nodes)
        .filter_map(|(node, frame)| {
            let (pool, lane) = lane_at(&frames.pools, frame.centre)?;
            Some((*pools.get(pool)?.lanes.get(lane)?, *node))
        })
        .collect();
    if tie_members(doc, id, &ties).is_err() {
        let names = page.pools.iter().map(|pool| pool.label.name.as_ref()).next().unwrap_or_default();
        notes.add(class::NOT_CARRIED, &format!("members of the lanes of {names}"));
    }
}
