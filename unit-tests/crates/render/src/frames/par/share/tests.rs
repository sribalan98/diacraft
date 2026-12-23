use super::*;

#[test]
fn the_evaluators_steps_are_cut_into_parts_that_do_not_add_up_to_more_than_a_part_over_the_frames() {
    for limits in [Limits::default(), Limits::preview()] {
        let steps = limits.max_theme_steps;
        for shares in [1usize, 2, 7, 62, 64, 1000] {
            let each = steps_for_each(steps, shares);
            let all = each * shares as u64;
            assert!(all >= steps && all < steps + shares as u64, "{shares} shares: {all} steps in all");
        }
        assert_eq!(steps_for_each(steps, 0), steps, "no shares is one");
        assert!(steps_for_each(steps, 62) < steps / 60, "a share of 62 does not have the frame's steps");
    }
}

/// Each thread walks with an evaluator and a table of its own, and sixteen of them with the whole of a frame's memory each would hold sixteen times as much.
#[test]
fn all_shares_of_a_walk_together_may_hold_no_more_than_the_walk_in_order() {
    for limits in [Limits::default(), Limits::preview(), crate::output::export::export_limits()] {
        let whole = Allowance::of_frame(&limits);
        for shares in [1usize, 2, 7, 32, 62, 1000] {
            let part = part_for_each(whole, shares);
            let n = shares as u64;
            assert!(part.bytes > 0 && part.bytes * n <= whole.bytes, "{shares} shares: {} bytes each", part.bytes);
            assert!(part.cells > 0 && part.cells * shares <= whole.cells, "{shares} shares: {} cells each", part.cells);
            let answers = part.theme_answers;
            assert!(answers > 0 && answers * shares <= whole.theme_answers, "{shares} shares: {answers} answers each");
            assert_eq!(part.theme_steps, steps_for_each(whole.theme_steps, shares));
            assert_eq!(part.unsaved_steps, steps_for_each(whole.unsaved_steps, shares));
        }
        assert_eq!(part_for_each(whole, 0).bytes, whole.bytes, "no shares is one");
    }
}

fn spent(drawn: usize, pushed: usize, blurs: usize) -> Counts {
    Counts { drawn, pushed, blurs, ..Counts::default() }
}

#[test]
fn the_tally_stops_every_share_when_their_sum_passes_a_budget_and_not_before() {
    let limits = Limits { max_shapes: 100, max_rows: 1000, max_text_chars: 50, max_label_chars: 50, ..Limits::default() };
    let tally = Tally::new(limits, 1000);
    // Ten shares of 3 shapes and 4 steps each: 30 drawn and 40 steps, and `drawn + 2 * steps` is 110 at the last, past 100.
    for share in 0..10 {
        assert!(!tally.aborted(), "share {share}: not yet");
        tally.add(&spent(3, 4, 0));
    }
    assert!(tally.aborted(), "the shares together passed the count of shapes");
    // Blurs: 400 are allowed, the 401st is not.
    let tally = Tally::new(Limits::default(), usize::MAX);
    tally.add(&spent(0, 0, MAX_BLURS_PER_FRAME));
    assert!(!tally.aborted(), "400 blurs are the cap");
    tally.add(&spent(0, 0, 1));
    assert!(tally.aborted());
    // Characters of text, rows, recorded steps.
    let tally = Tally::new(limits, 1000);
    tally.add(&Counts { text_chars: 50, ..Counts::default() });
    assert!(!tally.aborted());
    tally.add(&Counts { text_chars: 1, ..Counts::default() });
    assert!(tally.aborted());
    let tally = Tally::new(limits, 10);
    tally.add(&Counts { nodes: 10, ..Counts::default() });
    assert!(!tally.aborted());
    tally.add(&Counts { nodes: 1, ..Counts::default() });
    assert!(tally.aborted());
    let tally = Tally::new(limits, 1000);
    tally.add(&Counts { rows: 1000, ..Counts::default() });
    assert!(tally.aborted(), "the rows stop the frame at the cap, as the walk's own count does");
}

#[test]
fn the_tally_stops_every_share_when_the_rows_of_their_pattern_tiles_pass_a_frames() {
    let tally = Tally::new(Limits::default(), usize::MAX);
    let half = Counts { pattern_pieces: MAX_PATTERN_PIECES_PER_FRAME / 2, ..Counts::default() };
    tally.add(&half);
    tally.add(&half);
    assert!(!tally.aborted(), "the rows a frame draws are the cap");
    tally.add(&Counts { pattern_pieces: 1, ..Counts::default() });
    assert!(tally.aborted(), "one more is past it, whichever share draws it");
}

#[test]
fn the_counts_of_two_shares_add_up_and_a_later_count_of_one_holds_what_was_spent_since() {
    let first = Counts {
        drawn: 1,
        rows: 2,
        pushed: 3,
        blurs: 4,
        blur_pixels: 5,
        text_chars: 6,
        label_chars: 7,
        pattern_pieces: 8,
        nodes: 9,
        work: 10,
        stopped: true,
        cancelled: true,
        bailed: true,
    };
    let both = first.plus(&first);
    let whole = Counts { stopped: false, cancelled: false, bailed: false, ..first };
    assert_eq!(both.since(&first), whole, "every count is added and taken away, and how the frame ended is neither");
    assert_eq!((both.pattern_pieces, both.work, both.stopped), (16, 20, false));
}

#[test]
fn a_share_that_cannot_be_walked_here_stops_the_others() {
    let tally = Tally::new(Limits::default(), usize::MAX);
    assert!(!tally.aborted());
    tally.abort();
    assert!(tally.aborted());
}
