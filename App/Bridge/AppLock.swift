import Foundation
import Observation

@MainActor
@Observable
final class AppLock {
    static let length = 4
    static let freeTries = 5

    enum Delay: Int, Codable, CaseIterable, Sendable {
        case immediately = 0
        case oneMinute = 60
        case fiveMinutes = 300
        case fifteenMinutes = 900

        var title: String {
            switch self {
            case .immediately: return "Immediately"
            case .oneMinute: return "After 1 Minute"
            case .fiveMinutes: return "After 5 Minutes"
            case .fifteenMinutes: return "After 15 Minutes"
            }
        }
    }

    struct Settings: Codable, Equatable, Sendable {
        var delay: Delay = .oneMinute
        var failures = 0
        var blockedUntil: Date?
    }

    enum Attempt: Equatable {
        case unlocked
        case wrong(triesLeft: Int)
        case wait(until: Date)

        fileprivate init(_ attempt: LockAttempt) {
            switch attempt {
            case .unlocked: self = .unlocked
            case let .wrong(triesLeft): self = .wrong(triesLeft: Int(triesLeft))
            case let .wait(until): self = .wait(until: Date(timeIntervalSince1970: until))
            }
        }
    }

    private(set) var isEnabled = false
    private(set) var isLocked = false
    private(set) var isCovered = false
    private(set) var settings = Settings()
    @ObservationIgnored private let core: LockObject
    @ObservationIgnored private var subscription: Subscription?

    private struct Snapshot: Decodable {
        var isEnabled: Bool
        var isLocked: Bool
        var isCovered: Bool
        var settings: Settings
    }

    init(core: LockObject) {
        self.core = core
        refresh()
        subscription = core.subscribe(listener: ChangeRelay { [weak self] in self?.refresh() })
    }

    private func refresh() {
        guard let snapshot = Core.decodeSwift(Snapshot.self, core.snapshotJson()) else { return }
        if isEnabled != snapshot.isEnabled { isEnabled = snapshot.isEnabled }
        if isLocked != snapshot.isLocked { isLocked = snapshot.isLocked }
        if isCovered != snapshot.isCovered { isCovered = snapshot.isCovered }
        if settings != snapshot.settings { settings = snapshot.settings }
    }

    var isShown: Bool { isLocked || isCovered }

    static func isValid(_ pin: String) -> Bool {
        pinIsValid(pin: pin)
    }

    func setPIN(_ pin: String) {
        core.setPin(pin: pin)
        refresh()
    }

    func turnOff() {
        core.turnOff()
        refresh()
    }

    func lockNow() {
        core.lockNow()
        refresh()
    }

    func setDelay(_ delay: Delay) {
        try? core.setDelay(seconds: Int64(delay.rawValue))
        refresh()
    }

    func attempt(_ pin: String) -> Attempt {
        let attempt = Attempt(core.attempt(pin: pin))
        refresh()
        return attempt
    }

    func check(_ pin: String) -> Attempt {
        let attempt = Attempt(core.check(pin: pin))
        refresh()
        return attempt
    }

    var waitUntil: Date? {
        core.waitUntil().map(Date.init(timeIntervalSince1970:))
    }

    func becameInactive(playing: Bool = false) {
        core.becameInactive(playing: playing)
        refresh()
    }

    func enteredBackground(playing: Bool = false) {
        core.enteredBackground(playing: playing)
        refresh()
    }

    func wentAway() {
        core.wentAway()
        refresh()
    }

    func becameActive(playing: Bool = false) {
        core.becameActive(playing: playing)
        refresh()
    }
}
