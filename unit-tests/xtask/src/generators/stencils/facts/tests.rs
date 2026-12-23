use super::*;

#[test]
fn the_facts_are_the_folders_by_id_and_the_number_of_templates() {
    let text =
        "# facts\ntemplates\t95\nfolder\tbusiness\tBusiness\t\nfolder\torg-chart\tOrganization Chart\tbusiness\nfolder\tbusiness\tBusiness\t\n";
    let facts = parse(text).unwrap();
    assert_eq!(facts.templates, 95);
    assert_eq!(facts.folders.len(), 2, "a folder written twice the same way is one folder");
    assert_eq!(facts.folders.get("org-chart"), Some(&Folder { name: "Organization Chart".into(), parent: Some("business".into()) }));
    assert_eq!(facts.folders.get("business"), Some(&Folder { name: "Business".into(), parent: None }));
}

#[test]
fn facts_that_say_no_folder_no_count_or_a_folder_two_ways_are_refused_in_words() {
    for (text, said) in [
        ("folder\ta\tA\t\n", "no number of templates"),
        ("templates\t3\n", "no folder"),
        ("templates\tmany\nfolder\ta\tA\t\n", "line 1: not `templates`"),
        ("templates\t3\nfolder\ta\tA\n", "line 2: not"),
        ("templates\t3\nfolder\t\tA\t\n", "line 2: not"),
        ("templates\t3\nfolder\ta\tA\t\nfolder\ta\tB\t\n", "the folder `a` is named two ways"),
        ("templates\t3\nother\tx\n", "line 2: not"),
    ] {
        let why = parse(text).unwrap_err();
        assert!(why.contains(said), "{text:?}: {why}");
    }
    assert!(read(Path::new("/nothing-is-here")).unwrap_err().contains("page.tsv"), "a run that wrote no facts is refused");
}
