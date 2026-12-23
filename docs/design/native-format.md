# The native format: design

This page says why `.diacraft`, DiaCraft's own file format, has the shape it has. The format itself is specified in
[`diacraft-format.md`](../diacraft-format.md), and the section numbers below point there. What each file type supports is in
[`file-format-parity.md`](../file-format-parity.md).

## The owner's decisions

- **DiaCraft has a format of its own.** `.diacraft` holds a drawing, `.diacraft-stencil` a stencil and `.diacraft-template` a
  template. It is the default format for each.
- **It is a superset of VSDX and OpenDocument drawings.** The model holds every construct of both formats, so a drawing goes to
  either with nothing lost. Commands that create or edit the constructs only OpenDocument has can come later; holding them comes
  first.
- **VSDX is the priority reference, and OpenDocument drawings are equally first-class.** Each is read and written as faithfully as
  the other. Where they conflict, the reference app's behaviour wins.
- **A `.diacraft` stores the model and what the model needs, never an original file.** It stores the minimum, so that the files
  stay small.
- **Both directions keep the same content, not the same bytes.** A file survives a visit to `.diacraft` and back, and a drawing
  survives a trip out and back. Every element, attribute and value comes back; spacing, attribute order and the spelling of
  numbers may differ.
- **Macro projects and embedded objects travel with the drawing.** They are kept as bytes and never run. The person may still
  leave them out of a file with `drop_macros` and `drop_objects`.
- **A VSDX type that promises no macros takes no macro project, of any language.** Scanners and people trust the extension.
- **Save As switches the working file** to the file written. **Save keeps an opened file's format**, with no question.
- **A drawing that came from an OpenDocument file keeps its whole model.** The codec is tuned to meet the size targets, and the
  format stays self-contained: a program reads it from the public specification alone.
- **The specification is public.** It names formats only, never a proprietary application.

## Why a format of its own

- **A drawing needs a home that belongs to neither vendor.** The model can then hold everything both formats say, and either
  writer writes any drawing from the model.
- **Keeping the original file inside would make large files and a second truth.** It would also keep data the model cannot see,
  so a visit would hide losses instead of showing them.
- **Same content is a promise that can be checked.** Byte identity cannot survive a writer that lays a file out its own way;
  content can, and one checker tests it (section 4).

## What lossless means

- **A visit.** A VSDX file or an OpenDocument drawing saved as `.diacraft`, opened again and saved back in its own format has the
  same content as the file it started from. Pictures, embedded objects, macro projects, fonts and thumbnails keep their bytes.
- **An edit.** An edited file differs only where the edit touched, plus the bookkeeping an edited save writes: modified dates,
  the writing application's name, and a thumbnail made again or left out.
- **A trip out.** A `.diacraft` drawing saved as either format and read back gives the same model. The one exception is the held
  values of the format the trip went through: the writer may add its own, such as a style name.
- **Saves in the file's own format.** While the working file is a VSDX file or an OpenDocument drawing, Save splices into that
  file's bytes on disk. A `.diacraft` never stores those bytes.

## The package

**A zip, read and written by `diacraft-container`.** It gives bounded reading, raw copies of entries, and the same bytes for the
same input. The format is not an OPC package, because OPC types every part and cannot copy an entry raw. It is not an OpenDocument
package either, because the OpenDocument reader would claim it.

**XML, not JSON.** The data the model keeps without a typed field is XML, and the XML codecs for sheets already existed. The
document model is the ShapeSheet, and a sheet is XML in both formats.

**One part per page and per master.** Each part stays under the container's cap for one entry. A page is decoded and charged to
the budget on its own. A save raw-copies the parts of the pages and masters it did not change, so a large drawing stays cheap to
save.

**The `mimetype` entry comes first, stored and with no extra field** (section 2.3). The media type then sits at a fixed offset,
where a file manager's magic rule can match it. The engine looks for it before it tries the OpenDocument and VSDX readers. The
extension only gives a warning: the bytes decide.

**The manifest lists every entry exactly once** (section 2.4). An entry it does not list, or a listed entry that is missing, makes
the file damaged. The reader refuses it in words and guesses nothing.

**Bytes are stored once** (section 2.6). Each distinct byte string is one entry, found by size, then hash, then bytes. A picture
that many shapes show is stored once, and the decoder gives every shape that shows it one shared copy.

**A damaged picture does not refuse the open.** A lost picture would otherwise lose the whole drawing. The picture is marked
missing, a theme or part whose bytes are lost is left out, and a note names each loss.

**The same model gives the same bytes** (section 2.9), except the preview picture, which depends on the machine's fonts. A test
can compare bytes, an unedited save gives the same file, and a diff between two files shows only real changes.

**Every byte is hostile** ([`AGENTS.md`](../../AGENTS.md), "Never crash"). The reader keeps to the container's caps and the
model's own caps, checked before anything is allocated. One work budget covers the whole open. A carried picture or macro project
is copied as bytes, never read as a package or parsed. Section 6 gives the limits.

## Versions

**The version is major.minor** (section 5). A reader refuses a major version it does not know, in words that name it. It opens a
higher minor version: it keeps a part whose role it does not know and raw-copies it at every save, unless the manifest marks the
part required.

**Unknown content survives an older build.** An element or attribute an older reader does not know stays on its object and is
written back at the same place. It is never emitted into a VSDX or OpenDocument file. A newer writer stamps that content with a
fingerprint of what the older version of the format also holds. When the newer build reads the file back and the fingerprint does
not match, an older build edited the object, and the content is dropped. So an older build never loses a newer build's data,
and never makes it lie.

**Older files read.** A newer reader reads every older 1.x file. A change that moves data from one field to another comes with a
migration step in the decoder.

**The writer states the lowest version that has everything the file uses.** A minor version adds optional names, and a drawing
that uses none of them is the same file as before: 1.2 is stated only when a shape names the part its relationship ids belong to
(section 3.7).

## The model codec

**It lives in `diacraft-sheetxml`, at layer L2.** The data DiaCraft carries inside VSDX and OpenDocument files is made of the same
fragments of the model. A format crate at L3 may not use another, so the codec sits below them. The `native` crate (L3) holds the
package and depends on `container`, `doc` and `sheetxml`, never on `vsdx` or `odg`. The engine joins them.

**One namespace, `urn:app.diacraft:extension`** (section 3.1). The VSDX solution part and the OpenDocument carriers use it too, so
there is one vocabulary to keep in step. It moved once, before the first public release: every reader reads the earlier spelling
as DiaCraft's own, and no writer writes it.

**Each field of the model has exactly one encoding.** A typed field is an attribute or a child element of its object. Kept
attributes are a list of `attr` children, in order.

**A kept element is written as data, never as literal XML.** A literal kept element would keep prefixes its source declared on an
ancestor, so the part would not be well-formed for namespaces. A kept attribute written as an attribute could also clash with a
typed one. The data form is exact by construction.

**The sheet keeps the names both formats' readers know:** `Cell` with `N`, `V`, `F`, `U` and `E`, `Section` and `Row`.

**Small files come first.** The model part is most of a `.diacraft`, so the vocabulary is short, defaults are left out (the
specification states each one), cells take a compact form, and the codec adds nothing the model does not hold.

**decode(encode(m)) equals m, for every model the engine can hold.** The model is the only thing a `.diacraft` keeps, so any drift
loses content for good:

- every number is written as Rust's shortest decimal that reads back exactly, `-0.0` included;
- every string comes back exactly: characters XML forbids are escaped by the codec's own form, and CR, tab and line feed inside
  attributes are written as character references, so a parser does not normalize them;
- kept attributes, kept elements, rows and connections keep their order, and duplicates the model allows are kept;
- an absent field and an empty one stay apart.

## Where a construct goes

A construct of either format goes to the first of these homes that fits it:

1. **A cell**, when a ShapeSheet cell or section means the same thing. Both readers fill it, and both writers write it natively.
2. **A held value beside stand-in cells**, when cells can only approximate the construct. An OpenDocument hatch is a fill pattern
   in the cells, and the hatch's exact definition is a held value.
3. **A typed slot**, when nothing in the ShapeSheet means the construct: metadata, settings, part lists, relationships, style and
   layer names, and macro projects as bytes.
4. **Kept data tagged with its format**, for markup that no field reads.

Two rules go with it:

- **No cell is invented for one format's construct.** It would be written into VSDX files, where the reference app does not know
  it.
- **A held value never overrides a cell.** It is used only while its stand-in cells are as the reader set them. Otherwise the cells
  win, so the ShapeSheet stays the one source of truth.

**Kept data says which format it came from** (sections 3.12 and 3.15). The existing kept fields stay VSDX's, because the model is
shaped like VSDX and VSDX is the priority reference. Each object that can carry OpenDocument markup has a separate slot for it.
Each writer emits its own format's data natively and routes the other format's data to its carrier. Nothing is stripped.

**A held value carries the stamp of its stand-in cells** (section 3.17). A writer of the held value's format uses it while the
stamp still matches, and writes from the cells otherwise. No command needs to know about held values: an edit is a cell write. An
edit does not drop a held value, so an undo that puts the cells back makes it good again.

**A save keeps the units of lengths.** `2cm` comes back as `2cm`, not as the same length in inches. A change of unit is more than
the spelling of a number, and a converted length may not read back to the same value.

## Saving to a VSDX or OpenDocument file

**Two paths.** The splice writers write into the bytes of the working file on disk, for Save and for a Save As to the same format.
The model writers write a file from the model alone, for everything else: a Save As from a `.diacraft`, a save across the two
formats, and the first save of a drawing made in DiaCraft.

**Which path depends only on the working file.** A `.diacraft` drawing then writes the same file whether or not it was opened
again: the bytes a session happened to read never change what it writes. A test saves in a session and again after a reopen, and
compares the bytes.

**Same content has one definition and one checker** (section 4). It serves the tests, `diacraft-cli roundtrip --via diacraft` and
`compare --content`. It is public, so another program knows what a round trip must keep. It compares parts by name, XML by
namespace and local name, attributes as a set, typed numbers by value, and children in order except where the format gives their
order no meaning. The checker is tested itself: planted differences must fail, planted reformatting must pass, and a file against
itself must pass.

**The content stamp tells an edited drawing from an unedited one** (section 2.7). A model writer has no file to compare with, and
a session's dirty flag does not survive a reopen. So `state.xml` keeps a fingerprint of the model taken when the drawing was read
from a VSDX or OpenDocument file. While the model still matches it, the writer writes the bookkeeping as it was read. Otherwise it
writes the bookkeeping of an edited save. An undone edit makes them match again.

**Signatures are kept, and the person is told they break.** The parts a signature covers differ as bytes after a visit, so it fails
to verify. The signature parts are content, so they are written back, and the save note counts them.

**The ID ledger outlives a session** (section 2.7). Formulas, connections, held values and carried items name shapes by id. A
deleted shape's id given again after a reopen would point a stale reference at another shape. The ledger keeps, for each page,
the highest shape id ever given. A hostile ledger can only raise the marks, never lower one below the model's ids.

**Nothing is refreshed across DiaCraft versions.** The stored model is authoritative. A newer reader's gains reach a drawing only
when the person opens the VSDX or OpenDocument file again.

## The trip out and back

**A file DiaCraft writes carries only what its format cannot say, item by item** (section 7). The whole package inside the file
would break three rules:

- a VSDX file must not hold a second copy of a cell, and must draw the same without DiaCraft's part;
- an OpenDocument drawing must not hold a hidden copy of the drawing;
- a whole copy cannot tell which shapes another program changed, so it would undo that program's edits or be thrown away whole.

**Each item is keyed and stamped.** It names its object by page id, shape id, master id or style name. Its stamp is a fingerprint
of the native output it sits beside.

**Where it rides.**

- **In a VSDX file**, in DiaCraft's solution part, read up to 64 MiB. Bytes go in package parts of DiaCraft's own, named by
  DiaCraft, because an OpenDocument entry name may hold a space and a VSDX part name may not.
- **In an OpenDocument drawing**, on each shape's own automatic style, and in DiaCraft's document file for groups, frames and the
  document. Bytes go in entries of their own under `DiaCraft/`. Base64 inside the XML would cost a third more and count against
  the document file's cap.

**When another program edits the file.** Reading the file back builds the model from its native markup, plus the carried items
that still fit. An item whose stamp does not match the markup beside it is dropped, so the other program's edit wins. An item whose object is gone
is dropped silently. A file read back is a separate drawing: DiaCraft never merges a `.diacraft`'s own copy into it, which would
undo the other program's edit.

## Sizes

Storing only the minimum sets the targets:

- at the median of the sample files, a `.diacraft` is no larger than the file it came from;
- at the 95th percentile, it is no larger than 1.5 times that file.

A drawing from an OpenDocument file is the one at risk: its reader rebuilds many cells from little markup. The codec's
tuning answers it; the model stays whole.

## The save note

A Save As to a VSDX or OpenDocument file may need a note of up to three parts, each shown only when it applies:

- **Carried data:** the file holds data its format has no place for; DiaCraft reads it back, and another program that saves the
  file may leave it out.
- **Macro projects and objects:** the file carries them, its own programs may not show them, and DiaCraft never runs macros.
- **Signatures:** how many fail to match the file.

The window shows the note in words. The command line and the MCP server get it as a structured field, never as a warning. With
nothing to say, there is no note.

## Risks

- **A visit depends on a complete model.** Anything the model fails to hold is lost for good on a visit, where a stored original
  would have kept it. Round trips over sample files and the codec's exactness tests guard it.
- **A checker that ignores too much passes losses.** It ignores a short, stated list of differences, each tied to the owner's
  definition of content or to the format's specification.
- **Accepted, and said in the save note:** other programs may drop carried data, signatures break on every visit, and scanners
  may flag a file that carries a macro project.
- **Hostile files in a format of DiaCraft's own.** Fuzz targets and crafted cost tests cover the reader, and carried part names
  and sizes are checked against the target's rules before they are written.
