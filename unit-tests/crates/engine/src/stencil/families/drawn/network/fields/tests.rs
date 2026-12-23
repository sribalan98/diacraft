use super::*;

#[test]
fn a_device_holds_each_row_once_and_only_the_network_name_starts_filled() {
    let rows = data("Kind");
    assert_eq!(rows.len(), COUNT);
    let names: Vec<&str> = rows.iter().map(|r| r.row).collect();
    let held: Vec<&str> = ROWS.iter().map(|r| r.row).collect();
    assert_eq!(names, held, "the rows it holds, in the table's order");
    let mut once = names.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), names.len(), "no row twice");
    // Every row starts empty but `NetworkName`, which starts as the kind the master gives.
    let filled: Vec<(&str, &str)> = rows.iter().filter(|r| !r.value.is_empty()).map(|r| (r.row, r.value)).collect();
    assert_eq!(filled, [("NetworkName", "Kind")]);
    // The label shows the network's two rows, and Department is not among the rows.
    assert!(names.contains(&"NetworkName") && !names.contains(&"Department"));
    static DATA: [FieldDef; COUNT] = data("Kind");
    static LABEL: [FieldText; 2] = label("Kind");
    assert!(matches!(device_dress(&DATA, &LABEL).text, TextSpec::Fields(_)));
}
