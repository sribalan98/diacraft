use super::*;

#[test]
fn a_refusal_for_memory_is_worded_as_a_save_and_not_as_a_file_that_does_not_read() {
    let words = read_back_failed(VsdxError::Limit { kind: crate::error::LimitKind::Memory, max: 1 });
    assert!(matches!(words, WriteError::Limit(what) if what.contains("not enough memory")), "{words}");
    assert_eq!(words.class(), "write_limit");
    assert!(!words.to_string().contains("does not read back"), "{words}");
    // The memory of the process running out while the check inflates a part is the same, and not a file that does not read back ("out of memory while reading").
    let inflate = read_back_failed(VsdxError::Package(diacraft_opc::OpcError::OutOfMemory { what: "/visio/embeddings/oleObject3.bin".to_owned() }));
    assert!(matches!(&inflate, WriteError::Limit(what) if what.contains("not enough memory left to check the file just made")), "{inflate}");
    assert!(!inflate.to_string().contains("does not read back"), "{inflate}");
    // Any other failure of the check is a file that does not read back.
    let other = read_back_failed(VsdxError::NoDrawingParts("none"));
    assert!(matches!(other, WriteError::SelfCheck(_)), "{other}");
    assert!(other.to_string().contains("does not read back"), "{other}");
}

#[test]
fn a_file_past_what_the_reader_takes_is_refused_as_too_large_and_not_as_one_that_does_not_read() {
    let too_many = |max| VsdxError::Limit { kind: crate::error::LimitKind::Shapes, max };
    let words = read_back_failed(too_many(2_000_000));
    assert_eq!(words.class(), "write_limit");
    assert!(words.to_string().contains("larger than a file of this type that DiaCraft opens"), "{words}");
    assert!(!words.to_string().contains("does not read back"), "{words}");
}
