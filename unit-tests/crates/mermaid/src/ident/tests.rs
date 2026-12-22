use super::start;

const TABLE: &str = include_str!("tests.tsv");

#[test]
fn an_id_ends_before_a_blank_a_bracket_or_a_link() {
    for row in diacraft_testkit_base::tsv::rows(TABLE) {
        assert_eq!(start(row.get("text")), row.get("id"), "{}", row.get("text"));
    }
}
