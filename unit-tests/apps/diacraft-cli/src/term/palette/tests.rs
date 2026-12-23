use anstyle::Style;

use super::super::paint;
use super::Palette;

#[test]
fn paint_wraps_the_text_in_its_style_only_when_asked() {
    assert_eq!(paint(false, Palette::ERROR, "failed"), "failed");
    let painted = paint(true, Palette::ERROR, "failed");
    assert!(painted.starts_with('\u{1b}') && painted.contains("failed") && painted.ends_with("\u{1b}[0m"), "{painted:?}");
    assert_eq!(paint(true, Style::new(), "plain"), "plain", "no style, no codes");
}
