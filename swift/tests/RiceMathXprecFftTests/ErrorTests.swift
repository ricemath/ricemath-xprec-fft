import Foundation
import RiceMathXprecFft
import XCTest

final class ErrorTests: XCTestCase {
    private func expect(_ kind: XprecFftErrorKind, _ name: String, _ call: () throws -> Void,
                        file: StaticString = #filePath, line: UInt = #line) {
        do {
            try call()
            XCTFail("no error for \(name)", file: file, line: line)
        } catch let error as XprecFftError {
            XCTAssertEqual(error.kind, kind, "kind for \(name)", file: file, line: line)
            XCTAssertEqual(error.argument, name, file: file, line: line)
            XCTAssertFalse(error.reason.isEmpty, "reason", file: file, line: line)
        } catch {
            XCTFail("wrong error type \(error)", file: file, line: line)
        }
    }

    func testRejectedInputsThrowTheRightKind() {
        let one: [Double] = [1, 0, 0, 0]
        expect(.invalidInput, "n") { _ = try XprecFft.unit(k: 1, n: 0) }
        expect(.invalidInput, "self") { _ = try XprecFft.sqrt(DoubleDouble(hi: -1)) }
        expect(.invalidInput, "x") { _ = try XprecFft.fft([]) }
        expect(.invalidInput, "direction") { _ = try XprecFft.fft([1, 0, 0, 0, 0, 0, 0, 0], direction: 0) }
        expect(.length, "x") { _ = try XprecFft.fft([1, 0, 0]) }
        expect(.invalidInput, "x") { _ = try XprecFft.fft([.nan, 0, 0, 0]) }
        expect(.invalidInput, "std_dev") { _ = try XprecFft.fftU(one, stdDev: [-1, 0]) }
        expect(.length, "std_dev") { _ = try XprecFft.fftU(one, stdDev: [1, 0, 0]) }
        expect(.invalidInput, "std_dev_a") {
            _ = try XprecFft.convolveU([1, 0], [1, 0], stdDevA: [-1], stdDevB: [0])
        }
        expect(.overflow, "k") { _ = try XprecFft.unit(k: -1, n: 4) }
        expect(.overflow, "count") { _ = try XprecFft.czt(one, start: 0, step: 1, count: -1) }
        expect(.invalidInput, "value") {
            _ = try XprecFft.amplitudePhaseUncertainty(
                ComplexDouble(re: DoubleDouble(hi: 0), im: DoubleDouble(hi: 0)), Variance(re: 1, im: 1))
        }
    }

    func testScalarsAndScratchLengths() throws {
        XCTAssertEqual(try XprecFft.unit(k: 1, n: 4).im.hi, 1.0, accuracy: 1e-30)
        XCTAssertGreaterThan(try XprecFft.fftScratchLen(8), 0)
        XCTAssertGreaterThan(try XprecFft.convolveScratchLen(5, 3), 0)
        XCTAssertGreaterThan(try XprecFft.cztScratchLen(5, count: 7), 0)
        XCTAssertGreaterThan(try XprecFft.deconvolveScratchLen(6), 0)
        XCTAssertTrue(try XprecFft.isFinite(try XprecFft.create(hi: 1.0, lo: 1e-20)))
        XCTAssertEqual(try XprecFft.hi(try XprecFft.fromDouble(2.5)), 2.5)
        XCTAssertEqual(try XprecFft.lo(try XprecFft.neg(try XprecFft.create(hi: 1.0, lo: 1e-20))), -1e-20)
    }

    func testPolarUncertaintyOfThreeFourFive() throws {
        let value = ComplexDouble(re: DoubleDouble(hi: 3), im: DoubleDouble(hi: 4))
        let polar = try XprecFft.amplitudePhaseUncertainty(value, Variance(re: 0.01, im: 0.01))
        XCTAssertEqual(polar.amplitude, 0.1, accuracy: 1e-12)
        XCTAssertEqual(polar.phase, 0.02, accuracy: 1e-12)
    }

    func testRealRoundTripAndErrorKindNumbers() throws {
        let x = Support.realSamples(8, 3)
        let back = try XprecFft.irfft(try XprecFft.rfft(x), n: 8)
        XCTAssertEqual(back.count, x.count)
        for i in stride(from: 0, to: x.count, by: 2) { XCTAssertEqual(back[i], x[i], accuracy: 1e-14) }
        XCTAssertEqual(XprecFftErrorKind.length.rawValue, 2)
    }

    func testFourThreadsGiveTheSameResult() throws {
        final class Flags: @unchecked Sendable {
            private let lock = NSLock()
            private var values = [Bool](repeating: false, count: 4)
            func set(_ i: Int, _ v: Bool) { lock.lock(); values[i] = v; lock.unlock() }
            var all: Bool { lock.lock(); defer { lock.unlock() }; return values.allSatisfy { $0 } }
        }
        let x = Support.complexSamples(12)
        let want = Support.bits(try XprecFft.fft(x))
        let flags = Flags()
        DispatchQueue.concurrentPerform(iterations: 4) { i in
            var same = true
            for _ in 0..<200 where Support.bits((try? XprecFft.fft(x)) ?? []) != want { same = false }
            flags.set(i, same)
        }
        XCTAssertTrue(flags.all, "thread result differs")
    }
}
