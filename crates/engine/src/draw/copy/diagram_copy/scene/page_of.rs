//! A page whose shapes are written.

use super::super::pages;
use super::super::shape_refs;
use crate::draw::Problem;
use crate::draw::layers::Layer;
use crate::draw::layers::read_layers;
use crate::draw::read::Reader;
use diacraft_doc::Connect;
use diacraft_doc::Page;
use diacraft_doc::ShapeRef;
use std::collections::HashMap;

/// A page whose shapes are written.
pub(super) struct PageOf<'d> {
    pub(super) page: &'d Page,
    /// Drawing units to a paper inch.
    pub(super) scale: f64,
    /// Whether it is a background page, whose shapes are locked behind the page's own.
    pub(super) behind: bool,
    pub(super) layers: Vec<Layer>,
    /// Where each shape is, by its `ID`.
    pub(super) refs: HashMap<u32, ShapeRef>,
    pub(super) glue: HashMap<u32, Vec<Connect>>,
}

impl<'d> PageOf<'d> {
    pub(super) fn of(reader: &Reader<'d>, page: &'d Page, behind: bool) -> Result<PageOf<'d>, Problem> {
        let mut glue: HashMap<u32, Vec<Connect>> = HashMap::new();
        for connect in page.connects.iter() {
            glue.entry(connect.from_sheet).or_default().push(Connect::clone(connect));
        }
        let scale = pages::sheet(reader, page.id).scale;
        Ok(PageOf { page, scale, behind, layers: read_layers(reader.doc(), page.id)?, refs: shape_refs(page), glue })
    }
}
