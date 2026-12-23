use super::support::{master_file, object_shape, shown, through, whole};

#[test]
fn an_embedded_object_of_a_master_comes_back_through_an_odg_file() {
    let written = through(&master_file(""), &["odg"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Obj", 5)]);
}

#[test]
fn an_embedded_object_that_a_master_and_an_instance_name_comes_back_to_both_through_an_odg_file() {
    // An instance with a `ForeignData` of its own that names the master's object through a row of its page.
    let instance = object_shape(8, 6, "rId2").replacen(r#"Type="Foreign""#, r#"Type="Foreign" Master="1""#, 1);
    let written = through(&master_file(&instance), &["odg"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Page-1", 8), whole("Obj", 5)]);
}

/// An instance of the master, shape 1, that has no `ForeignData`: what an `.odg` holds of it is a copy of the master's.
fn plain_instance() -> String {
    let instance = object_shape(1, 4, "rId1");
    let (shape, _) = instance.split_once("<ForeignData").expect("the object shape holds a ForeignData, after its cells");
    format!("{}</Shape>", shape.replacen(r#"Type="Foreign""#, r#"Type="Foreign" Master="1""#, 1))
}

#[test]
fn an_instance_that_takes_an_embedded_object_from_its_master_still_takes_it_after_an_odg_file() {
    let written = through(&master_file(&plain_instance()), &["odg"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Obj", 5)]);
}

#[test]
fn a_shape_with_the_masters_embedded_object_beside_an_instance_of_the_master_keeps_it_after_an_odg_file() {
    let shapes = format!("{}{}", plain_instance(), object_shape(8, 6, "rId2"));
    let written = through(&master_file(&shapes), &["odg"], "back.vsdx");
    assert_eq!(shown(&written), [whole("Page-1", 8), whole("Obj", 5)]);
}
