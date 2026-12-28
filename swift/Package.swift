// swift-tools-version: 6.0
// Copyright (c) 2026 Kevin J. Rice
import PackageDescription

let package = Package(
    name: "RiceMathHtHx",
    products: [
        .library(name: "RiceMathHtHx", targets: ["RiceMathHtHx"]),
        .executable(name: "RiceMathHtHxExample", targets: ["RiceMathHtHxExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathHtHx", path: "Sources/CRiceMathHtHx"),
        .target(name: "RiceMathHtHx", dependencies: ["CRiceMathHtHx"]),
        .executableTarget(name: "RiceMathHtHxExample", dependencies: ["RiceMathHtHx"]),
        .testTarget(
            name: "RiceMathHtHxTests",
            dependencies: ["RiceMathHtHx"],
            path: "tests/RiceMathHtHxTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
