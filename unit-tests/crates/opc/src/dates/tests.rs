use super::*;

const TABLE: &str = include_str!("tests.tsv");

#[test]
fn a_date_is_judged_as_the_schema_judges_it() {
    for row in diacraft_testkit_base::tsv::rows(TABLE) {
        let text = row.get("text");
        assert_eq!(is_w3cdtf(text), row.bool("created"), "creation date {text:?}");
        assert_eq!(is_date_time(text), row.bool("printed"), "date and time {text:?}");
    }
}

#[test]
fn a_year_of_any_length_is_read() {
    let long = "9".repeat(100_000);
    assert!(is_w3cdtf(&long));
}
