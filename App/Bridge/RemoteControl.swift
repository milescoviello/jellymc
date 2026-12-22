import Foundation
import Observation

@MainActor
@Observable
final class RemoteControl {
    private(set) var session: RemoteSession?
    private(set) var starting: (session: RemoteSession, item: BaseItem)?
    private(set) var item: BaseItem?
    private(set) var deviceName = "the other device"
    private(set) var isShown = false
    private(set) var duration: Double = 0
    private var changes = 0
    @ObservationIgnored private let core: RemoteObject
    @ObservationIgnored private var subscription: Subscription?

    private struct Snapshot: Decodable {
        var session: RemoteSession?
        var startingSession: RemoteSession?
        var startingItem: BaseItem?
        var item: BaseItem?
        var deviceName: String
        var isShown: Bool
        var duration: Double
    }

    init(core: RemoteObject) {
        self.core = core
        refresh()
        subscription = core.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let snapshot = Core.decode(Snapshot.self, core.snapshotJson()) else { return }
        if session != snapshot.session { session = snapshot.session }
        let next = snapshot.startingSession.flatMap { session in snapshot.startingItem.map { (session: session, item: $0) } }
        if starting?.session != next?.session || starting?.item != next?.item { starting = next }
        if item != snapshot.item { item = snapshot.item }
        if deviceName != snapshot.deviceName { deviceName = snapshot.deviceName }
        if isShown != snapshot.isShown { isShown = snapshot.isShown }
        if duration != snapshot.duration { duration = snapshot.duration }
        changes += 1
    }

    var isOnScreen = false {
        didSet { if isOnScreen != oldValue { core.setOnScreen(onScreen: isOnScreen) } }
    }

    var isPaused: Bool {
        _ = changes
        return core.isPaused()
    }

    func position(at date: Date? = nil) -> Double {
        _ = changes
        return core.positionAt(secondsSince1970: (date ?? Date()).timeIntervalSince1970)
    }

    func start(_: JellyfinClient) {
        core.start()
    }

    func stop() {
        core.stop()
    }

    func follow(_ remote: RemoteSession, playing item: BaseItem) {
        try? core.follow(sessionJson: Core.encode(remote), itemJson: Core.encode(item))
        refresh()
    }

    func togglePause() {
        core.togglePause()
        refresh()
    }

    func seek(to seconds: Double) {
        core.seek(seconds: seconds)
        refresh()
    }

    func skip(by seconds: Double) {
        core.skip(seconds: seconds)
        refresh()
    }

    func next() {
        core.next()
        refresh()
    }

    func stopPlayback() {
        core.stopPlayback()
        refresh()
    }
}

@MainActor
@Observable
final class SleepTimer {
    enum Choice: String, CaseIterable, Sendable {
        case off, fifteen, thirty, fortyFive, sixty, ninety, endOfItem

        var title: String {
            switch self {
            case .off: return "Off"
            case .fifteen: return "15 Minutes"
            case .thirty: return "30 Minutes"
            case .fortyFive: return "45 Minutes"
            case .sixty: return "1 Hour"
            case .ninety: return "1 Hour 30 Minutes"
            case .endOfItem: return "End of Episode or Film"
            }
        }
    }

    private(set) var choice: Choice = .off
    private(set) var deadline: Date?
    @ObservationIgnored let core: SleepTimerObject
    @ObservationIgnored private var subscription: Subscription?

    init() {
        core = Core.app.sleepTimer()
        refresh()
        subscription = core.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        let next = Choice(rawValue: core.choice()) ?? .off
        if choice != next { choice = next }
        let until = core.deadline().map(Date.init(timeIntervalSince1970:))
        if deadline != until { deadline = until }
    }

    func set(_ choice: Choice) {
        core.set(choice: choice.rawValue)
        refresh()
    }
}
