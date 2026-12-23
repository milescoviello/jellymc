import Foundation
import Observation

struct DownloadRecord: Codable, Sendable, Identifiable, Equatable {
    enum State: Codable, Sendable, Equatable {
        case queued
        case downloading
        case done
        case failed(String)
    }

    enum Quality: Codable, Sendable, Equatable {
        case original
        case converted(bitrate: Int)

        var title: String {
            switch self {
            case .original: return "Original"
            case let .converted(bitrate): return "Converted, \(bitrate / 1_000_000) Mbps"
            }
        }
    }

    struct Subtitle: Codable, Sendable, Equatable {
        var streamIndex: Int
        var file: String
        var language: String?
        var title: String
    }

    var item: BaseItem
    var mediaSourceId: String
    var quality: Quality
    var state: State
    var progress: Double = 0
    var bytes: Int64?
    var file: String?
    var subtitles: [Subtitle] = []
    var art: String?
    var addedAt: Date

    var id: String { item.id }
    var isDone: Bool { state == .done }

    var title: String {
        guard item.type == .episode else { return item.title }
        return [item.seriesName, [item.episodeLabel, item.title].compactMap { $0 }.joined(separator: " ")]
            .compactMap { $0 }.joined(separator: " · ")
    }

    var status: String {
        let size = bytes.map { ByteCountFormatter.string(fromByteCount: $0, countStyle: .file) }
        switch state {
        case .queued: return "Waiting"
        case .downloading: return ["Downloading", "\(Int(progress * 100))%", size].compactMap { $0 }.joined(separator: " · ")
        case .done: return [quality.title, size].compactMap { $0 }.joined(separator: " · ")
        case let .failed(message): return "Failed: \(message)"
        }
    }
}

@MainActor
@Observable
final class DownloadStore {
    private(set) var records: [String: DownloadRecord] = [:]
    private(set) var all: [DownloadRecord] = []
    @ObservationIgnored private let core: DownloadsObject
    @ObservationIgnored private var subscription: Subscription?
    @ObservationIgnored let root: URL

    init(core: DownloadsObject) {
        self.core = core
        root = URL(fileURLWithPath: core.root(), isDirectory: true)
        refresh()
        subscription = core.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let found = Core.decode([DownloadRecord].self, core.recordsJson()) else { return }
        guard found != all else { return }
        all = found
        records = Dictionary(found.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
    }

    func record(for itemId: String) -> DownloadRecord? { records[itemId] }

    func download(_ item: BaseItem, quality: DownloadRecord.Quality) {
        try? core.download(itemJson: Core.encode(item), qualityJson: Core.encode(quality))
        refresh()
    }

    func download(_ item: BaseItem, for _: PlayerKind) async {
        try? await core.downloadForPlayer(itemJson: Core.encode(item))
        refresh()
    }

    func download(_ episodes: [BaseItem], for _: PlayerKind) async {
        try? await core.downloadAll(episodesJson: Core.encode(episodes))
        refresh()
    }

    func remove(_ itemId: String) {
        core.remove(itemId: itemId)
        refresh()
    }

    func retry(_ itemId: String) {
        core.retry(itemId: itemId)
        refresh()
    }

    func artURL(for record: DownloadRecord) -> URL? {
        record.art.map { root.appendingPathComponent($0) }
    }

    var totalBytes: Int64 { core.totalBytes() }

    func localPlan(for itemId: String, start: Double) -> PlaybackPlan? {
        Core.app.localPlanJson(itemId: itemId, start: start).flatMap { Core.decode(PlaybackPlan.self, $0) }
    }
}
