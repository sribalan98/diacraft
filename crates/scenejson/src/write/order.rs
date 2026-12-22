//! The order keys of a scene's elements: texts that rise in plain character order, as the source editor's `index` does.

const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
/// How many keys have one digit, and how many have one or two, or up to three.
const ONE: usize = 62;
const TWO: usize = ONE + 62 * 62;
const THREE: usize = TWO + 62 * 62 * 62;

/// The letters of key `n`, with `\0` where there is none: the length of its digits, `a`, `b` or `c`, then one, two or three of them. `None` past the last key of three digits.
pub(super) fn letters(n: usize) -> Option<[u8; 4]> {
    let digit = |n: usize| DIGITS.get(n % 62).copied().unwrap_or(b'0');
    if n < ONE {
        Some([b'a', digit(n), 0, 0])
    } else if n < TWO {
        let n = n - ONE;
        Some([b'b', digit(n / 62), digit(n), 0])
    } else if n < THREE {
        let n = n - TWO;
        Some([b'c', digit(n / (62 * 62)), digit(n / 62), digit(n)])
    } else {
        None
    }
}

/// The `index` of element `n` of a scene, counted from 0.
pub(super) fn key(n: usize) -> Option<String> {
    Some(letters(n)?.into_iter().filter(|letter| *letter != 0).map(char::from).collect())
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/scenejson/src/write/order/kani_proofs.rs"]
mod kani_proofs;
