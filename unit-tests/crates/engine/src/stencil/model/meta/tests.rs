//! The catalogue's data held against: the keys, the identities, the units of a page and what a master of each size holds.

use std::collections::HashSet;

use super::catalog_of;
use crate::stencil::flowchart::FLOW_ACTIONS;
use crate::stencil::{self, MasterSpec, find_master};

pub(super) fn decision() -> &'static MasterSpec {
    find_master("decision").unwrap()
}

#[test]
fn process_and_decision_alone_have_two_sizes_and_the_extras_hold_no_data() {
    // The sizes of Process and Decision are observed in both unit files; every other master's US size is not known.
    // The General batch's variants are its own (the next test), and so are the Business visual stencils' (its SV2 test)
    // and the Network batch's (its family's tests).
    let general: std::collections::BTreeSet<&str> = stencil::family_general::fixtures::own_ids()
        .chain(stencil::family_business_visual::fixtures::own_ids())
        .chain(stencil::family_network::fixtures::own_ids())
        // The legend's parts have their two sizes (held by its family's tests).
        .chain(stencil::family_galleries::fixtures::own_ids())
        .collect();
    // The five Process Improvement masters take the US size of their order table (held by its own tests), and the Building Plan masters with a
    // US size of a sample or the scale table hold it (held by its own tests), and so do the site and map masters the scale table measures
    // and the building services masters a US template page measured, and the org chart masters whose order table gives one (held
    // by the family's SV2).
    let held: Vec<&str> = stencil::all_masters()
        .filter(|m| {
            m.has_unit_sizes()
                && !general.contains(m.id)
                && !m.id.starts_with("process-improvement.")
                && !stencil::family_maps_building::fixtures::owns(m.id)
                && !stencil::family_maps_site::fixtures::owns(m.id)
                && !stencil::family_maps_services::fixtures::owns(m.id)
                && !m.id.starts_with("orgchart")
        })
        // The engineering masters whose US size the part and assembly pages or the sample census record (held by its own tests).
        .filter(|m| !stencil::family_engineering_process::fixtures::has_us_size(m.id))
        // The electrical masters take the US size their census copies give (held by its own tests).
        .filter(|m| !m.id.starts_with("ee-"))
        // The Drawing Aids masters with a census US size and the engineering Room measure of the US templates (held by its own tests).
        .filter(|m| !stencil::family_drawing_aids::fixtures::owns(m.id))
        // The Raised Bed has a starting size of each unit system (held by its family's tests).
        .filter(|m| !m.id.starts_with("garden-planning."))
        // UML Class's Class takes the US size read on a US page (held by the drop size table).
        .filter(|m| m.id != "uml-class.class")
        .map(|m| m.id)
        .collect();
    assert_eq!(held, ["process", "decision"]);
    let extra = find_master("multiple_documents").unwrap();
    assert_eq!(extra.data_keys(), Vec::new(), "no extra is given invented data");
    assert!(extra.unknown().is_empty());
}

#[test]
fn the_decision_has_its_variants_and_a_master_without_a_second_reading_is_given_none() {
    assert!(decision().has_unit_sizes());
    // The General batch's variants are exactly its masters whose specs record a US size; a metric reading alone makes none: the Pentagon.
    let variants: std::collections::BTreeSet<&str> =
        stencil::family_general::fixtures::own_ids().filter(|id| find_master(id).unwrap().has_unit_sizes()).collect();
    assert_eq!(variants, stencil::family_general::fixtures::us_evidence(), "no master is given invented data");
    assert!(!find_master("pentagon").unwrap().has_unit_sizes());
    // (Process carries its specification's Shape Data; the extras that hold none are checked above.)
}

#[test]
fn the_keys_hold_ids_and_row_names_and_no_displayed_word() {
    let m = decision();
    // The name is the one table's, keyed by the master's id: the catalogue holds no second one.
    assert_eq!(stencil::MASTER_NAMES.iter().filter(|(id, _)| *id == m.id).map(|(_, name)| *name).collect::<Vec<_>>(), [m.name]);
    let rows = m.data_keys();
    assert_eq!(rows.len(), 7);
    assert_eq!(
        rows[1],
        ("ProcessNumber", "master.decision.data.ProcessNumber.label".to_owned(), "master.decision.data.ProcessNumber.prompt".to_owned())
    );
    assert_eq!(m.action_keys(), FLOW_ACTIONS.iter().map(|a| (a.row, format!("master.decision.action.{}.menu", a.row))).collect::<Vec<_>>());
    let mut all: Vec<String> = rows.into_iter().flat_map(|(_, a, b)| [a, b]).collect();
    all.extend(m.action_keys().into_iter().map(|(_, k)| k));
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len(), "every key names one thing");
    assert!(all.iter().all(|k| k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')), "{all:?}");
}

#[test]
fn what_nobody_knows_is_said_and_not_made_up() {
    let unknown = decision().unknown();
    for word in ["default values", "prompts", "resize rows", "Resize with Text", "US file"] {
        assert!(unknown.iter().any(|u| u.contains(word)), "{word} in {unknown:?}");
    }
    let catalog = catalog_of(decision()).unwrap();
    assert!(catalog.data.iter().all(|f| f.value.is_empty() && f.prompt.is_empty()));
    assert!(catalog.actions.iter().filter(|a| a.action.is_none()).count() == 2);
    assert_eq!(catalog.layers, ["Flowchart"]);
}

/// Before 1.0.0 no version of DiaCraft owes another compatibility: a drawing's master under an identity that only an older version wrote is no master
/// of DiaCraft's.
#[test]
fn a_master_under_an_identity_only_an_older_build_wrote_is_foreign() {
    for (old, what) in [
        ("{D1AC0002-0000-4000-8000-000000000002}", "the Decision before its US and metric sizes"),
        ("{D1AC0009-0000-4000-8000-000000000001}", "the UML Class before it was a list"),
        ("{D1AC0004-0000-4000-8000-000000000008}", "the generic Ribbon"),
        ("{D1AC0001-0000-4000-8000-000000000008}", "the Pentagon of 0.2.5"),
        ("{D1AC000F-0000-4000-8000-000000000001}", "the BPMN Task of 0.2.5"),
    ] {
        assert_eq!(stencil::stencil_of_guid(old), None, "{what}");
        let mut master = diacraft_doc::Master::default();
        master.raw.push("BaseID", old);
        assert!(stencil::builtin_of_master(&master).is_none(), "{what}");
    }
}
