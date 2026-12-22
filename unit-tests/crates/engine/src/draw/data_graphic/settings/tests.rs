use super::*;

fn with(value: &str) -> Item {
    let mut item = Item::new(ItemType::Text, "{A}");
    item.details = vec![("Callout Width".to_owned(), value.to_owned())];
    item
}

#[test]
fn a_length_is_in_inches_unless_it_says_points_and_is_held_in_its_bounds() {
    for (text, want) in
        [("0.5", 0.5), ("0.5 in", 0.5), ("0.5IN", 0.5), ("36 pt", 0.5), ("-1", -1.0), ("900", 20.0), ("wide", 0.25), ("", 0.25), ("µ", 0.25)]
    {
        assert_eq!(inches(&with(text), "callout width", 0.25, (-20.0, 20.0)), want, "{text:?}");
    }
}

#[test]
fn a_size_of_letters_is_in_points() {
    for (text, want) in [("8 pt", 8.0), ("12pt", 12.0), ("10", 10.0), ("0", 1.0), ("1000 pt", 200.0), ("big", 8.0), ("é", 8.0)] {
        assert_eq!(points(&with(text), "Callout Width", 8.0), want, "{text:?}");
    }
}

#[test]
fn an_offset_is_one_of_three_words() {
    for (text, want) in [("Left", -1.0), ("right", 1.0), ("None", 0.0), ("", 0.0), ("0.5 in", 0.0), ("é", 0.0)] {
        let mut item = Item::new(ItemType::Text, "{A}");
        item.details = vec![("Callout Offset".to_owned(), text.to_owned())];
        assert_eq!(callout_way(&item), want, "{text:?}");
    }
}

#[test]
fn the_amount_of_an_offset_is_an_eighth_of_an_inch_on_a_us_drawing_and_3_mm_on_a_metric_one() {
    assert_eq!(offset_amount(Units::Us), 0.125);
    assert!((offset_amount(Units::Metric) * 25.4 - 3.0).abs() < 1.0e-12);
    assert!((offset_amount(Units::Metric) - 0.118_110_236_220_472_45).abs() < 1.0e-15);
}

#[test]
fn a_table_has_each_row_and_caption_once_and_every_list_its_default_among_its_choices() {
    let more = [&BAR_1[..], &BAR_2[..], &BAR_3[..], &BAR_4[..], &CIRCLE[..], &STARS[..], &GRAPH[..], &PEOPLE[..], &THERMOMETER[..], &BAR_MORE[..]];
    for table in [&TEXT_CALLOUT[..], &DATA_BAR[..], &NUMBER_DESIGN[..]].into_iter().chain(more) {
        for (n, detail) in table.iter().enumerate() {
            assert!(table.iter().skip(n + 1).all(|d| d.row != detail.row && d.caption != detail.caption), "{}", detail.caption);
            assert!(detail.choices.is_empty() || detail.choices.contains(&detail.default), "{}", detail.caption);
        }
    }
    assert_eq!(of_caption(ItemType::Text, "fill type").map(|d| d.row), Some("msvCalloutPropFill"));
    assert_eq!(of_caption(ItemType::DataBar, "Minimum Value").map(|d| d.row), Some("msvCalloutPropMin"));
    assert!(of_caption(ItemType::IconSet, "Label").is_none());
}
