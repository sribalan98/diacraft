use super::*;
use crate::limits::Limits;
use diacraft_doc::{Cell, CellName, ForeignData, Media, RawAttrs, Shape, ShapeList, ShapeType};
use diacraft_sheetxml::model::BlobSource;

/// A root that declares DiaCraft's namespace and holds `children`.
fn root(children: Vec<Node>) -> El {
    El { name: format!("{P}:document"), attrs: vec![(format!("xmlns:{P}"), super::super::names::URN.to_owned())], children }
}

fn blob(id: &str, text: &str) -> Node {
    Node::El(El { name: format!("{P}:blob"), attrs: vec![("id".to_owned(), id.to_owned())], children: vec![Node::Text(text.to_owned())] })
}

/// Base64 is the standard alphabet with padding, in both directions: the vectors of RFC 4648 and the two characters that follow the letters and digits.
#[test]
fn base64_is_the_standard_alphabet_with_padding_both_ways() {
    for (plain, coded) in
        [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")]
    {
        assert_eq!(base64_text(plain.as_bytes()), coded, "{plain:?}");
        assert_eq!(base64_decoded(coded).as_deref(), Some(plain.as_bytes()), "{coded:?}");
    }
    for (bytes, coded) in [(vec![0xFB, 0xEF, 0xBE], "++++"), (vec![0xFF, 0xFF, 0xFF], "////"), (vec![0xFB, 0xFF], "+/8="), (vec![0xFF], "/w==")] {
        assert_eq!(base64_text(&bytes), coded);
        assert_eq!(base64_decoded(coded), Some(bytes), "{coded:?}");
    }
    // Every length to forty comes back as it went.
    for len in 0u8..40 {
        let bytes: Vec<u8> = (0..len).map(|i| i.wrapping_mul(37).wrapping_add(len).wrapping_add(200)).collect();
        assert_eq!(base64_decoded(&base64_text(&bytes)), Some(bytes), "{len}");
    }
    // White space is skipped.
    assert_eq!(base64_decoded(" Zm9v\n\tYg==\r\n ").as_deref(), Some(b"foob".as_slice()));
}

/// The decoder refuses a character that is no part of the alphabet, data after padding, and more than two padding characters.
#[test]
fn base64_that_is_not_base64_is_no_bytes() {
    for text in ["Z$==", "Zg=A", "Zg===", "=Zg=", "Zg==Zg==", "Zm9v!", "Zm9v\u{e9}"] {
        assert_eq!(base64_decoded(text), None, "{text:?}");
    }
}

/// The decoder's answers that its padding and white-space rules keep: empty text, one padding, two, a character outside the alphabet, and a line break in the middle.
#[test]
fn padding_blanks_and_other_characters_read_as_the_decoder_rules_say() {
    assert_eq!(base64_decoded("").as_deref(), Some(b"".as_slice()));
    assert_eq!(base64_decoded("=").as_deref(), Some(b"".as_slice()));
    assert_eq!(base64_decoded("==").as_deref(), Some(b"".as_slice()));
    assert_eq!(base64_decoded("Zg=").as_deref(), Some(b"f".as_slice()));
    assert_eq!(base64_decoded("Zg==").as_deref(), Some(b"f".as_slice()));
    assert_eq!(base64_decoded("Z$=="), None);
    assert_eq!(base64_decoded("Zm\n9v").as_deref(), Some(b"foo".as_slice()));
}

/// The refusal of a decode is the reader's budget of items for the two budgets the codec spends the reader's items as (its items and its bytes of model), the reader's
/// a word for an element past a cap of the model, and a word for a master the codec finds damaged.
#[test]
fn a_refusal_of_the_codec_is_the_readers_items_a_cap_of_the_model_or_a_damaged_element() {
    let limits = Limits { max_items: 77, ..Limits::default() };
    let r = Reader::new(&limits);
    for what in ["items in the drawing", "bytes of the model in memory"] {
        match refusal(&r, CodecError::Limit { what, max: 5 }) {
            Err(OdgError::Limit { kind: LimitKind::Items, max: 77 }) => {}
            other => panic!("{what}: {other:?}"),
        }
    }
    for what in ["levels of nested shapes", "levels of a kept element", "shapes in a part", "blobs"] {
        assert_eq!(
            refusal(&r, CodecError::Limit { what, max: 200 }).ok(),
            Some("it is past a limit of the model"),
            "{what}: a cap of the model is a damaged element"
        );
    }
    assert_eq!(refusal(&r, CodecError::Malformed { part: "master".to_owned(), why: "why" }).ok(), Some("why"));
    assert!(refusal(&r, CodecError::Xml(diacraft_container::xml::XmlWriteError::BadNode("x"))).is_ok());
}

/// The write side's words: a cap is a limit with its figure, and a damaged tree is the writer's own words.
#[test]
fn a_refusal_of_the_encoder_is_the_saves_limit_or_the_writers_words() {
    assert!(matches!(write_refusal(CodecError::Limit { what: "x", max: 3 }), WriteError::Limit { what: "x", max: 3 }));
    assert!(matches!(write_refusal(CodecError::Malformed { part: "p".to_owned(), why: "w" }), WriteError::Unsupported("w")));
}

/// A decode is given the reader's room and the reader is charged what the decode spent: the items, and the bytes of the model as the items they stand for.
#[test]
fn the_codec_is_given_the_readers_room_and_the_reader_is_charged_what_it_spent() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let budget = room(&r);
    assert_eq!((budget.items, budget.bytes), (limits.max_items as u64, limits.max_items as u64 * ITEM_BYTES as u64));
    let before = budget.clone();
    let mut after = budget;
    after.items -= 10;
    after.bytes -= 64 * 3 + 1;
    settle(&mut r, &before, &after).unwrap();
    assert_eq!(r.items_room(), limits.max_items - 10 - 4, "ten items, and 193 bytes are four items of 64");
    assert_eq!(r.report.work.elements, 10);
}

/// The deepest tree the model holds is written: shapes nested to the model's cap, which is more than the old file held (90 levels at two elements a level), and one
/// level more than the cap is refused in words and is no tree.
#[test]
fn shapes_nested_to_the_models_cap_are_written_and_one_more_is_refused_in_words() {
    let chain = |n: u32| {
        let mut s = Shape::new(n);
        for id in (1..n).rev() {
            let mut parent = Shape::new(id);
            parent.children = ShapeList::from_vec(vec![Arc::new(s)]);
            s = parent;
        }
        Master { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(s)]), ..Master::default() }
    };
    let most = u32::try_from(diacraft_doc::MAX_SHAPE_DEPTH).unwrap();
    assert!(master_el(&chain(most), &mut MemBlobs::new()).is_ok(), "{most} levels");
    match master_el(&chain(most + 1), &mut MemBlobs::new()) {
        Err(WriteError::Limit { what, max }) => assert_eq!((what, max), ("levels of nested shapes", u64::from(most))),
        other => panic!("{other:?}"),
    }
}

/// The pictures list: each blob is charged its element, its text and the bytes the text stands for against the budget of pictures, the first of a number stands, and
/// text that is not base64 or a blob with no number is charged and left out.
#[test]
fn the_pictures_of_the_file_are_charged_and_the_first_of_a_number_stands() {
    let limits = Limits::default();
    let file = root(vec![blob("1", "Zm9vYg=="), blob("1", "AAAA"), blob("x", "AAAA"), blob("2", "not base64!"), blob("3", "")]);
    let sc = Sc::empty().enter(&file);
    let mut r = Reader::new(&limits);
    let pictures = read_pictures(&mut r, &file, &sc).unwrap();
    assert_eq!(pictures.get(BlobId(1)).as_deref(), Some(b"foob".as_slice()), "the first of a number stands");
    assert_eq!(pictures.get(BlobId(2)), None, "text that is not base64 is no picture");
    assert_eq!(pictures.get(BlobId(3)).as_deref(), Some(b"".as_slice()), "an empty blob is an empty picture");
    // 8 + 4 + 4 + 11 + 0 characters stand for 6 + 3 + 3 + 8 + 0 bytes (three for each four characters, and six bits for each one past them).
    assert_eq!(limits.max_media_bytes - r.media_left, 6 + 3 + 3 + 8);
    // The budget of pictures is exact: as many bytes as the text stands for are enough, and one fewer is refused.
    let one = root(vec![blob("1", "Zm9vYmFy")]);
    let sc = Sc::empty().enter(&one);
    let exact = Limits { max_media_bytes: 6, ..Limits::default() };
    assert!(read_pictures(&mut Reader::new(&exact), &one, &sc).is_ok());
    let short = Limits { max_media_bytes: 5, ..Limits::default() };
    assert!(matches!(read_pictures(&mut Reader::new(&short), &one, &sc), Err(OdgError::TooComplex { what: "bytes of pictures", max: 5 })));
    // An element of another namespace that is called `blob` is none of the file's.
    let stranger = El {
        name: "x:blob".to_owned(),
        attrs: vec![("xmlns:x".to_owned(), "urn:other".to_owned()), ("id".to_owned(), "9".to_owned())],
        children: Vec::new(),
    };
    let other = root(vec![Node::El(stranger)]);
    let sc = Sc::empty().enter(&other);
    let mut r = Reader::new(&limits);
    assert!(read_pictures(&mut r, &other, &sc).unwrap().0.is_empty());
    assert_eq!(r.items_room(), limits.max_items, "and is charged nothing");
}

/// A blob whose text is in more than one node (a comment between two runs of it, as another program's writer may leave one) is read as the text it makes together.
#[test]
fn a_blob_whose_text_is_in_several_nodes_is_read_as_one_text() {
    let split = Node::El(El {
        name: format!("{P}:blob"),
        attrs: vec![("id".to_owned(), "5".to_owned())],
        children: vec![Node::Text("Zm9v".to_owned()), Node::Comment("c".to_owned()), Node::Text("Yg==".to_owned())],
    });
    let file = root(vec![split]);
    let sc = Sc::empty().enter(&file);
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let pictures = read_pictures(&mut r, &file, &sc).unwrap();
    assert_eq!(pictures.get(BlobId(5)).as_deref(), Some(b"foob".as_slice()));
    assert_eq!(limits.max_media_bytes - r.media_left, 6, "charged as the eight characters it holds stand for");
}

/// Every text of up to eight characters, by the kinds of character the decoder tells apart (one of the alphabet, the padding, a blank, anything else: which one of a kind
/// changes the bytes and not their number), decodes to no more than the charge for its length, and one of the alphabet alone to exactly it: what the Kani harnesses of
/// `picture_bytes` prove for one to seven characters, for eight too.
#[test]
fn every_text_of_up_to_eight_characters_is_charged_no_less_than_it_decodes_to() {
    const KINDS: [char; 4] = ['A', '=', ' ', '!'];
    for len in 0..=8u32 {
        for n in 0..4usize.pow(len) {
            let text: String = (0..len).map(|i| KINDS[n / 4usize.pow(i) % 4]).collect();
            if let Some(bytes) = base64_decoded(&text) {
                assert!(bytes.len() as u64 <= picture_bytes(text.len()), "{text:?}");
            }
        }
        let plain = "A".repeat(len as usize);
        assert_eq!(base64_decoded(&plain).map(|bytes| bytes.len() as u64), Some(picture_bytes(plain.len())), "{plain}");
    }
}

/// A blob whose text has no padding is charged the bytes it decodes to, before it is decoded (the harness
/// `a_blob_is_charged_no_less_than_the_bytes_its_text_decodes_to`: a quarter of the characters, three bytes each, was charged, which for `AAA` is none of the two bytes the
/// decoder makes of it, and two bytes short for every text whose length is three past a multiple of four).
#[test]
fn a_blob_whose_text_has_no_padding_is_charged_the_bytes_it_decodes_to() {
    for (text, decoded) in [("AAA", 2usize), ("AA", 1), ("A", 0), ("Zm9vYmE", 5), ("Zm9vYg", 4), ("Zm9vYmFy", 6)] {
        let file = root(vec![blob("1", text)]);
        let sc = Sc::empty().enter(&file);
        let limits = Limits::default();
        let mut r = Reader::new(&limits);
        let pictures = read_pictures(&mut r, &file, &sc).unwrap();
        assert_eq!(pictures.get(BlobId(1)).map(|bytes| bytes.len()), Some(decoded), "{text}");
        assert_eq!(limits.max_media_bytes - r.media_left, decoded as u64, "{text}: charged the bytes it decodes to");
        // A budget of one byte fewer refuses it, before it is decoded.
        if decoded > 0 {
            let short = Limits { max_media_bytes: decoded as u64 - 1, ..Limits::default() };
            assert!(
                matches!(read_pictures(&mut Reader::new(&short), &file, &sc), Err(OdgError::TooComplex { what: "bytes of pictures", .. })),
                "{text}"
            );
        }
    }
}

/// A picture written is in the list of the blobs once, and read again it is the picture of the shape that named it.
#[test]
fn a_picture_is_written_as_a_blob_once_and_read_again() {
    let media = |part: &str| Arc::new(Media { part: Arc::from(part), content_type: Arc::from("image/png"), bytes: Arc::from(vec![1u8, 2, 3, 4, 5]) });
    let shape = |id: u32, part: &str| {
        let mut s = Shape::new(id);
        s.kind = ShapeType::Foreign;
        s.foreign = Some(Arc::new(ForeignData { picture: Some(media(part)), attrs: RawAttrs::new(), ..ForeignData::default() }));
        Arc::new(s)
    };
    let master = Master { id: 1, shapes: ShapeList::from_vec(vec![shape(1, "a.png"), shape(2, "b.png")]), ..Master::default() };
    let mut sink = MemBlobs::new();
    let mut el = master_el(&master, &mut sink).unwrap();
    let blobs = blob_els(&sink);
    assert_eq!(blobs.len(), 1);
    assert_eq!(blobs.first().map(El::text).as_deref(), Some("AQIDBAU="));
    let file = root(blobs.into_iter().map(Node::El).collect());
    let sc = Sc::empty().enter(&file);
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let pictures = read_pictures(&mut r, &file, &sc).unwrap();
    let got = read_master(&mut r, &mut el, &pictures).unwrap().unwrap();
    assert_eq!(*got, master);
}

/// The tree an estimate is made for is never smaller than the tree: counted from the figures of a rich master before the tree is made, and held to the items of the
/// tree that is made, at the price of an item and what the file makes of it.
#[test]
fn the_estimate_of_a_masters_tree_is_never_below_what_the_tree_holds() {
    let mut master = Master { id: 1, ..Master::default() };
    let mut shapes = Vec::new();
    for id in 1..=20u32 {
        let mut s = Shape::new(id);
        s.name = Some(Arc::from("n"));
        s.name_u = Some(Arc::from("u"));
        s.kind = ShapeType::Foreign;
        s.foreign = Some(Arc::new(ForeignData {
            rel_id: Some(Arc::from("r")),
            text: Some(Arc::from("t")),
            attrs: RawAttrs::from_pairs([("a", "b")]),
            picture: Some(Arc::new(Media { part: Arc::from("p"), content_type: Arc::from("c"), bytes: Arc::from(vec![9u8; 100]) })),
            ..ForeignData::default()
        }));
        let sheet = Arc::make_mut(&mut s.sheet);
        for k in 0..30 {
            sheet.cells.insert(CellName::new(&format!("C{k}")), Cell::read(Some("1+1"), Some("2"), Some("IN"), None, &mut 1_000));
        }
        s.raw = RawAttrs::from_pairs([("k", "v")]);
        shapes.push(Arc::new(s));
    }
    master.shapes = ShapeList::from_vec(shapes);
    master.raw = RawAttrs::from_pairs([("m", "n")]);
    let figures = crate::figures::of_masters([&Arc::new(master.clone())]);
    let el = master_el(&master, &mut MemBlobs::new()).unwrap();
    // The items of the tree, as the XML reader counts them: each element, attribute and text.
    let mut items = 0u64;
    let mut stack = vec![&el];
    while let Some(e) = stack.pop() {
        items += 1 + e.attrs.len() as u64;
        for c in &e.children {
            match c {
                Node::El(child) => stack.push(child),
                _ => items += 1,
            }
        }
    }
    let estimate = tree_bytes(&figures, 1);
    assert!(
        estimate >= items * (TREE_ITEM_BYTES + OUT_ITEM_BYTES) + figures.text_bytes * 3,
        "{estimate} bytes estimated for a tree of {items} items"
    );
}
