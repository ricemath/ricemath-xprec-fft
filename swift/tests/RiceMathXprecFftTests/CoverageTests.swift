import Foundation
import RiceMathXprecFft
import XCTest

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Support.headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function found in the C headers")
        let source = try Support.wrapperSource()
        let excepted = try Support.exceptions()
        for name in names {
            let call = "static func \(Support.swiftName(name))("
            XCTAssertTrue(source.contains(call) || excepted[name] != nil,
                          "no Swift call and no line in swift/not-in-this-package.tsv for \(name)")
        }
        print("coverage: \(names.count) header functions, \(excepted.count) left out")
    }

    func testEveryHeaderFunctionHasALineOnThePage() throws {
        let page = try Support.read("swift/README.md")
        let excepted = try Support.exceptions()
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"), "the page says: in preparation")
        for name in try Support.headerFunctions() {
            let swift = Support.swiftName(name)
            XCTAssertTrue(page.contains("`\(swift)`") || (page.contains("`\(name)`") && excepted[name] != nil),
                          "the page has no line for \(name)")
        }
        XCTAssertTrue(page.contains("```swift\n"), "the page has no example")
        XCTAssertTrue(page.contains("\nOutput:\n\n```text\n"), "the page has no Output block")
    }

    func testExampleOnThePageIsTheExampleProgram() throws {
        let page = try Support.read("swift/README.md")
        let start = try XCTUnwrap(page.range(of: "```swift\n"))
        let end = try XCTUnwrap(page.range(of: "```\n", range: start.upperBound..<page.endIndex))
        let code = String(page[start.upperBound..<end.lowerBound])
        XCTAssertEqual(code, try Support.read("swift/Sources/RiceMathXprecFftExample/main.swift"))
    }
}
