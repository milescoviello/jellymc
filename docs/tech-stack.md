# Tech stack

## Decision

**One Rust core shared by a SwiftUI app on iOS and a Rust GTK app on Linux. This is the same architecture as the Music app (`milescoviello/music`).**

| Layer | iPhone / iPad | Linux (KDE Plasma, Wayland) |
|---|---|---|
| UI | SwiftUI: the system's scrolling, swipe-back, tab bar and sheets, over thin Swift wrappers in `App/Bridge` | GTK 4 + libadwaita through gtk4-rs (`rust/apps/jellymc-linux`) |
| Core | `rust/crates/jellymc-core` through UniFFI (`jellymc-ffi`), linked as a static library | **The same crate**, linked directly |
| Video | **AVPlayer** (`AVPlayerViewController`): PiP, AirPlay, Dolby Vision/HDR, Now Playing, all from the system. The server remuxes to HLS (or transcodes) whatever AVPlayer can't open. | **libmpv** through its render API into a `GtkGLArea` (`jellymc-mpv`), with VA-API decoding. Every container, codec and subtitle format, including ASS with fonts. |
| Secrets | Keychain | A private file (0600) in ~/.local/share/jellymc |
| Media controls | MPNowPlayingInfoCenter / MPRemoteCommandCenter | MPRIS on D-Bus (Plasma's media applet, media keys, KDE Connect) |
| Network status | `NWPathMonitor` | GIO `GNetworkMonitor` |
| Keep awake | idle timer | `org.freedesktop.ScreenSaver` inhibit |

There are no third-party Swift packages on iOS. The core uses reqwest and tokio-tungstenite with rustls, so the same code builds for both.

## Why

- **It's a proven pattern.** The Music app moved to a Rust core with SwiftUI on the phone and gtk4-rs on Linux. jellymc follows the same layout, and pieces carry across.
- **One tested core.** `cargo test` runs the core's tests on Linux against recorded responses and a fake server, and the live tests against `tools/testserver`. CI only has to confirm that the iOS app compiles and links.
- **No Swift toolchain on Linux.** The Swift Linux build needed compatibility shims for libxml2 and libcurl and a hand-made GTK wrapper; gtk4-rs and libmpv bindings need neither.
- **Native iOS feel.** The system provides scrolling, swipe-back and the tab bar. `AVPlayerViewController` gives PiP (including auto-PiP when leaving the app), AirPlay, Dolby Vision on the OLED display, and the lock screen, with no plugin risk.
- **mpv on the desktop** handles everything in the library at full fidelity. That makes Linux the "plays everything directly" client, while the iPhone leans on the server for the long tail.

## Tradeoffs we accept

- **Two UIs.** The UI is written twice (SwiftUI and GTK); the core once. The UI layer is thin: screens over shared view state from the core.
- **iOS direct-play breadth is AVPlayer's.** MKV, styled ASS and PGS on the iPhone go through a server remux (cheap) or a transcode or burn-in. That uses the server's RTX 4070 Ti for NVENC. An mpv engine for iOS (MPVKit) is a later, optional milestone.
- **The iOS UI is verified on the device and in the simulator tour**, as with the Music app. Keep logic out of views so it lives in the core and gets tested on Linux.

## Rejected

| Option | Why not |
|---|---|
| Flutter (the previous plan) | One UI codebase, but a non-native iOS feel, plugin risk around media (media_kit, AVPlayer PiP plugins), and it ignores a native workflow already proven in the Music app |
| React Native / Expo | No Linux |
| Tauri / Electron | WebView codec limits on iOS; a web UI where the Music app deliberately has none |
| Qt/QML + MpvQt on Linux | Excellent on Plasma, but in C++/QML it can't share the core with the phone |

## Engines

| Engine | Where | Strengths | Weaknesses |
|---|---|---|---|
| **libmpv** (render API → `GtkGLArea`) | Linux | Widest format support; libass; PGS/VobSub; libplacebo tone-mapping; VA-API | HDR is tone-mapped in-window. Real HDR output needs mpv's own window (`vo=gpu-next`), which is a later item. |
| **AVPlayer** | iOS | PiP, AirPlay, DV/HDR10, Atmos (E-AC-3 JOC) to AirPods, Now Playing, best battery life | No MKV, no ASS/PGS rendering; needs server HLS for the rest |
| MPVKit (later, optional) | iOS | Direct play of anything | Swift glue plus a large binary; no PiP |

## Licensing

There are no constraints for a personal, sideloaded build. Code can be borrowed freely from the Music app and from GPL projects.
