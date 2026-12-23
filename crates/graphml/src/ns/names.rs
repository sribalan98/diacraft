//! The vocabulary of GraphML: an element is read only when it is in the GraphML namespace.

use diacraft_sheetxml::ns::Vocabulary;

use super::Space;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Names;

impl Vocabulary for Names {
    fn reads(self, uri: Option<&str>) -> bool {
        Space::of(uri) == Space::Graphml
    }
}
