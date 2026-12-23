use std::sync::Arc;

use diacraft_doc::{Format, Media, Part, PartRole, Theme};
use diacraft_opc::MAX_PARTS;

use super::{Body, MediaPlan, PEAK_MARGIN_BYTES, body_len, parts_refused, peak_refused};

const MIB: u64 = 1 << 20;

#[test]
fn the_parts_a_save_would_make_are_refused_from_one_more_than_a_package_holds() {
    // The entries, the relationships parts of the ones that have rows, and the content types make the package: the most it holds is `MAX_PARTS`.
    assert!(!parts_refused(MAX_PARTS - 2, 1), "the package of exactly the most parts is written");
    assert!(parts_refused(MAX_PARTS - 1, 1), "one more is refused");
    assert!(parts_refused(MAX_PARTS - 2, 2));
    assert!(!parts_refused(0, 0));
    assert!(parts_refused(usize::MAX, usize::MAX), "a count that does not fit is a count past the most");
}

#[test]
fn a_save_is_refused_from_one_byte_more_than_the_address_space_has_for_it() {
    let space = 20 * 1024 * MIB;
    // 3 times the bytes the parts hold and the margin make `19 GiB`, which a twentieth less than the space is.
    let held = (19 * 1024 * MIB - PEAK_MARGIN_BYTES) / 3;
    assert!(!peak_refused(held, space), "exactly what is left is written");
    assert!(peak_refused(held + 1, space), "a byte more of the parts");
    assert!(!peak_refused(0, space));
    assert!(peak_refused(u64::MAX, space), "the sums do not overflow");
}

#[test]
fn the_bytes_a_part_is_written_as_are_a_held_parts_a_pictures_and_a_themes() {
    let part = Arc::new(Part {
        format: Format::Vsdx,
        name: Arc::from("/p.bin"),
        media_type: Arc::from("application/octet-stream"),
        role: PartRole::Other,
        manifest: diacraft_doc::RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&[0u8; 7][..]),
    });
    let media = Arc::new(Media { part: Arc::from("/m.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&[0u8; 11][..]) });
    let plans = [MediaPlan { name: "/m.png".to_owned(), media: &media }];
    let theme = Arc::new(Theme { bytes: Arc::from(&[0u8; 13][..]), ..Theme::default() });
    assert_eq!(body_len(Body::Held(&part), &plans, &[]), 7);
    assert_eq!(body_len(Body::Media(0), &plans, &[]), 11);
    assert_eq!(body_len(Body::Media(1), &plans, &[]), 0, "a picture that is not planned has no bytes");
    assert_eq!(body_len(Body::Theme(&theme), &plans, &[]), 13);
    assert_eq!(body_len(Body::Core, &plans, &[]), 0, "a part made from fields is not held bytes");
    assert_eq!(body_len(Body::Page(0), &plans, &[]), 0);
}
