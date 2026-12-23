use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::*;

/// Unix only: the home folder of a Mac is not an absolute path on Windows.
#[cfg(unix)]
#[test]
fn a_mac_also_looks_in_the_applications_folders_after_everything_beside_the_program() {
    let program = Path::new("/usr/local/bin");
    let beside = places(None, Some(program), "linux", Some(OsStr::new("/home/someone")));
    assert_eq!(beside, BESIDE.map(|folder| program.join(folder)));
    let applications = [
        "/Applications/DiaCraft.app/Contents/Resources/language-packs",
        "/Users/someone/Applications/DiaCraft.app/Contents/Resources/language-packs",
    ];
    assert_eq!(places(None, Some(program), "macos", Some(OsStr::new("/Users/someone"))), [beside, applications.map(PathBuf::from).to_vec()].concat());
}

#[test]
fn a_home_that_is_empty_or_not_absolute_names_no_folder() {
    let program = Path::new("/usr/local/bin");
    for home in [None, Some(""), Some("someone"), Some("./someone")] {
        let found = places(None, Some(program), "macos", home.map(OsStr::new));
        assert_eq!(found.last(), Some(&PathBuf::from("/Applications/DiaCraft.app/Contents/Resources/language-packs")), "{home:?}");
        assert_eq!(found.len(), BESIDE.len() + 1, "{home:?}");
    }
}

#[test]
fn the_folder_the_variable_names_comes_before_those_beside_the_program() {
    let program = Path::new("/usr/local/bin");
    let beside = places(None, Some(program), "linux", None);
    assert_eq!(places(Some(OsStr::new("/packs")), Some(program), "linux", None), [vec![PathBuf::from("/packs")], beside.clone()].concat());
    assert_eq!(places(Some(OsStr::new("")), Some(program), "linux", None), beside);
}
