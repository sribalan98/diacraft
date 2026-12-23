# Contributing to DiaCraft

Thank you for helping. [`AGENTS.md`](AGENTS.md) holds the rules every change follows, whether a person or a coding agent makes it. It says where code and behaviour may come from, and covers assets, the never-crash rules, the architecture and the tests. Read it first.

- [`docs/code-conventions.md`](docs/code-conventions.md) says where new code goes and how big it may get.
- [`docs/writing-style.md`](docs/writing-style.md) says how to write docs, help topics and tooltips.
- [`docs/development.md`](docs/development.md) lists the tools with their versions, the commands and the gates.

## Build

- Rust 1.95 or newer, and `rustup target add wasm32-unknown-unknown` for the web build's checks.
- On Linux, the window-system and font development packages: `pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcb1-dev libxcursor-dev libxrandr-dev libxi-dev libfontconfig1-dev libfreetype-dev`. Running the window also needs a Vulkan or OpenGL driver.
- `cargo build --workspace` builds everything. `cargo run --release -p diacraft` runs the app, and `cargo run -p diacraft-cli -- --help` the command line.
- Fonts are an optional input (`CRAFT_FONTS_DIR`): everything builds, tests and runs without them.
- `cargo xtask site --web` builds the browser version ([`docs/web-app.md`](docs/web-app.md), "Build and check").
- [`docs/releasing.md`](docs/releasing.md) says how a release is made.

## Test and check

- `cargo xtask ci` runs every gate: formatting, clippy, the fuzz and Kani checks, the tests and the doctests. It also checks the assets, names, docs, website, licences, parity checklist, crate layers and WASM build. It needs `cargo-nextest` and `cargo-deny`.
- `cargo xtask kani` proves the Kani harnesses. The release run took about two and a half hours ([`docs/proofs.md`](docs/proofs.md)).
- For a change in the window, look at it. [`docs/control-protocol.md`](docs/control-protocol.md) says how to take a screenshot from a script.

## Pick up an issue

Issues whose titles start with `[HELP-NEEDED]` are features we would welcome help with. They are labelled `help wanted`, and `good first issue` marks the small ones. Each says what is missing, what done looks like, and which files to start from.

- **Ask to be assigned.** Add a comment on the issue asking to be assigned, and a maintainer will assign it to you. An issue goes to one person at a time, so no work is done twice.
- **No movement.** If an assignment shows no movement for two weeks, we may ask whether you are still on it and offer it to someone else.
- **Ask early.** If the issue leaves something open, ask in the issue before you write the code. We answer there, so the next person sees the answer too.
- **One issue per pull request.** Open the pull request against `main` and write `Refs #<issue>` in its description. It may be a draft while you work.

## Send a change

- **Tests.** Add tests that fail without your change and pass with it. Anything that reads a file or pasted data also gets tests with hostile input.
- **Docs.** Update the docs the change touches, such as the rows of `docs/file-format-parity.md` or `docs/parity-checklist.md` it moves, and `docs/cli.md` for the command line.
- **Help.** A new or changed command, dialog or pane needs its help topic and its rows in `help/tips.tsv` and `help/map.tsv` ([`help/README.md`](help/README.md)).
- **Checks.** Run `cargo fmt --check`, `cargo clippy --workspace --all-targets` and `cargo nextest run -p <crate>` for the crates you changed. Run `cargo xtask ci` if you can. CI also runs on your pull request.
- **Sources.** Work from public documentation and public specifications, and say which in the pull request.
- **Code from other projects.** You may reuse code from another open-source project when its licence allows it and fits DiaCraft's (MIT or Apache 2.0). Add a row to `docs/provenance.md` and the project's notice to `NOTICE`, and say so in the pull request. Do not copy code from projects under the GPL, AGPL, LGPL or MPL.
- **Assets.** Do not add art you did not make or cannot show the licence of. Every new asset needs a row in `ATTRIBUTION.md` (`AGENTS.md`, "Clean-room" and "Assets").
- **Names.** `cargo xtask brands` refuses some product names in code and docs. `AGENTS.md` says where they may appear.
- **The template.** The pull request template asks what changed and how it was tested, and holds the checklist of `AGENTS.md`.
- **Secrets.** Install the secret-scan hook once with `git config core.hooksPath .githooks`. It runs `gitleaks` on the commits a push would send, and stops the push on a finding.
- **Security problems** go by [`SECURITY.md`](SECURITY.md).

## How your work reaches a release

DiaCraft's development line runs ahead of `main`, which mostly moves when a release is published. When we accept your pull request, we port it into the development line ourselves and fix any conflicts on our side.

You stay the author of your commits, and you need not rebase onto unreleased work.

When the release that carries your work is published, we add your commits to the history of `main`. GitHub then shows the pull request as merged and lists you as a contributor. When a release answers it with code of our own instead, we say so on the pull request and close it.

The issue stays open: we ask its reporter to try the release, and it is closed when the reporter confirms the fix.

## Credits

`contributors/people.toml` lists the people who have contributed, each by their GitHub name: the account's display name, or the login when it has none. The maintainers add each name when a contribution is accepted. No tool makes statistics of the contributions yet.

## Licence

DiaCraft is offered under the MIT licence or the Apache License 2.0, at your option ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)). Unless you say otherwise, a contribution you submit is offered under the same two licences, with no additional terms.
