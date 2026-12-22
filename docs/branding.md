# DiaCraft branding artwork

DiaCraft's own artwork: the app icon, the cover and the splash picture, how the app shows them, and how they were made.

## The files

| File | Size | Use |
|---|---|---|
| [Icon master](../assets/branding/diacraft-icon-master.png) | 1254 × 1254 px, RGB PNG | The opaque square source of the platform icons |
| [Runtime icon](../assets/branding/diacraft-icon-256.png) | 256 × 256 px, RGB PNG | The native window icon and the web favicon |
| [Cover](../assets/branding/diacraft-cover.png) | 1672 × 941 px, RGB PNG | The landscape cover, about 16:9, of the File view's Home and the README; also the splash popup and About DiaCraft above one pixel to the point, where the window has it |
| [Splash copy](../assets/branding/diacraft-splash.png) | 836 × 470 px, 256-colour PNG, about 206 KB | The cover at half its size: the splash popup and About DiaCraft at one pixel to the point, and the web build's until the cover arrives (`crates/ui-egui/src/window/splash.rs`) |

The octopus coordinates a process rectangle and a decision diamond: its branching arms tie the craft apps' creature convention to
diagramming. The cover pairs it with the name **DiaCraft** and the words **Diagramming software**. The palette is near-black ink
`#0b0b0c`, warm paper `#efe9dc` and DiaCraft teal `#007a8c`, the light theme's accent in `crates/ui-egui/src/window/theme.rs`. The
rasters are antialiased, not three-colour indexed files.

The icon master is opaque and square; there is no SVG master. Rounded clipping, macOS padding, small-size adjustments and the ICO
and ICNS containers are platform export work. The cover's lettering is generated raster art, made with no font file.

## In the app

- `crates/ui-egui/src/window/branding.rs` decodes the bundled artwork under exact size and allocation limits, caches one texture of each
  per app, and reports load errors. The hostile stencil-image decoder is a separate one.
- The web build does not bundle the cover or the splash copy. `cargo xtask site --web` copies them into the site's `app/assets/`
  under hashed names. The window fetches them when it first shows them (`asset_host.rs`), with the same decode and limits, and a
  picture it cannot get is a placeholder and a notice. The icon is the page's own `<link rel="icon">`, through Trunk's local asset
  pipeline, with no JavaScript, font or remote request.
- The cover keeps its aspect ratio and takes at most 30% of the Home body's height, up to 240 points. Home scrolls, and keyboard
  focus scrolls the Blank drawing tile into view.
- `apps/diacraft/src/main.rs` gives the native viewport its window icon. The in-app top bar shows no logo.
- The splash popup is 836 × 470 points on every screen (the owner: "same size on every screen"), scaled down only to fit a small
  window. The version, git release, year and licence are painted over its lower left corner in the art's two inks (`splash_ink`
  and `splash_link` in `theme.rs`).
- Where the popup has more pixels than the copy, it is drawn from the cover, which the desktop app carries; the web build draws the
  copy scaled up until it has fetched the cover. Both pictures hold the text at the same place, and a test holds the text's corners
  clear of art in each.

## The app id on Linux

The desktop file name, `Icon`, `StartupWMClass`, the runtime app id and the macOS `CFBundleIdentifier`
(`packaging/macos/Info.plist`) are all `app.diacraft`, from the domain `diacraft.app`. The file namespace is
`urn:app.diacraft:extension` ([the file format](diacraft-format.md), 3.1). The window library ignores the runtime icon on Wayland,
so Linux needs the desktop entry `packaging/linux/app.diacraft.desktop` (`Exec=diacraft %F`) and the icon in a hicolor theme. For
an installed `diacraft` on `PATH`:

```sh
install -Dm644 assets/branding/diacraft-icon-256.png "${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps/app.diacraft.png"
install -Dm644 packaging/linux/app.diacraft.desktop "${XDG_DATA_HOME:-$HOME/.local/share}/applications/app.diacraft.desktop"
```

On KDE, refresh the application cache with `kbuildsycoca6`. Under KDE Plasma on Wayland, the window asks for the app id
`app.diacraft` (`WAYLAND_DEBUG=1` shows `set_app_id`), and its title bar shows the octopus only while the entry is installed. An
entry registered under an earlier app id is a separate entry: remove its files by hand.

## Exports

The splash copy is the cover halved with the same filter, as a palette picture with no dithering, so that the cream under the text
keeps its exact colour. It is a mechanical export of the cover and shares its terms.

```sh
magick assets/branding/diacraft-cover.png -filter Lanczos -resize 836x470! -strip -dither None -colors 256 PNG8:splash.png
zopflipng -y --iterations=15 splash.png assets/branding/diacraft-splash.png
```

The runtime icon, with ImageMagick 7.1.2-35 Q16-HDRI x86_64:

```sh
magick assets/branding/diacraft-icon-master.png -filter Lanczos -resize 256x256 -strip PNG24:assets/branding/diacraft-icon-256.png
```

## Document and installer artwork

- The drawing files' icon is the folded sheet with the octopus stamp. Drawings, stencils and templates of the VSDX family and
  OpenDocument drawings have lettered sheets for the four supported extensions, each in its platform's icon container. The app
  mark stays the running program's and its launcher's.
- The installer banner uses the app mark. The installer panel, the disk image background and five window illustrations were made
  for DiaCraft. Inter Bold letters the formats and Inter Medium the disk image caption, as raster.
- The window pictures fit a 4:3 slot and keep their alpha channel. The browser fetches a small indexed PNG when its illustrated
  surface shows.
- [The attribution table](../ATTRIBUTION.md) lists the paths and credits.

## Sources of the convention

Public sibling repositories, read on 2026-11-11 from read-only clones, show the craft apps' convention: an engraved creature
portrait in ink, paper and a product colour, its body running off the tile. Their current functional icons are labelled
placeholders. The sources are the [GridCraft icon notes](https://github.com/storytold/gridcraft/blob/1f4c67ef0a0200e48d832c7cbbb5570b743b7837/assets/app-icon/README.md), the attributions of
[WordCraft](https://github.com/storytold/wordcraft/blob/aeae018cfd1c1f0f5bfa09ab45eefc1b4e9ac584/ATTRIBUTION.md) and [DeckCraft](https://github.com/storytold/deckcraft/blob/4c1d77ddce19d75d4cea08da4b61260df250ae31/ATTRIBUTION.md), and the icons of
[VectorCraft](https://github.com/storytold/vectorcraft/tree/main/assets/app-icon), [DesignCraft](https://github.com/storytold/designcraft/tree/main/assets/app-icon) and [FigCraft](https://github.com/storytold/figcraft/tree/main/assets/app-icon).

The shared standards repository was not reachable, so the art follows the convention as the siblings restate it. Sibling images
were viewed for context only: none was given to the generator, traced, copied or included.

## Generation record

The built-in `image_gen` tool made the art, not the fallback command line; it shows no model or version. The prompts' sizes were
requests, and the table above has the measured sizes. The octopus came from a text prompt alone, and the cover's one image
reference was the new icon. Discarded drafts are not kept.

### Initial icon prompt

```text
Use case: logo-brand.
Create a beautiful, polished professional application icon for DiaCraft, a diagram creation tool. Original artwork.
Subject: an intelligent octopus, depicted as a refined engraved natural-history portrait, coordinating a tiny flowchart. Tight heroic crop: large elegant rounded mantle and alert natural eyes in the upper-middle; sculptural curling arms fill the lower half and run off the bottom tile edge. Two outer arms extend upward and hold a simple cream rounded rectangular process node on the left and a cream diamond decision node on the right; a clean thin right-angle connector links the two nodes behind the octopus. Make the diagram relationship immediately legible; only these two generous nodes, no tiny symbols, no letters.
Style: exquisite hand-engraved black linework, confident silhouette, selective crosshatching and carved contours, creamy highlights. Sophisticated editorial engraving with the clarity and presence of a premium desktop app icon. Noble and calm, not a cartoon, not sinister; no human clothing.
Palette: only near-black ink #0b0b0c, warm paper #efe9dc, and DiaCraft teal #007a8c (antialiasing permitted). Solid teal background. No gradients, 3D lighting, glow, bevel, texture in the background, or drop shadow.
Composition: square 1024x1024 image, a full-bleed rounded square tile, corner radius about 22% of the side, no outer border, no inner frame or circular medallion, no inset margin. Transparent corners outside the rounded square. Portrait fills the tile confidently but eye/head and the two diagram shapes stay within the safe area. Crisp bold contours and well-separated light areas survive small sizes. The body is deliberately cropped by the tile bottom. No text, no watermark, no copied logos.
```

### Final opaque master prompt

The final pass took the earlier DiaCraft draft as its reference.

```text
Create an OPAQUE SQUARE MASTER variant of the supplied original DiaCraft illustration. Keep exactly the same octopus, pose, shapes, engraved detailing and composition. The only change is the background: solid flat teal #007a8c covering EVERY background pixel out to ALL FOUR SQUARE corners, with no corner rounding. This is a full rectangular print, not a cutout. Remove the black smoky area above the octopus and all vignettes or discoloration from the teal field; that area must be flat teal. No transparency anywhere. Only three inks: black #0b0b0c lines, cream #efe9dc figure and shapes, teal #007a8c background. No gradient, texture, lighting, shadows or holes. Preserve original engraved illustration. Square canvas, 1024x1024.
```

### Cover prompt

Its reference was the opaque icon master.

```text
Use case: ads-marketing. Create a polished professional software cover graphic for DiaCraft in a wide 16:9 landscape composition, ideally 2560x1440 or the highest available resolution.
Reference image role: this is DiaCraft's new original app illustration. Reuse the SAME engraved octopus identity, its alert eyes, head proportions, elegant arm curves, and the process rectangle plus decision diamond it holds. Extend and recompose the illustration for a cover, not a screenshot or product mockup.
Art direction: premium editorial software identity, warm ivory #efe9dc paper background, near-black #0b0b0c engraved drawing and typography, rich teal #007a8c accents. Flat three-ink aesthetic, crisp modern layout paired with exquisite antique engraving, calm and confident, lots of intentional negative space.
Layout: left 47% is a generous clean text column with left-aligned typography. Right 53% is a dramatic oversized engraved octopus portrait with elegant arms, cropped confidently by the right and bottom edges, behind and around it a few clean teal orthogonal connector lines and empty rounded rectangles and decision diamonds. Keep the diagram vocabulary deliberate, sparse and structurally coherent. The right background remains warm ivory; use teal fills inside selected diagram nodes and generous teal negative space between forms, no framed square icon or circular badge.
Exact text, no other text: main wordmark "DiaCraft" in large refined bold modern sans-serif, black, correct upper/lower case, one line in the left column. Beneath it a smaller refined sans-serif label "Diagramming software" in teal. Make the main title imposing and optically balanced, roughly 15% of image height. Under the subtitle leave breathing space and add a small elegant three-node schematic in teal (rounded rectangle to diamond to rounded rectangle) as a quiet baseline motif.
No UI screenshots, no platform/vendor logos, no website address, no fake text, no badges, no gradients, no 3D effects, no paper distress, no decorative borders. The final image should feel like carefully art-directed professional open-source software branding.
```

## Tests

- The bundled-image test checks decoding, truncated input and wrong sizes.
- The Home tests keep the cover's aspect ratio and a usable drawing action at narrow widths. The top bar paints no app image.
- The web entry-point tests count Trunk's local favicon asset.
- `desktop-file-validate` passes for the desktop entry. Of the desktops, only KDE Plasma on Wayland has been checked by eye.
