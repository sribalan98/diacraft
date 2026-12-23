use super::super::deflate_into;
use super::super::tests::noise;
use super::Sink;
use crate::fault::Refuse;

#[test]
fn memory_that_is_not_had_is_an_error_of_its_own_and_the_exact_reservation_is_the_one_that_is_tried_second() {
    let data = noise(4_000);
    let into = |refuse: Refuse| {
        let mut sink = Sink::new(usize::MAX);
        sink.refuse = refuse;
        deflate_into(&data, sink)
    };
    assert!(into(Refuse::Nothing).is_ok());
    assert_eq!(into(Refuse::Everything).err().map(|e| e.class()), Some("out_of_memory"), "no memory: an error and not an abort");
    // The step refused and the write's own size granted: the sink takes what the write needs and goes on.
    assert_eq!(into(Refuse::TheStep).ok(), into(Refuse::Nothing).ok(), "the output is the same");
}
