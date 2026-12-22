use super::*;
use crate::stencil::{Units, named_stencil};

#[test]
fn a_new_stencils_document_has_no_master_and_the_page_sheet_of_its_units() {
    for units in [Units::Metric, Units::Us] {
        let doc = blank("test", units).unwrap();
        assert_eq!(doc.masters.len(), 0);
        assert_eq!(doc.pages.len(), 1, "one page row");
        assert_eq!(Units::of_drawing(Some(&doc)), units);
        assert!(doc.pages.iter().all(|page| page.shapes.is_empty()), "no shape");
    }
}

#[test]
fn a_copy_of_a_built_in_stencil_holds_the_masters_a_person_sees_in_the_units_asked_for() {
    let basic = named_stencil("basic").unwrap();
    let shown = basic.listed().filter(|m| !m.is_hidden()).count();
    let copy = copy_of_built_in("test", basic, Units::Metric).unwrap();
    assert_eq!(copy.masters + copy.left_out, shown);
    assert!(copy.doc.masters.len() >= copy.masters, "a master that brings others adds them");
    assert_eq!(Units::of_drawing(Some(&copy.doc)), Units::Metric);
    let names: Vec<&str> = copy.doc.masters.iter().filter_map(|m| m.name.as_deref()).collect();
    assert!(names.contains(&"Rectangle"), "{names:?}");
}

#[test]
fn a_copy_of_an_open_stencil_leaves_out_what_is_hidden() {
    let mut doc = blank("test", Units::Us).unwrap();
    let basic = named_stencil("basic").unwrap();
    for master in basic.listed().filter(|m| !m.is_hidden()).take(3) {
        ensure_master_in(&mut doc, master, Units::Us).unwrap();
    }
    let hidden_at = 1;
    let slot = doc.masters.get_mut(hidden_at).unwrap();
    let hidden = std::sync::Arc::make_mut(slot);
    let mut raw: Vec<(String, String)> = hidden.raw.iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    raw.push(("Hidden".to_owned(), "1".to_owned()));
    hidden.raw = diacraft_doc::RawAttrs::from_pairs(raw);
    let stencil = OpenedStencil::new("file-1".to_owned(), "Three".to_owned(), None, 0, crate::stencil::ModelCost::default(), doc);
    let copy = copy_of_opened("test", &stencil, Units::Us).unwrap();
    assert_eq!((copy.masters, copy.left_out), (2, 1));
    assert_eq!(copy.doc.masters.len(), 2);
}

/// An open stencil of `count` masters a person sees, each with a name and an identity of its own and no shape.
fn stencil_of(count: usize) -> OpenedStencil {
    let mut doc = blank("test", Units::Us).unwrap();
    for k in 0..count {
        let name: std::sync::Arc<str> = std::sync::Arc::from(format!("Master {k}").as_str());
        let unique: std::sync::Arc<str> = std::sync::Arc::from(format!("{{{k:08X}-0000-4000-8000-000000000000}}").as_str());
        let id = u32::try_from(k).unwrap() + 1;
        doc.add_master(diacraft_doc::Master {
            id,
            name: Some(std::sync::Arc::clone(&name)),
            name_u: Some(name),
            unique_id: Some(unique),
            ..Default::default()
        })
        .unwrap();
    }
    OpenedStencil::new("file-1".to_owned(), "Many".to_owned(), None, 0, crate::stencil::ModelCost::default(), doc)
}

/// A copy of an open stencil holds every master a person sees, not only those a listing shows ("its masters"). Catches a copy cut at the listing's 2,048 that says nothing of
/// the rest.
#[test]
fn a_copy_of_an_open_stencil_holds_every_master_a_person_sees_past_what_a_listing_shows() {
    let count = MAX_LISTED_MASTERS + 52;
    let copy = copy_of_opened("test", &stencil_of(count), Units::Us).unwrap();
    assert_eq!((copy.masters, copy.left_out, copy.doc.masters.len()), (count, 0, count));
}

/// A stencil that holds more masters a person sees than a stencil may hold here is refused in words, and no copy is made. Catches a copy that keeps the first of them and drops the rest.
#[test]
fn a_copy_of_an_open_stencil_past_what_a_stencil_may_hold_is_refused() {
    let most = crate::stencil::master_add::MAX_STENCIL_MASTERS;
    let refused = copy_of_opened("test", &stencil_of(most + 1), Units::Us).err().expect("refused");
    assert!(refused.to_string().contains("4096") || refused.to_string().contains("4,096"), "{refused}");
}

/// A copy counts only the masters it brings: a master whose ids are shared and whose content equals one already copied is matched with it
/// and adds nothing, and a hidden master is left out and counted.
#[test]
fn a_copy_counts_only_the_masters_it_brings_and_the_hidden_ones_it_leaves_out() {
    let mut doc = blank("test", Units::Us).unwrap();
    let mut source = diacraft_doc::Master {
        id: 1,
        name: Some(std::sync::Arc::from("Box")),
        name_u: Some(std::sync::Arc::from("Box")),
        unique_id: Some(std::sync::Arc::from("{11111111-0000-4000-8000-000000000001}")),
        ..diacraft_doc::Master::default()
    };
    source.raw.push("BaseID", "{22222222-0000-4000-8000-000000000001}");
    doc.add_master(source.clone()).unwrap();
    doc.add_master(diacraft_doc::Master { id: 2, ..source }).unwrap();
    let raw = diacraft_doc::RawAttrs::from_pairs([("Hidden".to_owned(), "1".to_owned())]);
    doc.add_master(diacraft_doc::Master { id: 3, name: Some(std::sync::Arc::from("Hidden")), raw, ..diacraft_doc::Master::default() }).unwrap();
    let stencil = OpenedStencil::new("file-1".to_owned(), "Three".to_owned(), None, 0, crate::stencil::ModelCost::default(), doc);
    let copy = copy_of_opened("test", &stencil, Units::Us).unwrap();
    assert_eq!((copy.masters, copy.doc.masters.len(), copy.left_out), (1, 1, 1), "two of one master bring one, and the hidden one is left out");
}

/// A copy of a built-in stencil counts the hidden masters it leaves out in `left_out`, as a copy of an open stencil does.
#[test]
fn a_copy_of_a_built_in_stencil_counts_the_hidden_masters_it_leaves_out() {
    let spec = named_stencil("crows-foot").unwrap();
    let hidden = spec.listed().filter(|m| m.is_hidden()).count();
    let code = spec.listed().filter(|m| !m.is_hidden() && is_code(m)).count();
    assert!(hidden > 0, "the stencil has a hidden master to leave out");
    let copy = copy_of_built_in("test", spec, Units::Us).unwrap();
    assert_eq!((copy.masters, copy.left_out), (spec.listed().len() - hidden - code, hidden + code));
}
