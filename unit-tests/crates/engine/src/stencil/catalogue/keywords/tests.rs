use super::*;

/// Every master of the five stencils this table was written for has words of its own, here or in a family's table (a family adds masters to them and says their words), and the table
/// holds no entry for a master that does not exist.
#[test]
fn the_masters_of_the_five_first_stencils_have_search_words_and_no_entry_is_dead() {
    for id in ["basic", "flowchart", "decorative", "arrows", "gane-sarson"] {
        let stencil = crate::stencil::builtin_stencil(id).expect("a built-in stencil");
        for master in stencil.masters() {
            assert!(!crate::stencil::catalogue::current().keywords(master.id).is_empty(), "{} has no search words", master.id);
        }
    }
    let mut ids = std::collections::BTreeSet::new();
    for (id, words) in FIRST_SEVEN {
        assert!(ids.insert(*id), "`{id}` has two entries in the table: only the first is read");
        assert!(!words.is_empty(), "`{id}` has an entry with no words");
        assert!(crate::stencil::all_masters().any(|m| m.id == *id), "the table has words for `{id}`, which is no built-in master");
    }
    assert!(ids.len() >= 50, "the table has lost most of its entries: {}", ids.len());
}

#[test]
fn a_master_the_table_does_not_know_has_none() {
    assert_eq!(of("no-such-master"), "");
}

#[test]
fn keywords_of_asks_the_family_table_for_an_id_with_its_prefix() {
    let families: [(&str, Table); 2] = [("uml-class", |_| "from the uml table"), ("c4", |id| if id == "c4.person" { "human user" } else { "" })];
    assert_eq!(of_in(&families, "uml-class.class"), "from the uml table");
    assert_eq!(of_in(&families, "c4.person"), "human user");
    assert_eq!(of_in(&families, "c4.other"), "", "the family's table answers, whatever it says");
    // The prefix is the whole part before the first dot: another stencil's name that begins with it is not the family.
    assert_eq!(of_in(&families, "uml-class2.class"), "");
    assert_eq!(of_in(&families, "uml.class"), "");
    // An id with no family is looked up in the table of the first seven stencils.
    assert_eq!(of_in(&families, "rectangle"), "box rectangular block");
    assert_eq!(of_in(&families, "gane-sarson.process"), "transform function bubble");
    assert_eq!(of_in(&[], "uml-class.class"), "");
    assert_eq!(of_in(&families, ""), "");
}

#[test]
fn every_family_of_the_second_batch_is_a_stencil_of_the_catalogue() {
    // The stencils of the families say their words in their own tables (`family::Family::keywords`).
    let added = |id: &str| crate::stencil::family::FAMILIES.iter().any(|f| f.stencils.iter().any(|s| s.id == id));
    let registered: Vec<&str> = crate::stencil::fixtures::registered().iter().map(|s| s.id).filter(|id| !added(id)).collect();
    for (id, _) in FAMILIES {
        assert!(registered.contains(&id), "{id} is no registered stencil");
    }
    assert_eq!(FAMILIES.len(), registered.len() - 7, "every stencil after the first seven has a table");
}
