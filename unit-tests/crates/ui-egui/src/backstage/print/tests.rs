use super::*;

#[test]
fn the_words_of_a_result_are_sentences_with_no_command_in_them() {
    assert_eq!(sentence("the margins leave no room"), "The margins leave no room.");
    assert_eq!(sentence("Done."), "Done.");
    let sent = Sent { sheets: 6, jobs: 2, receipts: vec!["request id is Office-12".into(), String::new()], approximated: 2 };
    let text = sent_text("plan.vsdx", "Office", &sent);
    assert_eq!(
        text,
        "Sent plan.vsdx to Office: 6 sheets in 2 jobs. (request id is Office-12) 2 kinds of things on the pages were left out or drawn approximately."
    );
    let one = sent_text("a", "x.pdf", &Sent { sheets: 1, jobs: 1, receipts: vec![], approximated: 0 });
    assert_eq!(one, "Saved the print of a as x.pdf: 1 sheet.");
}

#[test]
fn the_spinners_keep_the_range_from_1_to_the_count_and_never_backwards() {
    use Spinner::{From, To};
    assert_eq!(spin((1, 1), 3, From, true), (2, 2), "Pages past to takes to with it");
    assert_eq!(spin((2, 2), 3, To, true), (2, 3));
    assert_eq!(spin((2, 3), 3, To, true), (2, 3), "to goes no further than the count");
    assert_eq!(spin((3, 3), 3, From, true), (3, 3));
    assert_eq!(spin((3, 3), 3, To, false), (2, 2), "to under Pages takes Pages with it");
    assert_eq!(spin((1, 2), 3, From, false), (1, 2), "Pages goes no lower than 1");
    assert_eq!(spin((5, 9), 3, From, false), (2, 3), "a range past the count is put right");
    assert_eq!(spin((0, 0), 0, To, true), (1, 1), "a drawing of no pages counts one");
    for count in 1..6 {
        for from in 0..8 {
            for to in 0..8 {
                for which in [From, To] {
                    for up in [true, false] {
                        let (f, t) = spin((from, to), count, which, up);
                        assert!(1 <= f && f <= t && t <= count, "({from}, {to}) of {count}: ({f}, {t})");
                    }
                }
            }
        }
    }
}
