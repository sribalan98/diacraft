use super::super::*;
use super::*;
use crate::write::styling::fx::{Fill, HatchKey};
use crate::write::styling::stylemap::tests::*;

#[test]
fn every_style_cell_is_its_attributes_when_it_is_set_and_when_it_is_gone() {
    use Ns::{Draw, Svg};
    let edit = StyleEdit::default();
    let text = |s: &str| Val::Text(s.into());
    let got = |cell: &'static str, v: Option<&str>| {
        let value = v.map(val);
        ops_for(cell, value.as_ref(), &edit).map(|ops| ops.into_iter().map(|o| (o.ns, o.local, o.val)).collect::<Vec<_>>())
    };
    assert_eq!(got("LinePattern", Some("0")).unwrap(), [(Draw, "stroke", text("none"))]);
    assert_eq!(got("LinePattern", Some("1")).unwrap(), [(Draw, "stroke", text("solid"))]);
    assert_eq!(
        got("LinePattern", Some("2")).unwrap(),
        [(Draw, "stroke", text("dash")), (Draw, "stroke-dash", text("DiaCraft_20_dash_20_2"))],
        "a pattern of the table is a dash of DiaCraft's own"
    );
    assert_eq!(got("LinePattern", None).unwrap(), [(Draw, "stroke", Val::Remove)]);
    assert_eq!(got("LineWeight", Some("0.01")).unwrap(), [(Svg, "stroke-width", Val::Length(0.01))]);
    assert_eq!(got("LineWeight", None).unwrap(), [(Svg, "stroke-width", Val::Remove)]);
    assert_eq!(got("LineColor", Some("#FF0000")).unwrap(), [(Svg, "stroke-color", text("#ff0000"))]);
    assert_eq!(got("LineColor", None).unwrap(), [(Svg, "stroke-color", Val::Remove)]);
    assert_eq!(got("LineColorTrans", Some("0.25")).unwrap(), [(Svg, "stroke-opacity", text("75%"))]);
    assert_eq!(got("LineColorTrans", None).unwrap(), [(Svg, "stroke-opacity", Val::Remove)]);
    for (cap, (word, join)) in [("0", ("round", "round")), ("1", ("butt", "miter")), ("2", ("square", "miter"))] {
        assert_eq!(got("LineCap", Some(cap)).unwrap(), [(Svg, "stroke-linecap", text(word)), (Draw, "stroke-linejoin", text(join))]);
    }
    assert!(got("LineCap", Some("3")).is_err());
    assert_eq!(got("LineCap", None).unwrap(), [(Svg, "stroke-linecap", Val::Remove), (Draw, "stroke-linejoin", Val::Remove)]);
    for (align, word) in [("0", "top"), ("1", "middle"), ("2", "bottom")] {
        assert_eq!(got("VerticalAlign", Some(align)).unwrap(), [(Draw, "textarea-vertical-align", text(word))]);
    }
    assert!(got("VerticalAlign", Some("3")).is_err());
    assert_eq!(got("VerticalAlign", None).unwrap(), [(Draw, "textarea-vertical-align", Val::Remove)]);
    assert_eq!(got("FillForegndTrans", Some("0.25")).unwrap(), [(Draw, "opacity", text("75%")), (Draw, "opacity-name", Val::Remove)]);
    assert_eq!(got("FillForegndTrans", None).unwrap(), [(Draw, "opacity", Val::Remove), (Draw, "opacity-name", Val::Remove)]);
    assert_eq!(got("FillForegnd", Some("#336699")).unwrap(), [(Draw, "fill-color", text("#336699"))]);
}

/// `FillBkgndTrans` has no attribute: it passes only beside a `FillForegndTrans` change to the same value, and only where the fill is a hatch over its ground, the one fill whose ground the
/// reader gives the opacity.
#[test]
fn a_fill_backgrounds_transparency_is_written_only_beside_the_marks_of_a_hatch() {
    let beside_fill = |name: &'static str, v: Option<&str>, fx: Option<Fill>| StyleEdit {
        changes: vec![(name, v.map(val))],
        margins: Vec::new(),
        fill_kind: None,
        shadow_visible: None,
        fx,
        fx_off: None,
        line: Vec::new(),
        diamonds: Vec::new(),
        parent: None,
    };
    let hatch = Some(Fill::Hatch(HatchKey { pattern: 4, rgb: 0x00a0_2010 }, 0x00ff_f0c0));
    let beside = |name: &'static str, v: Option<&str>| beside_fill(name, v, hatch);
    let bkgnd = |v: Option<&str>, edit: &StyleEdit| ops_for("FillBkgndTrans", v.map(val).as_ref(), edit);
    assert!(bkgnd(Some("0.5"), &beside("FillForegndTrans", Some("0.5"))).unwrap().is_empty());
    assert!(bkgnd(Some("0.25"), &beside("FillForegndTrans", Some("0.5"))).is_err(), "another value");
    assert!(bkgnd(Some("0.5"), &beside("LineWeight", Some("0.5"))).is_err(), "another cell of the same value");
    assert!(bkgnd(Some("0.5"), &StyleEdit::default()).is_err(), "no change beside it");
    assert!(bkgnd(None, &beside("FillForegndTrans", None)).unwrap().is_empty(), "gone with it");
    assert!(bkgnd(None, &beside("FillForegndTrans", Some("0.5"))).is_err(), "gone where it is not");
    // A fill that is no hatch over its ground (a solid, an empty one, a gradient, a stipple) gives the ground no share of the opacity: the cell is carried.
    for fx in [None, Some(Fill::Stipple(0x00ff_0000))] {
        assert!(bkgnd(Some("0.5"), &beside_fill("FillForegndTrans", Some("0.5"), fx)).is_err(), "{fx:?}");
        assert!(bkgnd(None, &beside_fill("FillForegndTrans", None, fx)).is_err(), "{fx:?}, gone");
    }
}

#[test]
fn a_colour_is_seven_characters_with_a_hash_and_hex_digits_and_a_gone_fill_takes_its_attribute_out() {
    assert_eq!(colour(&val("#ABCdef")).as_deref(), Ok("#abcdef"));
    for bad in ["1234567", "#12345", "#12345g", "#1234567", "##12345", "", "#"] {
        assert!(colour(&val(bad)).is_err(), "{bad}");
    }
    let edit = StyleEdit::default();
    let removed = |cell| ops_for(cell, None, &edit).map(|ops| ops.into_iter().map(|o| (o.local, o.val)).collect::<Vec<_>>());
    assert_eq!(removed("FillPattern").unwrap(), [("fill", Val::Remove)]);
    assert_eq!(removed("FillForegnd").unwrap(), [("fill-color", Val::Remove)]);
    // A gradient that is on is refused in the words of a gradient, whether the cell is there or gone; one that is off writes nothing.
    assert!(removed("FillGradientEnabled").unwrap_err().contains("gradient fill"));
    assert!(ops_for("FillGradientEnabled", Some(&val("1")), &edit).unwrap_err().contains("gradient fill"));
    assert!(ops_for("FillGradientEnabled", Some(&val("0")), &edit).unwrap().is_empty());
}

#[test]
fn a_cell_becomes_the_attribute_odg_styles_gives_it_and_what_has_no_attribute_is_refused_in_words() {
    let edit = StyleEdit::default();
    let one = |cell, v: &str| ops_for(cell, Some(&val(v)), &edit).map(|ops| ops.into_iter().map(|o| (o.local, o.val)).collect::<Vec<_>>());
    // The `draw:fill` row: the gradient's and the hatch's names, and every attribute of a bitmap (`draw:fill-image-*`, and the repeat mode only a picture uses).
    let names = [
        "fill-gradient-name",
        "fill-hatch-name",
        "fill-hatch-solid",
        "fill-image-name",
        "fill-image-width",
        "fill-image-height",
        "fill-image-ref-point",
        "fill-image-ref-point-x",
        "fill-image-ref-point-y",
        "repeat",
    ];
    let solid = one("FillPattern", "1").unwrap();
    assert_eq!(solid[0], ("fill", Val::Text("solid".into())));
    assert_eq!(
        solid[1..].iter().map(|(l, v)| (*l, v.clone())).collect::<Vec<_>>(),
        names.map(|n| (n, Val::Remove)),
        "the names a fill of this kind does not use go"
    );
    assert_eq!(one("FillPattern", "0").unwrap()[0], ("fill", Val::Text("none".into())));
    assert!(one("FillPattern", "5").is_err(), "a hatch pattern is tier 2");
    assert_eq!(one("FillForegnd", "#336699"), Ok(vec![("fill-color", Val::Text("#336699".into()))]));
    assert_eq!(one("FillForegnd", "#AA0000"), Ok(vec![("fill-color", Val::Text("#aa0000".into()))]), "ODF writes lower case");
    assert!(one("FillForegnd", "3").is_err(), "a palette index");
    assert_eq!(one("FillForegndTrans", "0.25").unwrap(), vec![("opacity", Val::Text("75%".into())), ("opacity-name", Val::Remove)], "V6");
    assert_eq!(one("FillForegndTrans", "0.4").unwrap()[0], ("opacity", Val::Text("60%".into())), "no 60.00000000000001");
    assert_eq!(one("LineColorTrans", "0.25"), Ok(vec![("stroke-opacity", Val::Text("75%".into()))]));
    assert_eq!(one("LinePattern", "0"), Ok(vec![("stroke", Val::Text("none".into()))]));
    assert_eq!(
        one("LinePattern", "7"),
        Ok(vec![("stroke", Val::Text("dash".into())), ("stroke-dash", Val::Text("DiaCraft_20_dash_20_7".into()))]),
        "a pattern of the table is a dash of DiaCraft's own"
    );
    assert!(one("LinePattern", "24").is_err(), "a pattern past the table has no dash");
    assert_eq!(one("LineWeight", "0.0118"), Ok(vec![("stroke-width", Val::Length(0.0118))]));
    assert_eq!(one("LineCap", "2"), Ok(vec![("stroke-linecap", Val::Text("square".into())), ("stroke-linejoin", Val::Text("miter".into()))]), "V7");
    assert_eq!(one("LineCap", "0").map(|o| o.len()), Ok(2));
    assert_eq!(one("VerticalAlign", "2"), Ok(vec![("textarea-vertical-align", Val::Text("bottom".into()))]));
    assert!(one("Comment", "x").is_err(), "a cell no row of the table names");
    assert_eq!(ops_for("FillForegnd", None, &edit).map(|o| o.len()), Ok(1), "a cell that is gone takes its attribute out");
    assert!(ops_for("FillForegndTrans", None, &edit).is_ok_and(|o| o.iter().all(|op| op.val == Val::Remove)));
}

#[test]
fn the_four_margins_are_written_together_once_and_take_fo_padding_out() {
    let margins =
        |t: &str| MARGINS.iter().map(|(name, _)| (*name, Some(val(t)))).chain(std::iter::once(("RightMargin", Some(val(t))))).collect::<Vec<_>>();
    let edit = StyleEdit {
        changes: vec![("TopMargin", Some(val("0.1"))), ("LeftMargin", Some(val("0.1")))],
        margins: margins("0.1"),
        fill_kind: None,
        shadow_visible: None,
        fx: None,
        fx_off: None,
        line: Vec::new(),
        diamonds: Vec::new(),
        parent: None,
    };
    let top = ops_for("TopMargin", edit.changes[0].1.as_ref(), &edit).unwrap();
    assert_eq!(top.iter().filter(|o| o.local.starts_with("padding-")).count(), 4);
    assert!(top.iter().any(|o| o.local == "padding" && o.val == Val::Remove), "`fo:padding` goes");
    assert!(ops_for("LeftMargin", edit.changes[1].1.as_ref(), &edit).unwrap().is_empty(), "the second cell adds nothing: it is written once");
}

#[test]
fn a_colour_set_or_a_gradient_turned_off_states_the_fill_the_edit_decided_once() {
    use Ns::Draw;
    let text = |s: &str| Val::Text(s.into());
    let edit = |names: &[&'static str], kind: Option<&'static str>| StyleEdit {
        changes: names.iter().map(|n| (*n, Some(val(if *n == "FillForegnd" { "#123456" } else { "0" })))).collect(),
        margins: Vec::new(),
        fill_kind: kind,
        shadow_visible: None,
        fx: None,
        fx_off: None,
        line: Vec::new(),
        diamonds: Vec::new(),
        parent: None,
    };
    let ops = |cell: &'static str, e: &StyleEdit| ops_for(cell, e.changes.iter().find(|(n, _)| *n == cell).and_then(|(_, v)| v.as_ref()), e).unwrap();
    let fill = |kind: &str| {
        let mut ops = vec![
            (Draw, "fill", text(kind)),
            (Draw, "fill-gradient-name", Val::Remove),
            (Draw, "fill-hatch-name", Val::Remove),
            (Draw, "fill-hatch-solid", Val::Remove),
        ];
        ops.extend(FILL_IMAGE.map(|(ns, local)| (ns, local, Val::Remove)));
        ops
    };
    let shown = |ops: Vec<Op>| ops.into_iter().map(|o| (o.ns, o.local, o.val)).collect::<Vec<_>>();
    // A colour alone: the colour, and the fill the edit decided; without a decision, the colour alone as before.
    let solid = edit(&["FillForegnd"], Some("solid"));
    assert_eq!(shown(ops("FillForegnd", &solid)), [vec![(Draw, "fill-color", text("#123456"))], fill("solid")].concat());
    assert_eq!(shown(ops("FillForegnd", &edit(&["FillForegnd"], None))), [(Draw, "fill-color", text("#123456"))]);
    // A gradient turned off: the fill, with no colour.
    assert_eq!(shown(ops("FillGradientEnabled", &edit(&["FillGradientEnabled"], Some("solid")))), fill("solid"));
    assert!(ops("FillGradientEnabled", &edit(&["FillGradientEnabled"], None)).is_empty());
    // Both in one edit: the first of the two writes the fill, and the other does not write it again.
    let both = edit(&["FillForegnd", "FillGradientEnabled"], Some("solid"));
    assert_eq!(shown(ops("FillForegnd", &both)).len(), 1 + 1 + 3 + FILL_IMAGE.len());
    assert!(ops("FillGradientEnabled", &both).is_empty());
    let other_way = StyleEdit { changes: both.changes.iter().rev().cloned().collect(), ..both.clone() };
    assert_eq!(shown(ops("FillGradientEnabled", &other_way)).len(), 1 + 3 + FILL_IMAGE.len());
    assert_eq!(shown(ops("FillForegnd", &other_way)).len(), 1, "the colour alone, when the gradient is first");
}

#[test]
fn a_line_end_number_or_size_class_that_is_not_a_whole_number_in_range_is_refused_in_words() {
    let run = |arrow: &str, class: f64| {
        let edit = StyleEdit {
            changes: vec![("EndArrow", Some(val(arrow)))],
            margins: Vec::new(),
            fill_kind: None,
            shadow_visible: None,
            fx: None,
            fx_off: None,
            line: vec![("EndArrowSize", class)],
            diamonds: Vec::new(),
            parent: None,
        };
        ops_for("EndArrow", Some(&val(arrow)), &edit)
    };
    for class in [0.0, 1.0, 2.0, 5.0, 6.0] {
        assert!(run("4", class).is_ok(), "{class}");
    }
    for class in [1.5, -1.0, 7.0, 100.0, 101.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let why = run("4", class).unwrap_err();
        assert!(why.contains("size"), "{class}: {why}");
    }
    for arrow in ["4.5", "-1", "46", "253", "255", "1001"] {
        let why = run(arrow, 2.0).unwrap_err();
        assert!(why.contains("0 to 45"), "{arrow}: {why}");
    }
    // 254 is the custom end: written as number 4's marker at the same class and weight, the cell being the caller's to carry.
    let custom = run("254", 2.0).expect("the custom end is drawn as number 4");
    assert_eq!(custom, run("4", 2.0).unwrap(), "the same marker, width and centre as number 4's");
    assert!(custom.iter().any(|o| o.local == "marker-end" && o.val == Val::Text("DiaCraft_20_end_20_4".to_owned())), "{custom:?}");
    assert!(custom.iter().any(|o| o.local == "marker-end-width" && o.val == Val::Text("6.54pt".to_owned())), "{custom:?}");
    // A size past 6 beside it is still refused, as for any number.
    assert!(run("254", 7.0).unwrap_err().contains("size"));
    // A number that is there beside a size that is gone: class 2; and a size beside no end writes nothing.
    let no_end = StyleEdit {
        changes: vec![("EndArrowSize", Some(val("3")))],
        margins: Vec::new(),
        fill_kind: None,
        shadow_visible: None,
        fx: None,
        fx_off: None,
        line: Vec::new(),
        diamonds: Vec::new(),
        parent: None,
    };
    assert!(ops_for("EndArrowSize", Some(&val("3")), &no_end).unwrap().is_empty());
    // The edge of the numbers: 45 is a number with art of its own, 0 is no end.
    assert!(run("45", 2.0).is_ok());
}
