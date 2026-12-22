use super::Target;

/// `Target::of` takes a draw.io file's two names in any case, and no other name is one (W-R1).
#[test]
fn a_drawio_name_is_drawio_or_dio_in_any_case_and_nothing_else() {
    for name in ["drawio", "DrawIO", "DRAWIO", "dio", "Dio", "DIO"] {
        assert_eq!(Target::of(Some(name)), Target::Drawio, "{name}");
    }
    for other in ["drawio.png", "drawi", "drawio ", " dio", "dio2", "xml", "mxfile", "svg", ""] {
        assert_ne!(Target::of(Some(other)), Target::Drawio, "{other:?}");
    }
    // The list a command-line type list takes is held to this: each of its names is a draw.io name.
    for name in crate::file::DRAWIO_SAVE_TYPES {
        assert_eq!(Target::of(Some(name)), Target::Drawio, "{name}");
    }
    assert_eq!(Target::of(Some(crate::file::DRAWIO_OTHER_TYPE)), Target::Drawio);
}
