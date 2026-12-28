// Copyright (c) 2026 Kevin J. Rice
import Foundation
import XCTest

@testable import RiceMathHtHx

/// Each function of the C headers has a call in the wrapper or a line with its reason.
final class CoverageTests: XCTestCase {
    static func headerNames() throws -> [String] {
        var names: [String] = []
        for header in ["ricemath_hx.h", "ricemath_ht_hx_uncertain.h"] {
            let text = try readText(repositoryRoot.appendingPathComponent("capi/include/" + header))
            for line in text.split(separator: "\n") {
                for prefix in ["int32_t ", "const char *"] where line.hasPrefix(prefix) {
                    let name = line.dropFirst(prefix.count).prefix { $0 != "(" }
                    if name.hasPrefix("rm_") { names.append(String(name)) }
                }
            }
        }
        return names
    }

    static func wrapperText() throws -> String {
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathHtHx")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.sorted()
            .map { try readText(folder.appendingPathComponent($0)) }.joined(separator: "\n")
    }

    static func leftOut() throws -> [String: String] {
        let text = try readText(repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv"))
        var table: [String: String] = [:]
        for line in text.split(separator: "\n") {
            let part = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(part.count, 2, "a line of not-in-this-package.tsv needs a function and a reason")
            if part.count == 2 { table[part[0]] = part[1] }
        }
        return table
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the headers")
        let wrapper = try Self.wrapperText()
        let left = try Self.leftOut()
        var missing: [String] = []
        for name in names where !wrapper.contains(name + "(") && left[name] == nil {
            missing.append(name)
        }
        XCTAssertEqual(missing, [], "no Swift call and no line in not-in-this-package.tsv")
    }

    func testLeftOutLinesNameRealFunctionsWithReasons() throws {
        let names = Set(try Self.headerNames())
        for (name, reason) in try Self.leftOut() {
            XCTAssertTrue(names.contains(name), "\(name) is not in the headers")
            XCTAssertFalse(reason.trimmingCharacters(in: .whitespaces).isEmpty)
            XCTAssertFalse(try Self.wrapperText().contains(name + "("), "\(name) has a call and a line")
        }
    }
}
