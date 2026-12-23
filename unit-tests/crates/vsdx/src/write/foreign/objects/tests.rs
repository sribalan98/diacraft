use super::*;
use diacraft_testkit_base::base64::base64;

/// A compound file as R9 asks one to be: 1,536 bytes, the header and a root entry.
fn compound() -> Vec<u8> {
    let mut bytes = vec![0u8; 1536];
    bytes[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    bytes[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    bytes[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    bytes[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    bytes[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    bytes[1024 + 0x42] = 5;
    bytes
}

#[test]
fn each_of_these_turns_a_compound_file_into_something_that_is_not_one() {
    assert!(is_compound(&compound()));
    let broken: Vec<(&str, Vec<u8>)> = vec![
        ("byte 0", {
            let mut b = compound();
            b[0] = 0xD1;
            b
        }),
        ("the sector shift 12 with version 3", {
            let mut b = compound();
            b[0x1E] = 12;
            b
        }),
        ("a directory sector past the end", {
            let mut b = compound();
            b[0x30] = 2;
            b
        }),
        ("a directory sector no sector is", {
            let mut b = compound();
            b[0x30..0x34].copy_from_slice(&[0xFE, 0xFF, 0xFF, 0xFF]);
            b
        }),
        ("a root entry of another type", {
            let mut b = compound();
            b[1024 + 0x42] = 2;
            b
        }),
        ("cut to 511 bytes", compound()[..511].to_vec()),
        ("version 4 with 512-byte sectors' length", {
            let mut b = compound();
            b[0x1A] = 4;
            b[0x1E] = 12;
            b
        }),
        ("a byte order mark that is not one", {
            let mut b = compound();
            b[0x1C] = 0;
            b
        }),
    ];
    for (what, bytes) in broken {
        assert!(!is_compound(&bytes), "{what}");
    }
    // The last byte the entry needs is the last that may be missing: the entry starts at 1,024 and is 128 bytes.
    assert!(is_compound(&compound()[..1024 + 128]));
    assert!(!is_compound(&compound()[..1024 + 127]));
}

#[test]
fn the_number_in_an_object_part_name_is_its_last_segments_digits() {
    assert_eq!(object_number("/visio/embeddings/oleObject12.bin"), Some(12));
    assert_eq!(object_number("/x/OLEOBJECT3.BIN"), Some(3));
    for none in [
        "/visio/embeddings/oleObject.bin",
        "/visio/embeddings/oleObject1x.bin",
        "/visio/oleObject1.bin.rels",
        "/oleObject-1.bin",
        "",
        "/oleObject1.bin/x",
    ] {
        assert_eq!(object_number(none), None, "{none}");
    }
    assert_eq!(object_number("/visio/embeddings/oleObject99999999999999999999.bin"), None, "a number that does not fit is none");
    assert_eq!(greatest_number(["/a/oleObject1.bin", "/a/oleObject7.bin", "/a/image9.png", "/a/oleObject3.bin"]), 7);
    assert_eq!(greatest_number(std::iter::empty::<&str>()), 0);
}

#[test]
fn a_part_is_too_large_from_one_byte_over_the_cap_of_a_part() {
    let cap = usize::try_from(MAX_PART_BYTES).unwrap();
    assert!(!too_large(0) && !too_large(cap - 1) && !too_large(cap));
    assert!(too_large(cap + 1) && too_large(usize::MAX));
}

/// A frame of the other format as the `.odg` reader holds one: a `Foreign` shape that shows a PNG, with the `draw:object-ole` element beside it.
fn frame(id: u32, href: &str, picture: u8) -> Arc<Shape> {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.push(picture);
    let media = Arc::new(Media { part: Arc::from("p"), content_type: Arc::from("image/png"), bytes: Arc::from(png) });
    let foreign = ForeignData { picture: Some(media), ..ForeignData::default() };
    let mut shape = Shape { id, kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::default() };
    let object = RawElement { name: Arc::from("draw:object-ole"), attrs: RawAttrs::from_pairs([("xlink:href", href)]), children: Vec::new() };
    shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(object));
    Arc::new(shape)
}

fn entry(name: &str) -> Arc<Part> {
    Arc::new(Part {
        format: Format::Odf,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(compound()),
    })
}

#[test]
fn the_budgets_of_the_judge_are_kept_to_the_byte() {
    // Three frames of three objects of 1,536 bytes, each with a picture of its own.
    let mut doc = Document::new_blank();
    let id = doc.add_page(Some("P")).unwrap();
    let at = doc.pages.iter().position(|p| p.id == id).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
    for i in 0..3u8 {
        page.shapes.push(frame(u32::from(i) + 1, &format!("./Object {i}"), i));
        doc.parts.push(entry(&format!("Object {i}")));
    }
    let made = |native: u64| {
        let emb = Embeddings::judge_within(&doc, native, 0, Default::default());
        (emb.objects.len(), emb.frames.len(), emb.riding.len())
    };
    assert_eq!(made(1536 * 3), (3, 3, 0), "room for all three");
    assert_eq!(made(1536 * 3 - 1), (2, 2, 1), "one byte short for the third: it rides, and its part with it");
    assert_eq!(made(1536 * 2), (2, 2, 1));
    assert_eq!(made(1535), (0, 0, 3), "no room: every frame rides");
    assert_eq!(made(0), (0, 0, 3));
    // Two frames of one object and one picture are one embedding however little room there is beyond it.
    let mut doc = Document::new_blank();
    let id = doc.add_page(Some("P")).unwrap();
    let at = doc.pages.iter().position(|p| p.id == id).unwrap();
    let shared = frame(1, "./Object 0", 0);
    let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
    let mut twin = (*shared).clone();
    twin.id = 2;
    // The same picture allocation: one embedding.
    twin.foreign = shared.foreign.clone();
    page.shapes.push(shared);
    page.shapes.push(Arc::new(twin));
    doc.parts.push(entry("Object 0"));
    let emb = Embeddings::judge_within(&doc, 1536, 0, Default::default());
    assert_eq!((emb.objects.len(), emb.frames.len()), (1, 2), "the second frame costs nothing more");
}

#[test]
fn inline_objects_are_kept_to_the_room_left_for_them() {
    let mut doc = Document::new_blank();
    let id = doc.add_page(Some("P")).unwrap();
    let at = doc.pages.iter().position(|p| p.id == id).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
    let text = base64(&compound());
    for i in 0..3u8 {
        let mut shape = (*frame(u32::from(i) + 1, "", i)).clone();
        let data =
            RawElement { name: Arc::from("office:binary-data"), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from(text.as_str()))] };
        let object = RawElement { name: Arc::from("draw:object-ole"), attrs: RawAttrs::new(), children: vec![RawNode::Element(data)] };
        let slot = shape.ext.make_mut();
        slot.odf.kept.kept = diacraft_doc::Passthrough::new();
        slot.odf.kept.kept.push(0, RawNode::Element(object));
        page.shapes.push(Arc::new(shape));
    }
    let made = |inline: u64| Embeddings::judge_within(&doc, u64::MAX, inline, Default::default()).objects.len();
    assert_eq!(made(1536 * 3), 3);
    assert_eq!(made(1536 * 3 - 1), 2, "one byte short for the third");
    assert_eq!(made(1535), 0);
}

#[test]
fn inline_data_is_counted_before_it_is_made_and_decoded_once() {
    let el =
        |text: &str| RawElement { name: Arc::from("office:binary-data"), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from(text))] };
    assert_eq!(inline_bytes(&el("TWFu"), 100).as_deref(), Some(&b"Man"[..]));
    assert_eq!(inline_bytes(&el("  TW\n    Fu\n"), 100).as_deref(), Some(&b"Man"[..]));
    assert_eq!(inline_bytes(&el("TWE="), 100).as_deref(), Some(&b"Ma"[..]));
    assert_eq!(inline_bytes(&el("TQ=="), 100).as_deref(), Some(&b"M"[..]));
    assert_eq!(inline_bytes(&el("TWFu"), 2), None, "three bytes are more than the room of two");
    assert_eq!(inline_bytes(&el("TWFu"), 3).as_deref(), Some(&b"Man"[..]), "and exactly the room is room enough");
    assert_eq!(inline_bytes(&el("TW*u"), 100), None, "not base64");
}
