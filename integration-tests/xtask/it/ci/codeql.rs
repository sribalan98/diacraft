//! CodeQL's advanced setup (the owner, 2026-11-26): `.github/workflows/codeql.yml` scans the shipped code of the public repository, and
//! `.github/codeql/codeql-config.yml` leaves out the test and fuzz code, which the default setup had flagged (34 alerts, every one dismissed as used
//! in tests). The files are read as text, as the other workflows are: xtask has no YAML reader. Nothing here runs a workflow or reaches GitHub.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use xtask::code::i18n::source::test_modules;
use xtask::code::kani::declarations;

const WORKFLOW: &str = ".github/workflows/codeql.yml";
const CONFIG: &str = ".github/codeql/codeql-config.yml";
const CI: &str = ".github/workflows/ci.yml";

/// The root folders that hold test code only, each mirroring the sources it tests.
const TREES: [&str; 3] = ["unit-tests/", "integration-tests/", "kani-tests/"];

/// The trees whose files a source file loads as modules of its own, and only for a test build or a `cargo kani` one. (The integration tests are
/// crate targets of their own.)
const MODULE_TREES: [&str; 2] = ["unit-tests/", "kani-tests/"];

fn read(rel: &str) -> String {
    std::fs::read_to_string(xtask::root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The files git tracks, as paths with `/` separators, that are there to be read. Untracked files are left out on purpose: other tests make scratch folders
/// inside the repository for a moment, which `xtask::repo_files` would list and then find gone.
fn tracked_files() -> Vec<String> {
    let out = Command::new("git").current_dir(xtask::root()).args(["ls-files", "-z"]).output().expect("git runs");
    assert!(out.status.success(), "git ls-files: {}", String::from_utf8_lossy(&out.stderr));
    let files: Vec<String> =
        out.stdout.split(|&b| b == 0).filter(|p| !p.is_empty()).map(|p| String::from_utf8(p.to_vec()).expect("a UTF-8 path")).collect();
    files.into_iter().filter(|f| xtask::root().join(f).is_file()).collect()
}

/// The lines of a file that are not comments or blank, each trimmed on the right.
fn live(rel: &str) -> Vec<String> {
    read(rel).lines().map(str::trim_end).filter(|l| !l.trim_start().starts_with('#') && !l.trim().is_empty()).map(str::to_owned).collect()
}

/// The lines of the block that starts at the line `header` (at its indent), which ends at the first line that is not indented deeper.
fn block<'a, S: AsRef<str>>(lines: &'a [S], header: &str) -> Vec<&'a str> {
    let at = lines.iter().position(|l| l.as_ref() == header).unwrap_or_else(|| panic!("no `{header}` line"));
    let indent = header.len() - header.trim_start().len();
    lines[at + 1..].iter().map(AsRef::as_ref).take_while(|l| l.len() - l.trim_start().len() > indent).collect()
}

/// The entries of the list at `key:` in the config, unquoted.
fn paths_ignore() -> Vec<String> {
    let lines = live(CONFIG);
    block(&lines, "paths-ignore:")
        .iter()
        .map(|l| l.trim().strip_prefix("- ").unwrap_or_else(|| panic!("not a list entry: {l}")).trim().trim_matches(['\'', '"']).to_owned())
        .collect()
}

// ---- the workflow --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn it_runs_on_pushes_and_pull_requests_to_main_and_every_week_and_never_on_pull_request_target() {
    let lines = live(WORKFLOW);
    let on = block(&lines, "on:");
    let keys: Vec<&str> = on.iter().filter(|l| l.starts_with("  ") && !l.starts_with("   ")).map(|l| l.trim()).collect();
    assert_eq!(keys, ["push:", "pull_request:", "schedule:", "workflow_dispatch:"]);
    for trigger in ["  push:", "  pull_request:"] {
        assert_eq!(block(&lines, trigger), ["    branches: [main]"], "{trigger}");
    }
    // One cron entry: a minute and an hour, no day of the month and no month, and one day of the week.
    let schedule = block(&lines, "  schedule:");
    assert_eq!(schedule.len(), 1, "{schedule:?}");
    let cron = schedule[0].trim().strip_prefix("- cron: ").expect("a cron entry").trim_matches('"');
    let fields: Vec<&str> = cron.split(' ').collect();
    assert_eq!(fields.len(), 5, "{cron}");
    assert!(fields[0].parse::<u8>().is_ok_and(|m| m < 60 && m % 15 != 0), "an odd minute, not the busy ones: {cron}");
    assert!(fields[1].parse::<u8>().is_ok_and(|h| h < 24), "{cron}");
    assert_eq!((fields[2], fields[3]), ("*", "*"), "{cron}");
    assert!(fields[4].parse::<u8>().is_ok_and(|d| d < 7), "one day of the week: {cron}");
    // A run for a fork's pull request must never get the repository's token with write rights over the fork's code.
    assert!(lines.iter().all(|l| !l.contains("pull_request_target")));
}

#[test]
fn it_analyses_rust_the_actions_and_javascript_with_no_build_each_as_a_job_of_its_own() {
    let lines = live(WORKFLOW);
    let include = block(&lines, "        include:");
    let entries: Vec<(&str, &str)> = include
        .chunks(3)
        .map(|c| {
            let language = c[0].trim().strip_prefix("- language: ").expect("an entry starts with its language");
            let mode = c[1].trim().strip_prefix("build-mode: ").expect("then its build mode");
            assert!(c[2].trim().starts_with("timeout: "), "then its time limit: {c:?}");
            (language, mode)
        })
        .collect();
    assert_eq!(entries, [("rust", "none"), ("actions", "none"), ("javascript-typescript", "none")]);
    assert_eq!(include.len(), 9, "three lines for each language");
    // A failed language does not cancel the others, and the languages run as separate jobs (CodeQL's own advice).
    assert!(lines.contains(&"      fail-fast: false".to_owned()));
}

#[test]
fn its_token_may_upload_results_and_read_the_repository_and_nothing_more() {
    let lines = live(WORKFLOW);
    assert_eq!(block(&lines, "permissions:"), ["  contents: read"], "the workflow's own default");
    let job = block(&lines, "  analyze:");
    let permissions = block(&job, "    permissions:").iter().map(|l| l.trim().to_owned()).collect::<BTreeSet<_>>();
    assert_eq!(permissions, ["actions: read", "contents: read", "security-events: write"].map(str::to_owned).into_iter().collect());
}

#[test]
fn its_actions_are_githubs_own_pinned_by_a_full_commit_with_the_version_in_a_comment() {
    let ci_checkout = live(CI).into_iter().find(|l| l.contains("actions/checkout@")).expect("ci.yml checks out");
    let uses: Vec<String> = live(WORKFLOW).into_iter().filter(|l| l.contains("uses:")).collect();
    assert_eq!(uses.len(), 3, "the checkout, init and analyze steps: {uses:?}");
    let mut codeql_commits = BTreeSet::new();
    for line in &uses {
        let spec = line.split("uses:").nth(1).unwrap().trim();
        let (action, rest) = spec.split_once('@').unwrap_or_else(|| panic!("not pinned: {line}"));
        let (sha, comment) = rest.split_once(" # ").unwrap_or_else(|| panic!("no version comment: {line}"));
        assert!(sha.len() == 40 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')), "not a full commit: {line}");
        let version = comment.strip_prefix('v').unwrap_or_else(|| panic!("the comment is a version, vX.Y.Z: {line}"));
        assert!(version.split('.').count() == 3 && version.split('.').all(|n| n.parse::<u16>().is_ok()), "{line}");
        match action {
            "actions/checkout" => assert!(ci_checkout.contains(&format!("@{sha} # {comment}")), "the commit ci.yml checks out with: {line}"),
            "github/codeql-action/init" | "github/codeql-action/analyze" => {
                // GitHub's own action, at the major version of today (v4), and one commit for both steps.
                assert!(version.starts_with("4."), "{line}");
                codeql_commits.insert((sha.to_owned(), comment.to_owned()));
            }
            other => panic!("an action that is not GitHub's own or not needed: {other}"),
        }
    }
    assert_eq!(codeql_commits.len(), 1, "init and analyze are one release: {codeql_commits:?}");
}

#[test]
fn a_new_push_cancels_a_pull_requests_older_run_only_and_every_job_has_a_time_limit() {
    let lines = live(WORKFLOW);
    let concurrency = block(&lines, "concurrency:");
    assert_eq!(
        concurrency,
        [
            "  group: codeql-${{ github.event_name == 'pull_request' && github.ref || github.run_id }}",
            "  cancel-in-progress: ${{ github.event_name == 'pull_request' }}"
        ]
    );
    let job = block(&lines, "  analyze:");
    assert!(job.contains(&"    timeout-minutes: ${{ matrix.timeout }}"), "{job:?}");
    // The Rust job gets the longest limit, as the gate does (90 minutes), and no job more.
    let timeouts: Vec<u32> = lines.iter().filter_map(|l| l.trim().strip_prefix("timeout: ")).map(|t| t.parse().unwrap()).collect();
    assert_eq!(timeouts.len(), 3);
    assert_eq!(timeouts.iter().max(), Some(&90));
    assert_eq!(timeouts[0], 90, "the first entry is rust");
}

#[test]
fn its_init_step_reads_the_config_and_its_results_have_a_category_for_each_language() {
    let text = live(WORKFLOW).join("\n") + "\n";
    assert!(text.contains("          languages: ${{ matrix.language }}\n          build-mode: ${{ matrix.build-mode }}\n"));
    assert!(text.contains("          config-file: ./.github/codeql/codeql-config.yml\n"));
    assert!(xtask::root().join(CONFIG).is_file());
    // The category the default setup used, so that the results of the two setups are one series.
    assert!(text.contains("          category: \"/language:${{ matrix.language }}\"\n"));
    // The checkout leaves no token in the repository's git configuration, as the other workflows' do.
    assert!(text.contains("        with:\n          persist-credentials: false\n"));
}

// ---- the configuration ---------------------------------------------------------------------------------------------------------------------------

/// Whether `path` matches `pattern` as CodeQL reads its filters: `*` is any run of characters inside one folder or file name, and a `**` segment
/// is any number of folders, at least `min` of them (zero is the reading that matches most, one the reading that matches least).
fn matches(pattern: &str, path: &str, min: usize) -> bool {
    fn segment(pattern: &[u8], name: &[u8]) -> bool {
        match pattern.split_first() {
            None => name.is_empty(),
            Some((b'*', rest)) => (0..=name.len()).any(|n| segment(rest, &name[n..])),
            Some((c, rest)) => name.split_first().is_some_and(|(d, tail)| c == d && segment(rest, tail)),
        }
    }
    fn go(pattern: &[&str], path: &[&str], min: usize) -> bool {
        match pattern.split_first() {
            None => path.is_empty(),
            // A `**` that ends a filter stands for what is below a folder: a file is always below it, so at least one name.
            Some((&"**", rest)) => (if rest.is_empty() { min.max(1) } else { min }..=path.len()).any(|n| go(rest, &path[n..], min)),
            Some((p, rest)) => path.split_first().is_some_and(|(name, tail)| segment(p.as_bytes(), name.as_bytes()) && go(rest, tail, min)),
        }
    }
    go(&pattern.split('/').collect::<Vec<_>>(), &path.split('/').collect::<Vec<_>>(), min)
}

#[test]
fn the_matcher_reads_stars_and_double_stars_as_the_filters_of_codeql_do() {
    assert!(matches("**/tests/**", "crates/a/tests/it/x.rs", 0) && matches("**/tests/**", "crates/a/tests/it/x.rs", 1));
    assert!(matches("**/tests/**", "tests/x.rs", 0) && !matches("**/tests/**", "tests/x.rs", 1));
    assert!(!matches("**/tests/**", "crates/a/src/lib.rs", 0));
    assert!(!matches("**/tests/**", "crates/a/tests", 0), "a folder's name alone is not a file under it");
    assert!(matches("crates/*/src/**/tests/**", "crates/a/src/b/tests/c.rs", 1));
    assert!(matches("crates/*/src/**/tests/**", "crates/a/src/tests/c.rs", 0) && !matches("crates/*/src/**/tests/**", "crates/a/src/tests/c.rs", 1));
    assert!(!matches("crates/*/src/**/tests/**", "crates/a/b/src/tests/c.rs", 0), "a star is one folder");
    assert!(matches("**/*_tests.rs", "a/b/batch_tests.rs", 1) && !matches("**/*_tests.rs", "a/b/tests.rs", 0));
    assert!(matches("**/tests.rs", "a/tests.rs", 1) && !matches("**/tests.rs", "a/mytests.rs", 0));
}

#[test]
fn each_filter_follows_the_rules_of_codeql_and_none_is_listed_twice() {
    let filters = paths_ignore();
    assert!(filters.len() >= 8, "{filters:?}");
    assert_eq!(filters.iter().collect::<BTreeSet<_>>().len(), filters.len(), "a filter listed twice: {filters:?}");
    for filter in &filters {
        // GitHub's rules (customizing an advanced setup): `? + [ ] !` are matched literally, so one is a mistake here; `**` stands alone between
        // slashes or at an end, and does not share a name with other characters; a single `*` may.
        assert!(!filter.contains(['?', '+', '[', ']', '!']), "`{filter}`: a character that CodeQL matches literally");
        for (i, part) in filter.split('/').enumerate() {
            assert!(!part.contains("**") || part == "**", "`{filter}`: `**` shares a name with other characters");
            assert!(!part.is_empty(), "`{filter}`: an empty segment (`{i}`)");
        }
        assert!(!filter.starts_with('/') && !filter.ends_with('/'), "`{filter}`");
    }
}

/// Whether a file is test or fuzz code by where it is and what it is called, as the project's conventions have it (AGENTS.md: "Tests may unwrap and
/// panic"; `docs/architecture.md`: the fuzz crates, `testkit` and `testkit-base`), independently of the filters.
fn is_test_code(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let (name, folders) = parts.split_last().expect("a path has a name");
    TREES.iter().any(|tree| path.starts_with(tree))
        || folders.iter().any(|f| matches!(*f, "tests" | "fuzz" | "proptest-regressions"))
        || *name == "tests.rs"
        || name.ends_with("_tests.rs")
        || path.starts_with("crates/testkit/")
        || path.starts_with("crates/testkit-base/")
}

#[test]
fn the_filters_skip_every_test_and_fuzz_source_and_no_shipped_file() {
    let filters = paths_ignore();
    let files = tracked_files();
    let ignored = |file: &str, min: usize| filters.iter().any(|f| matches(f, file, min));
    let (mut tests, mut shipped) = (0, 0);
    for file in &files {
        if is_test_code(file) {
            // The least a reading of `**` ignores must still cover every source of test code.
            if file.ends_with(".rs") {
                tests += 1;
                assert!(ignored(file, 1), "`{file}` is test code and no filter skips it");
            }
        } else {
            shipped += 1;
            // The most a reading ignores must still leave every other file of the repository, the shipped code above all, to be scanned.
            assert!(!ignored(file, 0), "`{file}` is not test code and a filter skips it");
        }
    }
    assert!(tests > 300 && shipped > 1000, "the repository's files were not seen: {tests} tests, {shipped} others");
    // The shipped code the scan is for is there to be scanned.
    for scanned in [
        "crates/engine/src/lib.rs",
        "apps/diacraft/src/main.rs",
        "xtask/src/main.rs",
        "apps/diacraft-web/loader.js",
        "site/download.js",
        ".github/workflows/ci.yml",
    ] {
        assert!(files.iter().any(|f| f == scanned) && !ignored(scanned, 0), "{scanned}");
    }
}

#[test]
fn each_filter_still_names_a_file_of_the_repository() {
    let files = tracked_files();
    for filter in paths_ignore() {
        // A test tree with no file yet: its filter names nothing until the first test moves there, and must name one from then on.
        let empty_tree = TREES.iter().any(|tree| filter == format!("{tree}**") && !files.iter().any(|f| f.starts_with(tree)));
        assert!(empty_tree || files.iter().any(|f| matches(&filter, f, 0)), "the filter `{filter}` names no file of the repository");
    }
}

/// Every file of the three root test trees is test code that a filter skips, however a reading of `**` goes. A file of the same name elsewhere is not.
#[test]
fn the_files_of_the_three_test_trees_are_skipped() {
    let filters = paths_ignore();
    for path in [
        "unit-tests/crates/a/src/b/tests.rs",
        "unit-tests/crates/a/src/b/topic.rs",
        "unit-tests/xtask/src/a/topic.rs",
        "integration-tests/crates/a/it/main.rs",
        "integration-tests/crates/a/it/canon/align.rs",
        "integration-tests/crates/a/proptest-regressions/canon/align.txt",
        "kani-tests/crates/a/src/lib/kani_proofs.rs",
        "kani-tests/crates/a/src/zipdir/kani_k1.rs",
    ] {
        assert!(is_test_code(path), "{path}");
        assert!(filters.iter().any(|f| matches(f, path, 1)), "`{path}` is in a test tree and no filter skips it");
    }
    for path in ["crates/a/src/b/topic.rs", "crates/a/integration-tests/b.rs"] {
        assert!(!filters.iter().any(|f| matches(f, path, 0)), "`{path}` is not in a tree and a filter skips it");
    }
}

/// `rel` in the folder `folder`, with `.` and `..` worked out; `None` when it climbs above the root.
fn resolve(folder: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
    for part in rel.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// The test sources that their own paths do not tell: a file that `#[cfg(test)]` or `#[cfg(kani)]` loads by `#[path]`, wherever it is, and every
/// Rust file of the folder of each `[[test]]` and `[[bench]]` target of a manifest. (A module that is declared by its name beside its source is
/// scanned, as the configuration says.) Also how many manifests and `#[path]` declarations were read.
fn declared_test_files(files: &[String], text_of: impl Fn(&str) -> String) -> (BTreeSet<String>, usize, usize) {
    let mut found = BTreeSet::new();
    let (mut manifests, mut declarations) = (0, 0);
    for file in files {
        if file.ends_with(".rs") {
            for module in test_modules(file, &text_of(file)).into_iter().filter(|m| m.by_path) {
                declarations += 1;
                found.insert(module.file);
            }
        } else if file == "Cargo.toml" || file.ends_with("/Cargo.toml") {
            manifests += 1;
            let folder = file.rsplit_once('/').map_or("", |(folder, _)| folder);
            let table: toml::Table = toml::from_str(&text_of(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            let targets = ["test", "bench"].iter().filter_map(|key| table.get(*key)?.as_array()).flatten();
            for target in targets.filter_map(|t| t.get("path")?.as_str()) {
                let root = resolve(folder, target).unwrap_or_else(|| panic!("{file}: the target path {target} leaves the repository"));
                let below = root.rsplit_once('/').map_or(String::new(), |(dir, _)| format!("{dir}/"));
                found.extend(files.iter().filter(|f| f.ends_with(".rs") && f.starts_with(&below)).cloned());
                found.insert(root);
            }
        }
    }
    (found, manifests, declarations)
}

/// The test sources of `found` that no filter skips.
fn unskipped<'a>(found: &'a BTreeSet<String>, filters: &[String]) -> Vec<&'a String> {
    found.iter().filter(|file| !filters.iter().any(|f| matches(f, file, 1))).collect()
}

/// A test file in a place that no filter covers fails: here one that a `#[path]` under `#[cfg(test)]` loads from a tree of its own, and the files of
/// a `[[test]]` target outside the folders the filters name. A file the same declarations load from a tree the filters skip is not reported.
#[test]
fn a_test_file_in_a_place_that_no_filter_covers_is_reported() {
    let lib = concat!(
        "#[cfg(test)]\n#[path = \"../../../bench-tests/a.rs\"]\nmod a;\n",
        "#[cfg(test)]\n#[path = \"../../../unit-tests/crates/a/src/lib/tests.rs\"]\nmod tests;\n",
    );
    let manifest = "[package]\nname = \"a\"\n\n[[test]]\nname = \"it\"\npath = \"../../elsewhere/crates/a/it/main.rs\"\n";
    let files: Vec<String> = [
        "crates/a/Cargo.toml",
        "crates/a/src/lib.rs",
        "bench-tests/a.rs",
        "unit-tests/crates/a/src/lib/tests.rs",
        "elsewhere/crates/a/it/main.rs",
        "elsewhere/crates/a/it/more.rs",
    ]
    .iter()
    .map(|f| (*f).to_owned())
    .collect();
    let text_of = |file: &str| match file {
        "crates/a/Cargo.toml" => manifest.to_owned(),
        "crates/a/src/lib.rs" => lib.to_owned(),
        _ => String::new(),
    };
    let (found, manifests, declarations) = declared_test_files(&files, text_of);
    assert_eq!((manifests, declarations), (1, 2));
    assert_eq!(unskipped(&found, &paths_ignore()), ["bench-tests/a.rs", "elsewhere/crates/a/it/main.rs", "elsewhere/crates/a/it/more.rs"]);
}

/// The same over the repository: every test source that a declaration or a manifest names is skipped.
#[test]
fn every_test_file_that_a_declaration_or_a_manifest_names_is_skipped() {
    let files = tracked_files();
    let (found, manifests, declarations) = declared_test_files(&files, read);
    assert!(manifests >= 40 && declarations >= 2, "the manifests and `#[path]` declarations were not read: {manifests}, {declarations}");
    assert!(unskipped(&found, &paths_ignore()).is_empty(), "test files that no filter skips: {:?}", unskipped(&found, &paths_ignore()));
}

/// Whether the filters skip `path`, a file under a crate's `src` folder, for its name: `tests.rs`, `*_tests.rs`, or any file in a folder `tests`.
/// (A file of the root test trees is skipped for its tree.)
fn skipped_by_name(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let Some(below) = parts.iter().position(|p| *p == "src").and_then(|src| parts.get(src + 1..)) else { return false };
    let Some((name, folders)) = below.split_last() else { return false };
    !TREES.iter().any(|tree| path.starts_with(tree)) && (folders.contains(&"tests") || *name == "tests.rs" || name.ends_with("_tests.rs"))
}

/// The Rust files that the filters skip and that a test build or a `cargo kani` build alone may compile: those of the unit and Kani trees, and
/// those under a crate's `src` skipped for their name. Returns each that does not hold to that, with why, and how many `#[path]` declarations under
/// `#[cfg(test)]` or `#[cfg(kani)]` load a file of those trees. A module of a file that only a test or Kani build compiles is such a file too.
fn not_loaded_by_test_builds_only(files: &[String], text_of: impl Fn(&str) -> String) -> (BTreeMap<String, String>, usize) {
    let rust: Vec<(&str, String)> = files.iter().filter(|f| f.ends_with(".rs")).map(|f| (f.as_str(), text_of(f))).collect();
    let present: BTreeSet<&str> = rust.iter().map(|(file, _)| *file).collect();
    // A file that a `#[path]` names keeps its modules beside it.
    let by_path: BTreeSet<String> =
        rust.iter().flat_map(|(file, text)| declarations(file, text, false)).filter(|d| d.by_path).flat_map(|d| d.files).collect();
    // The declarations of each file that is there: who declares it, and whether only a test or Kani build compiles it, and by `#[path]`.
    let mut declared: BTreeMap<String, Vec<(&str, bool, bool)>> = BTreeMap::new();
    for (file, text) in &rust {
        for declaration in declarations(file, text, by_path.contains(*file)) {
            for target in declaration.files.into_iter().filter(|t| present.contains(t.as_str())) {
                declared.entry(target).or_default().push((*file, declaration.test_only, declaration.by_path));
            }
        }
    }
    // What a shipped build compiles: the files that nothing declares, outside the test trees, and every module they declare with no gate.
    let mut plain: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (target, by) in &declared {
        for (declarer, _, _) in by.iter().filter(|(_, test_only, _)| !test_only) {
            plain.entry(*declarer).or_default().push(target);
        }
    }
    let mut shipped: BTreeSet<&str> =
        present.iter().copied().filter(|f| !declared.contains_key(*f) && !TREES.iter().any(|tree| f.starts_with(tree))).collect();
    let mut todo: Vec<&str> = shipped.iter().copied().collect();
    while let Some(file) = todo.pop() {
        for target in plain.get(file).into_iter().flatten() {
            if shipped.insert(*target) {
                todo.push(*target);
            }
        }
    }
    let in_a_tree = |file: &str| MODULE_TREES.iter().any(|tree| file.starts_with(tree));
    let mut problems = BTreeMap::new();
    for file in present.iter().copied().filter(|f| in_a_tree(f) || skipped_by_name(f)) {
        let Some(by) = declared.get(file) else {
            problems.insert(file.to_owned(), "no `mod` declaration loads it".to_owned());
            continue;
        };
        if let Some((declarer, _, _)) = by.iter().find(|(declarer, test_only, _)| !test_only && shipped.contains(declarer)) {
            problems.insert(file.to_owned(), format!("`{declarer}` declares it with no `#[cfg(test)]` or `#[cfg(kani)]`"));
        }
    }
    let gated = declared.iter().filter(|(file, _)| in_a_tree(file)).flat_map(|(_, by)| by).filter(|(_, test_only, path)| *test_only && *path);
    (problems, gated.count())
}

/// A file of the unit or Kani trees, or one that the filters skip by its name, is reported when no declaration loads it, and when a shipped file
/// declares it with no `#[cfg(test)]` or `#[cfg(kani)]`: the filters would hide shipped code from the scan. One that a test or Kani build alone
/// loads, directly or through a module of such a file, is not.
#[test]
fn a_skipped_file_that_a_test_build_does_not_load_alone_is_reported() {
    let lib = concat!(
        "#[cfg(test)]\n#[path = \"../../../unit-tests/crates/a/src/lib/tests.rs\"]\nmod tests;\n",
        "#[cfg(all(test, target_os = \"linux\"))]\n#[path = \"../../../unit-tests/crates/a/src/lib/linux_tests.rs\"]\nmod linux_tests;\n",
        "#[cfg(any(test, feature = \"x\"))]\n#[path = \"../../../unit-tests/crates/a/src/lib/either_tests.rs\"]\nmod either_tests;\n",
        "#[path = \"../../../unit-tests/crates/a/src/lib/open_tests.rs\"]\nmod open_tests;\n",
        "#[cfg(kani)]\n#[path = \"../../../kani-tests/crates/a/src/lib/kani_proofs.rs\"]\nmod kani_proofs;\n",
        "#[cfg(test)]\nmod checked_tests;\n",
        "mod hidden_tests;\n",
    );
    let files: Vec<String> = [
        "crates/a/src/lib.rs",
        "crates/a/src/checked_tests.rs",
        "crates/a/src/hidden_tests.rs",
        "crates/a/src/orphan_tests.rs",
        "unit-tests/crates/a/src/lib/tests.rs",
        "unit-tests/crates/a/src/lib/helpers.rs",
        "unit-tests/crates/a/src/lib/linux_tests.rs",
        "unit-tests/crates/a/src/lib/either_tests.rs",
        "unit-tests/crates/a/src/lib/open_tests.rs",
        "unit-tests/crates/a/src/lib/stray.rs",
        "kani-tests/crates/a/src/lib/kani_proofs.rs",
        "kani-tests/crates/a/src/lib/stray.rs",
    ]
    .iter()
    .map(|f| (*f).to_owned())
    .collect();
    let text_of = |file: &str| match file {
        "crates/a/src/lib.rs" => lib.to_owned(),
        "unit-tests/crates/a/src/lib/tests.rs" => "mod helpers;\n".to_owned(),
        _ => String::new(),
    };
    let (problems, gated) = not_loaded_by_test_builds_only(&files, text_of);
    assert_eq!(
        problems.keys().collect::<Vec<_>>(),
        [
            "crates/a/src/hidden_tests.rs",
            "crates/a/src/orphan_tests.rs",
            "kani-tests/crates/a/src/lib/stray.rs",
            "unit-tests/crates/a/src/lib/either_tests.rs",
            "unit-tests/crates/a/src/lib/open_tests.rs",
            "unit-tests/crates/a/src/lib/stray.rs",
        ],
        "{problems:?}"
    );
    assert_eq!(problems["unit-tests/crates/a/src/lib/stray.rs"], "no `mod` declaration loads it");
    assert_eq!(problems["crates/a/src/hidden_tests.rs"], "`crates/a/src/lib.rs` declares it with no `#[cfg(test)]` or `#[cfg(kani)]`");
    assert_eq!(gated, 3, "the `#[path]` declarations under a test or Kani gate");
}

/// The same over the repository: the files that the filters skip are compiled by no shipped build.
#[test]
fn a_test_module_skipped_by_its_name_is_declared_under_cfg_test() {
    let (problems, gated) = not_loaded_by_test_builds_only(&tracked_files(), read);
    // The floor on the declarations found, just under their count: a scan that lost them would hold over nothing.
    assert!(gated >= 1300, "the `#[path]` declarations of the unit and Kani trees were not read: {gated}");
    assert!(problems.is_empty(), "files that the filters skip and a shipped build may compile: {problems:#?}");
}

#[test]
fn the_names_that_skip_a_file_of_a_source_folder() {
    for path in ["crates/a/src/b/tests.rs", "crates/a/src/b/batch_tests.rs", "apps/a/src/oracle/tests/names.rs", "crates/a/src/tests.rs"] {
        assert!(skipped_by_name(path), "{path}");
    }
    // An integration test is no module of the source, and a file of a test tree is skipped for its tree.
    for path in ["crates/a/tests/it/x.rs", "crates/a/src/lib.rs", "crates/a/src/testsuite.rs", "unit-tests/crates/a/src/b/tests.rs"] {
        assert!(!skipped_by_name(path), "{path}");
    }
}
