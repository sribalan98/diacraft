//! The digest the file's fingerprints are made with (`docs/diacraft-format.md` 3.17): the model's, FNV-1a over 64 bits fed whole fields. It is written
//! by hand, so that a fingerprint means the same in every build: `std`'s hashers promise no algorithm.

pub(crate) use diacraft_doc::stamp::Digest;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/digest/tests.rs"]
mod tests;
