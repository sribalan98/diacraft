use super::*;
use diacraft_doc::Kept;

/// A face called `name_u` that holds an `.odg` declaration named `declared` (`style:name`), as the `.odg` reader makes one.
fn declared_face(name_u: &str, declared: &str) -> FaceName {
    let mut face = FaceName { name_u: Arc::from(name_u), raw: RawAttrs::new(), ext: Ext::default() };
    face.ext.make_mut().odf = Kept { raw: RawAttrs::from_pairs([("style:name", declared)]), kept: Passthrough::new() };
    face
}

/// A face of the file's table: a name and nothing more, as the VSDX reader makes one.
fn plain_face(name_u: &str) -> FaceName {
    FaceName { name_u: Arc::from(name_u), raw: RawAttrs::new(), ext: Ext::default() }
}

fn document_of(faces: Vec<FaceName>) -> Document {
    let mut doc = Document::empty();
    doc.fonts = Arc::new(faces);
    doc
}

/// The `style:name` of the declaration each face of the table holds, in the table's order (`-` for none).
fn declarations(doc: &Document) -> Vec<String> {
    doc.fonts.iter().map(|f| f.ext.get().and_then(|d| d.odf.raw.get("style:name")).unwrap_or("-").to_owned()).collect()
}

/// Three declarations of one family, which a VSDX table names by the family: the faces an `.odg` vector declares.
fn model() -> Document {
    document_of(vec![
        declared_face("DejaVu Sans", "DV"),
        declared_face("Liberation Mono", "Mono"),
        declared_face("Liberation Mono", "Mono1"),
        declared_face("Liberation Mono", "Mono2"),
    ])
}

/// The table a VSDX file holds of the model's: the names of the faces and nothing of the `.odg`'s data.
fn file_table(doc: &Document) -> Document {
    document_of(doc.fonts.iter().map(|f| plain_face(&f.name_u)).collect())
}

#[test]
fn faces_of_one_name_are_each_put_on_a_face_of_their_own() {
    let model = model();
    let shell = document_shell(&model, &mut Sheets::default()).expect("the faces ride");
    let mut file = file_table(&model);
    assert_eq!(document_put(&mut file, &shell), 0);
    assert_eq!(
        declarations(&file),
        ["DV", "Mono", "Mono1", "Mono2"],
        "red on 1622f7c2: [\"DV\", \"Mono2\", \"-\", \"-\"], the last declaration on the first face"
    );
}

#[test]
fn a_face_goes_where_it_stood_though_the_faces_before_it_hold_nothing_that_rides() {
    // The second face of the name is a VSDX face of its own; only the first and the third ride.
    let model = document_of(vec![declared_face("Liberation Mono", "Mono"), plain_face("Liberation Mono"), declared_face("Liberation Mono", "Mono2")]);
    let shell = document_shell(&model, &mut Sheets::default()).expect("two faces ride");
    assert_eq!(shell.fonts.len(), 2);
    let mut file = file_table(&model);
    assert_eq!(document_put(&mut file, &shell), 0);
    assert_eq!(declarations(&file), ["Mono", "-", "Mono2"]);
}

#[test]
fn a_place_that_is_not_the_face_of_that_name_is_no_place() {
    // Each `at` points at a face of another name, past the table, or at text: the faces are put by name, in order.
    let model = model();
    let mut shell = document_shell(&model, &mut Sheets::default()).expect("the faces ride");
    for (face, at) in Arc::make_mut(&mut shell.fonts).iter_mut().zip(["2", "0", "99999999999999999999", "not a number"]) {
        face.raw = RawAttrs::from_pairs([(AT, at)]);
    }
    let mut file = file_table(&model);
    assert_eq!(document_put(&mut file, &shell), 0);
    assert_eq!(declarations(&file), ["DV", "Mono", "Mono1", "Mono2"]);
}

#[test]
fn two_shell_faces_never_take_one_face_and_the_faces_the_table_lacks_are_added_to_it() {
    // The file's table lost two of the three faces of the name (another program rewrote it): the first declaration goes on the face left, and the others are faces of the table again, at its end.
    let model = model();
    let shell = document_shell(&model, &mut Sheets::default()).expect("the faces ride");
    let mut file = document_of(vec![plain_face("DejaVu Sans"), plain_face("Liberation Mono")]);
    assert_eq!(document_put(&mut file, &shell), 0);
    assert_eq!(declarations(&file), ["DV", "Mono", "Mono1", "Mono2"], "no declaration is left out");
    assert_eq!(file.fonts.iter().map(|f| &*f.name_u).collect::<Vec<_>>(), ["DejaVu Sans", "Liberation Mono", "Liberation Mono", "Liberation Mono"]);
    // Two shell faces that name the same place: the second finds no face of the name left, and is added.
    let mut shell = document_shell(&model, &mut Sheets::default()).expect("the faces ride");
    for face in Arc::make_mut(&mut shell.fonts).iter_mut() {
        face.raw = RawAttrs::from_pairs([(AT, "1")]);
    }
    let mut file = document_of(vec![plain_face("DejaVu Sans"), plain_face("Liberation Mono")]);
    assert_eq!(document_put(&mut file, &shell), 0);
    assert_eq!(declarations(&file), ["DV", "Mono", "Mono1", "Mono2"]);
    // A face of a name the table has none of at all is added too.
    let mut file = document_of(vec![plain_face("Arial")]);
    assert_eq!(document_put(&mut file, &shell), 0);
    assert_eq!(declarations(&file), ["-", "DV", "Mono", "Mono1", "Mono2"]);
}

#[test]
fn a_face_that_carries_nothing_leaves_the_table_as_it_is() {
    let model = document_of(vec![plain_face("Arial"), plain_face("Arial")]);
    assert!(document_shell(&model, &mut Sheets::default()).is_none());
}
