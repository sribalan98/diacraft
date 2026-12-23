# DiaCraft design: overview

This page records what DiaCraft sets out to be, and the decisions that shape it that no other page owns. The owner approved the
design it comes from. The rules that follow from it are in [`AGENTS.md`](../../AGENTS.md). Where a sibling app's convention
differs, this design wins.

## Intent

DiaCraft is an open-source diagram editor with every feature of the reference app, every one of its file formats, and the diagram
formats people use beside it. It is written in Rust. It runs natively on macOS, Windows and Linux, and in a browser through
WebAssembly.

The reference app has no desktop version for Linux or macOS, and many organisations cannot use cloud diagram tools. People keep
asking in public for an app like this. No other open-source app combines a native editor with the reference app's shape model and
file compatibility.

DiaCraft follows the architecture, libraries and conventions of the storytold craft apps, VectorCraft and its siblings. Someone who
knows those apps should find it familiar. It is an independent project, not a product of the organisation behind them.

## Goals

- Full behavioural parity with the reference app's desktop edition, tracked feature by feature in the open
  ([`parity-checklist.md`](../parity-checklist.md)).
- Open and save every format of the reference app, and import or export the common diagram formats
  ([`file-format-parity.md`](../file-format-parity.md)).
- One engine runs the desktop app, the web build, the command line and the MCP server. Whatever a person can do, an agent can do.
- Never crash, never lose work, never damage a person's file.

Milestones set the order of the work, not its scope. A feature that comes late stays in the parity count, scored as missing, until
it is done or the owner takes it out.

## Non-goals

- A pixel-identical look. The window is laid out like the reference app's, with DiaCraft's own icons, colours and artwork.
- Shipping the reference app's stencils or templates. People can open the ones they own. DiaCraft's own are original work.

## Anti-goals

Each of these counts as failure, even when the app works:

- Any asset of the reference app's vendor, any copied copyleft code, or any GPL, AGPL or LGPL dependency, in the repository or in
  the product.
- Parity numbers that claim more than was measured, above all about the reference app.
- A menu item counted as done without the behaviour behind it.
- An engine that a window cannot sit on: for example, one that imports the whole drawing again on every command.

## Decisions

| Decision | Answer |
|---|---|
| Where behaviour comes from | Public information only: documentation, specifications, tutorials, published screenshots, blogs, wikis and public example files. Files people send us are not a source. `AGENTS.md` holds the clean-room rules. |
| Parity target | The reference app's desktop edition, in its fullest plan. A feature that only a vendor's cloud service provides counts as missing until an equivalent outside that cloud exists, or the owner takes it out. |
| How the reference app is checked | Nobody takes it apart. The files DiaCraft writes are tested by opening them in the reference app, LibreOffice Draw and draw.io. A claim about how the reference app behaves stays unverified until someone has observed it and recorded it. |
| Public sample files | An oracle. A saved VSDX file holds each cell's formula and the value the reference app last calculated, so samples hold its answers without anyone running it. Only files made by others count, and they stay out of the repository. |
| Architecture | The craft apps' layered Cargo workspace, with VectorCraft as the named reference. The document model is the ShapeSheet (below). |
| Native format | `.diacraft` is the default for drawings, stencils and templates. [`native-format.md`](native-format.md) says why it has its shape; [`diacraft-format.md`](../diacraft-format.md) specifies it. |
| VSDX and OpenDocument drawings | Both are first-class, opened and saved with equal fidelity. VSDX is the priority reference: where the two formats disagree, the reference app's behaviour wins. |
| Stencils and templates | Original work. Standard notation (flowchart, BPMN, UML, electrical) is drawn from the public standards. Network and cloud icons are original, or openly licensed with proof of the licence. Vendor marks are left out. |
| Macros | A drawing's macro project is kept as bytes and never run ([`ROADMAP.md`](../../ROADMAP.md), "Out of scope by policy"). |
| Copied code | Permissive code of the sibling apps may be copied, with a row in [`provenance.md`](../provenance.md). It serves engine and window plumbing, never as a source of claims about the reference app. |
| Dependencies | No GPL, AGPL or LGPL dependency. An unmodified MPL-2.0 dependency is allowed, with a `NOTICE` entry. |
| Licence | MIT OR Apache-2.0. The copyright holder is "the DiaCraft contributors". |

## The engine

**The document model is the ShapeSheet.** Pages, masters and shapes hold sections of rows of cells. A cell holds a formula and a
cached value with a unit. An unset cell resolves from the shape to its master, then to its style, then to the default, and only
local values are stored. Geometry, text position, connection points and glue are cells too, so the model has one source of truth.
This is where DiaCraft departs from VectorCraft's model of nodes and appearances, and why the units, formula and calc crates exist.

**Edits are cell writes.** A command reduces to a batch of cell changes. The session then recalculates only the cells the change
reaches, and reroutes the connectors glued to shapes that moved. A failure restores the snapshot taken before the command. No
command rewrites or imports the whole drawing again.

**Rules taken from the sibling apps.** Everything is a command, which menus, the command line, the control channel and the MCP
server reach through one registry. The window is thin: panels read the engine's state and act through commands. The crash rules,
the Rust-only rule, WebAssembly, time through `jiff` and fonts outside the repository all come from the siblings. `AGENTS.md` states
each one.

**What there is to reuse, and what there is not.** The siblings give the engine's spine, the ribbon and backstage, package and
colour code, text layout and much of the tooling. They give nothing for the core of the product: VSDX reading and
writing, ShapeSheet semantics, routing around obstacles, automatic layout and data-driven shapes. Most of the difficulty is there.
[`architecture.md`](../architecture.md) lists the crates and the shared libraries.

**Performance targets.** These are first guesses, to be tuned once measured, on a synthetic drawing of 10,000 shapes:

- dragging a glued shape recalculates and reroutes within one frame at 60 Hz;
- panning and zooming stay at 60 Hz;
- opening takes under 2 seconds.

## Standards from the sibling apps

The shared standards repository of the craft apps cannot be read from here. DiaCraft takes its standards from what the public
sibling repositories restate.

**Adopted:**

- `AGENTS.md` as the rules for every agent and contributor;
- the workspace lints, profiles, `clippy.toml`, `rustfmt.toml` and the nextest configuration;
- `xtask` with its gates (`ci`, `test`, `layers`, `assets`, `wasm`, `version`, `parity`, `stats`, `deny`, `brands`);
- the scored pages, with a check of their status lines.

**Replaced, because they belong to the siblings' organisation:**

| Sibling item | DiaCraft |
|---|---|
| The organisation's brand, community links and suite tables | Left out. The README says DiaCraft follows the craft conventions and is not affiliated with that organisation or the reference app's vendor. |
| The organisation's copyright line | "The DiaCraft contributors"; MIT OR Apache-2.0. |
| The organisation's app id prefix | `app.diacraft` (`AGENTS.md`, "Assets"), and a Windows installer GUID of DiaCraft's own. |
| `craft-update` | Left out: it forces the organisation's app id. A configurable prefix upstream, or an adapted copy, would bring self-update. |
| The shared release workflow | Not callable: it needs the organisation's signing secrets and runners. DiaCraft has its own release workflow (`AGENTS.md`, "CI workflows"). |
| The organisation's code-quality service, launcher catalogue, store manifest and contributor script | Left out. Credits are kept by hand in `CONTRIBUTING.md`. |

## Risks

- **Fidelity in the reference app.** Whether the reference app accepts every file DiaCraft writes is the largest risk. A file that
  opens there with a repair prompt, or reads differently, is a bug.
- **Too few usable public samples.** With few samples, the formula and routing oracles weaken, and more behaviour rests on
  documentation alone.
- **Undocumented behaviour.** Routing and text layout are not fully documented. Requirements carry a confidence tag, and their
  scores stay low.
- **Size.** DiaCraft is among the largest apps of the family. The parity count shows the distance early.
- **Legal.** No lawyer has reviewed the project. Copying a public design is a different matter from the clean-room rules, which
  cover the process.
- **Copied code drifts.** Code copied from a sibling is not shared with it, so fixes upstream do not arrive by themselves.
- **Simulated input.** Driving the window by injected input proves that the commands work, not that the app is pleasant to use.
  Problems of interaction stay unseen until a person tries the app.

## Left to the builder

The exact crate boundaries, how ZIP is read, the breakdown of work into tasks, the control channel's default port, test fixtures,
which sibling file to copy when several qualify, and the order of work inside a milestone.
