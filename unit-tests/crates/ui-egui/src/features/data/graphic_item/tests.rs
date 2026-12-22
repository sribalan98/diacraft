use super::*;

#[test]
fn the_styles_offered_are_the_ones_built_and_the_one_an_item_has() {
    assert_eq!(offered_styles(ItemType::Text, "Text callout"), ItemType::Text.styles());
    assert_eq!(offered_styles(ItemType::DataBar, "Progress bar"), ItemType::DataBar.styles());
    assert_eq!(offered_styles(ItemType::IconSet, "Boxes").len(), 18);
    assert!(offered_styles(ItemType::ColorByValue, "").is_empty());
}

#[test]
fn a_data_bar_shows_a_default_label_in_brackets_and_a_further_field_by_its_label() {
    assert_eq!(detail_shown(ItemType::DataBar, "Label", "Default"), "[Default]");
    assert_eq!(detail_shown(ItemType::DataBar, "Callout Width", "0"), "0");
    assert_eq!(detail_shown(ItemType::DataBar, "Field 2", "{Cost}"), "Cost");
    assert_eq!(detail_shown(ItemType::DataBar, "Field 3", "[Not used]"), "[Not used]");
    assert_eq!(detail_shown(ItemType::Text, "Label", "Default"), "[Default]");
}

#[test]
fn the_picture_of_a_rules_icon_is_the_icon_without_the_paper_round_it() {
    for number in 1..=5 {
        let image = icon_image("Faces", number, 110).unwrap();
        let [width, height] = image.size;
        // The paper of a page is white in every channel.
        let inked = |x: usize, y: usize| image.pixels.get(y * width + x).is_none_or(|p| p.to_array() != [255; 4]);
        assert!((0..height).any(|y| inked(0, y)) && (0..height).any(|y| inked(width - 1, y)), "icon {number}: ink reaches both sides");
        assert!((0..width).any(|x| inked(x, 0)) && (0..width).any(|x| inked(x, height - 1)), "icon {number}: ink reaches the top and the foot");
        assert!(width >= 20 && height >= 20, "icon {number} is {width} by {height}");
    }
}

#[test]
fn the_picture_of_an_icon_of_a_set_drawn_by_the_engine_holds_its_ink() {
    for number in 1..=5 {
        let image = icon_image("Icon set 3", number, 110).unwrap();
        assert!(image.pixels.iter().any(|p| p.to_array() != [255; 4]), "icon {number}");
    }
}

#[test]
fn the_rows_of_a_new_item_stand_in_ascending_order_numbers_by_value_before_the_other_values() {
    let sorted = ascending(["b", "10", "A", "9", "2.5", "-1", "a"].map(String::from).to_vec());
    assert_eq!(sorted, ["-1", "2.5", "9", "10", "A", "a", "b"]);
}

#[test]
fn a_number_field_starts_with_both_tables_and_any_other_field_with_the_unique_rows_alone() {
    let values = ["250", "5", "12"].map(String::from).to_vec();
    let (unique, ranges) = starting_tables(values.clone(), true);
    assert_eq!(unique.iter().map(|a| a.matches.clone()).collect::<Vec<_>>(), ["5", "12", "250"].map(|v| Matches::Value(v.to_owned())));
    let bounds: Vec<(String, String)> = ranges
        .iter()
        .filter_map(|a| match &a.matches {
            Matches::Range { from, to } => Some((from.clone(), to.clone())),
            Matches::Value(_) => None,
        })
        .collect();
    assert_eq!(bounds, new_ranges(&values));
    assert_eq!(bounds.first().map(|(from, to)| (from.as_str(), to.as_str())), Some(("225", "300")));
    assert!(ranges.iter().all(|a| a.fill.is_empty()), "a range has no colour of its own");
    assert!(starting_tables(values, false).1.is_empty());
}

#[test]
fn an_element_name_is_the_words_in_lower_case_joined_by_dashes() {
    assert_eq!(slug("Traffic signal 1"), "traffic-signal-1");
    assert_eq!(slug("Filled circles"), "filled-circles");
}
