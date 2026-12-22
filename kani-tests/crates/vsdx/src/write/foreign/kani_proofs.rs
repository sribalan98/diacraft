//! Kani proofs of the byte code of the objects a save writes, in `objects.rs`: a compound file by its first bytes (`is_compound`), a character of an inline object's
//! base64 (`sextet`) and the cap of an object's part (`too_large`). `foreign.rs` declares them and they reach the functions as `super::objects`. Run with
//! `cargo xtask kani` (`docs/proofs.md`, "Run them").

use super::objects::{is_compound, sextet, too_large};

/// The bytes a compound file begins with.
const COMPOUND_SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// The longest bytes the harness of `is_compound` draws: room for the root entry of the first directory sector of a version 3 file (512 bytes a sector, the entry 128 bytes at
/// sector 0, which starts at 512), and 64 bytes more.
const COMPOUND_LEN: usize = 704;

/// `write::objects::is_compound` (the five steps) for **every** bytes of up to [`COMPOUND_LEN`]: a compound file exactly when there are at least 512 bytes that
/// begin with the signature, the byte order mark at 0x1C is `0xFFFE`, the version and the sector shift at 0x1A and 0x1E are (3, 9) or (4, 12), the first directory sector at 0x30
/// is below `0xFFFF_FFFA`, the entry it starts, at the sector's number and one times the sector's size, lies whole inside the bytes, and that entry's type at 0x42 is 5 (a root). It
/// reads nothing past the bytes and never panics, whatever they hold. (A version 4 file's first directory sector starts at 4,096: within these lengths it is refused for lying outside,
/// which is all its true case adds.)
#[kani::proof]
#[kani::unwind(10)]
fn bytes_are_a_compound_file_exactly_by_the_five_steps_of() {
    let buf: [u8; COMPOUND_LEN] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= COMPOUND_LEN);
    let bytes = buf.get(..len).unwrap_or(&[]);
    let got = is_compound(bytes);
    let u16_at = |at: usize| u16::from(buf[at]) | (u16::from(buf[at + 1]) << 8);
    let first = u32::from(buf[0x30]) | (u32::from(buf[0x31]) << 8) | (u32::from(buf[0x32]) << 16) | (u32::from(buf[0x33]) << 24);
    let (version, order, shift) = (u16_at(0x1A), u16_at(0x1C), u16_at(0x1E));
    let header =
        len >= 512 && buf[..8] == COMPOUND_SIGNATURE && order == 0xFFFE && matches!((version, shift), (3, 9) | (4, 12)) && first < 0xFFFF_FFFA;
    let want = header && {
        let at = (u128::from(first) + 1) << shift;
        at + 128 <= len as u128 && buf[at as usize + 0x42] == 5
    };
    assert!(got == want);
    kani::cover!(got, "a compound file");
    kani::cover!(header & !got, "a header whose root entry is not there or not a root");
}

/// `write::objects::sextet` (the characters of an inline object's base64) for **every** byte: the 64 characters of the standard alphabet are the values 0 to 63 in its
/// order (`A` to `Z`, `a` to `z`, `0` to `9`, `+`, `/`), each once; the padding `=` and an ASCII blank are skipped; and every other byte is no base64, which refuses the object.
#[kani::proof]
fn a_base64_character_is_its_place_in_the_alphabet_and_any_other_byte_is_refused() {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let b: u8 = kani::any();
    let place: usize = kani::any();
    kani::assume(place < 64);
    assert!(sextet(ALPHABET[place]) == Some(Some(place as u8)));
    let got = sextet(b);
    let in_alphabet = b.is_ascii_alphanumeric() || b == b'+' || b == b'/';
    match got {
        Some(Some(v)) => {
            assert!(in_alphabet && v < 64 && ALPHABET[usize::from(v)] == b);
        }
        None => {
            assert!(b == b'=' || b.is_ascii_whitespace());
        }
        Some(None) => {
            assert!(!in_alphabet && b != b'=' && !b.is_ascii_whitespace());
        }
    }
    kani::cover!(got == Some(None), "a byte that is no base64");
}

/// `write::objects::too_large` (the cap of an object's part): exactly a length past 256 MiB; one byte over is over.
#[kani::proof]
fn an_object_is_too_large_exactly_when_it_is_past_the_cap_of_a_part() {
    let len: usize = kani::any();
    let cap = diacraft_container::limits::MAX_PART_BYTES;
    assert!(too_large(len) == (len as u64 > cap));
    assert!(!too_large(cap as usize) && too_large(cap as usize + 1));
}
