use std::collections::HashMap;
use std::path::Path;

use super::*;

#[test]
fn every_window_command_has_a_parameter_doc_the_engine_can_read() {
    for c in UI_COMMANDS {
        param_keys(c.params).unwrap_or_else(|e| panic!("{}: {e}", c.id));
    }
    let mut ids: Vec<_> = UI_COMMANDS.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), UI_COMMANDS.len(), "an id is listed twice");
}

/// A label being typed is sent before a shape operation changes the drawing, as it is before every command that changes it.
#[test]
fn a_shape_operation_ends_the_text_edit_that_is_open() {
    for op in crate::operations::OPERATIONS {
        assert!(ends_text_edit(crate::operations::command_of(op)), "{}", crate::operations::command_of(op));
    }
    assert!(!ends_text_edit("view.zoomIn"), "zoom leaves the box open");
}

#[test]
fn no_window_command_shares_an_id_with_an_engine_command() {
    for c in UI_COMMANDS {
        assert!(find_command(c.id).is_none(), "{} is in both registries", c.id);
    }
}

/// A command of the window with no parameters says `none` alone, never `none: ...` that reads as a key named `none`.
#[test]
fn every_window_command_that_takes_no_parameters_says_none() {
    for c in UI_COMMANDS {
        let keys = param_keys(c.params).unwrap_or_else(|e| panic!("{}: {e}", c.id));
        if c.params.starts_with("none") || keys.is_empty() {
            assert_eq!(c.params, "none", "{}", c.id);
        }
    }
}

/// `window.languagePreferences` takes no parameters, so a key is refused as it is for every other command with none.
#[test]
fn the_language_preferences_command_refuses_a_key_named_none() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    for id in ["window.languagePreferences", "window.spelling"] {
        let refused = app.execute(id, &json!({"none": 1})).unwrap_err().to_string();
        assert!(refused.contains("unknown parameter `none`") && refused.contains("takes no parameters"), "{id}: {refused}");
    }
}

/// The verdict of a window command is the first area's that answers, so an id that two areas answered for would hide the second one's verdict.
#[test]
fn no_window_command_has_a_verdict_in_two_areas() {
    let app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let mut answered = 0;
    for c in UI_COMMANDS {
        let areas = ENABLED_AREAS.iter().filter_map(|area| area(&app, c.id)).count();
        assert!(areas <= 1, "{}: {areas} areas answer", c.id);
        answered += areas;
    }
    // A table that answered for nothing would pass the check above: most window commands have an area.
    assert!(answered >= 150, "only {answered} window commands have an area");
}

/// Each area's apply function is one `match`, so the compiler does not report an id named twice or a command with no arm: every window command is an
/// arm of exactly one of them. The sources are read, because asking a function would run the command.
#[test]
fn every_window_command_is_run_by_one_area() {
    let mut arms: HashMap<String, usize> = HashMap::new();
    let mut functions = 0;
    for entry in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let mut inside = false;
        for line in std::fs::read_to_string(path).unwrap().lines() {
            if line.ends_with("-> Result<Option<Value>> {") {
                inside = true;
                functions += 1;
            } else if line == "    }" {
                inside = false;
            } else if inside && let Some(arm) = line.strip_prefix("            ").filter(|arm| arm.starts_with('"') || arm.starts_with("| \"")) {
                // `rustfmt` puts the patterns of the function's `match` at this depth, one or several on a line, with `=>` after the last.
                let patterns = arm.split("=>").next().unwrap_or_default().split('|');
                for id in patterns.filter_map(|pattern| pattern.trim().strip_prefix('"')?.strip_suffix('"')) {
                    *arms.entry(id.to_owned()).or_default() += 1;
                }
            }
        }
    }
    assert_eq!(functions, APPLY_AREAS.len(), "every apply function of `commands/` is in the table");
    for c in UI_COMMANDS {
        assert_eq!(arms.get(c.id), Some(&1), "{}: arms in the areas", c.id);
    }
    assert_eq!(arms.len(), UI_COMMANDS.len(), "an arm names an id that is no window command");
}
