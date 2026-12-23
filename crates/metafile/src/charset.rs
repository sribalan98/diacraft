//! The character sets of a WMF font: which code page its `CharSet` byte names, and the bytes of a string read as characters by it.

use encoding_rs::{
    BIG5, DecoderResult, EUC_KR, Encoding, GBK, MACINTOSH, SHIFT_JIS, WINDOWS_874, WINDOWS_1250, WINDOWS_1251, WINDOWS_1252, WINDOWS_1253,
    WINDOWS_1254, WINDOWS_1255, WINDOWS_1256, WINDOWS_1257, WINDOWS_1258,
};

use crate::bytes::decode_utf16;

/// Code page 437 (OEM) from byte 0x80 on, out of the Unicode Consortium's mapping file (docs/provenance.md). Below 0x80 it is
/// ASCII.
const OEM_UPPER: [char; 128] = [
    '\u{00C7}', '\u{00FC}', '\u{00E9}', '\u{00E2}', '\u{00E4}', '\u{00E0}', '\u{00E5}', '\u{00E7}', '\u{00EA}', '\u{00EB}', '\u{00E8}', '\u{00EF}',
    '\u{00EE}', '\u{00EC}', '\u{00C4}', '\u{00C5}', '\u{00C9}', '\u{00E6}', '\u{00C6}', '\u{00F4}', '\u{00F6}', '\u{00F2}', '\u{00FB}', '\u{00F9}',
    '\u{00FF}', '\u{00D6}', '\u{00DC}', '\u{00A2}', '\u{00A3}', '\u{00A5}', '\u{20A7}', '\u{0192}', '\u{00E1}', '\u{00ED}', '\u{00F3}', '\u{00FA}',
    '\u{00F1}', '\u{00D1}', '\u{00AA}', '\u{00BA}', '\u{00BF}', '\u{2310}', '\u{00AC}', '\u{00BD}', '\u{00BC}', '\u{00A1}', '\u{00AB}', '\u{00BB}',
    '\u{2591}', '\u{2592}', '\u{2593}', '\u{2502}', '\u{2524}', '\u{2561}', '\u{2562}', '\u{2556}', '\u{2555}', '\u{2563}', '\u{2551}', '\u{2557}',
    '\u{255D}', '\u{255C}', '\u{255B}', '\u{2510}', '\u{2514}', '\u{2534}', '\u{252C}', '\u{251C}', '\u{2500}', '\u{253C}', '\u{255E}', '\u{255F}',
    '\u{255A}', '\u{2554}', '\u{2569}', '\u{2566}', '\u{2560}', '\u{2550}', '\u{256C}', '\u{2567}', '\u{2568}', '\u{2564}', '\u{2565}', '\u{2559}',
    '\u{2558}', '\u{2552}', '\u{2553}', '\u{256B}', '\u{256A}', '\u{2518}', '\u{250C}', '\u{2588}', '\u{2584}', '\u{258C}', '\u{2590}', '\u{2580}',
    '\u{03B1}', '\u{00DF}', '\u{0393}', '\u{03C0}', '\u{03A3}', '\u{03C3}', '\u{00B5}', '\u{03C4}', '\u{03A6}', '\u{0398}', '\u{03A9}', '\u{03B4}',
    '\u{221E}', '\u{03C6}', '\u{03B5}', '\u{2229}', '\u{2261}', '\u{00B1}', '\u{2265}', '\u{2264}', '\u{2320}', '\u{2321}', '\u{00F7}', '\u{2248}',
    '\u{00B0}', '\u{2219}', '\u{00B7}', '\u{221A}', '\u{207F}', '\u{00B2}', '\u{25A0}', '\u{00A0}',
];

/// How the bytes of a font's text become characters.
#[derive(Clone, Copy)]
pub(crate) enum Charset {
    /// A code page of one or two bytes a character: `lead` says which bytes start a character of two.
    Coded { table: &'static Encoding, lead: fn(u8) -> bool },
    /// Code page 437.
    Oem,
    /// A symbol font: its bytes are codes of the font and not letters.
    Symbol,
    /// A set this crate has no table for: the words say which.
    Unread(&'static str),
}

impl Charset {
    /// The set the `CharSet` byte of a font names.
    pub fn of(byte: u8) -> Charset {
        let one = |table| Charset::Coded { table, lead: |_| false };
        let two = |table, lead| Charset::Coded { table, lead };
        match byte {
            // ANSI, and DEFAULT, which follows the system's locale and is ANSI for a file that does not name one.
            0x00 | 0x01 => one(WINDOWS_1252),
            0x02 => Charset::Symbol,
            0x4D => one(MACINTOSH),
            0x80 => two(SHIFT_JIS, |b| matches!(b, 0x81..=0x9F | 0xE0..=0xFC)),
            0x81 => two(EUC_KR, double_byte_lead),
            0x82 => Charset::Unread("the Johab character set"),
            0x86 => two(GBK, double_byte_lead),
            0x88 => two(BIG5, double_byte_lead),
            0xA1 => one(WINDOWS_1253),
            0xA2 => one(WINDOWS_1254),
            0xA3 => one(WINDOWS_1258),
            0xB1 => one(WINDOWS_1255),
            0xB2 => one(WINDOWS_1256),
            0xBA => one(WINDOWS_1257),
            0xCC => one(WINDOWS_1251),
            0xDE => one(WINDOWS_874),
            0xEE => one(WINDOWS_1250),
            0xFF => Charset::Oem,
            _ => Charset::Unread("a character set that has no code page"),
        }
    }

    /// The characters of `bytes`, each with the number of bytes it stands for. The string is read from its start: a lead byte and the byte
    /// after it are one character, and any other byte is one alone. A byte that the code page does not define gives U+FFFD, and never the
    /// control a table puts there. A byte it defines as a control, such as a tab, keeps that character, as in the UTF-16 text of an EMF.
    pub fn decode(self, bytes: &[u8]) -> Vec<(char, usize)> {
        let mut out = Vec::with_capacity(bytes.len());
        let mut rest = bytes;
        while let Some(&first) = rest.first() {
            let two = matches!(self, Charset::Coded { lead, .. } if lead(first));
            let (unit, after) = rest.split_at(rest.len().min(if two { 2 } else { 1 }));
            match self {
                Charset::Coded { table, .. } => read_unit(table, unit, &mut out),
                Charset::Oem => out.push((oem(first), 1)),
                Charset::Symbol | Charset::Unread(_) => out.push((char::from(first), 1)),
            }
            rest = after;
        }
        out
    }
}

/// The lead bytes of code pages 936, 949 and 950.
fn double_byte_lead(b: u8) -> bool {
    matches!(b, 0x81..=0xFE)
}

fn oem(b: u8) -> char {
    match b.checked_sub(0x80) {
        Some(i) => OEM_UPPER.get(usize::from(i)).copied().unwrap_or(char::REPLACEMENT_CHARACTER),
        None => char::from(b),
    }
}

/// The bytes of one character read by `table`. Big5 gives two characters for a few of them: the first stands for the bytes.
fn read_unit(table: &'static Encoding, unit: &[u8], out: &mut Vec<(char, usize)>) {
    let mut units = [0u16; 8];
    let (result, _, written) = table.new_decoder_without_bom_handling().decode_to_utf16_without_replacement(unit, &mut units, true);
    let start = out.len();
    if matches!(result, DecoderResult::InputEmpty) {
        out.extend(decode_utf16(units.get(..written).unwrap_or(&[])).into_iter().map(|c| (defined(c), 0)));
    }
    if out.len() == start {
        out.push((char::REPLACEMENT_CHARACTER, 0));
    }
    if let Some(first) = out.get_mut(start) {
        first.1 = unit.len();
    }
}

/// The character a table gave, or U+FFFD for one of U+0080 to U+009F: a table gives such a control only for a byte that its code page does
/// not define.
fn defined(c: char) -> char {
    if matches!(c, '\u{80}'..='\u{9F}') { char::REPLACEMENT_CHARACTER } else { c }
}
