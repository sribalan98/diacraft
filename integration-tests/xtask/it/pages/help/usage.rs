//! `cargo xtask help`: the usage text says what each gate does now.

use std::process::Command;

/// The text `xtask help` prints.
pub(crate) fn usage() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask")).arg("help").output().unwrap();
    assert!(out.status.success(), "xtask help failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// The lines of the entry for `command`: its own line and the indented lines that continue it.
pub(crate) fn entry(usage: &str, command: &str) -> String {
    let mut lines = usage.lines().skip_while(|l| !l.trim_start().starts_with(command) || !l.starts_with("  "));
    let mut text = lines.next().unwrap_or_default().to_owned();
    for line in lines.take_while(|l| l.starts_with("                  ")) {
        text.push(' ');
        text.push_str(line.trim());
    }
    text
}

/// `assets` checks every asset file by its extension, wherever it is, and the usage said it looked in two folders only.
#[test]
fn the_assets_line_names_the_extensions_and_not_only_the_two_folders() {
    let text = entry(&usage(), "assets");
    assert!(text.contains("extension"), "the usage of `assets` does not mention extensions: {text}");
    assert!(text.contains("ATTRIBUTION.md"), "{text}");
}

/// `parity --check` fails, and does not skip, when the checklist is missing (it has been committed).
#[test]
fn the_parity_line_does_not_say_it_skips() {
    let text = entry(&usage(), "parity");
    assert!(text.contains("--check"), "{text}");
    assert!(!text.contains("skips") && !text.contains("does not exist yet"), "the usage of `parity` still describes the old skip: {text}");
}

/// `brands` also keeps another project's names out of every file, and the usage said it reads user-visible text only.
#[test]
fn the_brands_line_says_it_reads_every_file_for_another_projects_names() {
    let text = entry(&usage(), "brands");
    assert!(text.contains("any file") && text.contains("another project"), "the usage of `brands` does not say it reads every file: {text}");
}

/// `docs` refuses a status line outside the scored docs and any history in one, and the usage spoke of repeated status items.
#[test]
fn the_docs_line_says_only_the_scored_docs_have_a_status_line_and_it_holds_their_review_date() {
    let text = entry(&usage(), "docs ");
    assert!(text.starts_with("  docs "), "{text}");
    assert!(text.contains("scored docs") && text.contains("Last reviewed") && text.contains("Last updated"), "{text}");
    assert!(!text.contains("status items"), "the usage of `docs` still describes the change items: {text}");
}

/// The committed stencil index is held to what the generator writes by `ci`, and the usage names the command that writes it again.
#[test]
fn ci_checks_the_stencil_index_and_the_usage_names_the_command_that_writes_it() {
    let text = usage();
    assert!(entry(&text, "ci").contains("stencils --check"), "ci does not check the stencil index: {text}");
    let stencils = entry(&text, "stencils");
    assert!(stencils.contains("crates/engine/stencil-index") && stencils.contains("merge conflict"), "{stencils}");
}

/// The command tables of `docs/commands/` are held to the source by `ci`, and the usage says what writes them.
#[test]
fn ci_checks_the_command_tables_and_the_usage_names_the_command_that_writes_them() {
    let text = usage();
    assert!(entry(&text, "ci").contains("commands --check"), "ci does not check the command tables: {text}");
    let commands = entry(&text, "commands --write");
    assert!(commands.contains("docs/commands/") && commands.contains("groups.tsv") && commands.contains("--check"), "{commands}");
}

/// The committed pictures of the templates are held to their recipes by `ci`, and the usage says what writes them and the cap.
#[test]
fn ci_checks_the_templates_pictures_and_the_usage_names_the_command_that_writes_them() {
    let text = usage();
    assert!(entry(&text, "ci").contains("previews --check"), "ci does not check the pictures of the templates: {text}");
    let previews = entry(&text, "previews");
    for words in
        ["crates/engine/src/template/previews.txt", "crates/ui-egui/previews", "template_previews/table.rs", "no words", "600,000 bytes", "--check"]
    {
        assert!(previews.contains(words), "{words}: {previews}");
    }
}

/// A helper that finds nothing would make the tests above pass on an empty string.
#[test]
fn the_entry_helper_finds_what_it_is_asked_for() {
    let text = entry("usage\n\ncommands:\n  one   first\n                  more of first\n  two   second\n", "one");
    assert_eq!(text, "  one   first more of first");
    assert_eq!(entry("nothing here\n", "assets"), "");
}

/// Eight commands take no argument (seven in the public tree, which has no `published-tests`). A word after one of them is a slip, and is refused
/// before the command does anything.
#[test]
fn a_command_that_takes_no_argument_refuses_a_word_after_it() {
    let private = xtask::root().join("public/AGENTS.md").is_file();
    let commands = ["test", "fuzz-check", "assets", "brands", "docs", "deny", "wasm"];
    for command in commands.into_iter().chain(private.then_some("published-tests")) {
        // No cargo and no git to be found: a command that went on despite the word would fail at once, and build nothing.
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args([command, "--wirte"])
            .env("CARGO", "/nonexistent/cargo")
            .env("PATH", "/nonexistent")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "`{command} --wirte` passed");
        assert!(said.contains(&format!("usage: cargo xtask {command}")), "{command}: {said}");
    }
}
