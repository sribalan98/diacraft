use diacraft_doc::{PartRole, Passthrough, Placed, RawAttrs, RawElement, RawNode};

use super::super::tests::{chain, group, list_of};
use super::*;

const BOTH: Options = Options { drop_macros: true, drop_objects: true };

fn part(format: Format, name: &str, role: PartRole, bytes: &[u8]) -> Arc<Part> {
    Arc::new(Part {
        format,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(bytes),
    })
}

fn holding(parts: Vec<Arc<Part>>) -> Document {
    let mut doc = Document::empty();
    doc.parts = SharedVec::from_vec(parts);
    doc
}

fn names(doc: &Document) -> Vec<String> {
    doc.parts.iter().map(|p| p.name.to_string()).collect()
}

#[test]
fn the_union_of_two_asks_leaves_out_what_either_asks_and_nothing_is_asked_by_default() {
    let macros = Options { drop_macros: true, drop_objects: false };
    let objects = Options { drop_macros: false, drop_objects: true };
    assert_eq!(macros.union(objects), BOTH);
    assert_eq!(macros.union(macros), macros);
    assert_eq!(Options::default().union(Options::default()), Options::default());
    assert!(Options::default().is_empty() && !macros.is_empty() && !objects.is_empty() && !BOTH.is_empty());
}

#[test]
fn given_takes_the_macro_parts_out_only_for_a_type_that_cannot_hold_them_and_returns_the_drawing_as_it_is_when_it_has_none() {
    let doc = holding(vec![
        part(Format::Odf, "Basic/Standard/Module1.xml", PartRole::MacroProject, b"m"),
        part(Format::Vsdx, "/visio/vbaProject.bin", PartRole::MacroProject, b"v"),
        part(Format::Odf, "Pictures/a.png", PartRole::Other, b"p"),
    ]);
    let (kept, _) = given(&doc, BOTH, false).unwrap();
    assert_eq!(names(&kept).len(), 3, "a type that holds macros keeps them");
    assert!(matches!(kept, Cow::Borrowed(_)), "and the drawing is given as it is");
    let (gone, left) = given(&doc, BOTH, true).unwrap();
    assert_eq!(names(&gone), ["Pictures/a.png"], "a macro-free type is given none of them");
    assert_eq!(left, Left::default(), "no shape showed an object");
    let none = holding(vec![part(Format::Odf, "Pictures/a.png", PartRole::Other, b"p")]);
    assert!(matches!(given(&none, BOTH, true).unwrap().0, Cow::Borrowed(_)), "a drawing with no macro part is given as it is");
}

#[test]
fn restore_puts_back_the_macro_and_object_parts_the_file_lacks_and_no_other_part() {
    let original = holding(vec![
        part(Format::Odf, "Basic/Standard/Module1.xml", PartRole::MacroProject, b"m"),
        part(Format::Odf, "Object 1", PartRole::Other, b"o"),
        part(Format::Vsdx, "/visio/media/image1.png", PartRole::Other, b"i"),
    ]);
    let back = holding(vec![part(Format::Vsdx, "/visio/solutions/solutions.xml", PartRole::Other, b"s")]);
    let kept = restore(back, &original, Left::default(), &[]).unwrap();
    assert_eq!(
        names(&kept),
        ["/visio/solutions/solutions.xml", "Basic/Standard/Module1.xml", "Object 1"],
        "what the file lacks and was left out comes back after the file's"
    );
}

#[test]
fn restore_keeps_the_drawing_as_it_is_when_a_shape_that_was_left_out_is_not_in_the_file() {
    let original = holding(Vec::new());
    let back = holding(Vec::new());
    let left = Left { shapes: 1, parts: 0 };
    assert!(restore(back, &original, left, &[]).is_none(), "one shape was left out and none was found to put back");
}

/// **A list a Save As rebuilds keeps its shapes one for one**: the unknown nodes among the shapes of a page and of a group are counted by the shapes before them, and a
/// rebuild that gives each shape back as itself or as the shape it was, in its place, leaves every count right. The rebuild is held to that here: no shape comes or goes, whichever
/// shapes it changes, and the nodes it does not touch are the very nodes.
#[test]
fn a_rebuilt_list_holds_the_same_shapes_in_the_same_places_so_the_nodes_among_them_stay_after_the_shapes_they_followed() {
    use diacraft_doc::Kept;

    use super::super::hold::rewrite_shapes;

    let held = |after: &[u32]| {
        Passthrough::from_nodes(after.iter().map(|a| Placed { after: *a, node: RawNode::Comment(Arc::from(format!("after {a}"))) }).collect())
    };
    let mut group = Shape::new(3);
    for id in [31, 32, 33] {
        group.children.push(Arc::new(Shape::new(id)));
    }
    group.ext.make_mut().vsdx.0.push((Arc::from("Shapes"), Kept { kept: held(&[0, 1, 3]), ..Kept::default() }));
    let mut page = Page::new(1, "Page-1");
    for shape in [Shape::new(1), Shape::new(2), group, Shape::new(4), Shape::new(5)] {
        page.shapes.push(Arc::new(shape));
    }
    page.ext.make_mut().vsdx.0.push((Arc::from("Shapes"), Kept { kept: held(&[0, 2, 5]), ..Kept::default() }));
    let mut doc = Document::new_blank();
    doc.pages.set(0, Arc::new(page)).unwrap();
    // The change replaces shapes 2 and 4 and the second member of the group, and leaves the rest as they are.
    let mut steps = 0u64;
    let mut change = |shape: &Shape| matches!(shape.id, 2 | 4 | 32).then(|| Shape { name: Some(Arc::from("changed")), ..Shape::clone(shape) });
    let rebuilt = rewrite_shapes(&doc, true, &mut change, &mut steps).unwrap().expect("shapes were changed");
    let ids = |list: &ShapeList| list.iter().map(|s| s.id).collect::<Vec<_>>();
    let (before, after) = (doc.pages.get(0).unwrap(), rebuilt.pages.get(0).unwrap());
    assert_eq!(ids(&after.shapes), ids(&before.shapes), "no shape comes or goes");
    assert_eq!(after.shapes.get(1).unwrap().name.as_deref(), Some("changed"));
    let (was, now) = (before.shapes.get(2).unwrap(), after.shapes.get(2).unwrap());
    assert_eq!(ids(&now.children), ids(&was.children), "nor a member of a group");
    assert_eq!(now.children.get(1).unwrap().name.as_deref(), Some("changed"));
    assert_eq!(after.ext, before.ext, "the nodes among the shapes of the page are the very nodes");
    assert_eq!(now.ext, was.ext, "and those among the members of the group");
}

#[test]
fn keep_parts_puts_back_only_what_the_asked_options_left_out_and_the_file_lacks() {
    let before = SharedVec::from_vec(vec![
        part(Format::Vsdx, "/visio/vbaProject.bin", PartRole::MacroProject, b"v"),
        part(Format::Vsdx, "/visio/embeddings/oleObject1.bin", PartRole::Embedding, b"o"),
        part(Format::Vsdx, "/visio/media/image1.png", PartRole::Other, b"i"),
    ]);
    let file = || holding(vec![part(Format::Odf, "Thumbnails/thumbnail.png", PartRole::Thumbnail, b"t")]);
    let mut macros = file();
    keep_parts(&mut macros, &before, Options { drop_macros: true, drop_objects: false });
    assert_eq!(names(&macros), ["Thumbnails/thumbnail.png", "/visio/vbaProject.bin"]);
    let mut objects = file();
    keep_parts(&mut objects, &before, Options { drop_macros: false, drop_objects: true });
    assert_eq!(names(&objects), ["Thumbnails/thumbnail.png", "/visio/embeddings/oleObject1.bin"]);
    let mut nothing = file();
    keep_parts(&mut nothing, &before, Options::default());
    assert_eq!(names(&nothing), ["Thumbnails/thumbnail.png"], "what was not asked for is the file's to say");
    let mut held = holding(vec![part(Format::Vsdx, "/visio/vbaProject.bin", PartRole::MacroProject, b"v")]);
    keep_parts(&mut held, &before, BOTH);
    assert_eq!(names(&held), ["/visio/vbaProject.bin", "/visio/embeddings/oleObject1.bin"], "a part the file has is not put back twice");
}

#[test]
fn an_odg_save_as_has_something_to_leave_out_only_of_another_formats_macro_project_or_objects() {
    let odf = holding(vec![
        part(Format::Odf, "Basic/Standard/Module1.xml", PartRole::MacroProject, b"m"),
        part(Format::Odf, "Object 1", PartRole::Other, b"o"),
    ]);
    assert!(!odg_leaves_out(&odf, BOTH).unwrap(), "an .odg's own macro project and objects stay in an .odg");
    let riding = holding(vec![part(Format::Vsdx, "/visio/vbaProject.bin", PartRole::MacroProject, b"v")]);
    assert!(odg_leaves_out(&riding, Options { drop_macros: true, drop_objects: false }).unwrap());
    assert!(!odg_leaves_out(&riding, Options { drop_macros: false, drop_objects: true }).unwrap(), "no object asked out, and none held");
    let embedding = holding(vec![part(Format::Vsdx, "/visio/embeddings/oleObject1.bin", PartRole::Embedding, b"o")]);
    assert!(odg_leaves_out(&embedding, Options { drop_macros: false, drop_objects: true }).unwrap());
    assert!(!odg_leaves_out(&embedding, Options::default()).unwrap(), "nothing asked, nothing to leave out");
}

/// A frame of an `.odg` that holds an object, with `ID` `id`.
fn odf_object(id: u32) -> Shape {
    let mut shape = Shape::new(id);
    let object = RawElement { name: Arc::from("draw:object"), attrs: RawAttrs::new(), children: Vec::new() };
    shape.ext.make_mut().odf.kept.kept = Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Element(object) }]);
    shape
}

#[test]
fn frames_of_finds_the_objects_at_any_depth_and_counts_a_step_for_every_shape() {
    let list = list_of(vec![odf_object(1), group(2, vec![Shape::new(3), odf_object(4)]), Shape::new(5)]);
    let mut steps = 10;
    let mut found: Vec<u32> = frames_of(&list, &mut steps).unwrap().into_keys().collect();
    found.sort_unstable();
    assert_eq!((found, steps), (vec![1, 4], 15));
}

#[test]
fn frames_of_takes_the_shapes_in_document_order_and_counts_a_step_before_it_refuses_it() {
    // The group holds object 7 and two shapes, and another object 7 stands after it: the second one is the fifth shape in document order.
    let list = list_of(vec![group(1, vec![odf_object(7), Shape::new(2), Shape::new(3)]), odf_object(7), Shape::new(4)]);
    let mut steps = MAX_STEPS - 4;
    assert_eq!(frames_of(&list, &mut steps).err(), Some(TOO_BIG), "four steps are left, and the second object is past them");
    assert_eq!(steps, MAX_STEPS + 1);
    let mut steps = MAX_STEPS - 5;
    assert_eq!(frames_of(&list, &mut steps).err(), Some("two shapes of a page have one ID"));
}

#[test]
fn frames_of_refuses_a_group_past_the_depth_of_the_model_at_the_deepest_shape_it_allows() {
    let most = u32::try_from(MAX_SHAPE_DEPTH).unwrap();
    let mut steps = 0;
    assert!(frames_of(&list_of(vec![chain(most)]), &mut steps).unwrap().is_empty());
    let mut steps = 0;
    assert_eq!(frames_of(&list_of(vec![chain(most + 1)]), &mut steps).err(), Some(TOO_BIG));
    assert_eq!(steps, u64::from(most), "the group at the deepest level is counted, its member is not");
}
