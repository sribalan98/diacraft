//! The phases of an edit between its closure and its commit, as methods of [`Session`].

use diacraft_doc::Document;

use super::{Finish, Followed, Session, check_label, held, saveable};
use crate::error::{Result, failed, shown};

impl Session {
    /// What follows the edit on its copy `next`, in the step of the edit: the connectors round a shape that landed on a route, the cells that read a name, the design pages, the walls
    /// and the parts of a garden or of a panel. → what the rules of the parts said and made. A problem names the step `label`.
    pub(super) fn follow_in_step(&self, next: &mut Document, before: &Document, label: &str) -> Result<Followed> {
        // A shape the edit landed on a connector's route sends the connector round it, in the step of the edit and after any split the edit made.
        crate::draw::route_landed(next, before).map_err(|problem| problem.into_engine(label))?;
        // The cells that read masters and styles by a name the edit gave another reading are worked out in the step of the edit, before the groups are fitted to what
        // that moved.
        crate::draw::settle_part_names(next, before).map_err(|problem| problem.into_engine(label))?;
        // A design page takes the size and the scale of the largest page that uses it, in the step of the edit.
        crate::draw::decor::follow_pages(next, before).map_err(|problem| problem.into_engine(label))?;
        // The walls of a floor plan whose page the edit changed are drawn again, joined and opened where doors are, in the step of the edit.
        crate::draw::floorplan::follow(next, before).map_err(|problem| problem.into_engine(label))?;
        // The parts of a raised bed garden and of an electrical panel that the edit changed follow it, in the step of the edit.
        self.follow_parts(next, before).map_err(|problem| problem.into_engine(label))
    }

    /// Shows in the copy `next` what the edit changed by its fields, its classifier lists and its groups, and keeps for the command's answer what the routing and the refit left.
    pub(super) fn fit_step(&mut self, step: &Finish<'_>, next: &mut Document) -> Result<()> {
        let (before, label) = (step.before, step.label);
        // The fields that read a cell the edit changed, of another shape too (the length of a line glued to a shape that moved), show what it is now, in the step of the edit:
        // before the lists are laid out and the groups fitted, which a longer text can change.
        crate::draw::fields::follow_edit(before, next);
        let shown = next.clone();
        // The classifier lists whose own size or header, or whose items' heights, the edit changed are laid out in the step of the edit.
        crate::draw::container::follow_edit(before, next).map_err(|problem| problem.into_engine(label))?;
        // The groups a changed member is in are the box of their members again, in the step of the edit.
        // A group that cannot be fitted is left and said, whether or not the file holds it (the `.odg` writer writes a group whose frame is not the box of its
        // members as its members and says so in a note, so the edit is not refused for it).
        let refit = crate::draw::refit_groups(before, next).map_err(|problem| problem.into_engine(label))?;
        // The fields of an org chart position's tree that read its data show what the edit gave it, in the step of the edit (provisional).
        crate::draw::relayout::org_group::refresh_fields_after_edit(before, next);
        // And the fields that read what the lists and the groups have just changed (a line glued to a group that is wider now).
        crate::draw::fields::follow_edit(&shown, next);
        // The settling of names, the design pages and walls that follow, and the fields can route connectors too: any they left are said in the command's answer, before the refit's.
        self.keep_left(step.routes.take_left());
        self.keep_left((refit.left, refit.unlisted));
        // The refit works cells out too, so the calls dropped are taken after it.
        self.setf_dropped = self.setf_dropped.saturating_add(step.setf.take());
        Ok(())
    }

    /// The name of the step that makes `next`: what `name` chooses by what the edit and the steps after it made of the drawing, else `label`. Inside an undo group the group's name
    /// stands. A chosen name follows the rule for names, as `label` does.
    pub(super) fn step_name<'a, T>(
        &self,
        label: &'a str,
        next: &Document,
        value: &T,
        name: impl FnOnce(&Document, &T) -> Option<&'static str>,
    ) -> Result<&'a str> {
        if self.group.is_some() {
            return Ok(label);
        }
        let Some(chosen) = name(next, value) else { return Ok(label) };
        check_label(chosen)?;
        Ok(chosen)
    }

    /// What admits the edit that made `next`: the count of what the session holds with it and the undo steps to let go of, or the refusal, with nothing changed ([`held::plan`]), and
    /// what to keep of the judgement of a drawing that saves as `.diacraft` ([`saveable`]). **It may let go of the document a pending stamp keeps** (`step.read`).
    pub(super) fn admit(&mut self, step: &mut Finish<'_>, next: &Document) -> Result<(held::Plan, Option<saveable::Verdict>)> {
        let (label, figure, before) = (step.label, step.figure, step.before);
        // No file holds a section of more rows than the model's most, whatever the drawing was read from, so this comes before what judges the size of one type of file. The rows are counted
        // in the copy, before it becomes the drawing.
        if let Some(words) = saveable::section_rows_refusal(before, next) {
            return Err(failed(&shown(label), words));
        }
        // What the session holds, with the edit: the count is kept, and the edit adds what it copied. Past the figure the oldest undo steps make room, and an edit that cannot be
        // made to fit is refused with nothing changed ([`held::plan`]).
        let plan = match self.plan_edit(label, figure, before, next, step.read.as_ref()) {
            Ok(plan) => plan,
            Err(refused) if step.read.is_some() => {
                // **A refusal that the document a pending stamp keeps may be the cause of** (the drawing and its history fit, and the document that the drawing was read as, which nothing but
                // the stamp holds, is what passes the figure): the stamp is made now, which lets go of the document, and the edit is judged again without it. A drawing is not refused an edit
                // because it was read from a foreign file and saved. A stamp that does not fit beside what the process holds is none for good, which a model writer reads as edited.
                step.read = None;
                let _ = self.content_stamp();
                if let Some(state) = self.state.as_mut() {
                    state.note_read(false);
                }
                self.plan_edit(label, figure, before, next, None).map_err(|_| refused)?
            }
            Err(refused) => return Err(refused),
        };
        // The figure admits the edit; a drawing that saves as `.diacraft` is judged by that save besides, so that what is allowed can be saved ([`saveable`]).
        let verdict = self.judge_saveable(label, before, next, step.read.as_ref(), &plan)?;
        Ok((plan, verdict))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/edit_phases/tests.rs"]
mod tests;
