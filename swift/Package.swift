// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathXprecFft",
    products: [
        .library(name: "RiceMathXprecFft", targets: ["RiceMathXprecFft"]),
        .executable(name: "RiceMathXprecFftExample", targets: ["RiceMathXprecFftExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathXprecFft", path: "Sources/CRiceMathXprecFft"),
        .target(name: "RiceMathXprecFft", dependencies: ["CRiceMathXprecFft"]),
        .executableTarget(name: "RiceMathXprecFftExample", dependencies: ["RiceMathXprecFft"]),
        .testTarget(
            name: "RiceMathXprecFftTests",
            dependencies: ["RiceMathXprecFft"],
            path: "tests/RiceMathXprecFftTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
