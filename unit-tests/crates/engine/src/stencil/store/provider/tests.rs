use std::path::PathBuf;

use super::super::tests::Folder;

#[test]
fn the_folders_are_looked_for_in_the_order_of_the_design() {
    let program = std::path::Path::new("/opt/diacraft/bin");
    let found = super::candidates(Some(std::ffi::OsStr::new("/set/by/hand")), Some(program), "linux", Some(std::ffi::OsStr::new("/home/someone")));
    let expected = [
        "/set/by/hand",
        "/opt/diacraft/bin/stencils",
        "/opt/diacraft/bin/../share/diacraft/stencils",
        "/opt/diacraft/bin/../Resources/stencils",
        "/opt/diacraft/bin/DiaCraft.app/Contents/Resources/stencils",
    ];
    assert_eq!(found, expected.map(PathBuf::from));
    assert_eq!(super::candidates(Some(std::ffi::OsStr::new("")), None, "linux", None), Vec::<PathBuf>::new(), "an empty variable names nothing");
}

#[test]
fn the_first_folder_that_exists_is_read_and_with_none_the_one_of_the_installation_is_named() {
    let root = Folder::new("search");
    let program = root.0.join("bin");
    std::fs::create_dir_all(&program).unwrap();
    assert_eq!(super::find_folder(None, Some(&program), "linux", None), root.0.join("share/diacraft/stencils"), "a Linux installation");
    assert_eq!(super::find_folder(None, Some(&root.0.join("MacOS")), "linux", None), root.0.join("Resources/stencils"), "a macOS application");
    assert_eq!(super::find_folder(None, Some(&root.0.join("DiaCraft")), "linux", None), root.0.join("DiaCraft/stencils"), "a Windows folder");
    std::fs::create_dir_all(root.0.join("share/diacraft/stencils")).unwrap();
    assert_eq!(super::find_folder(None, Some(&program), "linux", None), program.join("../share/diacraft/stencils"));
    std::fs::create_dir_all(program.join("stencils")).unwrap();
    assert_eq!(super::find_folder(None, Some(&program), "linux", None), program.join("stencils"), "beside the program comes first");
    let named = root.0.join("named");
    assert_eq!(
        super::find_folder(Some(named.as_os_str()), Some(&program), "linux", None),
        program.join("stencils"),
        "a folder that is not there is passed over"
    );
    std::fs::create_dir_all(&named).unwrap();
    assert_eq!(super::find_folder(Some(named.as_os_str()), Some(&program), "linux", None), named, "the variable's comes before all");
}

/// Unix only: the home folder of a Mac is not an absolute path on Windows.
#[cfg(unix)]
#[test]
fn a_mac_also_looks_in_the_applications_folders_after_everything_beside_the_program() {
    let program = std::path::Path::new("/usr/local/bin");
    let beside = super::candidates(Some(std::ffi::OsStr::new("/set/by/hand")), Some(program), "linux", None);
    let found = super::candidates(Some(std::ffi::OsStr::new("/set/by/hand")), Some(program), "macos", Some(std::ffi::OsStr::new("/Users/someone")));
    let applications =
        ["/Applications/DiaCraft.app/Contents/Resources/stencils", "/Users/someone/Applications/DiaCraft.app/Contents/Resources/stencils"];
    assert_eq!(found, [beside, applications.map(PathBuf::from).to_vec()].concat());
}

#[test]
fn a_home_that_is_empty_or_not_absolute_names_no_folder() {
    for home in ["", "someone", "./someone"] {
        let found = super::candidates(None, None, "macos", Some(std::ffi::OsStr::new(home)));
        assert_eq!(found, [PathBuf::from("/Applications/DiaCraft.app/Contents/Resources/stencils")], "{home:?}");
    }
}

/// Linux only: a Mac may have the application installed, and then that folder is found before any is told.
#[cfg(target_os = "linux")]
#[test]
fn on_a_mac_a_program_outside_an_application_is_told_to_look_in_the_applications_folder() {
    let root = Folder::new("told");
    let applications = PathBuf::from("/Applications/DiaCraft.app/Contents/Resources/stencils");
    for program in ["bin", "tools"] {
        assert_eq!(super::find_folder(None, Some(&root.0.join(program)), "macos", None), applications, "{program}");
    }
    assert_eq!(super::find_folder(None, Some(&root.0.join("MacOS")), "macos", None), root.0.join("Resources/stencils"), "inside an application");
}
