use super::super::*;
use super::*;
use crate::write::splice::styles::newstyles::tests::*;

/// The links of the shapes whose parent a save wrote are read back from the file made, by the element the index the save made gives each shape: a shape that reads back
/// with the links the model has passes, and each way it does not fails alone (other links, a shape with no element in the index, a page the file does not read).
#[test]
fn the_links_of_a_shape_whose_parent_was_written_are_read_back_and_each_difference_fails_alone() {
    let limits = crate::Limits::default();
    let bytes = package_with(
        r#"<style:style style:name="Theme" style:family="graphic"/>"#,
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Theme"/>"#,
        r#"<draw:custom-shape draw:style-name="gr1" draw:name="s" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#,
    );
    let (read, report) = crate::read::read(&bytes, &limits).unwrap();
    let id = read.pages.get(0).and_then(|p| p.shapes.get(0)).map(|s| s.id).unwrap();
    let theme = u32::try_from(read.styles.len() - 1).unwrap();
    let on = |page: usize, id: u32, link: u32| Expect {
        plan: None,
        links: vec![(page, id, Links { line: Some(link), fill: Some(link), text: Some(link) })],
    };
    let run = |expect: &Expect<'_>| {
        let mut work = WriteWork::default();
        let done = check(&mut MadeFile::of(&bytes), &read, expect, &report.index, &limits, &mut work);
        (done, work)
    };
    let (done, work) = run(&on(0, id, theme));
    assert!(done.is_ok(), "the links the file gives are the model's: {done:?}");
    assert_eq!(work.read_back_bytes, bytes.len() as u64);
    let words = |expect: &Expect<'_>| match run(expect).0 {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("not a refused save: {other:?}"),
    };
    assert!(words(&on(0, id, 0)).contains("links the model has"), "other links than the file's");
    assert!(words(&on(0, id + 40, theme)).contains("has no element"), "a shape the index does not hold");
    assert!(words(&on(7, id, theme)).contains("is not read again"), "a page the file does not read");
}

/// The read back of the style sheets and of the shapes' parents reads the file made again when it is of the most the read back reads, and leaves one byte more
/// unchecked (a themed drawing writes a parent for every shape put on it, so this read is made on most saves of one).
#[test]
fn a_package_of_more_than_the_most_the_read_back_reads_is_not_read_again_for_its_style_sheets_or_parents_and_one_of_that_many_is() {
    let limits = crate::Limits::default();
    let links = vec![(0usize, 1u32, Links { line: Some(1), fill: Some(1), text: Some(1) })];
    let expect = Expect { plan: None, links };
    let doc = Document::empty();
    let mut work = WriteWork::default();
    assert!(
        check(
            &mut MadeFile::of(&vec![0u8; super::super::super::super::super::MOST_READ_BACK + 1]),
            &doc,
            &expect,
            &ShapeIndex::default(),
            &limits,
            &mut work
        )
        .is_ok()
    );
    assert_eq!(work.read_back_bytes, 0, "one byte more is not read");
    let mut work = WriteWork::default();
    let refused = check(
        &mut MadeFile::of(&vec![0u8; super::super::super::super::super::MOST_READ_BACK]),
        &doc,
        &expect,
        &ShapeIndex::default(),
        &limits,
        &mut work,
    );
    assert!(matches!(&refused, Err(WriteError::SelfCheck(words)) if words.contains("does not read again")), "{refused:?}");
    assert_eq!(work.read_back_bytes, super::super::super::super::super::MOST_READ_BACK as u64, "the most is read, and charged");
    // Nothing to check, nothing read, whatever the size.
    let mut work = WriteWork::default();
    assert!(check(&mut MadeFile::of(&[0u8; 8]), &doc, &Expect::default(), &ShapeIndex::default(), &limits, &mut work).is_ok());
    assert_eq!(work.read_back_bytes, 0);
}
