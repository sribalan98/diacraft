use std::collections::BTreeSet;

use super::*;
use crate::line_styles::END_DESIGNS;
use crate::stencil::{MasterSpec, fixtures::registered, line_ends};

fn every_master() -> impl Iterator<Item = &'static MasterSpec> {
    registered().iter().flat_map(|stencil| stencil.masters()).chain(line_ends::MASTERS.iter())
}

/// The id and the name of every built-in master: those of the catalogue, and the decorative line ends, whose descriptors are no `MasterSpec`.
fn every_id_and_name() -> impl Iterator<Item = (&'static str, &'static str)> {
    every_master().map(|m| (m.id, m.name)).chain(END_DESIGNS.iter().map(|d| (d.id, d.name)))
}

fn lookup(mut table: impl Iterator<Item = (&'static str, &'static str)>, id: &str) -> Option<&'static str> {
    table.find(|(key, _)| *key == id).map(|(_, name)| name)
}

#[test]
fn every_stencil_and_master_takes_its_name_from_the_tables() {
    let stencils =
        registered().iter().filter(|s| lookup(stencil_names(), s.id) != Some(s.name)).map(|s| format!("NAME\tstencil\t{}\t{}", s.id, s.name));
    let masters =
        every_id_and_name().filter(|(id, name)| lookup(master_names(), id) != Some(*name)).map(|(id, name)| format!("NAME\tmaster\t{id}\t{name}"));
    let missing: Vec<String> = stencils.chain(masters).collect();
    assert!(missing.is_empty(), "names that are not the tables':\n{}", missing.join("\n"));
}

#[test]
fn the_tables_name_every_id_once_and_nothing_else() {
    let stencils: BTreeSet<&str> = registered().iter().map(|s| s.id).collect();
    let masters: BTreeSet<&str> = every_id_and_name().map(|(id, _)| id).collect();
    assert_eq!(masters.len(), every_id_and_name().count(), "two masters share an id");
    for (table, ids) in [(stencil_names().collect::<Vec<_>>(), stencils), (master_names().collect::<Vec<_>>(), masters)] {
        let keys: BTreeSet<&str> = table.iter().map(|(key, _)| *key).collect();
        assert_eq!(keys.len(), table.len(), "an id is named twice");
        assert_eq!(keys, ids);
        assert!(table.iter().all(|(_, name)| !name.trim().is_empty() && *name == name.trim()), "a name is blank or has blanks round it");
    }
}

#[test]
fn the_folder_table_names_every_folder_once_and_nothing_else() {
    let ids: BTreeSet<&str> = crate::stencil::tree::FOLDERS.iter().map(|f| f.id).collect();
    let keys: BTreeSet<&str> = FOLDER_NAMES.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys.len(), FOLDER_NAMES.len(), "an id is named twice");
    assert_eq!(keys, ids);
    assert!(FOLDER_NAMES.iter().all(|(_, name)| !name.trim().is_empty() && *name == name.trim()), "a name is blank or has blanks round it");
}

#[test]
fn a_name_is_found_by_its_whole_id_only() {
    assert_eq!(in_table(&[("ab", "Both"), ("a", "One")], "a"), "One");
    assert_eq!(in_table(&[("ab", "Both")], "a"), "");
    assert_eq!(in_table(&[("a", "One")], "ab"), "");
}
