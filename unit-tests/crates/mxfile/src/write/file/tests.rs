use super::*;
use crate::write::Shape;

#[test]
fn the_selections_model_counts_its_own_four_elements_toward_the_caps() {
    let cell = FileCell {
        cell: Cell {
            id: "2".to_owned(),
            parent: "1".to_owned(),
            label: String::new(),
            style: Vec::new(),
            link: None,
            shape: Shape::Vertex { x: 0.0, y: 0.0, width: 1.0, height: 1.0 },
        },
        wrapper: Wrapper::default(),
        label_place: None,
        visible: true,
    };
    let cells = [cell];
    let model = |limits: &FileLimits| Out::new(limits).cells_model(&cells);
    // The model, its root, the root cell and the layer, then the cell and its geometry.
    let elements = |max_page_elements| FileLimits { max_page_elements, ..FileLimits::default() };
    assert_eq!(model(&elements(5)), Err(FileWriteError::TooManyElements { page: String::new(), cap: 5 }));
    assert_eq!(model(&elements(6)), Ok(()));
    // The same four and their three attributes, then the cell's four attributes and the geometry's five.
    let items = |max_page_items| FileLimits { max_page_items, ..FileLimits::default() };
    assert_eq!(model(&items(17)), Err(FileWriteError::TooManyElements { page: String::new(), cap: 17 }));
    assert_eq!(model(&items(18)), Ok(()));
}

#[test]
fn the_first_free_number_is_taken_and_one_is_always_free() {
    // The names held are exactly `base` and the numbers up to the last one looked at before it.
    let taken = |name: &str| ["n", "n_2", "n_3"].contains(&name);
    assert_eq!(free_name("n", 2, taken, 3), ("n_4".to_owned(), 5));
    assert_eq!(free_name("m", 2, taken, 3), ("m".to_owned(), 2));
}
