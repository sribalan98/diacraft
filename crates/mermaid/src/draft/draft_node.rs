//! A flowchart node while the chart is read: its id, outline, label, style and whether it asks for an outside picture.

use crate::chart::Node;
use crate::label::Written;
use crate::notes::{Notes, class};
use crate::outline::Outline;
use crate::style::Style;

#[derive(Default)]
pub(crate) struct DraftNode<'a> {
    pub(crate) id: &'a str,
    pub(crate) outline: Outline,
    /// The name of the outline this one stands for.
    pub(crate) stands_for: Option<String>,
    pub(crate) label: Option<Written<'a>>,
    /// Whether it asks for an icon or a picture, which is not fetched.
    pub(crate) has_external: bool,
    pub(crate) style: Style,
}

impl DraftNode<'_> {
    pub(super) fn finish(&mut self, styles: Vec<usize>, notes: &mut Notes) -> Node {
        if let Some(name) = &self.stands_for {
            notes.add(class::SHAPE_APPROXIMATED, name);
        }
        if self.has_external {
            notes.add(class::EXTERNAL_IGNORED, self.id);
        }
        let label = self.label.take().map_or_else(|| self.id.to_owned(), |label| label.shown(self.id, notes));
        Node { id: self.id.to_owned(), outline: self.outline, label, styles }
    }
}
