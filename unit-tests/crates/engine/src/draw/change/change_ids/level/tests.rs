use super::super::renamed_refs;
use super::super::tests::{level, names};
use super::name_text;

#[test]
fn a_reference_by_the_old_name_names_the_new_one_and_nothing_else_is_touched() {
    let reached = level(&[("Rectangle", 3, "Ellipse", 9), ("Box", 5, "Box", 5), ("Process.4", 4, "My Ellipse", 10)]);
    let pages = names(&[(1, "Page-1", Some("Page-1")), (2, "Two", Some("Page-2"))]);
    let on = |src: &str| renamed_refs(src, 1, &pages, Some(&reached), Some(&reached));
    assert_eq!(on("Rectangle!Width*2").as_deref(), Some("Ellipse!Width*2"));
    assert_eq!(on("'Rectangle'!Width+Rectangle!Height").as_deref(), Some("Ellipse!Width+Ellipse!Height"));
    assert_eq!(on("Process.4!PinX").as_deref(), Some("'My Ellipse'!PinX"), "a name that is no plain word is quoted");
    assert_eq!(on("Box!Width"), None, "a name that stays");
    assert_eq!(on("Diamond!Width+Width"), None);
    assert_eq!(on("\"Rectangle!Width\"&Width"), None, "text in a string");
    assert_eq!(on("Pages[Page-1]!Rectangle!Width").as_deref(), Some("Pages[Page-1]!Ellipse!Width"), "its own page by name");
    assert_eq!(
        on("pages['Page-1']!'Rectangle'!Width+Pages[Page-1]!Process.4!PinX*Rectangle!Height").as_deref(),
        Some("pages['Page-1']!Ellipse!Width+Pages[Page-1]!'My Ellipse'!PinX*Ellipse!Height")
    );
    assert_eq!(on("Pages[Two]!Rectangle!Width"), None, "another page's shape of that name");
    assert_eq!(on("Pages[Page-1]!Diamond!Width"), None);
    // A name of the page's top level is looked for in `top` alone, a bare name in `peers` alone.
    let top_only = renamed_refs("Rectangle!Width+Pages[Page-1]!Rectangle!Width", 1, &pages, None, Some(&reached));
    assert_eq!(top_only.as_deref(), Some("Rectangle!Width+Pages[Page-1]!Ellipse!Width"));
    assert_eq!(on("Sheet.3!Width"), None);
    assert_eq!(on("Rectangle!Width+("), None, "a formula that does not parse is left");
    // A name is written as it is where it reads back: a plain word, or a plain word, a point and digits (the whole name is read first), else in quotes; `Sheet.<ID>` for
    // the words that mean something else, and for `Sheet.<number>`, which reads the shape of that `ID`.
    assert_eq!(
        [
            ("Ellipse.5", 5),
            ("Ellipse.5", 7),
            ("it's", 1),
            ("5a", 1),
            ("A.B", 1),
            ("Door", 7),
            ("Sheet.3", 7),
            ("sheet.7", 7),
            ("ThePage", 4),
            ("Styles.2", 4)
        ]
        .map(|(name, id)| name_text(name, id)),
        ["Ellipse.5", "Ellipse.5", "'it''s'", "'5a'", "'A.B'", "Door", "Sheet.7", "Sheet.7", "Sheet.4", "Styles.2"]
    );
}

#[test]
fn a_call_that_names_a_shape_by_its_old_name_names_the_new_one() {
    let reached = level(&[("Rectangle", 3, "Ellipse", 9)]);
    let pages = names(&[(1, "Page-1", Some("Page-1"))]);
    let on = |src: &str| renamed_refs(src, 1, &pages, Some(&reached), Some(&reached));
    assert_eq!(on("LEN(Rectangle!SHAPETEXT(TheText))+Rectangle !Width").as_deref(), Some("LEN(Ellipse!SHAPETEXT(TheText))+Ellipse !Width"));
    assert_eq!(on("DEPENDSON(1,Pages[Page-1]!Rectangle!SheetRef())").as_deref(), Some("DEPENDSON(1,Pages[Page-1]!Ellipse!SheetRef())"));
}
