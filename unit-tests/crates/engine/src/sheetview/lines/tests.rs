use super::*;

#[test]
fn a_count_of_rows_is_written_with_commas() {
    assert_eq!(
        (commas(0), commas(999), commas(1_000), commas(123_456), commas(1_234_567)),
        ("0".into(), "999".into(), "1,000".into(), "123,456".into(), "1,234,567".into())
    );
}

#[test]
fn a_rows_key_is_its_name_or_its_number_as_a_reference_spells_it() {
    let geometry = SectionKey::new("Geometry", Some(0));
    assert_eq!(row_key_json(&geometry, &RowKey::Ix(3)), (json!(3), "3".to_owned()), "Geometry's number is its IX");
    let scratch = SectionKey::new("Scratch", None);
    assert_eq!(row_key_json(&scratch, &RowKey::Ix(0)), (json!(1), "1".to_owned()), "any other section's is IX plus one");
    let property = SectionKey::new("Property", None);
    assert_eq!(row_key_json(&property, &RowKey::name("Cost")), (json!("Cost"), "Prop.Cost".to_owned()));
    // The largest IX has no number: it is given as it is.
    assert_eq!(row_key_json(&scratch, &RowKey::Ix(u32::MAX)).0, json!(u32::MAX));
}
