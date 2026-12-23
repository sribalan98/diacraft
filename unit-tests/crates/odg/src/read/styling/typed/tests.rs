use super::*;
use crate::limits::Limits;

#[test]
fn a_family_is_cut_where_trim_and_trim_matches_cut_it() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    for text in ["", " ", "  'Free Serif'  ", "\"Free Serif\"", "' ' ", "'' a ''", "'", "\"'\"", " a b ", "'a' 'b'", "\t'x'\n", "\u{a0}'x'", "''''"] {
        let Typed::Family { from, to } = Typed::of(&mut r, P::FontFamily, text) else { panic!("{text:?} is not a family") };
        let expected = text.trim().trim_matches(|c| c == '\'' || c == '"');
        assert_eq!(text.get(from..to), Some(expected), "{text:?}");
    }
}

#[test]
fn each_value_is_counted_once_and_a_keyword_not_at_all() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let counted = |r: &mut Reader, p: P, text: &str| {
        let before = r.report.work.value_parses;
        let typed = Typed::of(r, p, text);
        (typed, r.report.work.value_parses - before)
    };
    // A value tried as two forms is one parse.
    assert_eq!(counted(&mut r, P::FontSize, "12%").1, 1);
    assert_eq!(counted(&mut r, P::LineHeight, "normal").1, 1);
    assert_eq!(counted(&mut r, P::StrokeOpacity, "0.5").1, 1);
    assert_eq!(counted(&mut r, P::MarginLeft, "1cm").1, 1);
    assert_eq!(counted(&mut r, P::LetterSpacing, "normal"), (Typed::Spacing(Spacing::Normal), 0));
    for (p, word) in [(P::Fill, "solid"), (P::TextAlign, "center"), (P::FontWeight, "bold"), (P::FontName, "F1"), (P::StrokeDash, "D")] {
        assert_eq!(counted(&mut r, p, word).1, 0, "{word}");
    }
    assert_eq!(counted(&mut r, P::TextPosition, "super 58%"), (Typed::Position { pos: Some(1), percent_sign: true }, 1));
    assert_eq!(counted(&mut r, P::TextPosition, "-33% 58%").0, Typed::Position { pos: Some(2), percent_sign: true });
    assert_eq!(counted(&mut r, P::TextPosition, "0%").0, Typed::Position { pos: Some(0), percent_sign: true });
    assert_eq!(counted(&mut r, P::TextPosition, "sub").0, Typed::Position { pos: Some(2), percent_sign: false });
    assert_eq!(counted(&mut r, P::StrokeOpacity, "50%").0, Typed::Share(Some(0.5)));
    assert_eq!(counted(&mut r, P::LineHeight, "150%").0, Typed::LineHeight(LineHeight::Percent(150.0)));
}
