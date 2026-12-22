//! The input and the properties of the fuzz target `mxfile_embed`: bytes become an image that may hold a diagram, and the unwrapping is held to its contract.
//! It is part of the library, so that the reader's own tests include it and hold seeds and random inputs to the same law.
//!
//! **The input.** The first byte picks what the rest is: 0, a file as it is; 1, an SVG whose `content` is the rest, escaped as an attribute value; 2, an SVG whose `content` is
//! the rest as it is written, references and all; 3, an SVG whose `content` is the Base64 of the rest; 4, a PNG with a `tEXt` chunk `mxfile` of the rest; 5, a PNG with a
//! `zTXt` chunk `mxGraphModel` whose stream is the rest as it is; 6, the same with the rest deflated (raw, or as zlib by its first byte); 7, a PNG whose chunks the bytes
//! lay out, each a type, a length that may lie, and bytes; 8, an SVG whose prolog is the rest.
//!
//! **The properties.** The reader never panics and never hangs; the work it counts never passes its budget, whether it reads or refuses; an image with no drawing is
//! `drawio_not_a_drawing` and nothing else is `NotMine`; a drawing out of an image says the image's form; what it gives is the same the second time.

use diacraft_mxfile::{ErrorKind, Form, Limits, ReadWork, read_counted};

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

fn chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
    let mut out = u32::try_from(data.len()).unwrap_or(u32::MAX).to_be_bytes().to_vec();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&[0; 4]);
    out
}

/// A PNG of `IHDR`, `chunks` and `IDAT`.
fn png(chunks: &[u8]) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    out.extend(chunk(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]));
    out.extend_from_slice(chunks);
    out.extend(chunk(b"IDAT", &[]));
    out
}

fn text_chunk(keyword: &[u8], text: &[u8]) -> Vec<u8> {
    let mut data = keyword.to_vec();
    data.push(0);
    data.extend_from_slice(text);
    data
}

fn escaped(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for &b in bytes {
        match b {
            b'&' => out.extend_from_slice(b"&amp;"),
            b'<' => out.extend_from_slice(b"&lt;"),
            b'"' => out.extend_from_slice(b"&quot;"),
            b => out.push(b),
        }
    }
    out
}

fn svg(content: &[u8]) -> Vec<u8> {
    let mut out = b"<svg xmlns=\"http://www.w3.org/2000/svg\" content=\"".to_vec();
    out.extend_from_slice(content);
    out.extend_from_slice(b"\"><g/></svg>");
    out
}

/// The image the input stands for.
fn image(mode: u8, rest: &[u8]) -> Vec<u8> {
    match mode % 9 {
        0 => rest.to_vec(),
        1 => svg(&escaped(rest)),
        2 => svg(rest),
        3 => svg(super::base64(rest).as_bytes()),
        4 => png(&chunk(b"tEXt", &text_chunk(b"mxfile", rest))),
        5 => {
            let mut data = text_chunk(b"mxGraphModel", &[0]);
            data.extend_from_slice(rest);
            png(&chunk(b"zTXt", &data))
        }
        6 => {
            use std::io::Write;
            let (first, text) = rest.split_first().map_or((0, rest), |(f, t)| (*f, t));
            let mut data = text_chunk(b"mxfile", &[0]);
            let stream = if first & 1 == 0 {
                let mut enc = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(6));
                let _ = enc.write_all(text); // a write into a Vec does not fail
                enc.finish().unwrap_or_default()
            } else {
                let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(6));
                let _ = enc.write_all(text);
                enc.finish().unwrap_or_default()
            };
            data.extend(stream);
            png(&chunk(b"zTXt", &data))
        }
        7 => {
            const KINDS: [&[u8]; 6] = [b"tEXt", b"zTXt", b"iTXt", b"IHDR", b"IDAT", b"IEND"];
            let mut out = SIGNATURE.to_vec();
            let mut rest = rest;
            while let [kind, length, tail @ ..] = rest {
                let take = usize::from(*length).min(tail.len());
                let (data, after) = tail.split_at(take);
                // A length of 255 lies: it names far more than there is.
                let said = if *length == 255 { u32::MAX - 15 } else { u32::try_from(take).unwrap_or(0) };
                out.extend(said.to_be_bytes());
                out.extend_from_slice(KINDS.get(usize::from(*kind) % KINDS.len()).copied().unwrap_or(b"tEXt"));
                out.extend_from_slice(data);
                out.extend_from_slice(&[0; 4]);
                rest = after;
            }
            out
        }
        _ => {
            let mut out = rest.to_vec();
            out.extend(svg(&escaped(b"<mxfile/>")));
            out
        }
    }
}

/// One read of `bytes`, held to its work, as a line that says what it gave.
fn line(bytes: &[u8], limits: &Limits) -> String {
    let mut work = ReadWork::default();
    let result = read_counted(bytes, limits, &mut work);
    assert!(work.total() <= limits.max_read_work, "the work {} is past the budget", work.total());
    match result {
        Ok(read) => {
            if bytes.starts_with(&SIGNATURE) {
                assert_eq!(read.report.form, Form::Png, "a drawing out of a PNG");
            }
            format!("read {} {:?}", read.doc.pages.len(), read.report.form)
        }
        Err(e) => {
            assert_eq!(e.kind == ErrorKind::NotMine, e.class == "drawio_not_a_drawing", "{}: {}", e.class, e.words);
            format!("refused {} {}", e.class, e.words)
        }
    }
}

/// The law of the target on `data`.
pub fn check(data: &[u8]) {
    let Some((mode, rest)) = data.split_first() else { return };
    let bytes = image(*mode, rest);
    let small = Limits {
        max_file_bytes: 1 << 16,
        max_page_text: 1 << 12,
        max_svg_content: 1 << 10,
        max_png_chunks: 8,
        max_read_work: 100_000,
        ..Limits::default()
    };
    for limits in [Limits::default(), small] {
        assert_eq!(line(&bytes, &limits), line(&bytes, &limits), "the same answer twice");
    }
}
