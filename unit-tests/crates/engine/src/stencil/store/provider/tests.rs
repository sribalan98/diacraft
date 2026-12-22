use std::path::PathBuf;

use super::super::tests::Folder;

#[test]
fn the_folders_are_looked_for_in_the_order_of_the_design() {
    let program = std::path::Path::new("/opt/diacraft/bin");
    let found = super::candidates(Some(std::ffi::OsStr::new("/set/by/hand")), Some(program));
    let expected = [
        "/set/by/hand",
        "/opt/diacraft/bin/stencils",
        "/opt/diacraft/bin/../share/diacraft/stencils",
        "/opt/diacraft/bin/../Resources/stencils",
        "/opt/diacraft/bin/DiaCraft.app/Contents/Resources/stencils",
    ];
    assert_eq!(found, expected.map(PathBuf::from));
    assert_eq!(super::candidates(Some(std::ffi::OsStr::new("")), None), Vec::<PathBuf>::new(), "an empty variable names nothing");
}

#[test]
fn the_first_folder_that_exists_is_read_and_with_none_the_one_of_the_installation_is_named() {
    let root = Folder::new("search");
    let program = root.0.join("bin");
    std::fs::create_dir_all(&program).unwrap();
    assert_eq!(super::find_folder(None, Some(&program)), root.0.join("share/diacraft/stencils"), "a Linux installation");
    assert_eq!(super::find_folder(None, Some(&root.0.join("MacOS"))), root.0.join("Resources/stencils"), "a macOS application");
    assert_eq!(super::find_folder(None, Some(&root.0.join("DiaCraft"))), root.0.join("DiaCraft/stencils"), "a Windows folder");
    std::fs::create_dir_all(root.0.join("share/diacraft/stencils")).unwrap();
    assert_eq!(super::find_folder(None, Some(&program)), program.join("../share/diacraft/stencils"));
    std::fs::create_dir_all(program.join("stencils")).unwrap();
    assert_eq!(super::find_folder(None, Some(&program)), program.join("stencils"), "beside the program comes first");
    let named = root.0.join("named");
    assert_eq!(super::find_folder(Some(named.as_os_str()), Some(&program)), program.join("stencils"), "a folder that is not there is passed over");
    std::fs::create_dir_all(&named).unwrap();
    assert_eq!(super::find_folder(Some(named.as_os_str()), Some(&program)), named, "the variable's comes before all");
}
