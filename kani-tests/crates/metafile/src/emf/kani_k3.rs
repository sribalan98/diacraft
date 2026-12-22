//! No Kani proof of the EMF reader's text advances: the law of `merge_pairs` is out of Kani's reach.
//!
//! The law (the advances of the characters of an `EMR_EXTTEXTOUTW` string: nothing read past either list, one advance per character, a
//! surrogate pair's two advances added into one) runs CBMC out of its 20 GB over every list of up to four code units and four advances, and
//! over every list of three; the `f64` sum of the two advances of a pair is the large part (the same shape without a sum,
//! `plus::merge_positions`, proves in under a minute). An integer form of the advances would bring the law within reach.
