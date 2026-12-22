//! A page as an item of the model writer: its place and its page.

use std::sync::Arc;

use diacraft_doc::Page;

use crate::write::CT_PAGE;

use super::{Body, Content, Item};

pub(super) struct PageItem<'a> {
    pub(super) at: usize,
    pub(super) page: &'a Arc<Page>,
}

impl<'a> Item<'a> for PageItem<'a> {
    fn id(&self) -> u32 {
        self.page.id
    }
    fn rel_id(&self) -> Option<&'a str> {
        self.page.rel_id.as_deref()
    }
    fn part_name(&self) -> Option<&'a str> {
        self.page.part_name.as_deref()
    }
    fn content(&self) -> Content<'a> {
        Content { shapes: &self.page.shapes, connects: &self.page.connects }
    }
    fn ct(&self) -> &'static str {
        CT_PAGE
    }
    fn body(&self) -> Body<'a> {
        Body::Page(self.at)
    }
    fn background(&self) -> bool {
        self.page.background
    }
    fn needs_part(&self, drawing: bool) -> bool {
        self.page.part_name.is_some() || !self.page.shapes.is_empty() || !self.page.connects.is_empty() || (self.page.rel_id.is_none() && drawing)
    }
}
