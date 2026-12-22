# Releasing DiaCraft

A pushed tag `vMAJOR.MINOR.PATCH` runs `.github/workflows/release.yml`. It builds DiaCraft in release for Linux and Windows, each
on Intel/AMD (x86_64) and ARM64, and for macOS, one build for Apple silicon and one for Intel (no universal build: the owner's
ruling). It uploads to a **draft** GitHub release of the tag:

- sixteen downloads, archives and installers;
- six MCP bundles (`.mcpb`), one for each build;
- `diacraft-<version>-web.zip`, the web version for a server of one's own;
- `SHA256SUMS.txt`.

The owner reads the notes and the files, then presses Publish. **The same tag deploys the two websites** to Cloudflare Pages when
it is not a pre-release ("The websites"). A manual run on a branch keeps the builds as Actions artifacts and uploads nothing. What
a release does not do yet is in `docs/gaps.md`. The workflow has run on GitHub's runners by hand and on every release tag from
`v0.2.0` on; each run is on the repository's Actions page.

**The workflow is DiaCraft's own,** the one exception to the rule that workflows call the shared ones (`AGENTS.md`, "CI
workflows"): the shared `release.yml` needs org signing secrets and runners. It uses no action but GitHub's own
`actions/checkout`, `actions/upload-artifact` and `actions/download-artifact`, all pinned by commit. The runner's GitHub CLI
(`gh`) uploads the files. Every tool it downloads, besides the Rust toolchain, is pinned by version and SHA-256 and checked before
it runs ("The tools the installers need, pinned").

## The downloads

| Platform | File | Built on |
|---|---|---|
| Linux, x86_64 | `diacraft-<version>-linux-x86_64.tar.gz` | `ubuntu-22.04`, target `x86_64-unknown-linux-gnu` |
| Linux, ARM64 | `diacraft-<version>-linux-aarch64.tar.gz` | `ubuntu-22.04-arm`, target `aarch64-unknown-linux-gnu` |
| Linux, both CPUs | `diacraft-<version>-linux-<cpu>.deb`, `.rpm` and `.AppImage` | the same jobs; the `.rpm` in a container of the latest Fedora |
| Windows, x86_64 | `diacraft-<version>-windows-x64-portable.zip` | `windows-2025`, target `x86_64-pc-windows-msvc` |
| Windows, ARM64 | `diacraft-<version>-windows-arm64-portable.zip` | `windows-11-arm`, target `aarch64-pc-windows-msvc` |
| Windows, both CPUs | `diacraft-<version>-windows-<cpu>.msi` | the same jobs |
| macOS, Apple silicon | `diacraft-<version>-macos-arm64.zip` and `.dmg` | `macos-26`, target `aarch64-apple-darwin` |
| macOS, Intel | `diacraft-<version>-macos-x86_64.zip` and `.dmg` | the same job, a cross build for `x86_64-apple-darwin` |
| Each system and CPU | `diacraft-mcp-<version>-<system>-<cpu>.mcpb` | the same jobs |
| Any system and CPU | `diacraft-<version>-web.zip` | the `webzip` job, from the app the `site` job built |
| All | `SHA256SUMS.txt` | the last job, which checks that exactly the twenty-three files are there |

### What each download holds

Every desktop download holds both programs (`diacraft` and `diacraft-cli`), the five licence files, the stencil files and the
language packs. The scripts are in `packaging/`, and the checks they share are in `packaging/common.sh`. The CI workflow runs the
same scripts on every push.

- **The Linux archive** holds the programs, `install.sh`, the launcher entry `app.diacraft.desktop`, the icon, `stencils/` and
  `README.txt`. `install.sh` installs for the user under `~/.local`, with no administrator rights, and `--uninstall` removes it.
  The archive ships no `portable` marker; its `README.txt` says how to add one (the owner's ruling).
- **Linux needs glibc 2.35 or newer** on both CPUs, which the oldest GitHub image gives, so Ubuntu 22.04 and Debian 12 run the
  programs (the owner's ruling for ARM64). The programs load the window system's and graphics libraries from the machine: Wayland
  or X11, Vulkan or EGL, and the keyboard library.
- **The `.deb`** (`packaging/linux/make-deb.sh`) puts the programs in `/usr/bin`, the entry and icon under `/usr/share`, and the
  licences, a `copyright` and a changelog in `/usr/share/doc/diacraft`. It adds the shell completions and manual pages by running
  the program, so a package for another CPU than the machine's has none and says so. `Depends` names the C library and the
  libraries the programs load by name at start, which `dpkg-shlibdeps` cannot see; `Recommends` names the rest.
- **The `.rpm`** (`packaging/linux/make-rpm.sh` on `packaging/linux/diacraft.spec`) installs the same files. Its licences go in
  `/usr/share/licenses/diacraft`, and its licence field is `MIT OR Apache-2.0`. rpm writes the `Requires` of the linked libraries;
  the spec names those loaded at start by soname, and the rest are `Recommends`. It has no scriptlet, since Fedora's file triggers
  refresh the desktop database and the icon cache. It is not signed.
- **The `.rpm` is made and tried in a container of the latest Fedora** (`packaging/linux/rpm-in-fedora.sh`), so the macros,
  dependency generators and checks are those of the release it is for. The programs are the ones built on `ubuntu-22.04`.
  `rpmlint` 2.9.0 on Fedora 45 found no error with `packaging/linux/diacraft.rpmlintrc`, which filters three findings that are
  right.
- **Both package scripts stop** when a program names a library that no dependency line covers. Each strips the programs of the
  machine's own CPU, and says so when it packages the other CPU's programs as they are.
- **The AppImage** (`packaging/linux/make-appimage.sh`, with the pinned `appimagetool` and runtime) holds the programs, the entry,
  the icon, the licences, the stencil files, the language packs and an `AppRun`. `./file.AppImage` starts the window, and
  `./file.AppImage --cli ARGS` or a link named `diacraft-cli` runs the command line. Nothing is bundled: the window system and
  graphics libraries come from the machine.
- **The Windows zips** hold the programs, `stencils\`, `language-packs\`, `README.txt` and an empty `portable` marker, which keeps
  the settings and logs in `config\` beside the programs (the owner's ruling). The C runtime is linked in, the main thread has an
  8 MiB stack (`.cargo/config.toml`), and the ARM64 build is native.
- **The `.msi`** (`packaging/windows/make-msi.sh` on `packaging/windows/diacraft.wxs`, with the pinned WiX) installs for the user
  alone, with no administrator rights, into `%LocalAppData%\Programs\DiaCraft`. It adds a Start menu shortcut and the folder on
  the user's `PATH`, and has no `portable` marker. One fixed upgrade code, which a test holds, lets a later or the same version
  replace this one and refuses an earlier one. A full install shows an illustrated welcome page.
- **The macOS zip** holds `DiaCraft.app`, `diacraft-cli`, the licences (inside the app too) and a `README.txt` that names the CPU.
  The stencil files and language packs are in `Contents/Resources`, put there before the app is signed, and `diacraft-cli` beside
  the app finds them. It needs macOS 11 or newer (`MACOSX_DEPLOYMENT_TARGET=11.0`).
- **The macOS disk image** (`package.sh macos`) holds the zip's folder and a link to Applications, as a compressed HFS+ image with
  a background, made with `hdiutil`. It needs Python 3.11 or later with the two hash-pinned wheels of
  `packaging/macos/layout-requirements.txt`, and a free `/Volumes/DiaCraft`. The Intel files are made the same way from the Intel
  folder; `package.sh` reads the CPU from the program's header.

**File associations.** The packages offer DiaCraft for `.diacraft`, `.vsdx`, `.vssx`, `.vstx` and `.odg`, never as a type's
default program. Linux uses the shared MIME database and keeps existing defaults. The `.msi` lists DiaCraft in "Open with", with a
document icon for each type. On macOS, Finder can open a drawing in the running application.

**File names** follow the pattern that app launchers read: `diacraft-<version>-<system>-<cpu>[-portable].<extension>`. `<version>`
is the tag without its `v` (`0.2.7` for `v0.2.7`); the tag and the release's address keep the `v`. The CPU is written as launchers
write it: `x86_64` and `aarch64` for Linux, `x64` and `arm64` for Windows, `arm64` and `x86_64` for macOS. Only the Windows zip
ends in `-portable`. A rehearsal's version is `dev-<commit>`, which starts with no digit.

A format's own naming (`diacraft_0.2.0_amd64.deb`) is not used: package managers read the fields inside a package, so one pattern
serves every file. `site/site.json` names the sixteen downloads. A test holds it, the checksums job's list, the draft's notes and
the home page to the same sixteen, and `cargo xtask site` holds every download link of the pages to that list.

### The stencil files

A release program holds only the tables of the basic set (Basic Shapes, Basic Flowchart and the line ends). Every other built-in
stencil is one of 274 pre-built `.diacraft-stencil` files, about 14 MB, which the program reads from its disk when a master is
first needed. It makes no network request. **A download without those files draws only the basic set**, so every desktop download
and every MCP bundle carries them.

- **Where they come from.** The `stencils` job makes the files once, on `ubuntu-22.04`, holds them to the committed stencil index
  (`smoke.sh --stencil-files`; `docs/development.md`, "The stencil index") and keeps them as the artifact
  `diacraft-stencils-<name>`. Each build job copies them into `stencils/` beside its programs. **No build job makes its own:** the
  programs refuse a file the committed index does not name, and a job that wrote its own files and index would not notice a
  generator that differs between platforms.
- **What the scripts hold them to** (`packaging/stencils.sh`): exactly the files of the index in
  `crates/engine/stencil-index/*.tsv`, each with its size and SHA-256. A missing, changed or extra file stops every packaging
  script before it writes, with the command that makes them. The same check runs on what is installed, bundled or mounted.
  `DIACRAFT_STENCIL_INDEX` names another index folder, for the scripts' tests.
- **Where a program looks**, in order: `DIACRAFT_STENCILS_DIR`, then `stencils`, `../share/diacraft/stencils`,
  `../Resources/stencils` and `DiaCraft.app/Contents/Resources/stencils` from its own folder. Each package puts the files in one
  of those places; an MCP bundle holds `server/stencils/`.
- **What the smoke test runs.** `smoke.sh` drops a master of Arrow Shapes and opens a bundled stencil. It then runs a copy of the
  program where no stencil file is, and expects `stencil_unavailable`. `smoke.sh --stencils CLI` runs only that, for a mounted
  disk image.

### The language packs

Every desktop download holds 45 spelling dictionaries, one folder a language, under `language-packs/`. The MCP bundles hold none.
The web version holds only the four English dictionaries it fetches from `assets/`.

- **The list.** `packaging/language-packs.txt` is the one table: the pack, its licence, where its words come from and the SHA-256
  of each file. A ruling adds or removes rows only.
- **Where they come from.** The `packs` job fetches the archives of craft-i18n's release `language-packs-2` (tag
  `20467b63558f04fe075e83aaea501bd10f7fa684`). Mongolian is built from `bataak/dict-mn` at commit
  `b781747306b33bb34820507d4c930f5c787953d7`, which no release publishes. A missing file, or one whose SHA-256 differs, stops the
  release.
- **What a pack holds:** `pack.toml`, `spelling.aff`, `spelling.dic` and its licence texts in `LICENCES/`. No hyphenation file
  ships, so the licence texts that cover only one are left out.
- **Their licences.** Each pack is a separate work under its own licence, shipped beside the program and not linked into it.
  `cargo xtask licenses` checks every row: a licence outside its list of permissive and MPL-2.0 licences must be a named
  exception. `THIRD-PARTY-LICENSES.txt` lists every pack.
- **What the scripts hold them to** (`packaging/packs.sh`): exactly the files of the table, each with its SHA-256. A package
  script without the folder stops.
- **Where they go:** `language-packs/` in the Linux archive and the Windows folders, `share/diacraft/language-packs/` in the
  `.deb`, the `.rpm`, the AppImage and `install.sh`'s prefix, and `DiaCraft.app/Contents/Resources/language-packs/` on macOS. A
  program looks beside itself, then in the two folders above it, then in the app beside the command line.
- **English is built in.** A release checks out craft-i18n at the same revision and sets `CRAFT_I18N_DIR` and
  `CRAFT_I18N_REQUIRED=1`, so the programs build in the SCOWL dictionaries. A build without them checks English with the built-in
  word list. `cargo xtask site --web` copies the four English pairs into the web app's `assets/`.

Each pack's size on disk, in MB (1,000,000 bytes):

| Packs | Licence | MB |
|---|---|---|
| Spanish, 23 packs (`es` and 22 regions) | MPL-2.0 | 20.7 |
| `mn` | MPL-2.0 | 19.0 |
| `tr` | MIT | 9.4 |
| `sr`, `sr-latn` | MPL-2.0 | 6.8, 4.5 |
| `pl` | Apache-2.0 | 5.5 |
| `pt-br` | MPL-2.0 | 5.5 |
| `de`, `de-at`, `de-ch` | GPL-2.0-only or GPL-3.0-only | 4.5 each |
| `hu` | MPL-2.0 | 4.1 |
| `da` | MPL-1.1 (named exception) | 4.0 |
| `sv`, `sv-fi` | LGPL-3.0-only | 4.0, 2.4 |
| `ka` | MIT and CC-BY-4.0 | 4.0 |
| `sk` | MPL-2.0 | 3.6 |
| `ru` | BSD-style (Lebedev) | 3.5 |
| `fa` | Apache-2.0 | 2.6 |
| `nl` | BSD-3-Clause | 2.6 |
| `pt-pt` | MPL-1.1 (named exception) | 1.6 |
| `fr` | MPL-2.0 | 1.5 |
| `it` | GPL-3.0-only | 1.4 |
| `lt` | BSD-3-Clause | 1.3 |

The 45 packs take 121.5 MB installed.

What the packs add to a download, in MB (1,000,000 bytes). The Linux figures are measured on one x86_64 release build; the others
are estimated from the packs compressed alone.

| Download | Without packs | With packs | Added | How |
|---|---|---|---|---|
| Linux `.tar.gz` | 81.6 | 108.3 | 26.7 | measured |
| Linux `.rpm` | 62.8 | 77.9 | 15.1 | measured |
| Linux `.AppImage` | 77.3 | 100.8 | 23.5 | measured |
| Linux `.deb` | | | about 14 | estimated (`xz`) |
| Windows `.zip` and `.msi` | | | about 27 | estimated (deflate) |
| macOS `.zip` and `.dmg` | | | about 27 | estimated (deflate) |

The MCP bundles and the web version do not grow by them. No limit is near: a GitHub release file may be 2 GiB, and a Windows
Installer cabinet 2 GB.

### The MCP bundles

Six bundles, one for each system and CPU, are the release's other files (the owner, 2026-11-25). An app or a directory of MCP
servers installs one, and the official MCP Registry's entry names them. They are no download of the website. A name is the
download's with `mcp` after `diacraft` (`diacraft-mcp-0.2.2-linux-x86_64.mcpb`), since the registry wants "mcp" in a bundle's
address. There is one bundle a CPU because the format names a system and has no word for a CPU.

`BUNDLES` in `xtask/src/release/mcp.rs` lists the six, and a test holds it equal to the workflow's list. The script
`packaging/mcp-bundle.sh` makes a bundle from `packaging/mcp/manifest.json`, and a test holds the manifest's keys to the format's
published schema. The script `packaging/mcp-bundle-check.sh` unpacks it and runs the server as the manifest says. On a Windows
runner both scripts use PowerShell, since Git Bash has no `zip` or `unzip`.

### The web download

`diacraft-<version>-web.zip` is the browser version for a server of one's own, one file for every system and CPU (the owner,
2026-12-06). The `webzip` job zips the app that the `site` job built for `diacraft.app`, so nothing is built twice
(`packaging/package.sh web`). It tries the zip with `packaging/web-smoke.sh --no-browser` and uploads it with the other files.

- **What it holds:** the app, `README.txt` (`packaging/web/README.txt`) and the licence files. The files of the project's own host
  are left out: `_headers`, `.well-known/mcp-registry-auth`, `robots.txt`, `sitemap.xml` and `social.jpg`.
- **It works from any folder of a server.** Every file that the page, the loader and the program fetch is named from the page's
  own address (`./name`), which a test and `cargo xtask site --web` hold. The web app manifest's `start_url` and `scope` are `./`,
  and it has no `id`. The canonical address and the social tags still name `https://diacraft.app/`.
- **What a server must send:** `.js` files as JavaScript, and nothing else. `.wasm` as `application/wasm` is advised, so that the
  server compresses it. The page wants HTTPS or `localhost` for writing files, the clipboard, installing as an app and the
  loader's SHA-256 check of each part. No cross-origin isolation header is needed.
- **Its stencil folder.** The browser version fetches the stencil files from the app's `stencils/` when a stencil is opened, so a
  host serves that folder too. The `site` job copies the files that the `stencils` job made and holds them to the index
  (`docs/web-app.md`, "Stencil files"); `package.sh web` holds the zip's copy to it again.
- **How it is tried.** `web-smoke.sh` unpacks the zip into `site/tools/diacraft/` of a work folder, serves it with `python3` on
  `127.0.0.1`, and asks with `curl` for the page and every file `manifest.json` names. It holds each data file to its size and
  SHA-256, and asks for the root (404) and for two stencil files, one there and one taken away.
- **With a browser.** Without `--no-browser`, on a machine with Chrome or Chromium, `web-smoke.sh` also loads the page headless
  and holds every request under `/tools/diacraft/`. The workflow does not run the browser. A server of another make with its own
  settings, and a browser other than Chrome, are not checked.

### The tools the installers need, pinned

Each tool is downloaded in the workflow and checked against the SHA-256 written there before it runs. To move a version, change
the version and the checksum together. A test holds every checksum to 64 lowercase hex digits and both workflows' WiX to one
value.

| Tool | Version | File | SHA-256 | Where |
|---|---|---|---|---|
| `appimagetool` | 1.9.1 | `appimagetool-x86_64.AppImage` | `ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0` | the `linux` job's matrix |
| `appimagetool` | 1.9.1 | `appimagetool-aarch64.AppImage` | `f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158` | the same |
| AppImage type 2 runtime | 20251108 | `runtime-x86_64` | `2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d` | the same |
| AppImage type 2 runtime | 20251108 | `runtime-aarch64` | `00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444` | the same |
| WiX | 5.0.2 | `wix.5.0.2.nupkg` (nuget.org) | `f30ef0c74e2a986126539c5780be93ac24e8136eaf723b1937b26272703ae173` | `WIX_SHA256` in the `windows` job of `release.yml` and in the `windows` job of `ci.yml` |

The AppImage checksums are the ones the projects' releases list. The runtime is a dated release, since `type2-runtime`'s
`continuous` changes from day to day, and `appimagetool` is given the file so that it fetches nothing. WiX 5.0.2 is the last
release under the MS-RL licence: later releases come under an EULA that asks some users for a fee. It installs as a .NET tool from
a folder that holds that one file, with a `nuget.config` that names no other source.

**The websites.** The `site` job builds the pages and the web app as two artifacts. The `deploy` job, the last, sends them to
Cloudflare Pages with `wrangler pages deploy`: the pages to the project `diacraft-site` (`diacraft.dev`) and the app to
`diacraft-app` (`diacraft.app`). It runs only when the plan, the site, the three builds and the checksums all succeeded and the
tag is not a pre-release (the owner, 2026-11-24). Only its two deploy steps see the secrets: `CLOUDFLARE_API_TOKEN`, a token that
may edit Pages and nothing else, and `CLOUDFLARE_ACCOUNT_ID`.

**A site or app fix between releases** is deployed by hand with `.github/workflows/deploy-site.yml` (Actions, Run workflow, on
`main` only). It builds and deploys the two sites as the release does and builds no download. It shares the concurrency group
`deploy-site`, so it never deploys while a release does. Its download links still point at the release in `Cargo.toml`
(`docs/website.md`, "Deploy to Cloudflare Pages").

**wrangler is pinned by a lock.** It is an npm package with 135 packages under it: `packaging/cloudflare/package.json` names the
exact version, and `package-lock.json` holds each package with its SHA-512. The step runs `npm ci --ignore-scripts
--engine-strict` on the runner's Node (wrangler needs 22.12 or later) and stops unless the program reports the version asked for.
A test holds the manifest, the lock, `WRANGLER_VERSION` and this row to one version. To move it, see `docs/website.md`.

| Tool | Version | Package | Integrity (npm: SHA-512, base64) | Where |
|---|---|---|---|---|
| wrangler | 4.172.0 | `wrangler-4.172.0.tgz` from the npm registry, with its dependencies as `packaging/cloudflare/package-lock.json` lists them | `sha512-H6eeAv+fcnzttejkg9Lovm7HyObVH8YDhrDCfFt1zzHHT7tqRMAER1MyV8uqRnTauCpuYuYG4vY1d4i58ongNA==` | `WRANGLER_VERSION` in the `deploy` job of `release.yml` |

**The one licence exception: a CI-only deploy tool, never shipped.** The owner allowed it on 2026-11-24, and `AGENTS.md`,
"Clean-room", rule 4, and the public rules name it. The tool depends on `sharp`, whose Linux build carries the image library
libvips under the LGPL. `npm ci` installs it as an optional package, and `--omit=optional` would also leave out wrangler's
`workerd`, without which wrangler stops. The tool runs only in the `deploy` job: it is not linked into or shipped with any
download. The exception covers nothing in the Cargo dependencies, which `cargo xtask deny` holds to its licence list.

### The licence files

Every download holds five licence files, and `packaging/package.sh` stops when one is missing or empty:

- `LICENSE-MIT` and `LICENSE-APACHE`, the two licences DiaCraft is offered under;
- `NOTICE`, the credits and the notices of the two fonts and of the mimalloc C library;
- `ATTRIBUTION.md`, where each picture comes from;
- `THIRD-PARTY-LICENSES.txt`, every crate the two programs are built from on each platform, with its licence and each licence text
  once. The window shows the same text in File, About, Third-party licences (`app.licenses`).

`cargo xtask licenses` makes `THIRD-PARTY-LICENSES.txt`, which is kept in the repository. **When a dependency changes**, run it
and commit the file. `cargo xtask licenses --check` is a step of `cargo xtask ci` and of the release's Linux job, so a stale file
stops a tag. It fails for a crate with no licence text, a licence that `deny.toml` does not allow, C code that
`xtask/src/release/licenses/policy.rs` does not name, and a file that differs from the lock.

It cannot see the native code of a crate that has no build dependency on `cc` or `cmake`, or a licence text that a crate does not
carry. The first time, cargo fetches every platform's sources over the network. The one C library the programs compile in is
mimalloc.

### The version

`--version` of both programs prints the version in `[workspace.package]` of `Cargo.toml`, so the workflow stops at once when the
tag differs (`v0.2.7` needs `version = "0.2.7"`). The workflow sets `DIACRAFT_BUILD_GIT` to the tag and `DIACRAFT_BUILD_YEAR` to
the tagged commit's year (`apps/diacraft/build_info.rs`; the clock is never read), so the build line under the version says plain
`0.2.7`. Before the tag, a build says `0.2.6-dev+<commit>`, so a build made for the release does not read as the one before.
`packaging/smoke.sh` checks the versions and the line in the built programs and in the unpacked download.

## Cut a release (the owner's steps)

1. **Settle the site** (`docs/website.md`). Settle the release notes in `site/changelog.html` (the title block's release and date,
   and a section "New in <version>" at the top) and the release's state in `site/index.html` (`.release-state`, as "0.2.5,
   released 29 November 2026"; the day is written at the tag).
   - **Read the Features page again** (`site/features.html`; the owner, 2026-11-26: it is updated with every release). It says,
     area by area, every feature that works in the release and only what ships, each claim true to its docs (`docs/website.md`,
     "Editorial sources"). Move its version in the title block, the lead and the description.
   - **Read the feature comparison page again** (`site/feature-comparison.html`). Re-score the checklist rows the release changed
     (`cargo xtask parity`). Read the seven rows marked `rule = "manual"` in `docs/parity-matrix.toml` again from
     `docs/file-format-parity.md` and `docs/hardware-parity.md`. Check that the three features only DiaCraft has still ship, and
     read again the other tools' cells whose pages changed.
   - Run `cargo xtask help --write`: What's New is made from the changelog, and `cargo xtask help check`, a gate step, fails while
     they differ (`docs/website.md`, "Help pages and guides"). Then run `cargo xtask site --write` and `cargo xtask site
     --release`, and commit the generated changes.
2. **Set the version.** `cargo xtask version set 0.2.7` sets `version` in `[workspace.package]` of `Cargo.toml`, refreshes
   `Cargo.lock` and runs `cargo xtask stencils`, since each stencil file names its version. Commit `Cargo.toml`, `Cargo.lock` and
   `crates/engine/stencil-index/`. Then run `cargo xtask help --write` and `cargo xtask site --write` again, and commit
   `help/topics/generated/whats-new.md` and the pages.
   - **Three places write the version out by hand**, and their tests fail until they are changed. They are the two `ui.inspect`
     examples in `docs/control-protocol.md`, the Features page (step 1), and the head of `site/changelog.html` (`<title>`,
     description, `og:title`, `og:description`; the description is 140 to 160 characters). `integration-tests/xtask/it/release/version/version.rs` and
     `integration-tests/xtask/it/site/seo.rs` hold them.
   - The site's download links and structured data are made from the version, and the gate's `site` step fails on pages made for
     another version.
   - The sitemap's `<lastmod>` dates are the last commits' own: run `site --write` again after the commit that changes a page
     (`docs/website.md`, "Search engines and social cards").
3. **Pass the full gate** on that commit (`cargo xtask ci`; run `cargo xtask licenses` first if a dependency changed) and push
   `main`. Do not tag a commit whose `windows` and `macos` jobs of `ci.yml` have not passed.
4. **Tag and push the tag**, after "Before each tag, check the Fedora image": `git tag -a v0.2.7 -m "DiaCraft 0.2.7"`, then `git
   push origin v0.2.7`. A tag with a suffix (`v0.2.0-rc1`) makes a pre-release, which deploys no website.
5. **Watch the Release workflow** (the Actions tab). `Plan` checks the tag against `Cargo.toml`; `Draft release` makes the draft.
   Each build job builds, smoke tests, packages, smoke tests each package and uploads; the two CPUs of a system run side by side.
   `Web app zip` makes and tries the web zip. `SHA256SUMS.txt` checks that exactly the twenty-three files are there and writes the
   sums. `Deploy the websites` runs last, so the sites are live before the draft is published.
6. **Publish.** Open the draft release, write the notes, look at the files, and press Publish. The site's download buttons are the
   addresses of that release's files already, so they answer once it is published.
7. **Publish the MCP server to the registry** (the next section). It is not a step of the workflow.

**Before each tag, check the Fedora image.** The `.rpm` is made and tried in the image that `FEDORA_IMAGE` names in the `linux`
job of `release.yml`: Docker Hub's official `fedora` image, pinned by the digest of its index, which covers amd64 and arm64. Move
the digest on purpose, at each release and when a new Fedora ships:

1. Read the digest of `latest` without pulling it: `skopeo inspect --raw docker://docker.io/library/fedora:latest | sha256sum`.
   `podman manifest inspect` shows the list, which must name `amd64` and `arm64`.
2. When it is not the workflow's digest, see which Fedora it is: `podman run --rm docker.io/library/fedora@sha256:<digest> cat
   /etc/os-release`.
3. When it is newer, put its digest and number in `FEDORA_IMAGE` and the comment above it. Run `rpm-in-fedora.sh make` and `check`
   with `FEDORA_IMAGE` set to it ("Building by hand"), and commit it with the release's other changes.

The packages installed in the container are not pinned, since Fedora's repositories drop older builds. Their versions are in the
log of the steps "Make the .rpm" and "Smoke test the .rpm", to compare two runs.

**Before the first tag**, make the Cloudflare Pages projects `diacraft-site` and `diacraft-app` (Direct Upload, production branch
`main`), attach `diacraft.dev` and `diacraft.app`, and set the two secrets (`docs/website.md`, "Deploy to Cloudflare Pages", steps
1 and 5). After the first deploy, run `cargo xtask deploy-check` against the two sites (step 7 there).

**A rehearsal costs nothing.** Run the workflow by hand on a branch (Actions, Release, Run workflow). It builds, smoke tests and
packages everything, uploads and deploys nothing, and names the files `diacraft-dev-<commit>-...`. **Every package is kept as an
artifact for 7 days**, one artifact a build job, so the installers can be tried on real machines before a tag. A pre-release tag
is the other rehearsal (it needs `version = "0.2.0-rc1"`); delete its draft and tag afterwards.

**Each installer is tried on its runner** before anything is uploaded. The `.deb`, the `.rpm` (`packaging/linux/check-rpm.sh`, in
a fresh Fedora container) and the `.msi` (`packaging/windows/check-msi.sh`) are installed, checked file by file, run with
`packaging/smoke.sh`, and removed with nothing left behind. The AppImage runs with `--appimage-extract-and-run`, since a runner
has no FUSE. The `.dmg` is attached read only and checked as the unpacked zip is. `check-msi.sh` stops if DiaCraft is installed
already, so as not to remove a person's own.

**A failed run.** `Re-run failed jobs` resumes where it stopped: an upload uses `--clobber`, and `Draft release` finds its draft.
To start over, delete the draft and the tag and tag again.

## Publish the MCP server to the registry

After the release is **published**, the owner or the coordinator lists the server in the official MCP Registry
(registry.modelcontextprotocol.io) as `app.diacraft/diacraft`. The workflow cannot: the entry names the release's file addresses,
which a draft does not serve, and a published registry version cannot be changed.

1. **See that the site proves the domain.** The registry trusts a name `app.diacraft/...` to whoever controls `diacraft.app`. It
   asks for `https://diacraft.app/.well-known/mcp-registry-auth` ([`web-app.md`](web-app.md), "The registry's proof of
   the domain"). `curl -si https://diacraft.app/.well-known/mcp-registry-auth` must say `200`, `content-type: text/plain` and the
   record of `apps/diacraft-web/mcp-registry-auth`; `cargo xtask deploy-check https://diacraft.dev https://diacraft.app` asks too.
   **If it answers the app's page**, the deploy left the file out. A DNS `TXT` record at the apex of `diacraft.app` is the other
   way to prove the domain.
2. **Make the entry** on the checkout of the release's tag, in a folder outside the repository, since the file holds the release's
   hashes:

   ```
   gh release download v0.2.7 --repo intergrado/diacraft --pattern SHA256SUMS.txt --dir ~/projects/diacraft-run/mcp-publish
   cargo xtask mcp-server-json ~/projects/diacraft-run/mcp-publish/SHA256SUMS.txt --out ~/projects/diacraft-run/mcp-publish/server.json
   ```

   It refuses sums that miss a bundle, name one twice, name one that `BUNDLES` does not list, or are of another version. Read the
   file: one `mcpb` package for each of the six bundles, with its address and SHA-256.
3. **Log in as the domain and publish** with `mcp-publisher` (a release of `modelcontextprotocol/registry`). The login signs a
   challenge with the private key `~/.config/diacraft/mcp-registry-ed25519.pem` (mode 600, **never** in the repository or copied).
   The environment carries the key as hex, which a command line would show in the process list:

   ```
   cd ~/projects/diacraft-run/mcp-publish
   MCP_PRIVATE_KEY="$(openssl pkey -in ~/.config/diacraft/mcp-registry-ed25519.pem -noout -text | sed -n '/priv:/,/pub:/p' | sed '1d;$d' | tr -d ' :\n')" mcp-publisher login http --domain diacraft.app
   mcp-publisher publish
   ```

4. **Look at it:** `curl -s 'https://registry.modelcontextprotocol.io/v0.1/servers?search=app.diacraft'` lists the entry with its
   six packages. `mcp-publisher status --status deleted` hides a version that was a mistake.

**The key pair** was made once with `openssl genpkey -algorithm ed25519`. Its public half is the record in
`apps/diacraft-web/mcp-registry-auth`. If the private key is lost or leaked, make another pair, replace the record, deploy the
site again (`deploy-site.yml`), and log in with the new key.

## What the owner fills in

| What | Where | When |
|---|---|---|
| The site's domain (`https://diacraft.dev`) and the public repository's name (`intergrado/diacraft`) | `site/site.json`, then `cargo xtask site --write` | set |
| The release notes | the draft release, and `site/changelog.html` | before Publish |
| The Features page and the feature comparison page, read again | `site/features.html`; `docs/parity-checklist.md` and `docs/parity-matrix.toml`, then `cargo xtask site --write` | before the tag ("Cut a release", step 1) |
| Which workflows the public repository keeps | `.github/workflows/`: `ci.yml`, `release.yml`, `deploy-site.yml` and `codeql.yml`, with `.github/codeql/codeql-config.yml` (`docs/development.md`, "CI") | settled; when the repository is public, the gate job may call the shared gate workflow again (`AGENTS.md`, "CI workflows") |
| The Cloudflare Pages projects and the two secrets | Cloudflare's dashboard and the repository's secrets (`docs/website.md`, "Deploy to Cloudflare Pages") | set |
| The key pair of the MCP Registry login | the private key on the owner's machine; the public record in `apps/diacraft-web/mcp-registry-auth` | made once |
| Code-signing secrets | repository settings, Secrets and variables, Actions | when there are certificates ("Signing") |
| Who may push a `v*` tag | repository settings, Rules | optional: a tag ruleset limited to the owner |

The workflow needs no change to the repository settings: it asks for `contents: write` in the jobs that upload and `contents:
read` elsewhere.

## Opening an unsigned download

The downloads are **unsigned**: the programs carry no publisher's certificate. Each download's `README.txt` says what follows, and
the site's download cards say a confirmation may be asked. Check a file against `SHA256SUMS.txt` to know it is the released one:
`sha256sum --check --ignore-missing SHA256SUMS.txt` on Linux, `shasum -a 256 FILE` on macOS, `Get-FileHash FILE` in PowerShell.

- **Linux.** Nothing to confirm. `sudo apt install ./diacraft-<version>-linux-<cpu>.deb` installs the `.deb`, and `sudo dnf
  install ./diacraft-<version>-linux-<cpu>.rpm` the `.rpm` on Fedora; dnf says it skipped the signature check. The AppImage runs
  after `chmod +x`, and with `--appimage-extract-and-run` where FUSE is missing. The archive runs `./diacraft`, and `./install.sh`
  adds it to the application menu.
- **Windows.** SmartScreen may say "Windows protected your PC". Choose "More info", then "Run anyway"; unblocking the `.msi` or
  the zip first (right-click, Properties, Unblock) avoids the question. The `.msi` needs no administrator rights, and Settings,
  Apps removes it.
- **Windows, if nothing happens.** When DiaCraft ran but could not make its window, a message box ("DiaCraft could not start")
  gives the reason, the log's place and what to try: update the graphics driver, or run it with `set WGPU_BACKEND=dx12` (or `gl`).
  The log is `config\logs\diacraft.log` beside the portable program, else `%APPDATA%\diacraft\logs\diacraft.log`.
- **Windows, a graphics driver that crashes.** If the driver crashes or hangs while DiaCraft tests it, the next start leaves that
  adapter out and says so in the log; `diacraft.exe --reset-graphics` tests it again. A start that did not finish is named in the
  status bar of the next start that opens a window, with the place of the logs.
- **macOS.** The first opening is refused because Apple cannot check the app. Open System Settings, Privacy & Security, and choose
  "Open Anyway" by the line about DiaCraft (on macOS 14 and earlier, Control-click the app and choose Open). Or run `xattr -dr
  com.apple.quarantine /Applications/DiaCraft.app`. The same goes for `diacraft-cli`. Both programs carry an ad hoc signature,
  which an Apple silicon Mac needs to run them; it says nothing about who made them. The disk image is not signed or notarised
  either, and opens normally.

## Signing

The hooks are in place and switched off. Each is a commented block in `release.yml` that names the secrets it reads.

- **macOS** (Developer ID, Apple Developer Program). Secrets: `MACOS_CERTIFICATE` (the "Developer ID Application" certificate and
  key as a `.p12`, in base64), `MACOS_CERTIFICATE_PASSWORD`, `MACOS_SIGN_IDENTITY` (`Developer ID Application: Name (TEAMID)`),
  `APPLE_ID`, `APPLE_TEAM_ID` and `APPLE_APP_PASSWORD` (an app-specific password).
- **To switch macOS on**, uncomment "Import the signing certificate" and "Notarise the disk image" in the `macos` job. Then add
  `MACOS_SIGN_IDENTITY` to the environment of "Make the download". `packaging/package.sh` then signs the CLI, the app's program,
  the app and the disk image with the hardened runtime and a timestamp. The notarising step staples the ticket to the `.dmg`; the
  app in the zip is checked online.
- **Windows** (Authenticode). Secrets: `WINDOWS_CERTIFICATE` (a `.pfx`, in base64) and `WINDOWS_CERTIFICATE_PASSWORD`. Uncomment
  "Sign the programs" in the `windows` job, which signs both programs before they are smoke tested, and "Sign the installer" after
  "Make the .msi". The x64 `signtool` signs programs of either CPU. SmartScreen trusts an EV certificate or a cloud signing
  service at once, and an ordinary certificate over time.
- **Linux.** Nothing is needed. The `SHA256SUMS.txt` job can add a detached GPG signature of the sums, and an AppImage can carry
  its own (`appimagetool --sign`).

## Building by hand

```
cargo build --release --locked -p diacraft -p diacraft-cli                                   # the machine's own target: the programs are in target/release
cargo build --release --locked --target x86_64-pc-windows-msvc -p diacraft -p diacraft-cli   # on Windows: --target applies the flags of .cargo/config.toml
bash packaging/smoke.sh target/release                                                       # runs both programs once
bash packaging/language-packs.sh fetch target/release/language-packs                         # the dictionaries (needs curl and zstd; DIACRAFT_LANGUAGE_PACKS_CACHE keeps the downloads)
bash packaging/package.sh linux 0.2.7 dist target/release                                    # or windows, or macos (one folder for each CPU; macOS also makes the .dmg)
bash packaging/linux/make-deb.sh 0.2.7 dist target/release                                   # the .deb (on Debian or Ubuntu: dpkg-deb)
FEDORA_IMAGE=<the image of release.yml> bash packaging/linux/rpm-in-fedora.sh make 0.2.7 dist target/release   # the .rpm, in a Fedora container (docker or podman); on Fedora, make-rpm.sh makes it directly
FEDORA_IMAGE=<the image of release.yml> bash packaging/linux/rpm-in-fedora.sh check dist/diacraft-0.2.7-linux-x86_64.rpm   # installs it in a fresh container, runs it and removes it
rpmlint --rpmlintrc packaging/linux/diacraft.rpmlintrc dist/diacraft-0.2.7-linux-x86_64.rpm  # what rpmlint says of it; not a step of the workflow
APPIMAGETOOL=... APPIMAGE_RUNTIME=... bash packaging/linux/make-appimage.sh 0.2.7 dist target/release   # the AppImage, with the pinned tool and runtime
bash packaging/windows/make-msi.sh 0.2.7 dist target/x86_64-pc-windows-msvc/release          # the .msi (on Windows, in Git Bash, with wix on the PATH)
bash packaging/windows/check-msi.sh dist/diacraft-0.2.7-windows-x64.msi                      # installs it for you, runs it and removes it: not where DiaCraft is installed
bash packaging/mcp-bundle.sh linux 0.2.7 dist target/release                                # the MCP bundle of the command line; only diacraft-cli is read
bash packaging/mcp-bundle-check.sh dist/diacraft-mcp-0.2.7-linux-x86_64.mcpb                 # unpacks it and runs the server as the manifest says
cargo xtask mcp-server-json SHA256SUMS.txt --out server.json                                 # the registry's entry, from the sums of a published release
```

`DIACRAFT_BUILD_GIT` and `DIACRAFT_BUILD_YEAR` set the build's own identity for a tree that has no `.git`, such as the public
export; without them git describes the commit.
