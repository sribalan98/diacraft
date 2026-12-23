use super::super::*;
use diacraft_sheetxml::Vocabulary;

/// The fragments are bare: an element in no namespace, or in the empty one, is read, and an element of any other is not.
#[test]
fn the_fragments_vocabulary_reads_the_bare_names_and_no_namespace() {
    assert!(Bare.reads(None));
    assert!(Bare.reads(Some("")));
    assert!(!Bare.reads(Some("urn:other")));
    assert!(!Bare.reads(Some(super::super::names::URN)));
}
