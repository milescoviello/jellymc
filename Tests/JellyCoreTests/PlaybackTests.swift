import Foundation
import Testing

@testable import JellyCore

struct PlaybackPlanTests {
    private func stream(_ type: MediaStream.Kind, _ index: Int, codec: String, language: String? = nil, external: Bool = false, url: String? = nil) -> MediaStream {
        var stream = MediaStream(type: type, index: index)
        stream.codec = codec
        stream.language = language
        stream.isExternal = external
        if let url {
            stream.deliveryMethod = "External"
            stream.deliveryUrl = url
        }
        return stream
    }

    @Test func directPlayOpensTheStaticFileWithItsKey() throws {
        var source = MediaSource(id: "ms1")
        source.supportsDirectPlay = true
        source.eTag = "etag"
        source.mediaStreams = [stream(.video, 0, codec: "h264"), stream(.audio, 1, codec: "aac", language: "eng")]
        let plan = try PlaybackPlan.make(
            itemId: "item", response: PlaybackInfoResponse(mediaSources: [source], playSessionId: "ps"),
            startSeconds: 42, audioIndex: nil, subtitleIndex: nil, client: client
        )
        #expect(plan.method == .directPlay)
        let url = plan.url.absoluteString
        #expect(url.hasPrefix("http://jelly.lan:8096/Videos/item/stream?"))
        #expect(url.contains("static=true"))
        #expect(url.contains("mediaSourceId=ms1"))
        #expect(url.contains("playSessionId=ps"))
        #expect(url.contains("ApiKey=secret-token"))
        #expect(plan.audioIndex == 1)
        #expect(plan.subtitleIndex == nil)
    }

    @Test func aTranscodeUsesTheServersURLAndSaysWhy() throws {
        var source = MediaSource(id: "ms1")
        source.supportsDirectPlay = false
        source.supportsDirectStream = false
        source.transcodingUrl = "/videos/item/master.m3u8?DeviceId=d&MediaSourceId=ms1&TranscodeReasons=VideoCodecNotSupported,SubtitleCodecNotSupported"
        source.mediaStreams = [
            stream(.video, 0, codec: "hevc"), stream(.audio, 1, codec: "opus"),
            stream(.subtitle, 2, codec: "subrip", external: true, url: "/Videos/item/ms1/Subtitles/2/0/Stream.srt"),
        ]
        let plan = try PlaybackPlan.make(
            itemId: "item", response: PlaybackInfoResponse(mediaSources: [source], playSessionId: "ps"),
            startSeconds: 0, audioIndex: 1, subtitleIndex: 2, client: client
        )
        #expect(plan.method == .transcode)
        #expect(plan.url.absoluteString.contains("master.m3u8"))
        #expect(plan.url.absoluteString.contains("ApiKey=secret-token"))
        #expect(plan.transcodeReasons == ["VideoCodecNotSupported", "SubtitleCodecNotSupported"])
        #expect(plan.reasonSummary == "video codec, subtitle codec")
        #expect(plan.externalSubtitles.map(\.streamIndex) == [2])
        #expect(plan.externalSubtitles.first?.url.absoluteString.contains("ApiKey=secret-token") == true)
    }

    @Test func theLogSaysHowItPlaysAndWhereTheSubtitleComesFrom() throws {
        var source = MediaSource(id: "ms1")
        source.container = "mkv"
        source.supportsDirectPlay = false
        source.supportsDirectStream = true
        source.transcodingUrl = "/videos/item/master.m3u8?MediaSourceId=ms1&TranscodeReasons=ContainerNotSupported"
        source.transcodingContainer = "mp4"
        source.transcodingSubProtocol = "hls"
        var video = stream(.video, 0, codec: "hevc")
        video.width = 1920
        video.height = 1080
        source.mediaStreams = [
            video, stream(.audio, 1, codec: "aac", language: "jpn"),
            stream(.subtitle, 2, codec: "subrip", language: "eng", url: "/Videos/item/ms1/Subtitles/2/0/Stream.srt"),
        ]
        let plan = try PlaybackPlan.make(
            itemId: "item", response: PlaybackInfoResponse(mediaSources: [source], playSessionId: "ps"),
            startSeconds: 323, audioIndex: 1, subtitleIndex: 2, client: client
        )
        #expect(plan.logSummary == "Direct Stream, mkv as mp4 over hls, video hevc 1920x1080, audio #1 aac jpn, subtitle #2 subrip eng drawn by the app, from 5:23, because container")
    }

    @Test func aRemuxIsDirectStream() throws {
        var source = MediaSource(id: "ms1")
        source.supportsDirectPlay = false
        source.supportsDirectStream = true
        source.transcodingUrl = "/videos/item/master.m3u8?MediaSourceId=ms1"
        let plan = try PlaybackPlan.make(
            itemId: "item", response: PlaybackInfoResponse(mediaSources: [source], playSessionId: nil),
            startSeconds: 0, audioIndex: nil, subtitleIndex: nil, client: client
        )
        #expect(plan.method == .directStream)
    }

    @Test func aRefusalIsAnError() {
        #expect(throws: JellyfinError.self) {
            try PlaybackPlan.make(
                itemId: "item", response: PlaybackInfoResponse(mediaSources: [], playSessionId: nil, errorCode: "NotAllowed"),
                startSeconds: 0, audioIndex: nil, subtitleIndex: nil, client: client
            )
        }
    }
}

struct ProfileTests {
    @Test func avPlayerBurnsInWhatItCannotDraw() {
        let profile = DeviceProfiles.avPlayer(PlaybackPreferences())
        let methods = Dictionary(profile.subtitleProfiles.map { ($0.format, $0.method) }, uniquingKeysWith: { first, _ in first })
        // Beside the video, never in the HLS manifest: the server's WebVTT segments are
        // timed for MPEG-TS and land 10 s late on its fMP4 streams.
        #expect(methods["subrip"] == "External")
        #expect(!profile.subtitleProfiles.contains { $0.method == "Hls" })
        #expect(profile.transcodingProfiles.first?.enableSubtitlesInManifest == false)
        #expect(methods["ass"] == "Encode")
        #expect(methods["pgssub"] == "Encode")
        #expect(profile.directPlayProfiles.first?.container == "mp4,m4v,mov")
        #expect(profile.transcodingProfiles.first?.protocol == "hls")

        var flattened = PlaybackPreferences()
        flattened.keepASSStyling = false
        let plain = DeviceProfiles.avPlayer(flattened).subtitleProfiles.first { $0.format == "ass" }
        #expect(plain?.method == "External")
    }

    @Test func mpvPlaysEverythingAsItIs() {
        let profile = DeviceProfiles.mpv(PlaybackPreferences())
        let video = profile.directPlayProfiles.first { $0.type == "Video" }
        #expect(video?.container.contains("mkv") == true)
        #expect(video?.videoCodec == nil)
        #expect(profile.subtitleProfiles.contains { $0.format == "pgssub" && $0.method == "Embed" })
        #expect(profile.codecProfiles.isEmpty)
    }

    @Test func forcingATranscodeOffersNoDirectPlay() {
        var preferences = PlaybackPreferences()
        preferences.forceTranscode = true
        #expect(DeviceProfiles.mpv(preferences).directPlayProfiles.isEmpty)
        #expect(DeviceProfiles.avPlayer(preferences).directPlayProfiles.isEmpty)
    }

    @Test func encodesAsTheServerSpellsIt() throws {
        let json = try #require(String(data: JSONCoding.encoder().encode(DeviceProfiles.avPlayer(PlaybackPreferences())), encoding: .utf8))
        #expect(json.contains(#""DirectPlayProfiles""#))
        #expect(json.contains(#""Protocol":"hls""#))
        #expect(json.contains(#""MaxStreamingBitrate""#))
    }
}

struct TrickplayTests {
    @Test func findsTheTileAndTheCell() throws {
        let info = TrickplayInfo(width: 320, height: 180, tileWidth: 10, tileHeight: 10, thumbnailCount: 250, interval: 10_000)
        let first = try #require(TrickplayFrame(info: info, seconds: 0))
        #expect(first == TrickplayFrame(tileIndex: 0, x: 0, y: 0, width: 320, height: 180))
        let later = try #require(TrickplayFrame(info: info, seconds: 1230))
        #expect(later == TrickplayFrame(tileIndex: 1, x: 960, y: 360, width: 320, height: 180))
        let end = try #require(TrickplayFrame(info: info, seconds: 99_999))
        #expect(end.tileIndex == 2)
    }
}

struct CaptionsTests {
    @Test func readsWebVTTAndSRT() {
        let vtt = """
        WEBVTT

        1
        00:00:02.000 --> 00:00:06.000 line:90%
        <i>This is</i> a plain subtitle.

        00:01:10.500 --> 00:01:12.000
        {\\an8}Two
        lines
        """
        let captions = Captions(parsing: vtt)
        #expect(captions.cues.count == 2)
        #expect(captions.text(at: 1) == nil)
        #expect(captions.text(at: 3) == "This is a plain subtitle.")
        #expect(captions.text(at: 71) == "Two\nlines")

        let srt = "1\r\n00:00:02,000 --> 00:00:06,000\r\nComma decimals\r\n\r\n"
        #expect(Captions(parsing: srt).text(at: 2.5) == "Comma decimals")
    }

    @Test func timestamps() {
        #expect(Captions.seconds("01:02:03.456") == 3723.456)
        #expect(Captions.seconds("02:03.5") == 123.5)
        #expect(Captions.seconds("nonsense") == nil)
    }

    @Test func asksTheServerForWebVTT() {
        let subtitle = ExternalSubtitle(
            streamIndex: 0,
            url: URL(string: "http://jelly.lan:8096/Videos/x/y/Subtitles/0/0/Stream.subrip?ApiKey=k")!,
            title: "English", language: "eng", codec: "subrip"
        )
        #expect(subtitle.webVTTURL.absoluteString == "http://jelly.lan:8096/Videos/x/y/Subtitles/0/0/Stream.vtt?ApiKey=k")
    }
}

struct SubtitleChoiceTests {
    private let english = SubtitleOption(language: "en", isMachineGenerated: false)
    private let japanese = SubtitleOption(language: "ja", isMachineGenerated: false)
    private let generated = SubtitleOption(language: "en", isMachineGenerated: true)

    private func subtitle(_ language: String?) -> MediaStream {
        var stream = MediaStream(type: .subtitle, index: 3)
        stream.language = language
        return stream
    }

    @Test func matchesTheServersThreeLetterLanguage() {
        #expect(SubtitleChoice.index(for: subtitle("jpn"), among: [english, japanese]) == 1)
        #expect(SubtitleChoice.index(for: subtitle("eng"), among: [generated, english]) == 1)
    }

    @Test func neverPicksAGeneratedSubtitle() {
        #expect(SubtitleChoice.index(for: subtitle("eng"), among: [generated]) == nil)
        #expect(SubtitleChoice.index(for: subtitle("fra"), among: [generated, japanese]) == 1)
        #expect(SubtitleChoice.index(for: subtitle(nil), among: [generated, english]) == 1)
    }

    @Test func showsNothingWhenTheAppDrawsTheSubtitleOrNoneIsChosen() {
        #expect(SubtitleChoice.index(for: nil, among: [generated, english, japanese]) == nil)
    }
}

struct MP4Tests {
    private func serverHead() throws -> [UInt8] {
        let url = try #require(Bundle.module.url(forResource: "converted-hevc-head", withExtension: "mp4", subdirectory: "Fixtures"))
        return Array(try Data(contentsOf: url))
    }

    private func count(_ tag: String, in bytes: [UInt8]) -> Int {
        let needle = Array(tag.utf8)
        return (0 ... bytes.count - needle.count).filter { Array(bytes[$0 ..< $0 + 4]) == needle }.count
    }

    @Test func retagsTheServersHEVCForAVPlayer() throws {
        var bytes = try serverHead()
        #expect(count("hev1", in: bytes) == 1)
        let changed = MP4.retag(&bytes, in: 0 ..< bytes.count)
        #expect(changed.count == 1)
        #expect(count("hev1", in: bytes) == 0)
        #expect(count("hvc1", in: bytes) == 1)
        #expect(bytes.count == (try serverHead()).count)
    }

    @Test func fixesTheFileInPlaceOnce() throws {
        let file = FileManager.default.temporaryDirectory.appendingPathComponent("retag-\(UUID().uuidString).mp4")
        defer { try? FileManager.default.removeItem(at: file) }
        var data = Data(try serverHead())
        data.append(contentsOf: [0, 0, 0, 16] + Array("mdat".utf8) + [UInt8](repeating: 7, count: 8))
        try data.write(to: file)
        #expect(try MP4.retagHEVC(at: file) == 1)
        let fixed = Array(try Data(contentsOf: file))
        #expect(count("hvc1", in: fixed) == 1)
        #expect(fixed.count == data.count)
        #expect(Array(fixed.suffix(8)) == [UInt8](repeating: 7, count: 8))
        #expect(try MP4.retagHEVC(at: file) == 0)
    }

    @Test func leavesAnythingElseAlone() throws {
        let file = FileManager.default.temporaryDirectory.appendingPathComponent("retag-\(UUID().uuidString).mkv")
        defer { try? FileManager.default.removeItem(at: file) }
        let junk = Data([0x1a, 0x45, 0xdf, 0xa3] + [UInt8](repeating: 0xff, count: 60))
        try junk.write(to: file)
        #expect(try MP4.retagHEVC(at: file) == 0)
        #expect(try Data(contentsOf: file) == junk)
        var truncated = Array(try serverHead().prefix(200))
        #expect(MP4.retag(&truncated, in: 0 ..< truncated.count).isEmpty)
    }
}

struct PlayButtonTests {
    @Test func saysWhatItPlays() {
        var film = BaseItem(id: "f")
        film.type = .movie
        film.name = "Sintel"
        var collection = BaseItem(id: "c")
        collection.type = .boxSet
        #expect(Presentation.playLabel(for: film, on: collection) == "Play Sintel")
        #expect(Presentation.playLabel(for: film, on: film) == "Play")
        film.userData = UserItemData(playbackPositionTicks: Ticks.from(seconds: 90))
        #expect(Presentation.playLabel(for: film, on: film) == "Resume 1:30")
        var episode = BaseItem(id: "e")
        episode.type = .episode
        episode.parentIndexNumber = 1
        episode.indexNumber = 3
        var show = BaseItem(id: "s")
        show.type = .series
        #expect(Presentation.playLabel(for: episode, on: show) == "Play S1:E3")
    }
}

@MainActor
struct AutoplayTests {
    private final class CountingEngine: PlayerEngine {
        let kind = PlayerKind.mpv
        var onEvent: (@MainActor (PlayerEvent) -> Void)?
        var pauses = 0
        var plays = 0
        func load(_ plan: PlaybackPlan) {}
        func play() { plays += 1 }
        func pause() { pauses += 1 }
        func seek(to seconds: Double) {}
        func setRate(_ rate: Double) {}
        func selectAudio(_ streamIndex: Int, in plan: PlaybackPlan) -> Bool { true }
        func selectSubtitle(_ streamIndex: Int?, in plan: PlaybackPlan) -> Bool { true }
        func stop() {}
    }

    private let nowhere = JellyfinClient(
        baseURL: URL(string: "http://127.0.0.1:9")!,
        device: DeviceIdentity(deviceName: "Test", deviceId: "device-1", version: "0.1.0"),
        token: "t", userId: "u"
    )

    private func plan() -> PlaybackPlan {
        PlaybackPlan(
            itemId: "e", source: MediaSource(id: "ms"), playSessionId: nil, method: .directPlay,
            url: URL(fileURLWithPath: "/nonexistent/e.mkv"), startSeconds: 0, audioIndex: nil, subtitleIndex: nil,
            externalSubtitles: [], transcodeReasons: [], httpHeaders: [:]
        )
    }

    @Test func episodesThatPlayOnTheirOwnAreNeverPaused() async {
        var episode = BaseItem(id: "e")
        episode.type = .episode
        let engine = CountingEngine()
        let session = PlaybackSession(item: episode, client: nowhere, engine: engine, preferences: PlaybackPreferences())
        await session.start(at: 0, local: plan())
        for second in 1 ... 5 { engine.onEvent?(.position(Double(second), duration: 330)) }
        #expect(engine.pauses == 0)
        session.stop()
    }
}

@MainActor
struct QueueTests {
    private final class SilentEngine: PlayerEngine {
        let kind = PlayerKind.mpv
        var onEvent: (@MainActor (PlayerEvent) -> Void)?
        func load(_ plan: PlaybackPlan) {}
        func play() {}
        func pause() {}
        func seek(to seconds: Double) {}
        func setRate(_ rate: Double) {}
        func selectAudio(_ streamIndex: Int, in plan: PlaybackPlan) -> Bool { true }
        func selectSubtitle(_ streamIndex: Int?, in plan: PlaybackPlan) -> Bool { true }
        func stop() {}
    }

    @Test func aQueueIsWhatComesNextAndShrinks() async throws {
        let nowhere = JellyfinClient(
            baseURL: URL(string: "http://127.0.0.1:9")!,
            device: DeviceIdentity(deviceName: "Test", deviceId: "device-1", version: "0.1.0"),
            token: "t", userId: "u"
        )
        let queue = [BaseItem(id: "b"), BaseItem(id: "c")]
        let session = PlaybackSession(
            item: BaseItem(id: "a"), client: nowhere, engine: SilentEngine(), preferences: PlaybackPreferences(),
            continuing: .init(queue: queue)
        )
        let plan = PlaybackPlan(
            itemId: "a", source: MediaSource(id: "ms"), playSessionId: nil, method: .directPlay,
            url: URL(fileURLWithPath: "/nonexistent/a.mkv"), startSeconds: 0, audioIndex: nil, subtitleIndex: nil,
            externalSubtitles: [], transcodeReasons: [], httpHeaders: [:]
        )
        await session.start(at: 0, local: plan)
        for _ in 0 ..< 150 where session.next == nil {
            try await Task.sleep(nanoseconds: 20_000_000)
        }
        #expect(session.next?.id == "b")
        var handed: [(String, [String])] = []
        session.onPlayNext = { item, next in handed.append((item.id, next.queue.map(\.id))) }
        session.playNext(try #require(session.next))
        #expect(handed.first?.0 == "b")
        #expect(handed.first?.1 == ["c"])
    }

    @Test @MainActor func shuffleAndPlayAllFollowPlex() {
        let model = ItemModel(id: "c")
        var films: [BaseItem] = (1 ... 4).map { index in
            var film = BaseItem(id: "f\(index)")
            film.type = .movie
            return film
        }
        films[0].userData = UserItemData(played: true)
        #expect(Queues.after(films[1], in: films).map(\.id) == ["f3", "f4"])
        #expect(Queues.after(BaseItem(id: "elsewhere"), in: films).isEmpty)
        let shuffled = Queues.shuffle(films)
        #expect(Set(shuffled.map(\.id)) == Set(films.map(\.id)))
        _ = model
    }
}

@MainActor
struct SleepTimerTests {
    @Test func timesOutAndStopsAtTheEnd() async throws {
        let timer = SleepTimer()
        var fired = 0
        timer.onFire = { fired += 1 }
        let now = Date(timeIntervalSince1970: 1000)
        timer.set(.thirty, now: now)
        #expect(timer.deadline == now.addingTimeInterval(1800))
        #expect(!timer.itemEnded())
        timer.set(.endOfItem)
        #expect(timer.deadline == nil)
        #expect(timer.itemEnded())
        #expect(fired == 1)
        #expect(timer.choice == .off)
        #expect(!timer.itemEnded())
        timer.set(.fifteen)
        timer.set(.off)
        #expect(timer.deadline == nil)
        #expect(fired == 1)
    }
}

@MainActor
struct ChapterTests {
    private final class SeekingEngine: PlayerEngine {
        let kind = PlayerKind.mpv
        var onEvent: (@MainActor (PlayerEvent) -> Void)?
        var seeks: [Double] = []
        func load(_ plan: PlaybackPlan) {}
        func play() {}
        func pause() {}
        func seek(to seconds: Double) { seeks.append(seconds) }
        func setRate(_ rate: Double) {}
        func selectAudio(_ streamIndex: Int, in plan: PlaybackPlan) -> Bool { true }
        func selectSubtitle(_ streamIndex: Int?, in plan: PlaybackPlan) -> Bool { true }
        func stop() {}
    }

    @Test func nextAndPreviousLikeAPlayer() async throws {
        let nowhere = JellyfinClient(
            baseURL: URL(string: "http://127.0.0.1:9")!,
            device: DeviceIdentity(deviceName: "Test", deviceId: "device-1", version: "0.1.0"),
            token: "t", userId: "u"
        )
        var film = BaseItem(id: "f")
        film.runTimeTicks = Ticks.from(seconds: 600)
        film.trickplay = [:]
        film.chapters = [0, 100, 300].map { Chapter(startPositionTicks: Ticks.from(seconds: $0), name: "At \(Int($0))") }
        let engine = SeekingEngine()
        let session = PlaybackSession(item: film, client: nowhere, engine: engine, preferences: PlaybackPreferences())
        let plan = PlaybackPlan(
            itemId: "f", source: MediaSource(id: "ms"), playSessionId: nil, method: .directPlay,
            url: URL(fileURLWithPath: "/nonexistent/f.mkv"), startSeconds: 0, audioIndex: nil, subtitleIndex: nil,
            externalSubtitles: [], transcodeReasons: [], httpHeaders: [:]
        )
        await session.start(at: 0, local: plan)
        for _ in 0 ..< 150 where session.chapters.isEmpty {
            try await Task.sleep(nanoseconds: 20_000_000)
        }
        #expect(session.chapters.map(\.start) == [0, 100, 300])
        engine.onEvent?(.position(150, duration: 600))
        #expect(session.currentChapter == 1)
        session.skipChapter(forward: true)
        #expect(engine.seeks.last == 300)
        engine.onEvent?(.position(150, duration: 600))
        session.skipChapter(forward: false)
        #expect(engine.seeks.last == 100)
        engine.onEvent?(.position(101, duration: 600))
        session.skipChapter(forward: false)
        #expect(engine.seeks.last == 0)
    }
}
