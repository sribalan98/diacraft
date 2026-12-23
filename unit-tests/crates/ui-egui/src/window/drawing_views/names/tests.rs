use super::*;

#[test]
fn the_lowest_number_nobody_has_is_taken_and_a_full_set_has_none() {
    assert_eq!(lowest_free_number(&[]), Some(1));
    assert_eq!(lowest_free_number(&[1]), Some(2));
    assert_eq!(lowest_free_number(&[2, 3]), Some(1), "a number a closed view left is used first");
    assert_eq!(lowest_free_number(&[1, 3]), Some(2));
    assert_eq!(lowest_free_number(&[1, 2, 3, 4, 5, 6, 7]), Some(8));
    assert_eq!(lowest_free_number(&[1, 2, 3, 4, 5, 6, 7, 8]), None);
}

#[test]
fn a_drawing_with_one_view_has_no_number_and_with_several_each_view_has_one() {
    assert_eq!(suffix(1, false), "");
    assert_eq!(suffix(2, true), ":2");
}

/// One unit of width for each character: the room of a tab is counted in characters here.
fn width(text: &str) -> f32 {
    text.chars().count() as f32
}

#[test]
fn a_name_that_fits_is_whole() {
    assert_eq!(fit("plan.vsdx", ":2", 20.0, width), "plan.vsdx:2");
    assert_eq!(fit("plan.vsdx", "", 9.0, width), "plan.vsdx");
}

#[test]
fn a_long_name_is_cut_before_the_number_and_never_through_it() {
    let name = "a very long drawing name.vsdx";
    let shown = fit(name, ":2", 14.0, width);
    assert!(shown.ends_with("\u{2026}:2"), "{shown}");
    assert_eq!(shown, "a very long\u{2026}:2");
    assert!(width(&shown) <= 14.0);
    // Any room, down to none: the number is whole, and the ellipsis is there when the name is not.
    for room in 0..=30 {
        let shown = fit(name, ":12", room as f32, width);
        assert!(shown.ends_with(":12"), "{room}: {shown}");
        assert!(shown == format!("{name}:12") || shown.contains('\u{2026}'), "{room}: {shown}");
    }
}

#[test]
fn a_cut_leaves_no_blank_before_the_ellipsis() {
    assert_eq!(fit("ab cd", ":2", 5.0, width), "ab\u{2026}:2");
}

/// The answer a search from the whole name down, one character at a time, gives.
fn by_hand(name: &str, suffix: &str, room: f32, width: &dyn Fn(&str) -> f32) -> String {
    let whole = format!("{name}{suffix}");
    if width(&whole) <= room {
        return whole;
    }
    let mut kept: Vec<char> = name.chars().collect();
    while !kept.is_empty() {
        kept.pop();
        let cut = format!("{}\u{2026}{suffix}", kept.iter().collect::<String>().trim_end());
        if width(&cut) <= room {
            return cut;
        }
    }
    format!("\u{2026}{suffix}")
}

#[test]
fn fit_agrees_with_a_search_character_by_character() {
    let spaces_narrower = |text: &str| text.chars().map(|c| if c == ' ' { 0.5 } else { 1.0 }).sum::<f32>();
    for length in 1..=60 {
        let name: String = (0..length).map(|i| if i % 2 == 0 { ' ' } else { 'a' }).collect();
        let suffix = ":2";
        let whole = format!("{name}{suffix}");
        let mut room = 0.0;
        while room <= spaces_narrower(&whole) {
            assert_eq!(fit(&name, suffix, room, spaces_narrower), by_hand(&name, suffix, room, &spaces_narrower), "name {name:?} at {room}");
            room += 0.5;
        }
    }
}
