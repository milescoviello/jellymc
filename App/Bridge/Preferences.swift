import Foundation

struct Preferences: Codable, Sendable, Equatable {
    var localPlayback = PlaybackPreferences()
    var remotePlayback = PlaybackPreferences(maxBitrate: 10_000_000)
    var segmentActions: [MediaSegment.Kind: SegmentAction] = [:]
    var autoplayNext = true
    var preferredAudioLanguage: String?
    var preferredSubtitleLanguage: String?
    var subtitleMode: SubtitleMode = .smart
    var subtitleSize: SubtitleSize = .normal

    enum SubtitleSize: String, Codable, Sendable, CaseIterable {
        case small, normal, large, huge

        var title: String { rawValue.capitalized }

        var scale: Double {
            switch self {
            case .small: return 0.8
            case .normal: return 1
            case .large: return 1.25
            case .huge: return 1.6
            }
        }
    }

    init() {}

    struct Shared: Codable, Sendable, Equatable {
        var segmentActions: [MediaSegment.Kind: SegmentAction]
        var autoplayNext: Bool
        var preferredAudioLanguage: String?
        var preferredSubtitleLanguage: String?
        var subtitleMode: SubtitleMode
        var subtitleSize: SubtitleSize
    }

    var shared: Shared {
        get {
            Shared(
                segmentActions: segmentActions, autoplayNext: autoplayNext,
                preferredAudioLanguage: preferredAudioLanguage, preferredSubtitleLanguage: preferredSubtitleLanguage,
                subtitleMode: subtitleMode, subtitleSize: subtitleSize
            )
        }
        set {
            segmentActions = newValue.segmentActions
            autoplayNext = newValue.autoplayNext
            preferredAudioLanguage = newValue.preferredAudioLanguage
            preferredSubtitleLanguage = newValue.preferredSubtitleLanguage
            subtitleMode = newValue.subtitleMode
            subtitleSize = newValue.subtitleSize
        }
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let defaults = Preferences()
        localPlayback = try container.decodeIfPresent(PlaybackPreferences.self, forKey: .localPlayback) ?? defaults.localPlayback
        remotePlayback = try container.decodeIfPresent(PlaybackPreferences.self, forKey: .remotePlayback) ?? defaults.remotePlayback
        segmentActions = try container.decodeIfPresent([MediaSegment.Kind: SegmentAction].self, forKey: .segmentActions) ?? defaults.segmentActions
        autoplayNext = try container.decodeIfPresent(Bool.self, forKey: .autoplayNext) ?? defaults.autoplayNext
        preferredAudioLanguage = try container.decodeIfPresent(String.self, forKey: .preferredAudioLanguage)
        preferredSubtitleLanguage = try container.decodeIfPresent(String.self, forKey: .preferredSubtitleLanguage)
        subtitleMode = (try? container.decodeIfPresent(SubtitleMode.self, forKey: .subtitleMode)) ?? defaults.subtitleMode
        subtitleSize = (try? container.decodeIfPresent(SubtitleSize.self, forKey: .subtitleSize)) ?? defaults.subtitleSize
    }

    enum SubtitleMode: String, Codable, Sendable, CaseIterable {
        case smart
        case always
        case forcedOnly
        case never

        var title: String {
            switch self {
            case .smart: return "When audio is another language"
            case .always: return "Always"
            case .forcedOnly: return "Forced only"
            case .never: return "Never"
            }
        }
    }

    func action(for kind: MediaSegment.Kind) -> SegmentAction {
        segmentActions[kind] ?? PlaybackSession.defaultAction(for: kind)
    }

    func initialTracks(for source: MediaSource, item: BaseItem? = nil) -> (audio: Int?, subtitle: Int?) {
        let tracks = Jellymc.initialTracks(
            preferencesJson: Core.encodeSwift(self),
            sourceJson: Core.encode(source),
            itemJson: item.map(Core.encode)
        )
        return (tracks.audio.map(Int.init), tracks.subtitle.map(Int.init))
    }
}

enum NetworkKind: Sendable, Equatable {
    case wifi
    case cellular
    case offline

    var name: String {
        switch self {
        case .wifi: return "wifi"
        case .cellular: return "cellular"
        case .offline: return "offline"
        }
    }
}
