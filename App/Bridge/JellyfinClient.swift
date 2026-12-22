import Foundation

struct StoredSession: Codable, Sendable, Equatable {
    var addresses: [String]
    var serverId: String
    var serverName: String?
    var serverVersion: String?
    var userId: String
    var userName: String?
    var userImageTag: String?
    var isAdministrator: Bool?
    var token: String
}

struct PlaybackPreferences: Codable, Sendable, Equatable {
    var maxBitrate = 120_000_000
    var maxWidth = 0
    var keepASSStyling = true
    var forceTranscode = false

    static let bitrateChoices: [(title: String, bits: Int)] = [
        ("Original", 120_000_000), ("40 Mbps", 40_000_000), ("20 Mbps", 20_000_000),
        ("10 Mbps", 10_000_000), ("6 Mbps", 6_000_000), ("3 Mbps", 3_000_000), ("1.5 Mbps", 1_500_000),
    ]
}

enum PlayerKind: String, Sendable {
    case avPlayer
    case mpv
}

final class JellyfinClient: Sendable {
    let core: CoreClient
    let baseURL: URL
    let userId: String?
    let token: String?

    init?(_ core: CoreClient) {
        guard let url = URL(string: core.baseUrl()) else { return nil }
        self.core = core
        baseURL = url
        userId = core.userId()
        token = core.token()
    }

    func sameAccount(as other: JellyfinClient?) -> Bool {
        guard let other else { return false }
        return baseURL == other.baseURL && userId == other.userId && token == other.token
    }

    func sendLog(_ text: String) async throws {
        try await surfacing { try await core.sendLog(text: text) }
    }

    func remoteSessions() async throws -> [RemoteSession] {
        let json = try await surfacing { try await core.remoteSessionsJson() }
        return Core.decode([RemoteSession].self, json) ?? []
    }

    func play(_ itemId: String, on sessionId: String, start: Double?, mediaSourceId: String?, audioIndex: Int?, subtitleIndex: Int?) async throws {
        try await surfacing {
            try await core.play(
                itemId: itemId,
                sessionId: sessionId,
                start: start,
                mediaSourceId: mediaSourceId,
                audioIndex: audioIndex.map(Int64.init),
                subtitleIndex: subtitleIndex.map(Int64.init)
            )
        }
    }
}

enum ItemQuery {
    enum Sort: String, Codable, Sendable, CaseIterable {
        case name = "SortName"
        case year = "ProductionYear"
        case premiere = "PremiereDate"
        case rating = "CommunityRating"
        case criticRating = "CriticRating"
        case officialRating = "OfficialRating"
        case dateAdded = "DateCreated"
        case lastPlayed = "DatePlayed"
        case runtime = "Runtime"
        case playCount = "PlayCount"
        case random = "Random"

        var title: String {
            switch self {
            case .name: return "Title"
            case .year: return "Year"
            case .premiere: return "Release Date"
            case .rating: return "Audience Rating"
            case .criticRating: return "Critic Rating"
            case .officialRating: return "Content Rating"
            case .dateAdded: return "Date Added"
            case .lastPlayed: return "Date Viewed"
            case .runtime: return "Duration"
            case .playCount: return "Plays"
            case .random: return "Random"
            }
        }

        var defaultDescending: Bool { self != .name }
    }

    enum Filter: String, Codable, Sendable, CaseIterable {
        case unplayed = "IsUnplayed"
        case played = "IsPlayed"
        case favorite = "IsFavorite"
        case resumable = "IsResumable"

        var title: String {
            switch self {
            case .unplayed: return "Unplayed"
            case .played: return "Played"
            case .favorite: return "Favourites"
            case .resumable: return "In Progress"
            }
        }
    }
}
