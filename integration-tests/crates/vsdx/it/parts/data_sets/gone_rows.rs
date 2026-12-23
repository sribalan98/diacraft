//! The rows parts of the data sets that were taken out, in the lists of what a save did.

use super::*;

/// How many data sets the drawing holds before all but the first are taken out: an order that a hash map gives is the file's by chance once in 12!.
const SETS: u32 = 13;

#[test]
fn the_rows_parts_of_data_sets_taken_out_are_listed_in_the_order_the_file_has_them() {
    let original = base().build();
    let mut doc = read_ok(&original).0;
    let ids: Vec<u32> = (0..SETS).map(|_| add_costs(&mut doc, key(&["ID"]))).collect();
    let file = save_into(&doc, &original).bytes;
    let (mut fewer, _) = read_ok(&file);
    for id in ids.iter().skip(1) {
        Arc::make_mut(&mut fewer.data_sets).remove(*id).unwrap();
    }
    let written = save_into(&fewer, &file);
    let in_the_file: Vec<String> = Package::read(&file, &diacraft_opc::Limits::default())
        .unwrap()
        .parts()
        .filter(|part| written.removed.iter().any(|r| r == part))
        .map(str::to_owned)
        .collect();
    assert_eq!(written.removed.len(), ids.len() - 1, "{:?}", written.removed);
    assert_eq!(written.removed, in_the_file);
}
