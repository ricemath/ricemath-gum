import Foundation
import RiceMathGum
import XCTest

/// Replays tests/fixtures/values.tsv and values_f32.tsv for the functions that take numbers and
/// lists, with the bounds of the Java replay test.
final class ReplayTests: XCTestCase {
    typealias Call = (_ variant: String, _ n: Int, _ a: [Double], _ single: Bool) throws -> Double

    private static func num(_ s: String) -> Double {
        switch s.lowercased() {
        case "nan": return .nan
        case "inf", "+inf": return .infinity
        case "-inf": return -.infinity
        default: return Double(s) ?? .nan
        }
    }

    private static func numbers(_ s: String) -> [Double] {
        s == "-" || s.isEmpty ? [] : s.split(separator: ",", omittingEmptySubsequences: false).map { num(String($0)) }
    }

    private static func part(_ a: [Double], _ from: Int, _ to: Int) -> [Double] {
        let hi = min(to, a.count)
        return from < hi ? Array(a[from..<hi]) : []
    }

    private static func fl(_ a: [Double]) -> [Float] { a.map { Float($0) } }

    // swiftlint:disable function_body_length
    private static func calls() -> [String: Call] {
        var m: [String: Call] = [:]
        m["normal_cdf"] = { _, _, a, s in
            try s ? Double(Gum.normalCdf(z: Float(a[0]))) : Gum.normalCdf(z: a[0]) }
        m["normal_quantile"] = { _, _, a, s in
            try s ? Double(Gum.normalQuantile(p: Float(a[0]))) : Gum.normalQuantile(p: a[0]) }
        m["student_t_cdf"] = { _, _, a, s in
            try s ? Double(Gum.studentTCdf(t: Float(a[0]), nu: Float(a[1]))) : Gum.studentTCdf(t: a[0], nu: a[1]) }
        m["student_t_quantile"] = { _, _, a, s in
            try s ? Double(Gum.studentTQuantile(p: Float(a[0]), nu: Float(a[1])))
                : Gum.studentTQuantile(p: a[0], nu: a[1]) }
        m["coverage_factor"] = { _, _, a, s in
            try s ? Double(Gum.coverageFactor(p: Float(a[0]), nu: Float(a[1]))) : Gum.coverageFactor(p: a[0], nu: a[1]) }
        m["coverage_probability"] = { _, _, a, s in
            try s ? Double(Gum.coverageProbability(k: Float(a[0]), nu: Float(a[1])))
                : Gum.coverageProbability(k: a[0], nu: a[1]) }
        m["expanded_uncertainty"] = { _, _, a, s in
            try s ? Double(Gum.expandedUncertainty(uC: Float(a[0]), p: Float(a[1]), nu: Float(a[2])))
                : Gum.expandedUncertainty(uC: a[0], p: a[1], nu: a[2]) }
        m["type_b_degrees_of_freedom"] = { _, _, a, s in
            try s ? Double(Gum.typeBDegreesOfFreedom(relativeUncertainty: Float(a[0])))
                : Gum.typeBDegreesOfFreedom(relativeUncertainty: a[0]) }
        m["uniform_open"] = { v, _, _, s in
            let bits = try XCTUnwrap(UInt64(v.dropFirst()), "bad variant \(v)")
            return try s ? Double(Gum.uniformOpenFloat(bits: bits)) : Gum.uniformOpen(bits: bits)
        }
        m["combined_standard_uncertainty"] = { _, n, a, s in
            try s ? Double(Gum.combinedStandardUncertainty(c: fl(part(a, 0, n)), u: fl(part(a, n, a.count))))
                : Gum.combinedStandardUncertainty(c: part(a, 0, n), u: part(a, n, a.count)) }
        m["combined_standard_uncertainty_covariance"] = { _, n, a, s in
            try s ? Double(Gum.combinedStandardUncertaintyCovariance(c: fl(part(a, 0, n)), v: fl(part(a, n, a.count))))
                : Gum.combinedStandardUncertaintyCovariance(c: part(a, 0, n), v: part(a, n, a.count)) }
        m["combined_standard_uncertainty_correlated"] = { _, n, a, s in
            let e = min(2 * n, a.count)
            return try s
                ? Double(Gum.combinedStandardUncertaintyCorrelated(
                    c: fl(part(a, 0, n)), u: fl(part(a, n, e)), r: fl(part(a, e, a.count))))
                : Gum.combinedStandardUncertaintyCorrelated(
                    c: part(a, 0, n), u: part(a, n, e), r: part(a, e, a.count))
        }
        m["effective_degrees_of_freedom"] = { _, n, a, s in
            let e = min(2 * n, a.count)
            return try s
                ? Double(Gum.effectiveDegreesOfFreedom(
                    c: fl(part(a, 0, n)), u: fl(part(a, n, e)), nu: fl(part(a, e, a.count))))
                : Gum.effectiveDegreesOfFreedom(c: part(a, 0, n), u: part(a, n, e), nu: part(a, e, a.count))
        }
        return m
    }

    private static func errorOf(_ want: String, _ e: GumError) -> String? {
        if want.hasPrefix("InvalidInput:") {
            let field = String(want.dropFirst("InvalidInput:".count))
            return e.kind == .invalidInput && e.field == field ? nil : "expected \(want), got \(e.kind) \(e.field)"
        }
        let kind: GumErrorKind = want == "NoValue" ? .noValue : .noConvergence
        return e.kind == kind ? nil : "expected \(want), got \(e.kind)"
    }

    private struct Row {
        let id: String
        let f: [String]
        let col: [String: Int]
        func get(_ name: String) -> String { f[col[name] ?? 0] }
    }

    private static func check(_ row: Row, _ call: Call, _ single: Bool, _ eps: Double) -> [String] {
        let n = row.get("n")
        let want = row.get("error")
        var y = Double.nan
        do {
            y = try call(row.get("variant"), n == "-" ? 0 : Int(n) ?? 0, numbers(row.get("args")), single)
        } catch let e as GumError {
            if want == "-" { return ["\(row.id): unexpected \(e)"] }
            return errorOf(want, e).map { ["\(row.id): \($0)"] } ?? []
        } catch {
            return ["\(row.id): unexpected \(error)"]
        }
        if want != "-" { return ["\(row.id): expected \(want), got \(y)"] }
        let o = num(row.get("o"))
        if o.isInfinite { return y == o ? [] : ["\(row.id): infinite oracle \(o), got \(y)"] }
        let unit = num(row.get("scale")) * (row.get("unit") == "eps" ? eps : 1.0)
        let bound = num(row.get("k")) * unit
        var failures: [String] = []
        let exact = bound <= 0 && y.bitPattern == o.bitPattern
        if !exact && !(abs(y - o) <= bound) { failures.append("\(row.id): got \(y) oracle \(o) bound \(bound)") }
        let xs = row.get("x")
        if xs != "-" {
            let x = num(xs)
            if !(abs(y - x) <= bound + abs(x - o)) { failures.append("\(row.id): route X got \(y) x \(x)") }
        }
        return failures
    }

    private func replay(_ name: String, single: Bool, _ calls: [String: Call], _ failures: inout [String]) throws -> (Int, Set<String>) {
        let text = try readText(try repositoryRoot().appendingPathComponent("tests/fixtures/\(name)"))
        let eps = single ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var col: [String: Int] = [:]
        var rows = 0
        var seen = Set<String>()
        for line in text.split(separator: "\n", omittingEmptySubsequences: true) where !line.hasPrefix("#") {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if col.isEmpty {
                for (i, c) in f.enumerated() { col[c] = i }
                continue
            }
            let function = f[col["function"] ?? 0]
            guard let call = calls[function] else { continue }
            rows += 1
            seen.insert(function)
            let row = Row(id: "\(name) \(f[0]) \(f[1]) args=\(f[col["args"] ?? 0])", f: f, col: col)
            failures += Self.check(row, call, single, eps)
        }
        for function in calls.keys where !seen.contains(function) { failures.append("\(name): no rows of \(function)") }
        return (rows, seen)
    }

    func testReplayInDoubleAndFloat() throws {
        var failures: [String] = []
        let calls = Self.calls()
        let (a, _) = try replay("values.tsv", single: false, calls, &failures)
        let (b, _) = try replay("values_f32.tsv", single: true, calls, &failures)
        XCTAssertGreaterThan(a, 0)
        XCTAssertGreaterThan(b, 0)
        XCTAssertTrue(failures.isEmpty, "\(failures.count) rows failed:\n" + failures.prefix(40).joined(separator: "\n"))
        let wrapped = Set(try headerFunctionNames().map { $0.replacingOccurrences(of: "rm_gum_", with: "") }
            .filter { !$0.hasSuffix("_f32") })
        for name in wrapped.subtracting(calls.keys).sorted() {
            print("no replay data: \(name): the Java replay has no rows of this function")
        }
        print("ReplayTests ok: \(a) f64 rows, \(b) f32 rows")
    }
}
