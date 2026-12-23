use super::*;

#[test]
fn the_file_says_the_number_of_templates_and_every_folder_with_its_parent() {
    let dir = std::env::temp_dir().join(format!("diacraft-stencil-gen-{}-facts", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    write(&dir).unwrap();
    let text = std::fs::read_to_string(dir.join(NAME)).unwrap();
    let templates = template::templates().len();
    assert!(templates >= 90, "{templates} templates");
    assert!(text.starts_with(&format!("templates\t{templates}\n")), "{text}");
    for folder in
        ["folder\tbusiness\tBusiness\t\n", "folder\torg-chart\tOrganization Chart\tbusiness\n", "folder\twireframe\tWireframe\tsoftware-database\n"]
    {
        assert!(text.contains(folder), "{folder:?}: {text}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_folder_that_would_break_the_line_is_refused() {
    assert!(line("a", "b\tc", "").unwrap_err().contains("\"a\""));
    assert!(line("a", "b", "c\n").is_err());
    assert_eq!(line("a", "b", "").unwrap(), "folder\ta\tb\t\n");
}
