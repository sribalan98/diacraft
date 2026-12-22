# Forked dependencies

Some libraries DiaCraft is built from come from forks in the [`intergrado`](https://github.com/intergrado) organisation, not from
an official release. [`Cargo.toml`](../Cargo.toml) pins each at a full revision. A fork stays only while DiaCraft needs something
no official release holds: once upstream merges and releases the changes, the pin goes back to the official version and the fork
leaves this page.

| Fork | Upstream and licence | Back to the official version |
|---|---|---|
| [`intergrado/egui`](https://github.com/intergrado/egui) | [emilk/egui](https://github.com/emilk/egui), MIT OR Apache-2.0 | When an egui release holds the changes. |
| [`intergrado/winit`](https://github.com/intergrado/winit) | [rust-windowing/winit](https://github.com/rust-windowing/winit) 0.30.13, Apache-2.0 | When a winit release holds the fixes and DiaCraft takes Finder's document opens itself. |
| [`intergrado/rfd`](https://github.com/intergrado/rfd) | [PolyMeilex/rfd](https://github.com/PolyMeilex/rfd) `master`, past 0.18.0, MIT | When an rfd release holds the changes. |
| [`intergrado/winprint.rs`](https://github.com/intergrado/winprint.rs) | [ArcticLampyrid/winprint.rs](https://github.com/ArcticLampyrid/winprint.rs): `winprint` BSD-3-Clause, `craft-winprint-gdi` MIT OR Apache-2.0 | When a winprint release holds the fixes and craft-libs takes it. |
| [`intergrado/clipboard-win`](https://github.com/intergrado/clipboard-win) | [DoumanAsh/clipboard-win](https://github.com/DoumanAsh/clipboard-win) 5.5.0, BSL-1.0 | When a clipboard-win release holds the reading calls. |
| [`intergrado/accesskit`](https://github.com/intergrado/accesskit) | [AccessKit/accesskit](https://github.com/AccessKit/accesskit), the release of `accesskit_unix` 0.24.2, MIT OR Apache-2.0 (`accesskit_winit` Apache-2.0) | When an AccessKit release is on zbus 6. |
| [`intergrado/atspi`](https://github.com/intergrado/atspi) | [odilia-app/atspi](https://github.com/odilia-app/atspi) `main`, Apache-2.0 OR MIT | When an atspi release holds the move to zbus 6 and an AccessKit release takes it. |
| [`intergrado/craft-libs`](https://github.com/intergrado/craft-libs) | [storytold/craft-libs](https://github.com/storytold/craft-libs), MIT OR Apache-2.0 | When the pull requests merge, the lines move to storytold/craft-libs. |

## egui

- On Windows, a key typed with Ctrl and Alt held (AltGr, such as `€` or `@`) keeps its text.
- Its `epaint` reads, shapes and draws text with DiaCraft's own font crates (skrifa 0.50, harfrust 0.16, vello_cpu 0.5), so the
  web app carries one copy of each.
- It follows the storytold craft apps' maintained 0.37 line, with their egui patches for text input, input methods, numpad keys,
  right-to-left text and menus, accessibility, extra windows and lost graphics devices.
- Its web build holds the two bundled typefaces compressed and unpacks each the first time it is asked for.
- Our pull requests, all drafts: [#8970](https://github.com/emilk/egui/pull/8970) (Ctrl+Alt), [#8971](https://github.com/emilk/egui/pull/8971) (Windows letter keys), [#8972](https://github.com/emilk/egui/pull/8972) (text layout
  cache) and [#8973](https://github.com/emilk/egui/pull/8973) (multi-pass textures). Others' cover further patches: [#8657](https://github.com/emilk/egui/pull/8657), [#8577](https://github.com/emilk/egui/pull/8577), [#8812](https://github.com/emilk/egui/pull/8812), [#8821](https://github.com/emilk/egui/pull/8821) and
  [#8641](https://github.com/emilk/egui/pull/8641) (merged). The rest need porting to current egui first.

## winit

- macOS delivers a drawing opened from Finder to the app. Upstream closed [#1751](https://github.com/rust-windowing/winit/issues/1751) and leaves document opens
  to the app's own `NSApplicationDelegate`, so this change is not proposed.
- On Linux under Wayland, the activation token DiaCraft hands to the browser of a followed link carries the serial of the click,
  which a desktop may check before it brings the browser to the front. That change is another contributor's, open as
  [#4783](https://github.com/rust-windowing/winit/pull/4783) (0.30) and [#4782](https://github.com/rust-windowing/winit/pull/4782) (current winit).
- It carries the storytold craft apps' window, display scale, clipboard, text input, fullscreen and touchpad fixes.
- KDE's window blur, whose protocol files are LGPL, is built only on request, and no DiaCraft build asks for it.
- Our pull request: [#4869](https://github.com/rust-windowing/winit/pull/4869) (X11 scale factor). Others' cover further fixes: [#4746](https://github.com/rust-windowing/winit/pull/4746), [#4587](https://github.com/rust-windowing/winit/pull/4587), [#4727](https://github.com/rust-windowing/winit/pull/4727), [#4650](https://github.com/rust-windowing/winit/pull/4650), [#4749](https://github.com/rust-windowing/winit/pull/4749), [#4478](https://github.com/rust-windowing/winit/pull/4478), [#4744](https://github.com/rust-windowing/winit/pull/4744), [#4692](https://github.com/rust-windowing/winit/pull/4692), [#4729](https://github.com/rust-windowing/winit/pull/4729);
  merged: [#4341](https://github.com/rust-windowing/winit/pull/4341), [#4651](https://github.com/rust-windowing/winit/pull/4651), [#4745](https://github.com/rust-windowing/winit/pull/4745), [#4747](https://github.com/rust-windowing/winit/pull/4747).

## rfd

- The Save dialog's chosen format sets the file name's extension on Linux, macOS and Windows, also on a Mac where an installed
  application declares a type that prefers another extension.
- An extension of two parts, such as `.drawio.svg`, is taken as one, also in the name the Windows dialog shows after a switch of
  format. The macOS dialog names it in a line under its list of types.
- It holds upstream's fixes to the zenity fallback on Linux ([#352](https://github.com/PolyMeilex/rfd/pull/352)), which no release holds.
- Pull requests: [#341](https://github.com/PolyMeilex/rfd/pull/341) (Linux portal, another contributor's), [#369](https://github.com/PolyMeilex/rfd/pull/369) (macOS, without our later fix for such
  applications) and [#370](https://github.com/PolyMeilex/rfd/pull/370) (Windows). The changes for extensions of two parts are not offered.

## winprint.rs

- It holds the storytold craft apps' fixes to printing on Windows, at the revision that craft-libs' print crate names; DiaCraft
  reaches it through that crate.
- Its `winprint` compiles the PDFium download tools only for its `pdfium` feature, which the print crate leaves off.
- It writes its print ticket debug text by hand, without `fmt-derive`, which brought an unmaintained crate: [#30](https://github.com/ArcticLampyrid/winprint.rs/pull/30).
- Some of storytold's fixes are upstream, others need porting, and the GDI crate needs an upstream issue first.

## clipboard-win

Two safe calls give the size of the enhanced metafile (EMF) behind the Windows clipboard's handle and read it, so that a picture
copied in another program pastes as a vector: [#44](https://github.com/DoumanAsh/clipboard-win/pull/44). The call that puts one is in clipboard-win 5.5.0 ([#43](https://github.com/DoumanAsh/clipboard-win/pull/43)).

## AccessKit

- Screen readers on Linux reach DiaCraft's window through AccessKit's Linux adapter, which talks to the desktop's accessibility bus
  with zbus.
- AccessKit's releases are on zbus 5, whose `zvariant`, `zvariant_derive` and `zbus_names` are unmaintained: zbus 6 holds them.
- The fork is the release of `accesskit_unix` 0.24.2 with the Linux adapter moved to zbus 6 and to atspi 0.31, which comes from the
  atspi fork. Every AccessKit crate the build uses comes from this one revision.
- No pull request: the move needs an atspi release on zbus 6 first. Upstream follows it in [#881](https://github.com/AccessKit/accesskit/issues/881).

## atspi

The AT-SPI types and calls that AccessKit's Linux adapter uses, on zbus 6. The fork is upstream's `main` with another contributor's
open pull request that moves it, unchanged: [#391](https://github.com/odilia-app/atspi/pull/391).

## craft-libs

- It is the maintainer's own shared library of the craft apps' common crates. They hold printing, PDF writing, settings, window
  helpers, translations (`craft-i18n`), the spelling check (`craft-proof`), `craft-pathops` (the shape operations), `craft-snap`
  (snapping) and `craft-effects` (3-D solids, with which the renderer draws turned shapes).
- `krilla` (with its font subsetter `subsetter`, both on the app's skrifa 0.50), `hayro-*` and `linesweeper` come with it.
- `krilla` takes base64 0.23 without its default features, as the app does, so the build holds one copy and no SIMD decoder.
- `craft-pathops` is storytold's crate, on `craft-geom`'s paths, with limits added on the fork's `diacraft/pathops-guards` branch.
  Each sweep is bounded in its work, its output, the path elements it is given and the places where its lines cross. Checked
  forms report every refusal as an error, and a split of paths where they cross keeps open paths open, for Trim. The same branch
  moves `craft-effects` onto `craft-geom`. The `linesweeper` it sweeps with is storytold's vendored copy, unchanged.
- `craft-i18n` writes dates on jiff, not chrono (the commit offered in #4287). The crates that only translate take it without its
  date parts, so the time zone database stays out of the web module. `craft-pdf` writes its PDF dates on jiff too, so chrono is
  not built.
- `craft-print` names a sheet's paper to CUPS, so a job prints on the paper it was laid out for, not the printer's default.
- Pull requests: [#9852](https://github.com/storytold/craft-libs/pull/9852) to [#9857](https://github.com/storytold/craft-libs/pull/9857) (`craft-pathops`'s limits), and [#4287](https://github.com/storytold/craft-libs/pull/4287), [#4288](https://github.com/storytold/craft-libs/pull/4288), [#4289](https://github.com/storytold/craft-libs/pull/4289), [#4290](https://github.com/storytold/craft-libs/pull/4290), [#4291](https://github.com/storytold/craft-libs/pull/4291), [#4292](https://github.com/storytold/craft-libs/pull/4292), [#4293](https://github.com/storytold/craft-libs/pull/4293) (translation and spell
  checking). `craft-snap`, `craft-effects`, the `craft-pdf` dates and the CUPS paper and `krilla`'s base64 0.23 have no pull request.
