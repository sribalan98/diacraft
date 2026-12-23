use diacraft_container::xml::parse;

use super::space::MODEL;
use super::survey::INSTANCE;
use super::*;
use crate::error::{Error, ErrorKind};
use crate::limits::MAX_DECLARATIONS;

fn survey(text: &str) -> (Result<(), Error>, u64, Vec<String>) {
    let root = parse(text.as_bytes()).unwrap();
    let mut survey = Survey::default();
    let walked = survey.walk(&root);
    (walked, survey.names.steps, survey.foreign.iter().map(|uri| (*uri).to_owned()).collect())
}

#[test]
fn a_prefix_declared_nowhere_is_malformed_wherever_it_stands() {
    for text in ["<a><b:c/></a>", "<a b:c=\"1\"/>", "<a><d xmlns:b=\"u\"/><b:c/></a>"] {
        let error = survey(text).0.unwrap_err();
        assert!(error.kind == ErrorKind::NotXml && error.words.contains("`b`"), "{text}: {error}");
    }
    assert!(survey("<a xml:lang=\"en\" xmlns:b=\"u\"><b:c b:d=\"1\"/></a>").0.is_ok());
}

#[test]
fn each_foreign_namespace_that_is_used_is_met_once() {
    let text = format!(
        r#"<a xmlns="{MODEL}" xmlns:v="urn:vendor" xmlns:w="urn:unused" xmlns:xsi="{INSTANCE}" xsi:type="t"><b v:c="1"/><v:d/><e xmlns="urn:other"/></a>"#
    );
    assert_eq!(survey(&text).2, ["urn:vendor", "urn:other"]);
}

#[test]
fn an_element_declares_at_most_sixty_four_namespaces() {
    let element = |count: usize| format!("<a{}/>", (0..count).map(|at| format!(" xmlns:n{at}=\"u{at}\"")).collect::<String>());
    assert!(survey(&element(64)).0.is_ok());
    let error = survey(&element(65)).0.unwrap_err();
    assert!(error.kind == ErrorKind::TooLarge && error.words.contains("64 namespaces"), "{error}");
}

#[test]
fn the_file_declares_at_most_so_many_namespaces() {
    let text = |count: usize| format!("<a>{}</a>", "<b xmlns:n=\"u\"/>".repeat(count));
    assert!(survey(&text(MAX_DECLARATIONS)).0.is_ok());
    assert!(survey(&text(MAX_DECLARATIONS + 1)).0.unwrap_err().words.contains("namespaces"));
}

/// A look-up costs the same however many declarations are in scope: 64 on each of 60 elements round 5,000 that use the outermost one.
#[test]
fn many_declarations_in_scope_cost_a_look_up_one_step() {
    let open = |depth: usize| format!("<a{}>", (0..64).map(|at| format!(" xmlns:n{depth}x{at}=\"u\"")).collect::<String>());
    let text = format!("{}{}{}", (0..60).map(open).collect::<String>(), "<n0x0:b n0x0:c=\"1\"/>".repeat(5_000), "</a>".repeat(60));
    let (walked, steps, _) = survey(&text);
    walked.unwrap();
    // One for each declaration, one for each element and one for each attribute with a prefix.
    assert_eq!(steps, 60 * 64 + 60 + 2 * 5_000);
}
