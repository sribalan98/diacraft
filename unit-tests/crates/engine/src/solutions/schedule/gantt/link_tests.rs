use super::*;

fn day(month: i8, day: i8) -> Date {
    Date::constant(2030, month, day)
}

fn dates(chart: &Chart) -> Vec<(Date, Date)> {
    chart.tasks.iter().map(|t| (t.start, t.finish)).collect()
}

/// A task that Link Tasks moves later takes the tasks that follow it with it (finish to start).
#[test]
fn linking_a_later_finishing_task_to_a_task_moves_the_tasks_after_it_too() {
    let mut chart = new_chart(Options::defaults(day(4, 1)), 5).unwrap();
    // A (0) then B (1) then C (2); E (4) follows B with a gap of its own; D (3) finishes on the 5th.
    apply(&mut chart, Action::Link, &[0, 1, 2]).unwrap();
    apply(&mut chart, Action::Link, &[1, 4]).unwrap();
    chart.tasks[4].start = day(4, 20);
    chart.tasks[4].finish = day(4, 21);
    chart.tasks[3].finish = day(4, 5);
    apply(&mut chart, Action::Link, &[3, 0]).unwrap();
    assert_eq!(dates(&chart)[0], (day(4, 6), day(4, 6)), "A starts the day after D");
    assert_eq!(dates(&chart)[1], (day(4, 7), day(4, 7)), "B moves with A");
    assert_eq!(dates(&chart)[2], (day(4, 8), day(4, 8)), "C moves with B");
    assert_eq!(dates(&chart)[4], (day(4, 20), day(4, 21)), "a task that starts later than its link asks stays");
}

/// A ring of links stops: the task a link is made from is not moved by it, and nothing loops.
#[test]
fn a_ring_of_links_is_not_followed_round() {
    let mut chart = new_chart(Options::defaults(day(4, 1)), 3).unwrap();
    apply(&mut chart, Action::Link, &[0, 1, 2]).unwrap();
    apply(&mut chart, Action::Link, &[2, 0]).unwrap();
    assert_eq!(dates(&chart)[2], (day(4, 3), day(4, 3)), "the task linked from stays");
    assert_eq!(dates(&chart)[0], (day(4, 4), day(4, 4)));
    assert_eq!(dates(&chart)[1], (day(4, 5), day(4, 5)), "the task after the one moved follows it");
}

/// A task that follows two others starts the day after the later of them ends, whichever link is made last, and an unlink moves nothing.
#[test]
fn a_task_with_two_predecessors_follows_the_later_one_in_either_order_of_linking() {
    for (early_first, unlink) in [(true, true), (false, false)] {
        let mut chart = new_chart(Options::defaults(day(4, 1)), 3).unwrap();
        chart.tasks[1].finish = day(4, 9);
        let (first, second) = if early_first { (0, 1) } else { (1, 0) };
        apply(&mut chart, Action::Link, &[first, 2]).unwrap();
        apply(&mut chart, Action::Link, &[second, 2]).unwrap();
        assert_eq!(dates(&chart)[2], (day(4, 10), day(4, 10)), "early link first: {early_first}");
        if unlink {
            apply(&mut chart, Action::Unlink, &[1, 2]).unwrap();
            assert_eq!(dates(&chart)[2], (day(4, 10), day(4, 10)), "an unlink moves no task");
            assert_eq!(chart.links, [(0, 2)]);
            // The link that is left says when the task may start: linking it again brings the task back to just after it.
            apply(&mut chart, Action::Link, &[0, 2]).unwrap();
            assert_eq!(dates(&chart)[2], (day(4, 2), day(4, 2)));
        }
    }
}
