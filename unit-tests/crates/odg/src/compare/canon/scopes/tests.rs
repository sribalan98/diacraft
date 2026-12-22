use super::super::*;

#[test]
fn a_prefix_means_what_the_nearest_binding_says() {
    let mut scopes = Scopes::default();
    let outer = El {
        name: "a".to_owned(),
        attrs: vec![("xmlns:p".to_owned(), OFFICE.to_owned()), ("xmlns".to_owned(), STYLE.to_owned())],
        children: Vec::new(),
    };
    let inner = El { name: "b".to_owned(), attrs: vec![("xmlns:p".to_owned(), DRAW.to_owned())], children: Vec::new() };
    let a = scopes.enter(&outer);
    assert_eq!(scopes.element("p:x"), (OFFICE, "x"));
    assert_eq!(scopes.element("x"), (STYLE, "x"));
    assert_eq!(scopes.attribute("x"), ("", "x"));
    let b = scopes.enter(&inner);
    assert_eq!(scopes.element("p:x"), (DRAW, "x"));
    scopes.leave(b);
    assert_eq!(scopes.element("p:x"), (OFFICE, "x"));
    scopes.leave(a);
    assert_eq!(scopes.element("p:x"), ("", "x"));
}

#[test]
fn a_binding_to_a_namespace_nothing_here_tells_names_by_is_not_kept_unless_it_shadows_one_that_is() {
    let mut scopes = Scopes::default();
    let many: Vec<(String, String)> = (0..1_000).map(|i| (format!("xmlns:p{i}"), format!("urn:p{i}"))).collect();
    let root = El { name: "r".to_owned(), attrs: [many, vec![("xmlns:d".to_owned(), DRAW.to_owned())]].concat(), children: Vec::new() };
    let pushed = scopes.enter(&root);
    assert_eq!(pushed, ["d"], "only the one that matters is kept");
    assert_eq!(scopes.element("p7:x"), ("", "x"), "a name in another namespace reads as one in none");
    assert_eq!(scopes.element("d:x"), (DRAW, "x"));
    // `d` rebound to a namespace that is of no use still shadows the drawing's, and is left again.
    let shadow = El { name: "s".to_owned(), attrs: vec![("xmlns:d".to_owned(), "urn:other".to_owned())], children: Vec::new() };
    let inner = scopes.enter(&shadow);
    assert_eq!(scopes.element("d:x"), ("urn:other", "x"));
    scopes.leave(inner);
    assert_eq!(scopes.element("d:x"), (DRAW, "x"));
    scopes.leave(pushed);
    assert_eq!(scopes.element("d:x"), ("", "x"));
}
