//! The vocabulary of a legacy XML drawing, for the shared scope of namespaces.

use diacraft_sheetxml::Vocabulary;

use super::Space;

/// The vocabulary of a legacy XML drawing, for the shared scope of namespaces.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Legacy;

impl Vocabulary for Legacy {
    fn reads(self, uri: Option<&str>) -> bool {
        Space::of(uri).is_ours()
    }
}
