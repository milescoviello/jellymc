# AGENTS.md

**Reread this file often and never drop a rule from it.** This repository is public: write everything (code,
comments, docs, commits, issues, PRs) as neutral project text for any reader. No personal names, private hosts or
IPs (tests and examples use 192.168.1.20, `example.com` names or the local test server), tokens, local setup
details, or "you" addressed to a maintainer.

jellymc is a Jellyfin client for iPhone/iPad (SwiftUI, AVPlayer) and Linux (GTK 4, libadwaita, libmpv) sharing one
Swift core. See [README.md](README.md) and [docs/](docs/).

## Check before every push

`tools/swiftw test` on Linux (the shared core, against recorded server responses) must pass, and `tools/swiftw build`
must build the Linux app with no new warnings. The iOS app is compiled by CI on pushes to `main` and `MM`.

## Rules

- Logic lives in the shared core (`App/Core`) and is tested on Linux; views stay thin, because the iOS UI is only
  verified on a device.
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
