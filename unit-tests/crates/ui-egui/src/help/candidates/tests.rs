use super::*;

fn ids() -> Vec<&'static str> {
    all().iter().map(|c| c.id).collect()
}

#[test]
fn the_file_commands_come_first_and_each_id_is_listed_once() {
    assert_eq!(&ids()[..FILE_COMMANDS.len()], &FILE_COMMANDS);
    let mut seen = HashSet::new();
    for id in ids() {
        assert!(seen.insert(id), "{id} is listed twice");
    }
    assert!(ids().len() < diacraft_help::MAX_SCORED, "every candidate can be scored: {}", ids().len());
}

#[test]
fn what_needs_a_value_is_not_listed_and_nothing_is_a_query() {
    let ids = ids();
    for id in NOT_LISTED {
        assert!(!ids.contains(&id), "{id}");
    }
    for id in ["page.rename", "document.inspect", "file.status", "template.list", "edit.copy", "edit.paste", "shape.group", "connector.reverse_ends"]
    {
        assert!(!ids.contains(&id), "{id}");
    }
    for candidate in all() {
        match candidate.what {
            What::Control { ctl, .. } => assert!(built(ctl), "{} does nothing", candidate.id),
            What::Command(id) => {
                assert!(known(id), "{id}");
                assert!(command_specs().iter().all(|c| c.id != id || c.journal), "{id} is a query");
            }
        }
    }
}

#[test]
fn the_vectors_rows_are_candidates() {
    let ids = ids();
    for id in [
        "Bold",
        "ObjectsGroup",
        "AlignShapesLeft",
        "AlignShapesCenter",
        "AlignShapesRight",
        "ObjectBringToFront",
        "ShapesRotateRight",
        "ShowShapeSheet",
        "file.print",
    ] {
        assert!(ids.contains(&id), "{id}");
    }
    assert_eq!(find("gone.command").map(|(_, c)| c.id), None);
}

/// Prints the commands no control reaches, for whoever adds a command: `cargo nextest run -p diacraft-ui-egui --run-ignored all -E 'test(print_the_commands)' --no-capture`.
#[test]
#[ignore = "prints a list to read"]
fn print_the_commands() {
    for candidate in all() {
        if let What::Command(id) = candidate.what {
            println!("{id}\t{}\t{}", candidate.label, candidate.place.join(" > "));
        }
    }
}
