# Contributing

Thanks for helping. Bug reports, testing on receivers other than HomePod mini, and pull requests
are all welcome.

## Reporting a bug

Open an issue with the bug report form. Include:

- Windows version, Zephon version (Settings > About) and the receiver models;
- what you did, what you expected and what happened;
- the relevant part of `%APPDATA%\Zephon\log.txt`.

The log contains your receivers' names and local IP addresses. Remove them first if you prefer.

For security problems, follow [SECURITY.md](SECURITY.md) instead.

## Development

You need Windows, Rust stable (MSVC toolchain) and the Visual Studio C++ build tools.

```
cargo build --locked
cargo test --locked
```

CI runs more checks on every pull request: format, clippy, docs, a release build, the frame
tests in a release build, and `cargo check` with the oldest supported Rust. Run the steps in
`.github/workflows/ci.yml` before you open a pull request.

Notes:

- `Cargo.lock` is committed. Build with `--locked`, and update it only on purpose.
- The Nyx-Refrain crates are pinned to one commit. Before bumping `rev`, read the upstream diff
  (especially `raop/src/ap2/session.rs`) and test playback and latency by ear.
- gpui-kit and gpui-pre are pinned to exact versions because they ship breaking changes often.
  Upgrade them together, in their own pull request.
- The exe's firewall rule is tied to its path, so `target\debug` and `target\release` each need
  their own rule (`cargo run -- firewall --install`).
- `ZEPHON_DEMO=1` starts the GUI with made-up rooms and devices and a temporary settings folder.
  Use it for screenshots, so that your own room names and IP addresses stay private.
- Debug builds optimize the dependencies (`[profile.dev.package."*"]` in `Cargo.toml`), so the
  window in `cargo run` is close to the release build. Only Zephon's own code is unoptimized.
  The first debug build takes a few minutes longer.
- `cargo test --locked --release ui::perf -- --nocapture` prints how long the window takes to draw a
  frame, and fails when a frame is over its hard limit (10 ms full, 1 ms meter).

## Pull requests

- Keep each pull request to one change, and describe how you tested it (which receivers, how
  long).
- Match the style of the surrounding code: comments explain why, not what.
- New behavior in the controller or settings gets a unit test where that is practical.

## Releases

CI publishes a release by itself. To ship version `0.2.0`, merge one pull request to main
that:

1. sets `version = "0.2.0"` in `Cargo.toml` (and runs `cargo check` so that `Cargo.lock`
   follows);
2. moves the notes under `## [Unreleased]` in `CHANGELOG.md` to a new
   `## [0.2.0] - YYYY-MM-DD` section, dated the day of the release.

The release workflow then runs the tests, builds the zip, tags `v0.2.0` on that commit and
publishes the release with the changelog section as its notes. A version with a hyphen, such
as `0.2.0-beta`, is published as a prerelease. A section headed `- unreleased` instead of a
date does not ship, so a version bump can wait on main until the release day. If a release
fails, fix the cause and run the workflow again from the Actions tab.

Only a build of a release commit shows the plain version. Every other build adds the number of
commits since the last release tag and the commit, such as `1.0.1+3.g780ceb5`, and `.dirty`
for uncommitted changes (`build/version.rs`). Run `git fetch --tags` after a release, or a
local build of it counts from the tag before.

## License

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
the work by you, as defined in the Apache-2.0 license, shall be dual licensed as in the
[README](README.md#license), without any additional terms or conditions.
