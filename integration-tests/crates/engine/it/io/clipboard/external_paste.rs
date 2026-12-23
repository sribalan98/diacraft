//! What a paste reads of another program's data (`diacraft_engine::external`), format by format, from data composed here, and its refusals. No
//! test reads a real clipboard.

use std::sync::Arc;

use diacraft_engine::external::{self, Content, External, Kind, Picture, Read};

const NS: &str = "http://www.w3.org/2000/svg";

/// A GIF 2 pixels by 1: its header, a colour table, one frame and the trailer.
pub(crate) const GIF: &[u8] = b"GIF89a\x02\0\x01\0\x80\0\0\0\0\0\xff\xff\xff,\0\0\0\0\x02\0\x01\0\0\x02\x02\x44\x0a\0;";

/// A folder of a test's own, removed when it ends.
pub(crate) struct Scratch(pub(crate) std::path::PathBuf);

impl Scratch {
    pub(crate) fn new(name: &str) -> Scratch {
        let path = std::env::temp_dir().join(format!("diacraft-engine-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Scratch(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // A test's folder that cannot be removed is left.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn content(kind: Kind, bytes: &[u8]) -> Content {
    match external::read(kind, bytes) {
        Ok(Read::Content(external)) => external.content,
        other => panic!("{kind:?}: {other:?}"),
    }
}

fn text_of(kind: Kind, bytes: &[u8]) -> String {
    match content(kind, bytes) {
        Content::Text(text) => text.to_string(),
        other => panic!("{kind:?}: {other:?}"),
    }
}

fn picture_of(kind: Kind, bytes: &[u8]) -> Picture {
    match content(kind, bytes) {
        Content::Picture(picture) => picture,
        other => panic!("{kind:?}: {other:?}"),
    }
}

fn nothing(kind: Kind, bytes: &[u8]) -> Option<String> {
    match external::read(kind, bytes) {
        Ok(Read::Nothing(why)) => why,
        other => panic!("{kind:?}: {other:?}"),
    }
}

/// The words of a format passed over: one a paste cannot make into what it makes of that kind.
fn skipped(kind: Kind, bytes: &[u8]) -> String {
    match external::read(kind, bytes) {
        Ok(Read::Skipped(why)) => why,
        other => panic!("{kind:?}: {other:?}"),
    }
}

fn refused(kind: Kind, bytes: &[u8]) -> String {
    match external::read(kind, bytes) {
        Err(why) => why,
        Ok(read) => panic!("{kind:?}: read {read:?}"),
    }
}

/// The straight RGBA pixels of a PNG.
pub(crate) fn pixels(png_bytes: &[u8]) -> (u32, u32, Vec<[u8; 4]>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut out).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width, info.height, out[..info.buffer_size()].as_chunks::<4>().0.to_vec())
}

pub(crate) fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&vec![255; (width * height * 4) as usize]).unwrap();
    }
    out
}

#[test]
fn text_comes_as_utf_8_or_utf_16_with_line_feeds_and_without_the_marks_of_windows() {
    assert_eq!(text_of(Kind::Text, "Alpha\r\nÜnïcødé ✓\rC\n".as_bytes()), "Alpha\nÜnïcødé ✓\nC\n");
    assert_eq!(text_of(Kind::Text, b"\xEF\xBB\xBFAlpha\r\n\0\0\0"), "Alpha\n", "a byte order mark and the NULs of a Windows block go");
    assert_eq!(text_of(Kind::Text, b"a\x07b\x00c\tD"), "abc\tD", "characters a label cannot hold are left out");
    let utf16 = |text: &str, little: bool| -> Vec<u8> {
        let mark: u16 = 0xFEFF;
        std::iter::once(mark).chain(text.encode_utf16()).chain([0]).flat_map(|u| if little { u.to_le_bytes() } else { u.to_be_bytes() }).collect()
    };
    for little in [true, false] {
        assert_eq!(text_of(Kind::Text, &utf16("Ü 𝄞\r\nb", little)), "Ü 𝄞\nb");
    }
    assert_eq!(nothing(Kind::Text, b""), None);
    assert_eq!(nothing(Kind::Text, b" \r\n\t \0"), None, "white space alone is nothing to paste, and none is made up");
    assert!(refused(Kind::Text, b"ok \xFF\xFE\xFD").contains("UTF-8"));
    assert!(refused(Kind::Text, &[0xFF, 0xFE, 0x00, 0xD8]).contains("UTF-16"), "a lone surrogate");
    let most = "a".repeat(diacraft_engine::draw::MAX_TEXT_CHARS);
    assert_eq!(text_of(Kind::Text, most.as_bytes()).chars().count(), diacraft_engine::draw::MAX_TEXT_CHARS);
    let why = refused(Kind::Text, format!("{most}b").as_bytes());
    assert!(why.contains("100000 characters"), "{why}");
}

/// A block of Windows' `HTML Format` as V1 writes it, with the offsets given.
pub(crate) fn cf_html(fragment: &str, offsets: Option<[i64; 4]>, eol: &str) -> Vec<u8> {
    let head = |a: i64, b: i64, c: i64, d: i64| {
        let number = |n: i64| if n < 0 { n.to_string() } else { format!("{n:010}") };
        format!(
            "Version:0.9{eol}StartHTML:{}{eol}EndHTML:{}{eol}StartFragment:{}{eol}EndFragment:{}{eol}",
            number(a),
            number(b),
            number(c),
            number(d)
        )
    };
    let pre = "<html><body>\r\n<!--StartFragment-->";
    let post = "<!--EndFragment-->\r\n</body></html>";
    let start = head(0, 0, 0, 0).len();
    let real = [start, start + pre.len() + fragment.len() + post.len(), start + pre.len(), start + pre.len() + fragment.len()].map(|n| n as i64);
    let [a, b, c, d] = offsets.unwrap_or(real);
    let mut out = head(a, b, c, d).into_bytes();
    out.extend_from_slice(pre.as_bytes());
    out.extend_from_slice(fragment.as_bytes());
    out.extend_from_slice(post.as_bytes());
    out
}

/// The offsets are bytes, and the fragment of non-ASCII text is read by them.
#[test]
fn the_offsets_of_windows_html_are_bytes_and_checked_against_the_data() {
    let fragment = "<b>Alpha</b> Ünïcødé";
    assert_eq!(fragment.len(), 24);
    let block = cf_html(fragment, None, "\r\n");
    assert_eq!(block.len(), 197);
    let said = String::from_utf8(block.clone()).unwrap();
    for line in ["StartHTML:0000000105", "EndHTML:0000000197", "StartFragment:0000000139", "EndFragment:0000000163"] {
        assert!(said.contains(line), "{line}");
    }
    assert_eq!(text_of(Kind::CfHtml, &block), "Alpha Ünïcødé");
    let mut padded = block.clone();
    padded.extend([0; 12]);
    assert_eq!(text_of(Kind::CfHtml, &padded), "Alpha Ünïcødé", "the padding of a Windows block");
    for eol in ["\n", "\r"] {
        assert_eq!(text_of(Kind::CfHtml, &cf_html(fragment, None, eol)), "Alpha Ünïcødé");
    }
    // With no context.
    let start = cf_html(fragment, None, "\r\n").windows(3).position(|w| w == b"<b>").unwrap() as i64;
    let bare = cf_html(fragment, Some([-1, -1, start, start + 24]), "\r\n");
    let shift = start - bare.windows(3).position(|w| w == b"<b>").unwrap() as i64;
    let bare = cf_html(fragment, Some([-1, -1, start - shift, start - shift + 24]), "\r\n");
    assert_eq!(text_of(Kind::CfHtml, &bare), "Alpha Ünïcødé");
    // Refused, whichever offset is wrong.
    for (name, offsets) in [
        ("end past the data", [105, 197, 139, 400]),
        ("start after end", [105, 197, 163, 139]),
        ("negative", [105, 197, -2, 163]),
        ("fragment outside the context", [140, 197, 139, 163]),
        ("context past the data", [105, 999, 139, 163]),
        ("context reversed", [197, 105, 139, 163]),
        ("fragment in the header", [105, 197, 4, 163]),
        ("half a context", [-1, 197, 139, 163]),
        ("a huge number", [105, 197, 139, i64::MAX]),
        // Byte 147 is inside the two bytes of `Ü`.
        ("not UTF-8", [105, 197, 139, 153]),
    ] {
        let why = refused(Kind::CfHtml, &cf_html(fragment, Some(offsets), "\r\n"));
        assert!(why.contains("HTML") && (why.contains("offsets") || why.contains("UTF-8") || why.contains("number")), "{name}: {why}");
    }
    assert!(refused(Kind::CfHtml, b"<html><body>no header</body></html>").contains("header"));
    assert!(refused(Kind::CfHtml, b"Version:0.9\r\nStartFragment:1\r\n<p>").contains("header"));
    assert!(refused(Kind::CfHtml, b"Version:0.9\r\nStartHTML:x\r\n<p>").contains("number"));
}

#[test]
fn html_gives_its_embedded_picture_else_its_text_and_fetches_nothing() {
    use base64::Engine as _;
    let picture = png_bytes(3, 2);
    let data = base64::engine::general_purpose::STANDARD.encode(&picture);
    let (first, second) = data.split_at(data.len() / 2);
    let html = format!("<p>Words around</p><img alt=x src=\"data:image/png;base64,{first}\n {second}\"><img src='data:image/gif;base64,AAAA'>");
    assert_eq!(picture_of(Kind::Html, html.as_bytes()).bytes.as_ref(), picture.as_slice());
    let words = "<html><head><title>Not me</title><style>p{color:red}</style></head><body><p>First &amp; second</p><div>Third<br>Fourth</div>\
                 <script>alert('no')</script></body></html>";
    assert_eq!(text_of(Kind::Html, words.as_bytes()), "First & second\nThird\nFourth");
    let utf16: Vec<u8> = std::iter::once(0xFEFF_u16).chain("<p>Wïde</p>".encode_utf16()).flat_map(u16::to_le_bytes).collect();
    assert_eq!(text_of(Kind::Html, &utf16), "Wïde");
    // A picture elsewhere is not read; the text beside it is.
    for address in ["http://example.invalid/a.png", "https://example.invalid/a.png", "file:///etc/hostname", "//host/a.png", "cid:part", "a.png"] {
        let alone = format!("<img src=\"{address}\">");
        let why = nothing(Kind::Html, alone.as_bytes()).unwrap_or_default();
        assert!(why.contains("not fetched"), "{address}: {why}");
        assert_eq!(text_of(Kind::Html, format!("{alone}<p>caption</p>").as_bytes()), "caption", "{address}");
    }
    assert_eq!(nothing(Kind::Html, b"<div> <br> &nbsp; </div>"), None, "no text is made up");
    // A picture inside that holds nothing to paste leaves the text: an SVG, until its reader is here.
    let svg = base64::engine::general_purpose::STANDARD.encode(b"<svg xmlns='http://www.w3.org/2000/svg' width='1' height='1'/>");
    let html = format!("<img src='data:image/svg+xml;base64,{svg}'><p>beside it</p>");
    assert_eq!(text_of(Kind::Html, html.as_bytes()), "beside it");
    assert!(refused(Kind::Html, b"<img src=\"data:image/png;base64,@@@@\">").contains("broken"));
    assert!(refused(Kind::Html, b"<img src=\"data:image/png;base64,aGVsbG8=\">").contains("not a picture"));
    assert!(refused(Kind::Html, b"<p>\xFF\xFE\xFD</p>").contains("UTF-8"));
    assert!(refused(Kind::Html, &vec![b'a'; diacraft_engine::external::MAX_MARKUP_BYTES + 1]).contains("larger"));
    let long = format!("<p>{}</p>", "a".repeat(diacraft_engine::draw::MAX_TEXT_CHARS + 1));
    assert!(refused(Kind::Html, long.as_bytes()).contains("characters"));
}

#[test]
fn rich_text_gives_its_characters_and_breaks_and_none_of_its_tables() {
    let rtf = br"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fswiss Helvetica;}{\f1\fcharset0 Other;}}{\colortbl;\red255\green0\blue0;}
{\*\generator x;}{\info{\title Not me}}\pard\f0\fs24 Alpha\par \b \'dc n\'ef\u248?c\u248 \'3fd\'e9 \u10003?\par
\f1 tab\tab cell\cell end {\pict 0102} x\{y\}\\z \lquote q\rquote \emdash \~\bullet\par}";
    assert_eq!(text_of(Kind::Rtf, rtf), "Alpha\nÜ nïøcødé ✓\ntab\tcell\tend  x{y}\\z \u{2018}q\u{2019}\u{2014}\u{A0}\u{2022}\n");
    assert_eq!(text_of(Kind::Rtf, br"{\rtf1 \uc2\u10003 ab done}"), "✓ done", "two fallback characters pass");
    assert_eq!(text_of(Kind::Rtf, br"{\rtf1 {\uc0\u-10179 \u-8738 }}"), "\u{1F5DE}", "a surrogate pair of negative numbers");
    assert_eq!(text_of(Kind::Rtf, br"{\rtf1 a\bin3 }}}b}"), "ab", "binary data passed over");
    assert_eq!(text_of(Kind::Rtf, b"{\\rtf1 a\\\nb}\0\0"), "a\nb");
    // A byte of another code page is not guessed.
    for other in [br"{\rtf1\ansicpg1251 \'c0}".as_slice(), br"{\rtf1\ansicpg1252{\fonttbl{\f0\fcharset204 X;}}\f0 \'c0}"] {
        let why = nothing(Kind::Rtf, other).unwrap();
        assert!(why.contains("code page"), "{why}");
    }
    assert_eq!(text_of(Kind::Rtf, br"{\rtf1\ansicpg1251 ascii \u1040?}"), "ascii А", "Unicode needs no code page");
    assert_eq!(nothing(Kind::Rtf, br"{\rtf1 {\pict 0123}}"), None);
    for broken in [br"plain".as_slice(), br"{\rtf1 never closed", br"{\rtf1 \", br"{\rtf1 \'z}", br"{\rtf1"] {
        assert!(refused(Kind::Rtf, broken).contains("rich text"), "{:?}", String::from_utf8_lossy(broken));
    }
    let deep = format!("{{\\rtf1 {}{}}}", "{".repeat(300), "}".repeat(300));
    assert!(refused(Kind::Rtf, deep.as_bytes()).contains("deep"));
}

/// A packed device-independent bitmap: header, masks, palette and rows.
pub(crate) fn dib(header: u32, (width, height): (i32, i32), bpp: u16, compression: u32, masks: &[u32], rows: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(header.to_le_bytes());
    out.extend(width.to_le_bytes());
    out.extend(height.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(bpp.to_le_bytes());
    out.extend(compression.to_le_bytes());
    out.extend([0; 20]);
    while out.len() < header as usize {
        let at = (out.len() - 40) / 4;
        out.extend(masks.get(at).copied().unwrap_or(0).to_le_bytes());
    }
    if header == 40 {
        for mask in masks {
            out.extend(mask.to_le_bytes());
        }
    }
    out.extend_from_slice(rows);
    out
}

#[test]
fn a_bitmap_comes_the_right_way_up_with_its_alpha_where_it_says_one() {
    // 24 bits, bottom-up: the first row of the data is the bottom one. Rows are padded to four bytes.
    let rows = [[0, 0, 255, 0, 255, 0, 0, 0], [255, 0, 0, 255, 255, 255, 0, 0]].concat();
    let (w, h, px) = pixels(&picture_of(Kind::Dib, &dib(40, (2, 2), 24, 0, &[], &rows)).bytes);
    assert_eq!((w, h), (2, 2));
    assert_eq!(px, [[0, 0, 255, 255], [255, 255, 255, 255], [255, 0, 0, 255], [0, 255, 0, 255]], "bottom-up");
    let (_, _, top) = pixels(&picture_of(Kind::Dib, &dib(40, (2, -2), 24, 0, &[], &rows)).bytes);
    assert_eq!(top, [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255]], "top-down");
    // CF_DIBV5: bit fields with an alpha mask.
    let v5_rows = [[10, 20, 30, 128].as_slice(), &[1, 2, 3, 0]].concat();
    let masks = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000];
    let v5 = dib(124, (2, 1), 32, 3, &masks, &v5_rows);
    assert_eq!(pixels(&picture_of(Kind::Dib, &v5).bytes).2, [[30, 20, 10, 128], [3, 2, 1, 0]], "straight alpha");
    // Some programs repeat the three masks after the header before the pixels.
    let mut repeated = dib(124, (2, 1), 32, 3, &masks, &[]);
    for mask in &masks[..3] {
        repeated.extend(mask.to_le_bytes());
    }
    repeated.extend_from_slice(&v5_rows);
    assert_eq!(pixels(&picture_of(Kind::Dib, &repeated).bytes).2, [[30, 20, 10, 128], [3, 2, 1, 0]]);
    // CF_DIB: 32 bits with no mask; the fourth byte is unused, so opaque.
    let plain = dib(40, (2, 1), 32, 0, &[], &v5_rows);
    assert_eq!(pixels(&picture_of(Kind::Dib, &plain).bytes).2, [[30, 20, 10, 255], [3, 2, 1, 255]]);
    // An alpha mask with nothing anywhere: opaque.
    let clear = dib(124, (1, 1), 32, 3, &masks, &[10, 20, 30, 0]);
    assert_eq!(pixels(&picture_of(Kind::Dib, &clear).bytes).2, [[30, 20, 10, 255]]);
    // A palette of 8 bits.
    let mut palette = dib(40, (2, 1), 8, 0, &[], &[]);
    palette[32..36].copy_from_slice(&2u32.to_le_bytes());
    palette.extend([0, 0, 200, 0, 90, 0, 0, 0, 0, 1, 0, 0]);
    assert_eq!(pixels(&picture_of(Kind::Dib, &palette).bytes).2, [[200, 0, 0, 255], [0, 0, 90, 255]]);
    let picture = picture_of(Kind::Dib, &plain);
    assert!((picture.info.width - 2.0 / 96.0).abs() < 1e-12, "96 pixels to the inch");
    for (name, broken) in [
        ("cut short", dib(40, (100, 100), 24, 0, &[], &[0; 8])),
        ("huge", dib(40, (60_000, 60_000), 1, 0, &[], &[0; 8])),
        ("run length", dib(40, (2, 2), 8, 1, &[], &[0; 8])),
        ("no width", dib(40, (0, 2), 24, 0, &[], &[0; 8])),
        ("a core header", {
            let mut core = 12u32.to_le_bytes().to_vec();
            core.extend([1, 0, 1, 0, 1, 0, 24, 0, 0, 0, 0, 0]);
            core
        }),
        ("a header past the data", 5_000u32.to_le_bytes().to_vec()),
    ] {
        assert!(refused(Kind::Dib, &broken).contains("bitmap"), "{name}");
    }
}

#[test]
fn a_tiff_is_decoded_to_a_picture_that_is_drawn() {
    use tiff::encoder::{TiffEncoder, colortype};
    let mut rgb = std::io::Cursor::new(Vec::new());
    TiffEncoder::new(&mut rgb).unwrap().write_image::<colortype::RGB8>(2, 1, &[1, 2, 3, 4, 5, 6]).unwrap();
    let (w, h, px) = pixels(&picture_of(Kind::Tiff, rgb.get_ref()).bytes);
    assert_eq!((w, h, px), (2, 1, vec![[1, 2, 3, 255], [4, 5, 6, 255]]));
    let mut rgba = std::io::Cursor::new(Vec::new());
    TiffEncoder::new(&mut rgba)
        .unwrap()
        .with_compression(tiff::encoder::Compression::Lzw)
        .write_image::<colortype::RGBA8>(1, 1, &[100, 50, 25, 128])
        .unwrap();
    assert_eq!(pixels(&picture_of(Kind::Tiff, rgba.get_ref()).bytes).2, [[100, 50, 25, 128]]);
    // A 16-bit grey comes as its high bytes.
    let mut gray = std::io::Cursor::new(Vec::new());
    TiffEncoder::new(&mut gray).unwrap().write_image::<colortype::Gray16>(1, 1, &[0xABCD]).unwrap();
    assert_eq!(pixels(&picture_of(Kind::Tiff, gray.get_ref()).bytes).2, [[0xAB, 0xAB, 0xAB, 255]]);
    let lying = tiff_header(100_000, 100_000);
    let why = refused(Kind::Tiff, &lying);
    assert!(why.contains("100000 by 100000"), "{why}");
    // One the decoder cannot read stays as it is (a placeholder), as an inserted TIFF does.
    let strange = tiff_header(4, 4);
    assert_eq!(picture_of(Kind::Tiff, &strange).bytes.as_ref(), strange.as_slice());
}

/// A TIFF of a directory with a width and a height and nothing else.
fn tiff_header(width: u32, height: u32) -> Vec<u8> {
    let mut out = vec![0x49, 0x49, 0x2A, 0x00, 8, 0, 0, 0, 2, 0];
    for (tag, value) in [(256u16, width), (257, height)] {
        out.extend(tag.to_le_bytes());
        out.extend(4u16.to_le_bytes());
        out.extend(1u32.to_le_bytes());
        out.extend(value.to_le_bytes());
    }
    out.extend([0; 4]);
    out
}

/// A JPEG's start, its first frame header and its end.
pub(crate) fn jpeg_header(width: u16, height: u16) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 8];
    out.extend(height.to_be_bytes());
    out.extend(width.to_be_bytes());
    out.extend([1, 1, 0x11, 0, 0xFF, 0xD9]);
    out
}

/// An EMF of its header record (108 bytes) and the end record.
fn emf() -> Vec<u8> {
    let mut f = Vec::new();
    for v in [0i32, 0, 79, 39, 0, 0, 2000, 1000] {
        f.extend(v.to_le_bytes());
    }
    for v in [0x464D_4520u32, 0x10000, 128, 2] {
        f.extend(v.to_le_bytes());
    }
    f.extend([4, 0, 0, 0]);
    for v in [0u32, 0, 0, 320, 160, 80, 40, 0, 0, 0, 80_000, 40_000] {
        f.extend(v.to_le_bytes());
    }
    let mut out = Vec::new();
    out.extend(1u32.to_le_bytes());
    out.extend(108u32.to_le_bytes());
    out.extend(f);
    for v in [14u32, 20, 0, 16, 20] {
        out.extend(v.to_le_bytes());
    }
    out
}

#[test]
fn pictures_are_kept_as_they_are_judged_by_their_bytes_and_their_headers() {
    let jpeg = jpeg_header(192, 96);
    let picture = picture_of(Kind::Jpeg, &jpeg);
    assert_eq!((picture.bytes.as_ref(), picture.info.width, picture.info.height), (jpeg.as_slice(), 2.0, 1.0));
    assert_eq!(picture_of(Kind::Png, &png_bytes(96, 96)).info.width, 1.0);
    let emf = emf();
    let picture = picture_of(Kind::Emf, &emf);
    assert_eq!(picture.bytes.as_ref(), emf.as_slice());
    assert!((picture.info.width - 2000.0 / 2540.0).abs() < 1e-12, "the frame is the size");
    let wmf = diacraft_testkit_wmf();
    assert_eq!(picture_of(Kind::Wmf, &wmf).bytes.as_ref(), wmf.as_slice());
    let why = refused(Kind::Jpeg, &jpeg_header(65_000, 65_000));
    assert!(why.contains("65000 by 65000 pixels") && why.contains("megapixels"), "{why}");
    assert!(refused(Kind::Png, b"\x89PNG and nothing").contains("PNG"));
    assert!(refused(Kind::Png, b"not a picture").contains("not a picture"));
    assert!(refused(Kind::Emf, &emf[..100]).contains("EMF"));
    let mut zero = emf.clone();
    zero[4..8].copy_from_slice(&9u32.to_le_bytes());
    assert!(refused(Kind::Emf, &zero).contains("broken"), "a header record of the wrong size");
}

/// A placeable WMF of 1440 by 720 twips at 1440 to the inch, holding the end record alone.
fn diacraft_testkit_wmf() -> Vec<u8> {
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0, 0, 0, 0, 0];
    for v in [1440i16, 720] {
        out.extend(v.to_le_bytes());
    }
    out.extend(1440u16.to_le_bytes());
    out.extend([0; 4]);
    let checksum = out.as_chunks::<2>().0.iter().fold(0u16, |sum, w| sum ^ u16::from_le_bytes(*w));
    out.extend(checksum.to_le_bytes());
    for v in [1u16, 9, 0x0300, 12, 0, 0, 3, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    for v in [3u16, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    out
}

#[test]
fn a_list_of_files_reads_the_local_pictures_and_names_the_drawings() {
    let scratch = Scratch::new("paste-files");
    let dir = scratch.0.clone();
    let picture = dir.join("a picture é.png");
    std::fs::write(&picture, png_bytes(96, 48)).unwrap();
    std::fs::write(dir.join("notes.txt"), "words").unwrap();
    // A file URI: `file:///C:/...` on Windows and `file:///tmp/...` on Unix, with a space and a non-ASCII byte encoded.
    let uri = |p: &std::path::Path| {
        let text = p.to_string_lossy().replace('\\', "/");
        let tail = if text.starts_with('/') { text } else { format!("/{text}") };
        let mut out = String::from("file://");
        for b in tail.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'/' | b':' | b'-' | b'_' | b'.' | b'~') {
                out.push(char::from(b));
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    };
    let picture_uri = uri(&picture);
    let list = format!(
        "copy\n# a comment\n{}\r\n{}\nfile://localhost{}\nfile://server/share/x.png\nhttp://example.invalid/x.png\n{}\n",
        picture_uri,
        uri(&dir.join("notes.txt")),
        &picture_uri["file://".len()..],
        uri(&dir.join("Plan.vsdx")),
    );
    let Ok(Read::Content(external)) = external::read(Kind::UriList, list.as_bytes()) else { panic!("{list}") };
    let Content::Files(files) = &external.content else { panic!() };
    assert_eq!(files.pictures.len(), 2);
    assert_eq!(files.pictures[0].name, "a picture é.png");
    assert_eq!(files.drawings, [dir.join("Plan.vsdx")], "a drawing is named, not opened, whether or not it is there");
    let notes = external.notes.join(" ");
    assert!(notes.contains("1 file is not a picture") && notes.contains("2 not on this computer"), "{notes}");
    // Windows' DROPFILES: a header of 20 bytes, UTF-16 names, a double NUL.
    let drop = |names: &[&str], wide: bool| {
        let mut out = 20u32.to_le_bytes().to_vec();
        out.extend([0; 12]);
        out.extend(u32::from(wide).to_le_bytes());
        for name in names {
            if wide {
                out.extend(name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
            } else {
                out.extend(name.bytes().chain([0]));
            }
        }
        out.extend(if wide { vec![0, 0] } else { vec![0] });
        out
    };
    let path = picture.to_str().unwrap();
    for wide in [true, false] {
        let names = if wide { vec![path, r"\\server\share\a.png", r"\\?\UNC\server\a.png", "relative.png"] } else { vec!["/nonexistent.png"] };
        match external::read(Kind::DropFiles, &drop(&names, wide)) {
            Ok(Read::Content(external)) if wide => {
                let Content::Files(files) = &external.content else { panic!() };
                assert_eq!(files.pictures.len(), 1);
                assert!(external.notes.join(" ").contains("3 not on this computer"), "{:?}", external.notes);
            }
            Ok(Read::Nothing(Some(why))) if !wide => assert!(why.contains("1 file is not a picture"), "{why}"),
            other => panic!("{wide}: {other:?}"),
        }
    }
    let why = nothing(Kind::UriList, b"file://server/share/a.png\nsmb://host/x").unwrap();
    assert!(why.contains("not on this computer"), "{why}");
    assert_eq!(nothing(Kind::UriList, b"# nothing\n"), None);
    let many: String = (0..=external::MAX_FILES).map(|n| format!("file:///tmp/{n}.png\n")).collect();
    assert!(refused(Kind::UriList, many.as_bytes()).contains("more than 64 files"));
    for broken in [&b"short"[..], &drop(&["x"], true)[..22], &[0xFF; 40]] {
        assert!(refused(Kind::DropFiles, broken).contains("list of files"), "{broken:?}");
    }
}

#[test]
fn what_is_read_twice_is_the_same_and_an_empty_format_is_nothing() {
    for kind in
        [Kind::Text, Kind::Html, Kind::Rtf, Kind::Png, Kind::Dib, Kind::Tiff, Kind::Gif, Kind::UriList, Kind::DropFiles, Kind::CfHtml, Kind::Svg]
    {
        assert_eq!(external::read(kind, b""), Ok(Read::Nothing(None)), "{kind:?}");
    }
    let a = External { content: Content::Text(Arc::from("a")), notes: Vec::new() };
    assert_eq!(external::read(Kind::Text, b"a"), Ok(Read::Content(Box::new(a))));
}

#[test]
fn an_svg_comes_as_shapes_and_what_cannot_be_is_refused_or_passed_over() {
    let drawing = format!("<svg xmlns='{NS}' width='96' height='48'><rect width='96' height='48'/><script>alert(1)</script></svg>");
    let Ok(Read::Content(read)) = external::read(Kind::Svg, drawing.as_bytes()) else { panic!() };
    assert!(matches!(&read.content, Content::Shapes(fragment) if !fragment.is_empty()), "{:?}", read.content);
    assert_eq!(read.notes, ["scripts are not run"]);
    assert_eq!(external::read(Kind::Svg, drawing.as_bytes()), external::read(Kind::Svg, drawing.as_bytes()), "the same drawing twice");
    // Not an SVG, or one that draws nothing: the next format is tried.
    for other in ["hello".to_owned(), "<html/>".to_owned(), format!("<svg xmlns='{NS}' width='9' height='9'/>")] {
        assert_eq!(nothing(Kind::Svg, other.as_bytes()), None, "{other}");
    }
    // What has no editable form passes the SVG over, with the reader's words, so that the next format is tried; inside HTML too.
    for (unsupported, word) in [
        (format!("<svg xmlns='{NS}' width='9' height='9'><image href='x.png' width='5' height='5'/></svg>"), "pictures"),
        (format!("<svg xmlns='{NS}' width='9' height='9'><use href='http://example.invalid/a.svg#b'/></svg>"), "outside"),
    ] {
        let why = skipped(Kind::Svg, unsupported.as_bytes());
        assert!(why.contains("SVG") && why.contains(word), "{unsupported}: {why}");
        use base64::Engine as _;
        let inside = base64::engine::general_purpose::STANDARD.encode(&unsupported);
        let html = format!("<img src='data:image/svg+xml;base64,{inside}'><p>beside it</p>");
        assert_eq!(skipped(Kind::Html, html.as_bytes()), why, "the HTML is passed over as the SVG is");
    }
    // What the reader refuses as broken or too large ends the paste, with its words.
    for (bad, word) in [
        (format!("<svg xmlns='{NS}' width='9' height='9'><rect width='5' height='5'"), "XML"),
        (format!("<!DOCTYPE svg [<!ENTITY a 'b'>]><svg xmlns='{NS}'><rect width='5' height='5'/></svg>"), "XML"),
        (format!("<svg xmlns='{NS}' width='9' height='9'><rect width='5' height='five'/></svg>"), "rect"),
    ] {
        let why = refused(Kind::Svg, bad.as_bytes());
        assert!(why.contains("SVG") && why.contains(word), "{bad}: {why}");
    }
    assert!(refused(Kind::Svg, &vec![b' '; external::MAX_SVG_BYTES + 1]).contains("larger"));
    // An SVG inside HTML is pasted as shapes too.
    use base64::Engine as _;
    let inside = base64::engine::general_purpose::STANDARD.encode(&drawing);
    let html = format!("<img src='data:image/svg+xml;base64,{inside}'><p>beside it</p>");
    assert!(matches!(content(Kind::Html, html.as_bytes()), Content::Shapes(_)));
}

/// A pasted GIF is kept as it came, as Insert, Pictures keeps one, and the paste says that it shows as a placeholder.
#[test]
fn a_gif_is_kept_as_it_came_and_said_to_show_as_a_placeholder() {
    let Ok(Read::Content(external)) = external::read(Kind::Gif, GIF) else { panic!("a GIF is read") };
    let Content::Picture(picture) = &external.content else { panic!("{:?}", external.content) };
    assert_eq!(picture.bytes.as_ref(), GIF);
    assert_eq!((picture.info.format.word(), picture.info.width, picture.info.height), ("gif", 2.0 / 96.0, 1.0 / 96.0));
    assert_eq!(external.notes.len(), 1, "{:?}", external.notes);
    assert!(external.notes[0].contains("a GIF") && external.notes[0].contains("placeholder"), "{}", external.notes[0]);
    let why = refused(Kind::Gif, b"GIF89a\x02");
    assert!(why.contains("GIF picture"), "{why}");
}

/// A GIF file in a pasted list says the same.
#[test]
fn a_gif_file_of_a_list_says_it_shows_as_a_placeholder() {
    let scratch = Scratch::new("gif-list");
    let file = scratch.0.join("a.gif");
    std::fs::write(&file, GIF).unwrap();
    let list = format!("file://{}\r\n", file.display());
    let Ok(Read::Content(external)) = external::read(Kind::UriList, list.as_bytes()) else { panic!("{list}") };
    assert!(external.notes.iter().any(|note| note.starts_with("a.gif: a GIF") && note.contains("placeholder")), "{:?}", external.notes);
}

/// Every type of drawing File, Open takes is named by a pasted list, and no paste opens it.
#[test]
fn every_type_of_drawing_of_file_open_is_named_by_a_pasted_list() {
    let types = [
        "diacraft",
        "diacraft-stencil",
        "diacraft-template",
        "vsdx",
        "vsdm",
        "vssx",
        "vssm",
        "vstx",
        "vstm",
        "odg",
        "otg",
        "fodg",
        "drawio",
        "dio",
        "vsd",
        "vss",
        "vst",
        "vdx",
        "vsx",
        "vtx",
        "excalidraw",
        "graphml",
        "dot",
        "gv",
        "bpmn",
        "mmd",
        "mermaid",
    ];
    for extension in types {
        let list = format!("file:///nowhere/plan.{}\r\n", extension.to_uppercase());
        let Ok(Read::Content(external)) = external::read(Kind::UriList, list.as_bytes()) else { panic!("{extension}") };
        let Content::Files(files) = &external.content else { panic!("{extension}: {:?}", external.content) };
        assert_eq!(files.drawings.len(), 1, "{extension}");
        assert!(external.notes.iter().any(|note| note.contains("a paste opens no drawing")), "{extension}: {:?}", external.notes);
    }
}

/// A pasted list with a Mermaid file and an old binary stencil gives both as drawings to open.
#[test]
fn a_list_with_mermaid_and_old_binary_stencil_files_gives_drawings_to_open() {
    let list = "file:///nowhere/a.mmd\r\nfile:///nowhere/b.vss\r\n";
    let external = match external::read(Kind::UriList, list.as_bytes()) {
        Ok(Read::Content(external)) => external,
        other => panic!("a list of drawings is read with the words of a drawing to open: {other:?}"),
    };
    let Content::Files(files) = &external.content else { panic!("a list of files: {:?}", external.content) };
    assert_eq!(files.drawings, [std::path::PathBuf::from("/nowhere/a.mmd"), std::path::PathBuf::from("/nowhere/b.vss")], "{:?}", files.drawings);
    assert!(external.notes.iter().any(|note| note == "a.mmd and 1 more: a paste opens no drawing, open it with File, Open"), "{:?}", external.notes);
}
