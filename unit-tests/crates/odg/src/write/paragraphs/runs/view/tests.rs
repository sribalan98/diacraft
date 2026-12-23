use super::super::*;
use super::*;
use crate::write::paragraphs::runs::tests::*;

#[test]
fn the_plan_is_linear_in_the_paragraphs() {
    let make = |n: usize| -> (Vec<View>, Vec<View>) {
        let old: Vec<View> = (0..n).map(|k| view(&format!("p{k}"))).collect();
        let mut new: Vec<View> = (0..n).map(|k| view(&format!("p{k}"))).collect();
        new.insert(n / 2, view("inserted"));
        new.remove(n / 4);
        new.insert(1, view("another"));
        (old, new)
    };
    let mut counted = Vec::new();
    for n in [10_000usize, 40_000] {
        let (old, new) = make(n);
        let mut steps = 0u64;
        let plan = plan(&old, &new, &mut steps);
        assert!(plan.len() >= n);
        counted.push(steps);
    }
    assert!(counted[1] <= counted[0] * 4 + 16, "{counted:?}");
}

#[test]
fn the_runs_of_a_paragraph_join_where_the_rows_are_alike_and_are_never_empty() {
    let bold: &[(&str, f64)] = &[("Style", 1.0)];
    let both = sheet(&[(1, bold), (2, bold), (3, &[("Style", 2.0)])], &[]);
    let spans = |v: &View| v.runs.iter().map(|r| (r.start, r.end)).collect::<Vec<_>>();
    // Two markers whose rows hold the same cells are one run; two whose rows differ are two.
    let (out, _) = viewed(&both, vec![TextPart::Cp(1), plain("ab"), TextPart::Cp(2), plain("cd")]);
    assert_eq!(spans(&out.unwrap()[0]), [(0, 4)]);
    let (out, _) = viewed(&both, vec![TextPart::Cp(1), plain("ab"), TextPart::Cp(3), plain("cd")]);
    assert_eq!(spans(&out.unwrap()[0]), [(0, 2), (2, 4)]);
    // A marker with no character after it, at the end or before a line feed, makes no run.
    let (out, _) = viewed(&both, vec![plain("ab"), TextPart::Cp(1)]);
    assert!(out.unwrap()[0].runs.is_empty(), "no run has a style: the one that has no character is not a run");
    let (out, _) = viewed(&both, vec![TextPart::Cp(1), plain("\nab")]);
    let out = out.unwrap();
    assert_eq!(out.len(), 2);
    assert!(out[0].runs.is_empty(), "the first paragraph holds no character");
    assert_eq!(spans(&out[1]), [(0, 2)], "the marker holds across the paragraph");
    // A row that is not in the sheet, or has no cell, is a run with no style, and a text with no run that has a style has no runs.
    let (out, _) = viewed(&both, vec![TextPart::Cp(9), plain("ab")]);
    assert!(out.unwrap()[0].runs.is_empty());
}
