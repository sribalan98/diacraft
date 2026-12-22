//! `cargo xtask docs`, the style part: each rule on small made-up pages, the pages the list holds back, and today's tree.
//!
//! Made-up ids are built from two halves (`concat!`), neither of them an id by itself, so that the public export, which takes
//! ids out of test strings, keeps the inputs as written here.

use xtask::pages::docs_check::cli;
use xtask::pages::docs_check::style::held_back::HeldBack;
use xtask::pages::docs_check::style::kind::{Kind, Limits, is_named, kind_of};
use xtask::pages::docs_check::style::rules::{Finding, Rule, page_findings};
use xtask::pages::docs_check::style::{HELD_BACK_LIST, check_pages, floor_problems, generated_problems, held_back_list, markdown_pages};

const TABLE: &str = include_str!("docs_style.tsv");

fn rows_for(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn kind(name: &str) -> Kind {
    match name {
        "Plain" => Kind::Plain,
        "HelpTopic" => Kind::HelpTopic,
        "Reference" => Kind::Reference,
        "Status" => Kind::Status,
        "Contributor" => Kind::Contributor,
        "Rules" => Kind::Rules,
        "Record" => Kind::Record,
        "LowLevel" => Kind::LowLevel,
        other => panic!("unknown kind {other:?}"),
    }
}

/// A sentence of `words` words.
fn sentence(words: usize) -> String {
    format!("Word{}.", " word".repeat(words - 1))
}

/// Sentences of ten words, `words` words in all (a multiple of ten).
fn prose(words: usize) -> String {
    vec![sentence(10); words / 10].join(" ")
}

fn rules(path: &str, text: &str) -> Vec<Rule> {
    page_findings(path, text).into_iter().map(|f| f.rule).collect()
}

fn of_rule(path: &str, text: &str, rule: Rule) -> Vec<Finding> {
    page_findings(path, text).into_iter().filter(|f| f.rule == rule).collect()
}

/// Rows of the held-back list for `paths`, each with a reason.
fn held(paths: &[&str]) -> Vec<HeldBack> {
    paths.iter().map(|path| HeldBack { path: (*path).to_string(), reason: "a reason".to_string() }).collect()
}

/// A tree with one page over the sentence limit of its kind on each of two pages.
fn two_long_pages() -> (crate::TempDir, [String; 2]) {
    let dir = crate::TempDir::new("docs-style-listed");
    dir.write("README.md", &format!("# Title\n\n{}\n", sentence(31)));
    dir.write("docs/cli.md", &format!("{}\n", sentence(41)));
    (dir, ["README.md".to_string(), "docs/cli.md".to_string()])
}

#[test]
fn every_kind_has_its_pages() {
    let rows = rows_for("pages", 39);
    let pages: Vec<(&str, Kind)> = rows.iter().map(|row| (row.get("path"), kind(row.get("kind")))).collect();
    for (path, kind) in &pages {
        assert_eq!(kind_of(path), *kind, "{path}");
    }
    for kind in Kind::ALL {
        assert!(pages.iter().any(|&(_, k)| k == kind), "no page of {kind:?}");
    }
}

#[test]
fn the_limits_are_those_of_the_style_guide() {
    for row in rows_for("limits", 8) {
        let kind = kind(row.get("kind"));
        let want = Limits {
            sentence: usize::try_from(row.i64("sentence")).unwrap(),
            block: usize::try_from(row.i64("block")).unwrap(),
            cell: usize::try_from(row.i64("cell")).unwrap(),
        };
        assert_eq!(kind.limits(), want, "{kind:?}");
    }
}

/// A new page of `docs/` gets a kind of its own, not the fallback's.
#[test]
fn every_page_of_docs_has_a_row_of_its_own() {
    let pages = markdown_pages(&xtask::root()).unwrap();
    let docs: Vec<&String> = pages.iter().filter(|p| p.strip_prefix("docs/").is_some_and(|r| !r.contains('/'))).collect();
    assert!(docs.len() >= 20, "{}", docs.len());
    for page in docs {
        assert!(is_named(page), "{page}: add its kind to xtask/src/pages/docs_check/style/kind.rs");
    }
}

#[test]
fn a_sentence_over_the_limit_of_its_kind_is_reported() {
    for row in rows_for("sentence_limit", 3) {
        let (path, limit) = (row.get("path"), usize::try_from(row.i64("limit")).unwrap());
        assert!(of_rule(path, &sentence(limit), Rule::Sentence).is_empty(), "{path}");
        let found = of_rule(path, &format!("# Title\n\n{}\n", sentence(limit + 1)), Rule::Sentence);
        assert_eq!(found.len(), 1, "{path}: {found:?}");
        assert_eq!(found[0].line, 3, "{path}");
        assert_eq!(found[0].detail, format!("sentence of {} words (limit {limit})", limit + 1), "{path}");
    }
}

#[test]
fn a_paragraph_a_list_item_and_a_quote_over_the_limit_are_reported() {
    for row in rows_for("paragraph_limit", 4) {
        let (path, limit) = (row.get("path"), usize::try_from(row.i64("limit")).unwrap());
        assert!(rules(path, &prose(limit)).is_empty(), "{path}");
        for lead in ["", "- ", "1. ", "> "] {
            let found = page_findings(path, &format!("# Title\n\n{lead}{}\n", prose(limit + 10)));
            assert_eq!(found.iter().map(|f| (f.line, f.rule)).collect::<Vec<_>>(), [(3, Rule::Paragraph)], "{path} {lead:?}");
        }
    }
    let item = page_findings("README.md", &format!("- {}", prose(70)));
    assert_eq!(item[0].detail, "list item of 70 words (limit 60)");
}

#[test]
fn a_blank_line_ends_a_block_and_code_comments_and_front_matter_are_no_text() {
    let half = prose(40);
    assert!(rules("README.md", &format!("{half}\n\n{half}\n")).is_empty());
    assert_eq!(rules("README.md", &format!("{half}\n{half}\n")), [Rule::Paragraph]);
    // A line that goes on a list item is part of it.
    assert_eq!(rules("README.md", &format!("- {half}\n  {half}\n")), [Rule::Paragraph]);
    let long = prose(100);
    for hidden in [format!("```\n{long}\n```"), format!("~~~text\n{long}\n~~~"), format!("<!--\n{long}\n-->")] {
        assert!(rules("README.md", &hidden).is_empty(), "{hidden}");
    }
    assert!(rules("help/topics/a/b.md", &format!("---\nsummary: {long}\n---\n\ntext\n")).is_empty());
}

#[test]
fn links_images_and_tags_are_no_words() {
    let linked = format!("[word](docs/a/very/long/address-of-many-parts.md) {}", sentence(29));
    assert!(rules("README.md", &linked).is_empty());
    assert!(rules("README.md", &format!("![{0}]({0}.png)", prose(100))).is_empty());
    assert!(rules("README.md", &format!("<p align=\"center\" data-a=\"{}\">\n", "a b ".repeat(80))).is_empty());
}

#[test]
fn a_table_cell_over_the_limit_is_reported_with_more_room_for_evidence() {
    let table = |header: &str, words: usize| format!("| Feature | {header} |\n|---|---|\n| one | {} |\n", prose(words));
    let found = page_findings("README.md", &table("Notes", 30));
    assert_eq!(found.iter().map(|f| (f.line, f.rule)).collect::<Vec<_>>(), [(3, Rule::Cell)], "{found:?}");
    assert_eq!(found[0].detail, "table cell of 30 words (limit 25)");
    // A status page gives an evidence column 80 words, the others 40.
    assert!(rules("docs/parity-evidence.md", &table("Evidence", 80)).is_empty());
    assert_eq!(rules("docs/parity-evidence.md", &table("Evidence", 90)), [Rule::Cell]);
    assert_eq!(rules("docs/parity-evidence.md", &table("Notes", 50)), [Rule::Cell]);
    assert_eq!(rules("README.md", &table("Evidence", 30)), [Rule::Cell]);
}

#[test]
fn sentences_end_before_a_capital_a_digit_or_a_code_name() {
    let twenty = sentence(20);
    for next in ["Word", "3 words", "file.open", "diacraft-cli", "--flag"] {
        let text = format!("{twenty} {next}{}.", " word".repeat(18));
        assert!(of_rule("README.md", &text, Rule::Sentence).is_empty(), "{next}");
    }
    for end in ["!", "?"] {
        let text = format!("{}{end} {twenty}", "Word".to_string() + &" word".repeat(19));
        assert!(of_rule("README.md", &text, Rule::Sentence).is_empty(), "{end}");
    }
    // A dot of an abbreviation, a version or a lower-case word ends nothing.
    for joint in ["e.g. Word", "i.e. Word", "etc. Word", "vs. Word", "No. 5", "0.2.8 Word", "word. and"] {
        let text = format!("{} {joint} {}.", "Word".to_string() + &" word".repeat(19), "word ".repeat(14).trim_end());
        assert_eq!(of_rule("README.md", &text, Rule::Sentence).len(), 1, "{joint}: {text}");
    }
}

#[test]
fn an_internal_id_on_a_plain_reference_or_status_page_is_reported() {
    let ids =
        [concat!("FEAT", ".X"), concat!("M2", ".4"), concat!("NATIVE", ".ODGOUT-2b"), concat!("P", "240"), concat!("CM-PROT", "-21"), "1a2b3c4d"];
    for id in ids {
        for text in [format!("See {id}."), format!("## The {id} part"), format!("| a |\n|---|\n| {id} |")] {
            for path in ["README.md", "help/topics/a/b.md", "docs/cli.md", "docs/gaps.md"] {
                let found = of_rule(path, &text, Rule::Id);
                assert_eq!(found.len(), 1, "{path}: {text}: {found:?}");
                assert_eq!(found[0].detail, format!("`{id}` is an internal id"), "{path}");
            }
            for path in ["docs/development.md", "docs/provenance.md", "docs/architecture.md", "AGENTS.md"] {
                assert!(of_rule(path, &text, Rule::Id).is_empty(), "{path}: {text}");
            }
        }
    }
    let ruled = format!("A ruling {} holds, and {}.", concat!("P", "21"), concat!("P", "99"));
    assert_eq!(of_rule("README.md", &ruled, Rule::Id).len(), 2);
}

#[test]
fn a_spec_rule_id_is_an_internal_id_on_the_same_pages() {
    let ids = [
        concat!("FILL", "-R4"),
        concat!("PLACE", "-E1"),
        concat!("AUTOALIGN", "-6"),
        concat!("_MARKER", "-R5"),
        concat!("X_CELL", "-R12a"),
        concat!("SHAPE-GLUE", "-1"),
    ];
    for id in ids {
        let text = format!("The rule holds ({id}), and `{id}` says so.");
        for path in ["README.md", "help/topics/a/b.md", "docs/cli.md", "docs/gaps.md"] {
            let found = of_rule(path, &text, Rule::Id);
            assert_eq!(found.len(), 2, "{path}: {text}: {found:?}");
            assert_eq!(found[0].detail, format!("`{id}` is an internal id"), "{path}");
        }
        for path in ["docs/development.md", "docs/architecture.md"] {
            assert!(of_rule(path, &text, Rule::Id).is_empty(), "{path}: {text}");
        }
    }
}

#[test]
fn a_file_name_is_no_id() {
    for text in [
        "THIRD-PARTY-LICENSES-WEB.txt",
        "THIRD-PARTY-LICENSES.txt",
        "SHA256SUMS.txt",
        "README.md",
        "LICENSE.MIT",
        "NAMES.iter",
        "Drawing.vsdx",
        "UTF-8",
        "SHA-256",
        "CRC-32",
        "FNV-1a",
        "MIT-0",
        "ECMA-376",
        "BSD-3-Clause",
        "MPL-2.0",
        "PDF-1.7",
        "x86-64",
        "A-4",
        "page-A4-2",
        "SHEET.1",
        concat!("ISO", "-8601-1"),
        concat!("RUSTSEC", "-2026-0649"),
        concat!("CVE", "-2026-12345"),
        "X.Y.Z",
        "550e8400-e29b-41d4-a716-446655440000",
        "#1a2b3c4d",
        "abcdefgh",
        "1234567",
        "P1 and P2",
    ] {
        assert!(of_rule("README.md", &format!("Read {text} first."), Rule::Id).is_empty(), "{text}");
    }
}

#[test]
fn a_history_heading_is_reported() {
    for title in ["Progress log", "Revision history", "7. Revision history", "History", "Changelog", "Change log"] {
        for path in ["ROADMAP.md", "docs/architecture.md"] {
            let found = of_rule(path, &format!("# Title\n\n## {title}\n"), Rule::HistoryHeading);
            assert_eq!(found.len(), 1, "{path}: {title}");
            assert_eq!(found[0].line, 3);
        }
        assert!(of_rule("help/topics/generated/whats-new.md", &format!("## {title}\n"), Rule::HistoryHeading).is_empty());
    }
    for title in ["The log", "Undo history", "History pane", "Log in"] {
        assert!(of_rule("ROADMAP.md", &format!("## {title}\n"), Rule::HistoryHeading).is_empty(), "{title}");
    }
}

#[test]
fn a_table_of_dated_rows_is_reported_once() {
    let log = "| Date | Entry |\n|---|---|\n| 2026-12-13 | a |\n| **2026-12-12** | b |\n";
    let found = of_rule("ROADMAP.md", log, Rule::DatedRows);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line, 3);
    assert!(found[0].detail.starts_with("a table with 2 rows"), "{}", found[0].detail);
    assert_eq!(of_rule("docs/architecture.md", log, Rule::DatedRows).len(), 1);
    // A date in a later column, a fenced table and the release notes are no log.
    for text in ["| Page | Read |\n|---|---|\n| a | 2026-12-13 |\n".to_string(), format!("```\n{log}```\n")] {
        assert!(of_rule("ROADMAP.md", &text, Rule::DatedRows).is_empty(), "{text}");
    }
    assert!(of_rule("help/topics/generated/whats-new.md", log, Rule::DatedRows).is_empty());
}

#[test]
fn a_line_that_starts_since_a_version_is_reported_outside_low_level_pages() {
    for path in ["README.md", "docs/cli.md", "docs/development.md", "AGENTS.md"] {
        let found = of_rule(path, "# T\n\n- Since 0.2.5, files open.\n", Rule::SinceLine);
        assert_eq!(found.len(), 1, "{path}");
        assert_eq!(found[0].line, 3);
    }
    for path in ["docs/architecture.md", "help/topics/generated/whats-new.md"] {
        assert!(of_rule(path, "Since 0.2.5, files open.", Rule::SinceLine).is_empty(), "{path}");
    }
    assert!(of_rule("README.md", "Since then, files open. A thing since 0.2 works.", Rule::SinceLine).is_empty());
}

#[test]
fn time_words_fail_reference_status_and_low_level_text() {
    let text = "The page now holds this. It no longer does that. Nothing is built yet.";
    for path in ["docs/cli.md", "docs/gaps.md", "docs/architecture.md"] {
        let found = of_rule(path, text, Rule::TimeWord);
        let details: Vec<&str> = found.iter().map(|f| f.detail.as_str()).collect();
        assert_eq!(details, ["`now` goes stale", "`yet` goes stale", "`no longer` goes stale"], "{path}");
    }
    for path in ["README.md", "docs/development.md", "help/topics/a/b.md", "AGENTS.md"] {
        assert!(of_rule(path, text, Rule::TimeWord).is_empty(), "{path}");
    }
    let named = "Run `file.new` or `--new` in a new-window, a renew and the news. Currently, this is so.";
    let found = of_rule("docs/cli.md", named, Rule::TimeWord);
    assert_eq!(found.iter().map(|f| f.detail.as_str()).collect::<Vec<_>>(), ["`currently` goes stale"]);
}

#[test]
fn a_parenthesis_inside_a_parenthesis_fails_plain_pages() {
    let nested = "Do this (a thing (or two)) here.";
    for path in ["README.md", "help/topics/a/b.md"] {
        assert_eq!(of_rule(path, nested, Rule::Nesting).len(), 1, "{path}");
    }
    assert!(of_rule("docs/cli.md", nested, Rule::Nesting).is_empty());
    for fine in ["One (here) and two (there).", "Call `f(g(x))` (once).", "A list: 1) one (first) and 2) two."] {
        assert!(of_rule("README.md", fine, Rule::Nesting).is_empty(), "{fine}");
    }
}

#[test]
fn the_first_paragraph_of_a_crate_readme_is_for_people() {
    let text = format!("# Name\n\n{0}\n\n{0}\n", sentence(31));
    let found = of_rule("crates/a/README.md", &text, Rule::Sentence);
    assert_eq!(found.iter().map(|f| f.line).collect::<Vec<_>>(), [3], "{found:?}");
    assert!(of_rule("docs/architecture.md", &text, Rule::Sentence).is_empty());
}

#[test]
fn a_page_in_no_list_with_a_finding_fails() {
    let (dir, pages) = two_long_pages();
    let report = check_pages(dir.path(), &pages, &[]);
    assert_eq!(
        report.errors(),
        ["README.md:3: sentence: sentence of 31 words (limit 30)", "docs/cli.md:1: sentence: sentence of 41 words (limit 40)"]
    );
    // The findings are errors, not warnings.
    let warnings = report.warnings();
    assert!(!warnings.contains("README.md") && !warnings.contains("docs/cli.md"), "{warnings}");
}

#[test]
fn a_listed_page_warns() {
    let (dir, pages) = two_long_pages();
    let report = check_pages(dir.path(), &pages, &held(&["README.md"]));
    assert_eq!(report.errors(), ["docs/cli.md:1: sentence: sentence of 41 words (limit 40)"]);
    let warnings = report.warnings();
    assert!(warnings.contains("README.md [plain]: 1 (sentence 1)"), "{warnings}");
    assert!(warnings.contains("plain: 1 pages, 1 with findings: sentence 1"), "{warnings}");
    assert!(!warnings.contains("docs/cli.md ["), "{warnings}");

    let report = check_pages(dir.path(), &pages, &held(&["README.md", "docs/cli.md"]));
    assert!(report.errors().is_empty(), "{:?}", report.errors());
    let warnings = report.warnings();
    assert!(warnings.contains("docs/cli.md [reference]: 1 (sentence 1)"), "{warnings}");
}

#[test]
fn a_listed_page_without_a_finding_fails() {
    let dir = crate::TempDir::new("docs-style-clean-row");
    dir.write("README.md", "text\n");
    dir.write("notes/a.md", "text\n");
    dir.write("notes/b.md", &format!("{}\n", sentence(41)));
    let pages = ["README.md", "notes/a.md", "notes/b.md"].map(String::from);
    let clean = format!("{HELD_BACK_LIST}: `README.md` has no finding left, so take its row out");
    assert_eq!(check_pages(dir.path(), &pages, &held(&["README.md", "notes/"])).errors(), [clean]);
    // A folder row is spent when no page it covers has a finding.
    dir.write("notes/b.md", "text\n");
    let spent = format!("{HELD_BACK_LIST}: `notes/` has no finding left, so take its row out");
    assert_eq!(check_pages(dir.path(), &pages, &held(&["notes/"])).errors(), [spent]);
}

#[test]
fn a_listed_page_that_is_gone_is_an_error() {
    let dir = crate::TempDir::new("docs-style-gone");
    dir.write("README.md", "text\n");
    let report = check_pages(dir.path(), &["README.md".to_string()], &held(&["docs/gone.md", "gone/"]));
    let gone = [
        format!("{HELD_BACK_LIST}: `docs/gone.md` is no Markdown page of this tree"),
        format!("{HELD_BACK_LIST}: `gone/` holds no Markdown page of this tree"),
    ];
    assert_eq!(report.errors(), gone);
}

#[test]
fn a_folder_row_covers_every_page_below_it_but_a_readme() {
    let folder = &held(&["notes/"])[0];
    for page in ["notes/a.md", "notes/deep/b.md"] {
        assert!(folder.covers(page), "{page}");
    }
    for page in ["notes", "notesx/a.md", "a/notes/b.md", "notes/README.md", "notes/deep/README.md"] {
        assert!(!folder.covers(page), "{page}");
    }
    // A row that names a page covers that page alone, a README.md among them.
    let page = &held(&["notes/README.md"])[0];
    assert!(page.covers("notes/README.md") && !page.covers("notes/a.md") && !page.covers("x/notes/README.md"));
}

#[test]
fn a_page_that_cannot_be_read_fails_listed_or_not() {
    let dir = crate::TempDir::new("docs-style-latin1");
    dir.write_bytes("docs/cli.md", b"caf\xe9\n");
    for rows in [held(&[]), held(&["docs/cli.md"])] {
        let report = check_pages(dir.path(), &["docs/cli.md".to_string()], &rows);
        let errors = report.errors();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("docs/cli.md:0: unreadable: cannot read"), "{errors:?}");
    }
}

#[test]
fn the_errors_of_a_page_are_capped() {
    let dir = crate::TempDir::new("docs-style-many");
    dir.write("README.md", &format!("See {}.\n\n", concat!("M2", ".4")).repeat(205));
    let report = check_pages(dir.path(), &["README.md".to_string()], &[]);
    let errors = report.errors();
    assert_eq!(errors.len(), 201);
    assert_eq!(errors[200], "README.md: and 5 more");
}

#[test]
fn a_run_that_reads_too_few_pages_fails() {
    assert_eq!(floor_problems(&[]).len(), 3);
    let mut pages: Vec<String> = (0..100).map(|i| format!("help/topics/a/{i}.md")).collect();
    pages.extend((0..20).map(|i| format!("docs/{i}.md")));
    pages.extend((0..30).map(|i| format!("docs/sub/{i}.md")));
    assert!(floor_problems(&pages).is_empty(), "{:?}", floor_problems(&pages));
    // Pages below `docs/` are not pages of `docs/`.
    pages.retain(|p| p != "docs/0.md");
    let found = floor_problems(&pages);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[1].contains("19 pages in docs/"), "{found:?}");
}

/// A table whose one row breaks the limits of a low-level page: a cell of 90 words, which is one sentence.
fn rows() -> String {
    format!("| Id | Parameters |\n| --- | --- |\n| `a.b` | {} |\n", sentence(90))
}

#[test]
fn a_generated_block_is_no_text_and_the_text_after_it_is() {
    let path = "docs/commands/file.md";
    let block = format!("# File commands\n\n<!-- generated: commands file -->\n{}<!-- end generated -->\n", rows());
    assert!(rules(path, &block).is_empty(), "{:?}", rules(path, &block));
    // The same rows outside the markers break the limits.
    assert_eq!(rules(path, &format!("# File commands\n\n{}", rows())), [Rule::Sentence, Rule::Cell]);
    // The text after the end marker is read.
    let after = format!("{block}\n{}\n", sentence(41));
    assert_eq!(of_rule(path, &after, Rule::Sentence).iter().map(|f| f.line).collect::<Vec<_>>(), [9]);
    // A marker in a code fence is text of the fence and opens no block.
    let fenced = format!("```\n<!-- generated: commands file -->\n```\n\n{}\n", sentence(41));
    assert_eq!(rules(path, &fenced), [Rule::Sentence]);
}

#[test]
fn a_page_in_no_list_passes_with_a_generated_block_that_breaks_the_rules() {
    let dir = crate::TempDir::new("docs-style-generated");
    dir.write("docs/commands/file.md", &format!("# File commands\n\n<!-- generated: commands file -->\n{}<!-- end generated -->\n", rows()));
    dir.write("docs/commands/page.md", &format!("# Page commands\n\n{}", rows()));
    let pages = ["docs/commands/file.md".to_string(), "docs/commands/page.md".to_string()];
    let errors = check_pages(dir.path(), &pages, &[]).errors();
    assert_eq!(
        errors,
        ["docs/commands/page.md:5: sentence: sentence of 90 words (limit 40)", "docs/commands/page.md:5: cell: table cell of 90 words (limit 80)"]
    );
}

#[test]
fn an_unclosed_generated_marker_fails_listed_or_not() {
    let text = format!("# File commands\n\n<!-- generated: commands file -->\n{}\n", sentence(41));
    assert_eq!(rules("docs/commands/file.md", &text), [Rule::Unclosed]);
    let dir = crate::TempDir::new("docs-style-unclosed");
    dir.write("docs/commands/file.md", &text);
    for rows in [held(&[]), held(&["docs/commands/file.md"])] {
        let errors = check_pages(dir.path(), &["docs/commands/file.md".to_string()], &rows).errors();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("docs/commands/file.md:3: unclosed generated block: "), "{errors:?}");
    }
}

#[test]
fn the_skip_of_generated_blocks_has_a_floor() {
    let dir = crate::TempDir::new("docs-style-generated-floor");
    // A page with nothing outside its generated block, and one with its title outside.
    dir.write("docs/commands/file.md", "<!-- generated: commands file -->\n| a |\n<!-- end generated -->\n");
    dir.write("docs/commands/page.md", "# Page commands\n\n<!-- generated: commands page -->\n| a |\n<!-- end generated -->\n");
    let pages = ["docs/commands/file.md".to_string(), "docs/commands/page.md".to_string()];
    let found = generated_problems(&check_pages(dir.path(), &pages, &[]));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].contains("2 pages") && found[0].contains("19"), "{found:?}");
    assert!(found[1].starts_with("docs/commands/file.md: "), "{found:?}");
}

#[test]
fn the_held_back_list_is_a_path_and_a_reason_on_each_line() {
    let dir = crate::TempDir::new("docs-style-list");
    assert!(held_back_list(dir.path()).unwrap_err().starts_with(HELD_BACK_LIST));
    dir.write(HELD_BACK_LIST, "# a comment\n\n docs/a.md \tOne reason. \nnotes/\tAnother.\n");
    let rows: Vec<(String, String)> = held_back_list(dir.path()).unwrap().into_iter().map(|r| (r.path, r.reason)).collect();
    let want = [("docs/a.md", "One reason."), ("notes/", "Another.")].map(|(path, reason)| (path.to_string(), reason.to_string()));
    assert_eq!(rows, want);
}

#[test]
fn a_row_without_a_reason_fails() {
    let dir = crate::TempDir::new("docs-style-no-reason");
    dir.write(HELD_BACK_LIST, "docs/a.md\ndocs/b.md\t\ndocs/c.md\t \n\tA reason with no path.\ndocs/d.md\tFine.\n");
    let error = held_back_list(dir.path()).unwrap_err();
    let lines: Vec<&str> = error.lines().map(str::trim).collect();
    assert_eq!(lines.len(), 4, "{error}");
    for (line, number) in lines.iter().zip(1..) {
        assert!(line.starts_with(&format!("{HELD_BACK_LIST}: line {number}: ")), "{error}");
        assert!(line.ends_with("is no row: a path, a tab and a reason"), "{error}");
    }
}

/// A parity checklist of `rows` plain rows, and one more named `Type a new formula`.
fn checklist(rows: usize) -> String {
    let plain: String = (0..rows).map(|i| format!("| Document | Feature {i} | P1 | D |\n")).collect();
    format!(
        "# Parity checklist\n\n<!-- SUMMARY -->\n\n## Rows\n\n| Area | Feature | Priority | Status |\n|---|---|---|---|\n{plain}| Document | Type a new formula | P1 | D |\n"
    )
}

#[test]
fn a_feature_cell_of_the_parity_pages_may_hold_a_time_word_of_a_checklist_name() {
    let dir = crate::TempDir::new("docs-style-feature-names");
    dir.write("docs/parity-checklist.md", &checklist(1_000));
    let evidence = "| Feature | Priority | Score | Evidence |\n|---|---|---|---|\n| Type a new formula | P1 | D | Done. |\n\
        | Make a new formula | P1 | D | Done. |\n| Formula | P1 | D | Type a new formula |\n";
    dir.write("docs/parity-evidence.md", evidence);
    dir.write("docs/gaps.md", "| Feature | Notes |\n|---|---|\n| Type a new formula | a |\n");
    let pages = ["docs/parity-checklist.md", "docs/parity-evidence.md", "docs/gaps.md"].map(String::from);
    let errors = check_pages(dir.path(), &pages, &[]).errors();
    // Only a checklist name, word for word in a Feature cell of the two parity pages, keeps its time word: another name, the
    // name in another column and the name on another page fail.
    assert_eq!(
        errors,
        [
            "docs/parity-evidence.md:4: time word: `new` goes stale",
            "docs/parity-evidence.md:5: time word: `new` goes stale",
            "docs/gaps.md:3: time word: `new` goes stale"
        ]
    );
}

#[test]
fn the_feature_names_the_check_reads_have_a_floor() {
    let dir = crate::TempDir::new("docs-style-feature-floor");
    dir.write("docs/parity-checklist.md", &checklist(3));
    let pages = ["docs/parity-checklist.md".to_string()];
    // The page is listed, so that its time word warns and only the floor fails.
    let errors = check_pages(dir.path(), &pages, &held(&["docs/parity-checklist.md"])).errors();
    assert_eq!(errors, ["docs/parity-checklist.md: the style check read 4 feature names, fewer than the 900 the checklist holds"]);
    // A checklist that does not read is an error too, and lets no time word through.
    dir.write(
        "docs/parity-checklist.md",
        "# Parity checklist\n\n| Area | Feature | Priority | Status |\n|---|---|---|---|\n| A | Type a new formula | P1 | D |\n",
    );
    let errors = check_pages(dir.path(), &pages, &[]).errors();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].contains("<!-- SUMMARY -->"), "{errors:?}");
    assert_eq!(errors[1], "docs/parity-checklist.md:5: time word: `new` goes stale");
}

/// Today's tree passes: the check reads it all, and only a page the list holds back may have a finding.
#[test]
fn todays_tree_passes() {
    let root = xtask::root();
    let pages = markdown_pages(&root).unwrap();
    assert!(floor_problems(&pages).is_empty(), "{:?}", floor_problems(&pages));
    let report = check_pages(&root, &pages, &held_back_list(&root).unwrap());
    assert!(generated_problems(&report).is_empty(), "{:?}", generated_problems(&report));
    let errors = report.errors();
    assert!(errors.is_empty(), "{errors:#?}");
    cli(&root).unwrap();
}

/// `cargo xtask docs` holds `docs/proofs.md` to the scan of the Kani harnesses too.
#[test]
fn the_docs_check_holds_the_proofs_page_to_the_harness_scan() {
    let repo = crate::git_repo("docs-proofs-page");
    repo.write("docs/proofs.md", "# Proofs\n\n<!-- generated: proofs -->\n<!-- end generated -->\n");
    let err = cli(repo.path()).unwrap_err();
    assert!(err.contains("docs/proofs.md") && err.contains("Kani harnesses"), "{err}");
}
