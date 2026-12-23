use std::collections::BTreeSet;
use std::fs;

use super::*;

/// An empty folder of the test's own under the temporary folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-stencils-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn names(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
}

#[test]
fn the_arguments_ask_for_a_write_or_a_check() {
    assert_eq!(parse(&[]), Ok(Mode::Write(None)));
    assert_eq!(parse(&["--write"]), Ok(Mode::Write(None)));
    assert_eq!(parse(&["--out", "dist/stencils"]), Ok(Mode::Write(Some(PathBuf::from("dist/stencils")))));
    assert_eq!(parse(&["--check"]), Ok(Mode::Check));
    for wrong in [&["--out"][..], &["--out", ""], &["--check", "--out", "a"], &["--out", "a", "--check"], &["--write", "--check"], &["dir"]] {
        assert_eq!(parse(wrong), Err(USAGE.into()), "{wrong:?}");
    }
}

#[test]
fn a_profile_folder_is_one_that_holds_a_built_program() {
    let target = scratch("profiles");
    for rel in ["debug/diacraft", "release/diacraft.exe", "x86_64-unknown-linux-gnu/release/diacraft"] {
        put(&target, rel, "program");
    }
    // No program: the command line's binary alone, a dependency's artefact, a folder called diacraft, and a file where a folder would be.
    put(&target, "web/diacraft-cli", "program");
    put(&target, "dist/deps/diacraft-0123", "artefact");
    put(&target, "other/diacraft/keep", "a folder, not a program");
    put(&target, "readme.txt", "a file, not a folder");
    let found = profile_folders(&target).unwrap();
    assert_eq!(found, [target.join("debug"), target.join("release"), target.join("x86_64-unknown-linux-gnu/release")]);
    assert_eq!(profile_folders(&target.join("nothing")).unwrap(), Vec::<PathBuf>::new(), "a target folder that is not there holds none");
    fs::remove_dir_all(&target).unwrap();
}

#[test]
fn the_stencil_files_go_beside_each_program_and_no_older_one_stays() {
    let root = scratch("install");
    let from = root.join("stencils");
    put(&from, "arrows.1111111111111111.diacraft-stencil", "new");
    put(&from, "files.tsv", "the table is not a stencil file");
    let debug = root.join("debug");
    put(&debug, "stencils/arrows.0000000000000000.diacraft-stencil", "old");
    put(&debug, "stencils/readme.txt", "not ours");
    install(&from, std::slice::from_ref(&debug)).unwrap();
    assert_eq!(names(&debug.join("stencils")), BTreeSet::from(["arrows.1111111111111111.diacraft-stencil".into(), "readme.txt".into()]));
    assert_eq!(fs::read_to_string(debug.join("stencils/arrows.1111111111111111.diacraft-stencil")).unwrap(), "new");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_stale_index_is_refused_naming_each_stencil_and_the_command_that_fixes_it() {
    let root = scratch("index-check");
    let (made, held) = (root.join("made"), root.join("held"));
    for dir in [&made, &held] {
        put(dir, "_catalogue.tsv", "arrows\n");
        put(dir, "arrows.tsv", "same");
        put(dir, "basic.tsv", "same");
    }
    put(&held, "readme.md", "not a file of the index");
    assert_eq!(check_index(&made, &held), Ok(()));
    put(&held, "arrows.tsv", "<<<<<<< a merge conflict");
    put(&made, "bpmn.tsv", "new");
    put(&held, "gone.tsv", "old");
    put(&held, "_catalogue.tsv", "other");
    let why = check_index(&made, &held).unwrap_err();
    for said in [
        "stencil `arrows` is stale",
        "stencil `bpmn` is not in the committed index",
        "stencil `gone` is committed, and the tables give no such file",
        "the order of the stencils (_catalogue.tsv) is stale",
        "run `cargo xtask stencils` and commit crates/engine/stencil-index",
    ] {
        assert!(why.contains(said), "{said}: {why}");
    }
    assert!(!why.contains("`basic`"), "{why}");
    assert!(check_index(&made, &root.join("none")).unwrap_err().contains("`basic` is not in the committed index"));
    assert!(check_index(&root.join("none"), &held).unwrap_err().contains("wrote no index"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn writing_the_stencils_again_makes_the_committed_index_what_the_run_wrote() {
    let root = scratch("index-sync");
    let (made, held) = (root.join("made"), root.join("held"));
    put(&made, "_catalogue.tsv", "arrows\n");
    put(&made, "arrows.tsv", "new");
    put(&made, "basic.tsv", "same");
    put(&held, "arrows.tsv", "<<<<<<< a merge conflict");
    put(&held, "basic.tsv", "same");
    put(&held, "gone.tsv", "old");
    put(&held, "readme.md", "kept");
    assert_eq!(sync_index(&made, &held), Ok(3), "arrows written, the order written, gone taken away");
    assert_eq!(check_index(&made, &held), Ok(()));
    assert!(held.join("readme.md").is_file() && !held.join("gone.tsv").exists());
    assert_eq!(sync_index(&made, &held), Ok(0), "a second run changes nothing");
    assert!(sync_index(&root.join("none"), &held).is_err(), "a run that wrote no index takes nothing away");
    assert!(held.join("arrows.tsv").is_file());
    fs::remove_dir_all(&root).unwrap();
}

/// A `file` line of the stencil `id` for `bytes`, and the name it gives.
fn file_line(id: &str, bytes: &[u8]) -> (String, String) {
    let digest = crate::sha256(bytes);
    let name = format!("{id}.{}.diacraft-stencil", &digest[..16]);
    (format!("file\t{name}\t{}\t{digest}\n", bytes.len()), name)
}

#[test]
fn the_index_names_each_stencil_file_by_its_name_size_and_digest_with_its_stencils_title() {
    let root = scratch("index-files");
    let (arrows, arrows_name) = file_line("arrows", b"arrow file");
    let (crops, crops_name) = file_line("crops-flowers", b"flowers file");
    let (audit, audit_name) = file_line("audit", b"audit file");
    put(&root, "arrows.tsv", &format!("# the index\nstencil\tarrows\ttitle=Arrow Shapes\tfolder=flowchart\n{arrows}part\tarrows.right\t1\t1\n"));
    put(&root, "crops-flowers.tsv", &format!("# the index\nbundled\tcrops-flowers\ttitle=Flowers\tshown=13\n{crops}"));
    put(&root, "audit.tsv", &format!("# the index\nstencil\taudit\n{audit}"));
    put(&root, "basic.tsv", "# the index\nstencil\tbasic\ttitle=Basic Shapes\n");
    put(&root, "_catalogue.tsv", "# the order\narrows\nbasic\ncrops-flowers\n");
    put(&root, "readme.md", "file\tnot.0123456789abcdef.diacraft-stencil\t1\tnot read: not a .tsv\n");
    let files = index_files(&root).unwrap();
    assert_eq!(files.len(), 3, "the basic set has no file: {files:?}");
    assert_eq!(
        files[0],
        IndexFile { stencil: "arrows".into(), title: "Arrow Shapes".into(), name: arrows_name, bytes: 10, sha256: crate::sha256(b"arrow file") }
    );
    assert_eq!(
        (files[1].stencil.as_str(), files[1].title.as_str(), files[1].name.as_str()),
        ("audit", "audit", audit_name.as_str()),
        "no title: the id"
    );
    assert_eq!(
        (files[2].stencil.as_str(), files[2].title.as_str(), files[2].name.as_str()),
        ("crops-flowers", "Flowers", crops_name.as_str()),
        "a bundled clip art file's title is on its `bundled` line"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn an_index_with_a_line_that_is_no_file_a_name_that_is_not_the_stencils_or_no_file_is_refused_in_words() {
    let good = file_line("arrows", b"arrow file").0;
    let digest = crate::sha256(b"arrow file");
    for (text, said) in [
        (format!("file\tarrows.{}.diacraft-stencil\t10\n", &digest[..16]), "a `file` line is `file`, the name, the size and the SHA-256"),
        (format!("file\tarrows.{}.diacraft-stencil\tten\t{digest}\n", &digest[..16]), "a `file` line is"),
        (format!("file\tarrows.{}.diacraft-stencil\t0\t{digest}\n", &digest[..16]), "a `file` line is"),
        (format!("file\tarrows.{}.diacraft-stencil\t10\t{}\n", &digest[..16], digest.to_uppercase()), "a `file` line is"),
        (format!("file\tarrows.0000000000000000.diacraft-stencil\t10\t{digest}\n"), "is not named `arrows."),
        (format!("file\tother.{}.diacraft-stencil\t10\t{digest}\n", &digest[..16]), "is not named `arrows."),
        (format!("file\t../arrows.{}.diacraft-stencil\t10\t{digest}\n", &digest[..16]), "is not named"),
        (format!("{good}{good}"), "a second file of `arrows`"),
    ] {
        let root = scratch("index-bad");
        put(&root, "arrows.tsv", &format!("stencil\tarrows\n{text}"));
        let why = index_files(&root).unwrap_err();
        assert!(why.contains(said), "{text:?}: {why}");
        fs::remove_dir_all(&root).unwrap();
    }
    let root = scratch("index-none");
    put(&root, "basic.tsv", "stencil\tbasic\n");
    assert!(index_files(&root).unwrap_err().contains("names no file"));
    assert!(index_files(&root.join("gone")).unwrap_err().contains("is not a folder"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_stencil_file_name_is_the_generators_shape_and_nothing_that_could_leave_a_folder() {
    for good in
        ["arrows.0123456789abcdef.diacraft-stencil", "crops-flowers.0123456789abcdef.diacraft-stencil", "uml_class.0123456789abcdef.diacraft-stencil"]
    {
        assert!(is_file_name(good), "{good}");
    }
    for bad in [
        "arrows.diacraft-stencil",
        "arrows.0123456789ABCDEF.diacraft-stencil",
        "arrows.0123456789abcde.diacraft-stencil",
        ".0123456789abcdef.diacraft-stencil",
        "../a.0123456789abcdef.diacraft-stencil",
        "a/b.0123456789abcdef.diacraft-stencil",
        "Arrows.0123456789abcdef.diacraft-stencil",
        "arrows.0123456789abcdef.vssx",
    ] {
        assert!(!is_file_name(bad), "{bad}");
    }
    assert!(!is_file_name(&format!("{}.0123456789abcdef.diacraft-stencil", "a".repeat(120))), "too long for the browser's fetch");
}

#[test]
fn the_repositorys_index_names_more_than_two_hundred_and_fifty_files() {
    let files = index_files(&crate::root().join(INDEX)).unwrap();
    assert!(files.len() > 250, "{}", files.len());
    assert!(files.iter().all(|f| f.title != f.stencil), "every stencil of the index has a title of its own, the bundled clip art files too");
}

#[test]
fn two_folders_are_the_same_only_with_the_same_files_and_bytes() {
    let root = scratch("same");
    let (a, b) = (root.join("a"), root.join("b"));
    for dir in [&a, &b] {
        put(dir, "one", "1");
        put(dir, "two", "2");
    }
    assert_eq!(same_files(&a, &b), Ok(()));
    put(&b, "two", "other");
    put(&b, "three", "3");
    put(&a, "four", "4");
    let why = same_files(&a, &b).unwrap_err();
    assert!(
        why.contains("two: other bytes") && why.contains("three: only in the second run") && why.contains("four: only in the first run"),
        "{why}"
    );
    assert!(!why.contains("one:"), "{why}");
    assert!(same_files(&a, &root.join("none")).is_err(), "a folder that is not there is not the same");
    let empty = root.join("empty");
    fs::create_dir_all(&empty).unwrap();
    assert!(same_files(&empty, &empty).is_err(), "a run that wrote nothing proves nothing");
    fs::remove_dir_all(&root).unwrap();
}
