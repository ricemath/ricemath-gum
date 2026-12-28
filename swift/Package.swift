// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathGum",
    products: [
        .library(name: "RiceMathGum", targets: ["RiceMathGum"]),
        .executable(name: "RiceMathGumExample", targets: ["RiceMathGumExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathGum", path: "Sources/CRiceMathGum"),
        .target(name: "RiceMathGum", dependencies: ["CRiceMathGum"]),
        .executableTarget(name: "RiceMathGumExample", dependencies: ["RiceMathGum"]),
        .testTarget(
            name: "RiceMathGumTests",
            dependencies: ["RiceMathGum"],
            path: "tests/RiceMathGumTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
