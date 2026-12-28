import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Each C function has a call in the wrapper or a line in not-in-this-package.tsv.
    func testEveryHeaderFunctionIsWrappedOrNamedInTheList() throws {
        let root = try repositoryRoot()
        let names = try headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "the header has no function name")
        let sources = root.appendingPathComponent("swift/Sources/RiceMathGum")
        let files = try FileManager.default.contentsOfDirectory(atPath: sources.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "the wrapper has no source file")
        var wrapper = ""
        for file in files {
            wrapper += try readText(sources.appendingPathComponent(file))
        }
        let list = try readText(root.appendingPathComponent("swift/not-in-this-package.tsv"))
        var listed = Set<String>()
        for line in list.split(separator: "\n") where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(parts.count, 2, "a line of the list needs a function and a reason: \(line)")
            if parts.count == 2 {
                XCTAssertFalse(parts[1].isEmpty, "no reason for \(parts[0])")
                listed.insert(String(parts[0]))
            }
        }
        for name in names {
            XCTAssertTrue(
                wrapper.contains("\(name)(") || listed.contains(name),
                "the function \(name) has no Swift call and no line in not-in-this-package.tsv")
            if wrapper.contains("\(name)(") && listed.contains(name) {
                XCTFail("the function \(name) has a Swift call and is on the list")
            }
        }
        for name in listed {
            XCTAssertTrue(names.contains(name), "the list names \(name), which is not in the header")
        }
    }

    /// A generated source file says DO NOT EDIT in its first 3 lines.
    func testGeneratedFilesSayDoNotEdit() throws {
        let root = try repositoryRoot()
        let sources = root.appendingPathComponent("swift/Sources/RiceMathGum")
        let files = try FileManager.default.contentsOfDirectory(atPath: sources.path)
        XCTAssertFalse(files.isEmpty)
        for file in files {
            let head = try readText(sources.appendingPathComponent(file))
                .split(separator: "\n", omittingEmptySubsequences: false).prefix(3)
            XCTAssertTrue(head.contains { $0.contains("DO NOT EDIT") }, "\(file) lacks DO NOT EDIT")
        }
    }
}
