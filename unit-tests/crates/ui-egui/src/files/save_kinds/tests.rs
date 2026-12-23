use super::*;

fn extensions(kinds: &[SaveKind]) -> Vec<&'static str> {
    kinds.iter().map(|k| k.extension).collect()
}

/// The order the design gives, when the engine allows everything.
#[test]
fn the_own_type_comes_first_and_the_rest_follow_in_the_designs_order() {
    let all = |_: &str| true;
    drawings_offer_their_own_type_first(&all);
    templates_offer_their_own_type_first(&all);
    a_drawio_drawing_offers_drawio_first(&all);
    a_diagram_in_a_picture_comes_first(&all);
    assert_eq!(extensions(&save_kinds("vssx", true, all)), ["vssx", "diacraft-stencil", "vssm"]);
    assert_eq!(extensions(&save_kinds("diacraft-stencil", true, all)), ["diacraft-stencil", "vssx", "vssm"]);
    assert_eq!(extensions(&save_kinds("vssm", true, all)), ["vssm", "diacraft-stencil", "vssx"]);
}

fn drawings_offer_their_own_type_first(all: &impl Fn(&str) -> bool) {
    assert_eq!(
        extensions(&save_kinds("vsdx", false, all)),
        [
            "vsdx",
            "diacraft",
            "diacraft-template",
            "odg",
            "otg",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
    assert_eq!(
        extensions(&save_kinds("diacraft", false, all)),
        [
            "diacraft",
            "diacraft-template",
            "odg",
            "otg",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
    assert_eq!(
        extensions(&save_kinds("odg", false, all)),
        [
            "odg",
            "diacraft",
            "diacraft-template",
            "otg",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
}

fn templates_offer_their_own_type_first(all: &impl Fn(&str) -> bool) {
    assert_eq!(
        extensions(&save_kinds("otg", false, all)),
        [
            "otg",
            "diacraft",
            "diacraft-template",
            "odg",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
    assert_eq!(
        extensions(&save_kinds("diacraft-template", false, all)),
        [
            "diacraft-template",
            "diacraft",
            "odg",
            "otg",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
    assert_eq!(
        extensions(&save_kinds("vstm", false, all)),
        [
            "vstm",
            "diacraft",
            "diacraft-template",
            "odg",
            "otg",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx"
        ],
        "an own type of the list comes first and is not listed twice"
    );
}

/// The own type of a drawing made of a draw.io diagram comes first, and is not listed twice.
fn a_drawio_drawing_offers_drawio_first(all: &impl Fn(&str) -> bool) {
    assert_eq!(
        extensions(&save_kinds("drawio", false, all)),
        [
            "drawio",
            "diacraft",
            "diacraft-template",
            "odg",
            "otg",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
}

/// A diagram inside a picture comes first, and the diagram type second.
fn a_diagram_in_a_picture_comes_first(all: &impl Fn(&str) -> bool) {
    assert_eq!(
        extensions(&save_kinds("drawio.png", false, all)),
        [
            "drawio.png",
            "drawio",
            "diacraft",
            "diacraft-template",
            "odg",
            "otg",
            "drawio.svg",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
}

/// The Save as type list of a drawing has the six types of the current format, each under the label [`KINDS`] gives it, which ends in the
/// extension in brackets with no star, and no older type.
#[test]
fn a_drawing_is_offered_the_six_types_of_the_current_format() {
    let kinds = save_kinds("diacraft", false, |_| true);
    let six: Vec<&SaveKind> = kinds.iter().filter(|k| k.extension.starts_with('v')).collect();
    assert_eq!(six.iter().map(|k| k.extension).collect::<Vec<_>>(), ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"]);
    for kind in six {
        assert!(kind.label.ends_with(&format!(" (.{})", kind.extension)) && !kind.label.contains('*'), "{}", kind.label);
    }
}

/// The engine decides which of them are offered: a kind it refuses is left out, and nothing here names one.
#[test]
fn a_kind_the_engine_does_not_allow_is_left_out() {
    let no_odg = |e: &str| e != "odg";
    assert_eq!(
        extensions(&save_kinds("diacraft", false, no_odg)),
        ["diacraft", "diacraft-template", "otg", "drawio", "drawio.svg", "drawio.png", "excalidraw", "vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"]
    );
    let no_drawio = |e: &str| e != "drawio";
    assert_eq!(
        extensions(&save_kinds("diacraft", false, no_drawio)),
        ["diacraft", "diacraft-template", "odg", "otg", "drawio.svg", "drawio.png", "excalidraw", "vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"]
    );
    let only_odg_and_native = |e: &str| e.starts_with("diacraft") || e == "odg";
    assert_eq!(extensions(&save_kinds("odg", false, only_odg_and_native)), ["odg", "diacraft", "diacraft-template"]);
    assert_eq!(extensions(&save_kinds("diacraft", false, |_| false)), Vec::<&str>::new(), "a drawing nothing is allowed for is offered nothing");
}

/// `.fodg` is never a kind, whatever the drawing and whatever the engine says; nor is a type that is not one of ours.
#[test]
fn a_flat_drawing_and_an_unknown_type_are_never_kinds() {
    for own in ["fodg", "FODG", "txt", ""] {
        let kinds = save_kinds(own, false, |_| true);
        assert!(!kinds.iter().any(|k| k.extension == "fodg" || k.label.contains("fodg") || k.label.contains("flat")), "{own}");
        assert_eq!(
            extensions(&kinds),
            [
                "diacraft",
                "diacraft-template",
                "odg",
                "otg",
                "drawio",
                "drawio.svg",
                "drawio.png",
                "excalidraw",
                "vsdx",
                "vsdm",
                "vssx",
                "vssm",
                "vstx",
                "vstm"
            ],
            "{own}: the type after it only"
        );
    }
}

/// The own type in capitals is the same kind, and is not offered twice.
#[test]
fn the_case_of_the_own_type_does_not_matter() {
    assert_eq!(extensions(&save_kinds("VSDX", false, |_| true))[0], "vsdx");
    assert_eq!(save_kinds("VSDX", false, |_| true).iter().filter(|k| k.extension == "vsdx").count(), 1);
}

/// The macro-enabled twin of each macro-free VSDX type, in any case; nothing else has one, and the twin is a kind the dialog offers.
#[test]
fn each_macro_free_type_has_a_macro_enabled_twin() {
    assert_eq!(macro_twin("vsdx"), Some("vsdm"));
    assert_eq!(macro_twin("VSSX"), Some("vssm"));
    assert_eq!(macro_twin("Vstx"), Some("vstm"));
    for other in ["vsdm", "vssm", "vstm", "odg", "otg", "diacraft", "diacraft-template", "diacraft-stencil", "", "vsd", "vsdx "] {
        assert_eq!(macro_twin(other), None, "{other:?}");
    }
    assert_eq!(macro_twin("drawio"), Some("vsdm"), "a diagram holds no project");
    assert_eq!(macro_twin("DIO"), Some("vsdm"));
    assert_eq!((macro_twin("drawio.svg"), macro_twin("Drawio.PNG")), (Some("vsdm"), Some("vsdm")));
    for twin in ["vsdm", "vssm", "vstm"] {
        assert!(kind_of(twin).is_some(), "{twin} is a kind");
    }
}

/// The six VSDX types are named by their file-type labels, and DiaCraft's own types and the OpenDocument ones keep their names.
#[test]
fn the_vsdx_types_are_named_by_their_file_type_labels() {
    let label = |extension: &str| kind_of(extension).map(|k| k.label);
    assert_eq!(label("vsdx"), Some("Visio Drawing (.vsdx)"));
    assert_eq!(label("vsdm"), Some("Visio Macro-Enabled Drawing (.vsdm)"));
    assert_eq!(label("vssx"), Some("Visio Stencil (.vssx)"));
    assert_eq!(label("vssm"), Some("Visio Macro-Enabled Stencil (.vssm)"));
    assert_eq!(label("vstx"), Some("Visio Template (.vstx)"));
    assert_eq!(label("vstm"), Some("Visio Macro-Enabled Template (.vstm)"));
    assert_eq!(label("diacraft"), Some("DiaCraft drawing (.diacraft)"));
    assert_eq!(label("diacraft-stencil"), Some("DiaCraft stencil (.diacraft-stencil)"));
    assert_eq!(label("diacraft-template"), Some("DiaCraft template (.diacraft-template)"));
    assert_eq!(label("odg"), Some("OpenDocument drawing (.odg)"));
    assert_eq!(label("otg"), Some("OpenDocument drawing template (.otg)"));
    assert_eq!(label("drawio"), Some("draw.io diagram (.drawio)")); // brand-ok: a test names the label to hold it
    assert!(names_kind("drawio", "DIO") && names_kind("drawio", "DrawIO") && !names_kind("drawio", "dia") && !names_kind("odg", "dio"));
    assert_eq!(label("drawio.svg"), Some("draw.io diagram in an SVG image (.drawio.svg)")); // brand-ok: a test names the label to hold it
    assert_eq!(label("drawio.png"), Some("draw.io diagram in a PNG image (.drawio.png)")); // brand-ok: a test names the label to hold it
}

/// The type a name is called by has two parts for a diagram inside a picture, in any case, and the stem is the name without it.
#[test]
fn the_type_a_name_is_called_by() {
    for (name, extension, stem) in [
        ("flow.drawio.svg", Some("drawio.svg"), "flow"),
        ("/a.b/FLOW.DrawIO.PNG", Some("DrawIO.PNG"), "/a.b/FLOW"),
        ("flow.svg", Some("svg"), "flow"),
        ("drawio.svg", Some("svg"), "drawio"),
        ("a.drawio", Some("drawio"), "a"),
        ("plan.v2", Some("v2"), "plan"),
        ("flow", None, "flow"),
        (".diacraft", None, ".diacraft"),
        ("é.drawio.svg", Some("drawio.svg"), "é"),
    ] {
        assert_eq!((extension_of(name), stem_of(name)), (extension, stem), "{name}");
    }
}

/// Each kind's label names its extension, so the person sees what a file will be called.
#[test]
fn every_label_names_its_extension() {
    for kind in KINDS {
        assert!(kind.label.ends_with(&format!("(.{})", kind.extension)), "{}", kind.label);
    }
    assert!(KINDS.iter().all(|k| k.extension == k.extension.to_ascii_lowercase()));
}
