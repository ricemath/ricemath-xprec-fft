import Foundation
import RiceMathXprecFft
import XCTest

enum Support {
    /// The root of the repository: this file is at swift/tests/RiceMathXprecFftTests/.
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static func read(_ path: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
    }

    static func bits(_ values: [Double]) -> String {
        values.map { value in
            let text = String(value.bitPattern, radix: 16)
            return String(repeating: "0", count: 16 - text.count) + text
        }.joined(separator: ",")
    }

    static func floats(_ hex: String) throws -> [Double] {
        try hex.split(separator: ",").map { part in
            Double(bitPattern: try XCTUnwrap(UInt64(part, radix: 16), "bad hex \(part)"))
        }
    }

    static func nums(_ text: String) throws -> [Double] {
        try text.split(separator: ",").map { try XCTUnwrap(Double($0), "bad number \($0)") }
    }

    /// The results of the Rust reference program: "name#index" to hex bit patterns.
    /// The gate writes the file and gives its path in the variable XPRECFFT_REFERENCE.
    static func reference() throws -> [String: String] {
        let path = try XCTUnwrap(ProcessInfo.processInfo.environment["XPRECFFT_REFERENCE"],
                                 "XPRECFFT_REFERENCE is not set")
        let text = try String(contentsOfFile: path, encoding: .utf8)
        var map: [String: String] = [:]
        for line in text.split(separator: "\n") {
            let parts = line.components(separatedBy: "\t")
            XCTAssertEqual(parts.count, 3, "bad reference line")
            if parts.count == 3 { map["\(parts[0])#\(parts[1])"] = parts[2] }
        }
        return map
    }

    /// The rows of tests/fixtures/values.tsv without the two header lines.
    static func fixtures() throws -> [[String]] {
        let lines = try read("tests/fixtures/values.tsv").components(separatedBy: "\n")
        return lines.dropFirst(2).filter { !$0.isEmpty }.map { $0.components(separatedBy: "\t") }
    }

    static func sample(_ i: Int, _ k: Int) -> Double { Double((i * 37 + k * 11 + 5) % 17) / 8.0 - 1.0 }

    static func sd(_ i: Int) -> Double { Double((i * 5 + 3) % 7) / 16.0 }

    static func complexSamples(_ n: Int) -> [Double] {
        var x = [Double](repeating: 0, count: 4 * n)
        for i in 0..<n {
            x[4 * i] = sample(i, 0)
            x[4 * i + 2] = sample(i, 1)
        }
        return x
    }

    static func realSamples(_ n: Int, _ k: Int) -> [Double] {
        var x = [Double](repeating: 0, count: 2 * n)
        for i in 0..<n { x[2 * i] = sample(i, k) }
        return x
    }

    static func camel(_ name: String) -> String {
        var out = ""
        var up = false
        for ch in name {
            if ch == "_" { up = true } else { out += up ? ch.uppercased() : String(ch); up = false }
        }
        return out
    }

    static func swiftName(_ c: String) -> String {
        switch c {
        case "new": return "create"
        case "from": return "fromDouble"
        default: return camel(c)
        }
    }

    /// The names of the C functions, read from the header now.
    static func headerFunctions() throws -> [String] {
        let header = try read("capi/include/ricemath_xprec_fft.h")
        let regex = try NSRegularExpression(pattern: "int32_t rm_xprecfft_(\\w+)\\(")
        let range = NSRange(header.startIndex..., in: header)
        return regex.matches(in: header, range: range).compactMap { match in
            Range(match.range(at: 1), in: header).map { String(header[$0]) }
        }
    }

    /// The lines of swift/not-in-this-package.tsv: function, tab, reason.
    static func exceptions() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try read("swift/not-in-this-package.tsv").components(separatedBy: "\n") where !line.isEmpty {
            let parts = line.components(separatedBy: "\t")
            XCTAssertTrue(parts.count == 2 && !parts[1].isEmpty, "line without a reason: \(line)")
            if parts.count == 2 { out[parts[0]] = parts[1] }
        }
        return out
    }

    /// The text of the Swift sources of the package.
    static func wrapperSource() throws -> String {
        try read("swift/Sources/RiceMathXprecFft/XprecFft.swift")
    }
}
