use diacraft_opc::xml::parse;
use diacraft_opc::{Limits as OpcLimits, Package, PackageWriter};

use super::*;
use crate::Limits;
use crate::ns::NS_2012;

const TYPES: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"/>";

/// A data set of as many key columns as one may have, each of which declares a prefix, and 4,000 links whose names have that prefix from the element round them. The prefix is
/// too long for a scope to keep what it is bound to, so that each name is looked up. A key element waits until the columns are known, and is not open while it does.
#[test]
fn the_links_after_the_key_of_a_data_set_take_a_few_steps_each_however_many_columns_it_has() {
    const LINKS: usize = 4_000;
    let prefix = "p".repeat(65);
    let keys = format!("<{prefix}:PrimaryKey xmlns:{prefix}='{NS_2012}' ColumnNameID='C'/>").repeat(MAX_DATA_COLUMNS);
    let links: String = (0..LINKS).map(|at| format!("<{prefix}:RowMap RowID='{at}' PageID='0' ShapeID='1'/>")).collect();
    let xml = format!("<{prefix}:DataRecordSet xmlns:{prefix}='{NS_2012}' ID='1'>{keys}{links}</{prefix}:DataRecordSet>");
    let package = Package::read(&PackageWriter::new(TYPES.as_bytes()).unwrap().finish().unwrap(), &OpcLimits::default()).unwrap();
    let limits = Limits::default();
    let mut reader = Reader::new(&package, &limits, 0);
    let set = parse(xml.as_bytes()).unwrap();
    let sc = Scope::empty().enter(&set);
    let read = reader.record_set_element(&set, &sc).ok().unwrap();
    assert_eq!((read.key_elements.len(), read.maps.len(), read.unnumbered), (MAX_DATA_COLUMNS, LINKS, 0));
    let (steps, elements) = (sc.lookup_steps(), MAX_DATA_COLUMNS + LINKS);
    assert!(steps <= 2 * elements as u64, "{steps} steps for {elements} elements");
}
