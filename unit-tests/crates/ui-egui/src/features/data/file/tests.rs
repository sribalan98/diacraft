use super::*;

#[test]
fn the_files_used_before_are_newest_first_without_repeats_and_capped() {
    let mut recent = Recent::default();
    for n in 0..(MOST_RECENT + 3) {
        recent.remember(&format!("{n}.csv"));
    }
    recent.remember("5.csv");
    let offered = recent.offered(Wanted::Any);
    assert_eq!(offered.len(), MOST_RECENT);
    assert_eq!(offered[0], "5.csv");
    assert_eq!(offered.iter().filter(|p| *p == "5.csv").count(), 1);
    assert!(recent.offered(Wanted::Workbook).is_empty(), "a text file is no workbook");
}

#[test]
fn a_refusal_past_the_steps_is_told_apart_as_any_other_failure_is() {
    let cmd = "shapedata.set_define".to_owned();
    let past = EngineError::PastSteps { cmd: cmd.clone(), msg: "the page is too large to recalculate".to_owned() };
    assert!(is_failed(&past));
    assert!(!is_failed(&EngineError::BadParams { cmd, msg: String::new() }));
}
