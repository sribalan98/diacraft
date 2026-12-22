//! The params docs of the list, clipboard, group and stencil commands, and of `shape.members`, name the keys they take.

use crate::cmd::command_sweep::keys;

#[test]
fn the_params_docs_name_the_keys_of_the_clipboard_group_and_stencil_commands() {
    // The clipboard commands and group and ungroup: the shapes are `ids`, and `edit.paste` takes the place of the copies.
    assert_eq!(keys("shape.members"), ["id", "page"]);
    assert_eq!(keys("list.info"), ["id", "page"]);
    assert_eq!(keys("list.insert"), ["list", "ids", "at", "page"]);
    assert_eq!(keys("list.reorder"), ["list", "ids", "at", "page"]);
    assert_eq!(keys("edit.copy"), ["ids", "page"]);
    assert_eq!(keys("edit.copy_drawio"), ["ids", "page"]);
    assert_eq!(keys("text.copy"), ["id", "page", "start", "end"]);
    // `copy_only` copies what a cut copies, for a window that copies first.
    assert_eq!(keys("edit.cut"), ["ids", "page", "copy_only", "keep_clipboard"]);
    assert_eq!(keys("edit.paste"), ["page", "x", "y", "selected"]);
    assert_eq!(keys("shape.duplicate"), ["ids", "dx", "dy", "into_group", "page"]);
    assert_eq!(keys("shape.transfer_page"), ["ids", "page", "to", "copy"]);
    assert_eq!(keys("shape.group"), ["ids", "page"]);
    assert_eq!(keys("shape.ungroup"), ["ids", "page"]);
    assert_eq!(keys("shape.rotate_diagram"), ["how", "ids", "page"]);
    assert_eq!(keys("shape.add_to_group"), ["group", "ids", "page"]);
    assert_eq!(keys("shape.remove_from_group"), ["ids", "page"]);
    // The stencil commands.
    assert_eq!(keys("stencil.open"), ["path", "id", "my_shapes"]);
    assert_eq!(keys("stencil.close"), ["id", "discard"]);
    assert_eq!(keys("stencil.new"), ["units"]);
    assert_eq!(keys("stencil.edit"), ["stencil", "on", "discard"]);
    assert_eq!(keys("stencil.save"), ["stencil", "force"]);
    assert_eq!(keys("stencil.save_as"), ["stencil", "path", "my_shapes", "force"]);
    assert_eq!(keys("stencil.copy"), ["masters", "page"]);
    assert_eq!(keys("stencil.search"), ["text", "mode", "page"]);
    assert_eq!(keys("stencil.quick"), ["stencil", "page"]);
    assert_eq!(keys("stencil.add_quick"), ["stencil", "master", "at"]);
    assert_eq!(keys("stencil.remove_quick"), ["stencil", "master"]);
    assert_eq!(keys("stencil.reset"), ["stencil"]);
    assert_eq!(keys("stencil.icon"), ["stencil", "master"]);
}
