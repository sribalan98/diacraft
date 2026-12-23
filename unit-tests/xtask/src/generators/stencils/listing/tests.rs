use std::fs;
use std::path::PathBuf;

use super::*;

/// An empty folder of the test's own under the temporary folder, holding `files`.
fn index(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-listing-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (file, text) in files {
        fs::write(dir.join(file), text).unwrap();
    }
    dir
}

#[test]
fn each_stencil_has_its_title_folders_shown_masters_and_hidden_ones() {
    let dir = index(
        "read",
        &[
            (
                "arrows.tsv",
                "# the index\nstencil\tarrows\ttitle=Arrow Shapes\tfolder=flowchart\talso=business-process\tdefault\tshown=2\nfile\tx\t1\ty\nmember\ta.b\n\
                 master\ta.one\thidden\tsize=1:1\nmaster\ta.two\tTwo\thidden\nmaster\ta.three\tThree\thidden\tscaled\n",
            ),
            ("flowers.tsv", "bundled\tflowers\ttitle=Flowers\tfolder=maps\tshown=3\nentry\t1\tA\tsize=1:1\nentry\t2\tB\thidden\n"),
            ("_catalogue.tsv", "arrows\nflowers\n"),
            ("readme.md", "stencil\tnot-read"),
        ],
    );
    let listed = read(&dir).unwrap();
    assert_eq!(
        listed,
        [
            Listed {
                id: "arrows".into(),
                title: "Arrow Shapes".into(),
                folder: "flowchart".into(),
                also: vec!["business-process".into()],
                shown: 2,
                // A master whose name is the word `hidden` is not hidden for it: the flags follow the id and the name.
                hidden: 2
            },
            Listed { id: "flowers".into(), title: "Flowers".into(), folder: "maps".into(), also: Vec::new(), shown: 3, hidden: 1 },
        ]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_that_does_not_say_its_stencil_is_refused_in_words() {
    for (text, said) in [
        ("master\ta.one\tOne\n", "no `stencil` line"),
        ("stencil\ta\ttitle=A\tfolder=f\n", "no id, title, folder or count"),
        ("stencil\ta\ttitle=A\tshown=1\n", "no id, title, folder or count"),
        ("stencil\ta\tfolder=f\tshown=1\n", "no id, title, folder or count"),
        ("stencil\ta\ttitle=A\tfolder=f\tshown=many\n", "no id, title, folder or count"),
        ("stencil\ta\ttitle=A\tfolder=f\tshown=1\nbundled\ta\ttitle=A\tfolder=f\tshown=1\n", "a second `stencil` line"),
    ] {
        let dir = index("refused", &[("a.tsv", text)]);
        let why = read(&dir).unwrap_err();
        assert!(why.contains(said) && why.starts_with("a.tsv"), "{text:?}: {why}");
        fs::remove_dir_all(&dir).unwrap();
    }
    let dir = index("gone", &[]);
    assert!(read(&dir.join("none")).unwrap_err().contains("is not a folder"));
    fs::remove_dir_all(&dir).unwrap();
}
