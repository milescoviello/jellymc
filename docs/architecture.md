# Architecture

It's the Music app's layout, applied to Jellyfin: one Rust core, a SwiftUI app on iOS over that core, and a GTK 4 app on Linux written in Rust.

## Repository layout

```
rust/
  crates/jellymc-core/        the core: client, models, session, profiles, playback, realtime, stores, view state
  crates/jellymc-mpv/         libmpv through its render API, drawn into a GtkGLArea (Linux only)
  crates/jellymc-ffi/         UniFFI exports for Swift, and the callback traits Swift implements
  crates/uniffi-bindgen/      Swift bindings from the built library
  apps/jellymc-linux/         the GTK 4 + libadwaita app, binary `jellymc`
App/                          the iOS app (file-system synchronized group in Jellymc.xcodeproj)
  JellymcApp.swift
  Bridge/                     Swift types over the core, under the names the screens use; Keychain, downloads, AVPlayer
  Generated/JellymcFFI/       the generated bindings, committed
  Features/<Screen>/          SwiftUI screens
AppTests/, UITests/           unit tests and a simulator tour of the iPhone app
Linux/                        installer, updater, desktop file and icons
tools/ios-core/build.sh       the core for the simulator and the device, and the bindings
tools/testserver/             local Jellyfin + generated media
.github/workflows/            check.yml (Rust), ios.yml (IPA into the rolling `latest` release)
docs/
```

## Core

`rust/crates/jellymc-core` has no UI types and cross-compiles to iOS (rustls, no Linux-only crates).

| Module | What it does |
|---|---|
| `client`, `query` | The HTTP API: the `Authorization: MediaBrowser …` header, typed endpoints, stream and image URLs with `ApiKey=`. Never `X-Emby-Token`, `api_key` or `/emby` routes, which 12.0 rejects. |
| `models`, `json` | Lenient serde DTOs for the fields the apps use, PascalCase keys, .NET dates, ticks |
| `app` | The state hub: phases, sign-in, addresses tried in turn, offline retries, roaming settings, playlists, remote commands |
| `profiles`, `playback`, `session` | Device profiles for AVPlayer and mpv, `PlaybackInfo` negotiation, the session over a `PlayerEngine` (reporting, track switching, segments, up next, trickplay) |
| `home`, `browse`, `item`, `search`, `library`, `presentation`, `artwork` | View state for each screen and the wording both apps share |
| `downloads`, `outbox`, `mp4` | The download queue and `index.json`, the planner, positions not yet sent, the `hev1` → `hvc1` retag AVPlayer needs |
| `realtime`, `remote` | The server's WebSocket and the remote for other devices' playback |
| `lock`, `secrets`, `preferences`, `paths`, `device_info`, `diagnostics`, `response_cache`, `captions`, `sleep_timer` | The PIN, secrets, settings, file locations, the device id, the token-scrubbing log, the disk cache, sidecar subtitles, the sleep timer |

Rules:

- **Views hold no logic.** Anything worth testing lives in the core and is covered by `cargo test` on Linux, before CI ever runs.
- **State has snapshot getters and change subscriptions.** The GTK main loop and the Swift wrappers listen; nothing heavy runs on a UI thread.
- **Platform services are traits** (`SecretStore`, `Downloader`, `PlayerEngine`) with one implementation per platform: files, reqwest and mpv on Linux; the Keychain, a background `URLSession` and AVPlayer on iOS, through UniFFI callbacks.
- **The files on disk are the ones the Swift apps wrote**, read and written in the same JSON forms, so updating never loses a session, a download or a setting.

## Server session

- One server and one user in the UI. The model is keyed by server `Id` and user id, so more can be added later without a migration.
- **Several addresses per server** (LAN, remote domain, Tailscale). On each network change, try them in order with a short timeout and keep the first that answers.
- Login with username/password (`/Users/AuthenticateByName`). The token is stored in the Keychain, or on Linux in a file only the user can read (the keyring is not used: it opens a wallet prompt). The DeviceId is a random id generated once per install.

## Data

- **Cache:** JSON files per query key (`home`, `library/{id}/{sort}/{page}`, `item/{id}`) under Application Support or `$XDG_DATA_HOME/jellymc`. Screens render from the cache instantly, then refresh.
- **Roaming settings** use `/DisplayPreferences/jellymc?client=jellymc` with `CustomPrefs`: subtitle language rules, skip rules and so on.
- **Downloads** live in `downloads/<itemId>/` beside the cache: the file, its subtitles as WebVTT, a picture, and the item as it was. A downloaded item plays from disk, online or not.
- **Outbox:** where a downloaded item was left, kept every 10 s and on stop, sent on reconnect with `POST /UserItems/{id}/UserData`. Until it is sent it is newer than the server, so playback resumes from it and item pages show it.
- **Offline:** when no address answers, the app shows what it cached and tries again every 15 s, backing off to every five minutes.

## Playback

See [playback.md](playback.md).

- **iOS:** `AVPlayerViewController`, with our overlay for skip-segment and up-next buttons. PiP (`canStartPictureInPictureAutomaticallyFromInline`), AirPlay and Now Playing come from AVKit.
- **Linux:** `jellymc-mpv` drives libmpv through `mpv_render_context` (OpenGL) inside a `GtkGLArea`. mpv's update callback is posted to the GTK main loop and queues a render. Controls are GTK widgets in an overlay; keyboard shortcuts are mpv-like.

## Platform services

| Service | iOS / iPadOS | Linux (KDE Plasma, Wayland) |
|---|---|---|
| Media controls | MPNowPlayingInfoCenter + MPRemoteCommandCenter | MPRIS (Plasma applet, media keys, KDE Connect) |
| PiP | AVPlayerViewController (auto-PiP on leaving the app) | — (a later mini window) |
| AirPlay | AVRoutePickerView / AVPlayerViewController | — |
| Background | `audio` background mode | always running |
| Keep awake | `isIdleTimerDisabled` during video | `org.freedesktop.ScreenSaver` inhibit |
| Secrets | Keychain | A private file (0600) in ~/.local/share/jellymc |
| Network | `NWPathMonitor` | `GNetworkMonitor` |

## UI

- **iOS:** a `TabView` with Home, Library, Search and Settings, plus a `NavigationStack` per tab.
  - Detail pages for movies, series, seasons and episodes.
  - iPad gets wider grids and a `NavigationSplitView` for libraries.
  - The player is presented full screen.
- **Linux:** an `AdwApplicationWindow` with an `AdwNavigationSplitView`.
  - The sidebar holds Home, libraries, Search and Settings; the content is an `AdwNavigationView` of pages.
  - The player is a full-window overlay page with an mpv `GtkGLArea`.
- Both UIs read the same core view state, so screens behave the same and differ only in presentation.

## Performance budgets

- Cold start to a cached home screen: < 1 s on Linux, < 1.5 s on the iPhone.
- Grids at 60 fps (120 Hz ProMotion where possible), with images requested at cell size.
- Time to first frame for a direct-play file on LAN: < 1.5 s.
