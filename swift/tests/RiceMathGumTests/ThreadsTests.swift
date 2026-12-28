import Dispatch
import Foundation
import RiceMathGum
import XCTest

private final class Collector: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [[Double]] = []

    func add(_ values: [Double]) {
        lock.lock()
        items.append(values)
        lock.unlock()
    }

    func all() -> [[Double]] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}

final class ThreadsTests: XCTestCase {
    private static func work() -> [Double] {
        (0..<2000).map { i in
            let z = Double(i) / 500.0 - 2.0
            let a = (try? Gum.normalCdf(z: z)) ?? .nan
            let b = (try? Gum.combinedStandardUncertainty(c: [z, 2.0], u: [0.1, 0.2])) ?? .nan
            return a + b
        }
    }

    func testFourThreadsGiveTheSameResults() {
        let expected = Self.work()
        let collector = Collector()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            collector.add(Self.work())
        }
        let results = collector.all()
        XCTAssertEqual(results.count, 4)
        for result in results {
            XCTAssertEqual(result, expected)
        }
        XCTAssertFalse(expected.contains { $0.isNaN })
    }
}
