//! `cargo xtask icons`: the offline importer that turns the pinned outline icons of `assets/icons/` into editable master data. The tests run the
//! program itself (`--root` names a folder holding a pinned list and its files) and the repository's own list, which is the check that the committed
//! data is what the importer makes.
//!
//! The fixtures are hand-written SVG: no file of the icon set is copied here.

use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::{Command, Output};
use xtask::generators::icons::filled;
use xtask::generators::icons::svg::{self, Pt, Seg};

use crate::TempDir;

const SET: &str = "assets/icons/demo";
const OUTPUT: &str = "crates/demo/src/demo_icons.rs";
const LICENSE: &str = "MIT License\n\nCopyright (c) 2026 Demo Author\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software.\n";

/// The opening tag every fixture icon wears: an outline drawn with a round stroke on a 24 by 24 view box.
const OPEN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#;

/// Where a list with examples writes them, and the name of their slice.
const EXAMPLES: &str = "crates/demo/tests/demo_examples.rs";
const TABLE: &str = include_str!("icons.tsv");

// ---- filled sets ----------------------------------------------------------------------------------------------------------

const FILLED_SET: &str = "assets/icons/shapes";
const FILLED_OUTPUT: &str = "crates/demo/src/shapes_icons.rs";
const APACHE: &str = "Apache License\nVersion 2.0, January 2004\n\nCopyright 2026 Demo Authors\n";
const BLUE: &str = "#326ce5";

fn rows_for(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn svg(category: &str, body: &str) -> String {
    format!("<!--\ncategory: {category}\n-->\n{OPEN}\n{body}\n</svg>\n")
}

/// Two subpaths in one path, relative commands, an arc and a closed shape.
fn sub_paths() -> String {
    svg("Demo", r#"<path d="M3 12h1m8 -9v1M8 8l4 4 4 -4z" /><path d="M4 6a8 3 0 1 0 16 0a8 3 0 1 0 -16 0" />"#)
}

/// Cubic and quadratic curves, with their smooth forms.
fn curves() -> String {
    svg("Demo", r#"<path d="M6 18c-2.5 0 -4 -2 -4 -4.5S4.1 9 6.7 9s4 1 4 4Q14 12 16 15T20 18" />"#)
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// A root folder holding the list and the files given as `(name, text)`, every digest the real one.
fn root_with(tag: &str, icons: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new(tag);
    let root = dir.path();
    std::fs::create_dir_all(root.join(SET).join("outline")).unwrap();
    std::fs::create_dir_all(root.join(OUTPUT).parent().unwrap()).unwrap();
    std::fs::write(root.join(SET).join("LICENSE"), LICENSE).unwrap();
    let mut manifest = format!(
        "[set]\nid = \"demo\"\nname = \"Demo Icons\"\nstyle = \"outline\"\nrepository = \"https://example.invalid/demo\"\nrelease = \"v1.0.0\"\ncommit = \"{}\"\nlicense = \"MIT\"\nlicense_file = \"LICENSE\"\nlicense_sha256 = \"{}\"\noutput = \"{OUTPUT}\"\nconstant = \"DEMO\"\nsize_in = 1.0\n",
        "0123456789abcdef0123456789abcdef01234567",
        hex(LICENSE.as_bytes())
    );
    for (name, text) in icons {
        std::fs::write(root.join(SET).join("outline").join(format!("{name}.svg")), text).unwrap();
        manifest.push_str(&format!(
            "\n[[icon]]\nid = \"demo.{name}\"\nname = \"{name}\"\nfile = \"outline/{name}.svg\"\nsha256 = \"{}\"\n",
            hex(text.as_bytes())
        ));
    }
    std::fs::write(root.join(SET).join("manifest.toml"), manifest).unwrap();
    dir
}

fn xtask(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask")).arg("icons").args(args).arg("--root").arg(root).output().unwrap()
}

fn said(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

/// Runs the import on `root` and requires it to fail with words that hold `needle`, and to leave no output.
#[track_caller]
fn assert_refused(root: &TempDir, needle: &str) {
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success(), "accepted: {}", said(&out));
    assert!(said(&out).contains(needle), "expected `{needle}` in: {}", said(&out));
    assert!(!root.path().join(OUTPUT).exists(), "a failed import wrote its output");
}

#[test]
fn the_help_names_the_filled_sets_too() {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask")).arg("--help").output().unwrap();
    let help = said(&out);
    assert!(help.contains("outline"), "{help}");
    assert!(help.contains("filled"), "the help names only outline sets: {help}");
}

#[test]
fn the_committed_icon_examples_are_what_the_importer_makes() {
    let repo = xtask::root();
    let out = Command::new(env!("CARGO_BIN_EXE_xtask")).args(["icons", "--check"]).current_dir(&repo).output().unwrap();
    assert!(out.status.success(), "{}", said(&out));
}

#[test]
fn an_import_writes_geometry_data_and_a_second_run_writes_the_same_bytes() {
    let root = root_with("icons-ok", &[("subs", &sub_paths()), ("curves", &curves())]);
    let first = xtask(root.path(), &[]);
    assert!(first.status.success(), "{}", said(&first));
    let made = std::fs::read_to_string(root.path().join(OUTPUT)).unwrap();
    assert!(made.contains("pub static DEMO: [&IconDef; 2] = [\n    &SUBS,\n    &CURVES,\n];"), "{made}");
    assert!(made.contains("id: \"demo.subs\"") && made.contains("id: \"demo.curves\""), "{made}");
    assert!(made.contains("IconSeg::Cubic(") && made.contains("IconSeg::Quad(") && made.contains("IconSeg::Line("), "{made}");
    // Subpaths stay apart: `subs` has three runs (two of the first path, the closed triangle's, and the ellipse's of the second path).
    let subs = made.split("id: \"demo.subs\"").nth(1).unwrap().split("IconDef {").next().unwrap();
    assert_eq!(subs.matches("IconPath {").count(), 4, "{subs}");
    let again = xtask(root.path(), &[]);
    assert!(again.status.success(), "{}", said(&again));
    assert_eq!(std::fs::read_to_string(root.path().join(OUTPUT)).unwrap(), made, "a second run changed the bytes");
    let check = xtask(root.path(), &["--check"]);
    assert!(check.status.success(), "{}", said(&check));
    std::fs::write(root.path().join(OUTPUT), made.replace("demo.subs", "demo.sub")).unwrap();
    let stale = xtask(root.path(), &["--check"]);
    assert!(!stale.status.success() && said(&stale).contains("out of date"), "{}", said(&stale));
}

#[cfg(unix)]
#[test]
fn an_existing_output_that_is_a_link_is_not_read_and_is_replaced() {
    let root = root_with("icons-output-link", &[("subs", &sub_paths())]);
    let first = xtask(root.path(), &[]);
    assert!(first.status.success(), "{}", said(&first));
    let output = root.path().join(OUTPUT);
    let target = root.path().join("elsewhere.rs");
    std::fs::rename(&output, &target).unwrap();
    std::os::unix::fs::symlink(&target, &output).unwrap();
    let again = xtask(root.path(), &[]);
    assert!(again.status.success(), "{}", said(&again));
    assert!(!std::fs::symlink_metadata(&output).unwrap().file_type().is_symlink(), "the existing output link was followed");
}

#[cfg(unix)]
#[test]
fn a_folder_inside_the_root_that_is_a_link_is_not_read() {
    let root = root_with("icons-input-link", &[("subs", &sub_paths())]);
    let hidden = root.path().join("hidden-icons");
    std::fs::rename(root.path().join(SET).join("outline"), &hidden).unwrap();
    std::os::unix::fs::symlink(&hidden, root.path().join(SET).join("outline")).unwrap();
    assert_refused(&root, "link");
}

#[test]
fn two_sets_that_write_the_same_output_path_by_another_spelling_are_refused() {
    let root = root_with("icons-same-output", &[("subs", &sub_paths())]);
    let demo = root.path().join(SET);
    let other = root.path().join("assets/icons/other");
    std::fs::create_dir_all(other.join("outline")).unwrap();
    std::fs::copy(demo.join("LICENSE"), other.join("LICENSE")).unwrap();
    std::fs::copy(demo.join("outline/subs.svg"), other.join("outline/subs.svg")).unwrap();
    let manifest = std::fs::read_to_string(demo.join("manifest.toml"))
        .unwrap()
        .replace("id = \"demo\"", "id = \"other\"")
        .replace("id = \"demo.subs\"", "id = \"other.subs\"")
        .replace("output = \"crates/demo/src/demo_icons.rs\"", "output = \"crates//demo/src/demo_icons.rs\"");
    std::fs::write(other.join("manifest.toml"), manifest).unwrap();
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success() && said(&out).contains("another set writes"), "{}", said(&out));
}

#[test]
fn an_examples_output_that_is_the_output_by_another_spelling_is_refused() {
    let root = root_with_examples("icons-same-examples-output", &[("subs", &sub_paths())], &["demo.subs"]);
    let manifest = root.path().join(SET).join("manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap().replace(EXAMPLES, "crates//demo/src/demo_icons.rs");
    std::fs::write(manifest, text).unwrap();
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success() && said(&out).contains("other than `output`"), "{}", said(&out));
}

#[test]
fn the_examples_may_sit_in_a_crates_tests_tree_and_nowhere_else() {
    let tree = "integration-tests/crates/demo/it/demo_examples.rs";
    let root = root_with_examples("icons-examples-tree", &[("subs", &sub_paths())], &["demo.subs"]);
    let manifest = root.path().join(SET).join("manifest.toml");
    let listed = std::fs::read_to_string(&manifest).unwrap().replace(EXAMPLES, tree);
    std::fs::write(&manifest, &listed).unwrap();
    let out = xtask(root.path(), &[]);
    assert!(out.status.success(), "{}", said(&out));
    assert!(std::fs::read_to_string(root.path().join(tree)).unwrap().contains("DEMO_EXAMPLES"), "the examples are written where the list says");
    std::fs::write(&manifest, listed.replace(tree, "integration-tests/demo_examples.rs")).unwrap();
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success() && said(&out).contains("`examples_output` must be"), "{}", said(&out));
}

#[cfg(unix)]
#[test]
fn a_planted_temporary_output_link_is_not_followed() {
    let root = root_with("icons-temp-link", &[("subs", &sub_paths())]);
    xtask::generators::icons::run(root.path(), &[]).unwrap();
    std::fs::remove_file(root.path().join(OUTPUT)).unwrap();
    let target = root.path().join("sentinel");
    std::fs::write(&target, b"keep me").unwrap();
    let temporary = root.path().join(format!("{OUTPUT}.tmp-{}", std::process::id()));
    std::os::unix::fs::symlink(&target, &temporary).unwrap();
    let error = xtask::generators::icons::run(root.path(), &[]).unwrap_err();
    assert!(error.contains("temporary"), "{error}");
    assert_eq!(std::fs::read(&target).unwrap(), b"keep me", "the planted link was followed");
}

#[test]
fn a_size_whose_master_measurements_round_to_zero_is_refused() {
    let root = root_with("icons-tiny-size", &[("subs", &sub_paths())]);
    let manifest = root.path().join(SET).join("manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap().replace("size_in = 1.0", "size_in = 0.000000000001");
    std::fs::write(manifest, text).unwrap();
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success() && said(&out).contains("cannot hold"), "{}", said(&out));
}

#[test]
fn a_view_box_that_makes_an_infinite_master_is_refused() {
    let open = OPEN.replace("0 0 24 24", "0 0 1e-310 10000").replace("stroke-width=\"2\"", "stroke-width=\"1e-310\"");
    let text = format!("<!--\ncategory: Demo\n-->\n{open}\n<path d=\"M0 0h0\"/>\n</svg>\n");
    let root = root_with("icons-tiny-view", &[("tiny", &text)]);
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success() && said(&out).contains("cannot hold"), "{}", said(&out));
}

#[test]
fn a_changed_input_digest_fails_and_keeps_the_output_of_the_last_import() {
    let root = root_with("icons-digest", &[("subs", &sub_paths()), ("curves", &curves())]);
    assert!(xtask(root.path(), &[]).status.success());
    let made = std::fs::read(root.path().join(OUTPUT)).unwrap();
    std::fs::write(root.path().join(SET).join("outline/curves.svg"), curves().replace("M6 18", "M6 17")).unwrap();
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success() && said(&out).contains("sha256"), "{}", said(&out));
    assert_eq!(std::fs::read(root.path().join(OUTPUT)).unwrap(), made, "the output changed");
}

#[test]
fn a_changed_licence_text_fails() {
    let root = root_with("icons-licence", &[("subs", &sub_paths())]);
    std::fs::write(root.path().join(SET).join("LICENSE"), "Something else").unwrap();
    assert_refused(&root, "sha256");
}

#[test]
fn unsupported_geometry_fails_before_anything_is_written() {
    for row in rows_for("geometry", 18) {
        let (name, body, needle) = (row.get("name"), row.get("input"), row.get("expected"));
        let root = root_with(&format!("icons-{name}"), &[("subs", &sub_paths()), (name, body)]);
        assert_refused(&root, needle);
    }
}

/// `root_with`, whose list also names `examples` to be written again to [`EXAMPLES`].
fn root_with_examples(tag: &str, icons: &[(&str, &str)], examples: &[&str]) -> TempDir {
    let dir = root_with(tag, icons);
    let manifest = dir.path().join(SET).join("manifest.toml");
    let ids: Vec<String> = examples.iter().map(|e| format!("\"{e}\"")).collect();
    let keys = format!("size_in = 1.0\nexamples = [{}]\nexamples_output = \"{EXAMPLES}\"\nexamples_constant = \"DEMO_EXAMPLES\"\n", ids.join(", "));
    let text = std::fs::read_to_string(&manifest).unwrap().replacen("size_in = 1.0\n", &keys, 1);
    std::fs::write(manifest, text).unwrap();
    dir
}

#[test]
fn the_published_data_holds_one_named_definition_for_each_file_and_the_examples_are_a_slice_of_their_own() {
    let root = root_with_examples(
        "icons-published",
        &[("subs", &sub_paths()), ("curves", &curves()), ("dice-5", &sub_paths().replace("M3 12", "M3 11"))],
        &["demo.curves"],
    );
    let first = xtask(root.path(), &[]);
    assert!(first.status.success(), "{}", said(&first));
    let published = std::fs::read_to_string(root.path().join(OUTPUT)).unwrap();
    // One definition for each file, named after it, and one list that refers to them: a stencil that shows an icon twice refers to the one definition.
    for row in rows_for("published_ids", 3) {
        let (name, id) = (row.get("name"), row.get("expected"));
        assert_eq!(published.matches(&format!("pub static {name}: IconDef = IconDef {{\n    id: \"{id}\",")).count(), 1, "{published}");
        assert_eq!(published.matches(&format!("id: \"{id}\"")).count(), 1, "{id} is defined once");
    }
    assert!(published.ends_with("pub static DEMO: [&IconDef; 3] = [\n    &SUBS,\n    &CURVES,\n    &DICE_5,\n];\n"), "{published}");
    let examples = std::fs::read_to_string(root.path().join(EXAMPLES)).unwrap();
    assert!(examples.contains("pub const DEMO_EXAMPLES: &[IconDef] = &[\n    IconDef {\n        id: \"demo.curves\","), "{examples}");
    assert!(!examples.contains("demo.subs") && !examples.contains("pub static"), "only the examples, as a slice: {examples}");
    // The example's definition is the published one, indented into the slice.
    let body = |text: &str| -> Vec<String> {
        let from = text.find("id: \"demo.curves\"").unwrap();
        let rest = &text[from..];
        let to = rest[1..].find("id: \"demo.").map_or(rest.len(), |at| at + 1);
        let drawn = |l: &&str| ["IconSeg::", "start:", "stroke:", "guid:"].iter().any(|k| l.contains(k));
        rest[..to].lines().filter(drawn).map(|l| l.trim().to_owned()).collect()
    };
    assert!(body(&published).len() > 3, "{published}");
    assert_eq!(body(&published), body(&examples));
    let again = xtask(root.path(), &[]);
    assert!(again.status.success(), "{}", said(&again));
    assert_eq!(std::fs::read_to_string(root.path().join(OUTPUT)).unwrap(), published, "a second run changed the data");
    assert_eq!(std::fs::read_to_string(root.path().join(EXAMPLES)).unwrap(), examples, "a second run changed the examples");
    assert!(xtask(root.path(), &["--check"]).status.success());
    std::fs::write(root.path().join(EXAMPLES), examples.replace("demo.curves", "demo.curve")).unwrap();
    let stale = xtask(root.path(), &["--check"]);
    assert!(!stale.status.success() && said(&stale).contains("out of date"), "{}", said(&stale));
}

#[test]
fn an_example_outside_the_list_examples_with_no_file_and_two_files_of_one_name_are_refused() {
    let outside = root_with_examples("icons-ex-outside", &[("subs", &sub_paths())], &["demo.nothing"]);
    assert_refused(&outside, "not in the list");
    assert!(!outside.path().join(EXAMPLES).exists());
    let alone = root_with("icons-ex-alone", &[("subs", &sub_paths())]);
    let manifest = alone.path().join(SET).join("manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap().replacen("size_in = 1.0\n", "size_in = 1.0\nexamples = [\"demo.subs\"]\n", 1);
    std::fs::write(&manifest, text).unwrap();
    assert_refused(&alone, "go together");
    let same = root_with_examples("icons-ex-same", &[("subs", &sub_paths())], &["demo.subs"]);
    let manifest = same.path().join(SET).join("manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap().replace(EXAMPLES, OUTPUT);
    std::fs::write(&manifest, text).unwrap();
    assert_refused(&same, "other than");
    // `1` and `icon-1` would both be `ICON_1` in the data.
    let clash = root_with("icons-clash", &[("1", &sub_paths()), ("icon-1", &curves())]);
    assert_refused(&clash, "would be named");
}

#[test]
fn a_file_name_that_would_be_named_only_by_underscores_is_refused() {
    let root = root_with("icons-underscore", &[("-", &sub_paths())]);
    assert_refused(&root, "Rust name");
}

#[test]
fn a_dot_filled_with_the_stroke_colour_is_read_as_its_outline_and_a_wider_fill_is_refused() {
    let dot = r#"<path d="M3 5h4"/><path d="M8 8.5a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0" fill="currentColor"/>"#;
    let outline = svg::parse(svg("Demo", dot).as_bytes()).unwrap();
    assert_eq!(outline.runs.len(), 2, "the dot is a run of its own");
    // The dot is its circle, half a unit across: what a round stroke two units wide covers whole.
    let xs: Vec<f64> = outline.runs[1].segs.iter().flat_map(points).map(|(x, _)| x).collect();
    let (low, high) = xs.iter().fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
    assert!((low - 8.0).abs() < 1e-6 && (high - 9.0).abs() < 1e-6, "{low} {high}");
    let root = root_with("icons-dot", &[("dot", &svg("Demo", dot))]);
    assert!(xtask(root.path(), &[]).status.success());
    // A fill the stroke does not cover is something an outline cannot say; a fill of another colour is not read at all.
    let wide = svg::parse(svg("Demo", r#"<path d="M3 3h6v6h-6z" fill="currentColor"/>"#).as_bytes()).unwrap_err();
    assert!(wide.contains("covers"), "{wide}");
    let wide_root = root_with("icons-widefill", &[("subs", &sub_paths()), ("wide", &svg("Demo", r#"<path d="M3 3h3v1" fill="currentColor"/>"#))]);
    assert_refused(&wide_root, "covers");
    let other = svg::parse(svg("Demo", r#"<path d="M8 8.5a.5 .5 0 1 0 1 0" fill="black"/>"#).as_bytes()).unwrap_err();
    assert!(other.contains("attribute"), "{other}");
    let twice = svg::parse(svg("Demo", r#"<path d="M8 8.5a.5 .5 0 1 0 1 0" fill="currentColor" stroke="red"/>"#).as_bytes()).unwrap_err();
    assert!(twice.contains("attribute"), "{twice}");
}

#[test]
fn a_brand_mark_and_a_file_outside_the_list_fail() {
    let by_category = root_with("icons-brandcat", &[("mark", &svg("Brand", r#"<path d="M1 1h2"/>"#))]);
    assert_refused(&by_category, "brand");
    let by_name = root_with("icons-brandname", &[("brand-demo", &sub_paths())]);
    assert_refused(&by_name, "brand");
    let unlisted = root_with("icons-unlisted", &[("subs", &sub_paths())]);
    std::fs::write(unlisted.path().join(SET).join("outline/extra.svg"), sub_paths()).unwrap();
    assert_refused(&unlisted, "not in the list");
}

#[test]
fn a_regular_file_in_the_sets_folder_counts_toward_the_set_limit() {
    let root = root_with("icons-root-files", &[("subs", &sub_paths())]);
    for n in 0..8 {
        std::fs::write(root.path().join("assets/icons").join(format!("note-{n}.txt")), "a file, not a set").unwrap();
    }
    assert_refused(&root, "too many");
}

#[test]
fn a_set_folder_whose_name_is_no_plain_word_is_refused() {
    // The folder's name goes into the first line of the generated file: a name that could say more there than where the list is stops the import.
    let root = root_with("icons-folder", &[("subs", &sub_paths())]);
    std::fs::rename(root.path().join(SET), root.path().join("assets/icons/demo set")).unwrap();
    assert_refused(&root, "set folder");
}

/// The inputs that are past a budget, and the word each refusal says.
fn over_budget_cases() -> Vec<(&'static str, String, &'static str)> {
    let many_runs: String = (0..200).map(|i| format!("M{} 1h1", i % 20)).collect();
    let many_rows: String = (0..2_000).map(|i| format!("L{} {}", i % 20, i % 19)).collect();
    vec![
        ("size", svg("Demo", &format!(r#"<path d="M1 1h2"/><!--{}-->"#, "x".repeat(20_000))), "too large"),
        ("runs", svg("Demo", &format!(r#"<path d="{many_runs}"/>"#)), "too many"),
        ("rows", svg("Demo", &format!(r#"<path d="M1 1{many_rows}"/>"#)), "too many"),
    ]
}

#[test]
fn over_budget_input_is_refused() {
    for (name, text, needle) in over_budget_cases() {
        let root = root_with(&format!("icons-{name}"), &[(name, &text)]);
        assert_refused(&root, needle);
    }
}

#[test]
#[ignore = "real time"]
fn over_budget_input_fails_quickly() {
    for (name, text, needle) in over_budget_cases() {
        let root = root_with(&format!("icons-{name}"), &[(name, &text)]);
        assert_refused(&root, needle);
    }
}

// --- the geometry the reader makes ------------------------------------------------------------------------------------------------------------------------

/// The runs of one `path` with the data `d`, read from a fixture icon.
fn runs(d: &str) -> Vec<svg::Run> {
    svg::parse(svg("Demo", &format!(r#"<path d="{d}"/>"#)).as_bytes()).unwrap_or_else(|e| panic!("{d}: {e}")).runs
}

/// A share of the 24 by 24 view box as its units, y down.
fn units(p: Pt) -> (f64, f64) {
    (p.x * 24.0, (1.0 - p.y) * 24.0)
}

#[track_caller]
fn close(got: (f64, f64), want: (f64, f64)) {
    assert!((got.0 - want.0).abs() < 1.0e-6 && (got.1 - want.1).abs() < 1.0e-6, "got {got:?}, want {want:?}");
}

/// The segment's points in view units, its end last.
fn points(seg: &Seg) -> Vec<(f64, f64)> {
    match *seg {
        Seg::Line(p) => vec![units(p)],
        Seg::Quad(a, p) => vec![units(a), units(p)],
        Seg::Cubic(a, b, p) => vec![units(a), units(b), units(p)],
    }
}

#[test]
fn relative_commands_and_the_pairs_after_a_moveto_are_lines_and_a_close_goes_back() {
    let made = runs("M2 2 4 2 l0 4 h-2 v-4z");
    assert_eq!(made.len(), 1);
    close(units(made[0].start), (2.0, 2.0));
    let ends: Vec<_> = made[0].segs.iter().map(|s| *points(s).last().unwrap()).collect();
    let want = [(4.0, 2.0), (4.0, 6.0), (2.0, 6.0), (2.0, 2.0)];
    assert_eq!(ends.len(), want.len(), "no row is added when the pen is back at the start: {ends:?}");
    for (got, want) in ends.iter().zip(want) {
        close(*got, want);
    }
}

#[test]
fn a_close_away_from_the_start_draws_the_line_back_and_a_command_after_it_starts_there() {
    let made = runs("M2 2h4v4z l1 1");
    assert_eq!(made.len(), 2);
    assert_eq!(made[0].segs.len(), 3);
    close(*points(&made[0].segs[2]).last().unwrap(), (2.0, 2.0));
    close(units(made[1].start), (2.0, 2.0));
    close(points(&made[1].segs[0])[0], (3.0, 3.0));
}

#[test]
fn smooth_curves_reflect_the_control_point_of_the_curve_before_and_of_nothing_else() {
    let made = runs("M0 12C0 8 4 8 4 12S8 16 8 12Q10 8 12 12T16 12L16 13S18 13 18 14T20 15");
    let segs = &made[0].segs;
    close(points(&segs[1])[0], (4.0, 16.0));
    close(points(&segs[3])[0], (14.0, 16.0));
    // After a line there is no control point to reflect: it is the pen.
    close(points(&segs[5])[0], (16.0, 13.0));
    close(points(&segs[6])[0], (18.0, 14.0));
}

/// Points along a segment from `from`, in view units.
fn along(from: (f64, f64), seg: &Seg) -> Vec<(f64, f64)> {
    let Seg::Cubic(..) = seg else { panic!("an arc is made of cubic curves") };
    let [a, b, p] = points(seg)[..] else { panic!("a cubic has three points") };
    (0..=32)
        .map(|i| {
            let t = f64::from(i) / 32.0;
            let u = 1.0 - t;
            let at = |p0: f64, p1: f64, p2: f64, p3: f64| u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3;
            (at(from.0, a.0, b.0, p.0), at(from.1, a.1, b.1, p.1))
        })
        .collect()
}

/// Every point of the run satisfies `x`, within the error of a quarter-circle cubic.
#[track_caller]
fn on_curve(run: &svg::Run, value: impl Fn((f64, f64)) -> f64) {
    let mut from = units(run.start);
    for seg in &run.segs {
        for p in along(from, seg) {
            assert!((value(p) - 1.0).abs() < 6.0e-4, "{p:?} gives {}", value(p));
        }
        from = *points(seg).last().unwrap();
    }
}

#[test]
fn an_arc_is_cubic_curves_on_its_circle_and_ends_exactly_where_it_says() {
    let made = runs("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0");
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].segs.len(), 4, "two half turns of two quarter curves each");
    on_curve(&made[0], |(x, y)| ((x - 12.0).powi(2) + (y - 12.0).powi(2)) / 64.0);
    close(*points(&made[0].segs[1]).last().unwrap(), (20.0, 12.0));
    close(*points(&made[0].segs[3]).last().unwrap(), (4.0, 12.0));
}

#[test]
fn a_turned_ellipse_arc_and_radii_too_small_to_reach_follow_the_svg_rules() {
    // An ellipse of semi-axes 6 and 3 turned a quarter turn: x spans 3, y spans 6, from (12, 6) to (12, 18).
    let turned = runs("M12 6A6 3 90 0 1 12 18");
    on_curve(&turned[0], |(x, y)| (x - 12.0).powi(2) / 9.0 + (y - 12.0).powi(2) / 36.0);
    // Radii of 1 cannot reach 20 apart: they are scaled up to 10, a half circle.
    let scaled = runs("M2 12A1 1 0 0 1 22 12");
    on_curve(&scaled[0], |(x, y)| ((x - 12.0).powi(2) + (y - 12.0).powi(2)) / 100.0);
}

#[test]
fn the_flags_may_touch_what_follows_and_a_flat_or_empty_arc_is_a_line_or_nothing() {
    assert_eq!(runs("M4 12a8 8 0 01 16 0"), runs("M4 12 a 8 8 0 0 1 16 0"));
    assert_eq!(runs("M4 12a8,8,0,0,1,16,0"), runs("M4 12a8 8 0 0116 0"));
    let flat = runs("M4 12a0 8 0 0 1 16 0");
    assert_eq!(flat[0].segs.len(), 1);
    assert!(matches!(flat[0].segs[0], Seg::Line(_)));
    assert_eq!(runs("M4 12a8 8 0 0 1 0 0h1")[0].segs.len(), 1, "an arc that ends where it starts is left out");
}

#[test]
fn a_large_arc_whose_ends_are_within_the_tolerance_is_kept() {
    let made = runs("M4 12a8 8 0 1 0 0.0000000001 0");
    assert_eq!(made.len(), 1, "the large arc is nearly a whole circle and is not dropped");
    assert!(made[0].segs.len() >= 2, "a whole circle is more than one curve: {:?}", made[0].segs);
    on_curve(&made[0], |(x, y)| ((x - 4.0).powi(2) + (y - 20.0).powi(2)) / 64.0);
}

#[test]
fn a_moveto_closed_as_a_dot_is_a_zero_length_run_and_a_second_close_is_not() {
    let made = runs("M12 12z");
    assert_eq!(made.len(), 1, "a round-capped dot is a run of its own");
    close(units(made[0].start), (12.0, 12.0));
    assert_eq!(made[0].segs.len(), 1);
    let Seg::Line(end) = made[0].segs[0] else { panic!("a dot is a zero-length line") };
    close(units(end), (12.0, 12.0));
    assert_eq!(runs("M1 1h1zz").len(), 1);
}

/// Every cut and many changed bytes of the two fixture icons, and the numbers at the edges of the grammar, read; the number of inputs tried.
fn try_cut_and_changed_inputs() -> usize {
    let text = svg("Demo", &format!("{}{}", sub_paths(), curves()));
    let whole = text.as_bytes();
    let mut tried = 0_usize;
    for end in 0..=whole.len() {
        let _ = svg::parse(&whole[..end]);
        tried += 1;
    }
    for at in (0..whole.len()).step_by(3) {
        for byte in [0_u8, b'0', b'9', b'-', b'.', b'e', b'a', b'z', b'<', b'"', b',', 0xff] {
            let mut changed = whole.to_vec();
            changed[at] = byte;
            let _ = svg::parse(&changed);
            tried += 1;
        }
    }
    // Numbers at the edges of the grammar, in every place of an arc.
    for odd in ["1e308", "-1e308", "1e-308", "0.0000000000000001", "4.9e-324", "999999999999999999999999999999999999", "+.5", "5.", "..", "e5"] {
        for d in [format!("M{odd} 0L1 1"), format!("M0 0a{odd} {odd} {odd} 1 1 {odd} {odd}"), format!("M0 0A1 1 0 1 1 {odd} {odd}")] {
            let _ = svg::parse(svg("Demo", &format!(r#"<path d="{d}"/>"#)).as_bytes());
            tried += 1;
        }
    }
    tried
}

#[test]
fn no_cut_or_changed_input_panics() {
    assert!(try_cut_and_changed_inputs() > 1_000);
}

#[test]
#[ignore = "real time"]
fn no_cut_or_changed_input_takes_no_long() {
    try_cut_and_changed_inputs();
}

/// A filled icon on an 18 by 18 view box, with the editor markup a drawing program saves around it.
fn filled(body: &str) -> String {
    format!(
        r##"<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<!-- Created with a drawing program -->
<svg xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" xmlns="http://www.w3.org/2000/svg" width="18mm" height="18mm" viewBox="0 0 18 18" version="1.1" id="svg1" sodipodi:docname="x.svg">
  <defs id="defs1"/>
  <sodipodi:namedview id="base" pagecolor="#ffffff" inkscape:zoom="8"/>
  <metadata id="m"><title>anything</title></metadata>
  <g inkscape:label="Layer 1" inkscape:groupmode="layer" id="layer1" transform="translate(1,0)">
{body}
  </g>
</svg>
"##
    )
}

/// A blue body, a white square on it and its label.
fn labelled_icon() -> String {
    filled(&format!(
        r##"<path style="fill:{BLUE};fill-opacity:1;stroke:none;stroke-width:0" d="M -1,0 H 17 V 18 H -1 Z" inkscape:connector-curvature="0"/>
<rect style="fill:#ffffff;stroke:#eeeeee;stroke-width:0" x="5" y="4" width="6" height="6" ry="1"/>
<text x="8" y="15" style="font-size:10.58px;line-height:6.6px;font-family:Sans;fill:#ffffff" xml:space="preserve"><tspan x="8" y="15" style="font-size:2.82px;font-family:Arial;text-align:center;fill:#ffffff" text-anchor="middle" sodipodi:role="line">box</tspan></text>"##
    ))
}

/// The same without its label, the square lower.
fn unlabelled_icon() -> String {
    filled(&format!(
        r##"<path style="fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/><g transform="translate(0,2)"><rect style="fill:#ffffff" x="5" y="4" width="6" height="6" ry="1"/></g>"##
    ))
}

/// A root folder holding a filled list and its files: `(name, labelled, unlabelled)`, every digest the real one; `extra` adds lines to `[set]`.
fn filled_root(tag: &str, icons: &[(&str, &str, Option<&str>)], extra: &str) -> TempDir {
    let dir = TempDir::new(tag);
    let root = dir.path();
    for folder in ["labeled", "unlabeled"] {
        std::fs::create_dir_all(root.join(FILLED_SET).join(folder)).unwrap();
    }
    std::fs::create_dir_all(root.join(FILLED_OUTPUT).parent().unwrap()).unwrap();
    std::fs::write(root.join(FILLED_SET).join("LICENSE"), APACHE).unwrap();
    let mut manifest = format!(
        "[set]\nid = \"shapes\"\nname = \"Shapes icon set\"\nstyle = \"filled\"\nrepository = \"https://example.invalid/shapes\"\nrelease = \"main\"\ncommit = \"{}\"\nlicense = \"Apache-2.0\"\nlicense_file = \"LICENSE\"\nlicense_sha256 = \"{}\"\noutput = \"{FILLED_OUTPUT}\"\nconstant = \"SHAPES\"\nsize_in = 1.0\npaints = [\"{BLUE}\", \"#ffffff\"]\nalike = [[\"#eeeeee\", \"#ffffff\"]]\ntrademark = \"Shapes is a mark of nobody.\"\n{extra}",
        "0123456789abcdef0123456789abcdef01234567",
        hex(APACHE.as_bytes())
    );
    for (name, labelled, unlabelled) in icons {
        std::fs::write(root.join(FILLED_SET).join("labeled").join(format!("{name}.svg")), labelled).unwrap();
        manifest.push_str(&format!(
            "\n[[icon]]\nid = \"shapes.{name}\"\nname = \"{name}\"\nfile = \"labeled/{name}.svg\"\nsha256 = \"{}\"\n",
            hex(labelled.as_bytes())
        ));
        if let Some(text) = unlabelled {
            std::fs::write(root.join(FILLED_SET).join("unlabeled").join(format!("{name}.svg")), text).unwrap();
            manifest.push_str(&format!("unlabeled = \"unlabeled/{name}.svg\"\nunlabeled_sha256 = \"{}\"\n", hex(text.as_bytes())));
        }
    }
    std::fs::write(root.join(FILLED_SET).join("manifest.toml"), manifest).unwrap();
    dir
}

#[track_caller]
fn assert_filled_refused(root: &TempDir, needle: &str) {
    let out = xtask(root.path(), &[]);
    assert!(!out.status.success(), "accepted: {}", said(&out));
    assert!(said(&out).contains(needle), "expected `{needle}` in: {}", said(&out));
    assert!(!root.path().join(FILLED_OUTPUT).exists(), "a failed import wrote its output");
}

#[test]
fn a_filled_set_imports_both_forms_as_areas_of_its_paints_and_its_labels_and_a_second_run_writes_the_same_bytes() {
    let (labelled, unlabelled) = (labelled_icon(), unlabelled_icon());
    let root = filled_root("filled-ok", &[("box", &labelled, Some(&unlabelled)), ("solo", &labelled, None)], "");
    let first = xtask(root.path(), &[]);
    assert!(first.status.success(), "{}", said(&first));
    let made = std::fs::read_to_string(root.path().join(FILLED_OUTPUT)).unwrap();
    assert!(made.contains("// Shapes is a mark of nobody.\n"), "the trademark line: {made}");
    assert!(made.contains("pub static SHAPES: [&FilledIcon; 2] = [\n    &BOX,\n    &SOLO,\n];"), "{made}");
    assert!(made.contains("colour: 0x326ce5") && made.contains("colour: 0xffffff"), "{made}");
    assert!(made.contains(r##"IconLabel { text: "box", at: ("##), "{made}");
    assert!(made.contains("anchor: LabelAnchor::Middle"), "{made}");
    assert!(made.contains("unlabelled: Some(IconForm {") && made.contains("unlabelled: None,"), "{made}");
    let again = xtask(root.path(), &[]);
    assert!(again.status.success(), "{}", said(&again));
    assert_eq!(std::fs::read_to_string(root.path().join(FILLED_OUTPUT)).unwrap(), made, "a second run changed the bytes");
    assert!(xtask(root.path(), &["--check"]).status.success());
}

/// The paints of the fixtures: blue at the bottom, white over it, and a light grey drawn as white.
fn demo_paints() -> filled::Paints {
    filled::Paints { colours: vec![[0x32, 0x6c, 0xe5], [0xff, 0xff, 0xff]], alike: vec![([0xee, 0xee, 0xee], [0xff, 0xff, 0xff])] }
}

#[test]
fn each_paint_is_the_area_where_it_is_painted_last_and_the_bottom_one_all_it_covers() {
    // Blue below, a white square, and a blue dot painted on the white: the white area has a hole where the dot is, and the blue area is the whole body.
    let body = format!(
        r##"<path style="fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/><rect style="fill:#ffffff" x="3" y="3" width="12" height="12"/><circle style="fill:{BLUE}" cx="9" cy="9" r="2"/>"##
    );
    let icon = filled::parse(filled(&body).as_bytes(), &demo_paints()).unwrap();
    let [blue, white] = [&icon.layers[0], &icon.layers[1]];
    assert_eq!(blue.runs.len(), 1, "the body: {:?}", blue.runs);
    assert_eq!(white.runs.len(), 2, "the square and the hole the dot makes in it");
    for run in blue.runs.iter().chain(&white.runs) {
        let end = match run.segs.last().unwrap() {
            Seg::Line(p) | Seg::Quad(_, p) | Seg::Cubic(_, _, p) => *p,
        };
        assert_eq!(end, run.start, "every outline closes exactly");
    }
    // A stroke is its outline, dashes and all: a dashed white line over the body is that many pieces of white.
    let dashed = format!(
        r##"<path style="fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/><path style="fill:none;stroke:#ffffff;stroke-width:0.5;stroke-dasharray:1,1;stroke-linecap:butt" d="M 2,9 H 14"/>"##
    );
    let icon = filled::parse(filled(&dashed).as_bytes(), &demo_paints()).unwrap();
    assert_eq!(icon.layers[1].runs.len(), 6, "six dashes of one unit with gaps of one along twelve units");
    // The light grey is drawn as white, and nothing paints blue on top here.
    let grey = format!(r##"<path style="fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/><rect style="fill:#eeeeee" x="3" y="3" width="4" height="4"/>"##);
    let icon = filled::parse(filled(&grey).as_bytes(), &demo_paints()).unwrap();
    assert_eq!(icon.layers[1].runs.len(), 1);
}

#[test]
fn a_tspan_without_a_position_stands_after_the_one_before_it() {
    let body = format!(
        r##"<path style="fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/><text x="2" y="10" style="font-size:4px;fill:#ffffff"><tspan>one</tspan><tspan>two</tspan></text>"##
    );
    let icon = filled::parse(filled(&body).as_bytes(), &demo_paints()).unwrap();
    assert_eq!(icon.labels.len(), 2);
    assert_eq!((icon.labels[0].text.as_str(), icon.labels[1].text.as_str()), ("one", "two"));
    assert!(icon.labels[1].at.x > icon.labels[0].at.x, "the second tspan was put at the first: {:?}", icon.labels);
}

#[test]
fn a_comment_inside_a_tspan_is_not_part_of_its_label() {
    let body = format!(
        r##"<path style="fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/><text x="2" y="10" style="font-size:4px;fill:#ffffff"><tspan>one<!-- hidden words --></tspan></text>"##
    );
    let icon = filled::parse(filled(&body).as_bytes(), &demo_paints()).unwrap();
    assert_eq!(icon.labels.len(), 1);
    assert_eq!(icon.labels[0].text, "one");
}

#[test]
fn an_inline_style_shows_a_part_a_presentation_attribute_hides() {
    for row in rows_for("inline_attribute", 2) {
        let (attribute, style) = (row.get("name"), row.get("input"));
        let body = format!(r##"<path {attribute} style="{style};fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/>"##);
        let icon = filled::parse(filled(&body).as_bytes(), &demo_paints()).unwrap();
        assert!(!icon.layers[0].runs.is_empty(), "`{attribute}` still hides the part the style shows");
    }
}

#[test]
fn a_label_is_its_words_where_its_line_stands_and_its_size_as_a_share_of_the_box() {
    let icon = filled::parse(labelled_icon().as_bytes(), &demo_paints()).unwrap();
    assert_eq!(icon.labels.len(), 1);
    let label = &icon.labels[0];
    assert_eq!((label.text.as_str(), label.anchor, label.colour, label.bold), ("box", filled::Anchor::Middle, [255, 255, 255], false));
    // The layer's move of one unit to the right is the label's too; y is up from the bottom.
    assert!((label.at.x - 9.0 / 18.0).abs() < 1e-9 && (label.at.y - 3.0 / 18.0).abs() < 1e-9, "{:?}", label.at);
    assert!((label.size - 2.82 / 18.0).abs() < 1e-9);
}

#[test]
fn what_a_filled_set_does_not_read_is_refused_in_words_before_anything_is_written() {
    for row in rows_for("filled", 17) {
        let (name, body, needle) = (row.get("name"), row.get("input"), row.get("expected"));
        let root = filled_root(&format!("filled-{name}"), &[("box", body, None)], "");
        assert_filled_refused(&root, needle);
    }
}

#[test]
fn a_filled_list_is_held_to_its_own_rules() {
    let (labelled, unlabelled) = (labelled_icon(), unlabelled_icon());
    // A file in a folder the list does not name.
    let root = filled_root("filled-stray", &[("box", &labelled, None)], "");
    std::fs::write(root.path().join(FILLED_SET).join("unlabeled/other.svg"), &unlabelled).unwrap();
    assert_filled_refused(&root, "is not in the list");
    // A logo is never imported.
    let root = filled_root("filled-logo", &[("logo", &labelled, None)], "");
    assert_filled_refused(&root, "logo");
    // Two forms of different boxes.
    let root = filled_root("filled-boxes", &[("box", &labelled, Some(&unlabelled.replace("0 0 18 18", "0 0 18 20")))], "");
    assert_filled_refused(&root, "view boxes of different sizes");
    // A paint named twice, and an outline set with paints.
    let root = filled_root("filled-twice", &[("box", &labelled, None)], "");
    let manifest = root.path().join(FILLED_SET).join("manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(&manifest, text.replace("paints = [\"#326ce5\", \"#ffffff\"]", "paints = [\"#ffffff\", \"#ffffff\"]")).unwrap();
    assert_filled_refused(&root, "twice");
    let outline = root_with("outline-paints", &[("subs", &sub_paths())]);
    let manifest = outline.path().join(SET).join("manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(&manifest, text.replace("size_in = 1.0\n", "size_in = 1.0\npaints = [\"#000000\"]\n")).unwrap();
    assert_refused(&outline, "filled set");
    // Apache-2.0 is for a filled set only.
    let outline = root_with("outline-apache", &[("subs", &sub_paths())]);
    let manifest = outline.path().join(SET).join("manifest.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(&manifest, text.replace("license = \"MIT\"", "license = \"Apache-2.0\"")).unwrap();
    assert_refused(&outline, "MIT or ISC");
}

/// The filled icons that are past a budget, and the word each refusal says.
fn over_budget_filled_cases() -> Vec<(&'static str, String, &'static str)> {
    let base = format!(r##"<path style="fill:{BLUE}" d="M -1,0 H 17 V 18 H -1 Z"/>"##);
    let many_parts =
        (0..70).map(|n| format!(r##"<rect style="fill:#ffffff" x="{}" y="1" width="0.1" height="0.1"/>"##, f64::from(n) * 0.2)).collect::<String>();
    let many_dashes = r##"<path style="fill:none;stroke:#ffffff;stroke-width:0.01;stroke-dasharray:0.001,0.001" d="M 0,9 H 16"/>"##.to_owned();
    let many_outlines =
        (0..80).map(|n| format!(r##"<rect style="fill:#ffffff" x="{}" y="1" width="0.05" height="0.05"/>"##, f64::from(n) * 0.2)).collect::<String>();
    vec![
        ("parts", filled(&format!("{base}{many_parts}")), "parts"),
        ("dashes", filled(&format!("{base}{many_dashes}")), "pieces"),
        ("outlines", filled(&format!("{base}{many_outlines}")), "parts"),
    ]
}

#[test]
fn an_over_budget_filled_icon_is_refused() {
    for (name, text, needle) in over_budget_filled_cases() {
        let got = filled::parse(text.as_bytes(), &demo_paints());
        assert!(got.as_ref().is_err_and(|e| e.contains(needle)), "{name}: {:?}", got.err());
    }
    let big = filled(&"<!-- padding -->".repeat(5_000));
    assert!(filled::parse(big.as_bytes(), &demo_paints()).is_err_and(|e| e.contains("too large")));
}

#[test]
#[ignore = "real time"]
fn an_over_budget_filled_icon_is_refused_quickly() {
    for (name, text, needle) in over_budget_filled_cases() {
        let got = filled::parse(text.as_bytes(), &demo_paints());
        assert!(got.as_ref().is_err_and(|e| e.contains(needle)), "{name}: {:?}", got.err());
    }
}

#[test]
fn no_cut_or_changed_filled_input_panics() {
    let text = labelled_icon();
    for cut in (0..text.len()).step_by(7) {
        let _ = filled::parse(text.get(..cut).unwrap_or_default().as_bytes(), &demo_paints());
    }
    let mut bytes = text.into_bytes();
    for at in (0..bytes.len()).step_by(11) {
        let was = bytes[at];
        bytes[at] = b'9';
        let _ = filled::parse(&bytes, &demo_paints());
        bytes[at] = was;
    }
}
