use super::*;

#[test]
fn bytes_made_as_a_package_that_are_none_are_a_fault_of_the_save() {
    let Err(WriteError::SelfCheck(why)) = Made::open(b"not a package", false, &Limits::default(), &mut WriteWork::default()) else {
        panic!("a package that does not open is a fault of the save");
    };
    assert!(why.contains("not_zip"), "{why}");
}
