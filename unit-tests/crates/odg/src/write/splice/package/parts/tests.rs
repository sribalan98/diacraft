use super::super::super::package::parts::*;
use crate::Limits;

#[test]
fn a_flat_document_is_both_parts_and_borrowed() {
    let bytes = b"<office:document/>";
    let mut source = Source::Flat(bytes);
    assert!(source.is_flat());
    for name in ["content.xml", "styles.xml"] {
        let part = source.part(name, &mut WriteWork::default()).unwrap().unwrap();
        assert!(matches!(part, Cow::Borrowed(b) if b == bytes), "{name}: the document itself, not a copy");
    }
    let mut made = Made::open(bytes, true, &Limits::default(), &mut WriteWork::default()).unwrap();
    assert!(matches!(made.part("styles.xml", &mut WriteWork::default()), Ok(Some(Cow::Borrowed(b))) if b == bytes));
}
