use std::collections::BTreeMap;

use super::*;

fn facts(folders: &[(&str, &str, &str)]) -> Facts {
    let folders: BTreeMap<String, Folder> = folders
        .iter()
        .map(|(id, name, parent)| {
            ((*id).to_owned(), Folder { name: (*name).to_owned(), parent: Some((*parent).to_owned()).filter(|p| !p.is_empty()) })
        })
        .collect();
    Facts { folders, templates: 2 }
}

fn stencil(id: &str, title: &str, folder: &str, shown: u32) -> Listed {
    Listed { id: id.into(), title: title.into(), folder: folder.into(), shown, ..Listed::default() }
}

fn small() -> (Vec<Listed>, Facts) {
    let facts = facts(&[
        ("maps", "Maps", ""),
        ("plan", "Building Plan", "maps"),
        ("general", "General", ""),
        ("business", "Business", ""),
        ("process", "Business Process", "business"),
        ("flow", "Flowchart", ""),
    ]);
    let listed = vec![
        stencil("gane-sarson", "Gane-Sarson", "general", 4),
        Listed { also: vec!["process".into()], ..stencil("arrows", "arrow shapes", "flow", 1_200) },
        stencil("bpmn", "BPMN Shapes", "flow", 3),
        stencil("basic", "Basic Flowchart", "flow", 2),
        stencil("crops", "Flowers", "maps", 13),
        stencil("walls", "Walls", "plan", 7),
        stencil("embellishments", "Embellishments", "general", 41),
        Listed { hidden: 6, ..stencil("data-legend", "Legend parts", "general", 0) },
        Listed { hidden: 1_000, ..stencil("audit", "Audit", "process", 5) },
    ];
    (listed, facts)
}

#[test]
fn the_counts_are_the_stencils_that_show_a_master_and_all_the_shown_and_hidden_masters() {
    let (listed, facts) = small();
    let counts = counts(&listed, facts.templates);
    assert_eq!(counts, Counts { stencils: 8, masters: 1_275, hidden: 1_006, templates: 2 }, "a stencil that shows no master is not counted");
    assert_eq!(
        count_line(&counts),
        "8 built-in stencils with 1,275 masters, and the 2 templates of File, New. Another 1,006 masters do not show in a stencil, such as parts and forms that come with another master and masters kept \
         so older drawings open."
    );
}

#[test]
fn a_comma_stands_before_each_group_of_three_digits() {
    for (number, written) in [(0_u64, "0"), (999, "999"), (1_000, "1,000"), (6_883, "6,883"), (123_456, "123,456"), (1_234_567, "1,234,567")] {
        assert_eq!(grouped(number), written);
    }
}

#[test]
fn the_list_is_the_folders_as_headings_with_the_stencils_in_alphabetical_order() {
    let (listed, facts) = small();
    let wanted = "## Business\n\n### Business Process\n\n- Audit\n\n\
                  ## Flowchart\n\n- arrow shapes (also under Business > Business Process)\n- Basic Flowchart\n- BPMN Shapes\n\n\
                  ## General\n\n- Embellishments (DiaCraft's own, 41 original ornaments)\n- Gane-Sarson (basic)\n\n\
                  ## Maps\n\n- Flowers\n\n### Building Plan\n\n- Walls";
    assert_eq!(list(&listed, &facts).unwrap(), wanted);
    let block = block(&listed, &facts).unwrap();
    assert!(block.starts_with("\nDiaCraft has 8 built-in stencils with 1,275 masters"), "{block}");
    assert!(block.ends_with("The stencils are listed here as More Shapes groups them.\n\n## Business\n\n### Business Process\n\n- Audit\n\n## Flowchart\n\n- arrow shapes (also under Business > Business Process)\n- Basic Flowchart\n- BPMN Shapes\n\n## General\n\n- Embellishments (DiaCraft's own, 41 original ornaments)\n- Gane-Sarson (basic)\n\n## Maps\n\n- Flowers\n\n### Building Plan\n\n- Walls\n"), "{block}");
}

#[test]
fn a_folder_the_facts_do_not_name_and_a_folder_that_loops_are_refused_naming_the_stencil() {
    let (mut listed, mut facts) = small();
    listed.push(stencil("lost", "Lost", "nowhere", 1));
    let why = list(&listed, &facts).unwrap_err();
    assert!(why.contains("stencil `lost`") && why.contains("no folder `nowhere`"), "{why}");
    listed.pop();
    listed.push(Listed { also: vec!["elsewhere".into()], ..stencil("lost", "Lost", "flow", 1) });
    assert!(list(&listed, &facts).unwrap_err().contains("no folder `elsewhere`"));
    listed.pop();
    facts.folders.insert("loop".into(), Folder { name: "Loop".into(), parent: Some("loop".into()) });
    listed.push(stencil("lost", "Lost", "loop", 1));
    assert!(list(&listed, &facts).unwrap_err().contains("more than 4 folders deep"));
}
