//! The phases of flattening a group: its frame, its sheet, its members and its copy.

use super::super::{Lost, OBJECT_NOT_IN_FILE, PageBasis, Work, constants, is_object};
use super::shape::{is_zero, put};
use super::{End, Entry, FRAME, FRAME_IF_SET, Flattener, holds_own_formula};
use diacraft_doc::{Passthrough, Shape, ShapeList, ShapeRef, Sheet, SheetRef, owner_places_after};
use std::sync::Arc;

impl Flattener<'_, '_, '_> {
    /// The frame's and the pose's formulas of a group ([`Flattener::group_at`]): the turn and the flips it holds, and whether its frame formulas come back.
    pub(super) fn group_formulas(
        &self,
        shape: &Arc<Shape>,
        at: &ShapeRef,
        own: &SheetRef,
        up: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<bool, String> {
        // The frame's and the pose's formulas come back: their entry of DiaCraft's document file carries them, checked against the frame the reader rebuilds.
        let formulas = up && self.frame_reads_back(at, work)?;
        for name in FRAME_IF_SET {
            let cell = self.frame_cell(own, name, work)?;
            if !is_zero(cell.as_ref()) || self.zero_over_master(at, shape, name, work)? || (formulas && holds_own_formula(shape, name)) {
                put(sheet, name, cell);
            }
        }
        Ok(formulas)
    }

    /// What else the group's own sheet holds, and its frame formulas ([`Flattener::group_at`]).
    pub(super) fn group_own_sheet(&self, shape: &Shape, own: &SheetRef, formulas: bool, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        // What else the group's own sheet holds (a cell of its own, a section) is the group's data: kept as it is, for the writer to carry or refuse.
        for (name, cell) in shape.sheet.cells.iter() {
            work.tick(1)?;
            if !FRAME.contains(&name.as_str()) && !FRAME_IF_SET.contains(&name.as_str()) {
                sheet.cells.insert(name.clone(), cell.clone());
            }
        }
        for section in &shape.sheet.sections {
            work.tick(1)?;
            sheet.sections.push(Arc::clone(section));
        }
        sheet.raw = diacraft_doc::without_element_ids(&shape.sheet.raw);
        if formulas {
            // The group's own formulas of its frame, then the ones its master gives it, naming the shapes of the instance (as a member's, below).
            Self::own_formulas(shape, true, [End::Own; 2], false, sheet, work)?;
            self.inherited_frame_formulas(own, [End::Glued; 2], sheet, work)?;
        }
        Ok(())
    }

    /// The group's sheet places, its members flattened, and what they lost ([`Flattener::group_at`]).
    pub(super) fn group_members(
        &self,
        shape: &Arc<Shape>,
        at: &ShapeRef,
        formulas: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(Passthrough, Vec<Arc<Shape>>, Lost), String> {
        // The nodes of the group's sheet and of the group count the cells and the sections the group holds; the copy holds the frame as constants (and their formulas) and the rest as it is, so the
        // nodes are moved to stand after the cell or the section they followed.
        sheet.take_places_of(&shape.sheet);
        let owner_nodes = owner_places_after(&shape.passthrough, &shape.sheet, sheet);
        let (mut members, mut lost): (Vec<Arc<Shape>>, Lost) = (Vec::new(), 0);
        members.try_reserve_exact(shape.children.len()).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
        for (place, member) in shape.children.iter().enumerate() {
            work.tick(1)?;
            if member.del {
                members.push(Arc::clone(member));
                continue;
            }
            let member_at = at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?);
            // A member the file does not hold is as new as a shape of the page's top level that it does not hold: an object among them (a copy of a group that holds one)
            // is refused as one is there, under the same `Work`. A member the file holds is a shape of the file put into the group, whose element the writer
            // moves into it: it is left as it is, like a shape of the file at the top of the page, unless an earlier save flattened it.
            if !self.page_held.holds(member) && is_object(member, work)? {
                return Err(OBJECT_NOT_IN_FILE.to_owned());
            }
            // **With no file (`Basis::Model`), a member that holds what a file gave it is left as it is** but for the colours a person chose, as a
            // shape of the page's top level that holds it is: a group that holds no data of a file's of its own (a `draw:g` with no attribute) is new
            // to the save, and flattening its members with it would take each off its style sheet, and a member's style off the parent its file gave
            // it (the fill, the line and the shadow `standard` gives would go with it).
            let entry = if matches!(self.page_held, PageBasis::Model) && self.page_held.holds(member) {
                let kept = constants(member, self.page_held, at.path.len().saturating_add(1), work)?.unwrap_or_else(|| Arc::clone(member));
                let kept = self.restated(&kept, &member_at, work)?.unwrap_or(kept);
                Entry { flat: kept, lost: 0, style: None }
            } else if self.page_held.holds(member) && !self.was_flattened(member.id) {
                let (copy, lost) = self.held_at(member, &member_at, work)?;
                Entry { flat: copy.unwrap_or_else(|| Arc::clone(member)), lost, style: None }
            } else {
                let entry = self.shape_at(member, member_at, formulas, work)?;
                self.note(member.id, entry.lost);
                entry
            };
            lost |= entry.lost;
            members.push(entry.flat);
        }
        Ok((owner_nodes, members, lost))
    }

    /// The copy of a group, named after its `ID` when it has no name ([`Flattener::group_at`]).
    pub(super) fn group_copy(&self, shape: &Shape, sheet: Sheet, members: Vec<Arc<Shape>>, owner_nodes: Passthrough, lost: Lost) -> Entry {
        // A new group with no name is named after its `ID`: the key its entry in DiaCraft's document file is found by. One whose name another group of the page has keeps it here, and the
        // writer is told the one to draw it with.
        let given = self.group_names.get(&shape.id);
        let copy = Shape {
            id: shape.id,
            name: given.map_or_else(|| shape.name.clone(), |n| Some(Arc::clone(n))),
            name_u: given.map_or_else(|| shape.name_u.clone(), |n| Some(Arc::clone(n))),
            kind: shape.kind.clone(),
            master: shape.master,
            master_shape: shape.master_shape,
            del: false,
            sheet: Arc::new(sheet),
            // A group's own text is carried as it is: the writer writes it in the group's face, one more member of the group, from the words
            // [`Flattener::figure`] resolves; it is never dropped without a word.
            text: shape.text.clone(),
            data1: shape.data1.clone(),
            data2: shape.data2.clone(),
            data3: shape.data3.clone(),
            foreign: shape.foreign.clone(),
            children: ShapeList::from_vec(members),
            raw: diacraft_doc::without_element_ids(&shape.raw),
            passthrough: owner_nodes,
            // The slot goes with the copy, as `raw` and `passthrough` do, but for the ids of the file's own.
            ext: diacraft_doc::ext_without_element_ids(&shape.ext),
        };
        Entry { flat: Arc::new(copy), lost, style: None }
    }
}
