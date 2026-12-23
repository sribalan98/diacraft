//! What a delete or a cut reads of the containers and the lists of a page (`draw::protect::deletable_with`, which holds the rule): one read of the page, its work charged.

use diacraft_doc::{Document, ShapeRef};

use super::page::Page;
use super::settings::Settings;
use super::{flowchart_of, is_flowchart_frame, is_flowchart_part, is_pool_frame, lists, lock_holds};
use crate::draw::{Problem, require_page};

/// What a delete or a cut reads of the containers and the lists of a page (`draw::protect::deletable_with`, which holds the rule): one read of the page, its work charged.
pub(crate) struct Holders<'a>(Page<'a>);

impl<'a> Holders<'a> {
    pub(crate) fn read(doc: &'a Document, page: u32) -> Result<Holders<'a>, Problem> {
        require_page(doc, page)?;
        Ok(Holders(Page::read(doc, page)?))
    }

    /// What the shape `id` holds as a whole: a container's members, then a list's, each once, as a delete of it takes them. Empty for a shape that holds none and for an `ID`
    /// that is not a shape of the page's list.
    pub(crate) fn parts(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.parts_of(id)
    }

    /// Whether the shape is a list: typed `List`, or holding shapes as a list does (code 2 of its `Relationships`).
    pub(crate) fn is_list(&self, id: u32) -> Result<bool, Problem> {
        Ok(self.is_typed_list(id) || !self.0.list_members_of(id)?.is_empty())
    }

    /// Whether the shape's `User.msvStructureType` says `List`, whatever it holds ([`Holders::is_list`] also takes a shape that holds members as a list does and is typed nothing).
    pub(crate) fn is_typed_list(&self, id: u32) -> bool {
        self.0.typed(id) == Some("List")
    }

    /// Whether the shape is the frame of a Cross-Functional Flowchart or of a BPMN pool, with its lists or without them.
    pub(crate) fn is_frame(&self, id: u32) -> Result<bool, Problem> {
        Ok(lists::role(&self.0, id)? == lists::Role::Frame || is_pool_frame(&self.0, id)?)
    }

    /// Whether the shape is one of a flowchart's or a pool's own parts: a list of lanes or of phases, a lane or a phase.
    pub(crate) fn is_flowchart_part(&self, id: u32) -> Result<bool, Problem> {
        is_flowchart_part(&self.0, id)
    }

    /// The items of the list `id` alone, in the order it names them (code 2 of its `Relationships`): the lanes of a list of lanes. [`Holders::parts`] gives its members as a container
    /// (code 1) too, which a file holds for a shape that stands in one of the lanes.
    pub(crate) fn list_members_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.list_members_of(id)
    }

    /// Whether the container keeps what it holds when it is itself kept: a locked container (Lock Container) and one on a locked layer lose no member.
    /// A flowchart's frame keeps nothing of its flowchart by its Lock Container ([`lock_holds`]), which [`Holders::lock_holds`] asks of what it holds besides.
    pub(crate) fn keeps(&self, id: u32) -> Result<bool, Problem> {
        let locked = Settings::read(&self.0, id)?.locked && !is_flowchart_frame(&self.0, id)?;
        Ok(locked || self.0.on_locked_layer(id)?)
    }

    /// Whether Lock Container of `container` holds the shape `id` ([`lock_holds`]).
    pub(crate) fn lock_holds(&self, container: u32, id: u32) -> Result<bool, Problem> {
        lock_holds(&self.0, container, id)
    }

    /// Whether the shape is on a locked layer, which a flowchart's frame asked as one is asked for without Lock Container (`draw::protect`).
    pub(crate) fn on_locked_layer(&self, id: u32) -> Result<bool, Problem> {
        self.0.on_locked_layer(id)
    }

    /// Where the shape `id` is on the page.
    pub(crate) fn shape_ref(&self, id: u32) -> Option<ShapeRef> {
        self.0.shape_ref(id)
    }

    /// The frame of the Cross-Functional Flowchart whose list of lanes `list` is, with that structure's list of phases. `None` for any other shape, for a list in no frame and for
    /// a BPMN pool's frame: a pool that DiaCraft made says so in its own row, and one from a file by the category `Pool` of its frame (M12).
    pub(crate) fn flowchart_of(&self, list: u32) -> Result<Option<(u32, Option<u32>)>, Problem> {
        flowchart_of(&self.0, list)
    }

    /// The frame of the BPMN pool whose list of lanes `list` is, told as [`Holders::flowchart_of`] tells a pool. `None` for any other shape.
    pub(crate) fn pool_of(&self, list: u32) -> Result<Option<u32>, Problem> {
        let Some(structure) = lists::structure_of(&self.0, list)? else { return Ok(None) };
        let Some(frame) = structure.frame.filter(|_| structure.lanes == list) else { return Ok(None) };
        Ok(is_pool_frame(&self.0, frame)?.then_some(frame))
    }

    /// Whether the shape stands in a container or a list.
    pub(crate) fn stands_in_one(&self, id: u32) -> Result<bool, Problem> {
        Ok(!self.0.containers_of(id)?.is_empty() || self.0.list_of(id)?.is_some())
    }
}
