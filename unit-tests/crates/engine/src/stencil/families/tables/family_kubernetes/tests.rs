//! Icons for Kubernetes inside: which icon each master draws, the members the finisher writes and the caps they keep. The spec's own numbers are checked
//! through the commands in `integration-tests/crates/engine/it/stencil/families/kubernetes_icons.rs`.

use std::collections::BTreeSet;

use diacraft_doc::{Owner, ShapeRef, ShapeType};

use super::build::{BODY, DRAWING, Fit, SECTIONS_PER_FORM, grouped, member_sections};
use super::{ART, ICONS, MASTERS};
use crate::iconset::FilledIcon;
use crate::stencil::icon_data::kubernetes;
use crate::stencil::{MAX_ROWS, MAX_SECTIONS, Units, ensure_master_in};

#[test]
fn the_stencil_holds_40_masters_drawing_39_icons_of_the_set_and_control_draws_the_control_planes() {
    assert_eq!((ICONS.len(), ART.len(), MASTERS.len()), (40, 40, 40));
    let drawn: BTreeSet<*const FilledIcon> = ART.iter().map(|a| std::ptr::from_ref(*a)).collect();
    assert_eq!(drawn.len(), 39);
    assert_eq!(kubernetes::KUBERNETES.len(), 39, "the pinned list holds the 39 icons the masters draw");
    for def in kubernetes::KUBERNETES {
        assert!(drawn.contains(&std::ptr::from_ref(def)), "{} is drawn", def.id);
    }
    let control = ICONS.iter().position(|i| i.id == "kubernetes.control").unwrap();
    assert!(std::ptr::eq(ART[control], &kubernetes::CONTROL_PLANE));
    for (icon, art) in ICONS.iter().zip(ART) {
        if icon.id != "kubernetes.control" {
            assert_eq!(art.id, icon.id, "{}: its own icon", icon.id);
        }
        assert!(!art.id.contains("logo"), "never the set's logo");
    }
}

#[test]
fn the_six_control_plane_components_alone_have_no_unlabelled_form_and_every_label_is_the_sets_words() {
    let one_form: Vec<&str> = kubernetes::KUBERNETES.iter().filter(|d| d.unlabelled.is_none()).map(|d| d.name).collect();
    assert_eq!(one_form, ["api", "c-c-m", "c-m", "sched", "k-proxy", "kubelet"]);
    for def in kubernetes::KUBERNETES {
        assert!(!def.labelled.labels.is_empty(), "{}: the labelled form has words", def.id);
        if let Some(form) = def.unlabelled {
            assert!(form.labels.is_empty(), "{}: the unlabelled form has none", def.id);
        }
        assert_eq!(def.labelled.layers.len(), 2, "{}: two paints", def.id);
        assert_eq!((def.labelled.layers[0].colour, def.labelled.layers[1].colour), (0x32_6C_E5, 0xFF_FF_FF), "{}", def.id);
    }
    let words = |id: &str| kubernetes::by_id(id).unwrap().labelled.labels.iter().map(|l| l.text).collect::<Vec<_>>();
    assert_eq!(words("kubernetes.pod"), ["pod"]);
    assert_eq!(words("kubernetes.control-plane"), ["control", "plane"]);
}

#[test]
fn the_outlines_of_a_form_make_at_most_eight_sections_and_each_outline_is_in_one() {
    for def in kubernetes::KUBERNETES {
        for form in std::iter::once(&def.labelled).chain(def.unlabelled.as_ref()) {
            for layer in form.layers {
                let groups = grouped(layer.paths);
                assert!(groups.len() <= SECTIONS_PER_FORM, "{}: {} groups", def.id, groups.len());
                assert_eq!(groups.iter().map(Vec::len).sum::<usize>(), layer.paths.len(), "{}", def.id);
            }
        }
    }
}

#[test]
fn a_wider_box_sets_the_icon_in_its_middle_at_the_same_height() {
    let art = &kubernetes::KUBELET;
    let (w, h) = (19.76 / 25.4, 17.5 / 25.4);
    let fit = Fit::of(art, (w, h)).unwrap();
    let (left, bottom) = fit.place((0.0, 0.0));
    let (right, top) = fit.place((1.0, 1.0));
    assert!((left - (1.0 - right)).abs() < 1e-12 && left > 0.0, "centred across: {left} {right}");
    assert!(bottom.abs() < 1e-9 && (top - 1.0).abs() < 1e-9, "as tall as the box: {bottom} {top}");
}

#[test]
fn every_master_is_a_group_of_body_and_drawing_whole_within_the_caps_of_a_master() {
    for m in &MASTERS {
        let mut doc = diacraft_doc::Document::new_blank();
        let id = ensure_master_in(&mut doc, m, Units::Metric).unwrap();
        let top = ShapeRef::top(Owner::Master(id), 0);
        let shape = doc.shape(&top).unwrap();
        assert_eq!(shape.kind, ShapeType::Group, "{}", m.id);
        let names: Vec<&str> = shape.children.iter().map(|c| c.name.as_deref().unwrap_or("")).collect();
        assert_eq!(names, [BODY, DRAWING], "{}", m.id);
        let place = ICONS.iter().position(|i| i.id == m.id).unwrap();
        let fit = Fit::of(ART[place], m.size_in(Units::Metric)).unwrap();
        let (mut sections, mut rows) = (shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count(), 0);
        for (layer, member) in shape.children.iter().enumerate() {
            let made = member_sections(ART[place], layer, &fit);
            let held: Vec<_> = member.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
            assert_eq!(held.len(), made.len(), "{}: no section of {} was cut", m.id, names[layer]);
            for (h, w) in held.iter().zip(&made) {
                assert_eq!(h.rows.len(), w.rows.len(), "{}: no row of {} was cut", m.id, names[layer]);
            }
            sections += held.len();
            rows += held.iter().map(|s| s.rows.len()).sum::<usize>();
        }
        assert!(sections <= MAX_SECTIONS && rows <= MAX_ROWS, "{}: {sections} sections, {rows} rows", m.id);
    }
}
