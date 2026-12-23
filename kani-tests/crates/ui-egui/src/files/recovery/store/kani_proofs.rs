//! Proofs of what the recovery store reads from disk: the byte of an `active` marker and the name of a slot's folder.

use super::{PREFIX, slot_name};

/// The longest name the harness tries: the prefix and four characters.
const N: usize = 13;

/// A name the store takes as a slot's folder is the prefix and then one or more digits and hyphens, so it holds no dot, slash, backslash or colon and
/// can name no folder outside the store's root. Every ASCII name of up to 13 characters is tried.
#[kani::proof]
#[kani::unwind(15)]
fn a_slot_name_names_no_folder_outside_the_root() {
    let bytes: [u8; N] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= N);
    for byte in bytes {
        kani::assume(byte.is_ascii());
    }
    let Ok(name) = core::str::from_utf8(&bytes[..len]) else { panic!("ASCII is UTF-8") };
    let taken = slot_name(name);
    if taken {
        assert!(len > PREFIX.len());
        for (at, byte) in bytes[..len].iter().enumerate() {
            assert!(*byte != b'.' && *byte != b'/' && *byte != b'\\' && *byte != b':');
            if at >= PREFIX.len() {
                assert!(byte.is_ascii_digit() || *byte == b'-');
            }
        }
    }
    // `&` and not `&&`: a branch on `taken` after the first cover makes the compiler copy it, once for each way, and the copy for a name refused can never be met.
    kani::cover!(taken, "a slot's name");
    kani::cover!(!taken & (len == N), "a name of full length refused");
}
