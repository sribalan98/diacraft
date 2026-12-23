use super::*;

/// The keys a call names a shape it changes by, all read by [`named_shapes`]: `id` and `ids`, and the others. Each has its own params doc entry.
const READ_BY_THE_REGISTRY: &[&str] = &["id", "ids", "container", "shapes", "group", "lane", "phase", "into_group", "continue", "list"];

/// The other keys whose doc could be one of a shape's `ID` (see [`may_take_a_shape_id`]), for which the call writes no shape. A key that is in neither list fails the sweep.
const NAMES_NO_SHAPE_THE_CALL_WRITES: &[&str] = &[
    // Pages, data sets and their rows, rule sets and issues, and the masters of the drawing.
    "page",
    "pages",
    "background",
    "like",
    "active",
    "order",
    "set",
    "sets",
    "row",
    "rows",
    "rule_set",
    "issue",
    "master",
    "masters",
    // A master's shape, the shape a set is copied from (read only), and the shape of a data conflict, whose lock `data.resolve` asks itself.
    "shape",
    // Places in a list or a text, counts and settings.
    "after",
    "amount",
    "at",
    "calendar",
    "code",
    "count",
    "edge",
    "fill_pattern",
    "leg",
    "limit",
    "nth",
    "phases",
    "seed",
    "show_ignored",
    "start",
    "strength_geometry",
    "strength_guides",
    "strength_ruler",
    "style",
    "to_point",
    // The ends of a connector (the layers' Glue box), the manager a position reports to (whose layout passes over a locked position), and shapes that are only read.
    "begin",
    "end",
    "from",
    "to",
    "snap",
    "hovered",
    "manager",
    "selected",
];

/// The keys a command reads that are not the registry's: the shapes of a page that `master.from_shapes` copies, and does not change.
const READ_BY_THE_COMMAND: &[(&str, &str)] = &[("master.from_shapes", "shapes")];

/// The keys of a command that name a shape about which the layers' Glue box decides, not the registry: a callout's tie, which writes that shape, and a connector's
/// end. Each is listed with its command, so that another command's key of the same name fails the sweep.
const LEFT_TO_THE_GLUE_BOX: &[(&str, &str)] = &[("callout.attach", "target"), ("connector.reconnect", "target")];

/// The words of a doc that mean a shape.
const SHAPE_WORDS: &[&str] = &[
    "shape",
    "shapes",
    "connector",
    "connectors",
    "callout",
    "callouts",
    "group",
    "container",
    "lane",
    "phase",
    "list",
    "position",
    "positions",
    "member",
    "members",
    "guide",
    "guides",
    "id",
    "ids",
];

/// Whether a parameter's doc is that of a value that can carry a shape's `ID`: a whole number or an array of them, or a value that holds an object with one, and it speaks of
/// a shape.
fn may_take_a_shape_id(doc: &str) -> bool {
    let doc = doc.trim_start();
    let doc = doc.strip_prefix("a ").unwrap_or(doc);
    let head: String = doc.chars().take(60).collect();
    let numbers = doc.starts_with("whole number") || (doc.starts_with("array") && head.contains("whole number"));
    let holds_ids = ["{id", "{shape", "{page, shape"].iter().any(|at| doc.contains(at));
    (numbers || holds_ids) && doc.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| SHAPE_WORDS.contains(&word.to_ascii_lowercase().as_str()))
}

/// Each parameter whose doc can be one of a shape's `ID` is in one of the two lists, and the registry reads the whole numbers of the ones it is to read: a command added later
/// with a new key fails here until the key is put into one.
#[test]
fn every_parameter_that_can_take_a_shape_id_is_in_one_of_the_two_lists() {
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for spec in crate::cmd::command_specs() {
        for entry in spec.params.split(';') {
            let Some((key, doc)) = entry.trim().split_once(':') else { continue };
            let (key, doc) = (key.trim(), doc.trim_start());
            if !may_take_a_shape_id(doc) {
                continue;
            }
            seen.push((spec.id, key));
            if LEFT_TO_THE_GLUE_BOX.contains(&(spec.id, key)) {
                continue;
            }
            let read = READ_BY_THE_REGISTRY.contains(&key);
            assert!(
                read || NAMES_NO_SHAPE_THE_CALL_WRITES.contains(&key),
                "{}: `{key}` can take a shape's ID: put it in READ_BY_THE_REGISTRY or NAMES_NO_SHAPE_THE_CALL_WRITES: {doc}",
                spec.id
            );
            let numbers =
                doc.starts_with("whole number") || doc.starts_with("array of whole numbers") || doc.starts_with("array of 1 to 4096 whole numbers");
            let another_id = key == "id" && ID_NAMES_NO_SHAPE.contains(&spec.id);
            if read && numbers && !another_id && !READ_BY_THE_COMMAND.contains(&(spec.id, key)) {
                let params = if matches!(key, "ids" | "shapes") { serde_json::json!({ key: [7] }) } else { serde_json::json!({ key: 7 }) };
                assert!(
                    named_shapes(spec, &params).contains(&7),
                    "{}: `{key}` is in READ_BY_THE_REGISTRY, but named_shapes does not read it: {doc}",
                    spec.id
                );
            }
        }
    }
    for (id, key) in [("list.reorder", "list"), ("list.insert", "list"), ("callout.attach", "target"), ("swimlane.move", "lane")] {
        assert!(seen.contains(&(id, key)), "the sweep missed {id}'s `{key}`: {seen:?}");
    }
}

/// The description of the `id` parameter of a command's params doc, if it has one.
fn id_doc(params: &str) -> Option<&str> {
    params.split(';').find_map(|entry| entry.trim().strip_prefix("id:")).map(str::trim)
}

/// Whether a parameter's doc says it names a shape the command changes: "the id of a shape", "the id of the group", "the id of a line" or "the id of a container".
/// A shape of a master is no shape of a page, and "the id of the shape's page" names a page.
fn doc_names_a_shape(doc: &str) -> bool {
    ["shape", "line", "group", "container"].iter().any(|what| {
        ["the id of a ", "the id of the "].iter().any(|lead| {
            let phrase = format!("{lead}{what}");
            doc.match_indices(&phrase).any(|(at, matched)| {
                let rest = &doc[at + matched.len()..];
                let end = rest.chars().next().is_none_or(|c| !c.is_alphanumeric() && c != '\'');
                end && !rest.trim_start().starts_with("of the master")
            })
        })
    })
}

/// Each parameter whose doc says it names a shape the command changes is listed among [`READ_BY_THE_REGISTRY`] and is read by [`named_shapes`], so a new key cannot name a shape
/// that a locked layer does not refuse.
#[test]
fn every_parameter_whose_doc_names_a_shape_is_read_by_the_registry() {
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for spec in crate::cmd::command_specs() {
        for entry in spec.params.split(';') {
            let Some((key, doc)) = entry.trim().split_once(':') else { continue };
            let key = key.trim();
            if !doc_names_a_shape(doc) {
                continue;
            }
            seen.push((spec.id, key));
            assert!(
                READ_BY_THE_REGISTRY.contains(&key),
                "{}: `{key}` names a shape its call changes, but it is not in READ_BY_THE_REGISTRY: {doc}",
                spec.id
            );
            let params = if matches!(key, "ids" | "shapes") { serde_json::json!({ key: [7] }) } else { serde_json::json!({ key: 7 }) };
            assert!(named_shapes(spec, &params).contains(&7), "{}: `{key}` is in READ_BY_THE_REGISTRY, but named_shapes does not read it", spec.id);
        }
    }
    for (id, key) in [
        ("shape.draw", "continue"),
        ("shape.drop", "into_group"),
        ("shape.move", "into_group"),
        ("shape.duplicate", "into_group"),
        ("shape.add_to_group", "group"),
    ] {
        assert!(seen.contains(&(id, key)), "the sweep missed {id}'s `{key}`: {seen:?}");
    }
}

/// The list of the commands whose `id` is no shape's is the registry's: every command whose `id` is said to be "the id of" a page or a stencil is in it, every other `id` is
/// a shape's (a shape, a connector, a line, a guide, a callout), and every name in it is a registered command that takes an `id`.
#[test]
fn the_commands_whose_id_names_no_shape_are_those_whose_doc_says_so() {
    let mut no_shape: Vec<&str> = Vec::new();
    for spec in crate::cmd::command_specs() {
        let Some(doc) = id_doc(spec.params) else { continue };
        if doc.contains("the id of") {
            no_shape.push(spec.id);
        } else {
            assert!(
                ["shape", "connector", "line", "guide", "callout"].iter().any(|w| doc.contains(w)),
                "{}: an `id` that names neither a page nor a shape: {doc}",
                spec.id
            );
        }
    }
    no_shape.sort_unstable();
    let mut listed = ID_NAMES_NO_SHAPE.to_vec();
    listed.sort_unstable();
    assert_eq!(no_shape, listed);
}

/// The commands that read and write in one call are those whose doc says so: each of [`READ_UNLESS_GIVEN`] is a registered, journaled command that lists its keys and says "the
/// call only reads"; and a journaled command that says it and names shapes by `ids`, or by an `id` that is a shape's, is in the list, so that a command added later with a read
/// mode fails here, in a test, and not on a drawing with a locked layer.
#[test]
fn the_commands_that_read_and_write_in_one_are_those_whose_doc_says_the_call_only_reads() {
    let specs = crate::cmd::command_specs();
    for (id, keys) in READ_UNLESS_GIVEN {
        let spec = specs.iter().find(|spec| spec.id == *id).unwrap_or_else(|| panic!("{id} is not a registered command"));
        assert!(spec.journal, "{id}: a command that is no query");
        let listed = crate::cmd::param_keys(spec.params).unwrap();
        for key in *keys {
            assert!(listed.contains(key), "{id}: its params doc has no `{key}`");
        }
        assert!(spec.params.contains("the call only reads"), "{id}: its params doc does not say the call only reads");
    }
    for spec in specs.iter().filter(|spec| spec.journal && spec.params.contains("the call only reads")) {
        let listed = crate::cmd::param_keys(spec.params).unwrap();
        let names_shapes = listed.contains(&"ids") || (listed.contains(&"id") && !ID_NAMES_NO_SHAPE.contains(&spec.id));
        assert!(
            !names_shapes || READ_UNLESS_GIVEN.iter().any(|(id, _)| *id == spec.id),
            "{}: it reads and writes in one call and names shapes, so it belongs in READ_UNLESS_GIVEN",
            spec.id
        );
    }
}

/// A call gives nothing to write when each key is left out, `null` or `false`, and writes when one is any other value: a text (the empty one too) and `clear: true`.
#[test]
fn a_call_only_reads_when_it_gives_nothing_to_write() {
    let specs = crate::cmd::command_specs();
    let alt = specs.iter().find(|spec| spec.id == "shape.alt_text").unwrap();
    let reads = |p: Value| only_reads(alt, &p);
    assert!(reads(serde_json::json!({"id": 1})));
    assert!(reads(serde_json::json!({"id": 1, "clear": false, "title": null, "description": null})));
    assert!(!reads(serde_json::json!({"id": 1, "title": "x"})));
    assert!(!reads(serde_json::json!({"id": 1, "description": ""})), "the empty text clears");
    assert!(!reads(serde_json::json!({"id": 1, "clear": true})));
    assert!(!reads(serde_json::json!({"id": 1, "title": 5})), "a value that is no text is a write, which the command refuses in its own words");
    // A command that is not in the list is never a read.
    let delete = specs.iter().find(|spec| spec.id == "shape.delete").unwrap();
    assert!(!only_reads(delete, &serde_json::json!({"ids": [1]})));
}

/// Each command that passes over a shape on a locked layer is a registered, journaled command that names shapes by `ids`, and its params doc says it passes over them and
/// lists them in `skipped`, so that a program reading the doc knows the call is not refused for one.
#[test]
fn the_commands_that_pass_over_a_locked_shape_say_so_in_their_docs() {
    let specs = crate::cmd::command_specs();
    for id in PASSES_OVER_LOCKED {
        let spec = specs.iter().find(|spec| spec.id == *id).unwrap_or_else(|| panic!("{id} is not a registered command"));
        assert!(spec.journal, "{id}: a command that is no query");
        assert!(crate::cmd::param_keys(spec.params).unwrap().contains(&"ids"), "{id}: it names shapes by `ids`");
        assert!(
            spec.params.contains("locked layer is passed over") && spec.params.contains("skipped"),
            "{id}: its params doc does not say it passes over them"
        );
        assert!(!READ_UNLESS_GIVEN.iter().any(|(read, _)| read == id), "{id}: a command is in one list or the other");
    }
}
