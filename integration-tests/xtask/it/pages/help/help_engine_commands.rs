//! The scans of the source for the engine's commands: every folder of `cmd/`, no test code, and no silent loss.

use std::path::Path;

use xtask::pages::help::check::Known;
use xtask::pages::help::keys::{Keys, Sources};

use crate::TempDir;

/// The window's files that both scans read besides the engine's commands.
const WINDOW_SOURCES: [&str; 7] = [
    "crates/ui-egui/src/ribbon/spec.rs",
    "crates/ui-egui/src/ribbon/spec/ctl.rs",
    "crates/ui-egui/src/commands.rs",
    "crates/ui-egui/src/commands/shortcuts.rs",
    "crates/ui-egui/src/help/context.rs",
    "crates/ui-egui/src/panes/pane.rs",
    "crates/ui-egui/src/state/backstage_page.rs",
];

const ENGINE: &str = "crates/engine/src/cmd";

/// A tree with the window's real sources and an empty folder of engine commands.
fn window_only() -> TempDir {
    let dir = TempDir::new("help-engine");
    for rel in WINDOW_SOURCES {
        dir.write(rel, &std::fs::read_to_string(xtask::root().join(rel)).unwrap());
    }
    std::fs::create_dir_all(dir.path().join(ENGINE)).unwrap();
    dir
}

/// [`window_only`] with the real engine command tables, so that the floors of both scans pass.
fn whole_tree() -> TempDir {
    let dir = window_only();
    copy_folder(&xtask::root().join(ENGINE), &dir.path().join(ENGINE));
    dir
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// One command table with one row.
fn table(id: &str, label: &str) -> String {
    format!("pub fn specs() -> Vec<CommandSpec> {{\n    vec![cmd!(\"{id}\", \"{label}\", [\"View\"], None, \"none\", always, run)]\n}}\n")
}

fn commands(dir: &TempDir) -> std::collections::BTreeSet<String> {
    Known::scan(dir.path()).unwrap().commands.unwrap()
}

#[test]
fn a_query_command_whose_query_is_on_its_own_line_is_read() {
    let keys = Keys::from_sources(&Sources {
        engine: vec![
            "vec![cmd!(\n    query\n    \"sample.query\",\n    \"Sample Query\",\n    [\"View\"],\n    Some(\"Ctrl+Q\"),\n    \"none\",\n    always,\n    run,\n)]\n"
                .to_owned(),
        ],
        ..Sources::default()
    });
    let shown = keys.command("sample.query");
    assert_eq!((shown.label.as_deref(), shown.pc.as_deref()), (Some("Sample Query"), Some("Ctrl+Q")));
}

#[test]
fn a_command_table_in_a_nested_folder_is_read_by_both_scans() {
    let dir = whole_tree();
    dir.write(&format!("{ENGINE}/a/b.rs"), &table("zz.nested", "Nested"));
    assert!(commands(&dir).contains("zz.nested"));
    assert_eq!(Keys::scan(dir.path()).unwrap().command("zz.nested").label.as_deref(), Some("Nested"));
}

#[test]
fn a_command_row_in_test_code_is_not_read() {
    let dir = whole_tree();
    let test_files =
        ["tests.rs", "a/tests/x.rs", "a/b/tests.rs", "a/unit-tests/x.rs", "a/integration-tests/x.rs", "a/kani-tests/x.rs", "a/kani_proofs.rs"];
    for (n, file) in test_files.iter().enumerate() {
        dir.write(&format!("{ENGINE}/{file}"), &table(&format!("zz.test{n}"), "Test"));
    }
    let found = commands(&dir);
    let keys = Keys::scan(dir.path()).unwrap();
    for (n, file) in test_files.iter().enumerate() {
        let id = format!("zz.test{n}");
        assert!(!found.contains(&id), "{file}");
        assert_eq!(keys.command(&id).label, None, "{file}");
    }
}

#[test]
fn an_empty_folder_of_engine_commands_fails_both_scans_although_the_window_has_commands() {
    let dir = window_only();
    let said = [Known::scan(dir.path()).err(), Keys::scan(dir.path()).err()];
    for said in said {
        let said = said.expect("a scan that reads no engine command must fail");
        assert!(said.contains("found only 0 engine commands") && said.contains("at least 395"), "{said}");
    }
}

#[test]
fn a_folder_past_the_depth_limit_is_refused_and_not_skipped() {
    let dir = whole_tree();
    dir.write(&format!("{ENGINE}/a/b/c/d/e/f/g/h/i/deep.rs"), &table("zz.deep", "Deep"));
    let said = Known::scan(dir.path()).unwrap_err();
    assert!(said.contains("folders deep"), "{said}");
}

#[test]
fn too_many_files_and_a_file_too_large_are_refused() {
    let dir = whole_tree();
    for n in 0..2_001 {
        dir.write(&format!("{ENGINE}/many/f{n}.rs"), "");
    }
    let said = Known::scan(dir.path()).unwrap_err();
    assert!(said.contains("more than 2000 files"), "{said}");
    let dir = whole_tree();
    dir.write(&format!("{ENGINE}/large.rs"), &" ".repeat(4 * 1024 * 1024 + 1));
    let said = Known::scan(dir.path()).unwrap_err();
    assert!(said.contains("more than 4194304 bytes"), "{said}");
}

#[cfg(unix)]
#[test]
fn a_link_among_the_engine_commands_is_refused_and_not_followed() {
    let dir = whole_tree();
    dir.write("elsewhere.rs", &table("zz.linked", "Linked"));
    std::os::unix::fs::symlink(dir.path().join("elsewhere.rs"), dir.path().join(ENGINE).join("linked.rs")).unwrap();
    let said = Known::scan(dir.path()).unwrap_err();
    assert!(said.contains("linked.rs") && said.contains("is a link"), "{said}");
}
