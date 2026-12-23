//! Choosing a language from the system's preferred ones.

use diacraft_i18n::best_match;
use diacraft_i18n::limits::{MAX_PREFERRED, MAX_TAG_BYTES};

const GERMAN_AND_FRENCH: &[&str] = &["en", "de", "fr"];

/// The code `preferred` picks among `offered`, `en` when none fits.
fn pick<'a>(preferred: &[&str], offered: &[&'a str]) -> &'a str {
    best_match(preferred, offered).and_then(|at| offered.get(at)).copied().unwrap_or("en")
}

#[test]
fn an_exact_code_a_region_and_a_system_locale_name_the_language() {
    assert_eq!(pick(&["fr"], GERMAN_AND_FRENCH), "fr");
    assert_eq!(pick(&["DE"], GERMAN_AND_FRENCH), "de");
    assert_eq!(pick(&["de-DE"], GERMAN_AND_FRENCH), "de");
    assert_eq!(pick(&["de-AT"], GERMAN_AND_FRENCH), "de");
    assert_eq!(pick(&["de_AT.UTF-8"], GERMAN_AND_FRENCH), "de");
    assert_eq!(pick(&["fr_CA.UTF-8@euro"], GERMAN_AND_FRENCH), "fr");
    assert_eq!(pick(&["de-DE-u-nu-latn"], GERMAN_AND_FRENCH), "de");
    assert_eq!(pick(&["  de  "], GERMAN_AND_FRENCH), "de");
}

#[test]
fn the_first_preference_that_an_offered_language_fits_wins() {
    assert_eq!(pick(&["fr", "de"], GERMAN_AND_FRENCH), "fr");
    assert_eq!(pick(&["xx", "de", "fr"], GERMAN_AND_FRENCH), "de");
    assert_eq!(pick(&["en-US", "de"], GERMAN_AND_FRENCH), "en");
    assert_eq!(best_match(&["xx", "yy"], GERMAN_AND_FRENCH), None);
    assert_eq!(best_match(&[], GERMAN_AND_FRENCH), None);
    assert_eq!(best_match(&["de"], &[]), None);
}

#[test]
fn english_is_the_answer_with_nothing_offered_but_it() {
    assert_eq!(pick(&["de", "fr"], &["en"]), "en");
    assert_eq!(pick(&["fr"], &[]), "en");
}

#[test]
fn the_c_and_posix_locales_mean_english() {
    for locale in ["C", "c", "POSIX", "C.UTF-8", "posix.UTF-8"] {
        assert_eq!(pick(&[locale, "de"], GERMAN_AND_FRENCH), "en", "{locale}");
    }
}

/// Chinese is told by script, and a traditional region never gets the simplified catalog.
#[test]
fn chinese_is_simplified_or_traditional_and_never_the_wrong_one() {
    let simplified: &[&str] = &["en", "zh-hans"];
    for tag in ["zh", "zh-CN", "zh-SG", "zh-Hans", "zh-Hans-CN", "zh_CN.UTF-8", "zh-MY"] {
        assert_eq!(pick(&[tag], simplified), "zh-hans", "{tag}");
    }
    for tag in ["zh-TW", "zh-HK", "zh-MO", "zh-Hant", "zh-Hant-TW", "zh_TW.UTF-8", "zh-Latn"] {
        assert_eq!(pick(&[tag], simplified), "en", "{tag}");
    }
    let both: &[&str] = &["en", "zh-hans", "zh-hant"];
    for tag in ["zh-TW", "zh-HK", "zh-MO", "zh-Hant", "zh-Hant-HK"] {
        assert_eq!(pick(&[tag], both), "zh-hant", "{tag}");
    }
    assert_eq!(pick(&["zh-CN"], both), "zh-hans");
    assert_eq!(pick(&["zh-TW", "zh-CN"], simplified), "zh-hans", "a preference that fits nothing is passed over");
}

/// Bare `pt` and every region but Brazil try European Portuguese first, then Brazilian; `pt-BR` is Brazilian.
#[test]
fn portuguese_follows_the_owners_regional_defaults() {
    let both: &[&str] = &["en", "pt-br", "pt-pt"];
    let only_brazil: &[&str] = &["en", "pt-br"];
    let neither: &[&str] = &["en"];
    for tag in ["pt-MO", "pt", "pt-AO", "pt-PT", "pt_PT", "pt-MZ", "pt-CV", "pt-GW", "pt-ST", "pt-TL", "pt_PT.UTF-8"] {
        assert_eq!(pick(&[tag], both), "pt-pt", "{tag}, both offered");
        assert_eq!(pick(&[tag], only_brazil), "pt-br", "{tag}, only Brazilian offered");
        assert_eq!(pick(&[tag], neither), "en", "{tag}, neither offered");
    }
    assert_eq!(pick(&["pt-BR"], both), "pt-br");
    assert_eq!(pick(&["pt-BR"], only_brazil), "pt-br");
    assert_eq!(pick(&["pt-BR"], neither), "en");
    assert_eq!(pick(&["pt_BR.UTF-8"], both), "pt-br");
}

#[test]
fn a_preference_that_no_offered_language_fits_leaves_the_next_to_try() {
    assert_eq!(pick(&["pt-MO", "de"], GERMAN_AND_FRENCH), "de");
    assert_eq!(pick(&["pt-MO", "pt-BR", "de"], &["en", "pt-br", "de"]), "pt-br");
}

#[test]
fn a_script_keeps_the_languages_apart() {
    let latin: &[&str] = &["en", "sr-latn"];
    assert_eq!(pick(&["sr-Latn-RS"], latin), "sr-latn");
    assert_eq!(pick(&["sr-Cyrl"], latin), "en");
    assert_eq!(pick(&["fil-PH"], &["en", "fil"]), "fil");
}

#[test]
fn at_most_sixteen_preferences_are_looked_at() {
    let mut preferred = vec!["xx"; MAX_PREFERRED];
    preferred.push("de");
    assert_eq!(best_match(&preferred, GERMAN_AND_FRENCH), None, "the seventeenth is left out");
    preferred.pop();
    preferred.pop();
    preferred.push("de");
    assert_eq!(pick(&preferred, GERMAN_AND_FRENCH), "de", "the sixteenth is looked at");
}

#[test]
fn a_tag_past_thirty_five_bytes_or_with_no_tag_shape_names_no_language() {
    let longest = "de-aaaaaaaa-bbbbbbbb-cccccccc-ddddd";
    assert_eq!(longest.len(), MAX_TAG_BYTES);
    assert_eq!(pick(&[longest], GERMAN_AND_FRENCH), "de");
    let too_long = format!("{longest}d");
    assert_eq!(too_long.len(), MAX_TAG_BYTES + 1);
    assert_eq!(best_match(&[&too_long], GERMAN_AND_FRENCH), None);
    assert_eq!(pick(&[&too_long, "fr"], GERMAN_AND_FRENCH), "fr");
    for tag in ["", "   ", "d", "1234", "de--DE", "-de", "de-D E", "de-DE\u{0}", "d\u{e9}", "de-aaaaaaaaa"] {
        assert_eq!(best_match(&[tag], GERMAN_AND_FRENCH), None, "{tag:?}");
    }
}
