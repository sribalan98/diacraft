use super::*;

/// Each signature by itself, its near misses, and every kind of the table reached by exactly one signature (so the table and the match cannot drift apart).
#[test]
fn each_kind_is_told_by_its_signature_and_by_nothing_else_and_the_table_holds_each_once() {
    let mut emf = vec![0u8; 40];
    emf.extend_from_slice(b" EMF");
    let heads: [(&[u8], &str); 6] = [
        (&[0x89, b'P', b'N', b'G', 1], "image/png"),
        (&[0xFF, 0xD8, 0], "image/jpeg"),
        (b"GIF89a", "image/gif"),
        (b"BM\0\0", "image/bmp"),
        (&emf, "image/emf"),
        (&[0xD7, 0xCD, 0xC6, 0x9A, 0, 0], "image/wmf"),
    ];
    for (bytes, media) in heads {
        assert_eq!(picture_kind(bytes).map(|k| k.media), Some(media), "{media}");
    }
    let reached: Vec<&str> = heads.iter().filter_map(|(b, _)| picture_kind(b)).map(|k| k.media).collect();
    let table: Vec<&str> = KINDS.iter().map(|k| k.media).collect();
    assert_eq!(reached, table, "the signatures reach the table's kinds in its order, each once");
    let mut late = vec![0u8; 41];
    late.extend_from_slice(b" EMF");
    for none in [
        &b""[..],
        b"GIF",
        b"B",
        &[0xFF, 0xD7],
        &[0x89, b'P', b'N'],
        b"<svg xmlns=",
        &[0xD7, 0xCD, 0xC6, 0x9B, 0, 0],
        &[1, 0, 9],
        &[3, 0, 9, 0],
        &late,
        &emf[..43],
    ] {
        assert_eq!(picture_kind(none), None, "{none:?}");
    }
    assert!(KINDS.iter().all(|k| matches!(k.foreign, "Bitmap" | "EnhMetaFile")));
    // SVG and WebP are held beside them, and are none of the six.
    let held: [(&[u8], &str); 2] = [(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>", "image/svg+xml"), (b"RIFF\0\0\0\0WEBPVP8L", "image/webp")];
    for (bytes, media) in held {
        assert_eq!((picture_kind(bytes), held_kind(bytes).map(|k| (k.media, k.foreign))), (None, Some((media, "Bitmap"))));
    }
    assert_eq!(picture_kind(&emf).map(|k| (k.ext, k.foreign)), Some(("emf", "EnhMetaFile")));
    assert_eq!(picture_kind(&[0xFF, 0xD8]).map(|k| k.ext), Some("jpg"));
    // A Windows metafile has three signatures: placeable, in memory and on disk.
    for wmf in [&[0xD7, 0xCD, 0xC6, 0x9A][..], &[1, 0, 9, 0], &[2, 0, 9, 0, 0, 3]] {
        assert_eq!(picture_kind(wmf).map(|k| (k.ext, k.foreign)), Some(("wmf", "EnhMetaFile")), "{wmf:?}");
    }
}
