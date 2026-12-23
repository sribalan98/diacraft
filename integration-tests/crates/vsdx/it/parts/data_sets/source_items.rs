//! The items of DiaCraft's own part that say where a data set's rows came from, when a file names one data set in more than one of them.

use super::*;

/// A drawing whose one data set came from a text file, saved: DiaCraft's own part holds one item for it.
fn text_file_drawing() -> Vec<u8> {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    let source = Source { kind: SourceKind::Csv, path: "costs.csv".into(), selection: None, delimiter: Some(';'), ..workbook("", "") };
    edit(&mut doc, id, |s| s.set_source(Some(source)));
    save_into(&doc, &original).bytes
}

/// `package` with the item of the data set written `times` times.
fn with_the_item(package: &[u8], times: usize) -> Vec<u8> {
    repacked(package, |name, bytes| {
        if !name.ends_with("/solution1.xml") {
            return;
        }
        let text = String::from_utf8(bytes.clone()).unwrap();
        let start = text.find("<dc:item kind=\"data-source\"").expect("the item of the data set");
        let end = start + text[start..].find("</dc:item>").unwrap() + "</dc:item>".len();
        *bytes = format!("{}{}{}", &text[..start], text[start..end].repeat(times), &text[end..]).into_bytes();
    })
}

#[test]
fn two_items_for_one_data_set_name_nothing_and_are_left_out_with_a_word() {
    let written = text_file_drawing();
    let (_, one) = read_ok(&with_the_item(&written, 1));
    assert_eq!((one.carry.kept, one.carry.left_out), (1, 0), "one item is read: {:?}", one.warnings);
    let (_, two) = read_ok(&with_the_item(&written, 2));
    assert_eq!((two.carry.kept, two.carry.left_out), (0, 2), "each item of the two was judged: {:?}", two.warnings);
    assert!(two.warnings.iter().any(|w| w.contains("name an object that another item names")), "{:?}", two.warnings);
}

#[test]
fn many_items_for_one_data_set_are_not_judged_one_by_one() {
    let bytes = with_the_item(&text_file_drawing(), 200);
    diacraft_vsdx::work::reset();
    let (_, report) = read_ok(&bytes);
    assert_eq!(diacraft_vsdx::work::carry_items_judged(), 0, "an item that names what another names is not judged: {:?}", report.carry);
}

#[test]
fn a_data_set_s_item_is_charged_by_the_bytes_of_the_text_it_is_stamped_from() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    let path = format!("{}.csv", "c".repeat(40_000));
    let source = Source { kind: SourceKind::Csv, path: path.into(), selection: None, delimiter: Some(';'), ..workbook("", "") };
    edit(&mut doc, id, |s| s.set_source(Some(source)));
    let written = save_into(&doc, &original).bytes;
    let (_, all) = read_ok(&written);
    assert_eq!(all.carry.kept, 1, "the item is good with the default budget: {:?}", all.warnings);
    let (_, little) = read_with(&written, &Limits { max_carry_steps: 500, ..Limits::default() });
    assert!(little.warnings.iter().any(|w| w.contains("more than the work a read may spend on items")), "{:?}", little.warnings);
}
