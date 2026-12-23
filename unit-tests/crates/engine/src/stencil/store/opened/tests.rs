//! A master's icon when the master cannot be read from the stencil.

use super::*;

/// An entry of a master that the stencil does not hold.
fn entry_of_a_master_that_is_not_there() -> MasterEntry {
    MasterEntry {
        position: 3,
        id: 1,
        name: "Gone".to_owned(),
        width: 1.0,
        height: 1.0,
        connection_points: 0,
        one_d: false,
        hidden: false,
        top_shapes: 0,
        icon: IconState::None,
        part: false,
    }
}

#[test]
fn a_master_that_cannot_be_read_has_an_icon_that_cannot_be_read_and_not_no_icon() {
    let stencil = OpenedStencil::new("file-1".to_owned(), "Empty".to_owned(), None, 0, ModelCost::default(), Document::empty());
    let said = stencil.icon_bytes(&entry_of_a_master_that_is_not_there()).err();
    assert_eq!(said, Some(IconError::Problem(IconProblem::MasterNotRead)));
    assert!(IconProblem::MasterNotRead.words().contains("could not be read"));
}

/// A stencil kept as its file's bytes is listed a master at a time, each master read against the file's document part (`Listing::take_alone`). The work of the listing
/// grows with the masters and with the styles of that part, each counted once: a file of thousands of styles and thousands of masters must not have every style read again
/// for each master, which a listing of the same masters in one model (a VSDX stencil, `OpenedStencil::over`) does not do either.
#[test]
fn a_listing_made_a_master_at_a_time_reads_the_styles_of_the_document_part_once_and_not_once_for_each_master() {
    const STYLES: u32 = 2_000;
    const MASTERS: u32 = 200;
    let mut skeleton = Document::new_blank();
    for id in 1..=STYLES {
        skeleton.add_style(diacraft_doc::Style { id: 1_000 + id, ..diacraft_doc::Style::default() }).unwrap();
    }
    let mut listing = Listing::default();
    diacraft_doc::work::reset();
    for id in 1..=MASTERS {
        let shapes = diacraft_doc::ShapeList::from_vec(vec![Arc::new(diacraft_doc::Shape::new(5))]);
        let master = Master { id, name: Some(Arc::from(format!("Master {id}").as_str())), shapes, ..Master::default() };
        listing.take_alone(&skeleton, usize::try_from(id).unwrap(), &Arc::new(master));
    }
    let reads = diacraft_doc::work::list_reads();
    let linear = 20 * u64::from(STYLES + MASTERS);
    assert!(
        reads <= linear,
        "listing {MASTERS} masters against a document part of {STYLES} styles read {reads} list elements, more than {linear}: the styles are read again for each master"
    );
}

/// The same holds of a master whose size is a formula that a file saved with no value: the listing works the formula out, and a cell that comes to no answer is looked for in the styles.
/// Catches the styles of the document part put in a map again for each such master.
#[test]
fn a_listing_of_masters_whose_size_is_a_formula_with_no_value_reads_the_styles_of_the_document_part_once() {
    const STYLES: u32 = 2_000;
    const MASTERS: u32 = 200;
    let mut skeleton = Document::new_blank();
    for id in 1..=STYLES {
        skeleton.add_style(diacraft_doc::Style { id: 1_000 + id, ..diacraft_doc::Style::default() }).unwrap();
    }
    let mut listing = Listing::default();
    diacraft_doc::work::reset();
    for id in 1..=MASTERS {
        let mut shape = diacraft_doc::Shape::new(5);
        let width = diacraft_doc::Cell::with_formula("1/0", None);
        Arc::make_mut(&mut shape.sheet).set_cell(&diacraft_doc::CellAddr::direct("Width"), width).unwrap();
        let shapes = diacraft_doc::ShapeList::from_vec(vec![Arc::new(shape)]);
        let master = Master { id, name: Some(Arc::from(format!("Master {id}").as_str())), shapes, ..Master::default() };
        listing.take_alone(&skeleton, usize::try_from(id).unwrap(), &Arc::new(master));
    }
    let reads = diacraft_doc::work::list_reads();
    let linear = 20 * u64::from(STYLES + MASTERS);
    assert!(
        reads <= linear,
        "listing {MASTERS} masters whose width is a formula with no value, against {STYLES} styles, read {reads} list elements, more than {linear}"
    );
}

/// A listing sizes at most `MAX_SIZED_SHAPES` shapes over a whole stencil, and a master past that share is listed with no size; **what the master is does not depend on the share**: a
/// connector master after masters that used the share up is still one-dimensional, so the AutoConnect strip does not offer it.
#[test]
fn a_connector_master_past_the_sizing_share_is_still_listed_as_one_dimensional() {
    let mut doc = Document::new_blank();
    let shapes_of = |n: u32| diacraft_doc::ShapeList::from_vec((1..=n).map(|id| Arc::new(diacraft_doc::Shape::new(id))).collect());
    for id in 1..=1_250 {
        doc.add_master(Master { id, shapes: shapes_of(8), ..Master::default() }).unwrap();
    }
    let mut line = diacraft_doc::Shape::new(1);
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        let zero = diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(0.0).unwrap());
        Arc::make_mut(&mut line.sheet).set_cell(&CellAddr::direct(name), zero).unwrap();
    }
    doc.add_master(Master { id: 2_000, shapes: diacraft_doc::ShapeList::from_vec(vec![Arc::new(line)]), ..Master::default() }).unwrap();
    let stencil = OpenedStencil::new("file-1".to_owned(), "Lines".to_owned(), None, 0, ModelCost::default(), doc);
    let connector = stencil.entry_by_id(2_000).unwrap();
    assert!(connector.one_d, "a connector past the share of sized shapes is listed as {connector:?}");
}
