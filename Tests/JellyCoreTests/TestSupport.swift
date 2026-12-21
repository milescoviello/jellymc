import Foundation
import Testing

@testable import JellyCore

func fixture(_ name: String) throws -> Data {
    let url = try #require(Bundle.module.url(forResource: name, withExtension: "json", subdirectory: "Fixtures"))
    return try Data(contentsOf: url)
}

let client = JellyfinClient(
    baseURL: URL(string: "http://jelly.lan:8096")!,
    device: DeviceIdentity(deviceName: "Test", deviceId: "device-1", version: "0.1.0"),
    token: "secret-token",
    userId: "user-1"
)
