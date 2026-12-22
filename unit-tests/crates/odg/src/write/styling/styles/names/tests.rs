use super::*;

#[test]
fn a_new_name_is_the_prefix_most_used_and_one_more_than_the_largest_number_of_either_part() {
    // `gr1` to `gr4` and `gr9` in one part, `gr12` in the other: `gr13`, and not the first free number. Names of another prefix and of
    // another family do not count for it.
    let mut names = Names::default();
    let content = ["gr1", "gr2", "gr3", "gr4", "gr9", "P1", "P2", "x7"];
    names.add_all(
        content.iter().map(|n| (if n.starts_with("gr") { Fam::Graphic } else { Fam::Paragraph }, *n)).chain(std::iter::once((Fam::Graphic, "gr12"))),
    );
    assert_eq!(names.next(Fam::Graphic), "gr13");
    assert_eq!(names.next(Fam::Graphic), "gr14", "nothing is renumbered, and a name is given once");
    assert_eq!(names.next(Fam::Paragraph), "P3");
    // A family with no style gets LibreOffice's prefix, and a text style `T`.
    assert_eq!(names.next(Fam::Text), "T1");
    assert_eq!(names.next(Fam::DrawingPage), "dp1");
    // `a1`, `a2` and `x7` of one family: the prefix most of them use, `a`, gives `a3`.
    let mut other = Names::default();
    other.add_all(["a1", "a2", "x7"].into_iter().map(|n| (Fam::Graphic, n)));
    assert_eq!(other.next(Fam::Graphic), "a3");
    // The prefix that most use wins over one that is least by text: `z1`, `z2` and `b9` give `z3`.
    let mut most = Names::default();
    most.add_all(["z1", "z2", "b9"].into_iter().map(|n| (Fam::Graphic, n)));
    assert_eq!(most.next(Fam::Graphic), "z3");
    // The names of two parts are added by two calls: the largest number of the prefix that was chosen counts, and a prefix of the second part that
    // is not the one chosen does not.
    let mut two = Names::default();
    two.add_all(["gr1", "gr3"].into_iter().map(|n| (Fam::Graphic, n)));
    two.add_all(["gr9", "gr2"].into_iter().map(|n| (Fam::Graphic, n)));
    assert_eq!(two.next(Fam::Graphic), "gr10");
    let mut apart = Names::default();
    apart.add_all(["gr1", "gr3"].into_iter().map(|n| (Fam::Graphic, n)));
    apart.add_all(["q40"].into_iter().map(|n| (Fam::Graphic, n)));
    assert_eq!(apart.next(Fam::Graphic), "gr4", "the series of the first part stays");
    // Equal counts: the least prefix by text, so that one file always gives one name.
    let mut tied = Names::default();
    tied.add_all([(Fam::Graphic, "b5"), (Fam::Graphic, "a2")].into_iter());
    assert_eq!(tied.next(Fam::Graphic), "a3");
    // A name already taken by a style with no number is not given again.
    let mut taken = Names::default();
    taken.add_all([(Fam::Graphic, "gr1"), (Fam::Graphic, "gr3")].into_iter());
    assert_eq!(taken.next(Fam::Graphic), "gr4");
}
