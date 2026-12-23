//! A drawing inside an image (the vectors): an SVG whose root has `content`, and a PNG
//! with a text chunk before its first `IDAT`. Every image is built here: the SVG by hand, the PNG chunk by chunk (its CRC too, though the reader does not check it). The
//! engine's vectors (the open) are the engine's tests.

use diacraft_mxfile::embed::holds_drawing;
use diacraft_mxfile::{ErrorKind, Form, Limits, Read, read, read_counted};
use diacraft_testkit::mxfile as enc;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// The drawing: one empty page "P".
const PAGE_P: &str =
    r#"<mxfile><diagram name="P"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel></diagram></mxfile>"#;

/// The text, as the vector writes it.
const ENCODED_P: &str = "%3Cmxfile%3E%3Cdiagram%20name%3D%22P%22%3E%3C%2Fdiagram%3E%3C%2Fmxfile%3E";

/// One PNG chunk: the length, the type, the data and the CRC of the type and the data.
fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut crc = flate2::Crc::new();
    crc.update(kind);
    crc.update(data);
    let mut out = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc.sum().to_be_bytes());
    out
}

fn ihdr() -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&1u32.to_be_bytes());
    data.extend_from_slice(&1u32.to_be_bytes());
    data.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(b"IHDR", &data)
}

fn idat() -> Vec<u8> {
    chunk(b"IDAT", &enc::deflate_zlib(&[0, 0, 0, 0, 0], 9))
}

fn iend() -> Vec<u8> {
    chunk(b"IEND", b"")
}

/// A PNG of `IHDR`, the chunks under test, one `IDAT` and `IEND`.
fn png(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    out.extend(ihdr());
    out.extend(chunks.concat());
    out.extend(idat());
    out.extend(iend());
    out
}

fn text_chunk(keyword: &str, text: &[u8]) -> Vec<u8> {
    let mut data = keyword.as_bytes().to_vec();
    data.push(0);
    data.extend_from_slice(text);
    chunk(b"tEXt", &data)
}

fn compressed_chunk(keyword: &str, method: u8, stream: &[u8]) -> Vec<u8> {
    let mut data = keyword.as_bytes().to_vec();
    data.push(0);
    data.push(method);
    data.extend_from_slice(stream);
    chunk(b"zTXt", &data)
}

/// An SVG whose root has `content` written as `value` (already escaped).
fn svg(value: &str) -> Vec<u8> {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" content="{value}"><rect width="10" height="10"/></svg>"#).into_bytes()
}

/// The read of `bytes`, which is to give one page named `name` with its layer and no shapes, in the image form `form`.
fn one_page(bytes: &[u8], name: &str, form: Form, what: &str) -> Read {
    let read = read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: {} {}", e.class, e.words));
    assert_eq!(read.doc.pages.len(), 1, "{what}");
    let page = read.doc.pages.get(0).unwrap();
    assert_eq!(&*page.name, name, "{what}");
    assert!(page.shapes.is_empty(), "{what}");
    assert_eq!(read.report.form, form, "{what}");
    read
}

/// The refusal of `bytes`.
fn refusal(bytes: &[u8], limits: &Limits) -> (ErrorKind, &'static str, String) {
    match read(bytes, limits) {
        Ok(read) => panic!("read: {} pages", read.doc.pages.len()),
        Err(e) => (e.kind, e.class, e.words),
    }
}

/// An image that holds no drawing is not this reader's: the next reader takes it.
fn not_mine(bytes: &[u8], what: &str) {
    match read(bytes, &Limits::default()) {
        Ok(read) => panic!("{what}: read {} pages", read.doc.pages.len()),
        Err(e) => assert_eq!((e.kind, e.class), (ErrorKind::NotMine, "drawio_not_a_drawing"), "{what}: {}", e.words),
    }
}

#[test]
fn v15_an_svg_whose_content_is_the_file_opens_as_it_is_and_uri_encoded() {
    let escaped = enc::escape_attr(PAGE_P);
    one_page(&svg(&escaped), "P", Form::Svg, "the XML as it is");
    one_page(&svg(&enc::uri_encode(PAGE_P)), "P", Form::Svg, "URI-encoded");
}

#[test]
fn v16_a_png_with_the_file_in_a_text_chunk_before_idat_opens() {
    one_page(&png(&[text_chunk("mxfile", ENCODED_P.as_bytes())]), "P", Form::Png, "tEXt");
    let stream = enc::deflate_zlib(ENCODED_P.as_bytes(), 9);
    one_page(&png(&[compressed_chunk("mxGraphModel", 0, &stream)]), "P", Form::Png, "zTXt with zlib");
    // The method byte is skipped whatever it holds.
    one_page(&png(&[compressed_chunk("mxfile", 200, &stream)]), "P", Form::Png, "zTXt with another method byte");
    // A chunk placed after IDAT: no drawing.
    let mut after = SIGNATURE.to_vec();
    after.extend(ihdr());
    after.extend(idat());
    after.extend(text_chunk("mxfile", ENCODED_P.as_bytes()));
    after.extend(iend());
    not_mine(&after, "a tEXt chunk after IDAT");
    // A chunk whose stated length runs past the end of the file: no drawing, no panic.
    let whole = png(&[text_chunk("mxfile", ENCODED_P.as_bytes())]);
    for cut in [whole.len() - 1, 8 + 25 + 8 + 10, 8 + 25 + 4, 8 + 25, 8 + 3, 8] {
        let truncated = &whole[..cut.min(whole.len())];
        let truncated_before_idat: &[u8] = truncated;
        match read(truncated_before_idat, &Limits::default()) {
            // A cut that leaves the whole diagram chunk (only IDAT or IEND is cut) still reads.
            Ok(_) => assert!(cut > 8 + 25 + 12 + 7 + ENCODED_P.len(), "cut at {cut} read"),
            Err(e) => assert_eq!(e.class, "drawio_not_a_drawing", "cut at {cut}"),
        }
    }
    let mut long = SIGNATURE.to_vec();
    long.extend(ihdr());
    let mut bad = text_chunk("mxfile", ENCODED_P.as_bytes());
    bad[..4].copy_from_slice(&1_000_000u32.to_be_bytes());
    long.extend(bad);
    not_mine(&long, "a length past the end of the file");
}

#[test]
fn v34_an_image_with_no_drawing_is_not_mine() {
    not_mine(br#"<svg xmlns="http://www.w3.org/2000/svg"><rect/></svg>"#, "a plain picture");
    not_mine(&svg("&lt;mxlibrary&gt;[]&lt;/mxlibrary&gt;"), "a library of shapes");
    not_mine(&svg("hello"), "text that is no Base64");
    not_mine(&svg(""), "empty content");
    not_mine(&svg("  "), "blank content");
    not_mine(&svg("&lt;html&gt;&lt;/html&gt;"), "another root");
    // An internal subset: no drawing, and not a refusal of the entity.
    let mut with_subset = br#"<!DOCTYPE svg [<!ENTITY a "b">]>"#.to_vec();
    with_subset.extend(svg(&enc::escape_attr(PAGE_P)));
    not_mine(&with_subset, "a document type with an internal subset");
    // A document type with an external id and no subset is read and ignored.
    let mut external =
        br#"<?xml version="1.0" standalone="no"?><!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">"#
            .to_vec();
    external.extend(svg(&enc::escape_attr(PAGE_P)));
    one_page(&external, "P", Form::Svg, "an external document type");
    // A document type that is neither is no drawing.
    let mut bare = b"<!DOCTYPE svg>".to_vec();
    bare.extend(svg(&enc::escape_attr(PAGE_P)));
    not_mine(&bare, "a bare document type");
}

#[test]
fn v35_the_base64_form_is_unescaped_as_javascript_does_and_the_percent_form_is_decoded_once() {
    let vector = "JTNDbXhmaWxlJTNFJTNDZGlhZ3JhbSUyMG5hbWUlM0QlMjJDYWYlRTklMjIlM0UlM0MvZGlhZ3JhbSUzRSUzQy9teGZpbGUlM0U=";
    one_page(&svg(vector), "Caf\u{e9}", Form::Svg, "the escape form");
    // %uXXXX is a UTF-16 unit, a pair of them is one character, and a byte of the Base64 text is the character of its number.
    let escaped = b"%3Cmxfile%3E%3Cdiagram%20name%3D%22%u20AC%uD83D%uDE00\xE9%22%3E%3C/diagram%3E%3C/mxfile%3E";
    one_page(&svg(&enc::base64(escaped)), "\u{20ac}\u{1f600}\u{e9}", Form::Svg, "UTF-16 units and raw bytes");
    // A `%` that is no escape stays itself: `%zz` in a name.
    let percent = b"%3Cmxfile%3E%3Cdiagram%20name%3D%22%zz%u12%22%3E%3C/diagram%3E%3C/mxfile%3E";
    one_page(&svg(&enc::base64(percent)), "%zz%u12", Form::Svg, "percent signs that are no escape");
    // The XML itself in the Base64 form: unescape leaves it, and it is not URI-decoded since it does not start with `%`.
    one_page(&svg(&enc::base64(PAGE_P.as_bytes())), "P", Form::Svg, "Base64 of the XML");
    one_page(&svg(&format!("  \n {}", enc::escape_attr(PAGE_P))), "P", Form::Svg, "white space before the XML");
    not_mine(&svg("%253Cmxfile%253E"), "URI-encoded twice");
    not_mine(&svg("%3Cmxfile%ZZ"), "a percent form that does not decode");
    not_mine(&svg(&enc::base64(b"%3Cmxfile%ZZ")), "a Base64 form whose URI step fails");
    not_mine(&svg("A"), "a Base64 form of an impossible length");
}

#[test]
fn v36_png_text_chunks_as_they_are_read() {
    let spaced =
        "%3CmxGraphModel%3E%3Croot%3E%3CmxCell+id%3D%220%22%2F%3E%3CmxCell+id%3D%221%22+parent%3D%220%22%2F%3E%3C%2Froot%3E%3C%2FmxGraphModel%3E";
    let raw = enc::deflate_raw(spaced.as_bytes(), 9);
    one_page(&png(&[compressed_chunk("mxGraphModel", 0, &raw)]), "Page-1", Form::Png, "raw DEFLATE, `+` for spaces");
    let twice = enc::uri_encode(ENCODED_P);
    one_page(&png(&[text_chunk("mxfile", twice.as_bytes())]), "P", Form::Png, "URI-encoded twice");
    // Not the keyword, not the kind of chunk, or not before IDAT.
    not_mine(&png(&[text_chunk("drawio", ENCODED_P.as_bytes())]), "another keyword");
    let mut itxt = b"mxfile\0\0\0\0\0".to_vec();
    itxt.extend_from_slice(ENCODED_P.as_bytes());
    not_mine(&png(&[chunk(b"iTXt", &itxt)]), "an iTXt chunk");
    let mut first = SIGNATURE.to_vec();
    first.extend(text_chunk("mxfile", ENCODED_P.as_bytes()));
    first.extend(ihdr());
    first.extend(idat());
    first.extend(iend());
    not_mine(&first, "a first chunk that is not IHDR");
    not_mine(&png(&[text_chunk("mxfile", b"hello")]), "text that is no drawing");
    not_mine(&png(&[text_chunk("mxfile", b"%3Cmxlibrary%3E%5B%5D%3C%2Fmxlibrary%3E")]), "a library");
    not_mine(&png(&[text_chunk("mxfile", b"%3Cmxfile%ZZ")]), "a URI step that fails");
    not_mine(&png(&[compressed_chunk("mxfile", 0, b"not a stream at all")]), "a stream that is none");
    not_mine(&png(&[compressed_chunk("mxfile", 0, &enc::deflate_zlib(b"%3Cmxfile%3E\xff", 9))]), "bytes that are not UTF-8");
    not_mine(&png(&[text_chunk("other", b"x")]), "no diagram chunk at all");
    // The first of the two keywords' chunks holds the drawing, and an iTXt or a stray keyword before it is passed over.
    let both = png(&[chunk(b"iTXt", &itxt), text_chunk("Software", b"x"), text_chunk("mxfile", ENCODED_P.as_bytes())]);
    one_page(&both, "P", Form::Png, "after other chunks");
    // Latin-1: each byte of a tEXt is the character of its number.
    one_page(&png(&[text_chunk("mxfile", b"<mxfile><diagram name=\"Caf\xe9\"></diagram></mxfile>")]), "Caf\u{e9}", Form::Png, "Latin-1");
    // The text ends at a second NUL.
    one_page(&png(&[text_chunk("mxfile", format!("{ENCODED_P}\0junk").as_bytes())]), "P", Form::Png, "a second NUL");
    // A wrong CRC is not looked at.
    let mut wrong = text_chunk("mxfile", ENCODED_P.as_bytes());
    let at = wrong.len() - 1;
    wrong[at] ^= 0xFF;
    one_page(&png(&[wrong]), "P", Form::Png, "a wrong CRC");
}

#[test]
fn v36_a_hostile_chunk_ends_the_walk_with_no_drawing() {
    let mut huge = SIGNATURE.to_vec();
    huge.extend(ihdr());
    huge.extend(4_294_967_280u32.to_be_bytes());
    huge.extend_from_slice(b"tEXt");
    huge.extend_from_slice(b"mxfile\0");
    let mut work = diacraft_mxfile::ReadWork::default();
    let e = read_counted(&huge, &Limits::default(), &mut work).expect_err("not read");
    assert_eq!((e.kind, e.class), (ErrorKind::NotMine, "drawio_not_a_drawing"));
    assert!(work.total() < 1000, "nothing walked or made for it: {} steps", work.total());
    // 10,001 chunks of no data before IDAT: the walk passes its cap, and a drawing after them is never reached.
    let empty = chunk(b"nada", b"");
    let mut many: Vec<Vec<u8>> = vec![empty.clone(); 10_001];
    not_mine(&png(&many), "10,001 chunks");
    many.push(text_chunk("mxfile", ENCODED_P.as_bytes()));
    let e = read_counted(&png(&many), &Limits::default(), &mut work).expect_err("not read");
    assert_eq!(e.class, "drawio_not_a_drawing");
    assert!(work.total() < 200_000, "the walk stops at its cap: {} steps", work.total());
    // The cap counts IHDR too: 9,998 empty chunks leave room for a diagram as the 10,000th chunk, and 9,999 do not.
    let at_cap = |n: usize| {
        let mut chunks = vec![empty.clone(); n];
        chunks.push(text_chunk("mxfile", ENCODED_P.as_bytes()));
        png(&chunks)
    };
    one_page(&at_cap(9_998), "P", Form::Png, "the 10,000th chunk");
    not_mine(&at_cap(9_999), "the 10,001st chunk");
}

#[test]
fn v36_a_bomb_in_a_chunk_is_a_refusal_and_not_a_picture() {
    let stream = enc::bomb(b'A', 100 << 20);
    for compressed in [compressed_chunk("mxfile", 0, &stream), {
        // A zlib stream of the same.
        let a = vec![b'A'; 4 << 20];
        compressed_chunk("mxGraphModel", 0, &enc::deflate_zlib(&a, 9))
    }] {
        let (kind, class, words) = refusal(&png(&[compressed]), &Limits::default());
        assert_eq!((kind, class), (ErrorKind::TooBig, "drawio_ratio_exceeded"), "{words}");
    }
    // A stream that passes the cap of a page under the ratio is too large.
    let varied: Vec<u8> = (0..3_000_000u32).map(|i| b'a' + u8::try_from((i.wrapping_mul(2_654_435_761) >> 13) % 26).unwrap()).collect();
    let limits = Limits { max_page_text: 1 << 20, ..Limits::default() };
    let (kind, class, words) = refusal(&png(&[compressed_chunk("mxfile", 0, &enc::deflate_zlib(&varied, 9))]), &limits);
    assert_eq!((kind, class), (ErrorKind::TooBig, "drawio_too_large"), "{words}");
}

#[test]
fn v39_the_content_of_an_svg_is_held_to_its_cap_once_its_references_are_replaced() {
    let limits = Limits { max_svg_content: 4096, ..Limits::default() };
    // A `content` of exactly `len` bytes once replaced: the drawing, padded by a comment, each `<` written as a reference.
    let of = |len: usize| {
        let (head, tail) = ("<mxfile><!--", "--><diagram name=\"P\"/></mxfile>");
        let pad = "x".repeat(len - head.len() - tail.len());
        svg(&enc::escape_attr(&format!("{head}{pad}{tail}")))
    };
    assert!(of(4096).len() > 4096 + 16, "the escaped value is longer than the cap");
    let read = read(&of(4096), &limits).expect("exactly the cap");
    assert_eq!(read.doc.pages.len(), 1);
    let (kind, class, words) = refusal(&of(4097), &limits);
    assert_eq!((kind, class), (ErrorKind::TooBig, "drawio_too_large"), "{words}");
    assert!(words.contains("4096 bytes"), "the cap is named: {words}");
}

#[test]
fn an_svg_root_that_is_not_well_formed_in_its_start_tag_holds_no_drawing() {
    let body = enc::escape_attr(PAGE_P);
    for (what, bytes) in [
        ("an unterminated value", format!(r#"<svg content="{body}"#)),
        ("an unterminated tag", format!(r#"<svg content="{body}""#)),
        ("a literal `<` in the value", r#"<svg content="<mxfile/>"/>"#.to_owned()),
        ("an unknown entity", format!(r#"<svg content="&nbsp;{body}"/>"#)),
        ("a reference to NUL", format!(r#"<svg content="&#0;{body}"/>"#)),
        ("a reference past Unicode", format!(r#"<svg content="&#x110000;{body}"/>"#)),
        ("a reference with endless digits", format!(r#"<svg content="&#{};{body}"/>"#, "9".repeat(5000))),
        ("a reference that is cut", format!(r#"<svg content="&lt{body}"/>"#)),
        ("content twice", format!(r#"<svg content="{body}" content="{body}"/>"#)),
        ("no value", r#"<svg content/>"#.to_owned()),
        ("no quotes", format!(r#"<svg content={body}/>"#)),
        ("attributes with nothing between", format!(r#"<svg a="1"content="{body}"/>"#)),
        ("another attribute's name", format!(r#"<svg xlink:content="{body}" data-content="{body}"/>"#)),
        ("content in a child", format!(r#"<svg><g content="{body}"/></svg>"#)),
        ("a namespaced root", format!(r#"<x:svg content="{body}"/>"#)),
        ("no root after the prolog", format!(r#"<!DOCTYPE svg PUBLIC "a" "b"><mxfile content="{body}"/>"#)),
    ] {
        not_mine(bytes.as_bytes(), what);
    }
    let mut latin = b"<svg content=\"".to_vec();
    latin.extend_from_slice(body.as_bytes());
    latin.extend_from_slice(b"\xff\"/>");
    not_mine(&latin, "a value that is not UTF-8");
}

#[test]
fn the_start_tag_reads_as_xml_writes_it() {
    // Single quotes, numeric references, white space around `=`, a self-closing root, comments and instructions before it, and attributes around `content`.
    let value = enc::escape_attr(PAGE_P).replace("&quot;P&quot;", "&#x22;P&#34;");
    let text = format!("<?xml version=\"1.0\"?>\n<!-- drawn -->\n<?pi x?>\n<svg a=\"x&amp;y\"\n content\t= '{value}' b='\"'/>");
    one_page(text.as_bytes(), "P", Form::Svg, "XML's own forms");
    // A literal line break in the value reads as a space, as XML says.
    let broken = enc::escape_attr(PAGE_P).replace("&lt;diagram ", "&lt;diagram\r\n");
    one_page(format!("<svg content=\"{broken}\"/>").as_bytes(), "P", Form::Svg, "a line break in the value");
    // A name with a reference to a line feed keeps it as a line feed inside the XML (a space once the XML of the page is read).
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(format!("<svg content=\"{}\"/>", enc::escape_attr(PAGE_P)).encode_utf16().flat_map(u16::to_le_bytes));
    one_page(&utf16, "P", Form::Svg, "UTF-16");
}

#[test]
fn the_text_inside_an_image_is_read_as_a_diagram_file_of_it() {
    // A declared encoding in it is not looked at: the text is characters already.
    let declared = format!("<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>\n{}", PAGE_P.replace("\"P\"", "\"Caf\u{e9}\""));
    one_page(&svg(&enc::escape_attr(&declared).replace('\n', "&#10;")), "Caf\u{e9}", Form::Svg, "a declaration of another encoding");
    one_page(&png(&[text_chunk("mxfile", enc::uri_encode(&declared).as_bytes())]), "Caf\u{e9}", Form::Png, "the same in a PNG");
    // A document type in it is refused, in words, and is not handed on.
    let entity = format!("<!DOCTYPE mxfile [<!ENTITY a \"b\">]>{PAGE_P}");
    for bytes in [svg(&enc::escape_attr(&entity)), png(&[text_chunk("mxfile", enc::uri_encode(&entity).as_bytes())])] {
        let (kind, class, _) = refusal(&bytes, &Limits::default());
        assert_eq!((kind, class), (ErrorKind::Refused, "drawio_entity_refused"));
    }
    // XML that does not parse is a refusal, once the image is claimed; the characters XML cannot hold are cleaned out of the text first.
    let (kind, class, _) = refusal(&svg(&enc::escape_attr("<mxfile><diagram>")), &Limits::default());
    assert_eq!((kind, class), (ErrorKind::Damaged, "xml_malformed"));
    let dirty = enc::uri_encode(&PAGE_P.replace("\"P\"", "\"P\u{1}\""));
    one_page(&svg(&dirty), "P", Form::Svg, "a control character is cleaned");
    // The caps of the file's pages hold the text inside: a page past the cap of a page's text is too large.
    let limits = Limits { max_page_text: 64, ..Limits::default() };
    let (kind, class, _) = refusal(&svg(&enc::escape_attr(PAGE_P)), &limits);
    assert_eq!((kind, class), (ErrorKind::TooBig, "drawio_too_large"));
    // A bare model in an image is one page named "Page-1"; a compressed page inside reads.
    let model = "<mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/></root></mxGraphModel>";
    one_page(&svg(&enc::escape_attr(model)), "Page-1", Form::Svg, "a bare model");
    let packed = enc::mxfile(&[enc::compressed_page("Z", "")]);
    one_page(&svg(&enc::uri_encode(&packed)), "Z", Form::Svg, "a compressed page inside");
}

/// Whether an image holds a drawing is the read's own answer, given without the drawing being read: no only where the read declines it or it is no image; a budget passed while
/// deciding is yes, since the open then says the refusal.
#[test]
fn whether_an_image_holds_a_drawing_is_the_reads_own_answer() {
    let limits = Limits::default();
    let diagram = png(&[text_chunk("mxfile", ENCODED_P.as_bytes())]);
    let bomb = png(&[compressed_chunk("mxfile", 0, &enc::bomb(b'A', 100 << 20))]);
    for (bytes, held, what) in [
        (diagram.clone(), true, "a diagram in a PNG"),
        (svg(&enc::escape_attr(PAGE_P)), true, "a diagram in an SVG"),
        (bomb, true, "a budget passed"),
        (png(&[text_chunk("Software", b"x")]), false, "a plain PNG"),
        (svg("hello"), false, "a content that is no diagram"),
        (PAGE_P.as_bytes().to_vec(), false, "a diagram file is no image"),
        (b"words".to_vec(), false, "any other file"),
    ] {
        assert_eq!(holds_drawing(&bytes, &limits), held, "{what}");
    }
    // A file past the cap of a file is not looked into.
    assert!(!holds_drawing(&diagram, &Limits { max_file_bytes: 20, ..Limits::default() }));
}
