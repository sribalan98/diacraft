//! Pictures and icons: the bytes decide what each is. The bytes are made here.

use diacraft_doc::{Media, ShapeType};
use diacraft_testkit_base::base64::base64_lines;

use crate::support::{Opened, document, open, shape, value, with_shapes};

const WINDOWS: [u8; 24] = [1, 0, 9, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0];

fn png() -> Vec<u8> {
    [&[0x89, b'P', b'N', b'G', 13, 10, 26, 10][..], &[7; 90]].concat()
}

fn jpeg() -> Vec<u8> {
    [&[0xFF, 0xD8, 0xFF, 0xE0][..], &[7; 40]].concat()
}

/// A bitmap header of 40 bytes for 2 by 1 pixels of 24 bits, and the pixels.
fn bitmap() -> Vec<u8> {
    let mut bytes = vec![0u8; 48];
    for (at, number) in [(0, 40u32), (4, 2), (8, 1)] {
        bytes[at..at + 4].copy_from_slice(&number.to_le_bytes());
    }
    bytes[12] = 1;
    bytes[14] = 24;
    bytes[40..46].copy_from_slice(&[1, 2, 3, 4, 5, 6]);
    bytes
}

fn enhanced() -> Vec<u8> {
    let mut bytes = vec![0u8; 88];
    bytes[0] = 1;
    bytes[40..44].copy_from_slice(b" EMF");
    bytes
}

fn foreign(words: &str, text: &str) -> Opened {
    open(&with_shapes(
        "",
        &format!("<Shape ID='1' Type='Foreign'><XForm><Width>2</Width></XForm><ForeignData {words}>{text}</ForeignData><Text>t</Text></Shape>"),
    ))
}

#[track_caller]
fn picture(opened: &Opened) -> &Media {
    let shape = opened.top(1);
    assert_eq!(shape.kind, ShapeType::Foreign);
    shape.foreign.as_ref().unwrap().picture.as_ref().unwrap()
}

/// The shape of a picture that is left out: its frame, its cells and its text, and no picture.
#[track_caller]
fn no_picture(opened: &Opened) {
    let shape = opened.top(1);
    assert_eq!((&shape.kind, shape.foreign.is_none(), value(shape.sheet.cell("Width"))), (&ShapeType::Shape, true, Some("2")));
    assert!(shape.text.is_some());
}

/// A picture of each kind, a text that is no base64, and a word for another kind.
#[test]
fn a_picture_is_the_file_its_base64_holds() {
    let opened = foreign("ForeignType='Bitmap' CompressionType='PNG' ObjectWidth='3'", &base64_lines(&png(), 76, "\r\n"));
    let media = picture(&opened);
    assert_eq!((&*media.content_type, &*media.bytes), ("image/png", png().as_slice()));
    let data = opened.top(1).foreign.as_ref().unwrap();
    assert_eq!((data.attr("CompressionType"), data.attr("ObjectWidth")), (Some("PNG"), Some("3")));
    opened.counted(&[]);

    let opened = foreign("ForeignType='Bitmap' CompressionType='PNG'", &base64_lines(&png(), 76, "\r\n").replacen('i', "*", 1));
    no_picture(&opened);
    opened.counted(&[("vdx_binary_invalid", 1, &["ForeignData"])]);

    let opened = foreign("ForeignType='Bitmap' CompressionType='PNG'", &base64_lines(&jpeg(), 76, "\r\n"));
    assert_eq!(&*picture(&opened).content_type, "image/jpeg");
    assert_eq!(opened.top(1).foreign.as_ref().unwrap().attr("CompressionType"), Some("JPEG"), "the words say what the bytes are");
    opened.counted(&[("vdx_value_invalid", 1, &["CompressionType=PNG"])]);

    let opened = foreign("ForeignType='MetaFile'", &base64_lines(&WINDOWS, 76, "\r\n"));
    no_picture(&opened);
    opened.counted(&[("vdx_picture_left_out", 1, &["MetaFile"])]);
}

/// A bitmap with no file header gets one, and a whole BMP file is kept as it is.
#[test]
fn a_bitmap_is_a_bmp_file_with_the_header_it_lacks() {
    let opened = foreign("ForeignType='Bitmap'", &base64_lines(&bitmap(), 76, "\r\n"));
    let media = picture(&opened);
    assert_eq!(&*media.content_type, "image/bmp");
    assert_eq!(&media.bytes[..14], &[b'B', b'M', 62, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0]);
    assert_eq!(&media.bytes[14..], bitmap().as_slice());
    opened.counted(&[]);
    let whole = [&[b'B', b'M', 62, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0][..], &bitmap()].concat();
    for words in ["ForeignType='Bitmap'", "ForeignType='Bitmap' CompressionType='None'"] {
        let opened = foreign(words, &base64_lines(&whole, 76, "\r\n"));
        assert_eq!(&*picture(&opened).bytes, whole.as_slice());
        opened.counted(&[]);
    }
    // A header's first number may begin anything: it is a bitmap only where no word says otherwise.
    let opened = foreign("ForeignType='Bitmap' CompressionType='GIF'", &base64_lines(&bitmap(), 76, "\r\n"));
    no_picture(&opened);
    opened.counted(&[("vdx_picture_left_out", 1, &["Bitmap"])]);
}

/// Either metafile word may stand over either metafile, and the bytes say which it is.
#[test]
fn a_metafile_is_told_by_its_bytes_and_never_by_its_word() {
    let opened = foreign("ForeignType='EnhMetaFile'", &base64_lines(&WINDOWS, 76, "\r\n"));
    no_picture(&opened);
    opened.counted(&[("vdx_picture_left_out", 1, &["MetaFile"])]);
    for word in ["EnhMetaFile", "MetaFile"] {
        let opened = foreign(&format!("ForeignType='{word}' MappingMode='8' ExtentX='100' ExtentY='50'"), &base64_lines(&enhanced(), 76, "\r\n"));
        assert_eq!((&*picture(&opened).content_type, &*picture(&opened).bytes), ("image/x-emf", enhanced().as_slice()));
        let data = opened.top(1).foreign.as_ref().unwrap();
        assert_eq!((data.attr("ForeignType"), data.attr("MappingMode")), (Some("EnhMetaFile"), Some("8")));
        opened.counted(&[]);
    }
    let opened = foreign("ForeignType='Bitmap' CompressionType='PNG'", &base64_lines(&[0; 8], 76, "\r\n"));
    no_picture(&opened);
    opened.counted(&[("vdx_picture_left_out", 1, &["Bitmap"])]);
}

/// An object and ink are left out by their words, and their text is never decoded.
#[test]
fn an_object_is_left_out_by_its_word() {
    for word in ["Object", "Ink"] {
        let opened = foreign(&format!("ForeignType='{word}' ObjectType='512'"), "* no base64 *");
        no_picture(&opened);
        opened.counted(&[("vdx_picture_left_out", 1, &[word])]);
    }
}

/// A picture of the master shows in its instance, and data on a shape of another type is none.
#[test]
fn an_instance_shows_its_master_s_picture() {
    let master = |text: &str| {
        format!(
            "<Masters><Master ID='2'><Shapes><Shape ID='5' Type='Foreign'><ForeignData ForeignType='Bitmap'>{text}</ForeignData></Shape></Shapes></Master></Masters>"
        )
    };
    let opened = open(&with_shapes(&master(&base64_lines(&png(), 76, "\r\n")), "<Shape ID='1' Type='Foreign' Master='2'/>"));
    assert_eq!((&opened.top(1).kind, opened.top(1).foreign.is_none()), (&ShapeType::Foreign, true));
    opened.counted(&[]);
    let opened = open(&with_shapes(&master("*"), "<Shape ID='1' Type='Foreign' Master='2'/>"));
    assert_eq!(opened.top(1).kind, ShapeType::Shape, "there is no picture to show");
    let opened = shape("<ForeignData ForeignType='Bitmap'>AAAA</ForeignData>");
    assert!(opened.top(1).foreign.is_none());
    opened.counted(&[("vdx_element_unknown", 1, &["ForeignData"])]);
}

/// A master keeps its icon as base64 text, with the white space taken out, when it decodes.
#[test]
fn a_master_keeps_its_icon_when_it_decodes() {
    let master = |icon: &str| {
        open(&document(&format!("<Masters><Master ID='2'><Icon>{icon}</Icon></Master><MasterShortcut ID='3' ShortcutURL='http://x/'/></Masters>")))
    };
    let opened = master("\n AAAB\n AAEA \n");
    assert_eq!(opened.doc.master(2).unwrap().icon.as_deref(), Some("AAABAAEA"));
    opened.counted(&[("vdx_element_unknown", 1, &["MasterShortcut"])]);
    let opened = master("A*");
    assert_eq!(opened.doc.master(2).unwrap().icon, None);
    assert_eq!(opened.report.cases("vdx_binary_invalid"), ["Icon"]);
}
