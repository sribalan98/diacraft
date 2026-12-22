//! A master as an item of the model writer: its place and its master.

use std::sync::Arc;

use diacraft_doc::Master;

use crate::write::CT_MASTER;

use super::{Body, Content, Item};

pub(super) struct MasterItem<'a> {
    pub(super) at: usize,
    pub(super) master: &'a Arc<Master>,
}

impl<'a> Item<'a> for MasterItem<'a> {
    fn id(&self) -> u32 {
        self.master.id
    }
    fn rel_id(&self) -> Option<&'a str> {
        self.master.rel_id.as_deref()
    }
    fn part_name(&self) -> Option<&'a str> {
        self.master.part_name.as_deref()
    }
    fn content(&self) -> Content<'a> {
        Content { shapes: &self.master.shapes, connects: &self.master.connects }
    }
    fn ct(&self) -> &'static str {
        CT_MASTER
    }
    fn body(&self) -> Body<'a> {
        Body::Master(self.at)
    }
    fn needs_part(&self, _: bool) -> bool {
        self.master.part_name.is_some() || !self.master.shapes.is_empty() || !self.master.connects.is_empty()
    }
}
