// Copyright (c) 2026 Kevin J. Rice
import CRiceMathHtHx

/// The kind of an error that the library reports.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
}

/// The error that a call throws when the library rejects it.
public struct HtHxError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The place of the input at fault, counted from 0, or nil when no input is named.
    public let inputPosition: Int?
    /// The name of the input at fault, or an empty text.
    public let field: String
    /// A short text that says why the call failed.
    public let reason: String
    /// The status number of the C call: kind + 256 * (position + 1).
    public let status: Int32

    public var description: String {
        var text = String(cString: rm_hx_error_kind_name(status))
        if let position = inputPosition {
            text += " in input \(field) (position \(position))"
        }
        return reason.isEmpty ? text : text + ": " + reason
    }
}

func fixedText<T>(_ storage: T) -> String {
    withUnsafeBytes(of: storage) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func throwIfFailed(_ status: Int32, _ detail: rm_hx_error_detail) throws {
    if status == 0 {
        return
    }
    let kind = ErrorKind(rawValue: rm_hx_error_kind(status)) ?? .unknownError
    let position = Int(status >> 8) - 1
    throw HtHxError(
        kind: kind,
        inputPosition: position >= 0 ? position : nil,
        field: fixedText(detail.field),
        reason: fixedText(detail.reason),
        status: status
    )
}

/// The version of the C library.
public func version() -> String {
    String(cString: rm_hx_version())
}

/// The heat exchanger arrangement for the calls that take one.
public enum Arrangement: Int32, Sendable {
    case counterflow = 0
    case parallelFlow = 1
    case shellTube = 2
    case crossflowUnmixed = 3
    case crossflowCmaxMixed = 4
    case crossflowCminMixed = 5
    case crossflowBothMixed = 6
}

/// The kind of a note on a result with a standard deviation.
public enum NoteKind: Sendable {
    case nearLimit
    case unavailable
    case other
}

/// A note on a result: the library asks you to read it.
public struct Note: Sendable {
    /// The kind of the note.
    public let kind: NoteKind
    /// The place of the input that the note names, counted from 0, or nil.
    public let inputPosition: Int?
    /// A short text for the note.
    public let text: String

    init(_ code: Int32) {
        switch code & 255 {
        case 1: kind = .nearLimit
        case 2: kind = .unavailable
        default: kind = .other
        }
        let position = Int(code >> 8) - 1
        inputPosition = position >= 0 ? position : nil
        text = String(cString: rm_ht_hx_note_text(code))
    }
}

/// A value with its standard deviation, as input.
public struct Measured: Sendable {
    public let value: Double
    public let stdDev: Double

    public init(_ value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    var raw: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A value with its standard deviation, as input (32-bit form).
public struct MeasuredFloat: Sendable {
    public let value: Float
    public let stdDev: Float

    public init(_ value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    var raw: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and its note. Read `note` after each call.
public struct MeasuredResult: Sendable {
    public let value: Double
    public let stdDev: Double
    /// nil when there is nothing to report.
    public let note: Note?

    init(_ raw: rm_measured_out) {
        value = raw.value
        stdDev = raw.std_dev
        note = raw.note == 0 ? nil : Note(raw.note)
    }
}

/// A result with its standard deviation and its note (32-bit form).
public struct MeasuredResultFloat: Sendable {
    public let value: Float
    public let stdDev: Float
    /// nil when there is nothing to report.
    public let note: Note?

    init(_ raw: rm_measured_out_f32) {
        value = raw.value
        stdDev = raw.std_dev
        note = raw.note == 0 ? nil : Note(raw.note)
    }
}
