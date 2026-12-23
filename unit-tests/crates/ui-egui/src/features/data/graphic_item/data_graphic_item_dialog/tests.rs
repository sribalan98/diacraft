use super::*;

#[test]
fn a_style_chosen_keeps_the_values_changed_of_the_details_it_shares_with_the_one_before() {
    let held = vec![("Maximum Value".to_owned(), "200".to_owned()), ("Label".to_owned(), "Done".to_owned())];
    assert_eq!(
        details_for(ItemType::DataBar, "Progress bar", "Harbor Dial", &held),
        [("Minimum Value".to_owned(), "0".to_owned()), ("Maximum Value".to_owned(), "200".to_owned())]
    );
    assert!(details_for(ItemType::Text, "Text callout", "Sail Tag", &held).is_empty());
    // A value left at the default of the style before gives way to the new style's own; one that was changed stays.
    let mut callout: Vec<(String, String)> =
        default_details(ItemType::Text, "Text callout").iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect();
    callout.iter_mut().filter(|(n, _)| n == "Value Font Size").for_each(|(_, v)| "14 pt".clone_into(v));
    let bubble = details_for(ItemType::Text, "Text callout", "Bubble callout", &callout);
    let value = |name: &str| bubble.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str());
    assert_eq!((value("Value Font Size"), value("Border Type"), value("Fill Type")), (Some("14 pt"), Some("None"), Some("Filled")));
    // A value left at the default of the style before gives way to the new style's own: Data bar 2 starts with big letters.
    let progress: Vec<(String, String)> =
        default_details(ItemType::DataBar, "Progress bar").iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect();
    let bar_2 = details_for(ItemType::DataBar, "Progress bar", "Data bar 2", &progress);
    let value = |name: &str| bar_2.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str());
    assert_eq!(value("Value Font Size"), Some("14 pt"));
    assert_eq!(value("Value Position"), Some("Left"));
}
