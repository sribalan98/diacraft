use super::*;

const PAGE: &str = "# Title\n\n<!-- generated: list -->\nold\n<!-- end generated -->\n\nby hand\n";

#[test]
fn only_what_stands_between_the_two_comments_changes() {
    assert_eq!(replace(PAGE, "list", "\nnew\n"), Ok("# Title\n\n<!-- generated: list -->\nnew\n<!-- end generated -->\n\nby hand\n".into()));
    let line = "- [The list](x.md): <!-- generated: count -->1 stencil<!-- end generated -->. More.\n";
    assert_eq!(
        replace(line, "count", "2 stencils"),
        Ok("- [The list](x.md): <!-- generated: count -->2 stencils<!-- end generated -->. More.\n".into())
    );
    assert_eq!(replace(PAGE, "list", "\nold\n"), Ok(PAGE.into()), "the same content changes nothing");
}

#[test]
fn a_block_that_is_missing_twice_or_not_ended_is_refused_in_words() {
    for (text, said) in [
        (PAGE.replace("generated: list", "generated: other"), "there is no `<!-- generated: list -->`"),
        (format!("{PAGE}<!-- generated: list -->x<!-- end generated -->\n"), "is there twice"),
        (PAGE.replace("<!-- end generated -->", ""), "no `<!-- end generated -->` follows"),
        ("<!-- end generated -->\n<!-- generated: list -->\nno end\n".to_owned(), "no `<!-- end generated -->` follows"),
        ("<!-- generated: list -->\n<!-- generated: count -->x<!-- end generated -->\n".to_owned(), "is not ended before the next block opens"),
    ] {
        let why = replace(&text, "list", "new").unwrap_err();
        assert!(why.contains(said), "{text:?}: {why}");
    }
}
