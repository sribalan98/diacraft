//! The key checks for the arrange, format, insert, Shape Data and callout commands.

use super::keys;

pub(super) fn assert_arrange_command_keys() {
    // The arrange commands take the shapes as `ids`, and the first of them is the primary one for `shape.align`.
    // (row 7: `shape.rotate` takes `snap`, so its params doc names it, between `by` and `page`.)
    assert_eq!(keys("shape.rotate"), ["ids", "angle", "by", "about", "snap", "page"]);
    assert_eq!(keys("shape.flip"), ["ids", "axis", "page"]);
    assert_eq!(keys("shape.order"), ["ids", "to", "page"]);
    assert_eq!(keys("shape.align"), ["ids", "how", "page"]);
}

pub(super) fn assert_format_command_keys() {
    // The format commands: the plan's table, `page` second.
    assert_eq!(
        keys("shape.format"),
        [
            "ids",
            "page",
            "fill",
            "line",
            "weight",
            "pattern",
            "begin_arrow",
            "end_arrow",
            "begin_arrow_size",
            "end_arrow_size",
            "begin_marker",
            "end_marker",
            "dash_style",
            "rounding",
            "fill_transparency",
            "line_transparency",
            "fill_pattern",
            "fill_background",
            "fill_pattern_master",
            "line_pattern_master",
            "line_cap",
            "compound"
        ]
    );
}

pub(super) fn assert_format_effect_and_text_command_keys() {
    // The gradient, the shadow and the Quick Styles.
    assert_eq!(keys("shape.gradient"), ["ids", "page", "target", "on", "kind", "origin", "direction", "angle", "rotate_with_shape", "stops"]);
    assert_eq!(keys("shape.shadow"), ["ids", "page", "on", "preset", "color", "transparency", "size", "blur", "angle", "distance", "theme"]);
    assert_eq!(keys("shape.quick_style"), ["ids", "page", "row", "column", "variant"]);
    assert_eq!(keys("shape.quick_styles"), ["ids", "page"]);
    assert_eq!(
        keys("text.format"),
        [
            "ids",
            "page",
            "start",
            "end",
            "font",
            "size",
            "bold",
            "italic",
            "underline",
            "strike",
            "color",
            "align",
            "valign",
            "bullet",
            "indent",
            "case",
            "direction",
            "vertical",
            "position",
            "language",
            "no_proofing",
            "transparency",
            "scale",
            "spacing",
            "ind_left",
            "ind_right",
            "ind_first",
            "space_before",
            "space_after",
            "line_spacing",
            "line_height",
            "bullet_chars",
            "bullet_size",
            "bullet_points",
            "text_position",
            "tabs",
            "tabs_add",
            "tabs_slots",
            "default_tab",
            "margin_left",
            "margin_right",
            "margin_top",
            "margin_bottom",
            "label"
        ]
    );
    assert_eq!(keys("shape.formatting"), ["ids", "page", "start", "end"]);
}

pub(super) fn assert_insert_tab_command_keys() {
    // The Insert tab's hyperlinks, fields and characters.
    assert_eq!(keys("insert.picture"), ["path", "x", "y", "width", "height", "page"]);
    assert_eq!(keys("hyperlink.set"), ["id", "links", "page", "label"]);
    assert_eq!(keys("hyperlink.list"), ["id", "page"]);
    assert_eq!(keys("hyperlink.follow"), ["id", "link", "page"]);
}

pub(super) fn assert_shape_data_command_keys() {
    // The Data tab's Shape Data.
    assert_eq!(keys("shapedata.list"), ["id", "hidden", "page"]);
    assert_eq!(keys("shapedata.set"), ["id", "row", "value", "values", "page"]);
    assert_eq!(keys("shapedata.define"), ["id", "fields", "page"]);
    assert_eq!(keys("shapedata.types"), ["page", "calendar"]);
    assert_eq!(keys("text.insert_field"), ["id", "category", "field", "formula", "format", "at", "page"]);
    assert_eq!(keys("text.field_choices"), ["id", "page"]);
    assert_eq!(keys("text.field_sample"), ["id", "category", "field", "formula", "format", "page"]);
    assert_eq!(keys("text.update_fields"), ["id", "page"]);
    assert_eq!(keys("text.insert"), ["id", "text", "at", "page"]);
}

pub(super) fn assert_callout_command_keys() {
    // The Insert tab's callouts.
    assert!(keys("callout.styles").is_empty());
    assert_eq!(keys("callout.insert"), ["style", "ids", "x", "y", "text", "page"]);
    assert_eq!(keys("callout.attach"), ["id", "target", "page"]);
    assert_eq!(keys("callout.detach"), ["id", "x", "y", "page"]);
    assert_eq!(keys("callout.list"), ["id", "page"]);
}
