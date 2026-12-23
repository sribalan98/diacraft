use super::*;

use diacraft_doc::Document;
use diacraft_testkit::build::{DocBuilder, PageBuilder};

fn doc(names: &[&str]) -> Document {
    let mut builder = DocBuilder::new();
    for (at, name) in names.iter().enumerate() {
        let id = u32::try_from(at + 1).unwrap();
        builder = builder.page(id, PageBuilder::new().name(name));
    }
    builder.build()
}

fn page_ids(doc: &Document, written: &[u32]) -> PageIds {
    let written_pages: Vec<&diacraft_doc::Page> = doc.pages.iter().map(|page| &**page).filter(|page| written.contains(&page.id)).collect();
    page_ids_of(doc, &written_pages)
}

fn link(pages: &PageIds, sub_address: &str) -> Option<String> {
    page_link(sub_address, pages)
}

#[test]
fn a_page_name_with_a_slash_in_it_links_to_that_page() {
    let doc = doc(&["A/B", "Other"]);
    let pages = page_ids(&doc, &[1, 2]);
    assert_eq!(link(&pages, "A/B").as_deref(), Some("data:page/id,p1"));
    assert_eq!(link(&pages, "A/B/Sheet.1").as_deref(), Some("data:page/id,p1"));
}

#[test]
fn a_page_name_before_a_slash_links_to_that_page() {
    let doc = doc(&["Detail"]);
    let pages = page_ids(&doc, &[1]);
    assert_eq!(link(&pages, "Detail/Sheet.1").as_deref(), Some("data:page/id,p1"));
}

#[test]
fn of_two_pages_with_one_name_the_first_is_the_one_named() {
    let doc = doc(&["Same", "Same"]);
    let both = page_ids(&doc, &[1, 2]);
    assert_eq!(link(&both, "Same").as_deref(), Some("data:page/id,p1"));
    let second_only = page_ids(&doc, &[2]);
    assert_eq!(link(&second_only, "Same"), None);
}

#[test]
fn a_page_that_is_not_written_gives_no_link_and_the_search_goes_no_further() {
    let doc = doc(&["Hidden", "Hidden/Shown", "Shown"]);
    let pages = page_ids(&doc, &[2, 3]);
    assert_eq!(link(&pages, "Hidden"), None);
    assert_eq!(link(&pages, "Hidden/Shown/Shape"), None);
    assert_eq!(link(&pages, "Shown").as_deref(), Some("data:page/id,p3"));
}

#[test]
fn a_page_link_reads_no_page_once_the_written_ids_are_made() {
    let mut builder = DocBuilder::new();
    for id in 1..=64 {
        builder = builder.page(id, PageBuilder::new());
    }
    let doc = builder.page(65, PageBuilder::new().name("Target")).build();
    let pages = page_ids(&doc, &[65]);
    let sub_address = format!("{}/Target", (0..64).map(|at| format!("x{at}")).collect::<Vec<_>>().join("/"));
    diacraft_doc::work::reset();
    let before = diacraft_doc::work::list_reads();
    assert_eq!(link(&pages, &sub_address), None);
    let reads = diacraft_doc::work::list_reads().saturating_sub(before);
    assert_eq!(reads, 0, "{reads} pages read for one link");
}
