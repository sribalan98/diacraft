//! The theme colour sets: the 24 palettes, `theme.list`'s `color_sets`, `theme.color_set` and what a save keeps of one. Everything goes through `Session::execute`
//! as the control channel calls it. The names and values below are the approved ones of the two palette boards (six accents, the light and the dark background, the text on light
//! and the text on dark); the colours a shape takes are worked out here by the own words (tint in linear light) and not by the code under test.

use std::sync::Arc;

use diacraft_color::SchemeSlot;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, SheetRef, Theme, Value as CellValue, WriteOrigin};
use diacraft_engine::{EngineError, Session, theme};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::formatting::shape_cells::format::render;
use crate::support::odg_build::Dir;
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// The rows of `palettes-01` then `palettes-02`, left to right and top to bottom.
#[rustfmt::skip]
const APPROVED: [Approved; 24] = [
    Approved {
        name: "Brine Ledger",
        motif: "A tidal pool and three ripples.",
        inks: ["#007A8C", "#304F59", "#76ACA7", "#E3B47D", "#B7664E", "#77865C", "#F4EFE3", "#182F34", "#132A2D", "#F7F0DF"],
    },
    Approved {
        name: "Fennel Bank",
        motif: "Reeds rising from two flat marsh islands.",
        inks: ["#536D46", "#93A553", "#D7AD54", "#A66845", "#638489", "#344F55", "#F3F1DF", "#253126", "#252D20", "#F4F2DF"],
    },
    Approved {
        name: "Copper Flake",
        motif: "A triangular ridge with a low circular sun.",
        inks: ["#A1543B", "#CA875A", "#D4AC66", "#486E72", "#8D9990", "#5C4450", "#F5EADF", "#342825", "#30231F", "#FAEDE2"],
    },
    Approved {
        name: "Rain Quire",
        motif: "Three rain bands over stepped hills.",
        inks: ["#4D638A", "#8199AC", "#BEBED0", "#836286", "#C78868", "#50665F", "#F0EEF2", "#27293C", "#242735", "#F4F1F7"],
    },
    Approved {
        name: "Dune Lichen",
        motif: "Overlapping dunes and one disk.",
        inks: ["#857443", "#B49D5D", "#C47751", "#72856C", "#487986", "#554D42", "#F5EEDA", "#363228", "#342D23", "#F8F1DC"],
    },
    Approved {
        name: "Cove Amethyst",
        motif: "Angular cove and a purple moon.",
        inks: ["#675381", "#9A7B9F", "#CB9A94", "#639393", "#3F7179", "#B8A459", "#F2EAF0", "#30283B", "#2D2233", "#F9F0F7"],
    },
    Approved {
        name: "Blue Moraine",
        motif: "A blocklike ice ridge above a lake.",
        inks: ["#355A78", "#5E8596", "#90A79F", "#AEA576", "#C57D54", "#776A80", "#E9EFF1", "#1F303D", "#1F2B34", "#F0F5F3"],
    },
    Approved {
        name: "Willow Ash",
        motif: "Three pointed leaf silhouettes.",
        inks: ["#63715C", "#89967A", "#AA936D", "#BD7051", "#596B83", "#775D5C", "#F0EEE5", "#2C332D", "#2C302A", "#F6F2E6"],
    },
    Approved {
        name: "Madder Creek",
        motif: "A rose-colored river in two flanking banks.",
        inks: ["#994F58", "#C47975", "#D4A66A", "#647B72", "#3E737D", "#534B65", "#F6ECE4", "#38272C", "#322329", "#FBF0E7"],
    },
    Approved {
        name: "Kelp Lantern",
        motif: "A tapered pier with one warm round sun.",
        inks: ["#176C6B", "#468F79", "#84A66F", "#DFAB50", "#BA7554", "#566181", "#EAF0E2", "#1D3431", "#1F2D29", "#F0F6E8"],
    },
    Approved {
        name: "Shale Page",
        motif: "Three layers of fractured horizontal slate.",
        inks: ["#495667", "#75808C", "#9EABAA", "#CE9F76", "#9D6266", "#73794F", "#F1EFEA", "#282E36", "#252C32", "#F6F3EF"],
    },
    Approved {
        name: "Saffron Inlet",
        motif: "One ochre wedge of hillside descending to the sea.",
        inks: ["#A46B28", "#C79037", "#E0B770", "#486F74", "#668C8C", "#7B596D", "#F7EEDE", "#3B3025", "#32291F", "#FAF3DF"],
    },
    Approved {
        name: "Night Reed",
        motif: "A low dark marshland with three reed blades.",
        inks: ["#365856", "#5C8074", "#91A48A", "#D2A357", "#9B6566", "#5C5D7F", "#ECF0E6", "#1B2B2B", "#1F2B29", "#F1F3E7"],
    },
    Approved {
        name: "Ice Quill",
        motif: "A triangular shard and two snow shelves.",
        inks: ["#3F7893", "#71A1AE", "#ABC8C3", "#9D83A4", "#B67E69", "#67718C", "#EDF3F2", "#21343C", "#203039", "#F4FAF7"],
    },
    Approved {
        name: "Ember Folio",
        motif: "Two ember colored folded parallelograms.",
        inks: ["#9F4D36", "#CD6945", "#DEA45E", "#647457", "#3F657A", "#795F74", "#F6EBDD", "#372724", "#30221E", "#F9F0DF"],
    },
    Approved {
        name: "Sedge Current",
        motif: "Long horizontal river and an island of reeds.",
        inks: ["#527A68", "#739B85", "#9BB892", "#BCA464", "#9A694E", "#536C83", "#ECF0E4", "#24362E", "#233128", "#F3F6E8"],
    },
    Approved {
        name: "Gull Indigo",
        motif: "A shallow indigo ridge and two open chevrons in the sky.",
        inks: ["#545E8B", "#7A83AC", "#A0A5C0", "#C18179", "#B1A668", "#5B8785", "#EFEDF4", "#292D43", "#272A3A", "#F5F2F8"],
    },
    Approved {
        name: "Ochre Pier",
        motif: "A low pier made of rectangles on three posts.",
        inks: ["#98723E", "#C0955D", "#D7B786", "#497577", "#789484", "#865E66", "#F6F0E2", "#382F25", "#30291F", "#FBF3E4"],
    },
    Approved {
        name: "Plum Tidemark",
        motif: "Overlapping plum waves and one circular moon.",
        inks: ["#78516C", "#A06D82", "#C99A91", "#698981", "#446B75", "#B19E64", "#F4EBEE", "#362835", "#30232B", "#F9EFF2"],
    },
    Approved {
        name: "Stone Orchard",
        motif: "Three geometric tree crowns over a slab.",
        inks: ["#616A69", "#8D9485", "#AAB18C", "#A78262", "#B46756", "#4E7080", "#F0EFE6", "#2C3333", "#28302F", "#F6F4E8"],
    },
    Approved {
        name: "Muslin Harbor",
        motif: "A paper-fold sail above a quiet horizon.",
        inks: ["#837764", "#B4A085", "#D2B998", "#5A8583", "#526D8A", "#A36756", "#F6F0E7", "#38342F", "#302C27", "#FCF6EB"],
    },
    Approved {
        name: "Frost Moss",
        motif: "Two flat mist banks with a moss-covered rock.",
        inks: ["#557F76", "#7CA197", "#A6BFB1", "#8A96AD", "#AD796A", "#B99F64", "#ECF2EC", "#263734", "#22312D", "#F3F8F0"],
    },
    Approved {
        name: "Shell Kiln",
        motif: "A terracotta arc beside a pale disk.",
        inks: ["#A55D52", "#C77D67", "#DFA48B", "#6F8E8B", "#435D70", "#90805A", "#F7EEE5", "#3B2A28", "#352720", "#FBEFE4"],
    },
    Approved {
        name: "Lantern Sound",
        motif: "A dark horizon, a tall teal post and one ochre sun.",
        inks: ["#1B7580", "#4D969C", "#83B9AC", "#DAB366", "#C78155", "#696180", "#EDF1E8", "#20363B", "#233034", "#F5F6E9"],
    },
];

/// One approved row: the name, the stated motif, then six accents, the light background, the dark background, the text on light and the text on dark.
struct Approved {
    name: &'static str,
    motif: &'static str,
    inks: [&'static str; 10],
}

// ---- colours, from the words of the spec ------------------------------------------------------------------------------------------------

#[expect(clippy::cast_possible_truncation, reason = "the test's colour is six hex digits")]
fn channels(hex: &str) -> (u8, u8, u8) {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    ((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn lin(c: u8) -> f64 {
    let x = f64::from(c) / 255.0;
    if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a channel is rounded and clamped to 0 to 255")]
fn enc(l: f64) -> u8 {
    let x = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (x * 255.0).round().clamp(0.0, 255.0) as u8
}

/// `tint` of `k`: each channel in linear light, `lin(c) * k + (1 - k)`.
fn tint(hex: &str, k: f64) -> String {
    let (r, g, b) = channels(hex);
    let t = |c: u8| enc(lin(c) * k + (1.0 - k));
    format!("#{:02x}{:02x}{:02x}", t(r), t(g), t(b))
}

fn luminance(hex: &str) -> f64 {
    let (r, g, b) = channels(hex);
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// WCAG contrast ratio, 1 to 21.
fn contrast(a: &str, b: &str) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn lower(hex: &str) -> String {
    hex.to_ascii_lowercase()
}

/// The id a set's name gives: lower case, the space an underscore.
fn id_of(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "_")
}

fn scheme_of(row: usize) -> u32 {
    1101 + u32::try_from(row).unwrap()
}

/// The accents that read best on the light background, best first, ties in accent order: the project's rule for the two link slots.
fn link_accents(inks: &[&str; 10]) -> (usize, usize) {
    let light = inks[6];
    let mut order: Vec<usize> = (0..6).collect();
    order.sort_by(|a, b| contrast(inks[*b], light).total_cmp(&contrast(inks[*a], light)).then(a.cmp(b)));
    (order[0], order[1])
}

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

fn sets(s: &mut Session) -> Vec<Value> {
    run(s, "theme.list", json!({}))["color_sets"].as_array().expect("theme.list names the colour sets").clone()
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

/// A look without the shape's number: a file may number a shape anew.
fn without_id(mut look: Value) -> Value {
    if let Some(map) = look.as_object_mut() {
        map.remove("id");
    }
    look
}

fn page_of(s: &mut Session, page: u32) -> Value {
    run(s, "theme.list", json!({"page": page}))["page"].clone()
}

fn selection(s: &Session, page: u32) -> [u32; 7] {
    theme::selection_of(doc(s), page).unwrap().numbers()
}

/// The theme part of the drawing whose colour scheme has number `n`.
fn part_with_colours(d: &Document, n: u32) -> &Theme {
    d.themes.iter().map(Arc::as_ref).find(|t| t.color_scheme_id.as_ref().is_some_and(|i| i.scheme_enum == n)).unwrap_or_else(|| panic!("no part {n}"))
}

fn slot(t: &Theme, slot: SchemeSlot) -> String {
    let c = t.slot_colour(slot).unwrap_or_else(|| panic!("{slot:?}"));
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

/// Every slot of the part, as the approved row asks: the six accents, dk1 the text on light, lt1 the light background, dk2 the dark background, lt2 the text on dark, the theme's
/// background the light background, and the two link slots the rule's.
fn assert_part(t: &Theme, row: &Approved) {
    let accents = [SchemeSlot::Accent1, SchemeSlot::Accent2, SchemeSlot::Accent3, SchemeSlot::Accent4, SchemeSlot::Accent5, SchemeSlot::Accent6];
    for (n, s) in accents.into_iter().enumerate() {
        assert_eq!(slot(t, s), lower(row.inks[n]), "{}: accent {}", row.name, n + 1);
    }
    assert_eq!(slot(t, SchemeSlot::Dk1), lower(row.inks[8]), "{}: text on light", row.name);
    assert_eq!(slot(t, SchemeSlot::Lt1), lower(row.inks[6]), "{}: light background", row.name);
    assert_eq!(slot(t, SchemeSlot::Dk2), lower(row.inks[7]), "{}: dark background", row.name);
    assert_eq!(slot(t, SchemeSlot::Lt2), lower(row.inks[9]), "{}: text on dark", row.name);
    let (link, followed) = link_accents(&row.inks);
    assert_eq!(slot(t, SchemeSlot::Hlink), lower(row.inks[link]), "{}: link", row.name);
    assert_eq!(slot(t, SchemeSlot::FolHlink), lower(row.inks[followed]), "{}: followed link", row.name);
    let background = t.entries.background.map(|c| format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b));
    assert_eq!(background, Some(lower(row.inks[6])), "{}: the theme's background", row.name);
}

/// The swatches of `theme.colors` for `page`: the top row of the Light, Dark and six accent columns.
fn swatches(s: &mut Session, page: u32) -> Vec<(String, String)> {
    let p = run(s, "theme.colors", json!({"page": page}));
    p["theme_colors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["slot"].as_str().unwrap().to_owned(), c["swatches"][0]["hex"].as_str().unwrap().to_owned()))
        .collect()
}

fn assert_swatches(s: &mut Session, page: u32, row: &Approved) {
    let shown = swatches(s, page);
    let of = |name: &str| shown.iter().find(|(slot, _)| slot == name).map(|(_, hex)| hex.clone()).unwrap_or_else(|| panic!("{name}"));
    assert_eq!(of("light"), lower(row.inks[6]), "{}: Light swatch", row.name);
    assert_eq!(of("dark"), lower(row.inks[8]), "{}: Dark swatch", row.name);
    for n in 0..6 {
        assert_eq!(of(&format!("accent{}", n + 1)), lower(row.inks[n]), "{}: accent {} swatch", row.name, n + 1);
    }
}

// ---- the catalogue ----------------------------------------------------------------------------------------------------------------------

#[test]
fn theme_list_names_the_24_colour_sets_with_the_values_of_the_approved_boards_and_keeps_the_themes() {
    let mut s = Session::isolated();
    let r = s.execute("theme.list", &json!({})).unwrap();
    let found = r["color_sets"].as_array().expect("theme.list names the colour sets");
    assert_eq!(found.len(), 24);
    for (i, (set, row)) in found.iter().zip(&APPROVED).enumerate() {
        assert_eq!(set["name"], row.name);
        assert_eq!(set["id"], id_of(row.name).as_str(), "{}", row.name);
        assert_eq!(set["scheme"], scheme_of(i), "{}", row.name);
        assert_eq!(set["motif"], row.motif, "{}", row.name);
        assert_eq!(set["in_drawing"], false);
        let c = &set["colours"];
        let accents: Vec<String> = c["accents"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect();
        assert_eq!(accents, row.inks[..6].iter().map(|h| lower(h)).collect::<Vec<_>>(), "{}", row.name);
        for (key, at) in [("light_background", 6), ("dark_background", 7), ("text_on_light", 8), ("text_on_dark", 9)] {
            assert_eq!(c[key], lower(row.inks[at]).as_str(), "{}: {key}", row.name);
        }
        let (link, followed) = link_accents(&row.inks);
        assert_eq!(c["hyperlink"], lower(row.inks[link]).as_str(), "{}", row.name);
        assert_eq!(c["followed_hyperlink"], lower(row.inks[followed]).as_str(), "{}", row.name);
        let variants = set["variants"].as_array().unwrap();
        assert_eq!(variants.len(), 4, "{}: the colour variants a page can pick", row.name);
    }
    // The names and the value tuples are 24 different ones, and the numbers do not meet those of the themes.
    let names: std::collections::BTreeSet<&str> = APPROVED.iter().map(|a| a.name).collect();
    let tuples: std::collections::BTreeSet<[&str; 10]> = APPROVED.iter().map(|a| a.inks).collect();
    assert_eq!((names.len(), tuples.len()), (24, 24));
    // The themes are the five of the Themes gallery, with their ids and numbers: a colour set is no theme and no theme moved.
    let themes: Vec<(&str, u64)> =
        r["themes"].as_array().unwrap().iter().map(|t| (t["id"].as_str().unwrap(), t["scheme"].as_u64().unwrap())).collect();
    assert_eq!(themes, [("tidepool", 1001), ("fernwood", 1002), ("cinderglow", 1003), ("inkstone", 1004), ("plumline", 1005)]);
}

#[test]
fn every_colour_set_pairs_each_text_with_its_own_background_in_both_modes() {
    for row in &APPROVED {
        let (light, dark, on_light, on_dark) = (row.inks[6], row.inks[7], row.inks[8], row.inks[9]);
        assert!(contrast(on_light, light) >= 4.5, "{}: text on light {:.2}", row.name, contrast(on_light, light));
        assert!(contrast(on_dark, dark) >= 4.5, "{}: text on dark {:.2}", row.name, contrast(on_dark, dark));
        assert!(luminance(light) > luminance(dark), "{}", row.name);
    }
    // The theme part of each set holds the pairs in the slots a format has for them: the first pair in dk1 and lt1, the second in dk2 and lt2.
    let mut s = blank_session();
    for row in &APPROVED {
        run(&mut s, "theme.color_set", json!({"set": id_of(row.name)}));
        let part = part_with_colours(doc(&s), scheme_of(APPROVED.iter().position(|a| a.name == row.name).unwrap()));
        assert_part(part, row);
        assert!(contrast(&slot(part, SchemeSlot::Dk1), &slot(part, SchemeSlot::Lt1)) >= 4.5, "{}", row.name);
        assert!(contrast(&slot(part, SchemeSlot::Lt2), &slot(part, SchemeSlot::Dk2)) >= 4.5, "{}", row.name);
    }
    assert_eq!(doc(&s).themes.len(), 24, "one part for each set, and each only once");
}

// ---- applying ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_colour_set_on_a_page_with_no_theme_gives_it_the_colours_and_one_undo_takes_them_back() {
    for (i, row) in APPROVED.iter().enumerate() {
        let (mut s, n) = (blank_session(), scheme_of(i));
        let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
        let blank = doc(&s).clone();
        let before = look(&mut s, id);
        let steps = s.history().unwrap().undo_len();
        let r = run(&mut s, "theme.color_set", json!({"set": id_of(row.name)}));
        assert_eq!(r["color_set"], id_of(row.name).as_str());
        assert_eq!((r["pages"].clone(), r["changed_pages"].clone()), (json!([1]), json!([1])), "{}", row.name);
        assert_eq!((r["theme_added"].clone(), r["style_added"].clone()), (json!(true), json!(true)), "{}", row.name);
        assert_eq!(r["shapes_linked"], 3, "the line, fill and text families of the one shape");
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{}: one step", row.name);
        // The page had no theme, so it takes the set's own formats and fonts with the colours: every selector holds the set's number.
        assert_eq!(selection(&s, 1), [n, n, n, n, n, 0, 0], "{}", row.name);
        assert_eq!(doc(&s).themes.len(), 1);
        assert_part(part_with_colours(doc(&s), n), row);
        assert_swatches(&mut s, 1, row);
        // What the shape draws: a pale tint of the first accent inside, the text in the text-on-light colour.
        let l = look(&mut s, id);
        assert_eq!(l["fill"], tint(row.inks[0], 0.4).as_str(), "{}: {l}", row.name);
        assert_eq!(l["color"], lower(row.inks[8]).as_str(), "{}: {l}", row.name);
        let p = page_of(&mut s, 1);
        assert_eq!(p["color_set"], id_of(row.name).as_str(), "{}: {p}", row.name);
        assert_eq!(p["layout_theme"], Value::Null, "{}: no theme of the Themes gallery gives the formats", row.name);
        assert!(!format!("{:?}", render(&s).skipped).contains("ThemeUnanswered"), "{}: the theme answers every cell", row.name);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), &blank, "{}: one undo gives the blank drawing back", row.name);
        assert_eq!(look(&mut s, id), before, "{}", row.name);
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(selection(&s, 1), [n, n, n, n, n, 0, 0], "{}", row.name);
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_colour_set_on_a_themed_page_changes_the_colours_and_keeps_the_theme_for_everything_else() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 3}));
    let before = look(&mut s, id);
    let drawing = doc(&s).clone();
    let r = run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    assert_eq!((r["theme_added"].clone(), r["style_added"].clone()), (json!(true), json!(false)));
    // The colour scheme is the set's; the theme, effects, connectors, fonts and the style variant stay Tidepool's, and the colour variant starts again at the set's own order.
    assert_eq!(selection(&s, 1), [1001, 1102, 1001, 1001, 1001, 0, 3]);
    let after = look(&mut s, id);
    let row = &APPROVED[1];
    assert_ne!(after["fill"], before["fill"], "the colours changed");
    assert_eq!(after["font"], before["font"], "the fonts are the theme's");
    assert_eq!(after["weight"], before["weight"], "the line is as heavy as the theme's style variant makes it");
    assert_eq!(after["rounding"], before["rounding"], "and as round");
    assert_swatches(&mut s, 1, row);
    let p = page_of(&mut s, 1);
    assert_eq!(p["theme"], "custom", "the page is no longer one theme of the gallery");
    assert_eq!((p["color_set"].clone(), p["layout_theme"].clone()), (json!("fennel_bank"), json!("tidepool")));
    assert_eq!((p["colors"].clone(), p["styles"].clone()), (json!(0), json!(3)));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &drawing, "one undo gives the themed drawing back");
    // A variant afterwards picks among the set's own colour variants, and the theme's style variants.
    run(&mut s, "edit.redo", json!({}));
    run(&mut s, "theme.variant", json!({"colors": 1}));
    assert_eq!(selection(&s, 1), [1001, 1102, 1001, 1001, 1001, 1, 3]);
    let sets = sets(&mut s);
    let shifted: Vec<String> = sets[1]["variants"][1]["colours"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect();
    let variant = run(&mut s, "theme.colors", json!({}));
    let shown: Vec<String> = variant["variant_colors"].as_array().unwrap().iter().map(|v| v["hex"].as_str().unwrap().to_owned()).collect();
    assert_eq!(shown, shifted);
    // A theme applied afterwards gives the page the theme's own colours again.
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(selection(&s, 1), [1001, 1001, 1001, 1001, 1001, 0, 0]);
    assert_eq!(page_of(&mut s, 1)["color_set"], Value::Null);
}

#[test]
fn what_a_person_set_stays_set_and_what_follows_the_theme_follows_the_set() {
    let mut s = blank_session();
    let fixed = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    let picked = drop_shape(&mut s, "rectangle", 5.0, 6.0);
    let own = drop_shape(&mut s, "rectangle", 8.0, 6.0);
    let locked = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut s, "shape.format", json!({"ids": [fixed], "fill": "#123456"}));
    run(&mut s, "shape.format", json!({"ids": [picked], "fill": "theme:accent2"}));
    // `own` holds a colour scheme number and an effect scheme number of its own (a shape pasted from a drawing with another theme); `locked` holds the same and a colour lock.
    s.edit("Test setup", |d| {
        let writes: Vec<(SheetRef, CellWrite)> =
            [(own, "ColorSchemeIndex", "40"), (own, "EffectSchemeIndex", "41"), (locked, "ColorSchemeIndex", "40"), (locked, "LockThemeColors", "1")]
                .into_iter()
                .map(|(id, name, value)| {
                    let at = d.find_shape(Owner::Page(1), id).unwrap();
                    (
                        SheetRef::Shape(at),
                        CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Value(CellValue::from_text(value)), origin: WriteOrigin::Drawing },
                    )
                })
                .collect();
        d.write_batch(writes).unwrap();
        Ok(())
    })
    .unwrap();
    let r = run(&mut s, "theme.color_set", json!({"set": "copper_flake"}));
    assert_eq!(r["cells_rewritten"], 1, "only the colour scheme of the shape that has one of its own and no lock: {r}");
    let cell = |s: &Session, id: u32, name: &str| {
        let d = doc(s);
        d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
    };
    assert_eq!(cell(&s, own, "ColorSchemeIndex").as_deref(), Some("1103"));
    assert_eq!(cell(&s, own, "EffectSchemeIndex").as_deref(), Some("41"), "a colour set rewrites no other scheme cell of a shape");
    assert_eq!(cell(&s, locked, "ColorSchemeIndex").as_deref(), Some("40"), "the lock holds it");
    assert_eq!(look(&mut s, fixed)["fill"], "#123456", "a colour a person chose stays");
    assert_eq!(look(&mut s, picked)["fill"], lower(APPROVED[2].inks[1]).as_str(), "a theme pick follows the set");
    // A new shape put on the page follows the set as it follows any theme.
    let new = drop_shape(&mut s, "ellipse", 5.0, 3.0);
    assert_eq!(look(&mut s, new)["fill"], tint(APPROVED[2].inks[0], 0.4).as_str());
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_on_a_locked_layer_is_passed_over_and_counted() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let r = run(&mut s, "theme.color_set", json!({"set": "rain_quire"}));
    assert_eq!(r["locked"], 1, "{r}");
    assert_eq!(r["shapes_linked"], 3, "{r}");
    let d = doc(&s);
    let links = |id: u32| d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.links;
    assert_eq!(links(b).fill, None, "no link is written into the shape on the locked layer");
    assert!(links(a).fill.is_some());
}

#[test]
fn scope_all_gives_every_page_the_set_and_the_same_set_again_is_no_step() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "Second"}));
    let second = doc(&s).pages.iter().nth(1).unwrap().id;
    run(&mut s, "theme.apply", json!({"theme": "fernwood", "page": second}));
    let r = run(&mut s, "theme.color_set", json!({"set": "dune_lichen", "scope": "all"}));
    assert_eq!(r["scope"], "all");
    assert_eq!(selection(&s, 1), [1105, 1105, 1105, 1105, 1105, 0, 0], "the page with no theme takes the whole set");
    assert_eq!(selection(&s, second), [1002, 1105, 1002, 1002, 1002, 0, 0], "the themed page keeps its theme's formats");
    // The call is journaled like any command, and nothing else of the session moves: no step, no revision, the drawing as it was.
    let (drawing, steps, revision) = (doc(&s).clone(), s.history().unwrap().undo_len(), s.revision());
    let again = run(&mut s, "theme.color_set", json!({"set": "dune_lichen", "scope": "all"}));
    assert_eq!(again["changed_pages"], json!([]));
    assert_eq!((doc(&s), s.history().unwrap().undo_len(), s.revision()), (&drawing, steps, revision), "a set a page already has is no step");
}

#[test]
fn a_drawings_own_theme_part_is_kept_as_it_is() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 3.0, 4.0);
    // A theme part another program brought: number 40, with an accent of its own.
    let bytes: Arc<[u8]> = Arc::from(
        String::from_utf8(theme::find("tidepool").unwrap().bytes.to_vec())
            .unwrap()
            .replace("schemeEnum=\"1001\"", "schemeEnum=\"40\"")
            .replace("1F8CA8", "123456")
            .into_bytes(),
    );
    let own = diacraft_vsdx::read_theme_part("theme1.xml", &bytes);
    let held = Arc::new(own);
    s.edit("Test setup", |d| {
        d.themes.push(held.clone());
        let writes = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"]
            .into_iter()
            .map(|name| CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Value(CellValue::from_text("40")), origin: WriteOrigin::Drawing })
            .collect();
        d.write_cells(&SheetRef::Page(1), writes).unwrap();
        Ok(())
    })
    .unwrap();
    run(&mut s, "theme.color_set", json!({"set": "willow_ash"}));
    assert_eq!(selection(&s, 1), [40, 1108, 40, 40, 40, 0, 0]);
    assert_eq!(doc(&s).themes.len(), 2);
    assert!(doc(&s).themes.get(0).unwrap().bytes == bytes, "the drawing's part is the one it had, byte for byte");
    // A part of the drawing's that holds the set's number as its colour scheme is used as it is, and none is written over.
    let mut t = blank_session();
    let taken: Arc<[u8]> = Arc::from(
        String::from_utf8(theme::find("tidepool").unwrap().bytes.to_vec())
            .unwrap()
            .replace("schemeEnum=\"1001\"", "schemeEnum=\"1101\"")
            .into_bytes(),
    );
    let part = Arc::new(diacraft_vsdx::read_theme_part("theme1.xml", &taken));
    t.edit("Test setup", |d| {
        d.themes.push(part.clone());
        Ok(())
    })
    .unwrap();
    let r = run(&mut t, "theme.color_set", json!({"set": "brine_ledger"}));
    assert_eq!(r["theme_added"], false);
    assert_eq!(doc(&t).themes.len(), 1);
    assert!(doc(&t).themes.get(0).unwrap().bytes == taken);
}

#[test]
fn bad_parameters_are_refused_in_words_and_change_nothing() {
    let mut s = blank_session();
    let before = snapshot(&s);
    for (params, want) in [
        (json!({}), "missing `set`"),
        (json!({"set": "nonesuch"}), "no colour set `nonesuch`"),
        (json!({"set": "tidepool"}), "no colour set `tidepool`"),
        (json!({"set": 7}), "must be text"),
        (json!({"set": "brine_ledger", "scope": "some"}), "`page` or `all`"),
        (json!({"set": "brine_ledger", "scope": "all", "page": 1}), "not both"),
        (json!({"set": "brine_ledger", "page": 99}), "no page 99"),
        (json!({"set": "brine_ledger", "variant": 1}), "unknown parameter"),
    ] {
        let e = s.execute("theme.color_set", &params).unwrap_err();
        assert!(bad_params_msg(&e).contains(want), "{params}: {e}");
        assert_eq!(snapshot(&s), before, "{params}");
    }
    let mut closed = Session::isolated();
    assert!(matches!(closed.execute("theme.color_set", &json!({"set": "brine_ledger"})), Err(EngineError::Disabled { .. })));
    // The id is matched without regard to case, as a theme's is.
    assert_eq!(run(&mut s, "theme.color_set", json!({"set": "Brine_Ledger"}))["color_set"], "brine_ledger");
}

#[test]
fn a_preview_of_a_set_shows_its_colours_and_changes_nothing() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let before = snapshot(&s);
    let r = run(&mut s, "theme.preview", json!({"color_set": "madder_creek", "ids": [id]}));
    assert_eq!((r["preview"].clone(), r["color_set"].clone()), (json!(true), json!("madder_creek")), "{r}");
    assert_eq!(r["shapes"][0]["fill"], tint(APPROVED[8].inks[0], 0.4).as_str(), "{r}");
    assert_eq!(snapshot(&s), before, "no step, no revision and no unsaved mark");
    for (params, want) in [
        (json!({"color_set": "madder_creek", "theme": "tidepool"}), "`color_set` goes alone"),
        (json!({"color_set": "madder_creek", "colors": 1}), "`color_set` goes alone"),
        (json!({"color_set": "madder_creek", "variant": 1}), "`color_set` goes alone"),
        (json!({"color_set": "none"}), "no colour set `none`"),
    ] {
        let e = s.execute("theme.preview", &params).unwrap_err();
        assert!(bad_params_msg(&e).contains(want), "{params}: {e}");
        assert_eq!(snapshot(&s), before);
    }
}

// ---- saving -----------------------------------------------------------------------------------------------------------------------------

/// What a save of this extension says of a drawing whose 24 shapes follow a theme, a plain theme of the gallery and no colour set: the save of a colour set says no more than that.
/// (An `.odg` says that the text settings the `Theme` style gives the new shapes have no attribute of its own, which is a limit of the `.odg` writer that a theme meets too.)
fn warnings_of_a_themed_drawing(extension: &str) -> Value {
    let dir = Dir::new();
    let mut s = blank_session();
    let mut pages = vec![1_u32];
    for n in 1..APPROVED.len() {
        run(&mut s, "page.add", json!({"name": format!("Set {n}")}));
        pages.push(doc(&s).pages.iter().next_back().unwrap().id);
    }
    for page in pages {
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0}));
        run(&mut s, "theme.apply", json!({"theme": "plumline", "page": page}));
    }
    run(&mut s, "file.save_as", json!({"path": dir.path(&format!("themed.{extension}"))}))["warnings"].clone()
}

/// A drawing with a page for each set, a rectangle on each, saved as `extension`, opened in a session of its own: every page still names its set, its part holds the exact colours,
/// and its shape looks as it did.
fn reopens_as(extension: &str) {
    let dir = Dir::new();
    let mut s = blank_session();
    let mut pages = vec![1_u32];
    for n in 1..APPROVED.len() {
        run(&mut s, "page.add", json!({"name": format!("Set {n}")}));
        pages.push(doc(&s).pages.iter().next_back().unwrap().id);
    }
    let mut shapes = Vec::new();
    for (row, page) in APPROVED.iter().zip(&pages) {
        let id = u32::try_from(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0}))["id"].as_u64().unwrap())
            .unwrap();
        // The first page has a theme underneath, so that a mixed selection is saved too.
        if row.name == APPROVED[0].name {
            run(&mut s, "theme.apply", json!({"theme": "plumline", "page": page}));
        }
        run(&mut s, "theme.color_set", json!({"set": id_of(row.name), "page": page}));
        shapes.push(id);
    }
    let mut before = Vec::with_capacity(shapes.len());
    for (id, page) in shapes.iter().zip(&pages) {
        before.push(without_id(run(&mut s, "shape.formatting", json!({"ids": [id], "page": page}))["shapes"][0].clone()));
    }
    let selected: Vec<[u32; 7]> = pages.iter().map(|p| selection(&s, *p)).collect();
    let path = dir.path(&format!("sets.{extension}"));
    let saved = run(&mut s, "file.save_as", json!({"path": path}));
    assert_eq!(saved["warnings"], warnings_of_a_themed_drawing(extension), "{extension}: {saved}");
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    let read: Vec<u32> = doc(&t).pages.iter().map(|p| p.id).collect();
    assert_eq!(read.len(), 24, "{extension}");
    for (i, (row, page)) in APPROVED.iter().zip(&read).enumerate() {
        assert_eq!(selection(&t, *page), selected[i], "{extension}: {}", row.name);
        assert_part(part_with_colours(doc(&t), scheme_of(i)), row);
        assert_eq!(page_of(&mut t, *page)["color_set"], id_of(row.name).as_str(), "{extension}: {}", row.name);
        assert_swatches(&mut t, *page, row);
        // A reader numbers the shapes its own way, so the one shape of the page is taken as it is.
        let shape =
            doc(&t).page(*page).and_then(|p| p.shapes.get(0)).map(|sh| sh.id).unwrap_or_else(|| panic!("{extension}: no shape on {}", row.name));
        let after = without_id(run(&mut t, "shape.formatting", json!({"ids": [shape], "page": page}))["shapes"][0].clone());
        assert_eq!(after, before[i], "{extension}: {}", row.name);
    }
    assert_eq!(check_session(&t), Ok(()), "{extension}");
}

#[test]
fn the_colour_sets_reopen_from_a_diacraft_file() {
    reopens_as("diacraft");
}

#[test]
fn the_colour_sets_reopen_from_a_vsdx_file() {
    reopens_as("vsdx");
}

#[test]
fn the_colour_sets_reopen_from_an_odg_file() {
    reopens_as("odg");
}

/// A colour set on a themed page changes the colours alone: a shape that does not follow the theme keeps the line weight it has.
#[test]
fn a_colour_set_on_a_themed_page_leaves_the_line_weight_of_a_shape_that_does_not_follow_the_theme() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 3}));
    s.edit("Test setup", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let mut shape = diacraft_doc::Shape::new(900);
        shape.kind = diacraft_doc::ShapeType::Shape;
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, value) in [("PinX", "3"), ("PinY", "3"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")] {
            sheet.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(CellValue::from_text(value)).with_unit("IN"));
        }
        page.shapes.push(Arc::new(shape));
        Ok(())
    })
    .unwrap();
    let before = look(&mut s, 900);
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    let after = look(&mut s, 900);
    assert_eq!(after["weight"], before["weight"], "the line weight is not a colour: {before} then {after}");
}
