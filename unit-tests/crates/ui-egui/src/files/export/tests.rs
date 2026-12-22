use super::*;

#[test]
fn a_name_is_judged_by_its_extension_in_any_case() {
    assert_eq!(chosen_extension(Path::new("/a/b.PNG")), Chosen::Kind);
    assert_eq!(chosen_extension(Path::new("plan.Svg")), Chosen::Kind);
    assert_eq!(chosen_extension(Path::new("plan.pdf")), Chosen::Kind);
    assert_eq!(chosen_extension(Path::new("plan.drawio")), Chosen::Kind);
    assert_eq!(chosen_extension(Path::new("plan.DIO")), Chosen::Kind);
    assert_eq!(chosen_extension(Path::new("plan.html")), Chosen::Kind);
    assert_eq!(chosen_extension(Path::new("plan.HTM")), Chosen::Kind);
    assert_eq!(chosen_extension(Path::new("plan")), Chosen::None);
    assert_eq!(chosen_extension(Path::new("plan.vsdx")), Chosen::Other("vsdx".to_owned()));
    assert_eq!(chosen_extension(Path::new("plan.jpg")), Chosen::Other("jpg".to_owned()));
}

#[test]
fn the_drawings_own_file_is_known_by_its_path_and_by_where_a_link_leads() {
    let dir = std::env::temp_dir().join(format!("diacraft-export-own-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let own = dir.join("plan.png");
    std::fs::write(&own, b"x").unwrap();
    assert!(is_own_file(&own, Some(&own)));
    assert!(is_own_file(&dir.join("..").join(dir.file_name().unwrap()).join("plan.png"), Some(&own)), "another spelling of the same file");
    assert!(!is_own_file(&dir.join("other.png"), Some(&own)));
    assert!(!is_own_file(&own, None), "a drawing with no file has none to protect");
    #[cfg(unix)]
    {
        let link = dir.join("link.png");
        std::os::unix::fs::symlink(&own, &link).unwrap();
        assert!(is_own_file(&link, Some(&own)), "a link to it is it");
    }
    std::fs::remove_dir_all(&dir).ok();
    assert!(own_file_text("plan.png").contains("never writes"));
}

#[test]
fn the_words_of_a_refusal_name_the_file_and_no_command() {
    let link = EngineError::Failed {
        cmd: "file.export".into(),
        msg: "the picture could not be saved: that is the drawing's own file, which an export never writes".into(),
    };
    let text = export_failure_text("plan.png", &link);
    assert!(text.starts_with("plan.png was not exported. The picture could not be saved:"), "{text}");
    assert!(text.ends_with("The drawing is as it was."), "{text}");
    assert!(!text.contains("file.export") && !text.contains('`'), "no command id: {text}");
    let bug = export_failure_text("a.pdf", &EngineError::Internal { cmd: "file.export".into(), msg: "index out of bounds: secret".into() });
    assert!(bug.contains("internal problem") && !bug.contains("secret"), "{bug}");
    let other = other_extension_text("plan.jpg", "jpg");
    assert!(other.contains(".png, .svg, .pdf, .html, .pptx, .drawio or .excalidraw") && other.contains("plan.jpg"), "{other}");
}

/// A diagram holds every page and is given none; a picture is of the page on view, and with no page there is nothing to export.
#[test]
fn a_diagram_export_is_given_no_page() {
    for name in ["a.drawio", "a.DIO", "x/y.Drawio"] {
        assert_eq!(export_params(name, Some(3)), Some(json!({ "path": name })), "{name}");
        assert_eq!(export_params(name, None), Some(json!({ "path": name })), "a drawing with no page on view exports its diagram too: {name}");
    }
    assert_eq!(export_params("a.png", Some(3)), Some(json!({ "path": "a.png", "page": 3 })));
    assert_eq!(export_params("a.png", None), None);
    assert_eq!(export_params("deck.pptx", Some(3)), Some(json!({"path":"deck.pptx"})));
}

#[test]
fn what_was_left_out_is_counted_by_kind_and_a_guide_is_no_gap() {
    let done = json!({"skipped": [{"kind": "Guide", "count": 4, "first": ""}, {"kind": "MetafilePlaceholder", "count": 2, "first": "x"}]});
    assert_eq!(exported_text("a.png", &done), "Exported a.png. One kind of thing on the page was left out or drawn approximately.");
    assert_eq!(exported_text("a.png", &json!({"skipped": []})), "Exported a.png.");
    assert_eq!(exported_text("a.png", &json!({})), "Exported a.png.");
}

/// The notice names at most two hidden pages and counts the properties left out.
#[test]
fn a_presentations_notice_says_which_slides_are_hidden() {
    let pages = |names: &[&str]| names.iter().map(|name| json!({"id": 1, "name": name})).collect::<Vec<_>>();
    let said = |hidden: &[&str], left_out: usize| {
        exported_text("deck.pptx", &json!({"slides": 4, "hidden": pages(hidden), "properties_left_out": vec!["x"; left_out], "skipped": []}))
    };
    assert_eq!(said(&[], 0), "Exported deck.pptx.");
    assert_eq!(said(&["Draft"], 0), "Exported deck.pptx. One page is marked hidden, so its slide is hidden: Draft.");
    assert_eq!(
        said(&["A", "B"], 1),
        "Exported deck.pptx. 2 pages are marked hidden, so their slides are hidden: A and B. One custom property was left out."
    );
    assert_eq!(
        said(&["A", "B", "C"], 2),
        "Exported deck.pptx. 3 pages are marked hidden, so their slides are hidden: A, B and 1 more. 2 custom properties were left out."
    );
    assert_eq!(said(&[], 20), "Exported deck.pptx. 20 or more custom properties were left out.");
    let approximate =
        json!({"slides": 2, "hidden": [], "properties_left_out": [], "skipped": [{"kind": "MetafilePlaceholder", "count": 2, "first": "x"}]});
    assert_eq!(exported_text("deck.pptx", &approximate), "Exported deck.pptx. One kind of thing on the pages was left out or drawn approximately.");
}
