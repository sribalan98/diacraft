use super::*;

fn skip(kind: SkipKind, count: usize) -> Skipped {
    Skipped { kind, count, first: "shape 4: x".to_owned() }
}

#[test]
fn a_sentence_that_is_no_longer_true_leaves_the_notes_and_the_rest_stay() {
    let gone = "the stencil `Flowers` was not opened: Flowers is not loaded yet.";
    let other = "the stencil `Fruit` was not opened: Fruit is not loaded yet.";
    for (note, left) in [
        (gone.to_owned(), None),
        (format!("{gone}; {other}"), Some(other.to_owned())),
        (format!("{other}; {gone}"), Some(other.to_owned())),
        (format!("{other}; {gone}; 1 stencil name in the file was not opened"), Some(format!("{other}; 1 stencil name in the file was not opened"))),
        (other.to_owned(), Some(other.to_owned())),
    ] {
        let mut warnings = vec!["a page has no part".to_owned(), note.clone()];
        let mut total = 5;
        forget_sentence(&mut warnings, &mut total, gone);
        let expected: Vec<String> = ["a page has no part".to_owned()].into_iter().chain(left.clone()).collect();
        assert_eq!(warnings, expected, "{note}");
        assert_eq!(total, if left.is_some() { 5 } else { 4 }, "{note}");
    }
    let mut warnings = vec!["a".to_owned()];
    let mut total = 0;
    forget_sentence(&mut warnings, &mut total, "");
    assert_eq!((warnings.len(), total), (1, 0), "an empty sentence takes nothing");
}

#[test]
fn a_count_and_a_noun_agree_and_the_sentence_says_what_is_missing() {
    let lines = from_render(&[skip(SkipKind::MetafilePlaceholder, 12)]);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "12 pictures not shown yet (EMF or WMF)");
    assert_eq!(lines[0].group, Group::NotShown);
    assert_eq!(from_render(&[skip(SkipKind::MetafilePlaceholder, 1)])[0].text, "1 picture not shown yet (EMF or WMF)");
}

/// The faces a stand-in drew are in the line itself, the count is of text blocks, and the old catch-all does not say "stand-in font".
#[test]
fn a_font_a_stand_in_drew_is_named_in_the_line_and_a_cut_is_not_called_a_stand_in() {
    let named = from_render(&[Skipped { kind: SkipKind::FaceStandIn, count: 7, first: "Liberation Sans (drawn in Ubuntu Light)".to_owned() }]);
    assert_eq!(named.len(), 1);
    assert_eq!(
        named[0].text,
        "7 text blocks drawn in a stand-in font, as the font the file names is not on this machine: Liberation Sans (drawn in Ubuntu Light)"
    );
    assert_eq!((named[0].group, named[0].detail.as_deref()), (Group::Approximate, None));
    let one = from_render(&[Skipped { kind: SkipKind::FaceStandIn, count: 1, first: String::new() }]);
    assert_eq!(one[0].text, "1 text block drawn in a stand-in font, as the font the file names is not on this machine");
    let cut = from_render(&[skip(SkipKind::TextNote, 2)]);
    assert_eq!(cut[0].text, "2 text blocks cut short or laid out approximately");
    assert!(cut[0].detail.as_deref().is_some_and(|d| d.starts_with("For example: ")));
}

#[test]
fn a_line_with_no_direction_has_its_own_sentence_and_is_not_a_stand_in() {
    let one = from_render(&[skip(SkipKind::LineEndNoDirection, 1)]);
    assert_eq!(one[0].text, "1 line with no length to point along, so its line end is left off");
    assert_eq!(one[0].group, Group::NotShown, "the line end is not drawn, which a stand-in would be");
    assert_eq!(
        from_render(&[skip(SkipKind::LineEndNoDirection, 3)])[0].text,
        "3 lines with no length to point along, so their line ends are left off"
    );
    let stand_in = from_render(&[skip(SkipKind::LineEndApproximate, 1)]);
    assert_eq!(stand_in[0].group, Group::Approximate);
    assert!(!stand_in[0].text.contains("no length"), "{stand_in:?}");
}

/// A custom line end (254) is drawn from its master, and the renderer notes one only when the master cannot be drawn as a line end
/// (it names no master, is no line end, has no geometry, is past the caps, or has no height) and line end number 4 is drawn in its place. So the sentence says what was
/// drawn and why, and it sits among the stand-ins and not among the shapes left out.
#[test]
fn a_custom_line_end_that_falls_back_says_it_is_drawn_as_number_4_and_is_a_stand_in() {
    let one = from_render(&[skip(SkipKind::CustomLineEnd, 1)]);
    assert_eq!(one[0].text, "1 custom line end drawn as line end number 4, because its master cannot be drawn as a line end");
    assert_eq!(one[0].group, Group::Approximate, "a stand-in is drawn, so it is not among what is not shown");
    let many = from_render(&[skip(SkipKind::CustomLineEnd, 3)]);
    assert_eq!(many[0].text, "3 custom line ends drawn as line end number 4, because their masters cannot be drawn as line ends");
    assert_eq!(many[0].group, Group::Approximate);
    for line in one.iter().chain(&many) {
        assert!(!line.text.contains("not drawn"), "the end is drawn: {line:?}");
    }
}

/// Every line end from 0 to 45 is drawn as its own art, so a line end the renderer notes (a size no source measures, or a size
/// class outside 0 to 6 drawn as class 2) is a size DiaCraft estimated, and the sentence must not say another kind of end was drawn in its place.
#[test]
fn a_line_end_drawn_at_an_estimated_size_says_that_and_not_that_another_kind_was_drawn() {
    let one = from_render(&[skip(SkipKind::LineEndApproximate, 1)]);
    assert_eq!(one[0].text, "1 line end drawn at a size DiaCraft had to estimate");
    assert_eq!(from_render(&[skip(SkipKind::LineEndApproximate, 4)])[0].text, "4 line ends drawn at a size DiaCraft had to estimate");
    assert_eq!(one[0].group, Group::Approximate);
    assert!(!one[0].text.contains("nearest kind"), "{}", one[0].text);
}

/// An object DiaCraft cannot draw and has no picture of is a labelled box, and the list says so, in the not-shown group, with the count and
/// in the number the nouns agree with.
#[test]
fn an_object_shown_as_a_labelled_box_says_so_in_the_not_shown_group() {
    let one = from_render(&[skip(SkipKind::ObjectPlaceholder, 1)]);
    assert_eq!(one[0].text, "1 object DiaCraft cannot draw, shown as a labelled box");
    assert_eq!(one[0].group, Group::NotShown);
    assert_eq!(from_render(&[skip(SkipKind::ObjectPlaceholder, 6)])[0].text, "6 objects DiaCraft cannot draw, shown as labelled boxes");
    assert!(one[0].detail.as_deref().is_some_and(|d| d.starts_with("For example: ")));
}

#[test]
fn what_is_not_shown_comes_before_what_is_approximate_and_a_guide_is_no_gap() {
    let lines = from_render(&[skip(SkipKind::GradientApproximate, 2), skip(SkipKind::Guide, 5), skip(SkipKind::FrameBudget, 3)]);
    assert_eq!(lines.len(), 2, "a guide is not listed: {lines:?}");
    assert_eq!(lines[0].group, Group::NotShown);
    assert_eq!(lines[1].group, Group::Approximate);
    assert!(lines[1].detail.as_deref().is_some_and(|d| d.starts_with("For example: ")));
}

#[test]
fn no_sentence_names_a_class_or_a_rust_word() {
    let kinds = [
        SkipKind::ViewRefused,
        SkipKind::NoSuchPage,
        SkipKind::FrameBudget,
        SkipKind::Cancelled,
        SkipKind::ShapeLimit,
        SkipKind::RowLimit,
        SkipKind::WorkLimit,
        SkipKind::OutOfRange,
        SkipKind::GeometryFailed,
        SkipKind::GeometryRow,
        SkipKind::SectionsCut,
        SkipKind::InfiniteLine,
        SkipKind::TextBudget,
        SkipKind::TextCharBudget,
        SkipKind::TextNote,
        SkipKind::FaceStandIn,
        SkipKind::MissingGlyphs,
        SkipKind::GlyphsCut,
        SkipKind::TextAsOutlines,
        SkipKind::InkNoPicture,
        SkipKind::MetafilePlaceholder,
        SkipKind::PictureUndecoded,
        SkipKind::PictureAdjustment,
        SkipKind::NoPicture,
        SkipKind::ObjectPlaceholder,
        SkipKind::PatternApproximate,
        SkipKind::CustomPattern,
        SkipKind::DashesTooMany,
        SkipKind::PatternOutsideTable,
        SkipKind::StrokeClamped,
        SkipKind::LineEndApproximate,
        SkipKind::LineEndNoDirection,
        SkipKind::CustomLineEnd,
        SkipKind::CompoundApproximate,
        SkipKind::GradientApproximate,
        SkipKind::ShadowApproximate,
        SkipKind::ShadowInner,
        SkipKind::BlurFlattened,
        SkipKind::Glow,
        SkipKind::SoftEdges,
        SkipKind::Reflection,
        SkipKind::Bevel,
        SkipKind::Rotation3d,
        SkipKind::Sketch,
        SkipKind::ThemeUnanswered,
        SkipKind::UnsavedUnanswered,
        SkipKind::TooDeep,
        SkipKind::DanglingLink,
        SkipKind::Recovered,
        SkipKind::ShapeFailed,
    ];
    for kind in kinds {
        let (_, text) = describe(kind, 3).unwrap_or_else(|| panic!("{kind:?} has no sentence"));
        let class = format!("{kind:?}");
        assert!(!text.contains(&class), "{text:?} names its class {class}");
        assert!(!text.contains("::") && !text.contains('_'), "{text:?}");
        assert!(text.chars().next().is_some_and(char::is_alphanumeric), "{text:?}");
    }
}

#[test]
fn a_sketch_that_was_not_drawn_says_the_shape_is_without_its_look() {
    // The row is only for a sketch that is on and drawn plain.
    let lines = from_render(&[skip(SkipKind::Sketch, 1)]);
    assert_eq!(lines[0].text, "1 shape drawn without its hand-drawn look");
    assert_eq!(lines[0].group, Group::NotShown);
    assert_eq!(from_render(&[skip(SkipKind::Sketch, 3)])[0].text, "3 shapes drawn without their hand-drawn look");
}

#[test]
fn the_readers_notes_are_listed_and_the_rest_counted() {
    let lines = from_reading(&["a page has no part".to_owned()], 4);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].text, "and 3 more notes");
    assert_eq!(from_reading(&[], 0), Vec::new());
    assert_eq!(from_reading(&["x".to_owned()], 2)[1].text, "and 1 more note");
    // A control character in a note does not reach the screen as one.
    assert!(!from_reading(&["a\u{1b}[31mb".to_owned()], 1)[0].text.contains('\u{1b}'));
}
