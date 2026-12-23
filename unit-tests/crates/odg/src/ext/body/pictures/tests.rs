use super::super::*;
use crate::limits::Limits;
use diacraft_doc::{Cell, CellName, Shape, ShapeList, ShapeType, Value};

fn cell(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A master is read from the codec's element, and its shapes and cells are counted against the document's: a document that may hold one cell or one shape less than
/// the master has refuses it.
#[test]
fn a_master_read_is_counted_in_shapes_and_cells() {
    let mut shape = Shape::new(1);
    shape.kind = ShapeType::Shape;
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Width"), cell("1"));
    let mut inner = Shape::new(2);
    Arc::make_mut(&mut inner.sheet).cells.insert(CellName::new("Height"), cell("2"));
    shape.children = ShapeList::from_vec(vec![Arc::new(inner)]);
    let master = Master { id: 4, shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Master::default() };
    let mut el = master_el(&master, &mut MemBlobs::new()).unwrap();
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let got = read_master(&mut r, &mut el, &Pictures::default()).unwrap().unwrap();
    assert_eq!(*got, master);
    assert_eq!(r.report.stats.cells, 2, "two cells");
    let exact = Limits { max_cells: 2, max_shapes: 2, ..Limits::default() };
    assert!(read_master(&mut Reader::new(&exact), &mut el, &Pictures::default()).is_ok(), "as many as the master has are enough");
    let tight = Limits { max_cells: 1, ..Limits::default() };
    assert!(matches!(read_master(&mut Reader::new(&tight), &mut el, &Pictures::default()), Err(OdgError::Limit { kind: LimitKind::Cells, .. })));
    let tight = Limits { max_shapes: 1, ..Limits::default() };
    assert!(matches!(read_master(&mut Reader::new(&tight), &mut el, &Pictures::default()), Err(OdgError::Limit { kind: LimitKind::Shapes, .. })));
}
