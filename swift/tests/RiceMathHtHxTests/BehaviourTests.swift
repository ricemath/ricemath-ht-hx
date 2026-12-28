// Copyright (c) 2026 Kevin J. Rice
import Foundation
import XCTest

@testable import RiceMathHtHx

/// Errors, notes and the measured forms.
final class BehaviourTests: XCTestCase {
    func testBadInputThrowsWithFieldAndPosition() {
        XCTAssertThrowsError(try counterflowEffectiveness(ntu: -1.0, cr: 1.0)) { error in
            guard let found = error as? HtHxError else { return XCTFail("wrong error type") }
            XCTAssertEqual(found.kind, .invalidInput)
            XCTAssertEqual(found.field, "ntu")
            XCTAssertEqual(found.inputPosition, 0)
            XCTAssertFalse(found.reason.isEmpty)
            XCTAssertTrue(found.description.hasPrefix("invalid_input in input ntu (position 0)"))
        }
    }

    func testNanInputThrowsInFloatForm() {
        XCTAssertThrowsError(try counterflowEffectiveness(ntu: Float.nan, cr: 0.5)) { error in
            XCTAssertEqual((error as? HtHxError)?.kind, .invalidInput)
        }
    }

    func testSecondInputIsPositionOne() {
        XCTAssertThrowsError(try counterflowEffectiveness(ntu: 1.0, cr: 2.0)) { error in
            XCTAssertEqual((error as? HtHxError)?.inputPosition, 1)
            XCTAssertEqual((error as? HtHxError)?.field, "cr")
        }
    }

    func testDoubleAndFloatAgree() throws {
        let wide = try counterflowEffectiveness(ntu: 1.0, cr: 0.5)
        let narrow = try counterflowEffectiveness(ntu: Float(1.0), cr: Float(0.5))
        XCTAssertEqual(wide, Double(narrow), accuracy: 1e-6)
    }

    func testMeasuredValueEqualsPlainValueAndHasStdDev() throws {
        let plain = try counterflowEffectiveness(ntu: 1.0, cr: 0.5)
        let measured = try counterflowEffectiveness(
            ntu: Measured(1.0, stdDev: 0.1), cr: Measured(0.5, stdDev: 0.0))
        XCTAssertEqual(measured.value, plain, accuracy: 1e-12)
        XCTAssertGreaterThan(measured.stdDev, 0)
        XCTAssertNil(measured.note)
    }

    func testMeasuredBadStdDevThrows() {
        XCTAssertThrowsError(try counterflowEffectiveness(
            ntu: Measured(1.0, stdDev: -1.0), cr: Measured(0.5, stdDev: 0.0))) { error in
            XCTAssertEqual((error as? HtHxError)?.field, "std_dev")
        }
    }

    func testStructResultsAndTwoValueResults() throws {
        let rating = try rate(
            arrangement: .counterflow, shellPasses: 1,
            tHotIn: 400.0, tColdIn: 300.0, cHot: 10.0, cCold: 20.0, ua: 15.0)
        XCTAssertGreaterThan(rating.duty, 0)
        let pair = try pAndR(tIn: 400.0, tOut: 330.0, tOtherIn: 300.0, tOtherOut: 320.0)
        XCTAssertTrue(pair.p.isFinite && pair.r.isFinite)
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(version().isEmpty)
    }
}
