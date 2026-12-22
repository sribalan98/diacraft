use diacraft_engine::draw::Flow;

use super::*;

#[test]
fn the_lists_have_the_words_the_commands_take_once_each() {
    for (name, rows) in [
        ("styles", &STYLES[..]),
        ("flows", &FLOWS[..]),
        ("simple", &SIMPLE_WAYS[..]),
        ("separate", &SEPARATE[..]),
        ("overlap", &OVERLAP[..]),
        ("appearance", &APPEARANCE[..]),
        ("jump to", &JUMP_TO[..]),
        ("jump styles", &JUMP_STYLES[..]),
    ] {
        let mut words: Vec<&str> = rows.iter().map(|r| r.word).collect();
        words.sort_unstable();
        words.dedup();
        assert_eq!(words.len(), rows.len(), "{name}: a word twice");
    }
    // Every style and direction is one the engine takes, and gives the style the words say (the two Simple variants write the simple style's 21 and 22).
    for style in STYLES {
        let ways = directions(style.word);
        let routes: Vec<RouteStyle> = if ways.is_empty() {
            let (word, direction) = engine_words(style.word, None);
            vec![RouteStyle::choose(Some(word), direction, RouteStyle::RightAngle).unwrap()]
        } else {
            ways.iter()
                .map(|d| {
                    let (word, direction) = engine_words(style.word, Some(d.word));
                    RouteStyle::choose(Some(word), direction, RouteStyle::RightAngle).unwrap()
                })
                .collect()
        };
        assert_eq!(routes.len(), ways.len().max(1));
        let (family, _) = engine_words(style.word, None);
        assert!(routes.iter().all(|r| r.family() == family), "{}", style.word);
    }
    assert_eq!(FLOWS[0].word, Flow::TopToBottom.word());
}

#[test]
fn a_jump_size_is_a_number_from_0_to_10() {
    for (text, want) in [
        ("0", Some(0.0)),
        ("10", Some(10.0)),
        (" 2.5 ", Some(2.5)),
        ("10.01", None),
        ("-0.1", None),
        ("abc", None),
        ("", None),
        ("1e400", None),
        ("nan", None),
    ] {
        assert_eq!(jump_size(text), want, "`{text}`");
    }
}

#[test]
fn a_draft_nobody_touched_sends_nothing_and_the_texts_are_the_pages_values() {
    let r = draft();
    assert_eq!(r.commands(1).unwrap(), Vec::new());
    assert_eq!((r.vertical.as_str(), r.horizontal.as_str()), ("0.6667", "0.6667"));
    assert_eq!(r.spacing[0], ("0.375".to_owned(), "0.375".to_owned()));
    assert_eq!((r.style, r.direction, r.jump_to, r.jump_style), ("right_angle", "top_to_bottom", "1", "arc"));
}

#[test]
fn a_page_set_routing_holds_only_the_settings_that_changed() {
    let mut r = draft();
    r.separate = "all";
    r.plow = true;
    r.spacing[3].0 = "0.5".to_owned();
    let commands = r.commands(7).unwrap();
    assert_eq!(commands.len(), 1, "no connector.line_jumps: no jump list or size was touched");
    assert_eq!(params(&commands, "page.set_routing"), json!({"separate": "all", "plow": true, "connector_to_shape": {"x": 0.5}, "page": 7}));
}

#[test]
fn a_style_goes_with_its_direction_and_a_direction_alone_goes_with_its_style() {
    let mut r = draft();
    r.style = "flowchart";
    r.restyled();
    assert_eq!(params(&r.commands(1).unwrap(), "page.set_routing"), json!({"style": "flowchart", "direction": "top_to_bottom", "page": 1}));
    r.direction = "right_to_left";
    assert_eq!(params(&r.commands(1).unwrap(), "page.set_routing"), json!({"style": "flowchart", "direction": "right_to_left", "page": 1}));
    // A style that takes no direction sends none, whatever the box held before.
    r.style = "network";
    r.restyled();
    assert_eq!(params(&r.commands(1).unwrap(), "page.set_routing"), json!({"style": "network", "page": 1}));
    // The page already flows left to right as a tree: the same words again are no change, and another direction is.
    let mut tree = root();
    tree.style = "tree".to_owned();
    tree.direction = Some("left_to_right".to_owned());
    let mut r = Routing::from_base(tree, Shown::Inches);
    assert_eq!((r.style, r.direction), ("tree", "left_to_right"));
    assert_eq!(r.commands(1).unwrap(), Vec::new());
    r.direction = "bottom_to_top";
    assert_eq!(params(&r.commands(1).unwrap(), "page.set_routing"), json!({"style": "tree", "direction": "bottom_to_top", "page": 1}));
}

#[test]
fn a_jump_list_or_size_that_changed_makes_a_connector_line_jumps_with_that_alone() {
    let mut r = draft();
    r.jump_to = "4";
    let commands = r.commands(2).unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(params(&commands, "connector.line_jumps"), json!({"code": 4, "page": 2}));
    r.jump_style = "sides5";
    r.vertical = "3".to_owned();
    let commands = r.commands(2).unwrap();
    assert_eq!(params(&commands, "connector.line_jumps"), json!({"code": 4, "style": 7, "factor_y": 3.0, "page": 2}));
    // The code 1 of an arc the page holds as 1 is an arc as 0 is: choosing Arc is no change.
    let mut held = root();
    held.jump_style = 1;
    assert_eq!(Routing::from_base(held, Shown::Inches).commands(1).unwrap(), Vec::new());
}

#[test]
fn a_size_that_is_no_number_from_0_to_10_is_refused_in_words_and_one_that_says_what_it_said_is_not_read() {
    let mut r = draft();
    r.horizontal = "11".to_owned();
    let words = r.commands(1).unwrap_err();
    assert!(words.contains("from 0 to 10"), "{words}");
    r.horizontal = "0.6667".to_owned();
    assert_eq!(r.commands(1).unwrap(), Vec::new(), "the same text is no change, though it is not 2/3 to the last place");
    r.horizontal = "0.66667".to_owned();
    assert_eq!(params(&r.commands(1).unwrap(), "connector.line_jumps"), json!({"factor_x": 0.66667, "page": 1}));
}

#[test]
fn a_spacing_box_is_a_length_in_the_unit_shown_and_a_changed_one_that_is_none_is_refused() {
    let mut r = draft();
    r.spacing[1].1 = "1 cm".to_owned();
    let commands = r.commands(1).unwrap();
    let sent = params(&commands, "page.set_routing")["connector_to_connector"]["y"].as_f64().unwrap();
    assert!((sent - 10.0 / 25.4).abs() < 1.0e-9, "1 cm is {sent} inch");
    for bad in ["0", "-1", "abc", "", "1e400"] {
        r.spacing[1].1 = bad.to_owned();
        let words = r.commands(1).unwrap_err();
        assert!(words.contains("Connector to connector") && words.contains("Vertical") && words.contains("more than 0"), "`{bad}`: {words}");
    }
    // The same page in millimetres: a plain number is millimetres, and a box that says 0 and was 0 at the start is left alone.
    let mut metric = Routing::from_base(root(), Shown::Millimetres);
    metric.spacing[3].0 = "2.5".to_owned();
    let sent = params(&metric.commands(1).unwrap(), "page.set_routing")["connector_to_shape"]["x"].as_f64().unwrap();
    assert!((sent - 2.5 / 25.4).abs() < 1.0e-9);
    let mut zero = root();
    zero.spacing[3] = (0.0, 0.125);
    assert_eq!(Routing::from_base(zero, Shown::Inches).commands(1).unwrap(), Vec::new(), "a gap of 0 that a file holds is not looked at again");
}

#[test]
fn a_route_style_9_page_is_blank_and_sends_nothing_until_a_style_is_chosen() {
    let mut network = root();
    network.style = "network".to_owned();
    let mut r = Routing::from_base(network, Shown::Inches);
    assert_eq!(r.style, "network", "the draft holds the engine's word, so that an untouched Style sends nothing");
    assert!(r.state_json()["style"].is_null(), "the Style field is blank");
    assert_eq!(r.direction_now(), None, "and Direction is blank");
    assert_eq!(r.commands(1).unwrap(), Vec::new(), "OK without touching Style keeps 9");
    r.style = "straight";
    r.restyled();
    assert_eq!(params(&r.commands(1).unwrap(), "page.set_routing"), json!({"style": "straight", "page": 1}));
}

/// What `page.routing` says of a new page at the root's values (a US drawing).
pub(super) fn root() -> Base {
    Base {
        style: "right_angle".to_owned(),
        direction: None,
        separate: "unrelated".to_owned(),
        overlap: "by_style".to_owned(),
        appearance: "straight".to_owned(),
        jump_code: 1,
        jump_style: 0,
        factor_x: 2.0 / 3.0,
        factor_y: 2.0 / 3.0,
        plow: false,
        split: true,
        spacing: [(0.375, 0.375), (0.125, 0.125), (0.25, 0.25), (0.125, 0.125)],
    }
}

fn draft() -> Routing {
    Routing::from_base(root(), Shown::Inches)
}

fn params(commands: &[(&'static str, Value)], id: &str) -> Value {
    commands.iter().find(|(c, _)| *c == id).map_or(Value::Null, |(_, p)| p.clone())
}
