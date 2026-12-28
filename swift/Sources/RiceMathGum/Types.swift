// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_gum.h.

import CRiceMathGum

/// The kind of an error of the library.
public enum GumErrorKind: Int, Sendable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
}

/// An error of the library. `field` and `reason` are empty when the library gives no detail.
public struct GumError: Error, Sendable, Equatable {
    /// The status code of the C library.
    public let code: Int32
    /// The kind of the error.
    public let kind: GumErrorKind
    /// The position of the input that is wrong, or -1 when there is none.
    public let position: Int
    /// The name of the input that is wrong.
    public let field: String
    /// What is wrong.
    public let reason: String

    init(code: Int32, detail: rm_gum_error_detail) {
        self.code = code
        self.kind = GumErrorKind(rawValue: Int(code & 255)) ?? .unknownError
        self.position = Int(code >> 8) - 1
        self.field = text(of: detail.field)
        self.reason = text(of: detail.reason)
    }
}

/// A rule for a conformity decision.
public enum Rule: Int32, Sendable {
    case simpleAcceptance = 0
    case guardBand = 1
    case minProbability = 2
}

/// The kind of a laboratory comparison score.
public enum ScoreKind: Int32, Sendable {
    case en = 0
    case zeta = 1
    case z = 2
    case zPrime = 3
}

/// The class of a score.
public enum ScoreClass: Int32, Sendable {
    case satisfactory = 0
    case questionable = 1
    case unsatisfactory = 2
}

/// A summary of Monte Carlo values: the mean, the standard uncertainty and two ranges.
public struct McSummaryValues: Sendable, Equatable {
    public let mean: Double
    public let standardUncertainty: Double
    public let symmetricLow: Double
    public let symmetricHigh: Double
    public let shortestLow: Double
    public let shortestHigh: Double

    init(_ c: rm_gum_mc_summary_values) {
        mean = c.mean
        standardUncertainty = c.standard_uncertainty
        symmetricLow = c.symmetric_low
        symmetricHigh = c.symmetric_high
        shortestLow = c.shortest_low
        shortestHigh = c.shortest_high
    }
}

/// The single precision form of `McSummaryValues`.
public struct McSummaryValuesFloat: Sendable, Equatable {
    public let mean: Float
    public let standardUncertainty: Float
    public let symmetricLow: Float
    public let symmetricHigh: Float
    public let shortestLow: Float
    public let shortestHigh: Float

    init(_ c: rm_gum_mc_summary_values_f32) {
        mean = c.mean
        standardUncertainty = c.standard_uncertainty
        symmetricLow = c.symmetric_low
        symmetricHigh = c.symmetric_high
        shortestLow = c.shortest_low
        shortestHigh = c.shortest_high
    }
}

func text<T>(of tuple: T) -> String {
    withUnsafeBytes(of: tuple) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
}

func check(_ status: Int32, _ detail: rm_gum_error_detail) throws {
    if status != 0 {
        throw GumError(code: status, detail: detail)
    }
}

/// The functions of the library.
public enum Gum {
    /// Calls `rm_gum_version`.
    public static func version() -> String {
        String(cString: rm_gum_version())
    }

    /// Calls `rm_gum_error_kind`.
    public static func errorKind(code: Int32) -> Int32 {
        rm_gum_error_kind(code)
    }

    /// Calls `rm_gum_error_kind_name`.
    public static func errorKindName(code: Int32) -> String {
        String(cString: rm_gum_error_kind_name(code))
    }
}
