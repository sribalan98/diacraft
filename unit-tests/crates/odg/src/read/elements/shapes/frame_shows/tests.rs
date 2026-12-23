use super::super::*;
use crate::read::elements::shapes::frame_shows::base64;
use crate::read::elements::shapes::frame_shows::content_type_of;
use crate::read::elements::shapes::frame_shows::outline_kind;
use crate::read::elements::shapes::frame_shows::parse_transform;

/// A custom shape has the outline of its geometry element, a path that of its `svg:d`, a polygon and a polyline that of their points; the other kinds have none (their
/// outline is their frame, an input).
#[test]
fn the_kinds_that_have_an_outline_are_told_from_those_that_have_none() {
    use crate::ext::fingerprint::OutlineKind;
    assert_eq!(outline_kind(Kindof::Custom), Some(OutlineKind::Custom));
    assert_eq!(outline_kind(Kindof::Path), Some(OutlineKind::Path));
    assert_eq!(outline_kind(Kindof::Polyline), Some(OutlineKind::Points));
    assert_eq!(outline_kind(Kindof::Polygon), Some(OutlineKind::Points));
    for none in [
        Kindof::Rect,
        Kindof::Ellipse,
        Kindof::Circle,
        Kindof::Line,
        Kindof::RegularPolygon,
        Kindof::Frame,
        Kindof::Connector,
        Kindof::Group,
        Kindof::Object("measure"),
    ] {
        assert_eq!(outline_kind(none), None);
    }
}

#[test]
fn base64_reads_the_standard_alphabet() {
    assert_eq!(base64("aGVsbG8="), Some(b"hello".to_vec()));
    assert_eq!(base64("aGVs\nbG8h"), Some(b"hello!".to_vec()));
    assert_eq!(base64("+/8="), Some(vec![0xFB, 0xFF]), "the alphabet's last two");
    assert_eq!(base64("a*b"), None);
    assert_eq!(base64("aGVsbG8=x"), None);
}

/// The reader's judgement of a picture is the table the writer types a new picture by (`crate::package::picturetype`): each of the five kinds, and a format that is none.
#[test]
fn the_signature_of_a_picture_is_the_shared_tables_and_a_format_that_is_none_is_a_placeholder() {
    let mut emf = vec![0u8; 40];
    emf.extend_from_slice(b" EMF");
    let heads: [&[u8]; 5] = [&[0x89, b'P', b'N', b'G', 1], &[0xFF, 0xD8, 0], b"GIF89a", b"BM\0\0", &emf];
    let said = |bytes: &[u8]| {
        let told = crate::package::picturetype::judge(bytes);
        (content_type_of(told), told.held.map(|held| held.foreign))
    };
    for head in heads {
        let kind = crate::package::picturetype::picture_kind(head).expect("a kind");
        assert_eq!(said(head), (kind.media, Some(kind.foreign)));
    }
    assert_eq!(said(b"<svg xmlns="), ("application/octet-stream", None));
    assert_eq!(said(b""), ("application/octet-stream", None));
}

#[test]
fn transforms_compose_in_the_order_written() {
    let limits = crate::limits::Limits::default();
    let mut r = Reader::new(&limits);
    let t = parse_transform(&mut r, "rotate (0.5235987755982988) translate (5cm 10cm)").unwrap();
    let (frame, sheared) = frame_of(0.0, 0.0, 4.0 / 2.54, 2.0 / 2.54, Some(&t));
    assert!(!sheared);
    assert!((frame.angle.to_degrees() - 30.0).abs() < 1e-9);
    assert!((frame.pin.0 * 2.54 - 7.232050807568877).abs() < 1e-9);
    assert!((frame.pin.1 * 2.54 - 9.866025403784438).abs() < 1e-9);
    assert!(parse_transform(&mut r, "rotate(1").is_none());
    // A translation with no unit is hundredths of a millimetre, as LibreOffice 26.8.2.2 reads it; a list it cannot read is still none.
    let plain = parse_transform(&mut r, "translate(1 2)").map(|t| (t.map.e, t.map.f, t.translate_unit));
    assert_eq!(plain, Some((1.0 / 2540.0, 2.0 / 2540.0, None)));
    assert!(parse_transform(&mut r, "translate(1e3 2)").is_none(), "a number as a length writes it: no exponent");
    assert!(parse_transform(&mut r, "skewX (0.2) translate (1cm 1cm)").is_some_and(|t| t.sheared));
}
