import RiceMathGum
import XCTest

final class ErrorsTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try Gum.combinedStandardUncertainty(c: [1.0], u: [-1.0])) { error in
            guard let e = error as? GumError else { return XCTFail("not a GumError: \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertFalse(e.field.isEmpty)
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testLengthMismatchIsInvalidInput() {
        XCTAssertThrowsError(try Gum.combinedStandardUncertainty(c: [1.0, 2.0], u: [1.0])) { error in
            XCTAssertEqual((error as? GumError)?.kind, .invalidInput)
        }
    }

    func testEmptyListIsAnError() {
        XCTAssertThrowsError(try Gum.combinedStandardUncertainty(c: [Double](), u: [Double]())) { error in
            XCTAssertNotNil(error as? GumError)
        }
    }

    func testFloatFormThrows() {
        XCTAssertThrowsError(try Gum.normalQuantile(p: Float(2.0))) { error in
            XCTAssertEqual((error as? GumError)?.kind, .invalidInput)
        }
    }

    func testErrorKindNameAndVersion() {
        XCTAssertEqual(Gum.errorKindName(code: 1), "invalid_input")
        XCTAssertFalse(Gum.version().isEmpty)
    }

    func testResultsOfTheDocumentedExample() throws {
        XCTAssertEqual(try Gum.combinedStandardUncertainty(c: [3.0, 2.0], u: [0.1, 0.2]), 0.5, accuracy: 1e-12)
        XCTAssertEqual(try Gum.coverageFactor(p: 0.95, nu: 10.0), 2.228138851986275, accuracy: 1e-12)
    }

    func testOutputBufferFunctions() throws {
        let limits = try Gum.acceptanceLimitsGuarded(lower: 0.0, upper: 10.0, w: 1.0)
        XCTAssertEqual(limits, [1.0, 9.0])
        var values: [Double] = [3.0, 1.0, 2.0, 5.0, 4.0]
        let summary = try Gum.mcSummary(values: &values, p: 0.95)
        XCTAssertEqual(summary.mean, 3.0, accuracy: 1e-12)
        XCTAssertEqual(values, [1.0, 2.0, 3.0, 4.0, 5.0])
        let decision = try Gum.conformityDecision(
            y: 5.0, u: 0.1, lower: 0.0, upper: 10.0, rule: .simpleAcceptance, parameter: 0.0)
        XCTAssertTrue(decision.accept)
        XCTAssertEqual(try Gum.scoreClass(score: 0.5, kind: .z), .satisfactory)
    }
}
