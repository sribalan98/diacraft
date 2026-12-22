---
id: my-shapes
title: My Shapes
summary: The stencils you keep for yourself: where they are on each system and in the browser, Favorites, adding masters to them, and opening and saving them.
keywords: my shapes, favorites, my stencils, personal stencils, add to my shapes, stencil folder, documents folder, browser storage, open from my shapes, save as my shapes, new stencil, masters
site: no
---
My Shapes holds the stencils you make and keep for yourself. Each one is a stencil file. You add masters to it from any stencil or from your drawing, and open it like any other stencil.

My Shapes is reached by commands from the command line and from agents. **My Shapes** in More Shapes and **Add to My Shapes** on a master's menu are greyed.

## Where the files are {#where}

On the desktop, My Shapes is a folder called **My Shapes**. DiaCraft makes the folder when you first save a stencil there.

| Where | The folder |
|---|---|
| Windows, macOS and Linux | `DiaCraft/My Shapes` in your Documents folder |
| Settings in a folder you chose (`DIACRAFT_CONFIG_DIR`, portable mode) | `My Shapes` in that folder |
| `DIACRAFT_NO_PREFS` set, or no Documents folder found | none: My Shapes lasts until you close DiaCraft |

When DiaCraft cannot find your Documents folder, it says so once. Your stencils then last for this run only.

In the browser version, My Shapes is kept in the browser's own storage for this site, up to 2 MiB. See [Files in the browser version](topic:files-in-the-browser#my-shapes).

## The names {#names}

A file of My Shapes has a plain name of at most 128 bytes. It ends in `.diacraft-stencil`, `.vssx` or `.vssm`. It holds no folder separator, no control character and no `..`.

A stencil you make is saved as `.diacraft-stencil` unless you choose another type.

## Favorites {#favorites}

**Favorites** is the stencil that comes first in the list. [Add to My Shapes](cmd:master.add_to_my_shapes) makes it the first time you add a master to it. Favorites may be of any of the three types: DiaCraft uses the one that is there.

## Add masters {#add}

[Add to My Shapes](cmd:master.add_to_my_shapes) copies masters from the Document Stencil, a stencil that comes with DiaCraft, a stencil file or a stencil you are editing.

- Choose **Favorites**, a stencil of My Shapes, or a new stencil with a name you give.
- Every master is added as a copy of its own. A name the stencil holds already gets `.1`, `.2` and so on.
- A stencil you are editing takes the masters unsaved, in one undo step. Save it to keep them.
- Any other stencil is changed and written at once. A stencil that is open to read only shows the new masters.
- A stencil holds at most 4,096 masters. If a master cannot be copied, nothing is added.

## Open and save {#open}

[My Shapes](cmd:stencil.my_shapes) lists the stencil files, Favorites first and then by name. A list shows at most 256 files and counts the rest.

[Open Stencil](cmd:stencil.open) opens one of them. [Edit Stencil](cmd:stencil.edit) and [Save Stencil](cmd:stencil.save) write it back to the same file. [Save Stencil As](cmd:stencil.save_as) with a My Shapes name makes a new file there. See [The Document Stencil and master names](topic:edit-stencils) for how a stencil is edited.

## Scripts and agents {#programs}

The command line and the MCP server use the same folder as the window. Set `DIACRAFT_NO_PREFS` to keep My Shapes in memory for one run. An agent kept to the folders you granted reaches My Shapes only when its folder is inside one of them.
