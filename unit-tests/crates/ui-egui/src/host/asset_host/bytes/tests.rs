use super::*;

#[test]
fn bytes_compare_by_content_whatever_they_are_held_in() {
    let shared: Arc<[u8]> = Arc::from(&b"abc"[..]);
    assert_eq!(Bytes::Static(b"abc"), Bytes::Shared(shared.clone()));
    assert_ne!(Bytes::Static(b"abd"), Bytes::Shared(shared));
}
