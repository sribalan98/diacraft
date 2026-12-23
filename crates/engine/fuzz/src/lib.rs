//! The laws of the `paste_data` and `paste_diagram` targets, which the engine's tests include: another program's clipboard data read as a paste reads it. For
//! `paste_data` the first byte chooses the kind; the rest is its data. A list of files is parsed and no file is read. For `paste_diagram` the first
//! byte chooses the form a diagram's XML or a scene's JSON comes in and the rest follows the root, so that the reader of each is reached on every input.

pub mod convert;
pub mod graph;
pub mod scene;

use diacraft_engine::draw::MAX_TEXT_CHARS;
use diacraft_engine::draw::pictures::{MAX_PICTURE_BYTES, MAX_PICTURE_PIXELS};
use diacraft_engine::external::{self, Content, Kind, MAX_FILES, Read};

/// The kinds the first byte chooses among: every one that reads bytes alone.
pub const KINDS: [Kind; 13] = [
    Kind::Svg,
    Kind::Emf,
    Kind::Wmf,
    Kind::Png,
    Kind::Dib,
    Kind::Bmp,
    Kind::Tiff,
    Kind::Jpeg,
    Kind::Gif,
    Kind::CfHtml,
    Kind::Html,
    Kind::Rtf,
    Kind::Text,
];

/// The law over `input`.
pub fn paste_data(input: &[u8]) {
    let Some((first, data)) = input.split_first() else { return };
    let pick = usize::from(*first) % (KINDS.len() + 2);
    if let Some(kind) = KINDS.get(pick) {
        check(external::read(*kind, data));
        return;
    }
    let kind = if pick == KINDS.len() { Kind::DropFiles } else { Kind::UriList };
    if let Ok((paths, _)) = external::list_paths(kind, data) {
        assert!(paths.len() <= MAX_FILES);
        for path in paths {
            let words = path.to_string_lossy();
            assert!(!words.starts_with("//") && !words.starts_with("\\\\") && !words.contains('\0'), "{words}");
        }
    }
}

/// The heads `paste_diagram` puts before the fuzzer's bytes, and the kind each is read as: the model bare, after its first two cells, percent-encoded, as the text
/// of HTML, as Windows' HTML, a file of pages, a scene's envelope as text and as the text of HTML, and the bytes alone.
pub const DIAGRAM_HEADS: [(Kind, &str); 9] = [
    (Kind::Text, "<mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>"),
    (Kind::Text, "<mxGraphModel>"),
    (Kind::Text, "%3CmxGraphModel%3E%3Croot%3E"),
    (Kind::Html, "<div>&lt;mxGraphModel&gt;&lt;root&gt;"),
    (Kind::Html, "<pre>%3CmxGraphModel%3E"),
    (Kind::Text, "<mxfile><diagram name=\"a\">"),
    (Kind::Text, "{\"type\":\"excalidraw/clipboard\",\"elements\":["),
    (Kind::Html, "<div>{&quot;type&quot;:&quot;excalidraw/clipboard&quot;,&quot;elements&quot;:["),
    (Kind::Text, ""),
];

/// The law of `paste_diagram` over `input`: what a paste reads of a diagram's XML or a scene's JSON is shapes the clipboard's format holds within a copy's caps, text, nothing or a
/// refusal, and never a panic.
pub fn paste_diagram(input: &[u8]) {
    let Some((first, data)) = input.split_first() else { return };
    let Some((kind, head)) = DIAGRAM_HEADS.get(usize::from(*first) % DIAGRAM_HEADS.len()) else { return };
    let mut bytes = head.as_bytes().to_vec();
    bytes.extend_from_slice(data);
    let read = external::read(*kind, &bytes);
    if let Ok(Read::Content(external)) = &read
        && let Content::Shapes(fragment) = &external.content
    {
        let limits = diacraft_engine::native_fragment::limits();
        let clipboard = diacraft_engine::draw::Clipboard::from_fragment(fragment, &limits).expect("the shapes of a paste read back");
        assert!(clipboard.shape_count() <= diacraft_engine::draw::MAX_COPY_SHAPES && !clipboard.is_empty());
        assert!(external.notes.iter().all(|note| !note.is_empty()));
    }
    check(read);
}

#[expect(clippy::cast_precision_loss, reason = "MAX_PICTURE_PIXELS is 64 MiB (2^26), exact in f64")]
fn check(read: Result<Read, String>) {
    let Ok(Read::Content(external)) = read else { return };
    match external.content {
        Content::Text(text) => {
            assert!(text.chars().count() <= MAX_TEXT_CHARS && !text.trim().is_empty());
            assert!(!text.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\t')), "{text:?}");
        }
        Content::Picture(picture) => {
            assert!(picture.bytes.len() as u64 <= MAX_PICTURE_BYTES);
            let pixels = picture.info.width * 96.0 * (picture.info.height * 96.0);
            let raster = !matches!(picture.info.format.word(), "emf" | "wmf");
            assert!(picture.info.width > 0.0 && picture.info.height > 0.0 && (!raster || pixels <= MAX_PICTURE_PIXELS as f64 + 1.0));
        }
        Content::Files(files) => assert!(files.pictures.is_empty() && files.drawings.is_empty(), "no kind here reads files"),
        Content::Shapes(fragment) => assert!(!fragment.is_empty() && fragment.len() <= diacraft_engine::native_fragment::MAX_BYTES),
    }
}
