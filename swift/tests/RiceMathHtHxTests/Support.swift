// Copyright (c) 2026 Kevin J. Rice
import Foundation
import XCTest

@testable import RiceMathHtHx

protocol ReplayBits {
    var replayBits: [String] { get }
}

enum ReplayError: Error {
    case unknownFunction(Int)
    case badArrangement(Double)
}

func bitStrings(_ bits: [UInt64]) -> [String] {
    bits.map { text in
        let digits = String(text, radix: 16)
        return String(repeating: "0", count: 16 - digits.count) + digits
    }
}

extension Double: ReplayBits {
    var replayBits: [String] { bitStrings([bitPattern]) }
}

// The 32-bit result is written as the 64-bit number that has the same value.
extension Float: ReplayBits {
    var replayBits: [String] { bitStrings([Double(self).bitPattern]) }
}

func arrangement(_ value: Double) throws -> Arrangement {
    guard let found = Arrangement(rawValue: Int32(truncatingIfNeeded: Int64(value))) else {
        throw ReplayError.badArrangement(value)
    }
    return found
}

func count(_ value: Double) -> UInt32 {
    let clamped = value.isNaN ? 0 : max(min(value, 2_147_483_647), -2_147_483_648)
    return UInt32(bitPattern: Int32(clamped))
}

/// The root of the repository, found from the place of this source file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

func readText(_ path: URL) throws -> String {
    try String(contentsOf: path, encoding: .utf8)
}

/// One row of the replay data.
struct ReplayRow {
    let single: Bool
    let function: Int
    let label: String
    let given: [Double]
    let want: String
    let status: String
    let field: String

    init?(_ line: String) {
        let part = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        guard part.count >= 8, let function = Int(part[2]) else { return nil }
        self.function = function
        single = part[1] == "f32"
        label = part[3]
        given = part[4] == "-" ? [] : part[4].split(separator: ",").map {
            Double(bitPattern: UInt64($0, radix: 16) ?? 0)
        }
        want = part[5]
        status = part[6]
        field = part[7]
    }

    /// Run the call and return status, field and result in the form of the data.
    func run() throws -> (String, String, String) {
        do {
            let bits = try replayCall(function, single: single, given)
            return ("0", "-", bits.joined(separator: ","))
        } catch let error as HtHxError {
            return (String(error.status), error.field.isEmpty ? "-" : error.field, "-")
        }
    }
}
