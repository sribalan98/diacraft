//! The vocabulary of a part: the format's two namespaces, and none at all (a part with no default namespace).

use diacraft_sheetxml::Vocabulary;

use super::Ns;

/// The vocabulary of a part: the format's two namespaces, and none at all (a part with no default namespace). Any other namespace is not read.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct VsdxVocabulary;

impl Vocabulary for VsdxVocabulary {
    fn reads(self, uri: Option<&str>) -> bool {
        Ns::of(uri).is_ours()
    }
}
