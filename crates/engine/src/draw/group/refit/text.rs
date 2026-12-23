/// Whether `text` holds `needle` in any case, without a copy.
pub(super) fn contains_ci(text: &str, needle: &str) -> bool {
    // A window of no length is a panic of `windows`: the empty word is in every text.
    needle.is_empty() || text.as_bytes().windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

/// Whether `formula` is `<of>*0.5`, the half the reader and `shape.group` give a local pin.
pub(super) fn is_half_of(formula: &str, of: &str) -> bool {
    let squeezed: String = formula.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    let of = of.to_ascii_lowercase();
    squeezed == format!("{of}*0.5") || squeezed == format!("0.5*{of}")
}
