use super::*;

fn limits() -> crate::Limits {
    crate::Limits::default()
}

/// The security finding on `Names::unique`: names that differ only past the cut share the candidates `unique` makes, and a memo of each whole name made each new one walk the
/// numbers all the others had used. Each name is asked for twice, so that the second is taken and needs a candidate.
#[test]
fn names_that_share_a_cut_prefix_cost_a_try_each_and_not_the_ones_before_them() {
    let (limits, mut names) = (limits(), Names::default());
    let mut reading = Reading::new(&limits);
    let m = 1_500;
    let long = |i: usize| format!("{}{i:04}", "x".repeat(MAX_NAME_CHARS - 4));
    let mut asked = 0u64;
    let mut seen = HashSet::new();
    for i in 0..m {
        for _ in 0..2 {
            let name = names.unique(long(i), &mut reading).unwrap();
            assert!(name.chars().count() <= MAX_NAME_CHARS);
            assert!(seen.insert(name), "a name given twice");
            asked += 1;
        }
    }
    let tries = reading.report.work.name_tries;
    assert!(tries <= 3 * asked, "{tries} tries for {asked} names");
    assert_eq!(tries, asked + asked / 2, "a try for each name, and one more for the second of each, which is taken");
}

#[test]
fn a_name_that_is_taken_gets_the_next_number_and_the_number_goes_up_a_digit_when_the_last_is_spent() {
    let (limits, mut names) = (limits(), Names::default());
    let mut reading = Reading::new(&limits);
    let mut got = Vec::new();
    for _ in 0..12 {
        got.push(names.unique("A".to_owned(), &mut reading).unwrap());
    }
    assert_eq!(got[..4], ["A", "A (2)", "A (3)", "A (4)"]);
    assert_eq!((got[9].as_str(), got[10].as_str(), got[11].as_str()), ("A (10)", "A (11)", "A (12)"));
    // A name the file already holds that looks like a candidate is stepped over, once.
    let mut names = Names::default();
    names.unique("B (2)".to_owned(), &mut reading).unwrap();
    names.unique("B (3)".to_owned(), &mut reading).unwrap();
    names.unique("B".to_owned(), &mut reading).unwrap();
    assert_eq!(names.unique("B".to_owned(), &mut reading).unwrap(), "B (4)");
    // Past a hundred of one long name every name is within 255 characters and no two are alike.
    let mut names = Names::default();
    let long = "y".repeat(300).chars().take(MAX_NAME_CHARS).collect::<String>();
    let all: HashSet<String> = (0..1_200).map(|_| names.unique(long.clone(), &mut reading).unwrap()).collect();
    assert_eq!(all.len(), 1_200);
    assert!(all.iter().all(|n| n.chars().count() <= MAX_NAME_CHARS));
    assert!(all.contains(&format!("{} (1000)", "y".repeat(MAX_NAME_CHARS - 7))), "the prefix is one character shorter for each digit more");
}

/// One name asked for again and again: each ask is one try and the one that is free, whatever number it comes to (a memo that went back to the end of a width made each ask walk the
/// numbers again once there were more than nine).
#[test]
fn one_name_asked_for_many_times_costs_two_tries_each_whatever_digits_its_numbers_have() {
    let (limits, mut names) = (limits(), Names::default());
    let mut reading = Reading::new(&limits);
    let asks = 5_000u64;
    let all: HashSet<String> = (0..asks).map(|_| names.unique("same".to_owned(), &mut reading).unwrap()).collect();
    assert_eq!(all.len() as u64, asks);
    assert!(all.contains("same (5000)") && all.contains("same (10)") && all.contains("same (99)") && all.contains("same (100)"));
    assert_eq!(reading.report.work.name_tries, 2 * asks - 1, "the first is free at once, and every other asks for its own number");
}

/// Page names are one name whatever their case: names that differ only in case share their numbers, so that a thousand spellings of one name cost two tries each and not the square.
#[test]
fn page_names_that_differ_only_in_case_are_one_name_and_cost_two_tries_each() {
    let (limits, mut names) = (limits(), Names::of_pages());
    let mut reading = Reading::new(&limits);
    let asks = 1_000u32;
    let spelt = |i: u32| (0..10).map(|bit| if i & (1 << bit) == 0 { 'a' } else { 'A' }).collect::<String>();
    let all: HashSet<String> = (0..asks).map(|i| page_name_key(&names.unique(spelt(i), &mut reading).unwrap())).collect();
    assert_eq!(all.len(), asks as usize, "no two names are one");
    let tries = reading.report.work.name_tries;
    assert_eq!(tries, u64::from(2 * asks - 1), "the first is free at once, and every other asks for its own number");
    // The layers of a page are named exactly: two that differ in case are two.
    let mut exact = Names::default();
    assert_eq!(exact.unique("Plan".to_owned(), &mut reading).unwrap(), "Plan");
    assert_eq!(exact.unique("PLAN".to_owned(), &mut reading).unwrap(), "PLAN");
}

#[test]
fn the_names_of_a_read_are_charged_to_its_work_and_refused_past_it() {
    let limits = crate::Limits { max_read_work: 10, ..crate::Limits::default() };
    let (mut names, mut reading) = (Names::default(), Reading::new(&limits));
    let mut refused = None;
    for _ in 0..20 {
        if let Err(e) = names.unique("A".to_owned(), &mut reading) {
            refused = Some(e);
            break;
        }
    }
    assert_eq!(refused.map(|e| e.class), Some("drawio_too_complex"));
    assert!(reading.report.work.name_tries <= 10);
}
