use super::*;

#[test]
fn the_list_is_in_the_order_of_the_ids_so_that_the_search_finds_every_one() {
    assert!(RENEWED.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    // A master of [`RENEWED`] that [`RESIZED`] lists too writes the later ordinal.
    assert!(
        RENEWED.iter().all(|(id, ordinal)| ordinal_of(id) == Some(RESIZED.iter().find(|(held, _)| held == id).map_or(*ordinal, |(_, later)| *later)))
    );
    assert_eq!(ordinal_of("center_drag_circle"), None);
}

#[test]
fn a_resized_master_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    assert!(RESIZED.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    let all: Vec<_> = crate::stencil::all_masters().collect();
    for (id, ordinal) in RESIZED {
        assert_eq!(ordinal_of(id), Some(ordinal), "{id}");
        let master = crate::stencil::find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        let series = master.identity.0;
        for other in all.iter().filter(|other| other.identity.0 == series) {
            assert!(other.identity.1 != ordinal, "{id}: {} declares ordinal {ordinal} of series {series}", other.id);
            assert!(other.id == id || other.written_identity().1 != ordinal, "{id}: {} writes ordinal {ordinal} of series {series}", other.id);
        }
        assert!(RENEWED.iter().all(|(held, at)| *held != id || *at != ordinal), "{id}: the same ordinal as gave it");
    }
}

/// Each master of `list`, which is in the order of the ids, writes its ordinal, and no other master of its series declares or writes that ordinal.
fn writes_free_ordinals(list: &[(&str, u16)]) {
    assert!(list.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    let all: Vec<_> = crate::stencil::all_masters().collect();
    for &(id, ordinal) in list {
        assert_eq!(ordinal_of(id), Some(ordinal), "{id}");
        let master = crate::stencil::find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        let series = master.identity.0;
        for other in all.iter().filter(|other| other.identity.0 == series) {
            assert!(other.identity.1 != ordinal, "{id}: {} declares ordinal {ordinal} of series {series}", other.id);
            assert!(other.id == id || other.written_identity().1 != ordinal, "{id}: {} writes ordinal {ordinal} of series {series}", other.id);
        }
    }
}

#[test]
fn a_restyled_or_keyed_master_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&RESTYLED);
    writes_free_ordinals(&KEYED);
}

/// Item 1 changed every two-dimensional master of Basic Shapes but Center Drag Circle, which held no `ObjType` before either: each writes a new identity.
#[test]
fn a_basic_shape_that_holds_no_objtype_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&NO_OBJTYPE);
    let listed: std::collections::BTreeSet<&str> = NO_OBJTYPE.iter().map(|(id, _)| *id).collect();
    let basic: std::collections::BTreeSet<&str> =
        crate::stencil::basic::MASTERS.iter().map(|m| m.id).filter(|id| *id != "center_drag_circle").collect();
    assert_eq!(listed, basic);
}
