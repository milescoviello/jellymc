import Foundation
import Observation

enum PlayerEvent: Sendable, Equatable {
    case position(Double, duration: Double?)
    case paused(Bool)
    case buffering(Bool)
    case ended
    case failed(String)

    var core: EngineEvent {
        switch self {
        case let .position(seconds, duration): return .position(seconds: seconds, duration: duration)
        case let .paused(paused): return .paused(paused: paused)
        case let .buffering(buffering): return .buffering(buffering: buffering)
        case .ended: return .ended
        case let .failed(message): return .failed(message: message)
        }
    }
}

@MainActor
protocol PlayerEngine: AnyObject {
    var kind: PlayerKind { get }
    var onEvent: (@MainActor (PlayerEvent) -> Void)? { get set }
    func load(_ plan: PlaybackPlan)
    func play()
    func pause()
    func seek(to seconds: Double)
    func setRate(_ rate: Double)
    func selectAudio(_ streamIndex: Int, in plan: PlaybackPlan) -> Bool
    func selectSubtitle(_ streamIndex: Int?, in plan: PlaybackPlan) -> Bool
    func stop()
}

enum SegmentAction: String, Codable, Sendable, CaseIterable {
    case ask, skip, ignore

    var title: String {
        switch self {
        case .ask: return "Show Skip Button"
        case .skip: return "Skip Automatically"
        case .ignore: return "Do Nothing"
        }
    }
}

enum PlayMethod: String, Codable, Sendable {
    case directPlay = "DirectPlay"
    case directStream = "DirectStream"
    case transcode = "Transcode"

    var title: String {
        switch self {
        case .directPlay: return "Direct Play"
        case .directStream: return "Direct Stream"
        case .transcode: return "Transcode"
        }
    }
}

struct ExternalSubtitle: Codable, Sendable, Equatable {
    var streamIndex: Int
    var url: URL
    var title: String
    var language: String?
    var codec: String?

    var webVTTURL: URL {
        webVttUrl(subtitleJson: Core.encode(self)).flatMap(URL.init(string:)) ?? url
    }
}

struct PlaybackPlan: Codable, Sendable, Equatable {
    var itemId: String
    var source: MediaSource
    var playSessionId: String?
    var method: PlayMethod
    var url: URL
    var startSeconds: Double
    var audioIndex: Int?
    var subtitleIndex: Int?
    var externalSubtitles: [ExternalSubtitle]
    var transcodeReasons: [String]
    var httpHeaders: [String: String]

    var audioStreams: [MediaStream] { source.audioStreams }
    var subtitleStreams: [MediaStream] { source.subtitleStreams }
}

struct TrickplayFrame: Codable, Sendable, Equatable {
    var tileIndex: Int
    var x: Int
    var y: Int
    var width: Int
    var height: Int
}

struct TrickplayPreview: Codable, Sendable, Equatable {
    var tile: URL
    var frame: TrickplayFrame
}

private final class EngineRelay: PlayerBridge {
    private nonisolated(unsafe) weak var engine: PlayerEngine?

    @MainActor
    init(_ engine: PlayerEngine) {
        self.engine = engine
    }

    private func onEngine(_ work: @escaping @MainActor @Sendable (PlayerEngine) -> Void) {
        if Thread.isMainThread {
            MainActor.assumeIsolated { if let engine { work(engine) } }
        } else {
            DispatchQueue.main.async { [self] in
                MainActor.assumeIsolated { if let engine { work(engine) } }
            }
        }
    }

    private static func plan(_ json: String) -> PlaybackPlan? {
        Core.decode(PlaybackPlan.self, json)
    }

    func load(planJson: String) {
        guard let plan = Self.plan(planJson) else { return }
        onEngine { $0.load(plan) }
    }

    func play() {
        onEngine { $0.play() }
    }

    func pause() {
        onEngine { $0.pause() }
    }

    func seek(seconds: Double) {
        onEngine { $0.seek(to: seconds) }
    }

    func setRate(rate: Double) {
        onEngine { $0.setRate(rate) }
    }

    func selectAudio(streamIndex: Int64, planJson: String) -> Bool {
        guard let plan = Self.plan(planJson) else { return false }
        return onMain { [self] in engine?.selectAudio(Int(streamIndex), in: plan) ?? false }
    }

    func selectSubtitle(streamIndex: Int64?, planJson: String) -> Bool {
        guard let plan = Self.plan(planJson) else { return false }
        return onMain { [self] in engine?.selectSubtitle(streamIndex.map(Int.init), in: plan) ?? false }
    }

    func stop() {
        onEngine { $0.stop() }
    }
}

private final class SessionRelay: SessionHooks {
    private let next: @MainActor @Sendable (BaseItem, PlaybackSession.Continuation) -> Void
    private let done: @MainActor @Sendable () -> Void

    init(next: @escaping @MainActor @Sendable (BaseItem, PlaybackSession.Continuation) -> Void, done: @escaping @MainActor @Sendable () -> Void) {
        self.next = next
        self.done = done
    }

    func playNext(itemJson: String, continuingJson: String) {
        guard let item = Core.decode(BaseItem.self, itemJson) else { return }
        let continuing = Core.decode(PlaybackSession.Continuation.self, continuingJson) ?? .init()
        DispatchQueue.main.async { [next] in MainActor.assumeIsolated { next(item, continuing) } }
    }

    func finished() {
        DispatchQueue.main.async { [done] in MainActor.assumeIsolated { done() } }
    }
}

@MainActor
@Observable
final class PlaybackSession {
    struct Continuation: Codable, Sendable, Equatable {
        var queue: [BaseItem] = []
    }

    private struct Chapter: Decodable, Equatable {
        var start: Double
        var name: String
    }

    private struct Details: Decodable {
        var plan: PlaybackPlan?
        var error: String?
        var segments: [MediaSegment]
        var skippable: MediaSegment?
        var next: BaseItem?
        var maxBitrate: Int
        var chapters: [Chapter]
    }

    let item: BaseItem
    private(set) var plan: PlaybackPlan?
    private(set) var position: Double = 0
    private(set) var duration: Double = 0
    private(set) var isPaused = false
    private(set) var isBuffering = true
    private(set) var error: String?
    private(set) var segments: [MediaSegment] = []
    private(set) var skippable: MediaSegment?
    private(set) var next: BaseItem?
    private(set) var countdown: Int?
    private(set) var hasEnded = false
    private(set) var maxBitrate: Int
    private(set) var currentChapter: Int?
    private(set) var countdownStart: Double?
    private var chapterMarks: [Chapter] = []
    @ObservationIgnored var onPlayNext: (@MainActor (BaseItem, Continuation) -> Void)?
    @ObservationIgnored var onFinished: (@MainActor () -> Void)?
    @ObservationIgnored private var core: CoreSession?
    @ObservationIgnored private var subscription: Subscription?
    @ObservationIgnored private var stopped = false
    @ObservationIgnored private var detailsKey: UInt64?
    @ObservationIgnored private let engine: PlayerEngine

    private(set) static weak var current: PlaybackSession?

    init(
        item: BaseItem,
        engine: PlayerEngine,
        preferences: PlaybackPreferences,
        sleepTimer: SleepTimer,
        continuing: Continuation = Continuation()
    ) {
        self.item = item
        self.engine = engine
        maxBitrate = preferences.maxBitrate
        duration = item.runtime ?? 0
        let hooks = SessionRelay(
            next: { [weak self] item, continuing in self?.onPlayNext?(item, continuing) },
            done: { [weak self] in self?.onFinished?() }
        )
        core = try? Core.app.session(
            itemJson: Core.encode(item),
            preferencesJson: Core.encodeSwift(preferences),
            continuingJson: Core.encode(continuing),
            player: EngineRelay(engine),
            hooks: hooks,
            sleepTimer: sleepTimer.core
        )
        engine.onEvent = { [weak self] event in self?.core?.handle(event: event.core) }
        refresh()
        subscription = core?.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let core else { return }
        let progress = core.progress()
        if position != progress.position { position = progress.position }
        if duration != progress.duration { duration = progress.duration }
        if isPaused != progress.isPaused { isPaused = progress.isPaused }
        if isBuffering != progress.isBuffering { isBuffering = progress.isBuffering }
        let counting = progress.countdown.map(Int.init)
        if countdown != counting { countdown = counting }
        if hasEnded != progress.hasEnded { hasEnded = progress.hasEnded }
        let chapter = progress.currentChapter.map(Int.init)
        if currentChapter != chapter { currentChapter = chapter }
        if countdownStart != progress.countdownStart { countdownStart = progress.countdownStart }
        if progress.details != detailsKey, let details = Core.decode(Details.self, core.detailsJson()) {
            detailsKey = progress.details
            if plan != details.plan { plan = details.plan }
            if error != details.error { error = details.error }
            if segments != details.segments { segments = details.segments }
            if skippable != details.skippable { skippable = details.skippable }
            if next != details.next { next = details.next }
            if maxBitrate != details.maxBitrate { maxBitrate = details.maxBitrate }
            if chapterMarks != details.chapters { chapterMarks = details.chapters }
        }
        if plan != nil, !stopped, Self.current !== self { Self.current = self }
    }

    var title: String { core?.title() ?? item.title }
    var subtitle: String? { core?.subtitle() }
    var logName: String { core?.logName() ?? item.title }

    func start(at start: Double? = nil, audioIndex: Int? = nil, subtitleIndex: Int? = nil, mediaSourceId: String? = nil, local: PlaybackPlan? = nil) async {
        struct Options: Encodable {
            var at: Double?
            var audioIndex: Int?
            var subtitleIndex: Int?
            var mediaSourceId: String?
            var local: PlaybackPlan?
        }
        let options = Options(at: start, audioIndex: audioIndex, subtitleIndex: subtitleIndex, mediaSourceId: mediaSourceId, local: local)
        try? await core?.start(optionsJson: Core.encode(options))
        refresh()
    }

    var chapters: [(start: Double, name: String)] {
        chapterMarks.map { (start: $0.start, name: $0.name) }
    }

    func skipChapter(forward: Bool) {
        core?.skipChapter(forward: forward)
        refresh()
    }

    func preview(at seconds: Double) -> TrickplayPreview? {
        core?.previewJson(seconds: seconds).flatMap { Core.decode(TrickplayPreview.self, $0) }
    }

    func togglePause() {
        core?.togglePause()
    }

    func setPaused(_ paused: Bool) {
        core?.setPaused(paused: paused)
    }

    func end() {
        core?.end()
        markStopped()
    }

    func seek(to seconds: Double) {
        core?.seek(seconds: seconds)
        refresh()
    }

    func skip(by seconds: Double) {
        core?.skip(seconds: seconds)
        refresh()
    }

    func skipSegment() {
        core?.skipSegment()
        refresh()
    }

    func dismissSkip() {
        core?.dismissSkip()
        refresh()
    }

    func setRate(_ rate: Double) {
        core?.setRate(rate: rate)
    }

    func selectAudio(_ streamIndex: Int) {
        core?.selectAudio(streamIndex: Int64(streamIndex))
        refresh()
    }

    func selectSubtitle(_ streamIndex: Int?) {
        core?.selectSubtitle(streamIndex: streamIndex.map(Int64.init))
        refresh()
    }

    func reload(audioIndex: Int?, subtitleIndex: Int?, forceTranscode: Bool = false) {
        core?.reload(audioIndex: audioIndex.map(Int64.init), subtitleIndex: subtitleIndex.map(Int64.init), forceTranscode: forceTranscode)
    }

    func setMaxBitrate(_ bits: Int) {
        core?.setMaxBitrate(bits: Int64(bits))
        refresh()
    }

    func retryWithTranscode() {
        core?.retryWithTranscode()
    }

    func playNext(_ item: BaseItem) {
        try? core?.playNext(itemJson: Core.encode(item))
        markStopped()
    }

    func cancelCountdown() {
        core?.cancelCountdown()
        refresh()
    }

    func stop() {
        core?.stop()
        markStopped()
    }

    private func markStopped() {
        stopped = true
        if Self.current === self { Self.current = nil }
        refresh()
    }

    nonisolated static func defaultAction(for kind: MediaSegment.Kind) -> SegmentAction {
        SegmentAction(rawValue: defaultSegmentAction(kind: kind.rawValue)) ?? .ask
    }
}
