# DiaCraft website

The public website is two sites, each its own Cloudflare Pages project. **The pages**, the contents of `site/`, are `https://diacraft.dev`. **The web app** is `https://diacraft.app`, built by `cargo xtask site --web` ([The web app](web-app.md)). Each page holds its text, navigation and download links as HTML. The home page loads one optional script, to look up the latest release.

**Preview.** Serve the pages from the repository root with `python3 -m http.server --bind 127.0.0.1 --directory site 8000`, and visit `http://127.0.0.1:8000/`. To preview both sites, build them with the app's local address: `cargo xtask site --web --app-url http://127.0.0.1:8101/`. Then serve `dist/site` on port 8100 and `dist/app` on port 8101. A plain file server applies neither `_headers` file.

## Prepare a release

Edit [site/site.json](../site/site.json), the source of the publication settings.

| Field | Value |
|---|---|
| `domain` | The HTTPS origin of the pages: `https://diacraft.dev`. |
| `app_url` | The HTTPS origin of the web app: `https://diacraft.app`. The pages' "Open DiaCraft in your browser" links go to it. It is never the pages' own origin. |
| `repository` | The public GitHub owner and repository, as `owner/name`. |
| `assets` | The file name of each of the 17 downloads, keyed by the download's id. |

**Download ids** are the site's own keys. The 16 desktop files are `<system>-<cpu>-<kind>`:

- Linux: `linux-x86_64-` and `linux-arm64-`, each with `appimage`, `deb`, `rpm` and `targz`;
- Windows: `windows-x86_64-` and `windows-arm64-`, each with `msi` and `zip`;
- macOS: `macos-arm64-` and `macos-x86_64-`, each with `dmg` and `zip`.

The 17th, `web-zip`, is the web app for a server of one's own.

A missing or extra id is refused, and `--release` refuses an empty name. Tests hold `site.json`, the release workflow's list of files and the home page to the same 17.

**File names.** Write the exact name, or use `{tag}` for the release tag and `{version}` for the tag without its `v`. The release files are named `diacraft-<version>-<system>-<cpu>[-portable].<extension>`. Their CPU names are `aarch64` for Linux on ARM and `x64` for Windows on Intel or AMD, and the Windows zips end in `-portable`. So the id `linux-arm64-deb` is the file `diacraft-{version}-linux-aarch64.deb`. The web app's file is `diacraft-{version}-web.zip`.

Then run:

```sh
cargo xtask site --write
cargo xtask site --release
```

`--write` writes, from the settings:

- the canonical and social addresses, and the GitHub links;
- the links to the app, each written `<a data-app="" href=...>` (a link to the app without the mark is refused);
- the app's host in the picture of the browser window (`data-app-host`);
- each download link and its file name (`data-asset`);
- the `twitter:*` tags and the structured data ("Search engines and social cards");
- `sitemap.xml` and `robots.txt`.

Keep those changes with the settings. `--release` also refuses the draft domain, the draft repository and an empty file name. The ordinary check accepts the draft settings, and checks that every generated value matches them.

**Download links.** Each download link is the file itself, in the release of the version in `[workspace.package]` of `Cargo.toml`: `https://github.com/<repository>/releases/download/v<version>/<file>`. A click starts the download, with no page between and no script. After `cargo xtask version set`, the pages are stale until `cargo xtask site --write` runs, and `cargo xtask site` says so.

**The link check** (`xtask/src/site/downloads.rs`) holds every file name of `site.json` to the files the workflow's checksums job lists. It holds every download link to the folder of the release of the version. A download added in a later release (`DOWNLOAD_SINCE` in `xtask/src/release/version.rs`) links the release page in pages made for an earlier one.

**The script** (`site/download.js`) only upgrades the links. It makes one request to the GitHub release API, with no credentials or referrer and a 3.5-second timeout. It moves the links only to a release strictly newer than the pages' own; `-rc.1` is older than the release without it. A newer release that lacks a file leaves that link alone. With no script, or a failed request, the links stay as made.

**The download cards.** The home page's first button goes to the download section: one card each for Linux, Windows and macOS.

- The main button is the installer for Intel/AMD (x64): `.AppImage` or `.msi`. On macOS it is the Apple silicon `.dmg`, and the card says Intel Macs use the Intel row. There is no universal macOS download.
- Under it, each CPU has a row of links: "Intel/AMD (x64)" and "ARM64", or "Apple silicon (ARM64)" and "Intel (x64)" on macOS.
- Every row lists all its formats in one order: `.AppImage .deb .rpm .tar.gz`, `.msi .zip` and `.dmg .zip`. A test holds each of the sixteen files to one place.
- Each card's rows are named for a screen reader, such as "All Linux downloads".
- The cards share four grid rows (`subgrid`), so their buttons stand at one height. At 52 rem and under, the cards stack.

**For each release,** settle the release notes in `changelog.html` (its title block names the release and its date) and the release state in `index.html` (`.release-state`). Read the Features page again ("Editorial sources"; [Releasing](releasing.md), step 1). The cards claim nothing of Windows or macOS but that the downloads are unsigned; [Platform parity](hardware-parity.md) records what was run.

## Search engines and social cards

Each page has its own title, description, canonical address and `og:*` tags, written by hand. A title is at most 60 characters and leads with the page's subject; a description is 140 to 160 characters. `integration-tests/xtask/it/site/seo.rs` holds every page to these lengths, and `og:title` to the title. The canonical address has no `.html`, as Pages serves it, while links keep the extension for a plain file server.

`cargo xtask site --write` makes the rest (`xtask/src/site/seo.rs`):

- **`twitter:*` tags:** `twitter:card` (`summary_large_image`) and copies of the page's `og:title`, `og:description`, `og:image` and `og:image:alt`.
- **Structured data:** JSON-LD (`<script type="application/ld+json" data-generated="">`), which a browser does not run. A block without `data-generated` is hand-written and left alone.
- **Videos:** a link marked `<a data-video="" href="https://youtu.be/<id>">` becomes a `VideoObject`. It must hold the video's picture, two `<time>` elements (the upload day and the length) and `aria-labelledby` and `aria-describedby` for the name and description. A marked link without them is refused.
- **`sitemap.xml`:** every page but `404.html` and the pages that only send the reader on from a merged help topic. Each has a `<lastmod>` from the last commit that touched it. A shallow checkout gives no `<lastmod>`, so the workflows keep the committed dates.
- **`robots.txt`:** every crawler may read every file, and the sitemap is named.

**The types of the structured data.** The home page has a `SoftwareApplication` and a `WebSite`. A guide is a `TechArticle`, and `guides/index.html` a `CollectionPage`. The other pages are a `WebPage`, but the page for a missing address has none. The `SoftwareApplication` holds the version, the release page as `downloadUrl`, and the licence files that `LICENSE_FILES` of `seo.rs` names. A new licence in `Cargo.toml` needs its file there. **Nothing is in the blocks that the site does not say elsewhere:** no rating, review, author or date of change.

**Video hosts.** A page may link `youtu.be` and `www.youtube.com` (`VIDEO_HOSTS` in `xtask/src/site/links.rs`). A picture, frame or script from YouTube is refused, so the home page shows the video's picture from its own site.

**The pages' policy** allows `connect-src 'self' https://api.github.com`. Lighthouse fetches `robots.txt` under the page's policy, and would report a valid file as invalid without `'self'`.

**GitHub referrals.** The pages send `Referrer-Policy: no-referrer`. Links to the official repository's pages get `referrerpolicy="strict-origin"`, so GitHub sees `https://diacraft.dev/` as the referrer.

## Deploy to Cloudflare Pages

The release workflow's `deploy` job deploys the two sites together with the downloads, only when every build has succeeded. It deploys the folders the `site` job built, not through Cloudflare's Git integration:

- Cloudflare's build image has neither Rust nor the time for the app's build.
- A Pages project has one `_headers` file and one set of domains, and the two sites need different policies. The app's allows WebAssembly and connects to its own address only; the pages' connects to GitHub's API.

**What the workflow does.** `deploy` runs last, for a pushed tag that is not a pre-release. A tag with a suffix (`v0.2.0-rc1`), or a run by hand on a branch, builds both folders and deploys nothing. The job runs only when the plan, the `site` job, the three system jobs and the checksums all succeeded. It downloads the artifacts `diacraft-site-<tag>` and `diacraft-app-<tag>`, then:

1. **Installs wrangler** at 4.172.0 from the lock in `packaging/cloudflare`: `npm ci --prefix packaging/cloudflare --ignore-scripts --engine-strict`. Every package has a SHA-512 in the lock, and no install script runs.
2. **Deploys the pages:** `wrangler pages deploy site-dist --project-name diacraft-site --branch main`.
3. **Deploys the app:** `wrangler pages deploy app-dist --project-name diacraft-app --branch main`.

`--branch main` makes each a production deployment. Only the two deploy steps read the secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`, and a test holds that. The job turns off wrangler's usage report (`WRANGLER_SEND_METRICS`). The sites go live before the owner publishes the draft release, and their download links answer once it is published.

**To move wrangler,** change the version in `packaging/cloudflare/package.json` and run `npm install --package-lock-only --ignore-scripts` there. Set `WRANGLER_VERSION` in the `deploy` job of `release.yml`. Write the version and its `npm view wrangler@<version> dist.integrity` in the wrangler row of [Releasing](releasing.md). `integration-tests/xtask/it/site/pages_deploy.rs` holds the four to one version.

**Set-up in Cloudflare,** done once by the owner:

1. Create two Direct Upload projects, **`diacraft-site`** and **`diacraft-app`**, with the production branch `main`. A test holds the two names.
2. Add the repository secrets `CLOUDFLARE_API_TOKEN`, a token with **Cloudflare Pages: Edit** only, and `CLOUDFLARE_ACCOUNT_ID`.
3. Add the custom domains: **`diacraft.dev` to `diacraft-site`, `diacraft.app` to `diacraft-app`**. `www.diacraft.dev` may redirect to `https://diacraft.dev`.
4. Keep Web Analytics and every script injection off in both projects. An injected script would break the privacy policy, the content security policies and the app's integrity checks.
5. Check the home page, a guide, an unknown address, the app's start page and both sites' headers.

**To deploy from a computer,** install wrangler as the workflow does, with the two secrets in the environment. Run `cargo xtask site --web --out dist/site --app-out dist/app`. Then run `packaging/cloudflare/node_modules/.bin/wrangler pages deploy dist/site --project-name diacraft-site --branch main`, and the same for `dist/app` and `diacraft-app`.

**Deploying between releases.** `.github/workflows/deploy-site.yml`, "Deploy the website", is run by hand on `main` only. It builds the two sites as the `site` job does, never builds a download, and deploys with the same wrangler, projects and secrets. It shares the concurrency group `deploy-site` with the release workflow, so the two never deploy at once. Its download links still point at the release in `Cargo.toml`.

**Addresses without `.html`.** Pages serves extensionless addresses and the top-level `404.html` for a missing file. Links keep `.html` so the pages work on a plain file server, at the cost of one 308 a click. Neither site needs redirect rules, runtime services or Pages Functions. [Cloudflare Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/) · [Serving Pages](https://developers.cloudflare.com/pages/configuration/serving-pages/) · [Custom domains](https://developers.cloudflare.com/pages/configuration/custom-domains/) · [Headers](https://developers.cloudflare.com/pages/configuration/headers/) · [Limits](https://developers.cloudflare.com/pages/platform/limits/)

## The check after a deploy

`cargo xtask deploy-check <PAGES_URL> [<APP_URL>]` (`xtask/src/site/live.rs`) asks each deployed site what it sends. Run it after any change to either `_headers` file:

```sh
cargo xtask deploy-check https://diacraft-site.pages.dev https://diacraft-app.pages.dev
cargo xtask deploy-check https://diacraft.dev https://diacraft.app
```

It runs `curl` on the start page, the pages it links and every file they load, the app's parts and data included. It asks for each with `Accept-Encoding: br, gzip`, then again with `If-None-Match`, and prints the status, `Cache-Control`, `Content-Encoding`, `ETag` and bytes.

- **It fails** on a status other than 200 and on a wrong `Cache-Control`. A 308 from `/page.html` to `/page` is right, and is followed once.
- **On the app's site** it also asks for `/.well-known/mcp-registry-auth` ([The web app](web-app.md#the-registrys-proof-of-the-domain)), for the smallest stencil file of the index, and for a stencil file no release has, which must answer 404.
- **It warns** on a `.wasm` part or a text file of 1 KiB or more sent uncompressed, on a file with no `ETag`, and on a second request not answered `304`.

**After the 0.2.0 deploy** (2026-11-25), Pages read the splat in the middle of the app's paths and sent every `.wasm` part with Brotli. Its two warnings were the start pages, which Pages sends with no `ETag`. The release workflow does not run the check, because the edge may answer from its old state just after a deploy. If the glue, style or icon of the app comes back with `max-age=0`, move them into `assets/`.

## The web app

The browser build, its loading, size budget, headers, caching, files, settings and keys are in [The web app](web-app.md).

## Help pages and guides

**One source.** The guides under `site/guides/` and the help pages under `site/help/` are made from the topics of [`help/`](../help/README.md), which the Help pane shows. The guides and their index are `help/topics/guides/*.md`. A topic is a page unless its header says `site: no`. Its address is its `path`, else `/help/<id>`, and the help home is `/help/`. The pages are committed, so `site/` stays servable.

**To change a page,** edit its topic, run `cargo xtask help --write`, then `cargo xtask site --write`, and commit the topic and the pages together. `cargo xtask help check` fails on a page that is not what its topic makes. A generated page that no topic makes any more is deleted by hand. A published id is listed in `help/published.txt` and never disappears. `integration-tests/xtask/it/pages/help/help_site.rs` keeps digests of the guides, so a guide that says something else changes its digest in the same change.

**What a page takes from where:**

- The words are the topic's. The heading is the header's `h1`, else `title`; the first paragraph is the lead; each `##` section has an entry in "On this page".
- The frame (head tags, masthead, closing section, footer) is that of `site/browser.html`.
- `site --write` makes the canonical address, social tags, structured data, and repository and app links.
- A guide takes its place, route and "Next guide" from the first list of `help/topics/guides/guides.md`.
- A `ctl:`, `cmd:` or `key:` link reads as the control's or command's name and its keys on each system.
- A picture `site:name` is `assets/hashed/name.<hash>.webp`, or its `-light` and `-dark` pair.

The lines of a guide topic that name the product are in `PRODUCT_USES` and in the export's allowlist. The Keyboard shortcuts and All commands topics, and other languages, have no pages.

## Check a change

Run `cargo test -p xtask`, `cargo xtask site`, `cargo xtask help check`, `cargo xtask assets` and `cargo xtask brands`. Then, as the change needs:

- After a change to the checklist's scores, `parity-matrix.toml` or a page's words: `cargo xtask site --write`, keeping what it changes.
- After a change to the web app: `cargo xtask site --web`, and open the two folders with a server that applies `_headers`.
- After a change to the web shell or the canvas size: `cargo xtask web-dpr` (needs Chrome).
- After a deploy: `cargo xtask deploy-check`.

**What the site check holds.** It is a step of `cargo xtask ci`, and parses each HTML page in Rust, reporting an error by page and line. So close elements, quote attribute values and escape where needed. It resolves local links, fragments, pictures, manifest icons and stylesheet resources. It checks titles, descriptions, addresses, social tags, structured data, sitemap dates, picture descriptions and sizes, hosts, public text and security headers.

**Names in public text:**

- Every footer has the notice (`.foot-inner .legal`). It gives the trademark lines of the product the VSDX types are named after, OASIS, The Document Foundation, The Apache Software Foundation, The Open Group, the Object Management Group and draw.io Ltd. It says DiaCraft is not affiliated with or endorsed by them.
- The notice is an exact text of `PRODUCT_USES` in `xtask/src/release/brands.rs`, and the one place a page may name the company.
- It ends with `xtask::release::brands::EXCALIDRAW_NOTICE`: "Excalidraw is a trademark of Excalidraw s.r.o.; DiaCraft is not affiliated with or endorsed by Excalidraw s.r.o." NOTICE and the About box say it too, and a test holds them.
- A page may name the product of the VSDX types anywhere (`SITE_PAGE_NAMES`), and the export lets each page through by a `free` entry of its allowlist.
- The product's name is refused in the site's other files and in file names, so the page about its files is `vsdx-editor.html`.

**Page weight.** Each page and the files it loads, both colour schemes' pictures and the fonts included, must total at most 1,000,000 bytes. `cargo xtask site` adds up each page's files and fails for a page past the limit, naming its total.

**Measuring a page.** Lighthouse (`npx lighthouse`) gives a page's SEO, accessibility and best-practices scores. Run it on the folders `cargo xtask site --web` made, served as Pages serves them: each `_headers` applied, a 308 from `.html`, and compressed text. A plain file server gives other scores. Run each page more than once, since its performance moves with the machine.

## Images

Pictures in `site/assets/hashed/` carry the first twelve hex digits of their SHA-256 in their name. When changing one, rename it with its new digest and update its page and its [attribution](../ATTRIBUTION.md) row. `cargo xtask site` checks the digest, and `_headers` keeps the file for a year ([The web app](web-app.md#caching)). Each record below names how a picture was made.

**Icons and cover.** The favicon set and the octopus of the closing band come from the octopus icon master, and the band's colour (`--art-teal`) is the picture's own. The social picture and the cover come from the cover master ([branding](branding.md)). The octopus is the master at 720 × 720 (`magick … -filter Lanczos -resize 720x720 -strip`, then `cwebp -q 70 -m 6 -sharp_yuv`).

**Desktop captures.** An optimized build driven over its control channel ([control protocol](control-protocol.md)), with only DiaCraft's own content. Each is WebP at quality 84 (`cwebp -q 84 -m 6 -sharp_yuv`, libwebp 1.6.0).

- `data-in-a-drawing-light` and `-dark`, the home page's first picture: the released 0.2.7 Linux AppImage (SHA-256 beginning `e21c4dd67206`). Six steps of a parcel line linked to an invented CSV file, each with a data graphic, with the Data tab and External Data window open.
- `swimlanes-light` and `-dark`, the flowcharts page's: `review.diacraft`, the Cross-Functional Flowchart template in its theme Fernwood with six Basic Flowchart shapes, at 88 % (1656 × 1035 pixels, of `3ad08ec875`).
- `review-process-light` and `-dark`, the home page's plate: a Basic Flowchart drawing over a background page with a title block, the Cinderglow theme and the Design tab (1656 × 1035 pixels, of `3ad08ec875`). The plate's pins (`.pin-1` to `.pin-4` in `styles.css`) are placed in percent of it, so a new capture needs them placed again.
- `two-steps-light` and `-dark`, the getting-started guide's: the blank drawing of a new window after the guide's three steps (1426 × 874 pixels, of `3ad08ec875`). Under 46rem the page shows `two-steps-detail-*`, cut with `-crop 640x400+506+300` at quality 86.

**To make a capture again,** use the steps in [`website-pictures/`](website-pictures/):

1. Make the drawing: `diacraft-cli run --commands swimlanes.jsonl`, or `review-process.jsonl`. `two-steps` has no file of its own.
2. Start `diacraft --control <port> <drawing>` with `DIACRAFT_NO_PREFS=1`, `DIACRAFT_NO_SPLASH=1` and `LC_ALL=en_US.UTF-8`, which sets the units of a new drawing. On Linux also unset `WAYLAND_DISPLAY`. Take a port nothing listens on.
3. Ask for the size with `ui.resize`, in points, until a `ui.screenshot` has the size in pixels above.
4. Send each line of `<name>.window.jsonl` as an `engine.execute`. The lines after `{"each_theme":true}` run again after each `window.theme`, light and then dark. Then take the `ui.screenshot` of that theme.
5. Look at both pictures at full size, then close the window with `app.quit`.

**Stable screenshots** (`site/screenshots/0.2.7/`): four captures in both schemes at quality 90, `data-in-a-drawing`, `cross-functional-flowchart`, `org-chart` and `hand-drawn-network`. Their names hold no hash, so a catalogue outside the site can link them. No page shows them, and they are not kept for a year. A later release adds a folder beside this one.

**Browser capture.** `browser-tab` is the web app's page at 1440 × 900 in headless Chrome 159, after `review.diacraft` was dropped on it and the Start shape clicked. The stylesheet draws the browser frame (`.frame`), and the one picture serves both schemes.

**Video picture.** `overview` is the title picture of the 0.2.6 overview on YouTube, made by the video's script from three DiaCraft 0.2.6 drawings and the icon master. Its source is a 1280 × 720 PNG (SHA-256 beginning `cbf3c71b2c7a`), written with `cwebp -q 75 -m 6 -sharp_yuv`: 44,342 bytes. The play mark and length are drawn in the stylesheet.

**Exports.** Drawings exported by `diacraft-cli export <file> --out <picture>.png --dpi 192 --transparent`, cut to their shapes and written as WebP. The stylesheet gives each its paper (`--sheet`), so one picture serves both schemes.

- `sheet-org-chart` and `sheet-integration`: made by `diacraft-cli run --commands` with the steps in [`website-pictures/`](website-pictures/), `org-chart.jsonl` and `integration-architecture.jsonl`. Cut with `magick <picture>.png -trim +repage -bordercolor none -border 28 -filter Lanczos -resize '1280x>' -strip`, then `cwebp -near_lossless 60 -z 9`. The steps draw the same two diagrams again, in the look of the version that runs them. They take the theme off the chart, so that names and titles have one face, and give the shapes of the architecture one Quick Style. The people in the chart are made up.
- `sheet-two-steps`, the agents guide's: the drawing its request describes, made by `diacraft-cli run` with `file.new`, `shape.drop`, `shape.set_text`, `connector.add` and `file.save_as`. Cut with `-crop 1454x434+329+599 -resize 66%`.
- `sheet-diacraft`, `sheet-vsdx` and `sheet-odg`, the home page's Formats: one drawing from three files. `swimlanes.jsonl` made `review.diacraft`, Save As wrote `review.vsdx`, and `diacraft-cli convert review.vsdx --out review.odg` made the third. Their three exports were the same, byte for byte (SHA-256 beginning `9153cd9a4676`), as the caption says. Each sheet is one phase (`-crop 704x1444+48+94`, `640x1444+752+94`, `704x1444+1392+94`, then `-filter Lanczos -resize 75%`).

**Transcripts.** The command-line guide shows what `diacraft-cli` printed for `review.vsdx`, and what `export` said of a `.gif` name and a missing file. The native format guide's list is `unzip -Z1` of a real `.diacraft` file. The home page's terminal is `diacraft-cli` on the same files.

## Fonts

The site has two typefaces of its own, both under the SIL Open Font License 1.1 with no Reserved Font Name. **Besley** (version 2.001) sets text and headings, and **Martian Mono** (version 1.000) labels, navigation and code. They are the owner's exception for the website to the rule that no font is in the repository: the programs bundle neither, and NOTICE names both. They are three subset WOFF2 files in `site/assets/hashed/`, 81,576 bytes together, kept for a year.

`styles.css` loads them with `font-display: swap`, and every page preloads the upright Besley. The guides' index also preloads the italic and Martian Mono, because its first section is on a phone's first screen. Each has a row in [ATTRIBUTION.md](../ATTRIBUTION.md), and the licence texts are [`Besley-OFL.txt`](licenses/fonts/Besley-OFL.txt) and [`MartianMono-OFL.txt`](licenses/fonts/MartianMono-OFL.txt). The site check accepts a font only as a `.woff2` in `assets/hashed/`, with `font-src 'self'` in the policy.

The sources are the variable fonts of `ofl/besley` (commit `c13390277dfb`) and `ofl/martianmono` (commit `c8bba5c4a691`) of the Google Fonts repository. Their SHA-256 begin `71f352d8859c7876` (`Besley[wght].ttf`), `de502a1ab6b06a63` (`Besley-Italic[wght].ttf`) and `c3467843ec1c2574` (`MartianMono[wdth,wght].ttf`). To make the files again (fontTools 4.68.0 with Brotli 1.2.1):

```sh
U="U+0020-007E,U+00A0-00FF,U+2013,U+2014,U+2018,U+2019,U+201C,U+201D,U+2022,U+2026,U+2212,U+2039,U+203A,U+2032,U+2033"
fonttools varLib.instancer "Besley[wght].ttf" wght=400:700 -o besley-roman.ttf
fonttools varLib.instancer "Besley-Italic[wght].ttf" wght=400:600 -o besley-italic.ttf
fonttools varLib.instancer "MartianMono[wdth,wght].ttf" wdth=85 wght=400:700 -o martian-mono.ttf
for f in besley-roman besley-italic; do pyftsubset $f.ttf --unicodes="$U" --layout-features='kern,liga,calt,onum,tnum,ss01' --name-IDs='*' --name-languages='*' --flavor=woff2 --output-file=$f.woff2; done
pyftsubset martian-mono.ttf --unicodes="$U,U+2190-2193,U+2116" --layout-features='kern,calt,case,ccmp' --name-IDs='*' --name-languages='*' --flavor=woff2 --output-file=martian-mono.woff2
```

Neither face has the arrows the links need, so the stylesheet draws them (`.arrow`). Arrow characters inside a sentence fall back to a system face.

## Design

`site/styles.css` is the design system, in ten parts that its first comment lists. There is no build step and no script.

- **Idea.** The page is the editor's drawing area: a faint grid, a ruler under the masthead, the editor's picture selected with eight handles, and file types joined to it by connectors. Arrows, labels, the plate's pins and the guides' route are drawn in the stylesheet. Nothing is drawn in SVG but GitHub's mark in the top bar, and the check refuses any other drawing.
- **Grid and ruler.** The grid is the editor's quarter inch (`--grid-step`), with a heavier line every five, aligned to the content's left edge. The ruler is real: an inch is six rems (`--inch`), with a tick every eighth. Two-column sections are seven parts and five, so their second columns share one edge down the page.
- **The home page's sections** each have a composition of their own. They are the hero with its flow of five file types into the editor, the video, the Formats sheets, and the editor's plate with its pins. Then come automation, privacy, the downloads, the guides' route, the questions, the closing band and the footer.
- **Tokens.** Every colour, size and space is a custom property of `:root`. The identity is fixed (`--brand-ink` `#0b0b0c`, `--brand-paper` `#efe9dc`, `--brand-teal` `#007a8c`), and each colour scheme sets the working tokens. Text passes WCAG AA in both schemes, as the screenshots' script measures.
- **Type.** Besley for text and headings (`--font-serif`), Martian Mono for labels, navigation and code (`--font-mono`), on a scale from `--text-xs` to `--text-4xl`. A heading's second phrase is in teal italic.
- **The other pages** share one layout. A head on the drawing area holds the crumb, the title, the lead and a picture or title block. Two columns follow: the text, at most 40rem a line, and a rail with the page's sections. A pager and a shorter closing band end the page. The shared parts are the same text on every page.
- **Motion,** in CSS alone. On load the copy settles and the connector draws itself into the editor. Down the page, the sheets come together and the guides' line draws, where the browser ties animation to scroll (`@supports`). `prefers-reduced-motion: reduce` shows the finished state at once.
- **Widths.** Below 68rem the hero stacks; below 52rem headings' paragraphs go under them; below 46rem the plate and wide sheets scroll sideways; below 40rem the masthead wraps.
- **The link to GitHub.** Every top bar ends with GitHub's mark (Octicons `mark-github`, MIT) as an inline SVG named "DiaCraft on GitHub". It is written like the footer's link, so `site --write` follows `repository`. Its path and attributes are pinned in `xtask/src/site/html.rs`.

## The feature comparison page

`site/feature-comparison.html` compares DiaCraft with the reference app, draw.io and LibreOffice Draw, one column each. Each cell is Full, Partial, Not yet or unknown. It has a table for each of 14 areas, 155 rows in all, and a list of the features only DiaCraft has. **It is made from data:** `cargo xtask site --write` writes six regions of the page from [`parity-matrix.toml`](parity-matrix.toml) and [the checklist](parity-checklist.md) (`xtask/src/site/compare.rs`). The regions sit between marker lines, `<!-- NAME:begin -->` and `<!-- NAME:end -->`. `cargo xtask site` makes them in memory and fails when the page differs.

**The cells come from public documentation.** The reference app was never taken apart. The files DiaCraft writes are tested by opening them in it, in LibreOffice Draw and in draw.io. Every LibreOffice and draw.io cell names its sources and the date they were read. The page links an issue for corrections: a row id, the cell and a public source.

**The data file.** TOML, because each row holds lists. `version`, `values`, `[rules]` and `[sources]` come first, then one `[[area]]` per area in page order, one `[[row]]` per row and one `[[only]]` per candidate feature.

| Field of a row | What it holds |
|---|---|
| `area`, `id`, `feature` | The area's key, a stable lower-case id, and the row's name as the page shows it. |
| `checklist` | The checklist rows the row covers, by Feature name. Every one of the 978 checklist rows is in exactly one row. |
| `diacraft` | `{ rule = "checklist" }`, or `{ rule = "manual", value, source, note }` for a row no checklist row covers. |
| `reference` | `value`, `edition`, `source` (a key of `[sources]`) and `note`. |
| `[row.libreoffice]`, `[row.drawio]` | `value`, `basis`, `sources` (addresses), `read` (the date) and `note`: what the sources show and what they do not. |

Two checklist names hold a vendor's name that `cargo xtask brands` denies, so their lines end in a `# brand-ok` comment.

**How each column is filled:**

- **DiaCraft** is computed from the checklist at every run. A row is Full only if every checklist row it names is D, Not yet if every one is M, and Partial otherwise. The seven rows with no checklist row take a `manual` value from [file format parity](file-format-parity.md) or [hardware parity](hardware-parity.md), read again for each release.
- **The reference app's** checklist rows are its desktop edition's features, from the vendor's support pages (read 2026-10-31), so they are Full. `edition` says where the vendor's plan comparison puts a feature: `desktop`, `plan2`, `plan1`, `mixed`, `web` or `none`.
- **LibreOffice Draw** rests on its help (`help.libreoffice.org/latest`), its wiki's feature comparison, and LibreOffice 26.8.2.2 run as a black box. All were read on 2026-11-26.
- **draw.io** rests on its documentation (`www.drawio.com/docs`, read 2026-11-26) and, where that is silent, the menus and interface strings of its Apache-2.0 editor source.

| `basis` | Meaning |
|---|---|
| `documented` | A public page says so. |
| `oracle` | Seen by running LibreOffice as a black box (its filter list, Gallery themes or shape handles). |
| `absent` | Not found in the documentation read. The page shows a dashed ring and "not found in docs": not found, not proven missing. |
| `unknown` | No source settles it; the note says what would. |

Partial means the sources show part of what the row describes, and the note names the parts. Full needs every part.

**Counts.** `cargo xtask site` prints DiaCraft's, which move with the checklist. The other columns move only when their cells are read again, and `unit-tests/xtask/src/site/compare/tests.rs` holds them:

| Column | Full | Partial | Not yet | unknown |
|---|---|---|---|---|
| Reference app | 150 | 1 | 4 | 0 |
| LibreOffice Draw | 22 | 79 | 49 | 5 |
| draw.io | 17 | 116 | 22 | 0 |

**Features only DiaCraft has.** Each `[[only]]` item cites DiaCraft's docs and says whether each other tool `lacks` it. The page lists an item only when it ships and all three lack it. Three qualify: VSDX and OpenDocument with Save As between them; the `.diacraft` format with its public specification; and a browser version that works offline once loaded. The MCP server and the control channel do not, since the other tools have something like them. A test holds the list.

An item is held as a row is. A cell that says something of a tool names its sources, and an item's name has words. Its id is its own: no other item or row has it.

**The marks.** Full is a disc, Partial a half disc, Not yet a ring, and unknown a question mark read as a word, so colour is never the only difference. A cell of LibreOffice or draw.io opens its note and sources. A DiaCraft cell opens its count of checklist rows done, in part and not yet. On a phone each row is a card of the four tools. Each area's heading folds its table (`<details open="open">`).

**Names and notices.** The page names the reference app by its own name, which `compare.rs` takes from `xtask::release::brands::SITE_PAGE_NAMES`. draw.io is written in lower case, with no logo. LibreOffice carries ® at its first mention, in the head and in its column head, with no logo. The page's notice (`xtask::release::brands::COMPARE_NOTICE`, a line of `allowlist.txt`) says whose marks the three names are, and that DiaCraft is not affiliated with their owners.

**Source hosts.** A page may link `help.libreoffice.org`, `wiki.documentfoundation.org` and `www.drawio.com` (`SOURCE_HOSTS` in `xtask/src/site/links.rs`). Only a link may: a picture, script or style from them is refused.

**Keeping it true.** Re-score a checklist row and run `cargo xtask site --write`. Read the seven manual rows again at each release, and the other tools' cells when their pages change or their dates grow old ([Releasing](releasing.md), step 1).

## Editorial sources

What each page says rests on the docs below. A page says "open, edit and convert", never "full", "every" or "lossless". Where it names the apps DiaCraft opens, the order is the reference app, draw.io, Excalidraw, LibreOffice Draw and DiaCraft. Counts on a page are said as "more than" a recent figure, so that they stay true.

| Page or section | Source of the public claims |
|---|---|
| Home: headline, formats and questions | The format rows of [File format parity](file-format-parity.md), `convert` and `export` in the [CLI guide](cli.md), and Saving in [UI parity](ui-parity.md). The hero names apps, not formats. Excalidraw rests on [Scene JSON import](scene-json-import.md). The answer on how DiaCraft is made is the README's "How it is built" and [`AGENTS.md`](../AGENTS.md). |
| Home: counts | The Kani count of [Proofs](proofs.md), said as "more than 800", and the README's test count, "more than 36,000". |
| Home: one drawing on three sheets | "Images" above: the three files, how each was made, and their identical exports. The caption says it of this drawing only. |
| Home: inside the editor | Stencils, drawing tools, AutoConnect, routing and background pages in the [checklist](parity-checklist.md); the galleries and stencils in [UI parity](ui-parity.md) and [the stencil commands](commands/stencils.md); the Data rows of the checklist. Doubling connection points is [Connection points: double and halve](commands/draw.md#connection-points-double-and-halve) in the drawing commands. |
| Home: the video | The overview of 0.2.6 as published on YouTube: its title, its length (4:52), its day (9 December 2026) and its chapters. The channel holds a clip for each chapter, the Short of the 0.2.3 tour, and the UML, BPMN and C4 deep dives. |
| Home: automation | The transcript in "Images", `convert` and `export` in the [CLI guide](cli.md), and the [MCP server's](mcp.md) launch modes and tools. |
| The product's files (`vsdx-editor.html`) | The VSDX and older-format rows of [File format parity](file-format-parity.md), the status bar's mark in [UI parity](ui-parity.md), the download cards, [platform parity](hardware-parity.md), the browser page, the [CLI](cli.md), the privacy page and the README. Its table uses DiaCraft's own terms. |
| Flowcharts (`flowcharts.html`) | The template catalogue (`crates/engine/src/template/catalogue.rs`), the flowchart stencil's 23 masters, [UI parity](ui-parity.md), [Re-Layout Page](commands/diagrams.md#re-layout-page) and [Auto Space](commands/diagrams.md#auto-space) in the diagram commands, the BPMN Diagram template's row in [parity evidence](parity-evidence.md), and Check Diagram's help topic `check-diagram`. |
| Architecture diagrams (`architecture-diagrams.html`) | The stencil catalogue and [the stencil list](stencils.md#counts), its [Network](stencils.md#network), [Software and Database](stencils.md#software-and-database) and [Flowchart](stencils.md#flowchart) sections (C4, UML, the database notations and BPMN), and [UI parity](ui-parity.md). It names ArchiMate as a notation with no stencil, and says no drawing is checked against a notation. |
| Org charts (`org-charts.html`) | The Organization Chart template and the org chart stencils (`crates/engine/src/stencil/families/drawn/orgchart.rs`), the help topic `start-from-template`, [The Organization Chart](commands/diagrams.md#the-organization-chart) in the diagram commands, and the Org Chart tab in [UI parity](ui-parity.md). |
| The guides' index | The guides themselves and the home page's route of them. |
| Getting started | Drawing, Stencils, Saving and Print in [UI parity](ui-parity.md), and the native default in the [roadmap](../ROADMAP.md#milestones). |
| File formats and native format | The VSDX and OpenDocument rows of [File format parity](file-format-parity.md), the pairs in [CLI, convert](cli.md#convert), sections 1 to 3 of the [native format](diacraft-format.md), [Scene JSON import](scene-json-import.md), and the help topic `open-scene-json`. |
| Command line and AI agents | [CLI export and convert](cli.md#export), its exit statuses, completions and manual pages, the [MCP server](mcp.md) and its folders, and the [control protocol](control-protocol.md). |
| The web app and its page | [The web app](web-app.md): its sizes, requests, storage and files; the File and Print views of the browser build. The page says the editor asks its own site for a few files the first time they are shown. |
| Privacy | The control server's loopback bind, the MCP client's TCP connection, the licence links of the splash screen, the recovery copies (help topic `reopen-drawings`), and Feedback (help topic `get-help`). Its browser paragraph says what [The web app](web-app.md#settings-in-the-browser) says. |
| Downloads, changelog and licensing | The packaging in `packaging/`, the CI jobs, [platform parity](hardware-parity.md), [releasing](releasing.md) (the downloads, what each installer does, the unsigned downloads and the file associations) and the [roadmap](../ROADMAP.md#milestones). The [MIT licence](../LICENSE-MIT), [Apache licence](../LICENSE-APACHE) and [notices](../NOTICE) cover the rest. |
| Release notes | Each release's notes say what a person can use, as its docs say it. Specifications, designs, research and work no shipped feature uses are left out. The notes name the product of the VSDX types only in the footer's notice. |
| Feature comparison | "The feature comparison page" above. The page claims nothing of another tool beyond its cell's sources. |
| Features (`features.html`) | What works in the release, area by area, and only what ships: the D and P rows of the [checklist](parity-checklist.md), [UI parity](ui-parity.md), [the command pages](commands/README.md), [File format parity](file-format-parity.md), the [CLI](cli.md), the [MCP server](mcp.md) and [releasing](releasing.md). It has sixteen short sections, each linking its help pages. |

MailCraft was a reference for page order and guide length, read on 2026-11-22. Its repository declares MIT OR Apache-2.0. DiaCraft's HTML, CSS, scripts, copy and images were made independently. [MailCraft](https://mailcraft.dev/) · [Repository licence statement](https://github.com/ZIDAN44/mailcraft/blob/95fa79c895614e4dfccfed79b1df53d69bc1a211/README.md#license-and-credits)
