import Foundation
import UIKit

enum Presentation {
    enum Unwatched: Equatable {
        case none
        case mark
        case count(Int)
    }

    static func metaLine(_ item: BaseItem, now: Date = Date(), episodeLabel: Bool = true) -> String {
        presentationMetaLine(itemJson: Core.encode(item), now: now.timeIntervalSince1970, episodeLabel: episodeLabel)
    }

    static func cardLines(_ item: BaseItem, style: CardStyle, onParent: Bool = false) -> (title: String, subtitle: String) {
        let lines = presentationCardLines(itemJson: Core.encode(item), styleName: style.rawValue, onParent: onParent)
        return (lines.first ?? "", lines.dropFirst().first ?? "")
    }

    static func plainText(_ html: String) -> String {
        presentationPlainText(html: html)
    }

    static func ratings(_ item: BaseItem) -> [String] {
        presentationRatings(itemJson: Core.encode(item))
    }

    static func credits(_ item: BaseItem) -> [(title: String, names: String)] {
        presentationCredits(itemJson: Core.encode(item)).map { (title: $0.title, names: $0.value) }
    }

    static func castAndCrew(_ item: BaseItem) -> [Person] {
        Core.decode([Person].self, presentationCastAndCrewJson(itemJson: Core.encode(item))) ?? []
    }

    static func unwatched(_ item: BaseItem) -> Unwatched {
        switch presentationUnwatched(itemJson: Core.encode(item)) {
        case .none: return .none
        case .mark: return .mark
        case let .count(count): return .count(Int(count))
        }
    }

    static func playLabel(for playable: BaseItem, on page: BaseItem) -> String {
        presentationPlayLabel(playableJson: Core.encode(playable), pageJson: Core.encode(page))
    }

    static func mediaRows(_ source: MediaSource) -> [(title: String, value: String)] {
        presentationMediaRows(sourceJson: Core.encode(source)).map { (title: $0.title, value: $0.value) }
    }

    static func clock(_ date: Date) -> String {
        presentationClockTime(secondsSince1970: date.timeIntervalSince1970)
    }
}

extension BaseItem {
    init(person: Person) {
        self = presentationPersonCard(personJson: Core.encode(person)).flatMap { Core.decode(BaseItem.self, $0) } ?? BaseItem(id: person.id)
    }
}

enum Artwork {
    private static func url(_ kind: String, _ item: BaseItem, _ client: JellyfinClient, _ width: Int) -> URL? {
        artworkUrl(kind: kind, itemJson: Core.encode(item), client: client.core, width: Int64(width)).flatMap(URL.init(string:))
    }

    static func primary(_ item: BaseItem, _ client: JellyfinClient, width: Int) -> URL? {
        url("primary", item, client, width)
    }

    static func poster(_ item: BaseItem, _ client: JellyfinClient, width: Int) -> URL? {
        url("poster", item, client, width)
    }

    static func landscape(_ item: BaseItem, _ client: JellyfinClient, width: Int) -> URL? {
        url("landscape", item, client, width)
    }

    static func backdrop(_ item: BaseItem, _ client: JellyfinClient, width: Int) -> URL? {
        url("backdrop", item, client, width)
    }

    static func logo(_ item: BaseItem, _ client: JellyfinClient, width: Int) -> URL? {
        url("logo", item, client, width)
    }

    static func readableLogo(_ item: BaseItem, _ client: JellyfinClient, width: Int) -> URL? {
        url("readableLogo", item, client, width)
    }
}

final class Captions: Sendable {
    private let core: CaptionsObject

    init(parsing source: String) {
        core = CaptionsObject.parsing(source: source)
    }

    var count: Int { Int(core.cueCount()) }

    var firstStart: Double? { core.firstStart() }

    func text(at time: Double) -> String? {
        core.textAt(time: time)
    }
}

actor Diagnostics {
    static let shared = Diagnostics()

    func persist(in directory: URL) {
        try? diagnosticsPersist(directory: directory.path)
    }

    func record(_ category: String, _ message: String) {
        diagnosticsRecord(category: category, message: message)
    }

    func text() -> String {
        diagnosticsText()
    }
}

@MainActor
final class LogUploader {
    static let shared = LogUploader()

    @discardableResult
    func send(reason: String, header: String, client _: JellyfinClient) async -> Bool {
        await Core.app.sendUnsentLog(reason: reason, header: header)
    }
}

enum DeviceInfo {
    @MainActor static var id: String { Core.app.deviceId() }

    @MainActor
    static var name: String { UIDevice.current.model }

    static var appVersion: String {
        (Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String) ?? "0.1.0"
    }

    static var build: String {
        let build = (Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String) ?? "0"
        let commit = (Bundle.main.object(forInfoDictionaryKey: "GitCommit") as? String) ?? "local"
        return "\(build) (\(commit))"
    }
}
