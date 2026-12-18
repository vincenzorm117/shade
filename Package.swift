// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "Shade",
    defaultLocalization: "en",
    platforms: [.macOS("26.0")],
    products: [
        .library(name: "HotKeyKit", targets: ["HotKeyKit"]),
        .library(name: "WindowKit", targets: ["WindowKit"]),
        .library(name: "ShadeCore", targets: ["ShadeCore"]),
        .executable(name: "Shade", targets: ["Shade"]),
    ],
    targets: [
        .target(name: "HotKeyKit"),
        .target(name: "WindowKit"),
        .target(name: "ShadeCore"),
        .executableTarget(
            name: "Shade",
            dependencies: ["HotKeyKit", "WindowKit", "ShadeCore"],
            exclude: ["Resources"]
        ),
        // Writes golden data for the Rust port: swift run Fixtures crates
        .executableTarget(name: "Fixtures", dependencies: ["HotKeyKit", "WindowKit", "ShadeCore"]),
        .testTarget(name: "HotKeyKitTests", dependencies: ["HotKeyKit"]),
        .testTarget(name: "WindowKitTests", dependencies: ["WindowKit"]),
        .testTarget(name: "ShadeCoreTests", dependencies: ["ShadeCore", "HotKeyKit"]),
    ]
)
