use super::*;

#[test]
fn a_tag_inside_a_code_span_stays() {
    assert_eq!(clean("See `Vec<T>` here."), "See Vec<T> here.");
    assert_eq!(clean_keeping_code("See `Vec<T>` here."), "See `Vec<T>` here.");
    assert_eq!(clean("Run `<svg>` here."), "Run <svg> here.");
    assert_eq!(clean_keeping_code("Run `<svg>` here."), "Run `<svg>` here.");
}

#[test]
fn an_image_inside_a_code_span_stays() {
    assert_eq!(clean("See `![alt](image.png)` here."), "See ![alt](image.png) here.");
    assert_eq!(clean_keeping_code("See `![alt](image.png)` here."), "See `![alt](image.png)` here.");
}

#[test]
fn a_link_inside_a_code_span_stays() {
    assert_eq!(clean("See `[label](page.md)` here."), "See [label](page.md) here.");
    assert_eq!(clean("See `[label][name]` here."), "See [label][name] here.");
    assert_eq!(clean_keeping_code("See `[label](page.md)` here."), "See `[label](page.md)` here.");
}

#[test]
fn an_image_or_link_around_a_code_span_keeps_its_label() {
    assert_eq!(clean("[`code`](page.md)"), "code");
    assert_eq!(clean("![`code`](image.png)"), "");
    assert_eq!(clean("**`code`**"), "code");
}
