use super::*;

#[test]
fn the_files_a_settings_file_holds_are_brought_to_what_the_window_keeps() {
    let long = "x".repeat(PATH_MAX + 1);
    let exact = "y".repeat(PATH_MAX);
    let mut list: Vec<String> = ["", "  ", " a.csv ", "a.csv", "b\n.csv", long.as_str(), exact.as_str()].map(str::to_owned).to_vec();
    list.extend((0..20).map(|n| format!("n{n}.xlsx")));
    let kept = tidy_files(&list);
    assert_eq!(kept.len(), MOST_RECENT);
    assert_eq!(
        kept[..3],
        ["a.csv".to_owned(), exact, "n0.xlsx".to_owned()],
        "trimmed, once, the newest place, and a path of the most characters stays"
    );
    assert_eq!(Recent::from_stored(&list).paths(), kept);
    assert_eq!(tidy_files(&kept), kept, "a list that was brought in is whole");
    // A file with a very long list costs a bounded look.
    let many: Vec<String> = (0..100_000).map(|n| format!("{n}.csv")).collect();
    assert_eq!(tidy_files(&many).len(), MOST_RECENT);
    assert!(tidy_files(&[]).is_empty());
}

#[test]
fn a_file_with_no_name_is_not_remembered() {
    let mut recent = Recent::default();
    recent.remember("");
    assert!(recent.paths().is_empty());
    recent.remember("a.csv");
    recent.remember("");
    assert_eq!(recent.paths(), ["a.csv"]);
}
