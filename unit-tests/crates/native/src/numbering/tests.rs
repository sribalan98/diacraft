use diacraft_doc::PartRole;
use diacraft_sheetxml::model::stamp_of_bytes;

use super::*;

fn bytes(seed: u8, len: usize) -> Arc<[u8]> {
    (0..len).map(|i| seed.wrapping_add(u8::try_from(i % 251).unwrap())).collect()
}

fn kept(number: u32, data: &Arc<[u8]>) -> Arc<Part> {
    Arc::new(Part::of_kept_blob(number, &format!("blobs/{number}.png"), "image/png", Arc::clone(data)))
}

fn extra(name: &str) -> Arc<Part> {
    Arc::new(Part {
        format: Format::Native,
        name: Arc::from(name),
        media_type: Arc::from(""),
        role: PartRole::Other,
        manifest: diacraft_doc::RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"x"[..]),
    })
}

fn put(numbering: &mut Numbering, data: &Arc<[u8]>) -> u32 {
    numbering.put(data, "image/png").unwrap().0
}

#[test]
fn a_blob_of_the_writes_own_takes_the_least_number_that_a_kept_blob_does_not_hold() {
    let (b, own) = (bytes(1, 30), [bytes(2, 31), bytes(3, 32), bytes(4, 33)]);
    let parts = [kept(1, &b)];
    let mut numbering = Numbering::new(&parts);
    let numbers: Vec<u32> = own.iter().map(|data| put(&mut numbering, data)).collect();
    assert_eq!(numbers, [0, 2, 3], "1 is the kept blob's");
    assert_eq!(put(&mut numbering, &b), 1, "the very bytes a kept blob holds are its number");
    for (data, number) in own.iter().zip(&numbers) {
        assert!(Arc::ptr_eq(numbering.arc(*number).unwrap(), data));
        assert_eq!(numbering.get(BlobId(*number)).as_deref(), Some(&data[..]));
    }
    assert!(Arc::ptr_eq(numbering.arc(1).unwrap(), &b));
    assert!(numbering.arc(4).is_none());
}

#[test]
fn equal_bytes_in_another_allocation_are_not_a_kept_blobs_and_equal_bytes_of_the_writes_own_are_one_blob() {
    let b = bytes(1, 30);
    let parts = [kept(0, &b)];
    let mut numbering = Numbering::new(&parts);
    let copy: Arc<[u8]> = Arc::from(&b[..]);
    assert_eq!(stamp_of_bytes(&copy), stamp_of_bytes(&b));
    let first = put(&mut numbering, &copy);
    assert_eq!(first, 1, "0 is taken, and the copy is no allocation the table holds as kept");
    let again: Arc<[u8]> = Arc::from(&b[..]);
    assert_eq!(put(&mut numbering, &again), first, "bytes the write holds already are one blob");
}

#[test]
fn a_number_in_the_name_of_a_part_of_an_unknown_role_is_not_given_to_a_blob_and_one_in_another_form_is() {
    let parts = [extra("blobs/0.png"), extra("blobs/2.bin"), extra("other/1.png"), extra("blobs/x.png"), extra("blobs/3")];
    let mut numbering = Numbering::new(&parts);
    let own: Vec<Arc<[u8]>> = (0..4).map(|i| bytes(i, 20 + usize::from(i))).collect();
    let numbers: Vec<u32> = own.iter().map(|data| put(&mut numbering, data)).collect();
    assert_eq!(numbers, [1, 4, 5, 6], "0, 2 and 3 are in names of entries");
}

#[test]
fn a_second_part_that_says_a_number_is_a_blob_of_the_writes_own() {
    let (first, second) = (bytes(1, 30), bytes(2, 30));
    let parts = [kept(5, &first), kept(5, &second)];
    let mut numbering = Numbering::new(&parts);
    assert_eq!(put(&mut numbering, &first), 5);
    assert_eq!(put(&mut numbering, &second), 0, "it is not the blob 5 holds");
    assert!(Arc::ptr_eq(numbering.arc(5).unwrap(), &first));
}

#[test]
fn the_numbers_run_out_in_words_and_not_in_a_wrap() {
    let mut numbering = Numbering::new(&Vec::<Arc<Part>>::new());
    numbering.next = u32::MAX;
    numbering.taken.insert(u32::MAX);
    assert!(numbering.put(&bytes(1, 10), "image/png").is_err());
}
