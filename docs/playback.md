# Playback

Playback is the product. This doc covers the path from "tap Play" to "the server knows where playback stopped": AVPlayer on iOS, libmpv on Linux. Endpoint names were checked against the 12.2 OpenAPI spec.

## End-to-end flow

```mermaid
sequenceDiagram
  participant UI as Player UI
  participant P as PlaybackSession (Core)
  participant S as Jellyfin server
  participant E as Engine (AVPlayer / mpv)

  UI->>P: play(item, start?, audioIdx?, subIdx?)
  P->>S: POST /Items/{id}/PlaybackInfo {DeviceProfile, MaxStreamingBitrate, StartTimeTicks, indices}
  S-->>P: MediaSources[] {SupportsDirectPlay/DirectStream/Transcoding, TranscodingUrl}, PlaySessionId
  P->>P: choose source + method, build URL (+ApiKey), list external subs
  P->>E: open(url, start, subtitle sidecars)
  P->>S: POST /Sessions/Playing (PlayMethod, PlaySessionId, indices)
  loop every 10 s and on pause/seek/track change
    P->>S: POST /Sessions/Playing/Progress
  end
  P->>S: GET /MediaSegments/{id} (if HasSegments)
  UI->>P: stop / ended
  P->>S: POST /Sessions/Playing/Stopped (final PositionTicks)
```

## Engine interface

```rust
pub trait PlayerEngine: Send + Sync {
    fn kind(&self) -> PlayerKind; // AVPlayer or mpv: which device profile the server gets
    fn load(&self, plan: &PlaybackPlan);
    fn play(&self);
    fn pause(&self);
    fn seek(&self, seconds: f64);
    fn set_rate(&self, rate: f64);
    fn select_audio(&self, stream_index: i64, plan: &PlaybackPlan) -> bool;
    fn select_subtitle(&self, stream_index: Option<i64>, plan: &PlaybackPlan) -> bool;
    fn stop(&self);
}
```

The engine reports position, pause, buffering, the end and failures back as `PlayerEvent`s; `select_audio` and `select_subtitle` answer false when the engine cannot switch inside the file, and the session asks the server for a new stream instead.

- **`AVPlayerEngine` (iOS):** `AVPlayer` in an `AVPlayerViewController`, reached through the `PlayerBridge` callback. PiP, AirPlay and Now Playing come from AVKit.
- **`Mpv` (Linux, `jellymc-mpv`):** libmpv, rendered into a `GtkGLArea`. Later, an **HDR window mode** where mpv opens its own Wayland window with `vo=gpu-next` and `target-colorspace-hint=yes`, for real HDR on Plasma.

## How each platform plays an item

**Linux (mpv)** declares nearly everything as direct-playable, so the server sends the original file, and mpv handles the codec, subtitles and fonts.

**iOS (AVPlayer)** declares what AVPlayer really plays. The server then chooses:

1. **Direct play:** MP4/MOV/M4V with H.264/HEVC (AV1 on hardware that decodes it) and AAC/AC-3/E-AC-3/ALAC/FLAC/MP3.
2. **Direct stream:** the server remuxes MKV to HLS fMP4 and may transcode only the audio (TrueHD/DTS → E-AC-3). This is cheap, and keeps Dolby Vision/HDR10, PiP and AirPlay.
3. **Transcode:** only when the video itself can't be played, or when subtitles must be burned in (PGS, VobSub, or styled ASS when "keep ASS styling" is on).

Text subtitles come beside the video as the server's WebVTT, drawn by the app. When the server has a GPU, transcodes are cheap, but direct stream is preferred so the original video reaches the phone.

An mpv engine for iOS (MPVKit) is a later milestone, for direct play of MKV with styled ASS on the phone.

## Device profiles

| | mpv (Linux) | AVPlayer (iOS) |
|---|---|---|
| Containers | mkv, mp4, m4v, mov, webm, ts, m2ts, avi, mpegts, ogg, flv, wmv/asf, … | mp4, m4v, mov; HLS (fMP4/TS) |
| Video | h264, hevc, vp9, av1, mpeg2video, vc1, mpeg4, vp8 (VA-API for h264/hevc/vp9/av1 on Arrow Lake) | h264, hevc; DV profiles 5/8 through HLS fMP4 |
| Audio | everything (decoded) | aac, ac3, eac3, alac, flac, mp3; TrueHD/DTS → server audio transcode |
| Subtitles | all: Embed/External | srt, vtt, (plain ass) → External, drawn by the app; pgssub/dvdsub/styled ass → Encode |
| Transcoding target | HLS fMP4 HEVC/AAC (rarely used) | HLS fMP4: HEVC (current Apple devices decode it in hardware), else H.264; AAC or E-AC-3 |

- **CodecProfiles** carry conditions on `VideoBitDepth`, `VideoRangeType`, `Width`/`Height` and `AudioChannels`.
- **mpv declares every HDR range type**, because it tone-maps for free. That keeps the server from spending GPU on server-side tone-mapping.
- **Settings feed into the profile:** max resolution, max bitrate (separately for LAN, remote and cellular), force transcode, and "keep ASS styling".
- **The profile builders are in the Rust core** (`profiles`), with tests that run on Linux.

## Source and URLs

- **Direct play:** `/Videos/{id}/stream?static=true&MediaSourceId=…&PlaySessionId=…&ApiKey=…`.
- **Direct stream / transcode:** the server's `TranscodingUrl`. Append `ApiKey` if it's missing. Never hand-build HLS URLs; those routes aren't in the published spec.
- **Versions:** an item can have several `MediaSources` (4K and 1080p). The user picks one, and the choice is remembered per series.

## Subtitles

- **mpv:** all formats. Embedded MKV fonts work with direct play. External subtitle streams come from `/Videos/{id}/{mediaSourceId}/Subtitles/{index}/Stream.{format}` and are added with `sub-add`.
- **AVPlayer:** text subtitles are the server's sidecar WebVTT (`Stream.vtt`), drawn by the app over the video; its HLS WebVTT is timed for MPEG-TS and lands 10 s late on fMP4. Anything image-based or styled gets burned in by the server, chosen in the profile. AVPlayer's automatic media selection is off, and the machine-generated subtitles of iOS 27 are never selected: only the app's subtitle menu decides what is shown.
- **Default track:** language rules per audio language (for example "Japanese audio → English subs; English audio → forced only"), then forced flags, then `DefaultSubtitleStreamIndex`.

## HDR and Dolby Vision

| Source | Linux mpv in-window | Linux mpv HDR window (later) | iOS AVPlayer |
|---|---|---|---|
| HDR10 / HDR10+ | Tone-map (libplacebo) | HDR passthrough on Plasma HDR | HDR (EDR) |
| HLG | Tone-map | HDR | HDR |
| DV profile 5 | Tone-map with DV reshaping | HDR | **Dolby Vision** (HLS fMP4 remux) |
| DV profile 7 | Base layer, tone-mapped | HDR10 base layer | HDR10 base layer through remux |
| DV profile 8.1 / 8.4 | Tone-map | HDR | **Dolby Vision** |

## Reporting

- **`POST /Sessions/Playing`** on start, with `ItemId`, `MediaSourceId`, `PlaySessionId`, `PlayMethod`, `AudioStreamIndex`, `SubtitleStreamIndex`, `PositionTicks` and `CanSeek`.
- **`POST /Sessions/Playing/Progress`** every 10 s, and immediately on pause, resume, seek and track change.
- **`POST /Sessions/Playing/Stopped`** with the final position. The server decides played vs resume from its own thresholds.
  - On iOS, also send it when the app goes to the background without PiP, or when the player closes.
- **`POST /Sessions/Playing/Ping`** during long pauses of transcodes.
- **Offline playback** writes progress to the outbox.

## Track switching and seeking

- **Direct play:** switch inside the engine (mpv `aid`/`sid`; AVPlayer `AVMediaSelectionGroup`).
- **Direct stream / transcode:** call `PlaybackInfo` again with the new indices at the current position, swap the source, and stop the old `PlaySessionId`.
- **Seeking in transcodes** restarts the encode server-side. Debounce scrubbing.

## Skip, chapters, trickplay, up next

- **Media segments:** `GET /MediaSegments/{itemId}` returns Intro, Outro, Recap, Preview and Commercial ranges.
  - Each type can be set to Ask (show a Skip button), Auto-skip, or Ignore.
  - Defaults: Intro/Recap/Preview = Ask, Commercial = Auto-skip, Outro = start "Up next".
- **Up next:** begins at the Outro segment, or 30 s before the end if there's none. A 10 s countdown shows the next episode from `/Shows/NextUp`.
- **Chapters:** shown as a chapter list. mpv also gets the chapters natively.
- **Trickplay:** `item.Trickplay[mediaSourceId][width]` gives `{TileWidth, TileHeight, Interval, ThumbnailCount}`. The tile image index is `floor(t / Interval / (TileWidth × TileHeight))`, fetched from `/Videos/{id}/Trickplay/{width}/{index}.jpg`.

## Fallback chain

1. The engine fails. Retry with `PlaybackInfo` set to `EnableDirectPlay=false`, forcing a remux or transcode.
2. Still failing: transcode H.264 SDR + AAC stereo at a lower bitrate.
3. Then show the error with the reason, a log excerpt, and "send logs to server".

The **stats overlay** (Diagnostics) shows the play method, `TranscodeReasons` (from the `TranscodingUrl`), codecs, resolution and bitrate.

## Testing playback

- **Core tests (Linux and CI):** profile builders, the source and method decision, URL building, ticks conversion, segment lookup, the trickplay tile maths, and DTO decoding from recorded 12.2 responses.
- **Test server** (`tools/testserver`) holds FFmpeg-generated media:
  - H.264/AAC MP4 with sidecar SRT
  - HEVC 10-bit MKV with styled ASS and chapters
  - an AC-3 5.1 MKV with PGS-like (dvdsub) subtitles
  - a three-episode series

  Each fixture is played on Linux, and on the iPhone for each play method.

## Glossary

- **Direct play:** the client plays the original file as-is.
- **Direct stream:** the server remuxes into another container (for example MKV → HLS fMP4) or transcodes only the audio. The video isn't re-encoded, so it's cheap for the server.
- **Transcode:** the server re-encodes the video. This is expensive and lowers quality, so we avoid it.
- **Device profile:** the capability description the client sends to the server, which the server uses to choose among the three modes above.
- **Ticks:** Jellyfin's time unit. 1 tick = 100 ns, so 10,000,000 ticks = 1 s.
- **Media segments:** server-side ranges marking intros, outros, recaps, previews and commercials. They power the skip buttons.
- **Trickplay:** thumbnail tiles shown while scrubbing.
- **Sideloading:** installing a self-signed app outside the App Store. Here that's `xtool install` with a free Apple ID, re-run weekly.
