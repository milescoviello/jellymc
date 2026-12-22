# AGENTS.md

**Reread this file often and never drop a rule from it.** This repository is public: write everything (code,
comments, docs, commits, issues, PRs) as neutral project text for any reader. No personal names, private hosts or
IPs (tests and examples use 192.168.1.20, `example.com` names or the local test server), tokens, local setup
details, or "you" addressed to a maintainer.

jellymc is a Jellyfin client for iPhone/iPad (SwiftUI, AVPlayer) and Linux (GTK 4, libadwaita, libmpv) sharing one
Swift core. See [README.md](README.md) and [docs/](docs/).

## Check before every push

`tools/check.sh` must pass (what CI runs). Its Swift steps run where a Swift toolchain is installed; the iOS app is
compiled by CI on pushes to `main` and `MM`.

## Rules

- Logic lives in the shared core (`rust/crates/jellymc-core`; `App/Core` for the Swift Linux app until the switch)
  and is tested on Linux; views stay thin, because the iOS UI is only verified on a device and in the simulator tour.
- Develop against the throwaway server in `tools/testserver`, never a real one.
- Self-hosted runners never run for pull requests: no `pull_request` trigger on a job with `runs-on: self-hosted`.
- Server DTOs decode leniently and are tested against recorded 12.2 responses.
- The server is the source of truth: no accounts of our own, no telemetry.

## Code

- Every function does what it says or throws a clear error. No fake success, no silent fallback.
- Short functions and files, clear names, comments only where useful. No dead code. No TODOs: open an issue.
- Every fixed bug gets a regression test.

## GitHub workflow

- An issue for every task and bug. One branch per topic, one PR per branch with `Fixes #N`.
- Label every issue and PR (type, area, priority p0-p2) and put it in a milestone.
- Conventional Commits for commits and PR titles. PR body: What, Tested, checklist.
- Merge your own PR once the checks pass and the diff review is clean.
- Docs change in the same commit as the code. Few, short markdown files; notes and logs go in the PR or issue.
- Author `milescoviello`. No emojis.

## Rust port

The Rust workspace is under `rust/`. The Swift Linux app remains the shipping Linux app until the switch.

- `rust/crates/jellymc-core`: shared models, client, playback, realtime, downloads and stores; no UI types.
- `rust/crates/jellymc-mpv`: libmpv and render API for the Linux app; Linux only.
- `rust/crates/jellymc-ffi`: UniFFI exports and platform callback traits for Swift.
- `rust/crates/uniffi-bindgen`: Swift binding generation from the built library.
- `rust/apps/jellymc-linux`: GTK 4 and libadwaita app, binary `jellymc`.
- `tools/ios-core/build.sh`: simulator and device libraries plus `App/Generated/JellymcFFI`.
- `App/Bridge`: the iPhone app's Swift types over the Rust core, under the names the screens use, plus the Keychain, background download and AVPlayer bridges. The iPhone target leaves out the `App/Core` files these replace.
- `UITests`: a simulator tour of the iPhone app against `tools/testserver`.

State has snapshot getters and change subscriptions. The GTK main loop and Swift callbacks listen; nothing heavy runs on the UI thread.

## Rust port rules

1. **Same behaviour.** Port each Swift file faithfully with its tests. All 79 `CoreTests` and 5 `LiveServerTests` against `tools/testserver` have Rust counterparts, plus tests where Swift had none.
2. **Same data on disk.** Read the existing Jellyfin PascalCase and Swift-default JSON encodings exactly, including dates. Preserve the existing application support, cache, configuration, download, outbox and Keychain locations on both platforms. Test stores with synthetic fixtures.
3. **No UI types in core.** Platform services are traits with one implementation per platform.
4. **Core cross-compiles to iOS.** Use rustls and keep Linux-only crates outside `jellymc-mpv` and the Linux app.
5. **Public repo.** No personal names, private hosts, IPs or tokens. Use the documented example addresses and the test server; use invented library titles in fixtures, tests and commit messages.
6. **Faster and lighter.** Measure the Swift baseline on the same machine, then match or beat cold start, first LAN direct-play frame, 60 fps image grids, idle CPU and RSS.
