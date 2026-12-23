use crate::ext::fingerprint::tests::custom;

#[test]
fn the_bytes_an_outline_reads_are_those_of_every_part_of_it() {
    let mut o = custom("M 0 0");
    assert_eq!(o.bytes(), "M 0 0".len() + "0 0 21600 21600".len() + "non-primitive".len());
    o.modifiers = Some("12");
    // The two parts of an equation and of a handle's attribute are chosen so that the sum of their lengths is told from the product: equations 3 + 4 and 1 + 2 (7 and
    // 3, 10 in all, where the products 12 and 2 make 14), handle attributes 1 + 3 and 2 + 1 (4 and 3, 7 in all, where the products 3 and 2 make 5).
    o.equations = vec![("abc", "defg"), ("h", "ij")];
    o.handles = vec![vec![("a", "bcd")], vec![("ef", "g")]];
    assert_eq!(o.bytes(), "M 0 0".len() + 15 + 13 + 2 + (3 + 4 + 1 + 2) + (1 + 3 + 2 + 1));
}
