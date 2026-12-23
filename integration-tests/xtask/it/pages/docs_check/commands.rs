//! `cargo xtask commands`: the command tables of `docs/commands/`, and every way a page or the source can be wrong.

use std::path::Path;

use xtask::pages::commands::{Floors, check, run, write};

use crate::TempDir;

const ENGINE: &str = "crates/engine/src/cmd";
const WINDOW_FILE: &str = "crates/ui-egui/src/commands.rs";
const GROUPS: &str = "docs/commands/groups.tsv";
const ONE: &str = "docs/commands/one.md";
const TWO: &str = "docs/commands/two.md";
const INDEX: &str = "docs/commands/README.md";
const WINDOW: &str = "docs/commands/window.md";

/// A `Results` table that names both commands of the first page.
const RESULTS: &str = "\n## Results\n\n| Id | Result |\n| --- | --- |\n| `alpha.one` | the shape |\n| alpha.two | nothing |\n";

/// The floors of the made-up tree: it holds a few commands, so a scan of at least one of each passes.
const SMALL: Floors = Floors { engine: 1, window: 1 };

const ALPHA: &str = r#"
use super::{CommandSpec, always};

/// A label the window shares.
pub const LABEL: &str = "Alpha \u{2264} Two";

macro_rules! ids_doc {
    () => {
        "ids: array of whole numbers, the shapes; "
    };
}

macro_rules! theme_doc {
    ($effect:literal) => {
        concat!("; theme: object, from ", $effect)
    };
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("alpha.two", LABEL, ["Home", "Tools"], Some("Cmd+K"), concat!(ids_doc!(), "name: text, a long \
             line, with \"quotes\"", theme_doc!("glow")), always, run),
        // A comment before a row, with a cmd!("alpha.comment", "No", [], None, "none", always, run) in it.
        cmd!(query "alpha.one", "Alpha One", [], None, "none", always, run),
    ]
}
"#;

const BETA: &str = r#"
pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!("beta.one", "Beta", ["View"], None, "none", always, run)]
}
"#;

const UI: &str = r#"
pub struct UiCommand {
    pub id: &'static str,
}

pub const UI_COMMANDS: &[UiCommand] = &[
    UiCommand { id: "view.zoom", label: "Zoom", menu: &["View"], shortcut: Some("Cmd+="), params: "percent: number, <n> of x | y" },
    // A comment between two entries.
    UiCommand {
        id: "window.copy",
        label: diacraft_engine::cmd::LABEL,
        menu: &["Home"],
        shortcut: None,
        params: "none",
    },
];
"#;

const MAP: &str = "# A comment.\nmodule\tpage\nalpha\tone\nbeta\ttwo\n";

/// A made-up repository: two modules of engine commands, two window commands and the group map; no page yet.
fn tree() -> TempDir {
    let dir = TempDir::new("commands");
    dir.write(&format!("{ENGINE}/alpha.rs"), ALPHA);
    dir.write(&format!("{ENGINE}/beta.rs"), BETA);
    dir.write(WINDOW_FILE, UI);
    dir.write(GROUPS, MAP);
    dir
}

/// [`tree`] with its pages written.
fn written() -> TempDir {
    let dir = tree();
    write(dir.path(), SMALL).unwrap();
    dir
}

fn page(dir: &TempDir, rel: &str) -> String {
    std::fs::read_to_string(dir.path().join(rel)).unwrap()
}

/// Replaces `old` with `new` in the file `rel`, which must hold `old`.
fn change(dir: &TempDir, rel: &str, old: &str, new: &str) {
    let text = page(dir, rel);
    assert!(text.contains(old), "{rel} does not hold `{old}`: {text}");
    dir.write(rel, &text.replace(old, new));
}

/// Adds `text` at the end of the file `rel`.
fn append(dir: &TempDir, rel: &str, text: &str) {
    let old = page(dir, rel);
    dir.write(rel, &format!("{old}{text}"));
}

fn fails(dir: &TempDir, words: &[&str]) {
    let said = check(dir.path(), SMALL).expect_err("the check passed");
    for word in words {
        assert!(said.contains(word), "`{word}` is not in: {said}");
    }
}

#[test]
fn write_makes_every_page_and_check_then_passes() {
    let dir = written();
    assert_eq!(check(dir.path(), SMALL).unwrap(), "commands: ok (3 engine commands, 2 window commands, 4 pages)");
    assert_eq!(
        page(&dir, INDEX),
        "# Commands\n\n<!-- generated: commands index -->\n3 engine commands and 2 window commands.\n<!-- end generated -->\n"
    );
    let one = "# One commands\n\n<!-- generated: commands one -->\n\
        | Id | Label | Menu | Shortcut | Parameters | Kind |\n\
        | --- | --- | --- | --- | --- | --- |\n\
        | `alpha.one` | Alpha One |  |  | none | query |\n\
        | `alpha.two` | Alpha \u{2264} Two | Home > Tools | `Cmd+K` | ids: array of whole numbers, the shapes; name: text, a long line, with \"quotes\"; theme: object, from glow | edit |\n\
        <!-- end generated -->\n";
    assert_eq!(page(&dir, ONE), one);
    assert!(page(&dir, TWO).contains("| `beta.one` | Beta | View |  | none | edit |"));
    let window = page(&dir, WINDOW);
    assert!(window.contains("| Id | Label | Menu | Shortcut | Parameters |\n"), "{window}");
    assert!(window.contains("| `view.zoom` | Zoom | View | `Cmd+=` | percent: number, &lt;n> of x \\| y |\n"), "{window}");
    assert!(window.contains("| `window.copy` | Alpha \u{2264} Two | Home |  | none |\n"), "{window}");
}

#[test]
fn a_command_written_in_test_code_has_no_row() {
    let dir = tree();
    dir.write(&format!("{ENGINE}/alpha/tests.rs"), "fn x() { let _ = cmd!(\"test.only\", \"T\", [], None, \"none\", always, run); }\n");
    write(dir.path(), SMALL).unwrap();
    assert!(!page(&dir, ONE).contains("test.only"));
}

#[test]
fn a_module_that_is_a_folder_is_on_the_page_of_its_name() {
    let dir = tree();
    dir.write(&format!("{ENGINE}/alpha/more.rs"), BETA.replace("beta.one", "alpha.more").as_str());
    write(dir.path(), SMALL).unwrap();
    assert!(page(&dir, ONE).contains("`alpha.more`"));
}

#[test]
fn a_window_command_of_one_build_has_a_row_and_a_command_of_a_test_build_has_none() {
    let dir = tree();
    let desktop = "#[cfg(not(target_arch = \"wasm32\"))]\n    // A comment under the attribute.\n    UiCommand {\n        id: \"window.copy\",";
    change(&dir, WINDOW_FILE, "UiCommand {\n        id: \"window.copy\",", desktop);
    change(
        &dir,
        WINDOW_FILE,
        "\n];",
        "\n    #[cfg(test)]\n    UiCommand { id: \"window.test\", label: \"T\", menu: &[], shortcut: None, params: \"none\" },\n];",
    );
    write(dir.path(), SMALL).unwrap();
    let window = page(&dir, WINDOW);
    assert!(window.contains("`window.copy`") && !window.contains("window.test"), "{window}");
}

#[test]
fn a_table_that_is_not_what_the_code_makes_fails() {
    let dir = written();
    change(&dir, &format!("{ENGINE}/beta.rs"), "\"Beta\"", "\"Beta renamed\"");
    fails(&dir, &[TWO, "a row differs (first at `beta.one`)"]);
    change(&dir, &format!("{ENGINE}/beta.rs"), "vec![", "vec![cmd!(\"beta.new\", \"New\", [], None, \"none\", always, run), ");
    // The count line of the index is out of date too.
    fails(&dir, &["rows missing: beta.new", INDEX]);
    change(&dir, &format!("{ENGINE}/beta.rs"), "cmd!(\"beta.one\", \"Beta renamed\", [\"View\"], None, \"none\", always, run)", "");
    fails(&dir, &["rows the code no longer has: beta.one"]);
    write(dir.path(), SMALL).unwrap();
    check(dir.path(), SMALL).unwrap();
}

#[test]
fn a_count_line_that_is_out_of_date_fails() {
    let dir = written();
    change(&dir, INDEX, "3 engine", "9 engine");
    fails(&dir, &[INDEX, "a row differs"]);
}

#[test]
fn hand_written_text_around_the_block_is_kept() {
    let dir = written();
    change(&dir, ONE, "# One commands\n\n", "# One commands\n\nProse before.\n\n");
    append(&dir, ONE, "\nProse after.\n");
    change(&dir, &format!("{ENGINE}/alpha.rs"), "\"Alpha One\"", "\"Alpha First\"");
    write(dir.path(), SMALL).unwrap();
    let text = page(&dir, ONE);
    assert!(text.starts_with("# One commands\n\nProse before.\n\n<!-- generated: commands one -->\n"), "{text}");
    assert!(text.ends_with("<!-- end generated -->\n\nProse after.\n"), "{text}");
    assert!(text.contains("Alpha First"));
}

#[test]
fn a_page_that_is_missing_fails_and_write_makes_it() {
    let dir = written();
    std::fs::remove_file(dir.path().join(TWO)).unwrap();
    fails(&dir, &["docs/commands/two.md: the page is missing"]);
    write(dir.path(), SMALL).unwrap();
    check(dir.path(), SMALL).unwrap();
}

#[test]
fn a_page_whose_markers_are_wrong_fails_and_write_changes_nothing() {
    let begin = "<!-- generated: commands one -->\n";
    let end = "<!-- end generated -->\n";
    let cases = [
        ("no markers here\n".to_owned(), "are not both there"),
        (format!("{begin}x\n"), "are not both there"),
        (format!("{end}{begin}"), "closes nothing"),
        (format!("{begin}{end}{begin}{end}"), "is there twice"),
        (format!("{begin}{end}{end}"), "closes nothing"),
        ("<!-- generated: commands two -->\n<!-- end generated -->\n".to_owned(), "a block of another page"),
    ];
    for (text, words) in cases {
        let dir = written();
        dir.write(ONE, &text);
        fails(&dir, &[ONE, words]);
        // A change of the source that `write` would have to put on the page is not written elsewhere either.
        change(&dir, &format!("{ENGINE}/beta.rs"), "\"Beta\"", "\"Beta renamed\"");
        let said = write(dir.path(), SMALL).expect_err("the write went through");
        assert!(said.contains(words), "{said}");
        assert_eq!(page(&dir, ONE), text);
        assert!(!page(&dir, TWO).contains("Beta renamed"), "a page was written although another cannot be");
    }
}

#[test]
fn a_marker_shown_in_a_code_fence_is_not_a_marker() {
    let dir = written();
    append(&dir, ONE, "\n```\n<!-- generated: commands two -->\n```\n");
    check(dir.path(), SMALL).unwrap();
}

#[test]
fn a_module_on_no_page_fails() {
    let dir = written();
    dir.write(&format!("{ENGINE}/gamma.rs"), BETA.replace("beta.one", "gamma.one").as_str());
    fails(&dir, &["the module `gamma` of the engine's commands is on no page"]);
    assert!(write(dir.path(), SMALL).is_err());
}

#[test]
fn a_module_that_holds_no_command_still_needs_a_page() {
    let dir = written();
    dir.write(&format!("{ENGINE}/params.rs"), "pub fn helper() {}\n");
    fails(&dir, &["the module `params` of the engine's commands is on no page"]);
    change(&dir, GROUPS, "beta\ttwo\n", "beta\ttwo\nparams\ttwo\n");
    check(dir.path(), SMALL).unwrap();
}

#[test]
fn a_module_on_two_pages_or_twice_on_one_fails() {
    for row in ["alpha\ttwo\n", "alpha\tone\n"] {
        let dir = written();
        append(&dir, GROUPS, row);
        fails(&dir, &["groups.tsv:5", "the module `alpha` is on the page `one` and on the page"]);
    }
}

#[test]
fn a_row_for_a_module_that_is_not_there_fails() {
    let dir = written();
    append(&dir, GROUPS, "delta\tone\n");
    fails(&dir, &["`delta` is no module of the engine's commands"]);
}

#[test]
fn a_map_that_cannot_be_read_as_one_fails() {
    for (text, words) in [
        ("alpha\tone\nbeta\ttwo\n", "header row"),
        ("module\tpage\nalpha one\n", "a row is `module<TAB>page`"),
        ("module\tpage\nalpha\t../one\n", "lower-case names"),
        ("module\tpage\nalpha\twindow\n", "`window` is not a page"),
        ("module\tpage\nalpha\tindex\n", "`index` is not a page"),
        ("module\tpage\nalpha\treadme\n", "`readme` is not a page"),
    ] {
        let dir = written();
        dir.write(GROUPS, text);
        fails(&dir, &[words]);
    }
    let dir = written();
    std::fs::remove_file(dir.path().join(GROUPS)).unwrap();
    fails(&dir, &["cannot read docs/commands/groups.tsv"]);
}

#[test]
fn an_id_that_appears_twice_fails() {
    for (file, old, new) in
        [(format!("{ENGINE}/beta.rs"), "\"beta.one\"", "\"alpha.one\""), (WINDOW_FILE.to_owned(), "\"window.copy\"", "\"beta.one\"")]
    {
        let dir = written();
        change(&dir, &file, old, new);
        fails(&dir, &["an id appears twice"]);
        assert!(write(dir.path(), SMALL).is_err());
    }
}

#[test]
fn a_page_of_the_folder_that_the_map_does_not_name_fails() {
    let dir = written();
    dir.write("docs/commands/three.md", "# Three\n\n<!-- generated: commands three -->\n<!-- end generated -->\n");
    fails(&dir, &["docs/commands/three.md: no page of docs/commands/groups.tsv is this file"]);
    assert!(write(dir.path(), SMALL).is_err());
}

#[cfg(unix)]
#[test]
fn a_page_that_is_a_link_is_refused_and_not_written_through() {
    let dir = written();
    std::fs::remove_file(dir.path().join(TWO)).unwrap();
    dir.write("elsewhere.md", "outside\n");
    std::os::unix::fs::symlink(dir.path().join("elsewhere.md"), dir.path().join(TWO)).unwrap();
    fails(&dir, &["two.md is a link"]);
    assert!(write(dir.path(), SMALL).is_err());
    assert_eq!(page(&dir, "elsewhere.md"), "outside\n");
}

#[test]
fn a_results_table_that_names_every_command_of_the_page_passes() {
    let dir = written();
    append(&dir, ONE, RESULTS);
    check(dir.path(), SMALL).unwrap();
    write(dir.path(), SMALL).unwrap();
}

#[test]
fn a_results_table_that_names_an_unknown_id_fails() {
    for unknown in ["alpha.three", "beta.one"] {
        let dir = written();
        append(&dir, ONE, &RESULTS.replace("| alpha.two |", &format!("| alpha.two | x |\n| {unknown} |")));
        fails(&dir, &[ONE, &format!("names `{unknown}`, which is no command of this page")]);
        let said = write(dir.path(), SMALL).expect_err("write accepted the table");
        assert!(said.contains(unknown), "{said}");
    }
}

#[test]
fn a_results_table_that_leaves_an_id_out_or_names_one_twice_fails() {
    let dir = written();
    append(&dir, ONE, &RESULTS.replace("| alpha.two | nothing |\n", ""));
    fails(&dir, &["the `Results` table leaves out: alpha.two"]);
    let dir = written();
    append(&dir, ONE, &format!("{RESULTS}| `alpha.one` | again |\n"));
    fails(&dir, &["names `alpha.one` twice"]);
    let dir = written();
    append(&dir, ONE, &RESULTS.replace("| alpha.two |", "| two ids: alpha.two |"));
    fails(&dir, &["does not start with one command id"]);
}

#[test]
fn only_a_table_under_a_results_heading_is_a_results_table() {
    let dir = written();
    append(&dir, ONE, "\n## Rules\n\n| Id | Rule |\n| --- | --- |\n| `nothing.here` | x |\n");
    append(&dir, ONE, "\n```\n## Results\n| Id |\n| --- |\n| `nothing.here` |\n```\n");
    append(&dir, ONE, "\n### Results\n\nNo table yet.\n\n## More\n\n| Id |\n| --- |\n| `nothing.here` |\n");
    check(dir.path(), SMALL).unwrap();
    append(&dir, ONE, "\n## Results\n\n### By shape\n\n| Id |\n| --- |\n| `nothing.here` |\n");
    fails(&dir, &["names `nothing.here`"]);
}

#[test]
fn a_scan_that_reads_too_few_commands_fails() {
    let dir = written();
    for (floors, words) in [
        (Floors { engine: 4, window: 1 }, "only 3 engine commands (at least 4"),
        (Floors { engine: 1, window: 3 }, "only 2 window commands (at least 3"),
    ] {
        let said = check(dir.path(), floors).expect_err("the check passed");
        assert!(said.contains(words), "{said}");
    }
    let said = run(dir.path(), &["--check"]).expect_err("the floors of the repository let a tree of three commands pass");
    assert!(said.contains("found only"), "{said}");
}

#[test]
fn a_row_the_scan_cannot_read_is_an_error_and_not_skipped() {
    let cases = [
        (format!("{ENGINE}/beta.rs"), "\"Beta\"", "NO_SUCH_CONSTANT", "beta.rs:3: `NO_SUCH_CONSTANT` is no constant"),
        (format!("{ENGINE}/beta.rs"), "\"Beta\"", "format!(\"Beta\")", "beta.rs:3: `format!` is no macro"),
        (format!("{ENGINE}/beta.rs"), "\"none\", always, run", "\"none\", always", "beta.rs:3: a `cmd!` of 6 parts"),
        (format!("{ENGINE}/beta.rs"), "\"View\"", "view()", "beta.rs:3: cannot read the expression"),
        (WINDOW_FILE.to_owned(), "shortcut: None,", "shortcut: None, hidden: true,", "`hidden` is no field"),
        (WINDOW_FILE.to_owned(), "params: \"none\",", "", "without all of id, label, menu, shortcut and params"),
        (WINDOW_FILE.to_owned(), "// A comment between two entries.\n", "extra_command(),\n", "not a `UiCommand"),
        (WINDOW_FILE.to_owned(), "// A comment between two entries.\n", "#[allow(unused)]\n", "not an attribute this tool knows"),
        (WINDOW_FILE.to_owned(), "pub const UI_COMMANDS", "pub const OTHER", "no `UI_COMMANDS` array"),
    ];
    for (file, old, new, words) in cases {
        let dir = written();
        change(&dir, &file, old, new);
        fails(&dir, &[words]);
    }
}

#[test]
fn a_macro_that_cannot_be_expanded_is_an_error() {
    let dir = written();
    change(&dir, &format!("{ENGINE}/alpha.rs"), "($effect:literal) =>", "($effect:expr) =>");
    fails(&dir, &["cannot expand `theme_doc!`"]);
}

#[test]
fn constants_that_name_one_another_stop() {
    let dir = written();
    change(&dir, &format!("{ENGINE}/beta.rs"), "\"Beta\"", "LOOP");
    append(&dir, &format!("{ENGINE}/beta.rs"), "const LOOP: &str = LOOP;\n");
    fails(&dir, &["more than 16 deep"]);
}

#[test]
fn a_line_ending_of_windows_is_the_same_page() {
    let dir = written();
    let text = page(&dir, ONE).replace('\n', "\r\n");
    dir.write(ONE, &text);
    check(dir.path(), SMALL).unwrap();
}

#[test]
fn the_command_names_its_two_uses() {
    for rest in [&[][..], &["--check", "--write"], &["--other"]] {
        let said = run(Path::new("."), rest).expect_err("a run without a use");
        assert!(said.contains("--write") && said.contains("--check"), "{said}");
    }
}

/// The sources and the group map of this repository, copied out, so that what is tested is that the scan reads them and not whether the committed pages are current
/// (`cargo xtask commands --check`, a step of `ci`, is that).
#[test]
fn every_command_of_this_repository_is_read_and_every_module_has_a_page() {
    let dir = TempDir::new("commands-real");
    let root = xtask::root();
    copy_folder(&root.join(ENGINE), &dir.path().join(ENGINE));
    for rel in [WINDOW_FILE, GROUPS] {
        dir.write(rel, &std::fs::read_to_string(root.join(rel)).unwrap());
    }
    write(dir.path(), Floors::REPOSITORY).unwrap();
    check(dir.path(), Floors::REPOSITORY).unwrap();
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
