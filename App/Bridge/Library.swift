import Foundation
import Observation

enum CardStyle: String, Codable, Sendable {
    case poster
    case landscape
}

struct Browse: Codable, Sendable, Equatable, Hashable {
    var title: String
    var libraryId: String?
    var itemTypes: [ItemKind]
    var sort: ItemQuery.Sort = .name
    var descending: Bool?
    var filter: ItemQuery.Filter?
    var genre: String?

    var isDescending: Bool { descending ?? sort.defaultDescending }
}

struct HomeRow: Identifiable, Codable, Sendable, Equatable {
    enum Kind: String, Codable, Sendable {
        case continueWatching, recentlyAdded, recentlyReleased, topRated, recentlyViewed
        case startWatching, rediscover, newEpisodes, genre, recommended, watchlist
    }

    var id: String
    var kind: Kind
    var title: String
    var style: CardStyle
    var items: [BaseItem]
    var libraryId: String?
    var seeAll: Browse?
}

@MainActor
@Observable
final class HomeModel {
    private(set) var rows: [HomeRow] = []
    private(set) var libraries: [BaseItem] = []
    private(set) var isLoading = false
    private(set) var error: String?
    private(set) var hiddenFromHome: Set<String> = []
    @ObservationIgnored private let core: HomeObject
    @ObservationIgnored private var subscription: Subscription?

    private struct Snapshot: Decodable {
        var rows: [HomeRow]
        var libraries: [BaseItem]
        var isLoading: Bool
        var error: String?
        var hiddenFromHome: Set<String>
    }

    init(core: HomeObject) {
        self.core = core
        refresh()
        subscription = core.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let snapshot = Core.decode(Snapshot.self, core.snapshotJson()) else { return }
        if rows != snapshot.rows { rows = snapshot.rows }
        if libraries != snapshot.libraries { libraries = snapshot.libraries }
        if isLoading != snapshot.isLoading { isLoading = snapshot.isLoading }
        if error != snapshot.error { error = snapshot.error }
        if hiddenFromHome != snapshot.hiddenFromHome { hiddenFromHome = snapshot.hiddenFromHome }
    }

    func load(_: JellyfinClient, force: Bool = false) async {
        await core.load(force: force)
        refresh()
    }

    func reset() {
        core.reset()
        refresh()
    }

    var offlineRows: [HomeRow] {
        Core.decode([HomeRow].self, core.offlineRowsJson()) ?? []
    }

    func loadHomeSettings(_: JellyfinClient) async {
        await core.loadHomeSettings()
        refresh()
    }

    func setOnHome(_ library: BaseItem, _ shown: Bool, client _: JellyfinClient) async {
        try? await core.setOnHome(libraryJson: Core.encode(library), shown: shown)
        refresh()
    }

    func replace(_ item: BaseItem) {
        try? core.replace(itemJson: Core.encode(item))
        refresh()
    }

    nonisolated static func showsLatest(_ view: BaseItem) -> Bool {
        homeShowsLatest(viewJson: Core.encode(view))
    }
}

@MainActor
@Observable
final class RecommendedModel {
    let library: BaseItem
    private(set) var rows: [HomeRow] = []
    private(set) var isLoading = false
    @ObservationIgnored private let core: RecommendedObject?
    @ObservationIgnored private var subscription: Subscription?

    private struct Snapshot: Decodable {
        var rows: [HomeRow]
        var isLoading: Bool
    }

    init(library: BaseItem) {
        self.library = library
        core = try? Core.app.recommended(libraryJson: Core.encode(library))
        refresh()
        subscription = core?.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let core, let snapshot = Core.decode(Snapshot.self, core.snapshotJson()) else { return }
        if rows != snapshot.rows { rows = snapshot.rows }
        if isLoading != snapshot.isLoading { isLoading = snapshot.isLoading }
    }

    func load(_: JellyfinClient, force: Bool = false) async {
        await core?.load(force: force)
        refresh()
    }
}

@MainActor
@Observable
final class GenresModel {
    let library: BaseItem
    private(set) var genres: [BaseItem] = []
    @ObservationIgnored private let core: GenresObject?
    @ObservationIgnored private var subscription: Subscription?

    init(library: BaseItem) {
        self.library = library
        core = try? Core.app.genres(libraryJson: Core.encode(library))
        refresh()
        subscription = core?.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let core, let found = Core.decode([BaseItem].self, core.genresJson()) else { return }
        if genres != found { genres = found }
    }

    func load(_: JellyfinClient) async {
        await core?.load()
        refresh()
    }

    func browse(_ genre: BaseItem) -> Browse {
        let fallback = Browse(title: genre.title, libraryId: library.id, itemTypes: [])
        guard let core, let json = try? core.browseJson(genreJson: Core.encode(genre)) else { return fallback }
        return Core.decode(Browse.self, json) ?? fallback
    }
}

@MainActor
@Observable
final class LibraryModel {
    enum Resolution: String, CaseIterable, Sendable, Codable {
        case uhd = "4K", hd = "HD", sd = "SD"

        fileprivate var name: String {
            switch self {
            case .uhd: return "Uhd"
            case .hd: return "Hd"
            case .sd: return "Sd"
            }
        }

        fileprivate init?(name: String) {
            switch name {
            case "Uhd": self = .uhd
            case "Hd": self = .hd
            case "Sd": self = .sd
            default: return nil
            }
        }
    }

    let browse: Browse
    private(set) var items: [BaseItem] = []
    private(set) var total: Int?
    private(set) var isLoading = false
    private(set) var error: String?
    private(set) var choices = LibraryFilters()
    private var snapshotSort: ItemQuery.Sort
    private var snapshotDescending: Bool
    private var narrowing = Narrowing()
    @ObservationIgnored private let core: LibraryObject?
    @ObservationIgnored private var subscription: Subscription?

    private struct Narrowing: Codable, Equatable {
        var filter: ItemQuery.Filter?
        var genre: String?
        var decade: Int?
        var contentRating: String?
        var resolution: String?
    }

    private struct Snapshot: Decodable {
        var items: [BaseItem]
        var total: Int?
        var isLoading: Bool
        var error: String?
        var sort: ItemQuery.Sort
        var descending: Bool
        var narrowing: Narrowing
        var choices: LibraryFilters
    }

    private init(core: LibraryObject?, browse: Browse) {
        self.browse = core.flatMap { Core.decode(Browse.self, $0.browseJson()) } ?? browse
        snapshotSort = self.browse.sort
        snapshotDescending = self.browse.isDescending
        self.core = core
        refresh()
        subscription = core?.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    convenience init(browse: Browse) {
        self.init(core: try? Core.app.library(browseJson: Core.encode(browse)), browse: browse)
    }

    convenience init(library: BaseItem) {
        let browse = Browse(title: library.title, libraryId: library.id, itemTypes: [])
        self.init(core: try? Core.app.libraryFor(libraryJson: Core.encode(library)), browse: browse)
    }

    static func collections() -> LibraryModel {
        LibraryModel(core: Core.app.collections(), browse: Browse(title: "Collections", libraryId: nil, itemTypes: [.boxSet]))
    }

    private func refresh() {
        guard let core, let snapshot = Core.decode(Snapshot.self, core.snapshotJson()) else { return }
        if items != snapshot.items { items = snapshot.items }
        if total != snapshot.total { total = snapshot.total }
        if isLoading != snapshot.isLoading { isLoading = snapshot.isLoading }
        if error != snapshot.error { error = snapshot.error }
        if snapshotSort != snapshot.sort { snapshotSort = snapshot.sort }
        if snapshotDescending != snapshot.descending { snapshotDescending = snapshot.descending }
        if narrowing != snapshot.narrowing { narrowing = snapshot.narrowing }
        if choices != snapshot.choices { choices = snapshot.choices }
    }

    private func narrow(_ change: (inout Narrowing) -> Void) {
        var next = narrowing
        change(&next)
        guard next != narrowing, let json = try? JSONCoding.encoder().encode(next) else { return }
        try? core?.setNarrowingJson(json: String(decoding: json, as: UTF8.self))
        refresh()
    }

    var sort: ItemQuery.Sort {
        get { snapshotSort }
        set {
            guard newValue != snapshotSort else { return }
            try? core?.setSort(sort: newValue.rawValue)
            refresh()
        }
    }

    var descending: Bool {
        get { snapshotDescending }
        set {
            guard newValue != snapshotDescending else { return }
            core?.setDescending(descending: newValue)
            refresh()
        }
    }

    var filter: ItemQuery.Filter? {
        get { narrowing.filter }
        set { narrow { $0.filter = newValue } }
    }

    var genre: String? {
        get { narrowing.genre }
        set { narrow { $0.genre = newValue } }
    }

    var decade: Int? {
        get { narrowing.decade }
        set { narrow { $0.decade = newValue } }
    }

    var contentRating: String? {
        get { narrowing.contentRating }
        set { narrow { $0.contentRating = newValue } }
    }

    var resolution: Resolution? {
        get { narrowing.resolution.flatMap(Resolution.init(name:)) }
        set { narrow { $0.resolution = newValue?.name } }
    }

    var activeFilters: Int { Int(core?.activeFilters() ?? 0) }

    func clearFilters() {
        core?.clearFilters()
        refresh()
    }

    var title: String { browse.title }

    var style: CardStyle { core.flatMap { CardStyle(rawValue: $0.style()) } ?? .poster }

    var kinds: [ItemKind] { browse.itemTypes }

    var hasMore: Bool { total.map { items.count < $0 } ?? true }

    var isAlphabetical: Bool { sort == .name && !descending }

    func load(_: JellyfinClient) async {
        await core?.load()
        refresh()
    }

    func loadMore() async {
        await core?.loadMore()
        refresh()
    }

    func index(of letter: String) async -> Int? {
        await core?.indexOf(letter: letter).map(Int.init)
    }

    func shuffled(limit: Int = 100) async -> [BaseItem] {
        guard let core else { return [] }
        return Core.decode([BaseItem].self, await core.shuffledJson(limit: Int64(limit))) ?? []
    }

    func load(through index: Int) async {
        await core?.loadThrough(index: Int64(index))
        refresh()
    }
}

@MainActor
@Observable
final class ItemModel {
    let id: String
    private(set) var item: BaseItem?
    private(set) var seasons: [BaseItem] = []
    private(set) var episodes: [BaseItem] = []
    private(set) var nextEpisode: BaseItem?
    private(set) var children: [BaseItem] = []
    private(set) var similar: [BaseItem] = []
    private(set) var extras: [BaseItem] = []
    private(set) var error: String?
    private(set) var playable: BaseItem?
    private(set) var canShuffle = false
    private(set) var queueAfterPlayable: [BaseItem] = []
    @ObservationIgnored private let core: ItemObject?
    @ObservationIgnored private var subscription: Subscription?

    private struct Snapshot: Decodable {
        var item: BaseItem?
        var seasons: [BaseItem]
        var episodes: [BaseItem]
        var nextEpisode: BaseItem?
        var children: [BaseItem]
        var similar: [BaseItem]
        var extras: [BaseItem]
        var error: String?
        var playable: BaseItem?
        var canShuffle: Bool
        var queueAfterPlayable: [BaseItem]
    }

    init(id: String, placeholder: BaseItem? = nil) {
        self.id = id
        item = placeholder
        core = try? Core.app.item(id: id, placeholderJson: placeholder.map(Core.encode))
        refresh()
        subscription = core?.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let core, let snapshot = Core.decode(Snapshot.self, core.snapshotJson()) else { return }
        if item != snapshot.item { item = snapshot.item }
        if seasons != snapshot.seasons { seasons = snapshot.seasons }
        if episodes != snapshot.episodes { episodes = snapshot.episodes }
        if nextEpisode != snapshot.nextEpisode { nextEpisode = snapshot.nextEpisode }
        if children != snapshot.children { children = snapshot.children }
        if similar != snapshot.similar { similar = snapshot.similar }
        if extras != snapshot.extras { extras = snapshot.extras }
        if error != snapshot.error { error = snapshot.error }
        if playable != snapshot.playable { playable = snapshot.playable }
        if canShuffle != snapshot.canShuffle { canShuffle = snapshot.canShuffle }
        if queueAfterPlayable != snapshot.queueAfterPlayable { queueAfterPlayable = snapshot.queueAfterPlayable }
    }

    var kind: ItemKind? { item?.type }

    func load(_: JellyfinClient) async {
        await core?.load()
        refresh()
    }

    func shuffled() async -> [BaseItem] {
        guard let core else { return [] }
        return Core.decode([BaseItem].self, await core.shuffledJson()) ?? []
    }

    func togglePlayed() async {
        await core?.togglePlayed()
        refresh()
    }

    func toggleFavorite() async {
        await core?.toggleFavorite()
        refresh()
    }

    func setEpisodePlayed(_ episode: BaseItem, _ played: Bool) async {
        try? await core?.setEpisodePlayed(episodeJson: Core.encode(episode), played: played)
        refresh()
    }
}

@MainActor
@Observable
final class SearchModel {
    struct Group: Identifiable, Decodable {
        var id: String { title }
        var title: String
        var style: CardStyle
        var items: [BaseItem]
    }

    private(set) var results: [BaseItem] = []
    private(set) var isSearching = false
    private(set) var recent: [String] = []
    private(set) var groups: [Group] = []
    private var typed = ""
    @ObservationIgnored private let core: SearchObject
    @ObservationIgnored private var subscription: Subscription?
    static let recentLimit = 10

    private struct Snapshot: Decodable {
        var query: String
        var results: [BaseItem]
        var isSearching: Bool
        var recent: [String]
        var groups: [Group]
    }

    init(core: SearchObject) {
        self.core = core
        refresh()
        subscription = core.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    var query: String {
        get { typed }
        set {
            guard newValue != typed else { return }
            typed = newValue
            core.setQuery(query: newValue)
            refresh()
        }
    }

    private func refresh() {
        guard let snapshot = Core.decode(Snapshot.self, core.snapshotJson()) else { return }
        if results != snapshot.results { results = snapshot.results }
        if isSearching != snapshot.isSearching { isSearching = snapshot.isSearching }
        if recent != snapshot.recent { recent = snapshot.recent }
        if groups.map(\.items) != snapshot.groups.map(\.items) { groups = snapshot.groups }
    }

    func remember(_ searched: String? = nil) {
        core.remember(searched: searched)
        refresh()
    }

    func clearRecent() {
        core.clearRecent()
        refresh()
    }
}
