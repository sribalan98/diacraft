use super::*;

/// A folder of files for one test, removed when the test is done.
struct Tree(PathBuf);

impl Tree {
    fn new(name: &str, files: &[&str]) -> Tree {
        let root = std::env::temp_dir().join(format!("diacraft-testkit-sources-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for rel in files {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, format!("// {rel}\n")).unwrap();
        }
        Tree(root)
    }

    /// The names of the files that `module_sources` finds, from the root of the tree.
    fn found(&self, module: &str, at_least: usize) -> Vec<String> {
        let found = module_sources(&self.0.join(module), at_least);
        found.iter().map(|(path, _)| path.strip_prefix(&self.0).unwrap().display().to_string()).collect()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_module_is_its_file_and_its_folder_without_their_tests() {
    let tree = Tree::new(
        "module",
        &[
            "src/write.rs",
            "src/write/b.rs",
            "src/write/a/deep.rs",
            "src/write/tests.rs",
            "src/write/a/deep_tests.rs",
            "src/write/a/tests/more.rs",
            "src/write/kani_proofs.rs",
            "src/write/notes.md",
            "src/writer.rs",
        ],
    );
    assert_eq!(tree.found("src/write", 3), ["src/write/a/deep.rs", "src/write/b.rs", "src/write.rs"]);
    let text = module_text(&tree.0.join("src/write"), 1);
    for part in ["// src/write.rs", "// src/write/b.rs", "// src/write/a/deep.rs"] {
        assert!(text.contains(part), "{text}");
    }
    assert!(!text.contains("tests.rs") && !text.contains("writer"), "{text}");
}

#[test]
fn a_folder_with_no_file_beside_it_and_a_file_with_no_folder_are_modules() {
    let tree = Tree::new("shapes", &["src/lib.rs", "src/view.rs", "src/view/tests.rs"]);
    assert_eq!(tree.found("src", 2), ["src/lib.rs", "src/view.rs"]);
    assert_eq!(tree.found("src/view", 1), ["src/view.rs"]);
}

#[test]
#[should_panic(expected = "did the module move?")]
fn fewer_files_than_the_floor_fail() {
    Tree::new("floor", &["src/write.rs", "src/write/b.rs"]).found("src/write", 3);
}

#[test]
#[should_panic(expected = "did the module move?")]
fn a_module_that_is_not_there_fails_even_with_no_floor() {
    Tree::new("gone", &["src/write.rs"]).found("src/read", 0);
}
