//! Which of another program's formats a paste reads, by each system's names, against a clipboard of the tests' own. No test
//! reaches a real clipboard; the names and bytes of another system's are composed here.

use std::time::{Duration, Instant};

use diacraft_clipboard::{Backend, Capabilities, ClipboardError, Format, Item, Persistence, Written};
use diacraft_engine::external::{Content, External};
use diacraft_ui_egui::system_clipboard::{Platform, ShapesOffer, copy_item, read_offer_on};

use crate::host::clipboard_external::png;

const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// A clipboard of one system: what it lists, in order, each with its bytes, and a change counter where the system keeps one.
pub(crate) struct Clip {
    pub platform: Platform,
    pub held: Vec<(String, Vec<u8>)>,
    pub counter: Option<u64>,
    /// What takes the clipboard's place while the next format is read.
    pub replaced_by: Option<Vec<(String, Vec<u8>)>>,
    /// Names it lists and holds nothing for.
    pub listed_only: Vec<String>,
    /// What takes the clipboard's place just after its formats are listed, before anything else is asked.
    pub changed_at_listing: Option<Vec<(String, Vec<u8>)>>,
    pub asked: Vec<Format>,
    pub refuse_reads: Option<ClipboardError>,
    /// A format whose read the clipboard refuses, and why, while the others are read.
    pub refuse_format: Option<(Format, ClipboardError)>,
    /// How long each read takes before it answers.
    pub delay_reads: Option<Duration>,
    /// How many listings of the formats succeed before one fails, as a clipboard that stopped answering.
    pub formats_fail_after: Option<usize>,
    formats_calls: usize,
}

impl Clip {
    pub(crate) fn new(platform: Platform, held: &[(&str, &[u8])]) -> Clip {
        let held = held.iter().map(|(n, b)| ((*n).to_owned(), b.to_vec())).collect();
        Clip {
            platform,
            held,
            counter: None,
            replaced_by: None,
            listed_only: Vec::new(),
            changed_at_listing: None,
            asked: Vec::new(),
            refuse_reads: None,
            refuse_format: None,
            delay_reads: None,
            formats_fail_after: None,
            formats_calls: 0,
        }
    }

    /// The names a format goes under on this system, as it lists them.
    fn names(&self, format: &Format) -> Vec<String> {
        let own = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        match (self.platform, format) {
            (Platform::Windows, Format::Text) => own(&["CF_UNICODETEXT", "CF_TEXT"]),
            (Platform::Windows, Format::Dib) => own(&["CF_DIB"]),
            (Platform::Windows, Format::DibV5) => own(&["CF_DIBV5"]),
            (Platform::Windows, Format::FileList) => own(&["CF_HDROP"]),
            (Platform::Windows, Format::Emf) => own(&["CF_ENHMETAFILE"]),
            (Platform::Windows, other) => other.windows_name().into_iter().map(str::to_owned).collect(),
            (Platform::Mac, other) => vec![other.mac_name().to_owned()],
            (Platform::Unix, other) => other.mime_names().into_iter().map(str::to_owned).collect(),
        }
    }
}

impl Backend for Clip {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "clip", late_render: false, persistence: Persistence::AfterExit }
    }

    fn write(&mut self, _item: Item, _deadline: Instant) -> Result<Written, ClipboardError> {
        Err(ClipboardError::Closed)
    }

    fn formats(&mut self, _deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        self.formats_calls += 1;
        if self.formats_fail_after.is_some_and(|n| self.formats_calls > n) {
            return Err(ClipboardError::Timeout);
        }
        let names = self.held.iter().map(|(name, _)| name.clone()).chain(self.listed_only.iter().cloned()).collect();
        if let Some(held) = self.changed_at_listing.take() {
            self.held = held;
            self.counter = self.counter.map(|c| c + 1);
        }
        Ok(names)
    }

    fn read(&mut self, format: &Format, cap: usize, _deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        self.asked.push(format.clone());
        if let Some(delay) = self.delay_reads {
            std::thread::sleep(delay);
        }
        if let Some(why) = &self.refuse_reads {
            return Err(why.clone());
        }
        if let Some((refused, why)) = &self.refuse_format
            && refused == format
        {
            return Err(why.clone());
        }
        if let Some(held) = self.replaced_by.take() {
            self.held = held;
            self.counter = self.counter.map(|c| c + 1);
        }
        let names = self.names(format);
        let found = self
            .held
            .iter()
            .find(|(held, _)| names.iter().any(|n| if self.platform == Platform::Windows { n.eq_ignore_ascii_case(held) } else { n == held }));
        match found {
            Some((_, bytes)) if bytes.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            found => Ok(found.map(|(_, bytes)| bytes.clone())),
        }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        Ok(false)
    }

    fn change_count(&mut self) -> Option<u64> {
        self.counter
    }
}

pub(crate) fn read(clip: &mut Clip) -> ShapesOffer {
    let platform = clip.platform;
    read_offer_on(clip, platform, false, Instant::now() + Duration::from_secs(5))
}

fn external(clip: &mut Clip) -> External {
    match read(clip) {
        ShapesOffer::External(content) => (*content).clone(),
        other => panic!("{other:?}: {:?}", clip.asked),
    }
}

fn words(clip: &mut Clip) -> String {
    match external(clip).content {
        Content::Text(text) => text.to_string(),
        other => panic!("{other:?}"),
    }
}

fn picture(clip: &mut Clip) -> Vec<u8> {
    match external(clip).content {
        Content::Picture(picture) => picture.bytes.to_vec(),
        other => panic!("{other:?}"),
    }
}

/// A packed bitmap of one 24-bit pixel.
fn dib() -> Vec<u8> {
    let mut out = 40u32.to_le_bytes().to_vec();
    for v in [1i32, 1] {
        out.extend(v.to_le_bytes());
    }
    out.extend([1, 0, 24, 0]);
    out.extend([0; 24]);
    out.extend([3, 2, 1, 0]);
    out
}

fn bmp() -> Vec<u8> {
    let body = dib();
    let mut out = b"BM".to_vec();
    out.extend((14 + body.len() as u32).to_le_bytes());
    out.extend([0; 4]);
    out.extend(54u32.to_le_bytes());
    out.extend(body);
    out
}

fn html(words: &str) -> Vec<u8> {
    format!("<p>{words}</p>").into_bytes()
}

/// A `DROPFILES` block naming one path.
fn drop_files(path: &str) -> Vec<u8> {
    let mut out = 20u32.to_le_bytes().to_vec();
    out.extend([0; 12]);
    out.extend(1u32.to_le_bytes());
    out.extend(path.encode_utf16().chain([0, 0]).flat_map(u16::to_le_bytes));
    out
}

#[test]
fn each_system_is_asked_for_the_most_useful_format_it_offers_and_for_that_alone() {
    let p = png(2, 2);
    let rtf = br"{\rtf1 rich}".to_vec();
    let h = html("marked");
    let t = b"plain".to_vec();
    let mut clip = Clip::new(Platform::Unix, &[("text/plain;charset=utf-8", &t), ("text/html", &h), ("image/png", &p)]);
    assert_eq!(picture(&mut clip), p);
    assert_eq!(clip.asked, [Format::Png]);
    let mut clip = Clip::new(Platform::Unix, &[("image/jpeg", b"x"), ("image/tiff", b"y"), ("image/bmp", &bmp())]);
    assert_eq!(picture(&mut clip), bmp());
    assert_eq!(clip.asked.len(), 1);
    let mut clip = Clip::new(Platform::Unix, &[("UTF8_STRING", &t), ("text/rtf", &rtf), ("text/html;charset=utf-8", &h)]);
    assert_eq!(words(&mut clip), "marked");
    let mut clip = Clip::new(Platform::Unix, &[("UTF8_STRING", &t), ("application/rtf", &rtf)]);
    assert_eq!(words(&mut clip), "rich");
    let mut clip = Clip::new(Platform::Unix, &[("STRING", &t), ("text/x-moz-url", b"u")]);
    assert_eq!((words(&mut clip).as_str(), clip.asked.clone()), ("plain", vec![Format::Text]));

    let mut clip = Clip::new(Platform::Mac, &[("public.utf8-plain-text", &t), ("public.html", &h), ("public.png", &p)]);
    assert_eq!(picture(&mut clip), p);
    let mut clip = Clip::new(Platform::Mac, &[("public.utf8-plain-text", &t), ("public.rtf", &rtf)]);
    assert_eq!(words(&mut clip), "rich");

    let cf = diacraft_ui_egui::system_clipboard::cf_html("<b>framed</b>");
    let mut clip = Clip::new(Platform::Windows, &[("CF_UNICODETEXT", &t), ("HTML Format", &cf), ("Rich Text Format", &rtf)]);
    assert_eq!(words(&mut clip), "framed");
    let mut clip = Clip::new(Platform::Windows, &[("CF_UNICODETEXT", &t), ("rich text format", &rtf)]);
    assert_eq!(words(&mut clip), "rich", "Windows registers names without regard to case");
    let mut clip = Clip::new(Platform::Windows, &[("png", &p), ("CF_DIB", &dib())]);
    assert_eq!(picture(&mut clip), p);
}

/// CF_DIB (8) and CF_DIBV5 (17) are each read as the program put it: the one listed first, the system's own of the other listed after.
#[test]
fn the_windows_bitmap_is_read_as_the_program_put_it() {
    let bits = dib();
    for (held, want) in [
        (vec!["CF_DIB", "CF_UNICODETEXT", "CF_DIBV5"], Format::Dib),
        (vec!["CF_DIBV5", "CF_DIB", "CF_BITMAP"], Format::DibV5),
        (vec!["CF_DIB"], Format::Dib),
    ] {
        let held: Vec<(&str, &[u8])> = held.iter().map(|n| (*n, bits.as_slice())).collect();
        let mut clip = Clip::new(Platform::Windows, &held);
        let out = picture(&mut clip);
        assert!(out.starts_with(b"\x89PNG"), "decoded and kept as a PNG");
        assert_eq!(clip.asked, [want]);
    }
}

/// A list of files with no picture comes last, after the text a program puts beside it.
#[test]
fn a_list_of_files_with_no_picture_is_read_only_when_nothing_better_is_there() {
    let text = std::env::temp_dir().join(format!("diacraft-ui-paste-{}.txt", std::process::id()));
    std::fs::write(&text, b"in the file").unwrap();
    let text_uri = format!("file://{}\n", text.display()).into_bytes();
    let mut clip = Clip::new(Platform::Unix, &[("text/uri-list", &text_uri), ("text/plain;charset=utf-8", b"/path/words")]);
    assert_eq!(words(&mut clip), "/path/words");
    std::fs::remove_file(&text).unwrap();

    let file = std::env::temp_dir().join(format!("diacraft-ui-paste-{}.png", std::process::id()));
    std::fs::write(&file, png(1, 1)).unwrap();
    let uri = format!("file://{}\n", file.display()).into_bytes();
    for (platform, name, bytes) in [
        (Platform::Unix, "text/uri-list", uri.clone()),
        (Platform::Unix, "x-special/gnome-copied-files", [b"copy\n".as_slice(), &uri].concat()),
        (Platform::Mac, "public.file-url", uri.clone()),
        (Platform::Windows, "CF_HDROP", drop_files(file.to_str().unwrap())),
    ] {
        let mut clip = Clip::new(platform, &[(name, &bytes)]);
        match external(&mut clip).content {
            Content::Files(files) => assert_eq!(files.pictures.len(), 1, "{name}"),
            other => panic!("{name}: {other:?}"),
        }
    }
    std::fs::remove_file(&file).unwrap();
}

/// A list of files that holds a picture is tried before the plain text and the pictures beside it.
#[test]
fn a_list_of_files_that_holds_a_picture_comes_before_the_text_and_pictures() {
    let file = std::env::temp_dir().join(format!("diacraft-ui-paste-picture-{}.png", std::process::id()));
    let image = png(3, 2);
    std::fs::write(&file, &image).unwrap();
    let uri = format!("file://{}\n", file.display()).into_bytes();
    let name = file.to_string_lossy().into_owned().into_bytes();
    // Beside its name as text...
    let mut clip = Clip::new(Platform::Unix, &[("text/uri-list", &uri), ("text/plain;charset=utf-8", &name)]);
    match external(&mut clip).content {
        Content::Files(files) => {
            assert_eq!(files.pictures.len(), 1);
            assert_eq!(files.pictures[0].picture.bytes.as_ref(), image.as_slice());
        }
        other => panic!("{other:?}"),
    }
    // ...and beside a picture that stood for the file.
    let mut clip = Clip::new(Platform::Unix, &[("text/uri-list", &uri), ("image/png", &png(1, 4))]);
    match external(&mut clip).content {
        Content::Files(files) => assert_eq!(files.pictures[0].picture.bytes.as_ref(), image.as_slice()),
        other => panic!("{other:?}"),
    }
    std::fs::remove_file(&file).unwrap();
}

/// A list of files comes before the text beside it only where it holds a picture: a drawing in the list leaves the text beside it to paste.
#[test]
fn a_list_of_files_with_only_a_drawing_leaves_the_text_beside_it() {
    let drawing = std::env::temp_dir().join(format!("diacraft-ui-paste-{}.diacraft", std::process::id()));
    let uri = format!("file://{}\n", drawing.display()).into_bytes();
    let mut clip = Clip::new(Platform::Unix, &[("text/uri-list", &uri), ("text/plain;charset=utf-8", b"/path/words")]);
    assert_eq!(words(&mut clip), "/path/words");
}

/// DiaCraft's own shapes win over a list of files that holds a picture.
#[test]
fn the_shapes_of_a_diacraft_come_before_a_list_of_files_that_holds_a_picture() {
    let file = std::env::temp_dir().join(format!("diacraft-ui-paste-own-{}.png", std::process::id()));
    std::fs::write(&file, png(1, 1)).unwrap();
    let uri = format!("file://{}\n", file.display()).into_bytes();
    let shapes = b"shapes".to_vec();
    let mut clip = Clip::new(Platform::Unix, &[("text/uri-list", &uri), ("application/x-diacraft-shapes", &shapes)]);
    assert_eq!(read(&mut clip), ShapesOffer::Shapes(shapes));
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn a_broken_or_oversized_higher_format_is_refused_and_nothing_below_is_read() {
    let mut lying = png(1, 1);
    lying[16..24].copy_from_slice(&[0, 1, 0x86, 0xA0, 0, 1, 0x86, 0xA0]);
    let mut clip = Clip::new(Platform::Unix, &[("image/png", &lying), ("text/plain;charset=utf-8", b"words")]);
    let ShapesOffer::Refused(why) = read(&mut clip) else { panic!() };
    assert!(why.contains("100000 by 100000 pixels"), "{why}");
    assert_eq!(clip.asked, [Format::Png]);
    // The clipboard's own bound on a format's bytes.
    let mut clip = Clip::new(Platform::Unix, &[("text/html", &html("x")), ("text/plain", b"words")]);
    clip.refuse_reads = Some(ClipboardError::TooLarge { limit: 7 });
    assert!(matches!(read(&mut clip), ShapesOffer::Unreadable(why) if why.contains("larger than the 7 bytes")));
    assert_eq!(clip.asked.len(), 1);
}

#[test]
fn a_format_that_holds_nothing_lets_the_next_be_taken_and_nothing_at_all_says_why() {
    let mut clip = Clip::new(Platform::Unix, &[("text/html", b"<br>"), ("text/plain", b"words")]);
    assert_eq!(words(&mut clip), "words");
    assert_eq!(clip.asked.len(), 2);
    let mut clip = Clip::new(Platform::Unix, &[("text/plain", b"  ")]);
    assert_eq!(read(&mut clip), ShapesOffer::Other);
    let mut clip = Clip::new(Platform::Unix, &[("application/x-other", b"?")]);
    assert_eq!(read(&mut clip), ShapesOffer::Other);
    assert!(clip.asked.is_empty());
    let mut clip = Clip::new(Platform::Unix, &[]);
    assert_eq!(read(&mut clip), ShapesOffer::Empty);
    let mut clip = Clip::new(Platform::Unix, &[("text/html", b"<img src=http://x/y.png>")]);
    assert!(matches!(read(&mut clip), ShapesOffer::Refused(why) if why.contains("not fetched")));
    // The old Windows metafile (`CF_METAFILEPICT`, listed by its number) is not read: alone, it is named.
    let mut clip = Clip::new(Platform::Windows, &[("format 3", b"?")]);
    assert!(matches!(read(&mut clip), ShapesOffer::Refused(why) if why.contains("metafile")));
    assert!(clip.asked.is_empty(), "no handle is read as bytes");
    // A registered metafile name is read.
    let mut clip = Clip::new(Platform::Windows, &[("CF_ENHMETAFILE", b"?"), ("image/x-emf", b"junk")]);
    assert!(matches!(read(&mut clip), ShapesOffer::Refused(why) if why.contains("picture")));
}

/// An SVG of one element `inside`.
fn svg(inside: &str) -> Vec<u8> {
    format!("<svg xmlns='{SVG_NS}' width='96' height='48'>{inside}</svg>").into_bytes()
}

/// An SVG that holds a picture, as Office offers one beside the metafile and the PNG of a picture it copies (N13).
fn svg_with_picture() -> Vec<u8> {
    svg("<image href='data:image/png;base64,iVBORw0KGgo=' width='96' height='48'/>")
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

/// N13: a picture copied back from Office offers a metafile, an SVG that holds a picture, and a PNG. The SVG cannot become
/// shapes, so the next format is pasted: the EMF, read from the Windows metafile handle or offered as bytes.
#[test]
fn an_svg_that_cannot_become_shapes_gives_way_to_the_picture_beside_it() {
    let p = png(4, 2);
    let office = svg_with_picture();
    let e = emf();
    let mut clip = Clip::new(
        Platform::Windows,
        &[("CF_ENHMETAFILE", &e), ("image/svg+xml", &office), ("PNG", &p), ("CF_DIBV5", &dib()), ("CF_METAFILEPICT", b"?")],
    );
    assert_eq!(picture(&mut clip), e);
    assert_eq!(clip.asked.len(), 2, "the SVG, then the metafile: {:?}", clip.asked);
    assert_eq!(clip.asked.last(), Some(&Format::Emf));
    let mut clip = Clip::new(Platform::Unix, &[("image/svg+xml", &office), ("image/x-emf", &e), ("image/png", &p)]);
    assert_eq!(picture(&mut clip), e, "the EMF comes before the PNG");
    assert_eq!(clip.asked.len(), 2);
    // Each kind of content the reader has no editable form for gives way alike.
    for inside in [
        "<use href='http://example.invalid/a.svg#b'/>",
        "<defs><mask id='m'><rect width='9' height='9' fill='white'/></mask></defs><rect width='9' height='9' mask='url(#m)'/>",
    ] {
        let mut clip = Clip::new(Platform::Mac, &[("public.svg-image", &svg(inside)), ("public.png", &p)]);
        assert_eq!(picture(&mut clip), p, "{inside}");
    }
}

/// An SVG that becomes shapes is still pasted as shapes, and the picture beside it is not read.
#[test]
fn an_svg_that_becomes_shapes_is_still_pasted_as_shapes() {
    let p = png(4, 2);
    let shapes = svg("<rect width='96' height='48' fill='#f80'/>");
    let mut clip = Clip::new(Platform::Windows, &[("CF_ENHMETAFILE", b"?"), ("image/svg+xml", &shapes), ("PNG", &p)]);
    assert!(matches!(external(&mut clip).content, Content::Shapes(_)));
    assert_eq!(clip.asked.len(), 1, "{:?}", clip.asked);
}

/// When every format is passed over, the first one's words are said and nothing is pasted.
#[test]
fn a_clipboard_whose_every_format_is_passed_over_says_the_first_reason() {
    use base64::Engine as _;
    let masked = svg("<defs><mask id='m'><rect width='9' height='9' fill='white'/></mask></defs><rect width='9' height='9' mask='url(#m)'/>");
    let inside = base64::engine::general_purpose::STANDARD.encode(&masked);
    let page = format!("<img src='data:image/svg+xml;base64,{inside}'>").into_bytes();
    let mut clip = Clip::new(Platform::Unix, &[("image/svg+xml", &svg_with_picture()), ("text/html", &page)]);
    let offer = read(&mut clip);
    assert!(matches!(&offer, ShapesOffer::Refused(why) if why.contains("pictures") && !why.contains("masks")), "{offer:?}");
    assert_eq!(clip.asked.len(), 2, "both were tried: {:?}", clip.asked);
    // The reason of the first format passed over comes before the metafile handle's, which gives way too, and before the note of an old metafile not read.
    let mut clip = Clip::new(Platform::Windows, &[("CF_ENHMETAFILE", b"?"), ("image/svg+xml", &svg_with_picture()), ("format 3", b"?")]);
    let offer = read(&mut clip);
    assert!(matches!(&offer, ShapesOffer::Refused(why) if why.contains("pictures")), "{offer:?}");
    assert_eq!(clip.asked.len(), 2, "the SVG, then the metafile: {:?}", clip.asked);
}

/// A broken SVG, one past a budget and one larger than a paste reads still end the paste: the picture beside them is not taken.
#[test]
fn a_broken_or_oversized_svg_still_ends_the_paste() {
    let p = png(4, 2);
    for (bad, word) in [
        (format!("<svg xmlns='{SVG_NS}' width='9' height='9'><rect width='5' height='5'").into_bytes(), "XML"),
        (svg("<rect width='5' height='five'/>"), "rect"),
    ] {
        let mut clip = Clip::new(Platform::Unix, &[("image/svg+xml", &bad), ("image/png", &p)]);
        let offer = read(&mut clip);
        assert!(matches!(&offer, ShapesOffer::Refused(why) if why.contains(word)), "{offer:?}");
        assert_eq!(clip.asked.len(), 1, "{:?}", clip.asked);
    }
    let huge = vec![b' '; diacraft_engine::external::MAX_SVG_BYTES + 1];
    let mut clip = Clip::new(Platform::Unix, &[("image/svg+xml", &huge), ("image/png", &p)]);
    let offer = read(&mut clip);
    assert!(matches!(&offer, ShapesOffer::Unreadable(why) if why.contains("larger")), "{offer:?}");
    assert_eq!(clip.asked.len(), 1);
}

/// A single snapshot: what changed while it was read is not pasted.
#[test]
fn a_clipboard_replaced_while_it_is_read_is_not_pasted() {
    let names: &[(&str, &[u8])] = &[("image/png", b"old")];
    // With a counter, the same names holding other data are caught.
    let mut clip = Clip::new(Platform::Mac, &[("public.png", &png(1, 1))]);
    clip.counter = Some(4);
    clip.replaced_by = Some(vec![("public.png".to_owned(), png(2, 2))]);
    assert!(matches!(read(&mut clip), ShapesOffer::Unreadable(why) if why.contains("changed")));
    // With a counter that holds still, the content is taken.
    let mut still = Clip::new(Platform::Windows, &[("PNG", &png(1, 1))]);
    still.counter = Some(4);
    assert_eq!(picture(&mut still), png(1, 1));
    // Without one, other names are caught...
    let mut clip = Clip::new(Platform::Unix, &[("image/png", &png(1, 1))]);
    clip.replaced_by = Some(vec![("image/png".to_owned(), png(2, 2)), ("text/plain".to_owned(), b"x".to_vec())]);
    assert!(matches!(read(&mut clip), ShapesOffer::Unreadable(why) if why.contains("changed")));
    // ...and the same names with other data are not (a limit of a system without a counter).
    let mut clip = Clip::new(Platform::Unix, names);
    clip.replaced_by = Some(vec![("image/png".to_owned(), png(2, 2))]);
    assert_eq!(picture(&mut clip), png(2, 2));
    // A format gone by the time it is read.
    let mut clip = Clip::new(Platform::Unix, &[("image/png", &png(1, 1))]);
    clip.replaced_by = Some(Vec::new());
    assert!(matches!(read(&mut clip), ShapesOffer::Unreadable(why) if why.contains("changed")));
}

#[test]
fn a_read_past_its_time_takes_nothing() {
    let mut clip = Clip::new(Platform::Unix, &[("image/png", &png(1, 1))]);
    let offer = read_offer_on(&mut clip, Platform::Unix, false, Instant::now());
    assert!(matches!(offer, ShapesOffer::Unreadable(why) if why.contains("in time")), "{:?}", clip.asked);
}

/// A read that ends after the deadline is not taken, even though it gave an answer.
#[test]
fn a_read_that_ends_past_the_deadline_is_not_taken() {
    let mut clip = Clip::new(Platform::Unix, &[("image/png", &png(1, 1))]);
    clip.delay_reads = Some(Duration::from_millis(200));
    let deadline = Instant::now() + Duration::from_millis(100);
    let offer = read_offer_on(&mut clip, Platform::Unix, false, deadline);
    assert_eq!(clip.asked.len(), 1, "the read was asked for");
    assert_eq!(offer, ShapesOffer::Unreadable("it did not answer in time".to_owned()));
}

/// DiaCraft's own formats come first, whatever else is there.
#[test]
fn the_shapes_of_a_diacraft_come_before_every_picture_and_text() {
    let shapes = b"shapes".to_vec();
    let mut clip = Clip::new(Platform::Unix, &[("image/png", &png(1, 1)), ("application/x-diacraft-shapes", &shapes)]);
    assert_eq!(read(&mut clip), ShapesOffer::Shapes(shapes));
}

/// A web page's own custom format is on the clipboard with its map: it is not DiaCraft's, and what else the page put there is pasted.
#[test]
fn a_web_map_that_names_no_shapes_leaves_the_other_formats_to_be_pasted() {
    let map = diacraft_ui_egui::system_clipboard::web_map("text/x-theirs", 0, Platform::Unix);
    let held: &[(&str, &[u8])] =
        &[("application/web;type=\"custom/formatmap\"", &map), ("application/web;type=\"custom/format0\"", b"theirs"), ("image/png", &png(3, 1))];
    let mut clip = Clip::new(Platform::Unix, held);
    assert_eq!(picture(&mut clip), png(3, 1));
    // A map that names DiaCraft's data which is not there is not DiaCraft's shapes either.
    let map = diacraft_ui_egui::system_clipboard::web_map("application/x-diacraft-shapes", 4, Platform::Unix);
    let mut clip = Clip::new(Platform::Unix, &[("application/web;type=\"custom/formatmap\"", &map), ("text/plain", b"words")]);
    assert_eq!(words(&mut clip), "words");
}

/// The straight RGBA pixels of a PNG, and its size.
fn decoded(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    pixels.truncate(info.buffer_size());
    // A pixel that shows nothing has no colour: the writers of the copy's bitmaps hold different ones under an alpha of 0.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        if pixel[3] == 0 {
            pixel.fill(0);
        }
    }
    (info.width, info.height, pixels)
}

/// Interoperability with the pictures a Copy offers (outputs, made by this program): each system's bitmap, TIFF and HTML, offered alone, are
/// pasted as the same picture as its PNG.
#[test]
fn the_pictures_a_copy_offers_each_system_are_read_back_alike() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = diacraft_engine::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    s.execute("shape.drop", &serde_json::json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})).unwrap();
    s.execute("shape.set_text", &serde_json::json!({"id": 1, "text": "Ünïcødé ✓"})).unwrap();
    s.execute("edit.copy", &serde_json::json!({"ids": [1]})).unwrap();
    let copy = s.clipboard_picture().unwrap();
    let mut seen = 0;
    let mut emfs = 0;
    for platform in [Platform::Windows, Platform::Mac, Platform::Unix] {
        let (mut item, notes) = copy_item(None, "Ünïcødé ✓", Some(&copy), platform);
        assert!(notes.is_empty(), "{notes:?}");
        let budget = Instant::now() + Duration::from_secs(20);
        let png_format = Format::Png;
        let whole = item.fetch(&png_format, budget).unwrap().unwrap().to_vec();
        let (width, height, pixels) = decoded(&whole);
        for format in item.formats() {
            if format == Format::Emf {
                // A metafile handle on Windows, read back as the EMF it holds: a vector picture of the same bytes.
                let bytes = item.fetch(&format, budget).unwrap().unwrap().to_vec();
                let mut clip = Clip::new(platform, &[("CF_ENHMETAFILE", &bytes)]);
                assert_eq!(picture(&mut clip), bytes, "{platform:?}");
                assert_eq!(clip.asked, [Format::Emf]);
                emfs += 1;
                continue;
            }
            let name = match (&format, platform) {
                (Format::DibV5, _) => "CF_DIBV5".to_owned(),
                (Format::Text | Format::Emf, _) => continue,
                (format, Platform::Windows) => format.windows_name().unwrap().to_owned(),
                (format, Platform::Mac) => format.mac_name().to_owned(),
                (format, Platform::Unix) => format.mime_names()[0].to_owned(),
            };
            // A PDF is not pasted; an SVG pastes as shapes, not as the picture.
            if name.contains("pdf") || name.contains("Portable") || name.contains("svg") {
                continue;
            }
            let bytes = item.fetch(&format, budget).unwrap().unwrap().to_vec();
            let mut clip = Clip::new(platform, &[(&name, &bytes)]);
            let read = picture(&mut clip);
            assert_eq!(decoded(&read), (width, height, pixels.clone()), "{platform:?} {name}");
            seen += 1;
        }
    }
    // Windows: PNG, DIBV5 and HTML; macOS: PNG, TIFF and HTML; X11 and Wayland: PNG and HTML.
    assert_eq!(seen, 8);
    assert_eq!(emfs, 1, "Windows alone offers the EMF");
}

// The Windows metafile handle (`CF_ENHMETAFILE`, 14), read as the EMF it holds through the fork's safe `raw::get_enh_metafile`, and pasted as
// Insert, Pictures takes an EMF: a vector picture, at the size of its frame.

/// Composed there: an EMF+ Dual file, the form Office writes its pictures in. The header `H`, the EMF+ header, a blue
/// square in EMF+, the GDI half (a red brush over the right half), the EMF+ end, and the end record. The frame is 20 by 10 millimetres.
fn emf_plus_dual() -> Vec<u8> {
    let u32s = |v: &[u32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let i32s = |v: &[i32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let record = |t: u32, fields: &[u8]| {
        let mut out = u32s(&[t, 8 + fields.len() as u32]);
        out.extend(fields);
        out
    };
    let plus = |t: u16, flags: u16, data: &[u8]| {
        let mut out = [t, flags].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        out.extend(u32s(&[12 + data.len() as u32, data.len() as u32]));
        out.extend(data);
        out
    };
    let comment = |plus: &[u8]| {
        let mut fields = u32s(&[4 + plus.len() as u32, 0x2B46_4D45]);
        fields.extend(plus);
        record(70, &fields)
    };
    let mut square = u32s(&[0xFF00_00FF, 1]);
    square.extend([0f32, 0.0, 40.0, 40.0].iter().flat_map(|x| x.to_le_bytes()));
    let mut body = comment(&plus(0x4001, 0x0001, &u32s(&[0xDBC0_1002, 1, 96, 96])));
    body.extend(comment(&plus(0x400A, 0x8000, &square)));
    body.extend(record(39, &u32s(&[1, 0, 0x0000_00FF, 0])));
    body.extend(record(37, &u32s(&[1])));
    body.extend(record(37, &u32s(&[0x8000_0008])));
    body.extend(record(43, &i32s(&[40, 0, 80, 40])));
    body.extend(comment(&plus(0x4002, 0, &[])));
    body.extend(record(14, &u32s(&[0, 16, 20])));
    let mut head = i32s(&[0, 0, 79, 39, 0, 0, 2000, 1000]);
    head.extend(u32s(&[0x464D_4520, 0x10000, 108 + body.len() as u32, 9]));
    head.extend([4, 0, 0, 0]);
    head.extend(u32s(&[0, 0, 0]));
    head.extend(i32s(&[320, 160, 80, 40]));
    head.extend(u32s(&[0, 0, 0, 80_000, 40_000]));
    let mut out = record(1, &head);
    out.extend(body);
    out
}

/// The EMF a DiaCraft copy of one rectangle offers on Windows, made by `crates/emf`'s writer.
fn written_emf() -> Vec<u8> {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = diacraft_engine::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    s.execute("shape.drop", &serde_json::json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})).unwrap();
    s.execute("edit.copy", &serde_json::json!({"ids": [1]})).unwrap();
    let copy = s.clipboard_picture().unwrap();
    let (mut item, notes) = copy_item(None, "", Some(&copy), Platform::Windows);
    assert!(notes.is_empty(), "{notes:?}");
    item.fetch(&Format::Emf, Instant::now() + Duration::from_secs(20)).unwrap().unwrap().to_vec()
}

/// What Office lists for a copied picture, in its order (the names of the formats; the bytes of those not read are placeholders): its own
/// shapes, PNG, JFIF, the metafile handle, the old metafile (by its number) and a bitmap.
fn office<'a>(emf: &'a [u8], png: &'a [u8], dib: &'a [u8]) -> Vec<(&'static str, &'a [u8])> {
    vec![("Art::GVML ClipFormat", b"?"), ("PNG", png), ("JFIF", b"?"), ("CF_ENHMETAFILE", emf), ("format 3", b"?"), ("CF_DIB", dib)]
}

/// The picture a read gave.
fn picture_of(clip: &mut Clip) -> diacraft_engine::external::Picture {
    match external(clip).content {
        Content::Picture(picture) => picture,
        other => panic!("{other:?}"),
    }
}

/// What Office copies on Windows pastes as the EMF behind its metafile handle, not the PNG listed before it: the metafile alone is read,
/// and it is a vector picture of the bytes as they are, at the size of its frame. EMF+ Dual and the EMF of a DiaCraft copy alike.
#[test]
fn a_windows_metafile_handle_is_pasted_as_its_emf_before_the_png() {
    let p = png(4, 2);
    let d = dib();
    for emf in [emf_plus_dual(), written_emf()] {
        let mut clip = Clip::new(Platform::Windows, &office(&emf, &p, &d));
        let got = picture_of(&mut clip);
        assert_eq!(got.bytes.as_ref(), emf.as_slice());
        assert_eq!(got.info.format, diacraft_engine::draw::pictures::Format::Emf);
        assert_eq!(clip.asked, [Format::Emf], "the metafile alone is read");
    }
    let mut clip = Clip::new(Platform::Windows, &office(&emf_plus_dual(), &p, &d));
    let info = picture_of(&mut clip).info;
    assert!((info.width - 2000.0 / 2540.0).abs() < 1e-9 && (info.height - 1000.0 / 2540.0).abs() < 1e-9, "the frame's 20 by 10 mm: {info:?}");
    // A change while the metafile was read is caught, as for any format.
    let mut clip = Clip::new(Platform::Windows, &office(&emf_plus_dual(), &p, &d));
    clip.counter = Some(1);
    clip.replaced_by = Some(vec![("CF_ENHMETAFILE".to_owned(), emf_plus_dual())]);
    assert_eq!(read(&mut clip), ShapesOffer::Unreadable("it changed while it was read".to_owned()));
}

// The fallback of the metafile handle: a handle that cannot be read, one whose EMF is past the 64 MiB a paste takes, and
// one whose EMF the check refuses each give way to the next format, as an SVG with no editable form does. Their words are said only
// when nothing is pasted.

/// A clipboard read with the metafile handle in Office's place and the PNG listed before it, `refused` failing to read.
fn office_clip(emf: &[u8], refused: Option<ClipboardError>) -> Clip {
    let (p, d) = (png(4, 2), dib());
    let mut clip = Clip::new(Platform::Windows, &office(emf, &p, &d));
    clip.refuse_format = refused.map(|why| (Format::Emf, why));
    clip
}

/// The fallback: the PNG is pasted, after the metafile was tried.
fn falls_back_to_the_png(mut clip: Clip, case: &str) {
    assert_eq!(picture(&mut clip), png(4, 2), "{case}");
    assert_eq!(clip.asked, [Format::Emf, Format::Png], "{case}");
}

/// Alone: refused in the EMF's own words, holding `word`, and nothing is pasted.
fn alone_is_refused(emf: &[u8], refused: Option<ClipboardError>, word: &str) {
    let mut clip = Clip::new(Platform::Windows, &[("CF_ENHMETAFILE", emf), ("format 3", b"?")]);
    clip.refuse_format = refused.map(|why| (Format::Emf, why));
    let offer = read(&mut clip);
    assert!(matches!(&offer, ShapesOffer::Refused(why) if why.contains("EMF picture") && why.contains(word)), "{offer:?}");
}

/// The first refusal: the handle cannot be read (the system gives no metafile behind it).
#[test]
fn a_windows_metafile_handle_that_cannot_be_read_gives_way_to_the_png() {
    let unreadable = || Some(ClipboardError::Failed("no handle".to_owned()));
    falls_back_to_the_png(office_clip(&emf_plus_dual(), unreadable()), "unreadable");
    alone_is_refused(&emf_plus_dual(), unreadable(), "no handle");
}

/// The second refusal: the EMF behind the handle is past the 64 MiB a paste takes, so nothing of it is read.
#[test]
fn a_windows_metafile_past_the_64_mib_cap_gives_way_to_the_png() {
    let over = vec![0u8; diacraft_engine::external::Kind::Emf.cap() + 1];
    falls_back_to_the_png(office_clip(&over, None), "over the cap");
    alone_is_refused(&over, None, "64 MiB");
}

/// The third refusal: the check of the EMF refuses it (bytes that are no EMF, and an EMF cut short).
#[test]
fn a_windows_metafile_the_check_refuses_gives_way_to_the_png() {
    let good = emf_plus_dual();
    let cut_short = good[..good.len() - 20].to_vec();
    for (bad, case) in [(b"junk".as_slice(), "no EMF"), (cut_short.as_slice(), "cut short")] {
        falls_back_to_the_png(office_clip(bad, None), case);
        alone_is_refused(bad, None, "EMF picture");
    }
}

/// Holds for an EMF or WMF offered under a registered or MIME name: one that is broken or too large ends the paste, and the PNG beside it
/// is not read. Such a name comes before the metafile handle, which is then not read either.
#[test]
fn an_emf_under_a_registered_or_mime_name_still_ends_the_paste() {
    let p = png(4, 2);
    for (platform, name, png_name) in [
        (Platform::Windows, "image/x-emf", "PNG"),
        (Platform::Windows, "image/emf", "PNG"),
        (Platform::Windows, "image/x-wmf", "PNG"),
        (Platform::Unix, "image/x-emf", "image/png"),
        (Platform::Unix, "image/emf", "image/png"),
    ] {
        let mut clip = Clip::new(platform, &[(name, b"junk"), (png_name, &p)]);
        let offer = read(&mut clip);
        assert!(matches!(&offer, ShapesOffer::Refused(why) if why.contains("picture")), "{name}: {offer:?}");
        assert_eq!(clip.asked.len(), 1, "{name}: {:?}", clip.asked);
    }
    let good = emf_plus_dual();
    let mut clip = Clip::new(Platform::Windows, &[("image/x-emf", b"junk"), ("CF_ENHMETAFILE", &good), ("PNG", &p)]);
    assert!(matches!(read(&mut clip), ShapesOffer::Refused(_)));
    assert_eq!(clip.asked.len(), 1, "{:?}", clip.asked);
    let mut clip = Clip::new(Platform::Unix, &[("image/x-emf", &good), ("image/png", &p)]);
    clip.refuse_reads = Some(ClipboardError::TooLarge { limit: 9 });
    assert!(matches!(read(&mut clip), ShapesOffer::Unreadable(why) if why.contains("larger")));
    assert_eq!(clip.asked.len(), 1);
}

/// What the read of the metafile handle gives goes on the page as Insert, Pictures puts an EMF: one picture shape of the EMF's bytes as they
/// are, at the size of its frame, in one undo step.
#[test]
fn the_emf_read_from_a_windows_metafile_handle_pastes_as_one_picture_shape_at_its_frame_size() {
    use diacraft_engine::{ClipboardOffer, Received, Session};
    let emf = emf_plus_dual();
    let (p, d) = (png(4, 2), dib());
    let mut clip = Clip::new(Platform::Windows, &office(&emf, &p, &d));
    let ShapesOffer::External(content) = read(&mut clip) else { panic!("{:?}", clip.asked) };
    let mut s = Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let before = s.document().unwrap().clone();
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
    let answer = s.execute("edit.paste_external", &serde_json::json!({"x": 3.0, "y": 4.0})).unwrap();
    let ids: Vec<u64> = answer["ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(ids.len(), 1, "{answer}");
    let doc = s.document().unwrap();
    let shape = doc.page(1).unwrap().shapes.iter().find(|shape| u64::from(shape.id) == ids[0]).unwrap();
    assert_eq!(shape.kind, diacraft_engine::doc::ShapeType::Foreign);
    let held = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).unwrap();
    assert_eq!(held.bytes.as_ref(), emf.as_slice(), "the EMF as it came");
    let cell = |name: &str| shape.sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((cell("Width") - 2000.0 / 2540.0).abs() < 1e-6 && (cell("Height") - 1000.0 / 2540.0).abs() < 1e-6, "the frame's 20 by 10 mm");
    assert!((cell("PinX") - 3.0).abs() < 1e-9 && (cell("PinY") - 4.0).abs() < 1e-9);
    s.execute("edit.undo", &serde_json::Value::Null).unwrap();
    assert_eq!(s.document().unwrap(), &before, "one undo step");
}

/// The clipboard lists DiaCraft's shapes and gives nothing for them, with or without a web page's map beside them; the picture listed
/// beside them is still tried.
#[test]
fn shapes_that_come_back_empty_leave_the_picture_beside_them_to_paste() {
    let p = png(2, 2);
    for with_map in [false, true] {
        let mut clip = Clip::new(Platform::Unix, &[("image/png", &p)]);
        clip.listed_only = vec!["application/x-diacraft-shapes".to_owned()];
        if with_map {
            clip.listed_only.push("application/web;type=\"custom/formatmap\"".to_owned());
        }
        assert_eq!(picture(&mut clip), p, "map: {with_map}, asked {:?}", clip.asked);
    }
}

/// GNOME's own name for a list of files is tried first as any list of files is, when it holds a picture.
#[test]
fn a_gnome_list_of_files_that_holds_a_picture_comes_before_the_picture_beside_it() {
    let file = std::env::temp_dir().join(format!("diacraft-ui-paste-gnome-{}.png", std::process::id()));
    let image = png(3, 2);
    std::fs::write(&file, &image).unwrap();
    let copied = format!("copy\nfile://{}\n", file.display()).into_bytes();
    let mut clip = Clip::new(Platform::Unix, &[("x-special/gnome-copied-files", &copied), ("image/png", &png(1, 4))]);
    let held = external(&mut clip).content;
    std::fs::remove_file(&file).unwrap();
    match held {
        Content::Files(files) => assert_eq!(files.pictures[0].picture.bytes.as_ref(), image.as_slice()),
        other => panic!("{other:?}: {:?}", clip.asked),
    }
}

/// The change count is taken before the formats are listed, so that a change between the two is seen.
#[test]
fn a_change_between_the_listing_and_the_count_is_seen() {
    let mut clip = Clip::new(Platform::Unix, &[("text/plain;charset=utf-8", b"first")]);
    clip.counter = Some(1);
    clip.changed_at_listing = Some(vec![("text/plain;charset=utf-8".to_owned(), b"second".to_vec())]);
    match read(&mut clip) {
        ShapesOffer::Unreadable(why) => assert!(why.contains("changed"), "{why}"),
        other => panic!("{other:?}"),
    }
}
