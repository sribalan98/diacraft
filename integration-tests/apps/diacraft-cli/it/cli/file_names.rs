//! File names on the command line that are not valid Unicode. Linux lets a file have one; macOS and Windows do not, so these tests run on Linux.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

use crate::{BIN, TempDir, cli, s, text};

/// A name whose fourth byte is no part of a UTF-8 character.
fn no_unicode_name() -> &'static OsStr {
    OsStr::from_bytes(b"bad\xffname.vsdx")
}

/// The names in the folder, in order.
fn names_in(dir: &TempDir) -> Vec<OsString> {
    let mut names: Vec<OsString> = std::fs::read_dir(dir.path(".")).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    names
}

/// `convert --out` writes "exactly where `--out` says": the file has the name that was given, or there is no file and the run fails.
#[test]
fn an_output_name_that_is_not_unicode_is_written_as_given_or_refused() {
    let dir = TempDir::new("no-unicode-out");
    let input = dir.path("in.diacraft");
    let made = cli(&["run", "--cmd", "file.new", "--cmd", "file.save_as", "--params", &serde_json::json!({ "path": s(&input) }).to_string()], None);
    assert!(made.status.success(), "{}", text(&made.stderr));
    let out = dir.path("").join(no_unicode_name());
    let run = Command::new(BIN).arg("convert").arg(&input).arg("--out").arg(&out).env("DIACRAFT_NO_PREFS", "1").output().unwrap();
    let mut asked = vec![OsString::from("in.diacraft")];
    if run.status.success() {
        asked.insert(0, no_unicode_name().to_owned());
    }
    assert_eq!(names_in(&dir), asked, "status {:?}: {}", run.status.code(), text(&run.stdout));
}

/// Each argument is read as it was given or not at all (`docs/cli.md`): one that is not Unicode ends the run with status 2 whatever it stands for, and is never read as another word.
#[test]
fn an_argument_that_is_not_unicode_ends_with_status_2_whatever_it_stands_for() {
    let odd = OsStr::from_bytes(b"bad\xffword");
    let word = OsStr::new;
    let dir = TempDir::new("no-unicode-arguments");
    let lines: [&[&OsStr]; 4] = [
        &[odd],
        &[word("run"), word("--cmd"), odd],
        &[word("convert"), odd, word("--out"), word("out.vsdx")],
        &[word("report"), word("--report"), odd],
    ];
    for line in lines {
        let run = Command::new(BIN).args(line).current_dir(dir.path(".")).env("DIACRAFT_NO_PREFS", "1").output().unwrap();
        assert_eq!(run.status.code(), Some(2), "{line:?}: {}", text(&run.stderr));
        assert!(text(&run.stderr).contains("is not valid Unicode"), "{line:?}: {}", text(&run.stderr));
        assert_eq!(names_in(&dir), Vec::<OsString>::new(), "{line:?}");
    }
    // `--version` wins over every mistake on the line, this one too.
    let run = Command::new(BIN).args([word("--version"), odd]).env("DIACRAFT_NO_PREFS", "1").output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", text(&run.stderr));
}
