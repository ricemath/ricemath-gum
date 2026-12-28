import Foundation
import XCTest

/// The root of the repository. The gate sets RICEMATH_GUM_ROOT; a missing variable is a failure.
func repositoryRoot() throws -> URL {
    let value = try XCTUnwrap(
        ProcessInfo.processInfo.environment["RICEMATH_GUM_ROOT"],
        "the variable RICEMATH_GUM_ROOT is not set")
    return URL(fileURLWithPath: value, isDirectory: true)
}

func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

/// The names of the C functions of the header, with and without the _f32 form.
func headerFunctionNames() throws -> [String] {
    let text = try readText(try repositoryRoot().appendingPathComponent("capi/include/ricemath_gum.h"))
    let pattern = try NSRegularExpression(
        pattern: #"^(?:int32_t|const char \*)\s*(rm_gum_\w+)\("#, options: [.anchorsMatchLines])
    let range = NSRange(text.startIndex..., in: text)
    return pattern.matches(in: text, range: range).compactMap { match in
        Range(match.range(at: 1), in: text).map { String(text[$0]) }
    }
}
