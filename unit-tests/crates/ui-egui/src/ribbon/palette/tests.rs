use super::*;

const TEN: [&str; 10] = [
    "theme:light",
    "theme:dark",
    "theme:light",
    "theme:dark",
    "theme:accent1",
    "theme:accent2",
    "theme:accent3",
    "theme:accent4",
    "theme:accent5",
    "theme:accent6",
];

fn view_of(picks: &[&str]) -> Vec<Vec<SwatchView>> {
    // One top swatch and one shade for each column, the colour of the top swatch a grey of its place so that the swatches differ.
    picks
        .iter()
        .enumerate()
        .map(|(n, pick)| {
            let grey = u8::try_from(n * 20).unwrap();
            vec![
                SwatchView { pick: (*pick).to_owned(), tooltip: String::new(), colour: Some(Rgb(grey, grey, grey)) },
                SwatchView { pick: format!("{pick}:-25"), tooltip: String::new(), colour: Some(Rgb(grey, grey, grey)) },
            ]
        })
        .collect()
}

#[test]
fn a_swatch_a_column_repeats_is_named_with_its_place_and_no_two_swatches_of_the_menu_share_a_name() {
    let columns = view_of(&TEN);
    let names: Vec<String> = (0..10).flat_map(|c| (0..2).map(move |r| (c, r))).map(|(c, r)| theme_swatch_name("fill", &columns, c, r)).collect();
    assert_eq!(names[0], "palette.fill.theme:light");
    assert_eq!(names[1], "palette.fill.theme:light:-25");
    assert_eq!(names[4], "palette.fill.theme:light@3", "the third column repeats the first");
    assert_eq!(names[5], "palette.fill.theme:light:-25@3");
    assert_eq!(names[6], "palette.fill.theme:dark@4");
    assert_eq!(names[8], "palette.fill.theme:accent1");
    let mut seen = names.clone();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), names.len(), "every swatch has a name of its own: {names:?}");
    // A palette with no repeat names every swatch as it always did.
    let accents = view_of(&TEN[4..]);
    assert!((0..accents.len()).all(|c| !theme_swatch_name("line", &accents, c, 0).contains('@')));
}

#[test]
fn use_default_shows_the_first_accent_for_a_fill_and_the_dark_colour_for_a_line_and_for_text_whichever_column_they_are_in() {
    let view = PaletteView { columns: view_of(&TEN), variants: Vec::new(), standard: Vec::new() };
    assert_eq!(default_swatch(&view, "fill"), Some(Rgb(80, 80, 80)), "Accent 1 is the fifth column");
    assert_eq!(default_swatch(&view, "line"), Some(Rgb(20, 20, 20)), "Dark is the second column, the first of the two");
    assert_eq!(default_swatch(&view, "color"), Some(Rgb(20, 20, 20)));
    // A palette with no such column has none to show.
    let none = PaletteView { columns: view_of(&["theme:light"]), variants: Vec::new(), standard: Vec::new() };
    assert_eq!(default_swatch(&none, "fill"), None);
}
