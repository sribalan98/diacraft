//! docs/provenance.md: every file the sibling craft apps (and any other project) contributed code or text to has a row
//! (AGENTS.md, the rule on copied code). Copied files cannot be told from original ones by a program, so the check is about the
//! files that are known to be adapted: all of `xtask/src` and the shared test helpers, and the files that a comparison word by
//! word with the siblings' clones found to share long runs. An original file added there needs a row that says so, or an
//! edit of this list.

use std::collections::HashSet;

const ADAPTED_TESTS: &[&str] = &["integration-tests/xtask/it/main.rs"];

/// Files outside `xtask/src` that share a run of 15 or more words, most of their lines, or any prose with a sibling's file: the list
/// `docs/provenance.md` says the rule is pinned in. It was made from the word-by-word comparison of every tracked text file with every
/// text file of the clones, and holds every file with a row whose longest share was 15 words or more, and the files that share most of their lines or
/// any prose. Left out on purpose: `NOTICE`, whose long runs are the texts of the licences it keeps.
const COPIED: &[&str] = &[
    "LICENSE-APACHE",
    "Cargo.toml",
    "clippy.toml",
    "deny.toml",
    "ROADMAP.md",
    ".config/nextest.toml",
    "xtask/Cargo.toml",
    "integration-tests/xtask/it/pages/docs_check/docs_check.rs",
    "integration-tests/xtask/it/code/layers/layers.rs",
    "integration-tests/xtask/it/pages/parity/parity.rs",
    "integration-tests/xtask/it/code/stats/stats.rs",
    "integration-tests/xtask/it/release/version/version.rs",
    "crates/engine/Cargo.toml",
    "crates/engine/src/cmd.rs",
    "crates/engine/src/error.rs",
    "crates/engine/src/session/guard.rs",
    "crates/engine/src/session.rs",
    "crates/mcp/Cargo.toml",
    "crates/mcp/src/protocol.rs",
    "integration-tests/crates/mcp/it/main.rs",
    "crates/ui-egui/Cargo.toml",
    "crates/ui-egui/src/host/control.rs",
    "apps/diacraft/Cargo.toml",
    "crates/clipboard/src/mac.rs",
    "crates/clipboard/src/service.rs",
    "crates/clipboard/src/windows.rs",
    "apps/diacraft/src/control_server.rs",
    "apps/diacraft/src/control_server/deadlines.rs",
    "apps/diacraft/src/logging.rs",
    "apps/diacraft/src/main.rs",
    "integration-tests/apps/diacraft/it/control_transport.rs",
    "integration-tests/apps/diacraft/it/logging.rs",
    "apps/diacraft-cli/Cargo.toml",
    "apps/diacraft-cli/src/steps.rs",
    "integration-tests/apps/diacraft-cli/it/cli/mcp.rs",
    "apps/diacraft-web/Cargo.toml",
    "apps/diacraft-web/Trunk.toml",
    "apps/diacraft-web/index.html",
    "docs/cli.md",
    "docs/control-protocol.md",
    "docs/file-format-parity.md",
    "docs/hardware-parity.md",
    "docs/localization-parity.md",
    "docs/mcp.md",
    "docs/provenance.md",
    "docs/target-app-parity.md",
    "AGENTS.md",
    "README.md",
    "ATTRIBUTION.md",
    "LICENSE-MIT",
    "SECURITY.md",
    ".github/workflows/ci.yml",
    ".github/pull_request_template.md",
    ".github/dependabot.yml",
    "integration-tests/crates/ui-egui/it/window/theme/theme.rs",
    "integration-tests/crates/mcp/it/backend.rs",
    "integration-tests/crates/mcp/it/remote_props.rs",
    "integration-tests/apps/diacraft/it/control_props.rs",
    "integration-tests/apps/diacraft-cli/it/main.rs",
    "integration-tests/crates/ui-egui/it/support.rs",
    "integration-tests/xtask/it/ci/lints.rs",
    "docs/gaps.md",
    "docs/parity-checklist.md",
    "crates/color/Cargo.toml",
    "crates/color/src/lib.rs",
    "integration-tests/crates/color/it/rgba.rs",
    "integration-tests/crates/color/it/scheme.rs",
    "integration-tests/crates/color/it/transform.rs",
    "crates/geom/Cargo.toml",
    "crates/formula/src/error.rs",
    "integration-tests/crates/formula/it/main.rs",
    "crates/container/src/xml.rs",
    // Found by the same comparison, 15 words or more with a sibling's file.
    "crates/fonts/Cargo.toml",
    "crates/fonts/src/db.rs",
    "crates/fonts/src/face.rs",
    "crates/fonts/src/script.rs",
    "unit-tests/crates/fonts/src/lib/synth.rs",
    "integration-tests/crates/fonts/it/boundaries.rs",
    "integration-tests/crates/fonts/it/system.rs",
    "crates/text/Cargo.toml",
    "crates/text/src/bidi.rs",
    "crates/text/src/breaking.rs",
    // The desktop window's parts that follow a sibling's shape (each row says how far).
    "crates/ui-egui/src/ribbon/fit.rs",
    "crates/ui-egui/src/ribbon.rs",
    "crates/ui-egui/src/ribbon/controls.rs",
    "crates/ui-egui/src/window/widgets.rs",
    "crates/ui-egui/src/backstage.rs",
    "crates/ui-egui/src/canvas/view.rs",
    "crates/ui-egui/src/canvas/grid.rs",
    "crates/ui-egui/src/host/control/input.rs",
    "crates/ui-egui/src/window/icons.rs",
    // The render worker's shape, the page picture's idea and the Open dialog's call.
    "crates/ui-egui/src/canvas/render_worker.rs",
    "crates/ui-egui/src/canvas/picture.rs",
    "apps/diacraft/src/dialogs.rs",
];

/// The projects outside storytold's and intergrado's that the table of copied code names and `NOTICE` owes nothing to, each with why.
const OWE_NO_NOTICE: &[(&str, &str)] =
    &[("psychon/x11rb", "`crates/clipboard/src/x11/display.rs` follows the steps of its `connect` and copies none of its lines")];

/// The paths in the first cell of each table row of docs/provenance.md, without backticks. A cell may name several, separated by
/// commas; each is a path.
fn rows() -> Vec<String> {
    let text = std::fs::read_to_string(xtask::root().join("docs/provenance.md")).unwrap();
    text.lines()
        .filter_map(|l| l.trim().strip_prefix('|'))
        .filter_map(|l| l.split('|').next())
        .flat_map(|cell| cell.split(',').map(|path| path.trim().trim_matches('`').to_owned()).collect::<Vec<_>>())
        .collect()
}

#[test]
fn every_xtask_source_file_and_the_shared_test_helpers_have_a_row() {
    let rows = rows();
    let mut wanted: Vec<String> = xtask::repo_files(&xtask::root()).unwrap().into_iter().filter(|f| f.starts_with("xtask/src/")).collect();
    wanted.extend(ADAPTED_TESTS.iter().map(|p| (*p).to_string()));
    assert!(wanted.iter().any(|f| f == "xtask/src/ci.rs"), "the file list is wrong: {wanted:?}");
    let missing: Vec<&String> = wanted.iter().filter(|f| !rows.contains(f)).collect();
    assert!(missing.is_empty(), "no docs/provenance.md row for: {missing:#?}");
}

/// The files a word-by-word comparison with the sibling clones found to be copied or adapted have a row, and exist: a row for a
/// file that was renamed away is no row.
#[test]
fn every_file_found_to_share_long_runs_with_a_sibling_has_a_row() {
    let rows = rows();
    let files: HashSet<String> = xtask::repo_files(&xtask::root()).unwrap().into_iter().collect();
    let gone: Vec<&&str> = COPIED.iter().filter(|f| !files.contains(**f)).collect();
    assert!(gone.is_empty(), "COPIED names files the repository does not have: {gone:?}");
    let missing: Vec<&&str> = COPIED.iter().filter(|f| !rows.iter().any(|r| r == **f)).collect();
    assert!(missing.is_empty(), "no docs/provenance.md row for: {missing:#?}");
}

/// Every row of the table of copied code says where from: a repository, a full commit (40 hexadecimal digits: a short one names
/// nothing for sure), a path in it, and what changed. A file that is published in no repository is named by its address and its whole SHA-256.
#[test]
fn every_row_names_its_source_with_a_full_commit_and_says_what_changed() {
    let text = std::fs::read_to_string(xtask::root().join("docs/provenance.md")).unwrap();
    let section = text.split("## Code copied or adapted").nth(1).unwrap().split("\n## ").next().unwrap();
    let rows: Vec<Vec<&str>> =
        section.lines().filter(|l| l.starts_with("| `")).map(|l| l.trim().trim_matches('|').split(" | ").map(str::trim).collect()).collect();
    assert!(rows.len() > 60, "the table has {} rows: the section was not found", rows.len());
    for row in &rows {
        assert_eq!(row.len(), 5, "a row has five cells (path, repository, commit, source path, what changed): {row:?}");
        let commit = row[2];
        let hex = |digits: &str, len: usize| digits.len() == len && digits.chars().all(|c| c.is_ascii_hexdigit());
        let published = row[3].starts_with("`https://") && commit.strip_prefix("SHA-256 ").is_some_and(|sum| hex(sum, 64));
        assert!(published || hex(commit, 40), "{}: `{commit}` is not a full commit", row[0]);
        assert!((published || row[1].contains('/')) && !row[3].is_empty() && row[4].len() > 3, "{}: {row:?}", row[0]);
    }
}

/// A licence that asks for its notice to be kept is kept: `NOTICE` holds the copyright line of the storytold apps, and names every other project
/// that the table of copied code lists as a source. A source that is a published file and no repository is named by its first two words.
#[test]
fn notice_keeps_the_copyright_notice_of_each_project_the_rows_name() {
    let text = std::fs::read_to_string(xtask::root().join("docs/provenance.md")).unwrap();
    let notice = std::fs::read_to_string(xtask::root().join("NOTICE")).unwrap();
    let section = text.split("## Code copied or adapted").nth(1).unwrap().split("\n## ").next().unwrap();
    // The cell after the path is the source: the path of a repository comes first, and that of a fork is the text of a link.
    let repositories: HashSet<String> = section
        .lines()
        .filter(|l| l.starts_with("| `"))
        .filter_map(|l| l.split(" | ").nth(1))
        .map(|cell| {
            let mut words = cell.trim().trim_start_matches('[').split([' ', ']']);
            let first = words.next().unwrap_or("");
            if first.contains('/') { first.to_owned() } else { format!("{first} {}", words.next().unwrap_or("")).trim_end().to_owned() }
        })
        .collect();
    for read in ["storytold/vectorcraft", "primer/octicons", "intergrado/winit"] {
        assert!(repositories.contains(read), "no row of {read} was read: {repositories:?}");
    }
    let unnamed: Vec<&str> = repositories
        .iter()
        .map(String::as_str)
        .filter(|project| !project.starts_with("storytold/") && !project.starts_with("intergrado/"))
        .filter(|project| !notice.contains(project) && !OWE_NO_NOTICE.iter().any(|(owed, _)| owed == project))
        .collect();
    assert!(unnamed.is_empty(), "NOTICE does not name these projects of docs/provenance.md: {unnamed:?}");
    // (Not spelled out: the brand check reads this file, and the notice's own line is on its list of lines it lets through.)
    assert!(notice.contains("Team and the respective app's contributors"), "NOTICE keeps the storytold apps' copyright line");
}
