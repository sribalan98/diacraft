//! The fuzz target `convert_metafile` of `crates/engine/fuzz` run here: its law (`fuzz/src/convert.rs`, which `external_fuzzed` includes) held to crafted files and to files made of a metafile's
//! records.

use proptest::prelude::*;

use crate::draw::group::metafile_convert::v30_emf;
use crate::io::clipboard::external_fuzzed::law::convert::convert_metafile;

#[test]
fn the_law_holds_for_a_file_cut_anywhere_and_with_any_byte_changed() {
    let whole: Vec<u8> = [vec![0], v30_emf()].concat();
    for cut in 0..whole.len() {
        convert_metafile(&whole[..cut]);
    }
    for at in (1..whole.len()).step_by(3) {
        let mut bytes = whole.clone();
        bytes[at] ^= 0xFF;
        convert_metafile(&bytes);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 400, .. ProptestConfig::default() })]

    #[test]
    fn the_law_holds_for_files_made_of_records(first in 1u8..4, spelled in proptest::collection::vec(any::<u8>(), 0..600)) {
        convert_metafile(&[&[first][..], &spelled].concat());
    }
}
