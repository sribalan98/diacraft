//! No Kani proof of [`as_version_1_0`](super::as_version_1_0): it is past Kani's reach on texts about as long as DiaCraft's namespace (25, 26
//! and 28 bytes). With every byte free, the check of the text's UTF-8 runs past 600 s, ASCII or not; with only the first byte and the last two
//! free, and the text built around them as a `String`, CBMC runs out of memory.
