//! The class of a warning a save gives, and the words told with it.
//!
//! A warning is told by a class, a fixed word a program can read (`field_as_text`): the first row of [`ROWS`] whose phrases are all in the
//! warning decides, and a warning no row knows is [`OTHER`]. No part's name can spell a phrase: a part is told by its `part_label`, which
//! holds no space, and every phrase has one. The one sentence that names a page or a master has the first row.
//! Every producer is in the table (the VSDX writer, each `diacraft_odg::SaveNote`, the engine's
//! save, the `.diacraft` writer). Tests find each phrase in its producer's source, match `SaveNote` exhaustively and hold that no fixture's
//! save is told `other`, so a reworded or added warning is noticed here.
//!
//! The words beside the class are the engine's own sentence when the warning holds only words and numbers, and a sentence of the class when
//! it may name a part or hold an error's words. `roundtrip` tells only the class: its report may cross to a person who must not see the file.

use diacraft_engine::shown;

/// The class of a warning no row knows. Its words say so.
pub(crate) const OTHER: &str = "other";

/// The words of [`OTHER`]: they hold nothing of the warning.
const OTHER_WORDS: &str = "a warning this command line has no class for; the window's save note tells it in its own words";

/// The most characters of the engine's own sentence the line holds: the longest of them is about 600.
const MOST_WORDS: usize = 800;

/// Where a producer's sentences are cut by a name (`{n} parts ...`), the phrases are the fixed text between.
const ROWS: [Row; 60] = [
    // ---- the one sentence that names a page or a master (`crates/vsdx/src/write/foreign`), first because a name may spell the phrases of another row
    (
        &[" saved without ", ": more than one object fits "],
        "object_unclear",
        Words::Fixed(
            "shapes were saved without their embedded objects: more than one object fits them, and the drawing does not say which is the right one",
        ),
    ),
    // ---- the VSDX writer (`crates/vsdx/src/write`): its sentences may name a part, so each class is told in words of its own
    (
        &["saved as a stencil"],
        "stencil_keeps_pages",
        Words::Fixed(
            "a drawing saved as a stencil keeps its pages with shapes in the file, but a stencil offers its masters to other drawings, not its pages",
        ),
    ),
    (
        &["the stencil has no masters"],
        "stencil_without_masters",
        Words::Fixed("the stencil has no masters, so it offers no shapes to other drawings"),
    ),
    (
        &["the macro project was left out"],
        "macro_project_dropped",
        Words::Fixed("the macro project was left out of the new file, because the type written cannot hold one"),
    ),
    (
        &["a data set holds a character a file cannot hold"],
        "data_set_character_replaced",
        Words::Fixed("a data set holds a character the file cannot hold, which was written as a space"),
    ),
    (
        &["a Link Data rule that compares with"],
        "data_link_rule_not_saved",
        Words::Fixed("a Link Data rule that compares with a shape's name was not saved, because the file has no place for it"),
    ),
    (
        &["the file was digitally signed"],
        "signature_no_longer_holds",
        Words::Fixed("the file was digitally signed, and the signature no longer holds"),
    ),
    (
        &["digital signature(s) in this file no longer match it"],
        "signature_no_longer_holds",
        Words::Fixed("the file was digitally signed, and the signature no longer holds"),
    ),
    (
        &["the list of page names in docProps/app.xml was not found"],
        "page_name_list_not_found",
        Words::Fixed("the list of page names in the file's properties was not found, and is left as it was"),
    ),
    (
        &["was kept as it was"],
        "property_part_kept",
        Words::Fixed("a property part of the package was kept as it was, because it could not be changed"),
    ),
    (&["parts had no content type"], "parts_without_content_type", Words::Fixed("parts of the package had no content type and were given one")),
    (
        &["were not saved: the file's windows part is not XML"],
        "window_settings_not_saved",
        Words::Fixed("the window's settings were not saved: the file's windows part is not XML"),
    ),
    (
        &["would have been larger than a package allows"],
        "content_types_compacted",
        Words::Fixed(
            "the package's content types were written as their rows alone: the file's own bytes would have been larger than a package allows",
        ),
    ),
    (
        &["DiaCraft's own settings (the Snap and Glue options with no flag in the file) were not saved"],
        "diacraft_settings_not_saved",
        Words::Fixed("DiaCraft's own settings (the Snap and Glue options with no flag in the file) were not saved"),
    ),
    (
        &["DiaCraft's Snap and Glue options were not saved"],
        "snap_glue_options_not_saved",
        Words::Fixed(
            "DiaCraft's Snap and Glue options were not saved: the file's settings part holds an element that the writer could not tell from them",
        ),
    ),
    (
        &["data of the other format that this drawing carries was not saved"],
        "carried_data_not_saved",
        Words::Fixed("data of the other format that the drawing carries was not saved"),
    ),
    (&["a held part was left out"], "held_part_left_out", Words::Fixed("a part of the file that was held was left out: another part has its name")),
    (&["could not be given an id"], "relationship_without_id", Words::Fixed("a relationship of the package could not be given an id")),
    // ---- the `.odg` writer's notes (`diacraft_odg::SaveNote`, one row for each variant): words and numbers, never a name from the file
    (&["was sheared or scaled by its transform"], "shear_dropped", Words::Own),
    (&["the route of connector", "could not be written"], "route_not_written", Words::Own),
    (&["has no place for a connector's path"], "route_dropped_for_version", Words::Own),
    (&["does not draw one line, so the file has no path for it"], "path_not_written", Words::Own),
    (&["meta part could not be changed"], "meta_not_updated", Words::Own),
    (&["the document holds", "that this save does not write"], "document_data_unwritten", Words::Own),
    (&["new shape", " held ", "that this save does not write"], "new_shape_unwritten", Words::Own),
    (&["has an outline that is written as a rectangle"], "outline_approximated", Words::Own),
    (&["is written as a custom shape in place of its own element"], "object_stand_in", Words::Own),
    (&["may draw this turned 3-D scene stretched"], "scene_turn_approximate", Words::Own),
    (&["with every outline as a path, the file takes more memory"], "outlines_over_budget", Words::Own),
    (&["the places of the parts of grouped shapes were not recorded"], "member_places_not_recorded", Words::Own),
    (&["has a line drawn with a pattern from a stencil"], "line_pattern_solid", Words::Own),
    (&["a DiaCraft id that an earlier shape holds"], "duplicate_ids", Words::Own),
    (&["so the save wrote them as plain text, and the field's element is not in the file"], "field_written", Words::Own),
    (&["is not kept: it is not the box of the group's members"], "group_frame_not_kept", Words::Own),
    (&["other programs show what", "reads them from its own data in the file"], "line_groups", Words::Own),
    (&["the words on the embedded object of shape"], "object_words", Words::Own),
    (&["the ID of another shape of the page and"], "shape_ids_given", Words::Own),
    (&["other programs show each shape where it is and do not hold it there"], "glue_by_data", Words::Own),
    (&["each shape is where it was, and nothing holds it there when the file is opened again"], "glue_left_out", Words::Own),
    (&["no element in an .odg that is read back as a field"], "field_as_text", Words::Own),
    (&["round runs of the text of shape"], "text_elements_not_written", Words::Own),
    (&["a namespace prefix that nothing binds where"], "text_markup_unbound", Words::Own),
    (&["of the formatting of the text styles of the drawing could not be written"], "style_attributes_not_written", Words::Own),
    (&["the macro project of the other format was left out of the file at your choice"], "macro_project_left_out", Words::Own),
    (&["has data an OpenDocument drawing has no place for"], "carried", Words::Own),
    (&["the drawing is signed and was changed"], "signature_stale", Words::Own),
    // ---- what the engine adds to a save (`crates/engine/src/io/formats/odgfile`, `io/across`, `draw`, `view`, `io/formats/nativefile`, `cmd/file.rs`)
    (
        &["text formatting (the character and paragraph settings", "not written to the file, which will be missing when it is opened again"],
        "text_format_not_written",
        Words::Own,
    ),
    (
        &["the link to the Theme style", "not written to the file, which will be missing when it is opened again"],
        "theme_link_not_written",
        Words::Own,
    ),
    (&["no width or no height, which a page of an .odg file has"], "page_size_given", Words::Own),
    (&["a background page that the drawing does not have"], "background_page_missing", Words::Own),
    (&["the drawing has no page that is not a background page"], "page_added", Words::Own),
    (&["left out of the file, as asked"], "objects_left_out", Words::Own),
    (&["own values and not the links"], "style_links_not_written", Words::Own),
    (&["an OpenDocument drawing saved in place holds a field only where the file had one"], "new_fields_as_text", Words::Own),
    (&["an .odg file holds a comment's author"], "comment_data_left_out", Words::Own),
    (&["are not kept in a flat drawing (.fodg)"], "window_settings_not_in_flat_file", Words::Own),
    (&["were not recorded in the"], "stencils_not_recorded", Words::Own),
    (
        &["could not be made, so no thumbnail was written"],
        "thumbnail_not_made",
        Words::Fixed("the picture of the first page could not be made, so no thumbnail was written"),
    ),
    (
        &["picture of the first page in the file was not renewed"],
        "thumbnail_not_renewed",
        Words::Fixed("the picture of the first page in the file was not renewed"),
    ),
    (
        &["could not be made, so no preview was written"],
        "preview_not_made",
        Words::Fixed("the picture of the first page could not be made, so no preview was written"),
    ),
];

/// How a class is told in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Words {
    /// The engine's own sentence, which holds words and numbers and no name from the file.
    Own,
    /// A sentence of the class, with nothing of the warning in it.
    Fixed(&'static str),
}

/// A warning as `convert` tells it: its class, and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    pub class: &'static str,
    pub words: String,
}

/// One row of the table: the phrases that must all be in a warning, the class, and how it is told.
type Row = (&'static [&'static str], &'static str, Words);

/// The first row whose phrases are all in `warning`.
fn row_of(warning: &str) -> Option<&'static Row> {
    ROWS.iter().find(|(phrases, _, _)| phrases.iter().all(|phrase| warning.contains(phrase)))
}

/// A fixed word for a warning: its class from [`ROWS`], and never a word of the warning. [`OTHER`] for a text no row knows.
pub(crate) fn warning_class(warning: &str) -> &'static str {
    row_of(warning).map_or(OTHER, |(_, class, _)| class)
}

/// A warning as `convert` tells it: its class, and the words of its row (`Words`): the engine's own sentence, cut at [`MOST_WORDS`] characters, or a sentence of the class.
pub(crate) fn told(warning: &str) -> Told {
    match row_of(warning) {
        Some((_, class, Words::Own)) => Told { class, words: shown(warning, MOST_WORDS) },
        Some((_, class, Words::Fixed(words))) => Told { class, words: (*words).to_owned() },
        None => Told { class: OTHER, words: OTHER_WORDS.to_owned() },
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/warning_class/tests.rs"]
mod tests;
