#[test]
fn every_entry_of_a_familys_catalogue_is_one_masters_and_no_master_has_two() {
    use super::super::*;
    let known: std::collections::BTreeSet<(u16, u16)> =
        super::super::fixtures::registered().iter().flat_map(|s| s.masters()).chain(line_ends::MASTERS.iter()).map(|m| m.identity).collect();
    let mut taken = std::collections::BTreeSet::new();
    for (identity, _) in family::FAMILIES.iter().flat_map(|f| f.catalog.iter()) {
        assert!(known.contains(identity), "{identity:?} is no master's");
        assert!(taken.insert(*identity), "{identity:?} is in two entries");
    }
}
