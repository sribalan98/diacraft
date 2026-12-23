//! The automation roots: what a root grants, what resolves where, and the work a hostile path costs (counted, not timed).
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.

use super::*;

use std::path::{Path, PathBuf};

use super::super::tests::Tree;

#[test]
fn the_answer_is_the_real_path_to_use() {
    let t = Tree::new();
    let real = t.read("in/sub/../a.vsdx").unwrap();
    assert_eq!(real, std::fs::canonicalize(t.p("in/a.vsdx")).unwrap(), "`..` taken, links followed");
    let new = t.write("out/new.png").unwrap();
    assert_eq!(new, std::fs::canonicalize(t.p("out")).unwrap().join("new.png"), "a file not there yet: its folder's real path and its name");
}

/// The rule that Windows needs written down (it folds `nope\..` away before the file system is asked), tried on every system with no file system: a `..` must step out of a
/// folder that is there, and each is asked of at most once in a row.
#[test]
fn a_parent_step_must_step_out_of_a_folder_that_is_there() {
    let base = if cfg!(windows) { PathBuf::from(r"C:\w") } else { PathBuf::from("/w") };
    let folders = [base.clone(), base.join("out"), base.join("out").join("sub")];
    let judge = |path: &Path| {
        let mut asked: Vec<PathBuf> = Vec::new();
        let ok = parent_steps_leave_folders(path, &mut |folder| {
            asked.push(folder.to_path_buf());
            folders.iter().any(|f| f == folder)
        });
        (ok, asked)
    };
    let out = base.join("out");
    let sub = out.join("sub");
    // Below a folder that is there.
    assert_eq!(judge(&sub.join("..").join("a.vsdx")), (true, vec![sub.clone()]));
    assert_eq!(judge(&out.join(".").join("sub").join(".").join("..").join("a.vsdx")), (true, vec![sub.clone()]), "a `.` is no part");
    assert_eq!(judge(&out.join("a.vsdx")), (true, vec![]), "no `..`: nothing is asked");
    // Below one that is not.
    assert_eq!(judge(&out.join("nope").join("..").join("x.png")), (false, vec![out.join("nope")]));
    assert_eq!(judge(&out.join("nope").join("..").join("..").join("outside").join("x.png")), (false, vec![out.join("nope")]));
    assert_eq!(judge(&sub.join("nope").join("..").join("..").join("x.png")), (false, vec![sub.join("nope")]));
    assert_eq!(judge(&out.join("f.png").join("..").join("x.png")), (false, vec![out.join("f.png")]), "a file is no folder to step out of");
    // The step after a step out of a folder that is there leaves the one above it, and that is asked too.
    assert_eq!(judge(&sub.join("..").join("..").join("a.vsdx")), (true, vec![sub.clone(), out.clone()]));
    assert_eq!(judge(&sub.join("..").join("..").join("..").join("a.vsdx")), (true, vec![sub.clone(), out.clone(), base.clone()]));
    assert_eq!(judge(&sub.join("..").join("nope").join("..").join("x.png")), (false, vec![sub.clone(), out.join("nope")]));
    // A chain that leaves one folder over and over asks of it once.
    let chain = (0..1000).fold(out.clone(), |p, _| p.join("sub").join(".."));
    assert_eq!(judge(&chain.join("a.vsdx")), (true, vec![sub.clone()]), "{} parts, one question", chain.components().count());
    // A `..` that has nothing to step out of is asked of nothing: at the start of a relative path, and at the root.
    assert_eq!(judge(Path::new("..").join("x.png").as_path()), (true, vec![]));
    assert_eq!(judge(Path::new("..").join("..").join("x.png").as_path()), (true, vec![]));
    assert_eq!(judge(Path::new("nope").join("..").join("x.png").as_path()), (false, vec![PathBuf::from("nope")]));
    assert_eq!(judge(Path::new("..").join("nope").join("..").join("x.png").as_path()), (false, vec![Path::new("..").join("nope")]));
    let root = base.ancestors().last().unwrap().to_path_buf();
    assert_eq!(judge(&root.join("..").join("w").join("x.png")), (true, vec![]), "the root has no folder above it");
}

#[test]
fn only_a_drive_letter_ignores_case_in_a_component() {
    // `same_component_with`: the rule on its own, so that every system tests it. Folder names are compared as they are: the paths are real paths by then,
    // and a folder that differs in case alone may be another one (case-sensitive folders on Windows, volumes on macOS).
    let a = Path::new("/Work/Sub").components().collect::<Vec<_>>();
    let b = Path::new("/work/sub").components().collect::<Vec<_>>();
    assert!(!same_component_with(a[1], b[1], true));
    assert!(same_component_with(a[1], a[1], true));
    assert!(same_component_with(a[0], b[0], false));
}

#[test]
fn roots_are_checked_when_they_are_given() {
    let t = Tree::new();
    let e = AutomationRoots::new(&[&t.p("nope")], &[]).unwrap_err();
    assert!(e.starts_with("cannot use the automation read root `") && e.contains("nope"), "{e}");
    let e = AutomationRoots::new(&[], &[&t.p("in/a.vsdx")]).unwrap_err();
    assert!(e.starts_with("cannot use the automation write root `") && e.contains("not a folder"), "{e}");
    assert!(AutomationRoots::new(&[Path::new("")], &[]).is_err());
    assert!(AutomationRoots::new(&[], &[]).unwrap().is_none(), "no roots is no confinement");
    // A bad one among good ones fails the lot: a root that did not take is never left out in silence.
    assert!(AutomationRoots::new(&[&t.p("in"), &t.p("nope")], &[]).is_err());
}

#[test]
fn there_is_a_most_to_the_roots_of_a_kind() {
    let t = Tree::new();
    let folders: Vec<PathBuf> = (0..=MOST_ROOTS)
        .map(|n| {
            let dir = t.p(&format!("many/{n}"));
            std::fs::create_dir_all(&dir).unwrap();
            dir
        })
        .collect();
    let refs: Vec<&Path> = folders.iter().map(PathBuf::as_path).collect();
    let e = AutomationRoots::new(&refs, &[]).unwrap_err();
    assert!(e.contains("at most 64") && e.contains("read"), "{e}");
    let e = AutomationRoots::new(&[], &refs).unwrap_err();
    assert!(e.contains("at most 64") && e.contains("write"), "{e}");
    assert!(AutomationRoots::new(&refs[..MOST_ROOTS], &refs[..MOST_ROOTS]).unwrap().is_some(), "the most is allowed");
}

#[test]
fn the_roots_are_told_in_words_and_as_json() {
    let t = Tree::new();
    let shown_in = AutomationRoots::new(&[&t.p("in")], &[]).unwrap().unwrap();
    assert!(shown_in.describe().starts_with("read ") && shown_in.describe().ends_with("; write none"), "{}", shown_in.describe());
    let json = t.roots.to_json();
    assert_eq!(json["read"].as_array().map(Vec::len), Some(1), "{json}");
    assert_eq!(json["write"].as_array().map(Vec::len), Some(1), "{json}");
    assert!(json["read"][0].as_str().unwrap().ends_with("in"), "{json}");
    assert_eq!(t.roots.read_roots(), shown_in.read_roots());
}
