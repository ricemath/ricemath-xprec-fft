import Foundation
import RiceMathXprecFft
import XCTest

/// Replays the data that java/src/test/java/ReplayTest.java replays, at the same tolerances.
final class ReplayTests: XCTestCase {
    /// The gap must be at most scale * 2^-100, as for the other packages.
    private func near(_ value: DoubleDouble, _ want: [Double], _ scale: String, _ label: String) throws {
        let limit = try XCTUnwrap(Double(scale)) * 0x1p-100
        let gap = abs((value.hi - want[0]) + (value.lo - want[1]))
        XCTAssertLessThanOrEqual(gap, limit, "fixture \(label)")
    }

    func testTransformFixturesAgreeBitForBit() throws {
        let ref = try Support.reference()
        var counter: [String: Int] = [:]
        var total = 0
        for row in try Support.fixtures() {
            let name = row[0]
            let a = row[1].components(separatedBy: ";")
            let got: [Double]
            switch name {
            case "dft": got = try XprecFft.fft(Support.nums(a[1]), direction: try XCTUnwrap(Int(a[0])))
            case "rfft": got = try XprecFft.rfft(Support.nums(a[0]))
            case "convolve": got = try XprecFft.convolve(Support.nums(a[0]), Support.nums(a[1]))
            case "czt":
                got = try XprecFft.czt(Support.nums(a[3]), start: try XCTUnwrap(Double(a[0])),
                                       step: try XCTUnwrap(Double(a[1])), count: try XCTUnwrap(Int(a[2])))
            case "deconvolve":
                let d = try XprecFft.deconvolve(Support.nums(a[0]), Support.nums(a[1]))
                got = d.values + [d.factor]
            default: continue
            }
            let index = counter[name, default: 0]
            counter[name] = index + 1
            XCTAssertEqual(Support.bits(got), ref["\(name)#\(index)"], "fixture \(name) \(index)")
            total += 1
        }
        XCTAssertGreaterThanOrEqual(total, 40, "transform fixtures replayed: \(total)")
    }

    func testScalarFixturesAgreeAtTheTolerance() throws {
        var checked = 0
        for row in try Support.fixtures() {
            let name = row[0]
            if name == "unit" {
                let kn = row[1].components(separatedBy: ";")
                let u = try XprecFft.unit(k: try XCTUnwrap(Int(kn[0])), n: try XCTUnwrap(Int(kn[1])))
                let want = try Support.nums(row[3])
                try near(u.re, [want[0], want[1]], row[4], row[1])
                try near(u.im, [want[2], want[3]], row[4], row[1])
                checked += 1
                continue
            }
            guard ["add", "sub", "mul", "div", "sqrt"].contains(name) else { continue }
            let p = try Support.nums(row[1])
            let x = DoubleDouble(hi: p[0], lo: p[1])
            let y = name == "sqrt" ? x : DoubleDouble(hi: p[2], lo: p[3])
            let value: DoubleDouble
            switch name {
            case "add": value = try XprecFft.add(x, y)
            case "sub": value = try XprecFft.sub(x, y)
            case "mul": value = try XprecFft.mul(x, y)
            case "div": value = try XprecFft.div(x, y)
            default: value = try XprecFft.sqrt(x)
            }
            try near(value, try Support.nums(row[3]), row[4], row[1])
            checked += 1
        }
        XCTAssertGreaterThanOrEqual(checked, 470, "scalar fixtures checked: \(checked)")
    }

    func testUncertaintyCasesAgreeBitForBit() throws {
        let ref = try Support.reference()
        for (n, one) in [(6, false), (5, false), (4, true)] {
            let x = Support.complexSamples(n)
            var std = one ? [0.125, 0.25] : [Double](repeating: 0, count: 2 * n)
            if !one { for i in 0..<n { std[2 * i] = Support.sd(i); std[2 * i + 1] = Support.sd(i + 3) } }
            for d in 0...1 {
                let direction = d == 0 ? -1 : 1
                let u = try XprecFft.fftU(x, stdDev: std, direction: direction)
                XCTAssertEqual(Support.bits(u.values + u.variances), ref["fft_u#\(n * 10 + d)"], "fft_u \(n) \(d)")
                XCTAssertEqual(u.values, try XprecFft.fft(x, direction: direction), "fft_u values")
            }
            let stdReal = one ? [0.125] : (0..<n).map { Support.sd($0) }
            let r = try XprecFft.rfftU(Support.realSamples(n, 2), stdDev: stdReal)
            XCTAssertEqual(Support.bits(r.values + r.variances), ref["rfft_u#\(n)"], "rfft_u \(n)")
            let z = try XprecFft.cztU(x, start: 0.125, step: 0.0625, count: 7, stdDev: std)
            XCTAssertEqual(Support.bits(z.values + z.variances), ref["czt_u#\(n)"], "czt_u \(n)")
            let zero = try XprecFft.fftU(x, stdDev: [0.0, 0.0])
            XCTAssertTrue(zero.variances.allSatisfy { $0 == 0.0 }, "zero uncertainty gives zero variance")
        }
        let cv = try XprecFft.convolveU(Support.realSamples(5, 3), Support.realSamples(3, 4),
                                        stdDevA: (0..<5).map { Support.sd($0) }, stdDevB: [0.0625])
        let cw = try Support.floats(try XCTUnwrap(ref["convolve_u#0"]))
        XCTAssertEqual(Support.bits(cv.values), Support.bits(Array(cw[0..<14])), "convolve_u values")
        XCTAssertEqual(Support.bits(cv.variances), Support.bits(Array(cw[14...])), "convolve_u variances")
        let h: [Double] = [4, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0]
        let dc = try XprecFft.deconvolveU(Support.realSamples(6, 5), h, stdDev: (0..<6).map { Support.sd($0) })
        let dw = try Support.floats(try XCTUnwrap(ref["deconvolve_u#0"]))
        XCTAssertEqual(Support.bits(dc.values), Support.bits(Array(dw[0..<12])), "deconvolve_u values")
        XCTAssertEqual(Support.bits(dc.variances), Support.bits(Array(dw[12..<18])), "deconvolve_u variances")
        XCTAssertEqual(Support.bits([dc.factor]), Support.bits(Array(dw[18...])), "deconvolve_u factor")
    }

    func testFloatFormsAgreeWithTheDoubleForms() throws {
        // The fixtures hold no Float data, so the Float forms are compared with the Double forms.
        let x = Support.complexSamples(8).map { Float($0) }
        XCTAssertEqual(try XprecFft.fft(x), try XprecFft.fft(x.map(Double.init)).map { Float($0) })
        let r = Support.realSamples(8, 1).map { Float($0) }
        XCTAssertEqual(try XprecFft.rfft(r), try XprecFft.rfft(r.map(Double.init)).map { Float($0) })
        XCTAssertEqual(try XprecFft.convolve(r, r), try XprecFft.convolve(r.map(Double.init), r.map(Double.init)).map { Float($0) })
        XCTAssertEqual(try XprecFft.czt(x, start: 0.125, step: 0.0625, count: 5),
                       try XprecFft.czt(x.map(Double.init), start: 0.125, step: 0.0625, count: 5).map { Float($0) })
        let back = try XprecFft.irfft(try XprecFft.rfft(r), n: 8)
        XCTAssertEqual(back.count, 16)
        for i in stride(from: 0, to: 16, by: 2) { XCTAssertEqual(back[i], r[i], accuracy: 1e-6) }
    }

    func testFunctionsWithNoReplayDataAreNamed() throws {
        let replayed: Set<String> = ["add", "sub", "mul", "div", "sqrt", "unit", "fft", "rfft", "convolve", "czt",
                                     "deconvolve", "fft_u", "rfft_u", "czt_u", "convolve_u", "deconvolve_u"]
        for name in try Support.headerFunctions() where !replayed.contains(name) {
            print("no replay data: \(name) (the fixtures hold no case for this function; the error test checks it)")
        }
    }
}
