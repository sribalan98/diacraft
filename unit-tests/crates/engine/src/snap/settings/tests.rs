use super::*;

pub(super) fn words(glue: Option<&str>, snap: Option<&str>, extensions: Option<&str>, dynamic: Option<&str>) -> SnapWords {
    let a = |s: Option<&str>| s.map(Arc::<str>::from);
    SnapWords { glue: a(glue), snap: a(snap), extensions: a(extensions), dynamic_grid: a(dynamic), angles: Vec::new() }
}

pub(super) fn doc_with(words: &SnapWords) -> Document {
    let mut doc = Document::new_blank();
    doc.set_snap_words(words);
    doc
}

/// The names of the options of `word` that are on.
fn on(s: &SnapSettings, word: Word) -> Vec<&'static str> {
    OPTIONS.iter().enumerate().filter(|(i, o)| o.home == Home::Word(word) && s.get(*i)).map(|(_, o)| o.name).collect()
}

#[test]
fn the_table_has_each_documented_flag_once_and_the_defaults_make_the_words_a_vsdx_file_has() {
    // Ten flags of SnapSettings, five of GlueSettings, thirteen of SnapExtensions; DynamicGridEnabled; the two switches are the part's.
    let count = |w: Word| OPTIONS.iter().filter(|o| o.home == Home::Word(w)).count();
    assert_eq!((count(Word::Snap), count(Word::Glue), count(Word::Extensions), count(Word::Dynamic)), (10, 5, 13, 1));
    assert_eq!(OPTIONS.iter().filter(|o| o.home == Home::Part).map(|o| o.name).collect::<Vec<_>>(), ["snap", "glue"]);
    let mut names: Vec<_> = OPTIONS.iter().map(|o| o.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), OPTIONS.len(), "no name twice");
    for word in [Word::Snap, Word::Glue, Word::Extensions] {
        let mut flags: Vec<i64> = OPTIONS.iter().filter(|o| o.home == Home::Word(word)).map(|o| o.flag).collect();
        let all = flags.len();
        flags.sort_unstable();
        flags.dedup();
        assert_eq!(flags.len(), all, "{word:?}: no flag twice");
        assert!(flags.iter().all(|f| f.count_ones() == 1), "{word:?}: each a single flag");
        assert!(!flags.contains(&32768), "{word:?}: the flag read as off is no option");
    }
    // The new drawing's words: the sums of the defaults (the sample values 65847, 9 and 34, and the 1).
    let w = SnapSettings::default().words();
    assert_eq!(
        (w.snap.as_deref(), w.glue.as_deref(), w.extensions.as_deref(), w.dynamic_grid.as_deref()),
        (Some("65847"), Some("9"), Some("34"), Some("1"))
    );
    assert_eq!(SnapSettings::from_words(&w), SnapSettings::default(), "and they read back as the defaults");
}

#[test]
fn a_document_with_no_words_and_no_part_has_the_defaults() {
    assert_eq!(SnapSettings::of(&Document::new_blank()), SnapSettings::default());
    assert_eq!(SnapSettings::of(&blank_drawing()), SnapSettings::default());
    let d = SnapSettings::default();
    assert!(d.snap && d.glue && d.ruler && d.grid && d.guides && d.snap_connection_points && d.glue_connection_points && d.glue_guides);
    assert!(d.dynamic_grid && d.intersections && d.snap_vertices && d.snap_geometry && d.ext_centre_axes && d.ext_linear);
    assert!(!d.alignment_box && !d.glue_geometry && !d.glue_handles && !d.glue_vertices && !d.snap_handles && !d.ext_isometric);
}

#[test]
fn every_documented_flag_is_read_from_its_word() {
    // 773 is the ruler, guides, outlines and the alignment box; 32800 is glue off with shape geometry kept.
    let s = SnapSettings::from_words(&words(None, Some("773"), None, None));
    assert_eq!(on(&s, Word::Snap), ["ruler", "guides", "snap_geometry", "alignment_box"]);
    let s = SnapSettings::from_words(&words(Some("32800"), None, None, None));
    assert_eq!(on(&s, Word::Glue), ["glue_geometry"]);
    assert!(s.glue, "32768 is kept and is not the switch");
    // One flag at a time, in each word: that option is on, every other option of the words is off, and the switches are the defaults.
    for (index, option) in OPTIONS.iter().enumerate() {
        let Home::Word(word) = option.home else { continue };
        if word == Word::Dynamic {
            continue;
        }
        let mut w = words(Some("0"), Some("0"), Some("0"), Some("0"));
        word.put(&mut w, option.flag.to_string());
        let s = SnapSettings::from_words(&w);
        for (j, other) in OPTIONS.iter().enumerate() {
            let expect = j == index || (other.home == Home::Part && other.default);
            assert_eq!(s.get(j), expect, "{} set alone, reading {}", option.name, other.name);
        }
    }
}

#[test]
fn a_boolean_word_takes_all_four_literals_and_anything_else_is_not_read() {
    for (text, expect) in [("true", true), ("1", true), ("false", false), ("0", false), (" 1 ", true)] {
        assert_eq!(SnapSettings::from_words(&words(None, None, None, Some(text))).dynamic_grid, expect, "{text}");
    }
    for text in ["yes", "2", "TRUE", "-1", ""] {
        assert_eq!(SnapSettings::from_words(&words(None, None, None, Some(text))).dynamic_grid, SnapSettings::default().dynamic_grid, "{text:?}");
    }
}

#[test]
fn a_word_that_is_not_a_number_is_a_word_that_is_absent() {
    for text in ["", "x", "1.5", "99999999999999999999", &"9".repeat(500)] {
        assert_eq!(SnapSettings::from_words(&words(Some(text), Some(text), Some(text), Some(text))), SnapSettings::default(), "{text:?}");
    }
}

#[test]
fn a_change_sets_or_clears_its_flag_and_leaves_every_other_bit_of_the_word() {
    // The sample word 65847 with unknown bits added: 64 and 128 (named by no page), 32768 (the flag read as off), and a bit past 32.
    let held = 65847 | 64 | 128 | 32768 | (1 << 40);
    let mut doc = doc_with(&words(Some("9"), Some(&held.to_string()), Some("34"), Some("1")));
    let was = SnapSettings::of(&doc);
    assert!(was.ruler && was.grid && was.snap && !was.alignment_box);
    assert!(SnapSettings { grid: false, alignment_box: true, snap_vertices: false, ..was }.apply(&mut doc));
    let now: i64 = doc.snap_words().snap.unwrap().parse().unwrap();
    assert_eq!(now, (held & !2 & !16) | 512, "flags 2 and 16 cleared, 512 set, nothing else");
    let after = doc.snap_words();
    assert_eq!((after.glue.as_deref(), after.extensions.as_deref(), after.dynamic_grid.as_deref()), (Some("9"), Some("34"), Some("1")));
    assert!(doc.diacraft.is_none(), "no part for options of the words");
    // Back again.
    assert!(was.apply(&mut doc));
    assert_eq!(doc.snap_words().snap.as_deref(), Some(held.to_string().as_str()));
}

#[test]
fn each_word_changes_alone() {
    let all = words(Some("9"), Some("65847"), Some("34"), Some("1"));
    for (option, word, expect) in [
        ("glue_geometry", Word::Glue, "41"),
        ("glue_connection_points", Word::Glue, "1"),
        ("ext_isometric", Word::Extensions, "4130"),
        ("ext_linear", Word::Extensions, "2"),
        ("alignment_box", Word::Snap, "66359"),
        ("dynamic_grid", Word::Dynamic, "0"),
    ] {
        let mut doc = doc_with(&all);
        let mut s = SnapSettings::of(&doc);
        let index = SnapSettings::index_of(option).unwrap();
        s.put(index, !s.get(index));
        assert!(s.apply(&mut doc), "{option}");
        let after = doc.snap_words();
        for other in Word::ALL {
            if other == word {
                assert_eq!(other.text(&after), Some(expect), "{option}");
            } else {
                assert_eq!(other.text(&after), other.text(&all), "{option} left {other:?} alone");
            }
        }
        assert_eq!(SnapSettings::of(&doc), s, "{option} reads back");
    }
}

#[test]
fn a_boolean_is_written_one_or_zero_and_a_literal_that_already_says_it_stays() {
    let mut doc = doc_with(&words(None, None, None, Some("true")));
    assert!(SnapSettings { grid: false, ..SnapSettings::of(&doc) }.apply(&mut doc));
    assert_eq!(doc.snap_words().dynamic_grid.as_deref(), Some("true"), "not an option of that word that moved");
    assert!(SnapSettings { dynamic_grid: false, ..SnapSettings::of(&doc) }.apply(&mut doc));
    assert_eq!(doc.snap_words().dynamic_grid.as_deref(), Some("0"));
    assert!(SnapSettings { dynamic_grid: true, ..SnapSettings::of(&doc) }.apply(&mut doc));
    assert_eq!(doc.snap_words().dynamic_grid.as_deref(), Some("1"));
}

#[test]
fn a_word_the_file_lacks_is_made_from_the_flags_and_only_when_one_of_its_options_changes() {
    let mut doc = Document::new_blank();
    assert!(SnapSettings::default().apply(&mut doc));
    assert_eq!(doc.snap_words(), SnapWords::default(), "nothing moved, nothing written");
    // A grid change makes SnapSettings from the settings' flags (the defaults' 65847 less the grid), and no other word.
    assert!(SnapSettings { grid: false, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.snap_words().snap.as_deref(), Some("65845"));
    assert!(doc.snap_words().glue.is_none() && doc.snap_words().dynamic_grid.is_none() && doc.snap_words().extensions.is_none());
    // An empty word is made too.
    let mut doc = doc_with(&words(None, Some(""), None, None));
    assert!(SnapSettings { ruler: false, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.snap_words().snap.as_deref(), Some("65846"));
}

#[test]
fn a_word_that_is_text_is_left_alone_and_a_change_to_one_of_its_options_is_refused() {
    let mut doc = doc_with(&words(Some("9"), Some("junk"), Some("34"), Some("maybe")));
    let kept = doc.snap_words();
    assert!(!SnapSettings { ruler: false, ..SnapSettings::default() }.apply(&mut doc), "refused");
    assert!(!SnapSettings { dynamic_grid: false, ..SnapSettings::default() }.apply(&mut doc), "refused");
    assert_eq!(doc.snap_words(), kept);
    assert!(doc.diacraft.is_none(), "and a refused change writes nothing of the part either");
    assert!(!SnapSettings { ruler: false, glue: false, ..SnapSettings::default() }.apply(&mut doc));
    assert!(doc.diacraft.is_none());
    // An option of another word still changes.
    assert!(SnapSettings { glue_geometry: true, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.snap_words().glue.as_deref(), Some("41"));
}

#[test]
fn a_word_that_is_negative_or_past_32_bits_keeps_every_bit_it_holds() {
    for (word, grid_off) in [("-1", "-3"), ("4294967299", "4294967297"), ("-4294967296", "-4294967296")] {
        let mut doc = doc_with(&words(None, Some(word), None, None));
        let s = SnapSettings::of(&doc);
        if s.grid {
            assert!(SnapSettings { grid: false, ..s }.apply(&mut doc), "{word}");
            assert_eq!(doc.snap_words().snap.as_deref(), Some(grid_off), "{word}: grid off");
        } else {
            assert!(SnapSettings { grid: true, ..s }.apply(&mut doc), "{word}");
            assert_eq!(doc.snap_words().snap.as_deref(), Some("-4294967294"));
        }
    }
    let mut doc = doc_with(&words(None, Some("99999999999999999999"), None, None));
    assert!(!SnapSettings { grid: false, ..SnapSettings::default() }.apply(&mut doc));
}

#[test]
fn a_part_gives_the_switches_and_the_strengths_and_no_option_of_a_word() {
    // The options of the words are the file's own. An attribute of the part for one of them is not read (no compatibility with older
    // DiaCraft), and the next change writes the child without it.
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child("snap", Some(&[("snap", "0"), ("alignment_box", "1"), ("guides", "0"), ("dynamic_grid", "0")])));
    let was = SnapSettings::of(&doc);
    assert_eq!(was, SnapSettings { snap: false, ..SnapSettings::default() });
    assert!(SnapSettings { glue: false, ..was }.apply(&mut doc));
    let held: Vec<(&str, &str)> = doc.diacraft_child("snap").unwrap().attrs.iter().collect();
    assert_eq!(held, [("snap", "0"), ("glue", "0")]);
    assert_eq!(doc.snap_words(), SnapWords::default(), "no word is made from what the part held");
}

#[test]
fn a_part_of_another_version_reads_as_the_defaults_and_is_not_changed() {
    let mut doc = Document::new_blank();
    doc.diacraft = Some(Arc::new(diacraft_doc::RawElement {
        name: Arc::from("dc:Data"),
        attrs: diacraft_doc::RawAttrs::from_pairs([("xmlns:dc", diacraft_doc::DIACRAFT_URN), ("dc:version", "7")]),
        children: vec![diacraft_doc::RawNode::Element(diacraft_doc::RawElement {
            name: Arc::from("dc:snap"),
            attrs: diacraft_doc::RawAttrs::from_pairs([("snap", "0")]),
            children: Vec::new(),
        })],
    }));
    let kept = doc.diacraft.clone();
    assert_eq!(SnapSettings::of(&doc), SnapSettings::default());
    assert!(!SnapSettings { glue: false, ..SnapSettings::default() }.apply(&mut doc), "refused");
    assert_eq!(doc.diacraft, kept);
    assert!(doc.snap_words().snap.is_none(), "and nothing of it was written");
    // An option of a word can still change.
    assert!(SnapSettings { grid: false, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.diacraft, kept);
}

#[test]
fn an_attribute_that_is_not_a_choice_is_left_and_not_read() {
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child("snap", Some(&[("glue", "maybe"), ("from_a_later_build", "1"), ("snap", "0")])));
    let s = SnapSettings::of(&doc);
    assert!(!s.snap && s.glue);
}

#[test]
fn the_six_strengths_are_in_the_order_of_the_advanced_tab_with_the_defaults_of_the_spec() {
    // Rulers 4, Grid 5, Guides 10, Points 10, Geometry 8, Extensions 13.
    let labels: Vec<&str> = STRENGTHS.iter().map(|s| s.label).collect();
    assert_eq!(labels, ["Rulers", "Grid", "Guides", "Points", "Geometry", "Extensions"]);
    let defaults: Vec<u16> = STRENGTHS.iter().map(|s| s.default).collect();
    assert_eq!(defaults, [4, 5, 10, 10, 8, 13]);
    let d = Strength::default();
    assert_eq!((0..6).map(|i| d.get(i)).collect::<Vec<_>>(), defaults, "the struct and the table agree");
    assert_eq!(SnapSettings::default().strength, d);
    assert_eq!(SnapSettings::none().strength, d, "none turns off options, not strengths");
    let mut names: Vec<&str> = STRENGTHS.iter().map(|s| s.name).collect();
    names.extend(OPTIONS.iter().map(|o| o.name));
    names.sort_unstable();
    let all = names.len();
    names.dedup();
    assert_eq!(names.len(), all, "no strength is named as an option is");
    assert!(STRENGTHS.iter().all(|s| s.default <= STRENGTH_MAX));
    // get, put and index_of agree, and a put past the range or of no kind is refused and sets nothing.
    let mut s = Strength::default();
    for (i, def) in STRENGTHS.iter().enumerate() {
        assert_eq!(Strength::index_of(def.name), Some(i));
        assert!(s.put(i, 999) && s.get(i) == 999);
        assert!(s.put(i, 0) && s.get(i) == 0);
        assert!(!s.put(i, 1000) && s.get(i) == 0, "{} past 999", def.name);
    }
    assert!(!s.put(6, 5) && s.get(6) == 0 && Strength::index_of("strength_nothing").is_none());
}

#[test]
fn strength_pixels_reads_a_whole_number_from_0_to_999_and_nothing_else() {
    for (text, want) in
        [("0", Some(0)), ("5", Some(5)), ("13", Some(13)), ("999", Some(999)), ("007", Some(7)), ("1000", None), ("", None), ("-1", None)]
    {
        assert_eq!(strength_pixels(text), want, "{text:?}");
    }
    for text in ["1.5", " 4", "4 ", "+4", "0x10", "ten", "99999999999999999999", "0999"] {
        assert_eq!(strength_pixels(text), None, "{text:?}");
    }
    // Digits of another script are not digits here.
    assert_eq!(strength_pixels("\u{0661}\u{0662}"), None);
    assert_eq!(strength_pixels("\u{ff11}\u{ff12}"), None);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the angle in thousandths is below 720,000, exact in f64")]
fn apply_then_of_gives_back_a_spread_of_settings_over_all_the_options() {
    // 400 settings over all 31 options, each written to the words and the part and read back, into a document with no words and one with the sample words.
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    for round in 0..400 {
        let mut s = SnapSettings::none();
        for i in 0..OPTIONS.len() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            s.put(i, seed & 1 == 1);
        }
        for (i, def) in STRENGTHS.iter().enumerate() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            // Half of them the default, the rest anywhere in 0 to 999.
            let px = if seed & 1 == 1 { def.default } else { u16::try_from((seed >> 8) % 1000).unwrap_or(0) };
            s.strength.put(i, px);
        }
        let listed: Vec<f64> = (0..seed % 11).map(|n| ((seed >> n) % 720_000) as f64 / 1_000.0 - 360.0).collect();
        s.angles = Angles::new(&listed).unwrap();
        let mut doc = if round % 3 == 0 { Document::new_blank() } else { doc_with(&words(Some("9"), Some("65847"), Some("34"), Some("1"))) };
        assert!(s.apply(&mut doc));
        assert_eq!(SnapSettings::of(&doc), s, "round {round}");
    }
}

/// The isometric angles are the file's own list: changed whole, kept beside every other change, and not changed in a list that is no list of angles.
#[test]
fn the_isometric_angles_are_kept_in_the_files_list() {
    let mut doc = doc_with(&SnapSettings::default().words());
    let before = doc.snap_words();
    let angles = Angles::new(&[30.0, 90.0]).unwrap();
    assert!(SnapSettings { angles, ..SnapSettings::of(&doc) }.apply(&mut doc));
    assert_eq!(doc.snap_words(), SnapWords { angles: vec![Arc::from("30"), Arc::from("90")], ..before }, "and no word moves");
    assert!(SnapSettings { ext_isometric: true, ..SnapSettings::of(&doc) }.apply(&mut doc));
    assert_eq!((SnapSettings::of(&doc).angles, doc.snap_words().extensions.as_deref()), (angles, Some("4130")));
    assert!(SnapSettings { angles: Angles::default(), ..SnapSettings::of(&doc) }.apply(&mut doc));
    assert!(doc.snap_words().angles.is_empty());
    // A list with something else in it is the file's: another option is changed, and the angles are refused.
    let node = |name: &str, attrs: &[(&str, &str)], children: Vec<diacraft_doc::RawNode>| {
        let attrs = diacraft_doc::RawAttrs::from_pairs(attrs.iter().copied());
        diacraft_doc::RawNode::Element(diacraft_doc::RawElement { name: Arc::from(name), attrs, children })
    };
    let mut odd = Document::new_blank();
    odd.passthrough.push(0, node("DocumentSettings", &[], vec![node("SnapAngles", &[("k", "v")], Vec::new())]));
    let kept = odd.passthrough.clone();
    assert!(!SnapSettings { angles, ..SnapSettings::of(&odd) }.apply(&mut odd), "refused");
    assert_eq!(odd.passthrough, kept);
    assert!(SnapSettings { grid: false, ..SnapSettings::of(&odd) }.apply(&mut odd));
}
