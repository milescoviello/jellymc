import Foundation
import Observation

struct RemotePlay: Codable, Sendable, Equatable {
    var itemIds: [String]?
    var startPositionTicks: Int64?
    var playCommand: String?
    var mediaSourceId: String?
    var audioStreamIndex: Int?
    var subtitleStreamIndex: Int?
    var startIndex: Int?

    var start: Double? { startPositionTicks.map(Ticks.seconds) }
}

struct RemoteCommand: Codable, Sendable, Equatable {
    var name: String
    var arguments: [String: String]?

    func argument(_ key: String) -> String? {
        arguments?.first { $0.key.caseInsensitiveCompare(key) == .orderedSame }?.value
    }
}

private final class RemoteRelay: RemoteHooks {
    private let owner: @MainActor @Sendable () -> AppState?

    init(_ owner: @escaping @MainActor @Sendable () -> AppState?) {
        self.owner = owner
    }

    private func onState(_ work: @escaping @MainActor @Sendable (AppState) -> Void) {
        DispatchQueue.main.async { [owner] in
            MainActor.assumeIsolated {
                if let state = owner() { work(state) }
            }
        }
    }

    func play(itemJson: String, requestJson: String) {
        guard let item = Core.decode(BaseItem.self, itemJson), let request = Core.decode(RemotePlay.self, requestJson) else { return }
        onState { $0.onRemotePlay?(item, request) }
    }

    func message(header: String, text: String) {
        onState { $0.onRemoteMessage?(header, text) }
    }

    func command(commandJson: String) {
        guard let command = Core.decode(RemoteCommand.self, commandJson) else { return }
        onState { $0.onRemoteCommand?(command) }
    }
}

@MainActor
@Observable
final class AppState {
    enum Phase: String, Equatable, Decodable {
        case starting = "Starting"
        case signedOut = "SignedOut"
        case signedIn = "SignedIn"
    }

    private struct Snapshot: Decodable {
        var phase: Phase
        var session: StoredSession?
        var isOffline: Bool
        var preferences: Preferences
        var settingsGeneration: Int
        var dataGeneration: Int
        var playlists: [BaseItem]
    }

    private(set) var phase: Phase = .starting
    private(set) var client: JellyfinClient?
    private(set) var session: StoredSession?
    private(set) var isOffline = false
    private(set) var settingsGeneration = 0
    private(set) var dataGeneration = 0
    private(set) var playlists: [BaseItem] = []
    private var stored = Preferences()
    var namingPlaylistFor: BaseItem?

    let home: HomeModel
    let search: SearchModel
    let downloads: DownloadStore
    let lock: AppLock
    let remote: RemoteControl

    @ObservationIgnored var onRemotePlay: (@MainActor (BaseItem, RemotePlay) -> Void)?
    @ObservationIgnored var onRemoteMessage: (@MainActor (String, String) -> Void)?
    @ObservationIgnored var onRemoteCommand: (@MainActor (RemoteCommand) -> Void)?
    @ObservationIgnored private let core: CoreApp
    @ObservationIgnored private var subscription: Subscription?

    init() {
        core = Core.app
        home = HomeModel(core: core.home())
        search = SearchModel(core: core.search())
        downloads = DownloadStore(core: core.downloads())
        lock = AppLock(core: core.lock())
        remote = RemoteControl(core: core.remote())
        refresh()
        subscription = core.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
        core.setRemoteHooks(hooks: RemoteRelay { [weak self] in self })
    }

    private func refresh() {
        guard let snapshot = Core.decode(Snapshot.self, core.snapshotJson()) else { return }
        if phase != snapshot.phase { phase = snapshot.phase }
        if session != snapshot.session { session = snapshot.session }
        if isOffline != snapshot.isOffline { isOffline = snapshot.isOffline }
        if stored != snapshot.preferences { stored = snapshot.preferences }
        if settingsGeneration != snapshot.settingsGeneration { settingsGeneration = snapshot.settingsGeneration }
        if dataGeneration != snapshot.dataGeneration { dataGeneration = snapshot.dataGeneration }
        if playlists != snapshot.playlists { playlists = snapshot.playlists }
        let current = core.client().flatMap(JellyfinClient.init)
        if current == nil, client != nil {
            client = nil
        } else if let current, !current.sameAccount(as: client) {
            client = current
        }
    }

    var preferences: Preferences {
        get { stored }
        set {
            guard newValue != stored else { return }
            try? core.setPreferencesJson(json: Core.encodeSwift(newValue))
            refresh()
        }
    }

    var serverName: String { session?.serverName ?? "Jellyfin" }
    var isAdministrator: Bool { session?.isAdministrator ?? false }

    func restore() async {
        await core.restore()
        refresh()
    }

    func reconnect() async {
        await core.reconnect()
        refresh()
    }

    func signIn(address: String, username: String, password: String) async throws {
        defer { refresh() }
        try await surfacing { try await core.signIn(address: address, username: username, password: password) }
    }

    func unlockWithPassword(_ password: String) async throws {
        defer { refresh() }
        try await surfacing { try await core.unlockWithPassword(password: password) }
    }

    func addAddress(_ text: String) async throws {
        defer { refresh() }
        try await surfacing { try await core.addAddress(text: text) }
    }

    func removeAddress(_ address: String) {
        core.removeAddress(address: address)
        refresh()
    }

    func signOut(tellServer: Bool = true) async {
        await core.signOut(tellServer: tellServer)
        refresh()
    }

    func playbackEnded() async {
        await core.playbackEnded()
        refresh()
    }

    func setPlayed(_ item: BaseItem, _ played: Bool) async {
        try? await core.setPlayed(itemJson: Core.encode(item), played: played)
        refresh()
    }

    func removeFromContinueWatching(_ item: BaseItem) async {
        try? await core.removeFromContinueWatching(itemJson: Core.encode(item))
        refresh()
    }

    func loadPlaylists() async {
        await core.loadPlaylists()
        refresh()
    }

    func add(_ item: BaseItem, to playlist: BaseItem) async {
        try? await core.addToPlaylist(itemJson: Core.encode(item), playlistJson: Core.encode(playlist))
        refresh()
    }

    func newPlaylist(_ name: String, with item: BaseItem) async {
        try? await core.newPlaylist(name: name, itemJson: Core.encode(item))
        refresh()
    }

    func playbackPreferences(network: NetworkKind) -> PlaybackPreferences {
        Core.decodeSwift(PlaybackPreferences.self, core.playbackPreferencesJson(networkKind: network.name)) ?? stored.localPlayback
    }
}
