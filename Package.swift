// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "Meownitor",
    platforms: [
        .macOS(.v14)
    ],
    products: [
        .library(name: "MeownitorCore", targets: ["MeownitorCore"]),
        .executable(name: "Meownitor", targets: ["Meownitor"])
    ],
    targets: [
        .target(
            name: "CMeownitor",
            path: "Sources/CMeownitor",
            publicHeadersPath: "include",
            linkerSettings: [.linkedFramework("IOKit")]
        ),
        .target(
            name: "MeownitorCore",
            dependencies: ["CMeownitor"],
            path: "Sources/MeownitorCore",
            linkerSettings: [
                .linkedFramework("IOKit"),
                .linkedFramework("Foundation"),
                .linkedFramework("Security"),
                .linkedFramework("CoreFoundation"),
                .linkedFramework("SystemConfiguration"),
                .linkedFramework("CoreWLAN"),
                .linkedFramework("Network"),
                .unsafeFlags([
                    "-L", "rust/meownitor-core/target/release",
                    "-lmeownitor_core"
                ])
            ]
        ),
        .executableTarget(
            name: "Meownitor",
            dependencies: ["MeownitorCore"],
            path: "Sources/Meownitor",
            linkerSettings: [
                .linkedFramework("AppKit"),
                .linkedFramework("UserNotifications"),
                .linkedFramework("ServiceManagement"),
                .unsafeFlags(["-Xlinker", "-dead_strip"])
            ]
        ),
        .testTarget(
            name: "MeownitorTests",
            dependencies: ["MeownitorCore"],
            path: "Tests/MeownitorTests"
        )
    ]
)
