use diacraft_container::ContainerError;

use super::*;

fn nothing() -> HeldMemory {
    HeldMemory::default()
}

fn something() -> HeldMemory {
    HeldMemory { drawing: 700, stencils: 30, process: 900 }
}

#[test]
fn each_refusal_is_a_kind_of_trouble_and_a_sentence_that_holds_nothing_of_the_file() {
    let cases: Vec<(NativeError, OpenProblem)> = vec![
        (NativeError::NotNative, OpenProblem::NotAPackage),
        (NativeError::NewerMajor { major: 2, minor: 0 }, OpenProblem::NotAPackage),
        (NativeError::RequiredRole("x".into()), OpenProblem::NotAPackage),
        (NativeError::Damaged("entry_missing"), OpenProblem::Damaged),
        (NativeError::TooLarge("the file is larger than a DiaCraft file may be"), OpenProblem::TooBig),
        (NativeError::Container(ContainerError::NotZip), OpenProblem::NotAPackage),
        (NativeError::Container(ContainerError::ZipCorrupt { detail: "x".into() }), OpenProblem::Damaged),
        (NativeError::Container(ContainerError::TooManyParts { limit: 5 }), OpenProblem::TooBig),
        (NativeError::Codec(CodecError::Limit { what: "pages", max: 1_000 }), OpenProblem::TooBig),
        (NativeError::Codec(CodecError::Malformed { part: "page".into(), why: "x" }), OpenProblem::Damaged),
    ];
    for (error, want) in cases {
        assert_eq!(problem(&error, &nothing()), want, "{error}");
        let words = refused(&error, &nothing(), 0);
        assert!(words.contains(error.class()), "the class is in the words: {words}");
        assert!(!words.contains('\n'), "{words}");
    }
}

#[test]
fn a_file_that_requires_a_part_is_a_drawing_that_this_build_cannot_open_and_not_a_file_that_is_no_drawing() {
    let words = refused(&NativeError::RequiredRole("layers".into()), &nothing(), 0);
    assert!(words.contains("\"layers\"") && words.ends_with("this DiaCraft cannot open it (required_role)"), "{words}");
    assert!(!words.contains("not a drawing file") && !words.contains("damaged"), "{words}");
    // A file that is no package is the one that is called what it is.
    assert!(refused(&NativeError::NotNative, &nothing(), 0).starts_with("this is not a drawing file"));
}

#[test]
fn a_newer_version_is_named_and_is_not_called_damage() {
    let words = refused(&NativeError::NewerMajor { major: 2, minor: 0 }, &nothing(), 0);
    assert!(words.contains("made by a newer DiaCraft (format 2.0)") && !words.contains("damaged"), "{words}");
}

#[test]
fn a_refusal_for_memory_says_what_is_held_when_something_is_and_is_otherwise_as_it_always_was() {
    let memory =
        NativeError::TooLarge("the file needs more memory to open than is free: the drawing and the other files that are open leave no room for it");
    let model = NativeError::Codec(CodecError::Limit { what: "bytes of the model in memory", max: 1_000 });
    let blobs = NativeError::Codec(CodecError::Limit { what: "bytes of pictures and parts in the drawing", max: 1_000 });
    let items = NativeError::Codec(CodecError::Limit { what: "items in the drawing", max: 1_000 });
    for error in [&memory, &model, &blobs] {
        // Nothing held: the file is too big, as it always was.
        assert_eq!(problem(error, &nothing()), OpenProblem::TooBig, "{error}");
        assert!(refused(error, &nothing(), 0).starts_with("this file is too big to open safely"));
        // Something held: there is not enough memory beside it, and what is held is said, in the engine's numbers.
        assert_eq!(problem(error, &something()), OpenProblem::OutOfMemory, "{error}");
        let text = refused(error, &something(), 0);
        assert!(text.starts_with("not enough memory beside what is open") && text.ends_with(&something().words_of(READ_BUDGET)), "{text}");
        // The budget named is the one a `.diacraft` read is held to ([`READ_BUDGET`]), by its value, and not the other of the two figures it is the smaller of (the
        // process's budget, which is the VSDX reader's, and the package's own): they differ, so the words tell them apart.
        let other = diacraft_native::MAX_MEMORY.max(diacraft_vsdx::MAX_MEMORY);
        assert!(text.contains(&format!("of the {READ_BUDGET} bytes")) && !text.contains(&other.to_string()), "{text}");
    }
    // A refusal that is not for memory is not told as one, whatever is held.
    assert_eq!(problem(&items, &something()), OpenProblem::TooBig);
    assert!(refused(&items, &something(), 0).starts_with("this file is too big to open safely"));
    let elsewhere = HeldMemory { drawing: 0, stencils: 0, process: 5 };
    assert_eq!(problem(&memory, &elsewhere), OpenProblem::OutOfMemory, "what another session holds is held");
}

#[test]
fn the_budget_a_refusal_names_is_the_most_a_read_is_held_to_and_is_never_more_than_the_process_or_the_package_allows() {
    // The two figures differ (the package's is the larger), so a sentence that names one is not the sentence that names the other.
    assert_ne!(diacraft_native::MAX_MEMORY, diacraft_vsdx::MAX_MEMORY);
    // The budget is the smaller of the two: never more than either, and one of them.
    assert_eq!(READ_BUDGET, diacraft_native::MAX_MEMORY.min(diacraft_vsdx::MAX_MEMORY));
    // A read that reserved all of the process's budget (nothing else is held) is held to the figure the words name, and one given more than that could ever be is too.
    assert_eq!(limits_with(diacraft_vsdx::MAX_MEMORY).max_memory, READ_BUDGET);
    assert_eq!(limits_with(u64::MAX).max_memory, READ_BUDGET);
    // Less than that is what was reserved, and every other limit is the package's own.
    assert_eq!(limits_with(1_000), Limits { max_memory: 1_000, ..Limits::default() });
    assert_eq!(limits_with(0).max_memory, 0);
    // A refusal beside a read that is running names the same figure as one beside what is held.
    let memory =
        NativeError::TooLarge("the file needs more memory to open than is free: the drawing and the other files that are open leave no room for it");
    let waiting = refused(&memory, &something(), 1_234);
    assert!(waiting.contains(&format!("holds 1234 of the {READ_BUDGET} bytes that reading a file may use at once")), "{waiting}");
    let other = diacraft_native::MAX_MEMORY.max(diacraft_vsdx::MAX_MEMORY);
    assert!(!waiting.contains(&other.to_string()), "{waiting}");
}
