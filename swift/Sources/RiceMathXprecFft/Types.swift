/// The kind of an error that the C library reports.
public enum XprecFftErrorKind: Int32, Sendable {
    case invalidInput = 1
    case length = 2
    case overflow = 3
    case nullPointer = 4
    case internalFault = 5
}

/// An error of the library: its kind, the name of the argument and the reason.
public struct XprecFftError: Error, Sendable, Equatable {
    public let kind: XprecFftErrorKind
    public let argument: String
    public let reason: String

    public init(kind: XprecFftErrorKind, argument: String, reason: String) {
        self.kind = kind
        self.argument = argument
        self.reason = reason
    }
}

/// A number of about 32 digits: the sum of `hi` and `lo`.
public struct DoubleDouble: Sendable, Equatable {
    public var hi: Double
    public var lo: Double

    public init(hi: Double, lo: Double = 0.0) {
        self.hi = hi
        self.lo = lo
    }
}

/// A complex number with two `DoubleDouble` parts.
public struct ComplexDouble: Sendable, Equatable {
    public var re: DoubleDouble
    public var im: DoubleDouble

    public init(re: DoubleDouble, im: DoubleDouble) {
        self.re = re
        self.im = im
    }
}

/// The variance of a complex value: `re`, `im` and the covariance `cov`, in squared units.
public struct Variance: Sendable, Equatable {
    public var re: Double
    public var im: Double
    public var cov: Double

    public init(re: Double, im: Double, cov: Double = 0.0) {
        self.re = re
        self.im = im
        self.cov = cov
    }
}

/// A result with variances. `variances` has 3 numbers (`re`, `im`, `cov`) for each complex
/// value, or one number for each real value.
public struct Uncertain: Sendable, Equatable {
    public let values: [Double]
    public let variances: [Double]
}

/// The result of a deconvolution. `variances` is empty when the call has no standard deviation.
public struct Deconvolution: Sendable, Equatable {
    public let values: [Double]
    public let factor: Double
    public let variances: [Double]
}

/// The standard deviation of the amplitude, and of the phase in radians.
public struct PolarUncertainty: Sendable, Equatable {
    public let amplitude: Double
    public let phase: Double
}
