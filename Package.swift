// swift-tools-version: 6.0
import PackageDescription

#if os(Linux)

let appleOnly = [
    "Keychain.swift",
    "Reachability.swift",
    "SocketTransport.swift",
].map { "Core/\($0)" }

let package = Package(
    name: "Jellymc",
    targets: [
        .systemLibrary(name: "CGtk", path: "Linux/Modules/CGtk", pkgConfig: "gtk4 libadwaita-1"),
        .systemLibrary(name: "CMpv", path: "Linux/Modules/CMpv", pkgConfig: "mpv egl epoxy gtk4"),
        .systemLibrary(name: "CSoup", path: "Linux/Modules/CSoup", pkgConfig: "libsoup-3.0"),
        .target(
            name: "JellyCore",
            dependencies: ["CGtk", "CMpv", "CSoup"],
            path: "Linux/Sources/JellyCore",
            exclude: appleOnly
        ),
        .executableTarget(
            name: "jellymc",
            dependencies: ["JellyCore"],
            path: "Linux/Sources/jellymc"
        ),
        .testTarget(
            name: "JellyCoreTests",
            dependencies: ["JellyCore"],
            path: "Tests/JellyCoreTests",
            resources: [.copy("Fixtures")]
        ),
    ]
)

#else

let package = Package(
    name: "JellyCore",
    platforms: [.macOS(.v15)],
    targets: [
        .target(
            name: "JellyCore",
            path: "App/Core",
            // Network.framework's path monitor: the apps need it, the tests do not.
            exclude: ["Reachability.swift"],
            sources: [
                "Models.swift",
                "JSONCoding.swift",
                "JellyfinClient.swift",
                "DeviceProfiles.swift",
                "PlaybackPlan.swift",
                "PlaybackSession.swift",
                "Preferences.swift",
                "Paths.swift",
                "Diagnostics.swift",
                "ResponseCache.swift",
                "Artwork.swift",
                "Captions.swift",
                "SubtitleChoice.swift",
                "Presentation.swift",
                "Downloads.swift",
                "Downloader.swift",
                "MP4.swift",
                "Realtime.swift",
                "SocketTransport.swift",
                "SleepTimer.swift",
                "AppState.swift",
                "DeviceInfo.swift",
                "Keychain.swift",
                "Library.swift",
                "AppLock.swift",
                "RemoteControl.swift",
            ]
        ),
        .testTarget(
            name: "JellyCoreTests",
            dependencies: ["JellyCore"],
            path: "Tests/JellyCoreTests",
            resources: [.copy("Fixtures")]
        ),
    ]
)

#endif
