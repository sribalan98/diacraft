use super::Source;
use crate::error::Refusal;

#[test]
fn what_is_opened_and_not_closed_is_refused_where_it_opens() {
    for (text, line) in [("---\ntitle: T\ngraph", 1), ("graph\n\n%%{init\nA\nB", 3)] {
        let error = Source::of(text).map(|_| ()).unwrap_err();
        assert_eq!(error.line, Some(line), "{error}");
    }
}

#[test]
fn a_refusal_names_the_line_of_the_text_as_it_was_given() {
    let source = Source::of("---\na: b\n---\n\n%% c\ngraph\r\n%% d\r\nA\rB").unwrap();
    assert_eq!((source.first_line(), source.text.as_str()), ("graph", "graph\nA\nB\n"));
    for (at, line) in [(0, 6), (6, 8), (8, 9), (1_000, 9)] {
        assert_eq!(source.placed(Refusal::syntax(at, "x")).line, Some(line), "{at}");
    }
    assert_eq!(source.placed(Refusal::too_large(0, "x".to_owned())).line, None, "a limit is the whole text's");
}
