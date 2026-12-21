import AVFoundation
import Observation

@MainActor
@Observable
final class AVPlayerEngine: PlayerEngine {
    let kind: PlayerKind = .avPlayer
    @ObservationIgnored var onEvent: (@MainActor (PlayerEvent) -> Void)?
    @ObservationIgnored let player = AVPlayer()

    private(set) var caption: String?

    @ObservationIgnored private var plan: PlaybackPlan?
    @ObservationIgnored private var captions: Captions?
    @ObservationIgnored private var captionTask: Task<Void, Never>?
    @ObservationIgnored private var pendingStart: Double?
    @ObservationIgnored private var legibleStream: MediaStream?
    @ObservationIgnored private var legibleApplied = false
    @ObservationIgnored private var timeObserver: Any?
    @ObservationIgnored private var endObserver: NSObjectProtocol?
    @ObservationIgnored private var pollTask: Task<Void, Never>?
    @ObservationIgnored private var lastStatus: AVPlayer.TimeControlStatus?
    @ObservationIgnored private var reportedFailure = false
    @ObservationIgnored private var hasPlayed = false
    @ObservationIgnored private var stalledSince: Date?

    init() {
        player.allowsExternalPlayback = true
        player.automaticallyWaitsToMinimizeStalling = true
        player.appliesMediaSelectionCriteriaAutomatically = false
        timeObserver = player.addPeriodicTimeObserver(forInterval: CMTime(value: 1, timescale: 4), queue: .main) { [weak self] time in
            MainActor.assumeIsolated { self?.tick(time) }
        }
        pollTask = Task { @MainActor [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .milliseconds(250))
                self?.poll()
            }
        }
    }

    func load(_ plan: PlaybackPlan) {
        self.plan = plan
        captions = nil
        caption = nil
        captionTask?.cancel()
        reportedFailure = false
        lastStatus = nil
        hasPlayed = false
        stalledSince = nil

        var options: [String: Any] = [:]
        if !plan.httpHeaders.isEmpty {
            // Not public API, but the only way to give AVURLAsset headers; the app is
            // sideloaded, and the ApiKey in the URL covers authorization anyway.
            options["AVURLAssetHTTPHeaderFieldsKey"] = plan.httpHeaders
        }
        let asset = AVURLAsset(url: plan.url, options: options)
        let item = AVPlayerItem(asset: asset)
        item.preferredForwardBufferDuration = 30
        pendingStart = plan.startSeconds > 1 ? plan.startSeconds : nil
        legibleStream = nil
        legibleApplied = false

        if let index = plan.subtitleIndex {
            if let sidecar = plan.externalSubtitles.first(where: { $0.streamIndex == index }) {
                loadCaptions(sidecar)
            } else {
                legibleStream = plan.subtitleStreams.first { $0.index == index }
            }
        }

        if let endObserver { NotificationCenter.default.removeObserver(endObserver) }
        endObserver = NotificationCenter.default.addObserver(forName: AVPlayerItem.didPlayToEndTimeNotification, object: item, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.onEvent?(.ended) }
        }
        player.replaceCurrentItem(with: item)
        player.play()
    }

    func play() { player.play() }
    func pause() { player.pause() }

    func seek(to seconds: Double) {
        player.seek(to: CMTime(seconds: seconds, preferredTimescale: 600), toleranceBefore: .zero, toleranceAfter: CMTime(value: 1, timescale: 2))
        updateCaption(seconds)
    }

    func setRate(_ rate: Double) {
        player.defaultRate = Float(rate)
        if player.timeControlStatus != .paused { player.rate = Float(rate) }
    }

    func selectAudio(_ streamIndex: Int, in plan: PlaybackPlan) -> Bool { false }

    func selectSubtitle(_ streamIndex: Int?, in plan: PlaybackPlan) -> Bool {
        guard let streamIndex else {
            captions = nil
            caption = nil
            showLegible(nil)
            return true
        }
        if let sidecar = plan.externalSubtitles.first(where: { $0.streamIndex == streamIndex }) {
            showLegible(nil)
            loadCaptions(sidecar)
            return true
        }
        // Burnt in, or not in this stream's manifest: the server makes a new stream.
        return false
    }

    func stop() {
        player.pause()
        player.replaceCurrentItem(with: nil)
        plan = nil
        captions = nil
        caption = nil
        captionTask?.cancel()
    }

    func shutdown() {
        stop()
        pollTask?.cancel()
        if let timeObserver { player.removeTimeObserver(timeObserver) }
        timeObserver = nil
        if let endObserver { NotificationCenter.default.removeObserver(endObserver) }
        endObserver = nil
    }

    private func tick(_ time: CMTime) {
        guard plan != nil, pendingStart == nil else { return }
        let seconds = time.seconds
        guard seconds.isFinite else { return }
        let duration = player.currentItem?.duration.seconds
        onEvent?(.position(seconds, duration: duration.flatMap { $0.isFinite ? $0 : nil }))
        updateCaption(seconds)
    }

    private func poll() {
        guard plan != nil, let item = player.currentItem else { return }
        switch item.status {
        case .failed:
            if !reportedFailure {
                reportedFailure = true
                let details = Self.failureDetails(item)
                Task { await Diagnostics.shared.record("player", "failed: \(details)") }
                onEvent?(.failed(item.error?.localizedDescription ?? "AVPlayer could not play this"))
            }
            return
        case .readyToPlay:
            if let start = pendingStart {
                pendingStart = nil
                seek(to: start)
            }
            applyLegible()
        default:
            break
        }
        let status = player.timeControlStatus
        guard status != lastStatus else { return }
        lastStatus = status
        noteStall(status)
        switch status {
        case .paused:
            onEvent?(.paused(true))
        case .playing:
            onEvent?(.buffering(false))
            onEvent?(.paused(false))
        case .waitingToPlayAtSpecifiedRate:
            onEvent?(.buffering(true))
        @unknown default:
            break
        }
    }

    private func noteStall(_ status: AVPlayer.TimeControlStatus) {
        let at = Ticks.clock(player.currentTime().seconds.isFinite ? player.currentTime().seconds : 0)
        switch status {
        case .playing:
            if let since = stalledSince {
                let waited = String(format: "%.1f", Date().timeIntervalSince(since))
                Task { await Diagnostics.shared.record("player", "playing again at \(at) after \(waited) s") }
            }
            stalledSince = nil
            hasPlayed = true
        case .waitingToPlayAtSpecifiedRate where hasPlayed && stalledSince == nil:
            stalledSince = Date()
            let reason = player.reasonForWaitingToPlay?.rawValue ?? "unknown"
            Task { await Diagnostics.shared.record("player", "stalled at \(at) (\(reason))") }
        case .paused:
            stalledSince = nil
        default:
            break
        }
    }

    private static func failureDetails(_ item: AVPlayerItem) -> String {
        var parts: [String] = []
        if let error = item.error as NSError? {
            parts.append("\(error.localizedDescription) (\(error.domain) \(error.code))")
            if let underlying = error.userInfo[NSUnderlyingErrorKey] as? NSError {
                parts.append("underlying \(underlying.domain) \(underlying.code): \(underlying.localizedDescription)")
            }
        }
        if let event = item.errorLog()?.events.last {
            parts.append("stream error \(event.errorStatusCode) \(event.errorDomain) \(event.errorComment ?? "") at \(event.uri ?? "?")")
        }
        return parts.isEmpty ? "no error given" : parts.joined(separator: "; ")
    }

    private func loadCaptions(_ sidecar: ExternalSubtitle) {
        captionTask?.cancel()
        let url = sidecar.webVTTURL
        let label = "subtitle #\(sidecar.streamIndex) \(sidecar.language ?? "und")"
        captionTask = Task {
            let data: Data
            do {
                data = try await URLSession.shared.data(from: url).0
            } catch {
                if !Task.isCancelled { await Diagnostics.shared.record("player", "\(label) did not load: \(error.localizedDescription)") }
                return
            }
            guard !Task.isCancelled else { return }
            let parsed = Captions(parsing: String(decoding: data, as: UTF8.self))
            self.captions = parsed
            self.updateCaption(self.player.currentTime().seconds)
            let first = parsed.cues.first.map { Ticks.clock($0.start) } ?? "none"
            await Diagnostics.shared.record("player", "\(label): \(parsed.cues.count) lines, the first at \(first)")
        }
    }

    private func updateCaption(_ seconds: Double) {
        let text = captions?.text(at: seconds)
        if text != caption { caption = text }
    }

    private func showLegible(_ stream: MediaStream?) {
        legibleStream = stream
        legibleApplied = false
        applyLegible()
    }

    private func applyLegible() {
        guard !legibleApplied, let item = player.currentItem, item.status == .readyToPlay else { return }
        legibleApplied = true
        guard let group = item.asset.mediaSelectionGroup(forMediaCharacteristic: .legible) else { return }
        let options = group.options
        let described = options.map {
            SubtitleOption(language: $0.locale?.language.languageCode?.identifier, isMachineGenerated: Self.isMachineGenerated($0))
        }
        let choice = SubtitleChoice.index(for: legibleStream, among: described)
        item.select(choice.map { options[$0] }, in: group)
        let line = "AVPlayer subtitle: \(choice.map { options[$0].displayName } ?? "none") of \(options.count), "
            + "\(described.filter(\.isMachineGenerated).count) generated left off"
        Task { await Diagnostics.shared.record("player", line) }
    }

    private static func isMachineGenerated(_ option: AVMediaSelectionOption) -> Bool {
        guard #available(iOS 26.0, *) else { return false }
        return option.hasMediaCharacteristic(.machineGenerated)
    }
}
