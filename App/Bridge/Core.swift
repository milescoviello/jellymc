import Foundation
import Security
import Synchronization

@MainActor
enum Core {
    static let app: CoreApp = {
        let setup = AppSetup(
            root: Paths.root.path,
            cache: Paths.cache.path,
            deviceName: DeviceInfo.name,
            version: DeviceInfo.appVersion,
            legacyDeviceId: UserDefaults.standard.string(forKey: "device.id"),
            legacyPreferences: UserDefaults.standard.data(forKey: "preferences.v1")
        )
        return CoreApp(setup: setup, secrets: KeychainSecrets(), downloader: URLSessionDownloader.shared)
    }()

    nonisolated static func decode<T: Decodable>(_ type: T.Type, _ json: String) -> T? {
        try? JSONCoding.decoder().decode(type, from: Data(json.utf8))
    }

    nonisolated static func decodeSwift<T: Decodable>(_ type: T.Type, _ json: String) -> T? {
        let decoder = JSONCoding.decoder()
        decoder.dateDecodingStrategy = .deferredToDate
        return try? decoder.decode(type, from: Data(json.utf8))
    }

    nonisolated static func encode<T: Encodable>(_ value: T) -> String {
        guard let data = try? JSONCoding.encoder().encode(value) else { return "null" }
        return String(decoding: data, as: UTF8.self)
    }

    nonisolated static func encodeSwift<T: Encodable>(_ value: T) -> String {
        guard let data = try? JSONEncoder().encode(value) else { return "null" }
        return String(decoding: data, as: UTF8.self)
    }
}

struct CoreFailure: LocalizedError {
    let message: String

    var errorDescription: String? { message }
}

func surfacing<T>(isolation _: isolated (any Actor)? = #isolation, _ work: () async throws -> T) async throws -> T {
    do {
        return try await work()
    } catch let error as CoreError {
        switch error {
        case let .Server(_, message), let .Failed(message): throw CoreFailure(message: message)
        }
    }
}

final class ChangeRelay: ChangeListener {
    private let scheduled = Atomic<Bool>(false)
    private let action: @MainActor @Sendable () -> Void

    init(_ action: @escaping @MainActor @Sendable () -> Void) {
        self.action = action
    }

    func changed() {
        guard !scheduled.exchange(true, ordering: .acquiringAndReleasing) else { return }
        DispatchQueue.main.async { [self] in
            scheduled.store(false, ordering: .releasing)
            MainActor.assumeIsolated { action() }
        }
    }
}

func onMain<T: Sendable>(_ work: @MainActor @Sendable () -> T) -> T {
    if Thread.isMainThread {
        return MainActor.assumeIsolated(work)
    }
    return DispatchQueue.main.sync { MainActor.assumeIsolated(work) }
}

final class KeychainSecrets: SecretBridge {
    private static let service = "com.milescoviello.jellymc"

    private func query(_ account: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: Self.service,
            kSecAttrAccount as String: account,
        ]
    }

    func read(account: String) -> Data? {
        var lookup = query(account)
        lookup[kSecReturnData as String] = true
        lookup[kSecMatchLimit as String] = kSecMatchLimitOne
        var result: CFTypeRef?
        guard SecItemCopyMatching(lookup as CFDictionary, &result) == errSecSuccess else { return nil }
        return result as? Data
    }

    func write(account: String, data: Data) -> Bool {
        let accessible = account == "app-pin" ? kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly : kSecAttrAccessibleAfterFirstUnlock
        let attributes: [String: Any] = [
            kSecValueData as String: data,
            kSecAttrAccessible as String: accessible,
        ]
        let found = query(account)
        let updated = SecItemUpdate(found as CFDictionary, attributes as CFDictionary)
        if updated == errSecItemNotFound {
            return SecItemAdd(found.merging(attributes) { $1 } as CFDictionary, nil) == errSecSuccess
        }
        return updated == errSecSuccess
    }

    func delete(account: String) {
        SecItemDelete(query(account) as CFDictionary)
    }
}
