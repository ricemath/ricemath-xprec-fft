import CRiceMathXprecFft

typealias CDouble = rm_xprecfft_double
typealias CComplex = rm_xprecfft_complex
typealias CDetail = UnsafeMutablePointer<rm_xprecfft_detail>

let zeroDouble = CDouble(hi: 0, lo: 0)
let zeroComplex = CComplex(re: zeroDouble, im: zeroDouble)

/// Owns the memory that one call gives to the C library. It frees the memory at the end.
final class Arena {
    private var blocks: [UnsafeMutableRawPointer] = []

    func input<T>(_ values: [T], _ zero: T) -> UnsafeMutablePointer<T> {
        let pointer = output(values.count, zero)
        for (index, value) in values.enumerated() {
            pointer[index] = value
        }
        return pointer
    }

    func output<T>(_ count: Int, _ zero: T) -> UnsafeMutablePointer<T> {
        let size = max(1, count)
        let pointer = UnsafeMutablePointer<T>.allocate(capacity: size)
        pointer.initialize(repeating: zero, count: size)
        blocks.append(UnsafeMutableRawPointer(pointer))
        return pointer
    }

    func read<T>(_ pointer: UnsafeMutablePointer<T>, _ count: Int) -> [T] {
        Array(UnsafeBufferPointer(start: pointer, count: count))
    }

    deinit {
        for block in blocks {
            block.deallocate()
        }
    }
}

/// Runs one C call and turns a failure status into an error.
func invoke(_ body: (CDetail) -> Int32) throws {
    var detail = rm_xprecfft_detail()
    let status = body(&detail)
    if status == 0 {
        return
    }
    func text<T>(_ tuple: T) -> String {
        withUnsafeBytes(of: tuple) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
    }
    let kind = XprecFftErrorKind(rawValue: detail.kind) ?? .internalFault
    throw XprecFftError(kind: kind, argument: text(detail.name), reason: text(detail.reason))
}

func requireMultiple(_ values: [Double], _ width: Int, _ name: String) throws {
    if values.count % width != 0 {
        throw XprecFftError(kind: .length, argument: name, reason: "wrong length")
    }
}

func requireUnsigned(_ value: Int, _ name: String) throws {
    if value < 0 {
        throw XprecFftError(kind: .overflow, argument: name, reason: "value does not fit")
    }
}

func toDoubleDoubles(_ x: [Double]) -> [CDouble] {
    stride(from: 0, to: x.count - 1, by: 2).map { CDouble(hi: x[$0], lo: x[$0 + 1]) }
}

func fromDoubleDoubles(_ x: [CDouble]) -> [Double] {
    x.flatMap { [$0.hi, $0.lo] }
}

func toComplexes(_ x: [Double]) -> [CComplex] {
    stride(from: 0, to: x.count - 3, by: 4).map {
        CComplex(re: CDouble(hi: x[$0], lo: x[$0 + 1]), im: CDouble(hi: x[$0 + 2], lo: x[$0 + 3]))
    }
}

func fromComplexes(_ x: [CComplex]) -> [Double] {
    x.flatMap { [$0.re.hi, $0.re.lo, $0.im.hi, $0.im.lo] }
}

func toStdDevs(_ x: [Double]) -> [rm_xprecfft_std_dev] {
    stride(from: 0, to: x.count - 1, by: 2).map { rm_xprecfft_std_dev(re: x[$0], im: x[$0 + 1]) }
}

func fromVariances(_ x: [rm_xprecfft_variance]) -> [Double] {
    x.flatMap { [$0.re, $0.im, $0.cov] }
}

let zeroStdDev = rm_xprecfft_std_dev(re: 0, im: 0)
let zeroVariance = rm_xprecfft_variance(re: 0, im: 0, cov: 0)
