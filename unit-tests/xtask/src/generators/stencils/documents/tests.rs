use std::fs;
use std::path::{Path, PathBuf};

use super::*;

const FLOORS: Floors = Floors { stencils: 2, templates: 1 };
const PAGE_TEXT: &str = "# Stencils\n\n<!-- generated: stencils list -->\nstale\n<!-- end generated -->\n\n## Templates and checks\n\nby hand\n";
const README_TEXT: &str = "# Read me\n\n- [The list](docs/stencils.md): <!-- generated: stencils count -->stale<!-- end generated -->\n";
const ROADMAP_TEXT: &str = "# Roadmap\n\n**Stencils.** <!-- generated: stencils count -->stale<!-- end generated --> The list names them.\n";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn held(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap()
}

/// A tree of two stencils with its page, its README and its roadmap, and the facts of a run in `run`.
fn tree(name: &str) -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("xtask-documents-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "docs/stencils.md", PAGE_TEXT);
    put(&root, "README.md", README_TEXT);
    put(&root, "ROADMAP.md", ROADMAP_TEXT);
    put(&root, "crates/engine/stencil-index/basic.tsv", "stencil\tbasic\ttitle=Basic Shapes\tfolder=general\tshown=58\n");
    put(&root, "crates/engine/stencil-index/c4.tsv", "stencil\tc4\ttitle=C4 Model\tfolder=software\tshown=10\nmaster\tc4.x\tX\thidden\n");
    let run = root.join("run");
    put(&run, "page.tsv", "templates\t3\nfolder\tgeneral\tGeneral\t\nfolder\tsoftware\tSoftware\t\n");
    (root, run)
}

#[test]
fn a_stale_page_or_count_line_is_named_and_writing_makes_the_check_pass() {
    let (root, run) = tree("stale");
    let why = check(&root, &run, FLOORS).unwrap_err();
    assert!(
        why.contains("docs/stencils.md, README.md, ROADMAP.md: not what the stencil index gives") && why.contains("cargo xtask stencils"),
        "{why}"
    );
    assert_eq!(write(&root, &run, FLOORS).unwrap(), ["docs/stencils.md", "README.md", "ROADMAP.md"]);
    let page = held(&root, "docs/stencils.md");
    assert!(
        page.starts_with("# Stencils\n\n<!-- generated: stencils list -->\nDiaCraft has 2 built-in stencils with 68 masters, and the 3 templates"),
        "{page}"
    );
    assert!(page.contains("## General\n\n- Basic Shapes\n\n## Software\n\n- C4 Model\n<!-- end generated -->"), "{page}");
    assert!(page.ends_with("<!-- end generated -->\n\n## Templates and checks\n\nby hand\n"), "what stands after the block stays: {page}");
    let readme = held(&root, "README.md");
    assert!(
        readme.contains("<!-- generated: stencils count -->2 built-in stencils with 68 masters") && readme.contains("Another 1 masters"),
        "{readme}"
    );
    let roadmap = held(&root, "ROADMAP.md");
    assert!(
        roadmap.starts_with("# Roadmap\n\n**Stencils.** <!-- generated: stencils count -->2 built-in stencils with 68 masters")
            && roadmap.ends_with("<!-- end generated --> The list names them.\n"),
        "the words round the count line stay: {roadmap}"
    );
    assert_eq!(check(&root, &run, FLOORS), Ok(()));
    assert_eq!(write(&root, &run, FLOORS).unwrap(), Vec::<&str>::new(), "a second run writes nothing");
    // A change of one file's block fails the check naming that file alone.
    put(&root, "README.md", &readme.replace("68 masters", "67 masters"));
    let why = check(&root, &run, FLOORS).unwrap_err();
    assert!(why.starts_with("README.md:") && !why.contains("stencils.md"), "{why}");
    // A file with CRLF line ends is the same file.
    put(&root, "README.md", &readme.replace('\n', "\r\n"));
    assert_eq!(check(&root, &run, FLOORS), Ok(()));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_run_that_read_too_little_or_a_file_without_its_comments_writes_nothing() {
    let (root, run) = tree("refused");
    for floors in [Floors { stencils: 3, templates: 1 }, Floors { stencils: 2, templates: 4 }] {
        assert!(write(&root, &run, floors).unwrap_err().contains("fewer than"), "{floors:?}");
    }
    put(&root, "README.md", "# Read me\n");
    let why = write(&root, &run, FLOORS).unwrap_err();
    assert!(why.starts_with("README.md:") && why.contains("there is no `<!-- generated: stencils count -->`"), "{why}");
    assert_eq!(held(&root, "docs/stencils.md"), PAGE_TEXT, "nothing is written when one file cannot be made");
    fs::remove_file(root.join("README.md")).unwrap();
    assert!(check(&root, &run, FLOORS).unwrap_err().contains("README.md"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_repositorys_index_holds_more_stencils_than_the_floor_and_has_its_hidden_masters() {
    let listed = listing::read(&crate::root().join(INDEX)).unwrap();
    let counts = page::counts(&listed, 0);
    assert!(counts.stencils >= Floors::REPOSITORY.stencils, "{} stencils", counts.stencils);
    assert!(counts.hidden > 0 && counts.masters > counts.hidden, "{counts:?}");
}
