import Foundation

// Every field is optional unless the server always sends it: a 12.x point release
// that drops one must not stop a screen from decoding.

/// The API's `BaseItemKind`, kept open: a kind this build has never heard of decodes
/// rather than failing the whole page.
struct ItemKind: RawRepresentable, Codable, Hashable, Sendable {
    let rawValue: String
    init(rawValue: String) { self.rawValue = rawValue }
    init(_ rawValue: String) { self.rawValue = rawValue }

    init(from decoder: Decoder) throws {
        rawValue = try decoder.singleValueContainer().decode(String.self)
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        try container.encode(rawValue)
    }

    static let movie = ItemKind("Movie")
    static let series = ItemKind("Series")
    static let season = ItemKind("Season")
    static let episode = ItemKind("Episode")
    static let video = ItemKind("Video")
    static let musicVideo = ItemKind("MusicVideo")
    static let boxSet = ItemKind("BoxSet")
    static let folder = ItemKind("Folder")
    static let collectionFolder = ItemKind("CollectionFolder")
    static let userView = ItemKind("UserView")
    static let musicAlbum = ItemKind("MusicAlbum")
    static let musicArtist = ItemKind("MusicArtist")
    static let audio = ItemKind("Audio")
    static let playlist = ItemKind("Playlist")
    static let person = ItemKind("Person")
    static let trailer = ItemKind("Trailer")
    static let photo = ItemKind("Photo")
    static let tvChannel = ItemKind("TvChannel")

    var isVideo: Bool {
        [.movie, .episode, .video, .musicVideo, .trailer].contains(self)
    }
}

struct UserItemData: Codable, Sendable, Equatable {
    var playbackPositionTicks: Int64?
    var playCount: Int?
    var isFavorite: Bool?
    var played: Bool?
    var lastPlayedDate: Date?
    var playedPercentage: Double?
    var unplayedItemCount: Int?
}

extension UserItemData {
    func marked(played: Bool) -> UserItemData {
        var data = self
        data.played = played
        data.playbackPositionTicks = 0
        data.unplayedItemCount = played ? 0 : data.unplayedItemCount
        data.playedPercentage = played ? 100 : nil
        return data
    }
}

struct NameIdPair: Codable, Sendable, Equatable, Hashable {
    var name: String?
    var id: String?
}

struct Person: Codable, Sendable, Equatable, Hashable, Identifiable {
    var id: String
    var name: String?
    var role: String?
    var type: String?
    var primaryImageTag: String?
}

struct Chapter: Codable, Sendable, Equatable {
    var startPositionTicks: Int64
    var name: String?
    var imageTag: String?
}

struct TrickplayInfo: Codable, Sendable, Equatable {
    var width: Int
    var height: Int
    var tileWidth: Int
    var tileHeight: Int
    var thumbnailCount: Int
    var interval: Int
    var bandwidth: Int?
}

struct RemoteSession: Codable, Sendable, Equatable, Identifiable {
    var id: String
    var deviceName: String?
    var deviceId: String?
    var client: String?
    var supportsRemoteControl: Bool?
    var playableMediaTypes: [String]?
    var lastActivityDate: Date?
    var userId: String?
    var nowPlayingItem: BaseItem?
    var playState: RemotePlayState?
    var lastPlaybackCheckIn: Date?

    var title: String {
        [deviceName, client].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: " · ")
    }
}

struct RemotePlayState: Codable, Sendable, Equatable {
    var positionTicks: Int64?
    var isPaused: Bool?
    var canSeek: Bool?
}

struct LibraryFilters: Codable, Sendable, Equatable {
    var genres: [String]?
    var officialRatings: [String]?
    var years: [Int]?

    var decades: [Int] {
        Array(Set((years ?? []).map { $0 / 10 * 10 })).sorted(by: >)
    }
}

struct ExternalURL: Codable, Sendable, Equatable {
    var name: String?
    var url: String?
}

struct MediaStream: Codable, Sendable, Equatable, Hashable {
    enum Kind: String, Codable, Sendable {
        case video = "Video"
        case audio = "Audio"
        case subtitle = "Subtitle"
        case embeddedImage = "EmbeddedImage"
        case data = "Data"
        case lyric = "Lyric"
        case unknown

        init(from decoder: Decoder) throws {
            let raw = try decoder.singleValueContainer().decode(String.self)
            self = Kind(rawValue: raw) ?? .unknown
        }
    }

    var type: Kind
    var index: Int
    var codec: String?
    var codecTag: String?
    var language: String?
    var title: String?
    var displayTitle: String?
    var isDefault: Bool?
    var isForced: Bool?
    var isExternal: Bool?
    var isTextSubtitleStream: Bool?
    var supportsExternalStream: Bool?
    var deliveryMethod: String?
    var deliveryUrl: String?
    var path: String?
    var width: Int?
    var height: Int?
    var bitRate: Int?
    var bitDepth: Int?
    var channels: Int?
    var channelLayout: String?
    var sampleRate: Int?
    var profile: String?
    var level: Double?
    var videoRange: String?
    var videoRangeType: String?
    var averageFrameRate: Double?
    var isInterlaced: Bool?

    /// What a track menu shows: the server's own description, which already reads like
    /// "English - AAC - Stereo - Default".
    var label: String {
        if let displayTitle, !displayTitle.isEmpty { return displayTitle }
        return [title, language, codec?.uppercased()].compactMap { $0 }.joined(separator: " · ")
    }
}

struct MediaSource: Codable, Sendable, Equatable {
    var id: String
    var name: String?
    var path: String?
    var container: String?
    var size: Int64?
    var bitrate: Int?
    var runTimeTicks: Int64?
    var supportsDirectPlay: Bool?
    var supportsDirectStream: Bool?
    var supportsTranscoding: Bool?
    var transcodingUrl: String?
    var transcodingSubProtocol: String?
    var transcodingContainer: String?
    var mediaStreams: [MediaStream]?
    var defaultAudioStreamIndex: Int?
    var defaultSubtitleStreamIndex: Int?
    var hasSegments: Bool?
    var eTag: String?
    var isRemote: Bool?
    var requiredHttpHeaders: [String: String]?
    var liveStreamId: String?
    var requiresClosing: Bool?

    var streams: [MediaStream] { mediaStreams ?? [] }
    var videoStream: MediaStream? { streams.first { $0.type == .video } }
    var audioStreams: [MediaStream] { streams.filter { $0.type == .audio } }
    var subtitleStreams: [MediaStream] { streams.filter { $0.type == .subtitle } }
}

struct BaseItem: Codable, Sendable, Equatable, Identifiable {
    var id: String
    var name: String?
    var originalTitle: String?
    var serverId: String?
    var type: ItemKind?
    var collectionType: String?
    var mediaType: String?
    var overview: String?
    var taglines: [String]?
    var productionYear: Int?
    var premiereDate: Date?
    var endDate: Date?
    var status: String?
    var officialRating: String?
    var communityRating: Double?
    var criticRating: Double?
    var runTimeTicks: Int64?
    var genres: [String]?
    var studios: [NameIdPair]?
    /// Where it was made, as countries: what Automatic audio takes the original language from.
    var productionLocations: [String]?
    var people: [Person]?
    var seriesId: String?
    var seriesName: String?
    var seasonId: String?
    var seasonName: String?
    var indexNumber: Int?
    var indexNumberEnd: Int?
    var parentIndexNumber: Int?
    var parentId: String?
    var isFolder: Bool?
    var childCount: Int?
    var recursiveItemCount: Int?
    var imageTags: [String: String]?
    var backdropImageTags: [String]?
    var parentBackdropItemId: String?
    var parentBackdropImageTags: [String]?
    var parentThumbItemId: String?
    var parentThumbImageTag: String?
    var parentLogoItemId: String?
    var parentLogoImageTag: String?
    var seriesPrimaryImageTag: String?
    var imageBlurHashes: [String: [String: String]]?
    var primaryImageAspectRatio: Double?
    var userData: UserItemData?
    var mediaSources: [MediaSource]?
    var mediaStreams: [MediaStream]?
    var chapters: [Chapter]?
    var trickplay: [String: [String: TrickplayInfo]]?
    var remoteTrailers: [ExternalURL]?
    var localTrailerCount: Int?
    var specialFeatureCount: Int?
    var container: String?
    var width: Int?
    var height: Int?
    var locationType: String?
    var role: String?

    var title: String { name ?? "Untitled" }

    var runtime: Double? { runTimeTicks.map(Ticks.seconds) }

    var resumeSeconds: Double {
        userData?.playbackPositionTicks.map(Ticks.seconds) ?? 0
    }

    var isPlayed: Bool { userData?.played ?? false }
    var isFavorite: Bool { userData?.isFavorite ?? false }

    var progress: Double? {
        guard let position = userData?.playbackPositionTicks, position > 0,
              let total = runTimeTicks, total > 0
        else { return nil }
        return min(1, Double(position) / Double(total))
    }

    var episodeLabel: String? {
        guard type == .episode, let episode = indexNumber else { return nil }
        let season = parentIndexNumber.map { "S\($0):" } ?? ""
        if let end = indexNumberEnd { return "\(season)E\(episode)-\(end)" }
        return "\(season)E\(episode)"
    }
}

struct MediaSegment: Codable, Sendable, Equatable {
    enum Kind: String, Codable, Sendable, CaseIterable {
        case intro = "Intro"
        case outro = "Outro"
        case recap = "Recap"
        case preview = "Preview"
        case commercial = "Commercial"
        case unknown = "Unknown"

        init(from decoder: Decoder) throws {
            let raw = try decoder.singleValueContainer().decode(String.self)
            self = Kind(rawValue: raw) ?? .unknown
        }

        var skipLabel: String {
            switch self {
            case .intro: return "Skip Intro"
            case .outro: return "Skip Credits"
            case .recap: return "Skip Recap"
            case .preview: return "Skip Preview"
            case .commercial: return "Skip Ad"
            case .unknown: return "Skip"
            }
        }
    }

    var id: String?
    var itemId: String?
    var type: Kind
    var startTicks: Int64
    var endTicks: Int64
}

