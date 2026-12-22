use super::super::*;
use super::*;
use crate::write::splice::styles::markers::tests::*;

#[test]
fn the_read_back_of_the_markers_written_refuses_what_is_not_as_written() {
    let four: BTreeSet<Def> = [def(4, 0)].into_iter().collect();
    let a = art(key(4, 0), &mut 0).unwrap();
    let ok = element(key(4, 0), &a, "draw", "svg", "");
    let none = BTreeSet::new();
    let run = |inner: &str, needs: &BTreeSet<Def>, wrote: &BTreeSet<Def>, removed: &BTreeSet<Def>| {
        check(&styles_with(inner), needs, wrote, removed, &Limits::default(), &mut WriteWork::default())
    };
    assert!(run(&ok, &four, &four, &none).is_ok(), "the marker as written");
    assert!(run("", &none, &none, &none).is_ok(), "nothing asked for");
    let why = |r: Result<(), WriteError>| match r {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("expected a refusal of the check: {other:?}"),
    };
    assert!(why(run("", &four, &four, &none)).contains("not in office:styles"));
    assert!(why(run("", &four, &none, &none)).contains("not in office:styles"), "one the file held is there too");
    assert!(why(run(&ok.replace("L 2000 2000", "L 1000 1000"), &four, &four, &none)).contains("does not draw the form"), "another path");
    assert!(why(run(&ok.replace("0 0 2000 2000", "0 0 20 20"), &four, &four, &none)).contains("does not draw the form"), "another box");
    assert!(why(run(&format!("{ok}{ok}"), &four, &four, &none)).contains("twice"));
    // A marker the file already held is DiaCraft's by its name, and used as it is: another path, another box, a twin.
    assert!(run(&ok.replace("L 2000 2000", "L 1000 1000"), &four, &none, &none).is_ok(), "another path, held");
    assert!(run(&ok.replace("0 0 2000 2000", "0 0 20 20"), &four, &none, &none).is_ok(), "another box, held");
    assert!(run(&format!("{ok}{ok}"), &four, &none, &none).is_ok(), "a twin, held");
    // A marker of another name is not DiaCraft's, and one of another number or band is not the one asked for.
    let other = element(key(13, 0), &art(key(13, 0), &mut 0).unwrap(), "draw", "svg", "");
    assert!(why(run(&other, &four, &four, &none)).contains("not in office:styles"));
    assert!(run(&format!("{ok}{other}"), &four, &four, &none).is_ok(), "a marker beside it that was not asked for is none of the check's");
    let banded: BTreeSet<Def> = [def(16, 23)].into_iter().collect();
    let one = element(key(16, 23), &art(key(16, 23), &mut 0).unwrap(), "draw", "svg", "");
    let other_band = element(key(16, 44), &art(key(16, 44), &mut 0).unwrap(), "draw", "svg", "");
    assert!(run(&one, &banded, &banded, &none).is_ok());
    assert!(why(run(&other_band, &banded, &banded, &none)).contains("not in office:styles"), "another band class is another marker");
    // Only the box or only the path being right is not enough.
    assert!(run(&ok.replace("0 0 2000 2000", "0 0 2000 3000"), &four, &four, &none).is_err());
    // A marker the save took out is gone: one still there is refused, and one that is asked for again is left to the other rule.
    let gone: BTreeSet<Def> = [def(13, 0)].into_iter().collect();
    assert!(run(&ok, &none, &none, &gone).is_ok(), "13 is not there");
    assert!(why(run(&format!("{ok}{other}"), &none, &none, &gone)).contains("no style names"));
}
