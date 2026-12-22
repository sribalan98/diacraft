//! The header record of an EMF as a record of the walk: its `Size` says where the first record after it starts.

use diacraft_metafile::{Detail, parse};

use crate::build::*;

#[test]
fn a_header_whose_size_runs_past_the_data_is_reported_cut_short() {
    // A record whose `Size` runs past the data ends the walk, and the picture is reported as cut short. The header is the first record:
    // with a `Size` far past the end, no record after it is read, and the picture must not pass for one drawn in full.
    let mut bytes = emf(&[r(43, &i32s(&[0, 0, 10, 10]))]);
    bytes[4..8].copy_from_slice(&0x7FFF_FFF0u32.to_le_bytes());
    let pic = parse(&bytes).unwrap();
    assert!(pic.items.is_empty(), "no record after the header is read");
    assert_eq!(pic.report.first(), Some(Detail::CutShort), "{:?}", pic.report);
}
