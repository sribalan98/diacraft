use super::*;
use crate::parts::package::{Passthrough, RawAttrs};
use std::sync::Arc;

fn kept(value: &str) -> Kept {
    Kept { raw: RawAttrs::from_pairs([("a", value.to_owned())]), kept: Passthrough::default() }
}

fn rest(value: &str) -> VsdxRest {
    VsdxRest(vec![(Arc::from("e"), kept(value))])
}

/// A slot holding the sides asked for: `odf` text, a `vsdx` rest and a `native` record, each named by its value.
fn slot(odf: &str, vsdx: Option<&str>, native: Option<&str>) -> Ext<String> {
    let mut slot = Ext::default();
    let data = slot.make_mut();
    data.odf = odf.to_owned();
    data.vsdx = vsdx.map(rest).unwrap_or_default();
    data.native = native.map(kept).unwrap_or_default();
    slot.tidy();
    slot
}

fn sides(slot: &Ext<String>) -> (String, VsdxRest, Kept) {
    let data = slot.get().cloned().unwrap_or_default();
    (data.odf, data.vsdx, data.native)
}

#[test]
fn beside_a_vsdx_file_the_odf_and_native_sides_ride_and_the_vsdx_side_does_not() {
    let all = slot("o", Some("v"), Some("n"));
    assert_eq!(sides(&all.carried_except(ExtSide::Vsdx)), ("o".to_owned(), VsdxRest::default(), kept("n")));
}

#[test]
fn beside_an_odg_the_vsdx_and_native_sides_ride_and_the_odf_side_does_not() {
    let all = slot("o", Some("v"), Some("n"));
    assert_eq!(sides(&all.carried_except(ExtSide::Odf)), (String::new(), rest("v"), kept("n")));
}

#[test]
fn a_slot_that_holds_nothing_but_the_files_own_side_carries_nothing() {
    assert!(slot("", None, None).carried_except(ExtSide::Vsdx).is_empty());
    assert!(slot("o", None, None).carried_except(ExtSide::Odf).is_empty());
    assert!(slot("", Some("v"), None).carried_except(ExtSide::Vsdx).is_empty());
    assert_eq!(Ext::<String>::default().carried_except(ExtSide::Odf), Ext::default());
}

/// Every slot of the three sides, each set or not.
fn every_slot() -> Vec<Ext<String>> {
    let mut all = Vec::new();
    for odf in ["", "o"] {
        for vsdx in [None, Some("v")] {
            for native in [None, Some("n")] {
                all.push(slot(odf, vsdx, native));
            }
        }
    }
    all
}

#[test]
fn a_slot_rides_exactly_when_a_side_but_the_files_own_holds_something() {
    for slot in every_slot() {
        let data = slot.get().cloned().unwrap_or_default();
        assert_eq!(slot.rides_except(ExtSide::Vsdx), data.odf != String::default() || data.native != Kept::default(), "{data:?}");
        assert_eq!(slot.rides_except(ExtSide::Odf), !data.vsdx.0.is_empty() || data.native != Kept::default(), "{data:?}");
    }
    assert!(!Ext::<String>::default().rides_except(ExtSide::Vsdx));
}

#[test]
fn a_slot_rides_when_something_rides_in_its_carrier() {
    for slot in every_slot() {
        for own in [ExtSide::Odf, ExtSide::Vsdx] {
            assert_eq!(slot.rides_except(own), !slot.carried_except(own).is_empty(), "{own:?} {:?}", sides(&slot));
        }
    }
}

#[test]
fn what_rides_replaces_the_other_sides_and_the_files_own_side_stays() {
    let shell = slot("so", Some("sv"), Some("sn"));
    let mut vsdx_file = slot("o", Some("v"), Some("n"));
    vsdx_file.put_except(ExtSide::Vsdx, &shell);
    assert_eq!(sides(&vsdx_file), ("so".to_owned(), rest("v"), kept("sn")));
    let mut odg_file = slot("o", Some("v"), Some("n"));
    odg_file.put_except(ExtSide::Odf, &shell);
    assert_eq!(sides(&odg_file), ("o".to_owned(), rest("sv"), kept("sn")));
}

#[test]
fn a_shell_that_holds_nothing_changes_nothing_and_nothing_put_in_leaves_the_slot_empty() {
    let mut file = slot("o", Some("v"), Some("n"));
    let before = file.clone();
    file.put_except(ExtSide::Vsdx, &Ext::default());
    assert_eq!(file, before);
    let mut bare: Ext<String> = Ext::default();
    bare.put_except(ExtSide::Vsdx, &slot("", Some("v"), None));
    assert!(bare.is_empty(), "the shell's own side is not put");
    bare.put_except(ExtSide::Odf, &slot("o", None, None));
    assert!(bare.is_empty());
}
