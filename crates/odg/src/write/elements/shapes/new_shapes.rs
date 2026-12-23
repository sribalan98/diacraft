//! Writing the new shapes of a page: their styles and their elements.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Connect;
use diacraft_sort::SharedSort as _;

use crate::ext::connects::EndGlue;
use crate::ext::native::named_sheets;
use crate::ext::payload;
use crate::index::PageShapes;
use crate::read::values::names::Ns;
use crate::write::changes::compare::{GlueEdit, GlueTo, NewShape, PageDiff, end_named};
use crate::write::elements::{geometry, groups::Span, own};
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::splice::attrs::TagEdit;
use crate::write::splice::shapes::poly::Placed as PolyPlaced;

use super::args::{ConnectorText, LineText};
use super::links;
use super::objects;
use super::segment;
use super::{
    Editor, Element, GLUE_CELLS, Kind, Names, NewWrote, Prepared, Target, TierCtx, WriteError, glue_on_frame, glue_onto_connectors, glue_point,
    held_name, is_free_glue, is_new_picture, line_pattern_note, placed_new_targets, scope_of_new, side_glue_id, unwritten,
};

/// The data of the page's new shapes found before the elements are made.
struct NewPlan<'a> {
    new_at: HashMap<u32, usize>,
    by_connector: HashMap<u32, Vec<&'a Connect>>,
    new_ids: HashSet<u32>,
    polys: Vec<Option<PolyPlaced>>,
    unnamed_lines: HashSet<usize>,
    onto_glue: HashMap<u32, Vec<payload::Glue>>,
    glued_now: Vec<(GlueEdit, GlueTo)>,
}

/// What one shape of the loop writes.
struct ShapeStep<'a, 'p, 't> {
    scan: &'a ScanPage,
    diff: &'a PageDiff,
    zs: &'a [Option<i64>],
    k: usize,
    n: &'a NewShape,
    prepared: &'a mut HashMap<usize, Prepared>,
    ids: &'a HashMap<Target, String>,
    plan: &'a NewPlan<'p>,
    members_of: &'a [Vec<usize>],
    inside: &'a [Span],
    standard_glued: &'a HashMap<u32, Vec<u32>>,
    own_glue: &'a HashSet<u32>,
    tc: &'a TierCtx<'t>,
}

type Targets<'a> = (&'a dyn Fn(u32) -> Option<String>, &'a dyn Fn(u32, u32) -> Option<u32>, &'a dyn Fn(u32, u32) -> bool);

type GlueNumbering = (Vec<(u32, u32)>, HashSet<u32>, HashMap<usize, Prepared>);

/// Writes the new shapes of a page and gives, for each, what was written in its element.
pub(super) fn write(
    ed: &mut Editor<'_, '_>,
    scan: &ScanPage,
    diff: &PageDiff,
    held: &PageShapes,
    zs: &[Option<i64>],
) -> Result<(Vec<String>, Vec<NewWrote>), WriteError> {
    let news = &diff.new;
    let plan = plan(ed, diff)?;
    let ids = name_targets(ed, scan, diff, held, &plan)?;
    let (glued_parts, own_glue, prepared) = own_glue_numbering(ed, scan, diff, held, &plan, news)?;
    let standard_glued = standard_glued(ed, &glued_parts)?;
    let referenced = referenced_shapes(ed, diff, &plan, news)?;
    let (members_of, inside) = members(ed, news)?;
    let tc = TierCtx { referenced: &referenced, new_ids: &plan.new_ids, held, onto: &plan.onto_glue, stamped: &diff.stamped };
    let target_of = |id: u32| target_of(id, &plan.new_at, held);
    let mut prepared = prepared;
    let mut placed = ed.placed_targets(scan, diff, &target_of)?;
    placed_new_targets(&mut placed, news, &prepared, diff);
    let is_free = |id: u32, part: u32| matches!(target_of(id), Ok(Target::New(i)) if is_free_glue(news, (i, part), (&plan.polys, &plan.unnamed_lines), &plan.by_connector));
    let (page_id, sides) = ed.page_sides(diff);
    let names = |c: u32| target_of(c).ok().and_then(|t| ids.get(&t).cloned());
    let flipped = |c: u32| {
        diff.target_flips.get(&c).is_some_and(|(x, y)| x != y)
            && match target_of(c) {
                Ok(Target::New(i)) => {
                    news.get(i).is_some_and(|t| t.shape.children.is_empty() && !is_new_picture(&t.shape) && t.shape.sheet.cell("BeginX").is_none())
                }
                Ok(Target::Ord(o)) => scan.shape(o).is_some_and(|t| glue_on_frame(t.kind)),
                Err(_) => false,
            }
    };
    let glue_of = |c: u32, row: u32| glue_point(row, own_glue.contains(&c), side_glue_id(&sides, page_id, c, row), placed.get(&c), flipped(c));
    ed.write_glued_now(scan, &plan.glued_now, (&names, &glue_of, &is_free))?;
    let mut texts: Vec<String> = Vec::new();
    texts.try_reserve_exact(news.len()).map_err(|_| WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 })?;
    let mut wrote_all = Vec::with_capacity(news.len());
    for (k, n) in news.iter().enumerate() {
        let step = ShapeStep {
            scan,
            diff,
            zs,
            k,
            n,
            prepared: &mut prepared,
            ids: &ids,
            plan: &plan,
            members_of: &members_of,
            inside: &inside,
            standard_glued: &standard_glued,
            own_glue: &own_glue,
            tc: &tc,
        };
        let (text, wrote) = write_one(ed, step, (&names, &glue_of, &is_free)).map_err(|e| e.on_shape(diff.page_at, n.shape.id, &n.shape.sheet))?;
        texts.push(text);
        wrote_all.push(wrote);
    }
    ed.close_new_groups((news, &members_of), (&mut texts, &mut wrote_all), (diff, scan))?;
    ed.notes.extend(line_groups_note(diff));
    Ok((texts, wrote_all))
}

/// The note of the new groups of the page that are one-dimensional shapes: another program shows a group and not its ends, nor what they are joined to.
fn line_groups_note(diff: &PageDiff) -> Option<crate::SaveNote> {
    let groups = diff.new.iter().filter(|n| !n.shape.children.is_empty() && n.shape.sheet.cell("BeginX").is_some()).count();
    let glued = diff.new_connects.iter().filter(|c| diff.line_groups.contains(&c.from_sheet)).count();
    (groups > 0).then_some(crate::SaveNote::LineGroups { page: diff.page_at, groups, glued })
}

fn target_of(id: u32, new_at: &HashMap<u32, usize>, held: &PageShapes) -> Result<Target, WriteError> {
    match (new_at.get(&id), held.ordinal(id)) {
        (Some(i), _) => Ok(Target::New(*i)),
        (None, Some(o)) => Ok(Target::Ord(o)),
        _ => Err(WriteError::Unsupported("a connector glued to a shape the file does not hold")),
    }
}

/// The segments written as outlines, the connectors glued to connectors, the glue of the file's connectors the model changed and its ids, found before anything is written.
fn plan<'a>(ed: &mut Editor<'_, '_>, diff: &'a PageDiff) -> Result<NewPlan<'a>, WriteError> {
    let news = &diff.new;
    let new_at: HashMap<u32, usize> = news.iter().enumerate().map(|(i, n)| (n.shape.id, i)).collect();
    let mut by_connector: HashMap<u32, Vec<&Connect>> = HashMap::new();
    for c in diff.connects_of_elements() {
        by_connector.entry(c.from_sheet).or_default().push(c);
    }
    // The segments of a geometry of their own that are written as the outline they draw, by the shape's place in the list: found before the elements are made. **Only a segment
    // that is glued at no end**: a polyline has no glue another program keeps, so a segment glued at an end, at one or at both, is a connector of the type `line`
    // ([`Editor::connector_text`]), whose glue is the element's own. A polyline has no glue, so the connections of the page are all the glue the elements are written with.
    let new_ids: HashSet<u32> = news.iter().map(|n| n.shape.id).collect();
    let polys = ed.polys_of(news, diff, &by_connector)?;
    let unnamed_lines = ed.unnamed_lines(news)?;
    let onto_glue = glue_onto_connectors(
        &by_connector,
        &|id, part| is_free_glue(news, (new_at.get(&id).copied().unwrap_or(usize::MAX), part), (&polys, &unnamed_lines), &by_connector),
        (news, &new_at),
    );
    let glued_now: Vec<(GlueEdit, GlueTo)> = diff.glue.iter().filter_map(|e| e.to.map(|to| (*e, to))).collect();
    Ok(NewPlan { new_at, by_connector, new_ids, polys, unnamed_lines, onto_glue, glued_now })
}

/// The ids, in the order the connectors name their shapes: the begin of each, then its end. **The model writer writes the ids a shape was read with** (
/// `Editor::kept_markup` puts them on its tag as the file had them), so a new target is given an id above every number the shapes of the model hold, found once for the save.
fn name_targets(
    ed: &mut Editor<'_, '_>,
    scan: &ScanPage,
    diff: &PageDiff,
    held: &PageShapes,
    plan: &NewPlan<'_>,
) -> Result<HashMap<Target, String>, WriteError> {
    let news = &diff.new;
    if ed.work.model_path && ed.work.held_id_max.is_none() {
        let found = ed.largest_held_id()?;
        ed.work.held_id_max = Some(found);
        ed.max_id = ed.max_id.max(found);
    }
    let mut names = Names { next_id: ed.max_id, ..Names::default() };
    let target_for = |id: u32| target_of(id, &plan.new_at, held);
    for n in news.iter().filter(|n| n.shape.sheet.cell("BeginX").is_some()) {
        let mut glued: Vec<&Connect> = plan.by_connector.get(&n.shape.id).cloned().unwrap_or_default();
        glued.shared_sort_by_key(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("End")));
        for c in glued {
            let target = target_for(c.to_sheet)?;
            ed.name_target(scan, news, target, &mut names)?;
        }
    }
    // Then the shapes the connectors of the file are glued to now, in the order of the connectors and their ends.
    ed.work.charge_steps(plan.glued_now.len())?;
    for (_, to) in &plan.glued_now {
        let target = target_for(to.target)?;
        ed.name_target(scan, news, target, &mut names)?;
    }
    let Names { ids, to_write, .. } = names;
    for (ord, value) in to_write {
        let shape = scan.shape(ord).ok_or(WriteError::Mismatch("a shape the connector names is not in the part"))?;
        let mut tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
        ed.work.charge_attribute(ed.limits)?;
        // A part of ODF 1.0 or 1.1 names a shape by `draw:id` alone: `xml:id` is 1.2's.
        if !ed.legacy {
            ed.work.charge_attribute(ed.limits)?;
            tag.add_xml_id(&mut ed.splicer, &value)?;
        }
        tag.add(&mut ed.splicer, &mut ed.scopes, ed.work, Ns::Draw, "id", &value)?;
    }
    Ok(ids)
}

/// The shapes glued to whose rows are their own glue points, so that row r is glue id r + 4 (`diacraft:glue="own"`), and the new custom shapes made ahead of
/// their turn for it (see [`Editor::glue_numbering`]; the loop below takes them).
fn own_glue_numbering(
    ed: &mut Editor<'_, '_>,
    scan: &ScanPage,
    diff: &PageDiff,
    held: &PageShapes,
    plan: &NewPlan<'_>,
    news: &[NewShape],
) -> Result<GlueNumbering, WriteError> {
    let glued_parts: Vec<(u32, u32)> = diff
        .connects_of_elements()
        .filter_map(|c| Some((c.to_sheet, c.to_part?)))
        .chain(plan.glued_now.iter().map(|(_, to)| (to.target, to.part)))
        .collect();
    let target_for = |id: u32| target_of(id, &plan.new_at, held);
    let (own_glue, prepared) = ed.glue_numbering(scan, news, &glued_parts, &target_for)?;
    Ok((glued_parts, own_glue, prepared))
}

/// The standard rows (0 to 3) each shape is glued at (`ToPart` 100 and the row), for the model path's judgement of its pose.
fn standard_glued(ed: &mut Editor<'_, '_>, glued_parts: &[(u32, u32)]) -> Result<HashMap<u32, Vec<u32>>, WriteError> {
    ed.work.charge_steps(glued_parts.len())?;
    let mut standard_glued: HashMap<u32, Vec<u32>> = HashMap::new();
    for (shape, row) in glued_parts.iter().filter_map(|(shape, part)| Some((*shape, part.checked_sub(100).filter(|row| *row < 4)?))) {
        standard_glued.entry(shape).or_default().push(row);
    }
    Ok(standard_glued)
}

/// The shapes another shape's formula or glue names keep their `ID`s in the file: the glue of the new connectors and the formulas of the new shapes, but
/// the cells of a glued end, which the reader rebuilds from the file's own glue whatever the model's `ID`s were (an end that no element glues has the formula its cells hold). The new shapes the page's comments are on keep their `ID`s too: a
/// comment names its shape by it.
fn referenced_shapes(ed: &mut Editor<'_, '_>, diff: &PageDiff, plan: &NewPlan<'_>, news: &[NewShape]) -> Result<HashSet<u32>, WriteError> {
    let mut referenced: HashSet<u32> = HashSet::new();
    referenced.extend(diff.tied.iter().copied());
    for c in &diff.new_connects {
        // The shape a connector is glued to is named by it; the connector, which names, is not named.
        referenced.insert(c.to_sheet);
    }
    referenced.extend(plan.glued_now.iter().map(|(_, to)| to.target));
    for n in news {
        ed.work.charge_compared(ed.limits)?;
        // (No element says the ends of a group: its formulas ride as they are.)
        let glue = plan.by_connector.get(&n.shape.id).map_or(&[][..], Vec::as_slice);
        let glued = |begin: bool| glue.iter().find(|c| end_named(c.from_cell.as_deref()) == Some(begin)).map(|c| EndGlue::of(c));
        let ends = GLUE_CELLS.iter().zip([true, false]).filter_map(|(cells, begin)| Some((cells, glued(begin)?)));
        let by_glue = |name: &str, end: EndGlue| !own::END_CELLS.contains(&name) || end.gives_cell(n.shape.sheet.cell(name));
        let rebuilt: Vec<&str> = ends.flat_map(|(cells, end)| cells.iter().copied().filter(move |name| by_glue(name, end))).collect();
        referenced.extend(named_sheets(&n.shape.sheet, &rebuilt));
    }
    Ok(referenced)
}

/// The members of each new group, by the group's place in the list, made once: a group finds its members in its own list and does not look at every new shape. And what the members of each new group take up in its frame, to the leaves: found once for the page.
fn members(ed: &mut Editor<'_, '_>, news: &[NewShape]) -> Result<(Vec<Vec<usize>>, Vec<Span>), WriteError> {
    let too_many = || WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 };
    let mut members_of: Vec<Vec<usize>> = Vec::new();
    members_of.try_reserve_exact(news.len()).map_err(|_| too_many())?;
    members_of.resize_with(news.len(), Vec::new);
    for (m, n) in news.iter().enumerate() {
        if let Some(list) = n.parent.and_then(|p| members_of.get_mut(p)) {
            list.try_reserve(1).map_err(|_| too_many())?;
            list.push(m);
            ed.work.group_members = ed.work.group_members.saturating_add(1);
        }
    }
    let inside = crate::write::elements::groups::spans_inside(news, &mut ed.work.group_boxes)?;
    Ok((members_of, inside))
}

/// Writes one shape's element and answers what was written, its notes and its charge.
fn write_one(ed: &mut Editor<'_, '_>, step: ShapeStep<'_, '_, '_>, targets: Targets<'_>) -> Result<(String, NewWrote), WriteError> {
    // The element is a child of the page, whatever it follows: its prefixes are those the page binds, and not those a shape it follows
    // declares on its own start tag.
    let pfx = Pfx::of(&mut ed.scopes, scope_of_new(step.n, step.scan), ed.work);
    // A shape that holds the ids it was read with writes them as they were (`kept_markup`), and is not given one.
    let id = if ed.work.model_path && held_name(&step.n.shape, ed.legacy).is_some() { None } else { step.ids.get(&Target::New(step.k)).cloned() };
    let z = step.zs.get(step.k).copied().flatten();
    let kind = shape_kind(step.n, step.k, step.plan);
    let (read, refused, kind, made) = prepare(ed, step.n, kind, step.scan, &pfx, &mut *step.prepared, step.k)?;
    ed.note_stand_in(step.n, kind, step.diff.page_at);
    ed.kept = made;
    ed.kept.read = read;
    ed.kept.left_attrs = ed.kept.left_attrs.saturating_add(refused);
    if ed.work.model_path {
        let glued = step.standard_glued.get(&step.n.shape.id).map(Vec::as_slice).unwrap_or_default();
        ed.kept.rows_ride = ed.pose_since_read(step.n, kind, (glued, step.own_glue.contains(&step.n.shape.id)))?;
    }
    let area = if kind == Kind::Custom && ed.kept.geometry.is_none() { geometry::rotated_text_area(&step.n.shape.sheet) } else { None };
    ed.rich = ed.rich_text_of(step.n, kind, step.scan, &pfx, step.diff.page_at, area.is_some() && ed.kept.read.is_none())?;
    let was_read = ed.kept.read.is_some();
    let round = links::round(ed, step.n, step.scan, &pfx)?;
    let (text, mut wrote) = element_text(ed, &step, &pfx, kind, (id.as_deref(), z, area.as_deref()), targets)?;
    // The hyperlinks the shape stands in go round its element: a group's end once its members are in it.
    let text = if kind == Kind::Group {
        wrote.link_end = round.end;
        round.start + &text
    } else {
        round.start + &text + &round.end
    };
    if wrote.outline_approximated {
        ed.notes.push(crate::SaveNote::OutlineApproximated { page: step.diff.page_at, shape: step.n.shape.id });
    }
    // A line whose pattern is a master is solid in the file, and the save says so.
    ed.notes.extend(line_pattern_note(step.diff.page_at, &step.n.shape));
    // What the shape held that no element of this writer's can hold is said, and not dropped without a word.
    let left =
        (ed.work.model_path || kind == Kind::Object || (kind == Kind::Plain && was_read)).then_some((ed.kept.left_attrs, ed.kept.left_elements));
    ed.notes.extend(unwritten(step.diff.page_at, &step.n.shape, ed.doc, (kind, round.left), left));
    ed.work.charge_copy(text.len(), ed.limits)?;
    Ok((text, wrote))
}

/// The kind a shape is written as before its read element decides: a group, a picture, a custom shape, a segment written as its outline, a line, or a connector.
fn shape_kind(n: &NewShape, k: usize, plan: &NewPlan<'_>) -> Kind {
    let sheet = &*n.shape.sheet;
    // A 1-D shape that has a route (a connector's route cells), or that is glued to a shape (`connector.add` makes one with neither route cell), is a
    // connector; one that is neither is a line, drawn with the line tool.
    // A new picture: a frame holding the picture, inline in a flat drawing and as a new entry of a package.
    if !n.shape.children.is_empty() {
        Kind::Group
    } else if is_new_picture(&n.shape) {
        Kind::Picture
    } else if sheet.cell("BeginX").is_none() {
        Kind::Custom
    } else if plan.polys.get(k).is_some_and(Option::is_some) {
        Kind::Poly
    } else if sheet.cell("ShapeRouteStyle").is_none() && sheet.cell("ConLineRouteExt").is_none() && !plan.by_connector.contains_key(&n.shape.id) {
        Kind::Line
    } else {
        Kind::Connector
    }
}

/// What the shape held when an `.odg` reader made it: a shape whose outline is its own element's, and as it was read, is written as that element. And the markup
/// of the file the shape keeps (the model path writes it back; see `kept_markup`). A shape a connector is glued to had both made already (see `prepared`).
fn prepare(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    kind: Kind,
    scan: &ScanPage,
    pfx: &Pfx,
    prepared: &mut HashMap<usize, Prepared>,
    k: usize,
) -> Result<(Option<super::AsRead>, usize, Kind, super::KeptMarkup), WriteError> {
    match prepared.remove(&k) {
        Some(p) => Ok((p.read, p.refused, p.kind, p.made)),
        None => {
            let (read, refused, kind) = ed.as_read_kind(n, kind)?;
            let frame = kind == Kind::Picture || read.as_ref().is_some_and(|r| r.element == "frame");
            let made = ed.kept_markup(n, (kind, frame), scan, pfx, read.as_ref())?;
            Ok((read, refused, kind, made))
        }
    }
}

/// The element of one new shape, by its kind.
fn element_text(
    ed: &mut Editor<'_, '_>,
    step: &ShapeStep<'_, '_, '_>,
    pfx: &Pfx,
    kind: Kind,
    (id, z, area): (Option<&str>, Option<i64>, Option<&str>),
    targets: Targets<'_>,
) -> Result<Element, WriteError> {
    let (scan, diff, plan, members_of, inside, k, n, tc) = (step.scan, step.diff, step.plan, step.members_of, step.inside, step.k, step.n, step.tc);
    let (text, wrote) = match kind {
        Kind::Group => {
            let own = members_of.get(k).map_or(&[][..], Vec::as_slice);
            ed.work.group_members = ed.work.group_members.saturating_add(own.len() as u64);
            // A group whose frame is not the box of its members is written as its members all the same, and says so, **but for one whose frame the file keeps**
            // (a package's entry, a flat drawing's style on the group), which reads back as the session has it.
            let inside = inside.get(k).copied().unwrap_or(crate::write::elements::groups::Span::Empty);
            // **A group with a face keeps its frame**: the face is written on it, and the reader puts the group back on it, with or without an entry.
            let faced = ed.has_face(n);
            // **A turned or flipped group's frame has no place but in the file's kept frame or its face**: it is said where it has neither, whatever its frame is.
            let boxed = crate::write::elements::groups::check_frame(n, inside)?;
            let turned = n.outer_turn.then(&n.shape.sheet).is_none_or(|turn| !turn.is_upright());
            let kept = diff.kept_frames.get(&n.shape.id).copied();
            if (turned || !boxed) && !faced && kept.is_none() {
                let (glued, glued_total) = crate::write::elements::groups::glued_to(&diff.glued_to_groups, n.shape.id);
                ed.notes.push(crate::SaveNote::GroupFrameNotKept { page: diff.page_at, shape: n.shape.id, glued, glued_total });
            }
            // A flat drawing has no document file: its kept frame rides on the group's own style.
            ed.group_open(n, pfx, (id, z), kept.filter(|_| ed.flat))?
        }
        Kind::Line => ed.line_text(LineText { n, diff, pfx, id, z, tc })?,
        Kind::Connector => ed.connector_text(ConnectorText {
            n,
            diff,
            pfx,
            connects: plan.by_connector.get(&n.shape.id).map(Vec::as_slice).unwrap_or_default(),
            id,
            z,
            tc,
            targets,
        })?,
        Kind::Custom => ed.custom_text(n, diff, pfx, (id, z), tc, area)?,
        Kind::Poly => {
            let placed =
                plan.polys.get(k).and_then(Option::as_ref).ok_or(WriteError::Mismatch("a segment written as its outline that was not placed"))?;
            ed.poly_text(segment::PolyText { n, diff, pfx, id, z, tc, placed })?
        }
        Kind::Picture => ed.picture_text(n, diff, pfx, id, z, tc)?,
        Kind::Object => {
            let read = ed.kept.read.take().ok_or(WriteError::Mismatch("an object that holds nothing it was read with"))?;
            ed.object_text(objects::ObjectText { n, diff, scan, pfx, id, z, tc, read: &read })?
        }
        Kind::Plain => {
            let read = ed.kept.read.take().ok_or(WriteError::Mismatch("a plain shape that holds nothing it was read with"))?;
            ed.plain_text(n, diff, pfx, (id, z), tc, &read)?
        }
    };
    Ok((text, wrote))
}
