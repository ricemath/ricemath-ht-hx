// Copyright (c) 2026 Kevin J. Rice
import Foundation
import XCTest

@testable import RiceMathHtHx

/// The results of the replay data are the same bit for bit, as in the Java replay test.
final class ReplayTests: XCTestCase {
    static func rows() throws -> (rows: [ReplayRow], end: Int) {
        guard let path = ProcessInfo.processInfo.environment["HX_RESULTS"] else {
            throw ReplayError.unknownFunction(-1)
        }
        var rows: [ReplayRow] = []
        var end = -1
        for line in try readText(URL(fileURLWithPath: path)).split(separator: "\n") {
            if line.hasPrefix("END ") {
                end = Int(line.dropFirst(4)) ?? -1
            } else if let row = ReplayRow(String(line)) {
                rows.append(row)
            }
        }
        return (rows, end)
    }

    func testReplayAgreesAtTheToleranceOfTheJavaTest() throws {
        let (rows, end) = try Self.rows()
        XCTAssertEqual(rows.count, end, "row count differs from END")
        var seen = Set<String>()
        var differences = 0
        for row in rows where row.function < REPLAY_COUNT {
            seen.insert("\(row.single):\(row.function)")
            let (status, field, bits) = try row.run()
            if status != row.status || field != row.field || bits != row.want {
                differences += 1
                if differences <= 10 {
                    XCTFail("difference at \(row.label): got \(status) \(field) \(bits) want \(row.status) \(row.field) \(row.want)")
                }
            }
        }
        XCTAssertEqual(differences, 0)
        XCTAssertEqual(seen.count, 2 * REPLAY_COUNT, "a function has no row in both precisions")
    }

    func testFunctionsWithNoReplayDataAreNamed() throws {
        let wrapped = try readText(repositoryRoot.appendingPathComponent("swift/Sources/RiceMathHtHx/Plain.swift"))
        let names = wrapped.split(separator: "\n").compactMap { line -> String? in
            guard line.hasPrefix("public func ") else { return nil }
            return String(line.dropFirst(12).prefix { $0 != "(" })
        }
        let uncovered = Set(names).subtracting(replayNames)
        for name in uncovered.sorted() {
            print("no replay data: \(name): the data file has no rows for this function")
        }
        XCTAssertFalse(names.isEmpty)
    }

    func testFourThreadsGiveTheSameResults() async throws {
        let (rows, _) = try Self.rows()
        let subset = rows.filter { $0.function < REPLAY_COUNT }.prefix(400)
        let expected = try subset.map { try $0.run() }.map { "\($0.0)|\($0.1)|\($0.2)" }
        XCTAssertFalse(expected.isEmpty)
        let results = try await withThrowingTaskGroup(of: [String].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    try subset.map { try $0.run() }.map { "\($0.0)|\($0.1)|\($0.2)" }
                }
            }
            var all: [[String]] = []
            for try await one in group { all.append(one) }
            return all
        }
        for one in results {
            XCTAssertEqual(one, expected)
        }
    }
}
