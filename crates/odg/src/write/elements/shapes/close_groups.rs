//! The new groups of a page, each closed round its members once they are written.

use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;

use super::{Editor, NewShape, NewWrote, PageDiff, WriteError, scope_of_new};

impl Editor<'_, '_> {
    /// A new group's element holds its members: the members come after it in the list, so from the last to the first each group takes the text of its own members
    /// (which are made by then, a member that is a group having taken its own), and they have none of their own to put. **A group with elements of the file in it** (a member of
    /// the file, or a new group in it that has one) keeps its start and its end apart ([`NewWrote::tail`]), and the plan puts its members between them.
    /// A group's start already holds its title, its description, its event listeners and its glue points ([`Editor::group_open`]).
    pub(super) fn close_new_groups(
        &mut self,
        (news, members_of): (&[NewShape], &[Vec<usize>]),
        (texts, wrote_all): (&mut [String], &mut [NewWrote]),
        (diff, scan): (&PageDiff, &ScanPage),
    ) -> Result<(), WriteError> {
        let mut split = vec![false; news.len()];
        for (k, n) in news.iter().enumerate().rev() {
            if n.shape.children.is_empty() {
                continue;
            }
            let mut inside = String::new();
            let own = members_of.get(k).map_or(&[][..], Vec::as_slice);
            self.work.group_members = self.work.group_members.saturating_add(own.len() as u64);
            let held_members = own.len() != n.shape.children.len() || own.iter().any(|m| split.get(*m).copied().unwrap_or(false));
            if let Some(slot) = split.get_mut(k) {
                *slot = held_members;
            }
            if !held_members {
                for &m in own {
                    inside.push_str(&std::mem::take(texts.get_mut(m).ok_or(WriteError::Mismatch("a new group has a member that is not made"))?));
                }
            }
            let open = std::mem::take(texts.get_mut(k).ok_or(WriteError::Mismatch("a new group is not made"))?);
            let pfx = Pfx::of(&mut self.scopes, scope_of_new(n, scan), self.work);
            // **The figure the group draws itself is one more member**: first behind the members, last over them.
            let (before, after) = self.new_face(n, (diff, scan), &pfx, wrote_all.get_mut(k))?;
            let link_end = wrote_all.get_mut(k).map(|wrote| std::mem::take(&mut wrote.link_end)).unwrap_or_default();
            let end = format!("{after}</{}:g>{link_end}", pfx.draw);
            let whole = if held_members {
                let head = format!("{open}{before}");
                self.work.charge_copy(head.len().saturating_add(end.len()), self.limits)?;
                if let Some(wrote) = wrote_all.get_mut(k) {
                    wrote.tail = Some(end);
                }
                head
            } else {
                let whole = format!("{open}{before}{inside}{end}");
                self.work.charge_copy(whole.len().saturating_sub(inside.len()), self.limits)?;
                whole
            };
            if let Some(slot) = texts.get_mut(k) {
                *slot = whole;
            }
        }
        Ok(())
    }
}
