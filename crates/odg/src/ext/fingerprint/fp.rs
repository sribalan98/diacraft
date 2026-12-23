//! A fingerprint: 64 bits, the model's stamp (`diacraft_doc::stamp`), so that the text a file holds is written and read by one piece of code.

pub(crate) use diacraft_doc::stamp::Stamp as Fp;

/// The hexadecimal digits of a fingerprint's text.
pub(crate) const DIGITS: usize = 16;

const _: () = assert!(DIGITS == 2 * size_of::<u64>(), "a fingerprint's text has two digits for each of its eight bytes");

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/fp/tests.rs"]
mod tests;
