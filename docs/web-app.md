# DiaCraft web app

The web app is DiaCraft's editor window in a browser tab, at `https://diacraft.app/`. `apps/diacraft-web` starts the window, `DiacraftApp`, on a canvas through eframe's web runner. It draws with WebGPU where the browser has it and with WebGL 2 where not. [The website notes](website.md) cover the pages of `https://diacraft.dev`, which link the app.

## Build and check

`cargo xtask site --web [--dist DIR] [--out DIR] [--app-out DIR] [--app-url URL] [--stencils DIR] [--module FILE]` builds both sites:

1. It runs `cargo xtask site`, then copies `site/` into the pages' folder (`dist/site`, or `--out DIR`) and checks the copy.
2. It runs `trunk build --release --locked` in `apps/diacraft-web`, or takes a finished build from `--dist DIR`.
3. It makes the app's folder (`dist/app`, or `--app-out DIR`), adds the stencil files ("Stencil files") and checks the folder.
4. It reads the function names of the module cargo built: `wasm32-unknown-unknown/web/diacraft-web.wasm` of the target folder, or `--module FILE`.

`--app-url URL`, or `DIACRAFT_APP_URL`, sets the app's address for a preview: an HTTPS address, `http://localhost:PORT` or `http://127.0.0.1:PORT`. The two folders are two deploys, so neither may be inside the other. A folder under `dist/` from an earlier run is cleared, and any other full folder is refused.

**Tools.** `trunk` 0.22.2, `wasm-bindgen` at the version of its crate in `Cargo.lock`, and binaryen's `wasm-opt` at the version `Trunk.toml` names (`version_133`). Install them with `cargo install --locked trunk@0.22.2` and `cargo install --locked wasm-opt@0.133.0`. The release workflow installs their release archives, each checked against a SHA-256, and `integration-tests/xtask/it/site/web_site.rs` holds its versions to the lock and `Trunk.toml`.

The command is no step of `ci`, where `cargo xtask wasm` compiles the app. A warm build takes about 40 seconds, a cold one a few minutes (fat LTO).

**The page.** trunk starts the app with an inline script, which the app's content security policy refuses. The command replaces it with `start.js`, the loader, loaded by `src`; the styles are `apps/diacraft-web/page.css` for the same reason. The start page, `apps/diacraft-web/index.html`, has its own title and description. The command adds the canonical address, the `og:*` and `twitter:*` tags and a `WebApplication` block of structured data. It also writes `robots.txt`, a `sitemap.xml` of the one address and `social.jpg`. `seo::check_app` holds them.

## Loading in parts

`cargo xtask site --web` cuts the module into parts of at most 8 MiB, named `parts/diacraft-web-N-<16 hex digits of its SHA-256>.wasm`. The `.wasm` ending makes Cloudflare compress them. `manifest.json` gives the module's size and SHA-256, and the file, size and SHA-256 of each part and asset.

`start.js` is `apps/diacraft-web/loader.js`, the site's one script that is not generated. It fetches the parts in parallel and has the browser compile them with `WebAssembly.compileStreaming` while bytes arrive. It holds each part to its length and, with `crypto.subtle`, to its SHA-256. The program starts only when every part has passed.

A part that is missing, wrong, an HTML page or stalled for 30 seconds is told in words with **Try again**. A bad manifest or glue is told the same way. The loader takes at most 64 KiB of manifest and 16 parts and 64 MiB in all, and only plain file names of its own folder. The page preloads the manifest and the parts, so the load is 11 requests, all to the app's own address. A progress bar shows the bytes until the first frame.

## Data outside the module

The window fetches these files from the app's folder when it first needs them, through an `AssetHost` (`crates/ui-egui/src/host/asset_host.rs`; the page's side is `apps/diacraft-web/src/assets/web.rs`). Each has a hashed name.

| File | Size | Fetched when |
|---|---|---|
| Splash picture | 0.20 MiB | the program starts |
| Cover | 2.29 MiB | the File view first shows Home |
| Licence list, `THIRD-PARTY-LICENSES-WEB.txt` | 0.21 MiB | the licence window first opens |
| Help topics, `help-en-<16 hex>.md` | at most 4 MiB | the Help pane first draws |
| English dictionaries (`en-us`, `en-gb`, `en-ca`, `en-au`) | about 0.51 MB a pair | a check meets text in that English |
| Interface catalogs, `catalog-<code>` | | the window shows that language |
| Five illustrations, such as `empty-start` | | their place first shows |

The manifest gives each file a size limit and a SHA-256. The window reserves the memory with `try_reserve_exact` before it reads, stops at the size and holds the whole to its digest. While a file is on its way, the window shows a placeholder or **Loading help...**, and English until a catalog comes. A file that cannot be had is said in words, with a way to try again.

**Language data.** The dictionaries and catalogs come from the craft-i18n checkout that `CRAFT_I18N_DIR` names. A build without it says English proofing is not available in this build. `CRAFT_I18N_REQUIRED=1`, which a release sets, refuses such a build.

**Kept inside the module.** The fonts Ubuntu Light and Hack, compressed with Brotli (0.27 MB, 0.67 MB unpacked): Ubuntu Light draws the first frame, and Hack's bytes are in a crate's source. Each is unpacked the first time the window asks for it. The templates' pictures of the New screen: 94 PNGs in `crates/ui-egui/previews/`, which `cargo xtask previews` holds under 600,000 bytes. The desktop programs keep all the data inside.

## Stencil files

Only Basic Shapes, Basic Flowchart Shapes and the hidden line ends are built into the module. Every other built-in stencil is one file of the app's `stencils/`, named `<id>.<16 hex digits of its SHA-256>.diacraft-stencil`: 274 files, 13.95 MB in all. The window asks through a `StencilHost` (`crates/ui-egui/src/host/stencil_host.rs`; the page's side is `apps/diacraft-web/src/stencils/web.rs`).

- A file is fetched when a person first opens its stencil, or a command needs one of its masters. At most four fetches run at once.
- An opened drawing's stencils follow, one at a time, while fewer than four files are on their way.
- **File > New** from a template waits for its files with a card ("Loading 3 stencils for Office Layout…") and **Cancel**. Finish in the template setup, and a draw.io diagram that uses a master, wait the same way.
- A command that needs a missing file says "Loading Arrow Shapes…" in the status bar, and runs when the file arrives.

The name, size and SHA-256 come from the engine's stencil index. The window checks them as it reads, and the engine again before it parses. A failure is said in words, such as "Arrow Shapes could not be loaded: the server answered 404.", and **Try Again** asks once more. Basic Shapes, Basic Flowchart Shapes and the drawing work with no network.

**The folder check.** `cargo xtask site --web` copies the files from the stencil generator, or from `--stencils DIR`. It holds `stencils/` to the committed index, `crates/engine/stencil-index`: every file there with its size and SHA-256, no other file, and none over 4 MiB (`xtask/src/site/stencil_dir.rs`). The web download holds `stencils/` too ([Releasing](releasing.md), "The web download").

**The builders' code.** The code that builds those masters compiles only with the engine's feature `stencil-tables`. A web crate that turned it on would add 1.4 MB unseen. `site --web` reads the `name` section of the module and fails on any function of the 61 modules the generator lists in `builders.txt`.

## A missing file

The app's folder holds `404.html`, a copy of `apps/diacraft-web/404.html`: the heading "This page is not here" and a link to the app. It loads and runs nothing. Without it, Pages answers a missing path with the start page and a 200 ([Serving Pages](https://developers.cloudflare.com/pages/configuration/serving-pages/)). With it, a stencil file that a deploy left out answers 404, and the window says so. The site build refuses an app folder without the page, and `cargo xtask deploy-check` fails unless a stencil file no release has answers 404.

## Size and budget

Cloudflare Pages refuses any file over 25 MiB. `cargo xtask site --web` fails for:

- a part of the module over **8 MiB**;
- the module over **32 MiB** in all (33,554,432 bytes);
- a stencil file or any other file of the app over **4 MiB**.

The module's budget is the next whole MiB above the module of the latest release candidate. The 0.3.0 release candidate's module is 32,764,502 bytes (31.25 MiB, measured 2026-12-23), in four parts. The budget is time to load, not the file limit: a larger module still deploys, in up to 16 parts.

**If the module outgrows its budget,** take a reader or writer the browser version can do without out of the web build, or move to opt-level `s`, or tell the owner.

**How the build keeps it small.** The `web` profile (`[profile.web]` in `Cargo.toml`, named in `index.html`) uses opt-level `z` and fat LTO, and `wasm-opt -Oz` follows. One build measured at each step:

| Step | Bytes | MiB |
|---|---|---|
| `release` profile (opt-level 3, thin LTO), with the names section | 35,039,386 | 33.42 |
| the same after `wasm-bindgen` | 26,870,644 | 25.63 |
| the same with `wasm-opt -Oz` | 25,509,464 | 24.33 |
| `web` profile at opt-level `s`, with `wasm-bindgen` and `wasm-opt -Oz` | 21,224,304 | 20.24 |
| `web` profile at opt-level `z`, with `wasm-bindgen` and `wasm-opt -Oz` | 20,634,896 | 19.68 |

`wasm-opt --all-features` was rejected: it lets the optimiser use every proposal (atomics, SIMD, garbage collection, memory64).

**One font stack.** The app's text crates, egui's `epaint` and the PDF writer share one version of `skrifa`, `read-fonts`, `harfrust`, `font-types`, `vello_cpu`, `vello_common` and `fearless_simd`. Three stacks cost 2,433,994 bytes more. Keep `cargo tree -d` for the web target free of them.

**One copy of the sort.** The standard library writes its sort out again for each element type and comparator, 3 to 5 KB each time. Where a path is not hot, call `diacraft_sort::SharedSort` (`shared_sort_by_key` and the like). Collect cells with `diacraft_doc::cells_of` and JSON objects with `diacraft_engine::json_object`.

## What the check holds

`xtask/src/site/app.rs` and `parts.rs`, tested in `unit-tests/xtask/src/site/app/tests.rs` and `unit-tests/xtask/src/site/parts/tests.rs`, hold the app's folder to these rules:

- Every file the page loads exists, nothing leaves the folder, and nothing is inline.
- No file is over its limit or budget.
- The manifest agrees with the folder, the parts joined are the module, and nothing else is in `parts/` or `assets/`.
- The page preloads the manifest and the parts, and nothing else.
- The module's memory is not shared: the build uses no threads, so no cross-origin isolation headers are sent.
- The JavaScript has no `XMLHttpRequest`, `WebSocket`, `sendBeacon`, `EventSource`, `eval` or `new Function`, and no other site's address.
- The page, script and style name no vendor.
- `_headers` is the app's own ("Headers") and keeps exactly the hashed files for a year ("Caching").

The module's own text is not scanned for names: it carries format namespaces and licence texts, as the desktop downloads do (`docs/gaps.md`, J6).

## Headers

Each site has its own `_headers` file. The pages' is `site/_headers`, and `cargo xtask site` refuses in it a rule for an app path. The app's is `apps/diacraft-web/_headers`, with one policy for every path:

```text
default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; img-src 'self'; style-src 'self'; manifest-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'; form-action 'none'
```

`'wasm-unsafe-eval'` lets WebAssembly be compiled and nothing else evaluated. `connect-src 'self'` lets the page fetch its own files only, where the pages' policy allows GitHub's API too. Six rules, `/parts/*`, `/assets/*`, `/stencils/*`, `/diacraft-web-*.js`, `/page-*.css` and `/diacraft-icon-256-*.png`, keep those files for a year. The other headers are the pages'. `Referrer-Policy: no-referrer` on the pages means the app is not told where a visitor came from.

## Caching

**The rule.** A file is kept for a year (`public, max-age=31536000, immutable`) if and only if its name is the hash of its own bytes, and no other file is kept. A release reaches a visitor on the next visit, and an unchanged file is never sent twice. A name is a hash in these forms, with the first digits of the file's SHA-256:

- `<stem>-<16 digits>.<ext>`: the parts, the data, the glue, the style and the icon;
- `<stem>.<12 digits>.<ext>`: the pictures of `assets/hashed/`;
- `<stem>.<16 digits>.diacraft-stencil`: the stencil files.

Trunk hashes the glue, style and icon in its own way, so `cargo xtask site --web` renames them by SHA-256 (`rehash` in `xtask/src/site/app.rs`).

**Not kept.** The pages, the loader, the manifests, `styles.css`, `download.js` and the icons without hashes cost one small conditional request each. So do the glue's snippets (`snippets/eframe-<hash>/inline0.js`), whose folder's hash is of the crate, not the file.

**What Cloudflare documents** ("Serving Pages" and "Headers", read 2026-11-23): static requests are free and unlimited, Pages answers `304` to a matching `If-None-Match`, and a file gets `max-age=0, must-revalidate` unless `_headers` says otherwise. Pages serves Gzip and Brotli. A path gets the headers of every rule that matches it, and a repeated header is joined with a comma.

**The check** (`xtask/src/site/cache.rs`, tests in `unit-tests/xtask/src/site/cache/tests.rs`) reads `_headers` as Pages applies it. For each file and each address it is served at, it fails when:

1. a file not named by its own hash is kept;
2. a file named by its own hash is not kept for a year;
3. two rules give a file two `Cache-Control` values;
4. a page has no content security policy, two, or another than its site's.

The deploy check of 0.2.0 showed that Pages reads a splat in the middle of a path (`/page-*.css`) as the check does ([Website](website.md#the-check-after-a-deploy)).

## Hosting the app on another server

The release holds the app as `diacraft-<version>-web.zip`, for any folder of a person's own server. It holds the deployed files, less `_headers`, `.well-known/`, `robots.txt`, `sitemap.xml` and `social.jpg` ([Releasing](releasing.md), "The web download"). Every file is named from the page's own address (`./name`), and the web app manifest's `start_url` and `scope` are `./`, with no `id`. `cargo xtask site --web` refuses anything else. A server must send `.js` files as JavaScript. The zip's `README.txt` and the browser page's "Host it yourself" say what else helps.

## What the browser version lacks

- **Files.** A drawing too large for the browser's memory is refused in words: a read may hold 1 GiB, where the desktop's may hold 2.6 GB. A drawing is lost when the tab closes unless it was saved ("Files in the browser"; `docs/gaps.md` J5).
- **Printing.** A page cannot reach a printer, so the Print view offers Save as PDF and says so.
- **Fonts.** Only the typefaces built in: Hack and Ubuntu Light for the window, and DejaVu Sans for DiaCraft's themes.
- **The control channel, the CLI and the MCP server.** They need a program that runs on the computer.
- **Threads.** The window draws, reads and snaps on one thread.
- **The window frame.** The page is the window.

## Files in the browser

A tab has no paths, so the engine keeps files in memory (`crates/engine/src/io/disk/memfs.rs`). The page stores a chosen file under `/web/N/name`. The commands read and write it there with the desktop's budgets and refusals. The window gets the page's side as a `FileHost` (`crates/ui-egui/src/host/file_host.rs`; the page's is `apps/diacraft-web/src/files/web.rs`).

- **Choosing.** The File System Access API where the browser has it, else a file input. A file dropped on the page is judged before a byte is read.
- **Judging.** A file is judged from its size (`memfs::admit`) against the web budget of 1 GiB (`diacraft_vsdx::WEB_MAX_MEMORY`). The store holds at most 64 files and 768 MiB.
- **Handing over.** A download, or a write in place to a file chosen with the File System Access API. A failed write is downloaded instead, and said.
- **Work.** Reading and exporting run on the page's thread, one frame after the progress card is drawn.

**Measured** in headless Chrome 158 and Firefox 160 on Linux. `.vsdx`, `.diacraft` and `.odg` drawings were opened, edited, saved and read back; export, the print's PDF, stencils, pictures and a dropped file worked. Seven hostile files were refused in words, and no request followed the load. Drawings of up to 20,000 shapes opened (peak 489 MiB); 40,000 shapes were refused with "There is not enough memory to open ...". `.cargo/config.toml` gives the module 8 MiB of stack as a margin. Not run: the real File System Access dialogs, other browsers and systems, phones and a real GPU.

## Load times

Measured in headless Chrome 158 and Firefox 160 on Linux, through a server that applied `_headers` as Pages does, with Brotli at quality 5. *Fast 4G* is 9 Mbit/s and 60 ms, *Slow 4G* 1.6 Mbit/s and 150 ms, *LAN* no limit and 20 ms. Times are milliseconds to the first frame, medians of three to six loads; *cold* is a fresh profile. "One file" is the module served whole, 21.0 MB with its data inside; "parts" is the loader, 18.2 MB in three parts.

| | Chrome, one file | Chrome, parts | Firefox, one file | Firefox, parts |
|---|---|---|---|---|
| Fast 4G, cold | 8,003 | **5,972** | 8,102 | **5,964** |
| Fast 4G, warm | 290 | 287 | 431 | 394 |
| Slow 4G, cold | 43,323 | **31,536** | | |
| LAN, cold | 654 | 626 | 394 | 408 |
| LAN, warm | 252 | 292 | 264 | 287 |

The parts send 24.9% fewer bytes (6,398,387). A cached visit on a fast link starts a little later in parts, by 23 to 100 ms. A module compiled from the loader's stream has no address, so the browser cannot keep its compiled code; the owner chose parts (`docs/gaps.md`, J7). Each fault the server made (a part missing, changed, cut or stalled; a bad manifest) was told in words with **Try again**.

## Settings in the browser

Everything stays on the person's own computer: drawings in the page's memory, settings in the page's `localStorage`. The program sends none of it anywhere.

- **Settings.** The text of `config.toml` as the key `diacraft.config`, within 1 MiB, never a drawing. A text that is not read (not TOML, over 1 MiB or with more than 256 top-level keys) is copied to `diacraft.config.broken` before a save writes over it. The copy is outside the 1 MiB. When the browser will not take it, the settings of the run are kept in memory only, as on the desktop when a file cannot be moved aside.
- **What the window writes.** The settings a person changes, and the last five commands run from Search, as command ids. Opening writes nothing for a person with nothing stored.
- **The last version seen** (`interface.last_seen_version`), so the status bar says once that DiaCraft was updated.
- **Word lists.** `diacraft.proofing.<folder>/<name>`, written when a word is added, within the same 1 MiB.
- **My Shapes.** `diacraft.myshapes/<name>`, within 2 MiB of their own (`apps/diacraft-web/src/my_shapes.rs`). A write past it is refused in words.

`site/privacy.html` (`#browser-storage`), `site/browser.html`, `site/features.html` and the home page say this, and `integration-tests/apps/diacraft-web/it/storage_words.rs` holds them to it. **Measured** in Chrome 158 and Firefox 160: the page makes eleven requests at the load, all to its own folder, and later asks only for the files a person reaches. With no setting changed, every browser storage was empty and the policy raised no violation.

## Browsers

WebAssembly and WebGL 2 are required; WebGPU is used where there is an adapter. The app was run headless in Chrome 158 and Firefox 160 on Linux, with software graphics: it drew, connected and typed, and took a random run of 400 actions with no error. No script has run it in Safari, Edge, on Windows or macOS, on a phone or tablet, or on a real GPU. [Platform parity](hardware-parity.md) records a check by hand on one phone.

## The canvas and the device pixel ratio

Chrome's device emulation (`Emulation.setDeviceMetricsOverride`, used by DevTools' device mode and Lighthouse) reports the canvas's pixel box in CSS pixels. eframe took those for device pixels, so at a ratio of 2 the window used half the page. Real browsers report device pixels and were right.

**The guard.** `apps/diacraft-web/src/canvas_size.rs` (`correction`) gives the canvas's pixels when they are more than 3 pixels off its CSS size times the ratio. `apps/diacraft-web/src/canvas_size/web.rs` sets them in that frame and logs one warning. It writes nothing when they are right, because setting a canvas's size clears it.

**The check** is `cargo xtask web-dpr [DIR]` (`xtask/src/site/dpr.rs`). It serves `dist/app`, or DIR, and drives a headless Chrome (`CHROME`, `CHROME_ARGS`) over the DevTools protocol. It loads a desktop page at ratios 1 to 3, a phone page and a resized app. It fails when the canvas's pixels are off by more than 3. It needs Chrome, so it is no step of `ci`: run it after a change to the web shell or the canvas size.

## Keys

A browser tab keeps some keys and never passes them to the page, such as Ctrl+N, Ctrl+T and Ctrl+W (Command on a Mac). In a window of its own, or in full screen with the keyboard locked, the page gets them.

**A window of its own.** The web app manifest is `apps/diacraft-web/diacraft.webmanifest`, with `display: standalone` and no service worker. `xtask/src/site/web_manifest.rs` holds it to its keys. Where the browser offers to install, the File view's Home page has **Open in its own window** (`app.ownWindow`), which shows the browser's prompt. Elsewhere it says what to do: in Safari, File, then Add to Dock; Firefox has no such windows on Linux or macOS.

**The keys taken.** eframe's runner prevents only Ctrl+O, Ctrl+P, Ctrl+S, the arrows, Tab, Backspace and Space. So a handler of the page calls `preventDefault()` on every chord of the command key, and every function key, that a window command has (`shortcuts::keys_to_take`). Ctrl+C, Ctrl+X and Ctrl+V stay the browser's, for its clipboard events. An extra Alt is not taken, and AltGr still types its character.

- **Ctrl+N** is New. In a tab, the Blank drawing tile's tooltip says Ctrl+N belongs to the browser there.
- **Ctrl+W** is **Close** (`app.closeWindow`, the browser version only). It asks about unsaved changes, then calls `window.close()`. If the browser keeps the tab, the status bar says so.

**Full Screen** on the View tab (`window.fullScreen`, DiaCraft's own) asks for full screen with the keyboard locked. The status bar says "Full screen. Hold Esc to leave it." A second press, or Esc held for about two seconds, leaves. On the desktop the box is disabled.

**Leaving the page.** While the drawing, a stencil being edited or a master window has unsaved changes, `apps/diacraft-web/src/page/web.rs` puts a `beforeunload` handler on the page. The browser then asks before the tab is closed, reloaded or left. A saved, new or empty drawing has no handler (`LeaveGuard`, `apps/diacraft-web/src/page.rs`). **Close** asks DiaCraft's own question and takes the handler off, so the browser does not ask a second time.

**KeyTips.** **Alt+Period**, or **Control+Period** in a browser on a Mac, shows and hides the ribbon's KeyTips. Alt and F10 alone are taken only for a browser listed in `ALT_KEYS_SAFE` (`crates/ui-egui/src/host/page_host.rs`). The list is empty: no measurement shows a browser leaving those keys to the page.

## Measured keys

Real key presses with `xdotool` on Linux, in Chrome 158 and Firefox 160. "Given" means the page received the key. "Acted on" means the browser did its own thing unless the page prevented the key.

| Keys | Chrome tab | Chrome window of its own | Chrome full screen, keyboard locked | Firefox tab |
|---|---|---|---|---|
| Ctrl+N, Ctrl+Shift+N, Ctrl+T, Ctrl+W, Ctrl+Shift+W, Ctrl+Tab, Ctrl+PageDown | not given | given; a key the page prevents does nothing | given; the browser does nothing | not given (Ctrl+Shift+N given) |
| Ctrl+R, Ctrl+U, Ctrl+D, Ctrl+H, Ctrl+J, Ctrl+L, Ctrl+F, Ctrl+K, Ctrl+G, Ctrl+P, Ctrl+- | given; acted on unless prevented | given; a key the page prevents does nothing | given; the browser does nothing | given; acted on unless prevented |
| Ctrl+S, Ctrl+O, Ctrl+Q, Ctrl+Shift+Q | given; the browser does nothing | given; the browser does nothing | given; the browser does nothing | given (Ctrl+Q quits Firefox) |

Without the page's handler, Ctrl+R reloads the tab and loses the drawing, Ctrl+H opens History and Ctrl+- zooms the page. The built app prevents each key that a command has, and the browser then did nothing. Firefox has no keyboard lock, so in its full screen the page's handler is what keeps the keys. **Leaving, measured:** a changed drawing made Chrome and Firefox ask before a reload, and Chrome before Ctrl+W; a saved or undone one did not. Not measured: macOS, Windows, Edge, Safari and a real keyboard.

## Notices

`cargo xtask licenses` also writes `THIRD-PARTY-LICENSES-WEB.txt`, the crates of the web build. The licence window fetches it from `assets/`, and `browser.html` links the repository's copy. The copy passes the site's name check, except the licence lines `cargo xtask brands` keeps as written (`xtask::release::brands::NAME_EXCEPTIONS`).

## Release workflow

The `site` job of `.github/workflows/release.yml` installs trunk, `wasm-bindgen` and `wasm-opt` from their checked release archives. It runs `cargo xtask site --web --stencils stencil-files --out site-dist --app-out app-dist`, with the files of the `stencils` job. It keeps the two folders as the artifacts `diacraft-site-<name>` and `diacraft-app-<name>`, which the `deploy` job sends to Pages ([Website](website.md#deploy-to-cloudflare-pages)).

## The registry's proof of the domain

The official MCP Registry lists the server as `app.diacraft/diacraft`, the reverse of `diacraft.app`. It fetches `https://diacraft.app/.well-known/mcp-registry-auth`, and wants a `200` with no redirect and the body `v=MCPv1; k=ed25519; p=<the public key, base64>`. The app's site has a real file there.

- The record is `apps/diacraft-web/mcp-registry-auth`, the public key only ([Releasing](releasing.md), "Publish the MCP server to the registry").
- `cargo xtask site --web` checks it as the registry reads it (`registry_record`) and puts it at `.well-known/mcp-registry-auth`.
- `apps/diacraft-web/_headers` sends it as `text/plain; charset=utf-8`.
- The workflows keep hidden files in the app's artifact (`include-hidden-files: true`), which a test holds.
- `cargo xtask deploy-check` fails unless the deployed file is a `200` of `text/plain` with a record.
