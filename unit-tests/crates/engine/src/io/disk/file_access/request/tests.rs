use std::ffi::OsString;

use super::*;

/// Reads `args` as a parser would: each argument is offered to the request, and what it does not take is returned.
fn read(args: &[&str]) -> Result<(RootRequest, Vec<String>), String> {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut request, mut left, mut rest) = (RootRequest::default(), Vec::new(), args.iter());
    while let Some(arg) = rest.next() {
        if !request.flag(arg, &mut rest)? {
            left.push(arg.clone());
        }
    }
    Ok((request, left))
}

fn folders(list: &[PathBuf]) -> Vec<&str> {
    list.iter().map(|p| p.to_str().unwrap()).collect()
}

#[test]
fn a_flag_is_written_with_its_folder_after_it_or_after_an_equals_sign_and_may_be_repeated() {
    let (request, left) = read(&["--automation-read-root", "a", "--automation-read-root=b", "--automation-write-root", "w", "--headless"]).unwrap();
    assert_eq!(folders(request.read()), ["a", "b"]);
    assert_eq!(folders(request.write()), ["w"]);
    assert_eq!(left, ["--headless"], "what is not a root flag is left to the parser");
    assert!(!request.is_empty());
    assert!(read(&["--headless"]).unwrap().0.is_empty());
    // A name that only starts like a flag is no flag.
    assert_eq!(read(&["--automation-read-roots", "a"]).unwrap().1, ["--automation-read-roots", "a"]);
}

#[test]
fn a_flag_with_no_folder_an_empty_one_or_too_many_is_an_error_in_words() {
    for (args, words) in [
        (&["--automation-read-root"][..], "--automation-read-root needs a folder"),
        (&["--automation-write-root"][..], "--automation-write-root needs a folder"),
        (&["--automation-read-root="][..], "empty"),
        (&["--automation-write-root", ""][..], "empty"),
    ] {
        let error = read(args).unwrap_err();
        assert!(error.contains(words), "{args:?}: {error}");
    }
    let many: Vec<String> = (0..=MOST_ROOTS).flat_map(|n| ["--automation-read-root".to_owned(), format!("d{n}")]).collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    let error = read(&refs).unwrap_err();
    assert!(error.contains("more than 64 times"), "{error}");
}

#[test]
fn the_environment_fills_a_kind_that_no_flag_gave() {
    let list = |names: &[&str]| std::env::join_paths(names).unwrap();
    let (read_env, write_env) = (list(&["e1", "e2"]), list(&["w1"]));
    let flags = read(&["--automation-read-root", "f"]).unwrap().0;
    let request = flags.with_environment(Some(&read_env), Some(&write_env));
    assert_eq!(folders(request.read()), ["f"], "a flag of the kind wins over the environment");
    assert_eq!(folders(request.write()), ["w1"], "and the environment gives the kind the flags did not");
    let from_environment = RootRequest::default().with_environment(Some(&read_env), None);
    assert_eq!(folders(from_environment.read()), ["e1", "e2"]);
    assert!(from_environment.write().is_empty());
    assert!(RootRequest::default().with_environment(None, None).is_empty());
}

#[test]
fn an_empty_entry_in_a_list_is_no_folder() {
    // `PATH` reads an empty entry as the current folder; a root is never that by a slip of a colon.
    let with_gaps = std::env::join_paths(["a", "", "b", ""]).unwrap_or_else(|_| OsString::from("a::b:"));
    let request = RootRequest::default().with_environment(Some(&with_gaps), Some(OsStr::new("")));
    assert_eq!(folders(request.read()), ["a", "b"]);
    assert!(request.write().is_empty(), "an empty variable is no variable");
}

#[test]
fn the_roots_are_made_when_the_folders_are_there_and_none_is_none() {
    assert!(RootRequest::default().open().unwrap().is_none());
    let here = std::env::temp_dir();
    let mut request = RootRequest::default();
    request.read.push(here.clone());
    request.write.push(here);
    let roots = request.open().unwrap().unwrap();
    assert_eq!((roots.read_roots().len(), roots.write_roots().len()), (1, 1));
    request.read.push(PathBuf::from("/no/such/folder/anywhere"));
    let error = request.open().unwrap_err();
    assert!(error.starts_with("cannot use the automation read root"), "{error}");
    // Too many from the environment is told, and not cut.
    let names: Vec<String> = (0..=MOST_ROOTS + 5).map(|n| format!("e{n}")).collect();
    let long = std::env::join_paths(&names).unwrap();
    let request = RootRequest::default().with_environment(Some(&long), None);
    assert_eq!(request.read().len(), MOST_ROOTS + 1);
    assert!(request.open().unwrap_err().contains("at most 64"), "told as too many");
}

#[test]
fn the_flags_and_variables_are_the_documented_ones() {
    assert_eq!((READ_FLAG, WRITE_FLAG), ("--automation-read-root", "--automation-write-root"));
    assert_eq!((READ_ENV, WRITE_ENV), ("DIACRAFT_AUTOMATION_READ_ROOT", "DIACRAFT_AUTOMATION_WRITE_ROOT"));
}
