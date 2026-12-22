use super::*;

#[test]
fn a_name_names_the_row_that_spells_it_so_before_the_first_of_any_case() {
    // Rows by the number they are told by, in the section's order: three spellings of one name, one that is not, and a second row of the first spelling.
    let index = NameIndex::new([(3, "Tally"), (5, "TALLY"), (6, "tally"), (7, "Other"), (9, "Tally")]);
    assert_eq!(index.find("Tally"), Some(3), "the first of the spelling");
    assert_eq!(index.find("TALLY"), Some(5));
    assert_eq!(index.find("tally"), Some(6));
    assert_eq!(index.find("tAlLy"), Some(3), "no row spells it so: the first row of the name in any case");
    assert_eq!(index.find("OTHER"), Some(7));
    assert_eq!(index.find("Tall"), None);
    assert_eq!(index.find("Tallyx"), None);
    assert_eq!(index.find(""), None);
    assert_eq!(NameIndex::new([]).find("Tally"), None);
}
