use super::super::Script;
use super::*;

const TABLE: &str = include_str!("tests.tsv");

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

fn size_cases(case: &str) -> Vec<(&'static str, Option<i32>)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| (leak(r.get("text")), r.option("number").map(|_| i32::try_from(r.i64("number")).unwrap())))
        .collect()
}

fn family_cases(case: &str) -> Vec<(&'static str, Option<&'static str>)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| (leak(r.get("text")), r.option("want").map(leak)))
        .collect()
}

fn weight_cases(case: &str) -> Vec<(&'static str, Option<bool>)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| {
            let want = r.option("want").map(|w| match w {
                "true" => true,
                "false" => false,
                other => panic!("tests.tsv: unknown boolean {other:?}"),
            });
            (leak(r.get("text")), want)
        })
        .collect()
}

fn colour_cases(case: &str) -> Vec<(&'static str, Option<Rgb>)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| {
            let rgb = r
                .option("r")
                .map(|_| Rgb::new(u8::try_from(r.i64("r")).unwrap(), u8::try_from(r.i64("g")).unwrap(), u8::try_from(r.i64("b")).unwrap()));
            (leak(r.get("text")), rgb)
        })
        .collect()
}

fn read(style: &str, block: bool) -> (RunFmt, Option<Align>) {
    let mut fmt = RunFmt::default();
    let mut align = None;
    apply(style, &Ctx { base_px: 12.0, max_px: 10_000_000.0, block }, &mut fmt, &mut align);
    (fmt, align)
}

#[test]
fn the_sizes_of_font_1_to_7_are_the_specifications_and_the_rest_are_clamped() {
    let want = [12.0, 14.2, 16.0, 19.2, 24.0, 32.0, 48.0];
    for (n, px) in (1..=7).zip(want) {
        assert_eq!(html_font_px(n), px, "size {n}");
    }
    for n in [i32::MIN, -5, 0] {
        assert_eq!(html_font_px(n), 12.0);
    }
    for n in [8, 9, 100, i32::MAX] {
        assert_eq!(html_font_px(n), 48.0);
    }
}

#[test]
fn a_legacy_size_is_read_by_the_html_rules() {
    let cases = size_cases("a_legacy_size_is_read_by_the_html_rules");
    for (text, want) in cases {
        assert_eq!(legacy_font_size(text), want, "{text:?}");
    }
}

#[test]
fn a_family_is_the_first_name_with_its_quotes_removed() {
    for (text, want) in family_cases("a_family_is_the_first_name_with_its_quotes_removed") {
        assert_eq!(first_family(text).as_deref(), want, "{text:?}");
    }
    let long = "x".repeat(1000);
    assert_eq!(first_family(&long).map(|f| f.chars().count()), Some(MAX_FAMILY_CHARS));
}

#[test]
fn lengths_are_px_pt_and_em_of_the_base() {
    let px = |v: &str| length_px(v, 12.0, 1000.0);
    assert_eq!(px("20px"), Some(20.0));
    assert_eq!(px("20PX"), Some(20.0));
    assert_eq!(px("9pt"), Some(12.0));
    assert_eq!(px("1.5em"), Some(18.0));
    assert_eq!(px(".5em"), Some(6.0));
    assert_eq!(px("+10px"), Some(10.0));
    for bad in ["", "px", "20", "20%", "20rem", "20vw", "-5px", "0px", "1e3px", "large", "abc", "1..2px", "20 px", "20px20", "infinitypx"] {
        assert_eq!(px(bad), None, "{bad:?}");
    }
    assert_eq!(px("99999px"), Some(1000.0), "past the cap: the cap");
    assert_eq!(length_px("1em", f64::NAN, 1000.0), None, "no size from a base that is no number");
}

#[test]
fn the_seven_properties_are_read_and_the_others_are_not() {
    let (fmt, align) = read(
        "font-family: 'Open Sans', sans-serif; font-size: 20px; color: #00f; font-weight: bold; font-style: italic; text-decoration: underline line-through; text-align: center; \
             position: fixed; background: url(x); margin: 3px; width: 10px; z-index: 5",
        true,
    );
    assert_eq!(
        fmt,
        RunFmt {
            bold: Some(true),
            italic: Some(true),
            underline: Some(true),
            strike: Some(true),
            script: Script::Normal,
            family: Some(Arc::from("Open Sans")),
            size_px: Some(20.0),
            color: Some(Rgb::new(0, 0, 255)),
        }
    );
    assert_eq!(align, Some(Align::Center));
}

#[test]
fn a_text_align_on_what_is_no_block_is_not_read() {
    assert_eq!(read("text-align: right", false).1, None);
    assert_eq!(read("text-align: right", true).1, Some(Align::Right));
    for (v, want) in
        [("left", Some(Align::Left)), ("START", Some(Align::Left)), ("end", Some(Align::Right)), ("justify", None), ("", None), ("middle", None)]
    {
        assert_eq!(read(&format!("text-align:{v}"), true).1, want, "{v}");
    }
}

#[test]
fn weights_are_bold_from_600_and_normal_unbolds() {
    for (v, want) in weight_cases("weights_are_bold_from_600_and_normal_unbolds") {
        assert_eq!(read(&format!("font-weight:{v}"), false).0.bold, want, "{v}");
    }
}

#[test]
fn a_value_that_is_not_understood_changes_nothing_and_a_later_one_wins() {
    let (fmt, _) = read(
        "color: red; color: not-a-colour; font-size: 10px; font-size: 3 px; font-weight: bold; font-weight: ; font-style: italic; font-style: sideways",
        false,
    );
    assert_eq!(fmt.color, Some(Rgb::new(255, 0, 0)));
    assert_eq!(fmt.size_px, Some(10.0));
    assert_eq!(fmt.bold, Some(true));
    assert_eq!(fmt.italic, Some(true));
    let (fmt, _) = read("color: red; color: blue; font-style: italic; font-style: normal; text-decoration: none", false);
    assert_eq!((fmt.color, fmt.italic, fmt.underline), (Some(Rgb::new(0, 0, 255)), Some(false), None), "none turns nothing off");
}

#[test]
fn important_and_odd_spacing_and_case_are_read() {
    let (fmt, _) = read("  COLOR :  RED !important ;FONT-SIZE:2em!IMPORTANT;;;:;x;font-weight", false);
    assert_eq!((fmt.color, fmt.size_px), (Some(Rgb::new(255, 0, 0)), Some(24.0)));
}

#[test]
fn colours_are_hex_rgb_and_the_names_known() {
    for (text, want) in colour_cases("colours_are_hex_rgb_and_the_names_known") {
        assert_eq!(colour(text), want, "{text:?}");
    }
}

#[test]
fn a_link_is_kept_for_four_forms_and_for_nothing_else() {
    let url = |s: &str| Some(Link::Url(s.to_owned()));
    assert_eq!(link_of("https://example.com/a?b=c#d"), url("https://example.com/a?b=c#d"));
    assert_eq!(link_of("HTTP://example.com"), url("HTTP://example.com"));
    assert_eq!(link_of("mailto:a@b.c"), url("mailto:a@b.c"));
    assert_eq!(link_of("data:page/id,p2"), Some(Link::Page("p2".to_owned())));
    assert_eq!(link_of("DATA:PAGE/ID,x y"), Some(Link::Page("x y".to_owned())));
    assert_eq!(link_of("  https://a.b  "), url("https://a.b"), "white space at the ends goes");
    assert_eq!(link_of("ht\ttps://a\n.b"), url("https://a.b"), "tabs and line feeds inside go, as a browser takes them out");
    assert_eq!(link_of("https://a.b/\u{1}x\u{FFFE}"), url("https://a.b/x"), "and a character XML cannot hold");
    for bad in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        " javascript:alert(1)",
        "java\tscript:alert(1)",
        "java\nscript:alert(1)",
        "\u{1}javascript:alert(1)",
        "vbscript:x",
        "data:text/html,<script>",
        "data:action/json,{}",
        "data:page/id,",
        "data:page/id",
        "file:///etc/passwd",
        "ftp://x",
        "//example.com",
        "/relative",
        "example.com",
        "",
        ":",
    ] {
        assert_eq!(link_of(bad), None, "{bad:?}");
    }
    assert_eq!(link_of(&format!("https://x/{}", "a".repeat(MAX_LINK_BYTES))), None, "past the cap");
    assert_eq!(link_of(&format!("https://x/{}", "a".repeat(MAX_LINK_BYTES * 2))), None);
}

/// S-R17 names the forms of a colour, and S-R25 reads the `color` of a label by it.
#[test]
fn a_label_reads_the_colours_that_a_style_reads() {
    for (text, want) in [
        ("light-dark(rgb(255, 0, 0), rgb(0, 0, 0))", Rgb::new(255, 0, 0)),
        ("light-dark(#00ff00, #000000)", Rgb::new(0, 255, 0)),
        ("hsl(0, 100%, 50%)", Rgb::new(255, 0, 0)),
        ("darkred", Rgb::new(139, 0, 0)),
    ] {
        assert_eq!(colour(text), Some(want), "{text}");
    }
}
