//! Kani and a redraw's ids and pins. **Not proved here:**
//!
//! * that pins DiaCraft writes for a member of a shape are told from others (`written_by_us`), and that no pair of texts panics. With `std::fmt::format` put out of
//!   the way by a stand-in giving the two prefixes `format!` makes for one shape, pins picked from lists of four ran past 600 s, and an item's pins and a border's
//!   apart, over lists of three, also did: the needle searches of `contains` and `ends_with` over texts picked symbolically are the cost. Every operation it does
//!   (`starts_with`, `contains`, `ends_with`, `format!` of a `u32`) is total, so it cannot panic;
//! * `Ids::take` (ids given once, none past `u32::MAX`). An `Ids` holds the field suffixes in a `HashSet`, and making one draws its random keys by
//!   a system call, which Kani does not model: a harness fails at once. `take` is two `checked_add`s on a `u32` and keeps `next` when it refuses, as reading it
//!   shows.
