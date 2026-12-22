//! DrawingML-style colour transforms (the theme part of a document is DrawingML).

use diacraft_color::ColorTransform;

/// Transforms have an XML name and come back from it, with the value in file units.
#[test]
fn a_transform_round_trips_through_its_xml_name() {
    for t in [ColorTransform::LumMod(75000), ColorTransform::Tint(40000), ColorTransform::Alpha(0), ColorTransform::Comp, ColorTransform::Gray] {
        assert_eq!(ColorTransform::from_xml(t.xml_name(), t.value()), Some(t));
    }
    assert_eq!(ColorTransform::from_xml("nonsense", Some(1)), None);
}
