//! `aliases`: the id of a topic merged into another still finds that other one.

use diacraft_help::{Bundle, Code, Parts, from_parts};

/// A topic file with `header` lines after its keywords.
fn topic(id: &str, header: &str) -> String {
    format!("---\nid: {id}\ntitle: Title of {id}\nsummary: About {id}.\nkeywords: {id}\nsite: no\n{header}---\n## Part {{#part}}\n\nText.\n")
}

fn read(topics: &[(&str, &str)], catalogs: &[(&str, &str, &str)]) -> Bundle {
    let named: Vec<(String, &str)> = topics.iter().map(|(id, text)| (format!("{id}.md"), *text)).collect();
    let named: Vec<(&str, &str)> = named.iter().map(|(file, text)| (file.as_str(), *text)).collect();
    from_parts(&Parts { topics: &named, tips: "", map: "", sections: "", catalogs })
}

fn codes(bundle: &Bundle) -> Vec<(&str, Code, &str)> {
    bundle.problems().iter().map(|(file, p)| (file.as_str(), p.code, p.detail.as_str())).collect()
}

#[test]
fn an_alias_finds_the_topic_that_lists_it_and_is_no_topic_of_its_own() {
    let b = topic("b", "aliases: a, old-guide=guides/old-guide\n");
    let bundle = read(&[("b", &b)], &[]);
    assert_eq!(codes(&bundle), []);
    for id in ["b", "a", "old-guide"] {
        assert_eq!(bundle.topic(id).map(|t| t.header.id.as_str()), Some("b"), "{id}");
    }
    assert!(bundle.topic("c").is_none());
    assert_eq!(bundle.ids(), ["b"], "an alias is listed nowhere as a topic");
}

#[test]
fn an_alias_is_translated_with_the_catalog_of_the_topic_it_names() {
    let b = topic("b", "aliases: a\n");
    let bundle = read(&[("b", &b)], &[("de", "b", "title\tTitle of b\tTitel\n")]);
    assert_eq!(bundle.translated("a", "de").map(|t| t.header.title), Some("Titel".to_owned()));
    assert!(bundle.catalog("de", "a").is_some());
}

#[test]
fn a_topics_own_id_wins_over_an_alias_of_it_and_a_second_claim_of_an_alias_is_left_out() {
    let a = topic("a", "");
    let b = topic("b", "aliases: a, gone\n");
    let c = topic("c", "aliases: gone, keyboard-shortcuts\n");
    let bundle = read(&[("a", &a), ("b", &b), ("c", &c)], &[]);
    assert_eq!(bundle.topic("a").map(|t| t.header.id.as_str()), Some("a"));
    assert_eq!(bundle.topic("gone").map(|t| t.header.id.as_str()), Some("b"));
    assert!(bundle.topic("keyboard-shortcuts").is_none(), "a topic the program makes is its own");
    assert_eq!(
        codes(&bundle),
        [("b.md", Code::AliasTaken, "a"), ("c.md", Code::AliasRepeated, "gone"), ("c.md", Code::AliasTaken, "keyboard-shortcuts")]
    );
}
