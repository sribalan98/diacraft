//! Edge cases of the SVG reader: clips, copies and inner viewports, and four more of a stroke under an uneven scale, a `clip-path`
//! that names no `clipPath`, a `rect` of `auto` size and a `symbol`'s placement. SVG 1.1 and 2 and CSS Masking 1 give the rules;
//! the reader drops a clip only when it holds all that the element paints.

use diacraft_svg::read::{Feature, ReadError};

use crate::read_support::*;

/// A sharp corner at (200, 130): the line turns by 146.6 degrees there, so its miter is 3.48 times the width and reaches x = 217.4.
const SPIKE: &str = "d=\"M100 100 L200 130 L100 160\"";
/// Reaches x = 210: holds the line's own box and half the width round it (x = 205), and not the spike.
const SHORT: &str = "x=\"80\" y=\"80\" width=\"130\" height=\"100\"";
/// Reaches x = 220: holds the spike.
const LONG: &str = "x=\"80\" y=\"80\" width=\"140\" height=\"100\"";

/// A drawing 4 inches square, 100 user units to the inch.
fn square(body: &str) -> String {
    drawing(4.0, 4.0, body)
}

/// The body is refused for its clip alone.
#[track_caller]
fn clip_kept(body: &str) {
    match refused(&square(body)) {
        ReadError::Unsupported { features } => assert_eq!(features, [Feature::ClipPath], "{body}"),
        other => panic!("{body}: {other:?}"),
    }
}

#[test]
fn a_clip_must_cover_a_stroke_stretched_unevenly_and_is_kept_when_it_does_not() {
    let line = |clip: &str| {
        format!(
            "<clipPath id=\"c\">{clip}</clipPath>\
             <line x1=\"0\" y1=\"0\" x2=\"100\" y2=\"0\" stroke=\"black\" stroke-width=\"2\" transform=\"scale(1 50)\" clip-path=\"url(#c)\"/>"
        )
    };
    // The stroke is two units wide, so it is two times fifty wide across the stretched axis. This clip holds the width the square root of
    // the determinant would give (two times the root of fifty) and not the widest stroke.
    clip_kept(&line("<rect x=\"-10\" y=\"-0.5\" width=\"120\" height=\"1\"/>"));
    // A clip that reaches the widest stroke in both directions changes nothing.
    let s = ok(&square(&line("<rect x=\"-50\" y=\"-10\" width=\"200\" height=\"20\"/>")));
    assert_eq!(s.ids.len(), 1);
}

#[test]
fn a_clip_path_that_names_no_clip_path_clips_nothing() {
    // A URI reference that points to no object: no clipping is applied.
    let s = ok(&square("<rect width=\"10\" height=\"10\" clip-path=\"url(#missing)\"/>"));
    assert_eq!(s.ids.len(), 1);
    // A URI reference that points to an object that is not a clipPath: no clipping is applied.
    let s = ok(&square("<defs><rect id=\"r\" width=\"10\" height=\"10\"/></defs><rect x=\"50\" width=\"10\" height=\"10\" clip-path=\"url(#r)\"/>"));
    assert_eq!(s.ids.len(), 1);
    // A basic shape still clips, and cannot be dropped.
    clip_kept("<rect width=\"10\" height=\"10\" clip-path=\"inset(1px)\"/>");
}

#[test]
fn a_rect_of_auto_width_or_height_has_none() {
    let with_control = |rect: &str| format!("{rect}<rect x=\"100\" width=\"10\" height=\"10\"/>");
    assert_eq!(ok(&square(&with_control("<rect width=\"auto\" height=\"10\"/>"))).ids.len(), 1);
    assert_eq!(ok(&square(&with_control("<rect width=\"10\" height=\"auto\"/>"))).ids.len(), 1);
    assert_eq!(ok(&square(&with_control("<rect width=\"auto\" height=\"auto\"/>"))).ids.len(), 1);
}

#[track_caller]
fn symbol_pin(symbol: &str, instance: &str) -> (f64, f64) {
    let body = format!("<defs><symbol id=\"s\" {symbol}><rect width=\"10\" height=\"10\"/></symbol></defs><use href=\"#s\" {instance}/>");
    let s = ok(&square(&body));
    let shape = &top(&s)[0];
    (num(&shape.sheet, "PinX"), num(&shape.sheet, "PinY"))
}

#[test]
fn a_symbols_x_and_y_place_the_viewport_of_its_copy() {
    let (x, y) = symbol_pin("x=\"50\" y=\"30\" width=\"20\" height=\"10\"", "");
    close(x, 0.55, "x places the viewport");
    close(y, 3.65, "y places the viewport");
    // The use's own x and y are an additional translation (SVG 2, the use element).
    let (x, y) = symbol_pin("x=\"50\" y=\"30\" width=\"20\" height=\"10\"", "x=\"10\" y=\"20\"");
    close(x, 0.65, "the use's x is added");
    close(y, 3.45, "the use's y is added");
}

#[test]
fn a_symbols_reference_point_shifts_its_copy() {
    let pin = |reference: &str| symbol_pin(&format!("viewBox=\"0 0 10 10\" width=\"100\" height=\"100\" {reference}"), "");
    // With no reference point the top left of the symbol's viewport is at its x and y (SVG 2, the symbol element).
    let (x, y) = pin("");
    close(x, 0.5, "no refX");
    close(y, 3.5, "no refY");
    // refX and refY are in the coordinate system of the symbol's contents, after its viewBox: two and three of ten units.
    let (x, y) = pin("refX=\"2\" refY=\"3\"");
    close(x, 0.3, "refX shifts by twenty of a hundred units");
    close(y, 3.8, "refY shifts by thirty of a hundred units");
}

/// The body reads: the clip changes nothing.
#[track_caller]
fn clip_dropped(body: &str) {
    let s = ok(&square(body));
    assert!(!s.ids.is_empty(), "{body}");
}

/// A path under a clip of one rectangle `clip` (its attributes), inside a group that carries `group`.
fn clipped(path: &str, clip: &str, group: &str) -> String {
    format!(
        "<clipPath id=\"c\"><rect {clip}/></clipPath><g {group}><path fill=\"none\" stroke=\"black\" stroke-width=\"10\" \
         clip-path=\"url(#c)\" {path}/></g>"
    )
}

#[test]
fn a_miter_spike_past_half_the_width_is_painted_and_a_clip_that_cuts_it_is_kept() {
    clip_kept(&clipped(SPIKE, SHORT, ""));
    clip_dropped(&clipped(SPIKE, LONG, ""));
    // The corner is at the start of a closed figure.
    let closed = "d=\"M200 130 L100 160 L100 100 Z\"";
    clip_kept(&clipped(closed, SHORT, ""));
    clip_dropped(&clipped(closed, LONG, ""));
    // The control: an open figure has no corner where it starts.
    clip_dropped(&clipped("d=\"M200 130 L100 160 L100 100\"", SHORT, ""));
    // Control points that sit on an end give no direction, and the next one does.
    clip_kept(&clipped("d=\"M100 100 C100 100 200 130 200 130 L100 160\"", SHORT, ""));
    // A line of no length takes no part in a corner.
    clip_kept(&clipped("d=\"M100 100 L200 130 L200 130 L100 160\"", SHORT, ""));
}

#[test]
fn a_miter_spike_turns_and_grows_with_its_element() {
    // Turned a quarter turn about the corner, the spike points down, to y = 147.4. The clip is on the group around, which is not turned.
    let turned = |height: u32| {
        format!(
            "<clipPath id=\"c\"><rect x=\"150\" y=\"10\" width=\"100\" height=\"{height}\"/></clipPath><g clip-path=\"url(#c)\">\
             <path fill=\"none\" stroke=\"black\" stroke-width=\"10\" {SPIKE} transform=\"rotate(90 200 130)\"/></g>"
        )
    };
    clip_kept(&turned(130));
    clip_dropped(&turned(140));
    // At half size under a scale of 2 the picture is the same; the clip is read in the element's own units, which the scale doubles.
    let halved = "d=\"M50 50 L100 65 L50 80\" stroke-width=\"5\" transform=\"scale(2)\"";
    let own = |width: f64| format!("x=\"40\" y=\"40\" width=\"{width}\" height=\"50\"");
    let scaled =
        |clip: &str| format!("<clipPath id=\"c\"><rect {clip}/></clipPath><path fill=\"none\" stroke=\"black\" clip-path=\"url(#c)\" {halved}/>");
    clip_kept(&scaled(&own(65.0)));
    clip_dropped(&scaled(&own(70.0)));
}

#[test]
fn a_join_that_makes_no_spike_leaves_the_clip_to_change_nothing() {
    for plain in [
        "stroke-linejoin=\"round\"",
        "stroke-linejoin=\"bevel\"",
        // Under the 3.48 the corner needs, a miter is cut to a bevel.
        "stroke-miterlimit=\"3\"",
        "stroke-miterlimit=\"1\"",
    ] {
        clip_dropped(&clipped(SPIKE, SHORT, plain));
        clip_dropped(&clipped(&format!("{SPIKE} {plain}"), SHORT, ""));
    }
    // The limit is 4 where none is given, which allows 3.48; a limit above that does too.
    clip_kept(&clipped(SPIKE, SHORT, "stroke-miterlimit=\"3.5\""));
    clip_kept(&clipped(SPIKE, SHORT, "stroke-miterlimit=\"10\""));
    // A value that is no limit is ignored, as a browser ignores it, and the drawing still reads.
    for bad in ["-1", "wide", "4px"] {
        clip_kept(&clipped(SPIKE, SHORT, &format!("stroke-miterlimit=\"{bad}\"")));
    }
    // A corner too sharp for the limit is cut to a bevel; a straight one has no spike.
    clip_dropped(&clipped("d=\"M100 100 L200 105 L100 110\"", SHORT, ""));
    clip_dropped(&clipped("d=\"M100 100 L150 100 L200 100\"", SHORT, ""));
}

#[test]
fn a_miter_that_is_clipped_at_the_limit_reaches_that_far() {
    let clipped_at = |limit: &str, clip: &str| clipped(SPIKE, clip, &format!("stroke-linejoin=\"miter-clip\" stroke-miterlimit=\"{limit}\""));
    // Cut at 3 times half the width, 15 past the corner (x = 215), where a plain miter would be cut to a bevel.
    clip_kept(&clipped_at("3", SHORT));
    // Cut at 1.5 times, 7.5 past the corner (x = 207.5).
    clip_dropped(&clipped_at("1.5", SHORT));
    clip_kept(&clipped_at("1.5", "x=\"80\" y=\"80\" width=\"126\" height=\"100\""));
}

#[test]
fn a_miter_clipped_at_a_limit_of_one_still_passes_the_bevel() {
    // A fold on a slant at (200, 200): cut half the width past the corner, its end reaches x and y = 206.9, past the 205 of a bevel.
    let fold = "d=\"M100 100 L200 200 L110 100\"";
    let near = "x=\"80\" y=\"80\" width=\"126\" height=\"126\"";
    clip_kept(&clipped(fold, near, "stroke-linejoin=\"miter-clip\" stroke-miterlimit=\"1\""));
    clip_dropped(&clipped(fold, near, "stroke-miterlimit=\"1\""));
}

#[test]
fn a_clip_rectangle_of_a_negative_size_is_not_its_absolute_size() {
    let clip = |units: &str, rect: &str| {
        format!("<clipPath id=\"c\"{units}><rect {rect}/></clipPath><rect x=\"10\" y=\"10\" width=\"50\" height=\"50\" clip-path=\"url(#c)\"/>")
    };
    // The control: the same room, said forwards.
    clip_dropped(&clip("", "width=\"400\" height=\"400\""));
    clip_kept(&clip("", "x=\"400\" width=\"-400\" height=\"400\""));
    clip_kept(&clip("", "y=\"400\" width=\"400\" height=\"-400\""));
    clip_kept(&clip("", "x=\"400\" y=\"400\" width=\"-400\" height=\"-400\""));
    let boxed = " clipPathUnits=\"objectBoundingBox\"";
    clip_dropped(&clip(boxed, "width=\"1\" height=\"1\""));
    clip_kept(&clip(boxed, "x=\"1\" width=\"-1\" height=\"1\""));
    clip_kept(&clip(boxed, "y=\"1\" width=\"1\" height=\"-1\""));
    // A size of zero is no room at all.
    clip_kept(&clip("", "width=\"0\" height=\"400\""));
}

#[test]
fn a_use_of_an_svg_places_it_by_its_own_x_and_y() {
    let pin = |at: &str, own: &str| {
        let body =
            format!("<defs><svg id=\"s\" {at} width=\"100\" height=\"100\"><rect width=\"10\" height=\"10\"/></svg></defs><use href=\"#s\" {own}/>");
        let s = ok(&square(&body));
        let sheet = &top(&s)[0].sheet;
        (num(sheet, "PinX"), num(sheet, "PinY"))
    };
    let at = |got: (f64, f64), want: (f64, f64), what: &str| {
        close(got.0, want.0, what);
        close(got.1, want.1, what);
    };
    // The control: with no place of its own the copy is where the use puts it. The page's y goes up from its bottom.
    at(pin("", ""), (0.05, 3.95), "no place");
    at(pin("x=\"100\" y=\"50\"", ""), (1.05, 3.45), "the svg's place");
    at(pin("x=\"100\" y=\"50\"", "x=\"5\" y=\"5\""), (1.10, 3.40), "after the use's");
    // A share of the viewport the use stands in, 400 units wide.
    at(pin("x=\"25%\"", ""), (1.05, 3.95), "a share");
    // The svg's own transform moves what is placed by its x and y.
    at(pin("x=\"10\" transform=\"scale(2)\"", ""), (0.30, 3.90), "inside the svg's transform");
}

#[test]
fn an_inner_svg_with_an_auto_size_fills_what_holds_it() {
    let size = |body: &str| {
        let s = ok(&square(body));
        let sheet = &top(&s)[0].sheet;
        (num(sheet, "Width"), num(sheet, "Height"))
    };
    let inner = |attrs: &str| format!("<svg {attrs}><rect width=\"50%\" height=\"10%\"/></svg>");
    for attrs in ["", "width=\"auto\"", "height=\"auto\"", "width=\"auto\" height=\"auto\"", "width=\" auto \""] {
        let got = size(&inner(attrs));
        close(got.0, 2.0, attrs);
        close(got.1, 0.4, attrs);
    }
    // The control: a size said in units is that size.
    close(size(&inner("width=\"100\"")).0, 0.5, "a width");
    // A copy takes the whole of what holds it, and its own `auto` leaves the target's size.
    let copy =
        |target: &str, own: &str| format!("<defs><svg id=\"s\" {target}><rect width=\"50%\" height=\"10%\"/></svg></defs><use href=\"#s\" {own}/>");
    close(size(&copy("width=\"auto\"", "")).0, 2.0, "the target's auto");
    close(size(&copy("width=\"100\"", "width=\"auto\"")).0, 0.5, "the use's auto");
    // Only a size may be `auto`.
    assert!(matches!(refused(&square(&inner("x=\"auto\""))), ReadError::Malformed { element: "svg", .. }));
}

#[test]
fn a_clip_paths_own_clip_path_cuts_with_it() {
    let shape = "<rect x=\"10\" y=\"10\" width=\"50\" height=\"50\" clip-path=\"url(#c)\"/>";
    let with = |attrs: &str, extra: &str| {
        format!(
            "{extra}<clipPath id=\"big\"><rect width=\"400\" height=\"400\"/></clipPath>\
             <clipPath id=\"small\"><rect width=\"20\" height=\"20\"/></clipPath>\
             <clipPath id=\"c\" {attrs}><rect width=\"400\" height=\"400\"/></clipPath>{shape}"
        )
    };
    clip_dropped(&with("", ""));
    clip_kept(&with("clip-path=\"url(#small)\"", ""));
    clip_kept(&with("style=\"clip-path:url(#small)\"", ""));
    clip_kept(&with("class=\"k\"", "<style>.k{clip-path:url(#small)}</style>"));
    clip_dropped(&with("clip-path=\"url(#big)\"", ""));
    clip_dropped(&with("clip-path=\"none\"", ""));
    // A style says none over the attribute.
    clip_dropped(&with("clip-path=\"url(#small)\" style=\"clip-path:none\"", ""));
    // A clip path that names itself is not known to change nothing, and neither is one that names a clip path of another file.
    clip_kept(&with("clip-path=\"url(#c)\"", ""));
    clip_kept(&with("clip-path=\"url(other.svg#c)\"", ""));
    // A reference to nothing, or to what is no clip path, clips nothing (CSS Masking 1).
    clip_dropped(&with("clip-path=\"url(#missing)\"", ""));
    clip_dropped(&with("clip-path=\"url(#g)\"", "<g id=\"g\"/>"));
    // The clip path's one rectangle may itself be clipped, by a style too.
    let child = |attrs: &str| {
        format!(
            "<clipPath id=\"small\"><rect width=\"20\" height=\"20\"/></clipPath>\
             <clipPath id=\"c\"><rect width=\"400\" height=\"400\" {attrs}/></clipPath>{shape}"
        )
    };
    clip_kept(&child("style=\"clip-path:url(#small)\""));
}

#[test]
fn a_chain_of_clip_paths_is_followed_to_a_bound() {
    // `links` clip paths, each naming the next; the last one's rectangle is `last`.
    let chain = |links: u32, last: &str| {
        let mut defs = String::new();
        for i in 0..links {
            let next = if i + 1 < links { format!("clip-path=\"url(#c{})\"", i + 1) } else { String::new() };
            let rect = if i + 1 < links { "width=\"400\" height=\"400\"" } else { last };
            let id = if i == 0 { "c".to_owned() } else { format!("c{i}") };
            defs.push_str(&format!("<clipPath id=\"{id}\" {next}><rect {rect}/></clipPath>"));
        }
        format!("{defs}<rect x=\"10\" y=\"10\" width=\"50\" height=\"50\" clip-path=\"url(#c)\"/>")
    };
    clip_dropped(&chain(3, "width=\"400\" height=\"400\""));
    clip_kept(&chain(3, "width=\"20\" height=\"20\""));
    clip_dropped(&chain(8, "width=\"400\" height=\"400\""));
    clip_kept(&chain(9, "width=\"400\" height=\"400\""));
}

#[test]
fn a_nested_clip_is_held_whether_or_not_the_transform_of_the_one_that_names_it_moves_it() {
    let nested = |transform: &str, inner: &str| {
        format!(
            "<clipPath id=\"d\"><rect {inner}/></clipPath><clipPath id=\"c\" clip-path=\"url(#d)\" {transform}>\
             <rect x=\"-400\" y=\"-400\" width=\"1200\" height=\"1200\"/></clipPath>\
             <rect x=\"10\" y=\"10\" width=\"50\" height=\"50\" clip-path=\"url(#c)\"/>"
        )
    };
    let here = "width=\"100\" height=\"100\"";
    clip_dropped(&nested("", here));
    // Held where the element is, and not once moved by the transform: viewers differ, so the clip is kept.
    clip_kept(&nested("transform=\"translate(200 0)\"", here));
    clip_dropped(&nested("transform=\"translate(200 0)\"", "x=\"-200\" width=\"600\" height=\"400\""));
}
