//! Finding the Kani harnesses by the module declarations of the sources, reaching every harness file, and listing them without Kani.

use std::collections::BTreeMap;

use xtask::code::kani::{Harnessed, Request, find_harnesses, listing, markdown_table, parse_request};

const DECLARED: &str = "#[cfg(kani)]\nmod kani_proofs;\n";
const PROOF: &str = "#[kani::proof]\nfn a_law() {}\n";

/// The crates the finder finds in a repository of files held in memory.
fn find(files: &[(&str, &str)]) -> Result<Vec<Harnessed>, String> {
    let held: BTreeMap<&str, &str> = files.iter().copied().collect();
    let names: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    find_harnesses(&names, |path| held.get(path).map(|text| (*text).to_owned()).ok_or_else(|| format!("{path}: no text")))
}

fn harnessed(dir: &str, proofs: usize) -> Harnessed {
    Harnessed { dir: dir.to_owned(), proofs }
}

#[test]
fn a_crate_whose_only_harnesses_sit_nested_in_a_subfolder_is_found() {
    let found = find(&[
        ("crates/a/src/lib.rs", "mod a;\n"),
        ("crates/a/src/a.rs", "mod b;\n"),
        ("crates/a/src/a/b.rs", DECLARED),
        ("crates/a/src/a/b/kani_proofs.rs", PROOF),
    ]);
    assert_eq!(found, Ok(vec![harnessed("crates/a", 1)]));
}

#[test]
fn a_crate_whose_harnesses_sit_only_under_kani_tests_is_found_by_its_path_attribute() {
    let source = "#[cfg(kani)]\n#[path = \"../../../../kani-tests/crates/a/src/draw/beside/kani_proofs.rs\"]\nmod kani_proofs;\n";
    let found = find(&[
        ("crates/a/src/lib.rs", "mod draw;\n"),
        ("crates/a/src/draw.rs", "mod beside;\n"),
        ("crates/a/src/draw/beside.rs", source),
        ("kani-tests/crates/a/src/draw/beside/kani_proofs.rs", "#[kani::proof]\nfn one() {}\n#[kani::proof]\nfn two() {}\n"),
    ]);
    assert_eq!(found, Ok(vec![harnessed("crates/a", 2)]));
}

/// A binary crate has no `lib.rs`: its `main.rs` declares the harness file, and `xtask` and `apps/diacraft-cli` do so today.
#[test]
fn a_binary_crate_declares_its_harnesses_in_its_main_rs() {
    let found = find(&[("apps/bin/src/main.rs", DECLARED), ("apps/bin/src/kani_proofs.rs", PROOF)]);
    assert_eq!(found, Ok(vec![harnessed("apps/bin", 1)]));
}

#[test]
fn the_attributes_of_a_declaration_may_come_in_any_order_with_others_between() {
    let path = "#[path = \"../../../kani-tests/crates/a/src/lib/kani_proofs.rs\"]";
    for attributes in [
        format!("#[cfg(kani)]\n{path}\n"),
        format!("{path}\n#[cfg(kani)]\n"),
        format!("#[cfg(kani)]\n#[allow(dead_code, reason = \"none\")]\n/// Words.\n{path}\n"),
    ] {
        for visibility in ["", "pub ", "pub(crate) "] {
            let source = format!("{attributes}{visibility}mod kani_proofs;\n");
            let found = find(&[("crates/a/src/lib.rs", &source), ("kani-tests/crates/a/src/lib/kani_proofs.rs", PROOF)]);
            assert_eq!(found, Ok(vec![harnessed("crates/a", 1)]), "{source}");
        }
    }
}

#[test]
fn a_harness_file_that_nothing_declares_is_named() {
    for file in ["crates/a/src/draw/kani_proofs.rs", "kani-tests/crates/a/src/draw/kani_proofs.rs", "kani-tests/crates/a/src/draw/laws.rs"] {
        let err = find(&[("crates/a/src/lib.rs", "mod draw;\n"), ("crates/a/src/draw.rs", ""), (file, PROOF)]).unwrap_err();
        assert!(err.contains(file) && err.contains("no source file declares it"), "{err}");
        assert!(err.contains("#[cfg(kani)]") && err.contains("mod kani_proofs;"), "the fix is in the message: {err}");
    }
}

#[test]
fn a_harness_file_that_two_source_files_declare_is_named_with_both() {
    let second = "#[cfg(kani)]\n#[path = \"draw/kani_proofs.rs\"]\nmod also;\n";
    let err = find(&[
        ("crates/a/src/lib.rs", "mod draw;\nmod other;\n"),
        ("crates/a/src/draw.rs", DECLARED),
        ("crates/a/src/other.rs", second),
        ("crates/a/src/draw/kani_proofs.rs", PROOF),
    ])
    .unwrap_err();
    assert!(err.contains("crates/a/src/draw/kani_proofs.rs: declared 2 times"), "{err}");
    assert!(err.contains("crates/a/src/draw.rs") && err.contains("crates/a/src/other.rs"), "both are named: {err}");
}

#[test]
fn a_path_to_a_file_that_does_not_exist_is_named() {
    let source = "#[cfg(kani)]\n#[path = \"../../../kani-tests/crates/a/src/draw/kani_proofs.rs\"]\nmod kani_proofs;\n";
    let err = find(&[("crates/a/src/draw.rs", source)]).unwrap_err();
    assert!(err.starts_with("crates/a/src/draw.rs: ") && err.contains("kani-tests/crates/a/src/draw/kani_proofs.rs"), "{err}");
    assert!(err.contains("not a file of the repository"), "{err}");
    // Without `#[path]` the two places rustc looks in are named.
    let err = find(&[("crates/a/src/draw.rs", DECLARED)]).unwrap_err();
    assert!(err.contains("crates/a/src/draw/kani_proofs.rs or crates/a/src/draw/kani_proofs/mod.rs"), "{err}");
}

#[test]
fn a_path_that_leaves_the_repository_is_refused() {
    for path in ["../../../../kani-tests/a/kani_proofs.rs", "/etc/kani_proofs.rs", "..\\\\kani_proofs.rs"] {
        let source = format!("#[cfg(kani)]\n#[path = \"{path}\"]\nmod kani_proofs;\n");
        let err = find(&[("crates/a/src/lib.rs", &source)]).unwrap_err();
        assert!(err.contains("leaves the repository"), "{path}: {err}");
    }
}

#[test]
fn a_declaration_without_cfg_kani_is_named() {
    for declaration in ["mod kani_proofs;\n", "#[cfg(test)]\nmod kani_proofs;\n", "#[cfg(kani)]\nmod other;\nmod kani_proofs;\n"] {
        let err = find(&[("crates/a/src/lib.rs", declaration), ("crates/a/src/kani_proofs.rs", PROOF)]).unwrap_err();
        assert!(err.starts_with("crates/a/src/lib.rs: `mod kani_proofs` is not under `#[cfg(kani)]`"), "{declaration}: {err}");
    }
    // A module with its body in braces is a declaration too.
    let err = find(&[("crates/a/src/lib.rs", "mod kani_proofs { #[kani::proof] fn p() {} }\n")]).unwrap_err();
    assert!(err.contains("`mod kani_proofs` is not under `#[cfg(kani)]`"), "{err}");
}

#[test]
fn text_in_comments_and_literals_declares_nothing_and_proves_nothing() {
    let text = "// #[cfg(kani)] mod kani_proofs;\n/* #[kani::proof] */\nconst S: &str = \"#[cfg(kani)]\\nmod kani_proofs;\\n#[kani::proof]\";\n\
                const R: &str = r#\"\n#[kani::proof]\nfn p() {}\n\"#;\nconst C: char = '\"';\n";
    assert_eq!(find(&[("crates/a/src/lib.rs", text)]), Ok(vec![]));
}

/// The crates with a module of another name, or with an attribute in an ordinary file, hold harnesses that `cargo kani` proves.
#[test]
fn an_attribute_in_a_module_of_any_name_brings_its_crate_in() {
    let inline = "#[cfg(kani)]\nmod kani_proofs {\n    #[kani::proof]\n    fn p() {}\n}\n";
    let other = "#[cfg(kani)]\nmod bend_proofs {\n    #[kani::proof]\n    #[kani::unwind(3)]\n    fn p() {}\n}\n";
    let bare = "#[cfg_attr(kani, kani::proof)]\nfn p() {}\n";
    let found = find(&[("crates/a/src/x.rs", inline), ("crates/b/src/x.rs", other), ("crates/c/src/x.rs", bare)]);
    assert_eq!(found, Ok(vec![harnessed("crates/a", 1), harnessed("crates/b", 1), harnessed("crates/c", 1)]));
}

#[test]
fn a_harness_file_of_another_name_counts_and_must_be_declared() {
    let declared = find(&[("crates/a/src/emf.rs", "#[cfg(kani)]\nmod kani_k3;\n"), ("crates/a/src/emf/kani_k3.rs", PROOF)]);
    assert_eq!(declared, Ok(vec![harnessed("crates/a", 1)]));
    let err = find(&[("crates/a/src/emf.rs", ""), ("crates/a/src/emf/kani_k3.rs", PROOF)]).unwrap_err();
    assert!(err.contains("crates/a/src/emf/kani_k3.rs: no source file declares it"), "{err}");
}

/// A module inside an inline module looks under that module's folder, and `#[cfg(kani)]` on the outer one holds it.
#[test]
fn a_declaration_inside_an_inline_module_is_looked_for_below_it() {
    let source = "#[cfg(kani)]\nmod inner {\n    mod kani_proofs;\n}\n";
    let found = find(&[("crates/a/src/x.rs", source), ("crates/a/src/x/inner/kani_proofs.rs", PROOF)]);
    assert_eq!(found, Ok(vec![harnessed("crates/a", 1)]));
    let found = find(&[("crates/a/src/lib.rs", source), ("crates/a/src/inner/kani_proofs.rs", PROOF)]);
    assert_eq!(found, Ok(vec![harnessed("crates/a", 1)]));
}

#[test]
fn a_source_file_that_cannot_be_read_fails_the_search() {
    let names = vec!["crates/a/src/lib.rs".to_owned()];
    let err = find_harnesses(&names, |path| Err(format!("{path}: stream did not contain valid UTF-8"))).unwrap_err();
    assert_eq!(err, "crates/a/src/lib.rs: stream did not contain valid UTF-8");
}

/// The repository itself. The floors are below what the search found when they were set, so that a search that loses files fails here.
#[test]
fn the_repository_has_its_harnesses_and_every_harness_file_is_reached() {
    let root = xtask::root();
    let files = xtask::repo_files(&root).unwrap();
    let found = find_harnesses(&files, |p| std::fs::read_to_string(root.join(p)).map_err(|e| format!("{p}: {e}"))).unwrap();
    let crates: Vec<&str> = found.iter().map(|one| one.dir.as_str()).collect();
    for expected in ["apps/diacraft-cli", "crates/calc", "crates/engine", "crates/geom", "crates/units", "xtask"] {
        assert!(crates.contains(&expected), "{expected} has no harness: {crates:?}");
    }
    assert!(crates.len() >= 35, "crates with harnesses: {crates:?}");
    let proofs: usize = found.iter().map(|one| one.proofs).sum();
    assert!(proofs >= 800, "`#[kani::proof]` attributes found: {proofs}");
}

#[test]
fn list_is_the_request_that_proves_nothing() {
    assert_eq!(parse_request(&["--list"]), Ok(Request::List));
    assert_eq!(parse_request(&[]), Ok(Request::Prove(4)));
    assert_eq!(parse_request(&["-j", "2"]), Ok(Request::Prove(2)));
    let err = parse_request(&["--list", "-j", "2"]).unwrap_err();
    assert!(err.contains("usage: cargo xtask kani") && err.contains("--list"), "{err}");
}

#[test]
fn the_listing_has_a_line_for_each_crate_and_the_total() {
    assert_eq!(
        listing(&[harnessed("crates/a", 2), harnessed("xtask", 4)]),
        "crates/a: 2\nxtask: 4\nkani: 6 `#[kani::proof]` attributes in 2 crates (a macro that writes one makes a harness for each use, so Kani may \
         list more)"
    );
}

#[test]
fn the_list_request_has_markdown_and_table_file_modes() {
    assert_eq!(parse_request(&["--list", "--markdown"]), Ok(Request::ListMarkdown));
    assert_eq!(parse_request(&["--list", "--write-table", "docs/proofs.md"]), Ok(Request::WriteTable("docs/proofs.md".into())));
    assert_eq!(parse_request(&["--list", "--check-table", "docs/proofs.md"]), Ok(Request::CheckTable("docs/proofs.md".into())));
    assert_eq!(parse_request(&["--list", "--write"]), Ok(Request::WritePage));
    assert_eq!(parse_request(&["--list", "--check"]), Ok(Request::CheckPage));
    for bad in [
        &["--list", "--write-table"][..],
        &["--list", "--check-table"],
        &["--list", "--markdown", "x"],
        &["--markdown"],
        &["--list", "--write", "x"],
        &["--write"],
    ] {
        let err = parse_request(bad).unwrap_err();
        assert!(err.contains("usage: cargo xtask kani"), "{bad:?}: {err}");
    }
}

#[test]
fn markdown_table_has_a_sorted_row_for_each_crate_and_a_total_row() {
    assert_eq!(
        markdown_table(&[harnessed("xtask", 4), harnessed("crates/a", 2)]),
        "| Crate | Harnesses |\n| --- | ---: |\n| crates/a | 2 |\n| xtask | 4 |\n| **Total** | **6** |"
    );
}

#[test]
fn the_markdown_table_totals_match_the_plain_listing() {
    let root = xtask::root();
    let files = xtask::repo_files(&root).unwrap();
    let found = find_harnesses(&files, |p| std::fs::read_to_string(root.join(p)).map_err(|e| format!("{p}: {e}"))).unwrap();
    let plain = listing(&found);
    let table = markdown_table(&found);
    let last = plain.lines().last().unwrap();
    let total = last.strip_prefix("kani: ").unwrap().split_whitespace().next().unwrap();
    assert!(last.contains(&format!("in {} crates", found.len())), "{last}");
    let total_row = format!("| **Total** | **{total}** |");
    assert_eq!(table.lines().last(), Some(total_row.as_str()));
    for one in &found {
        let row = format!("| {} | {} |", one.dir, one.proofs);
        assert!(table.lines().any(|line| line == row), "{row} missing from:\n{table}");
    }
    assert_eq!(table.lines().count(), found.len() + 3, "header, separator, one row per crate, total:\n{table}");
}
