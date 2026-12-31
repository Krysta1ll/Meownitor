import Foundation

/// What is measured, described once. The chart on the overview, the menu bar, the small window, the floating rod, the rules that
/// ring and the history all follow from this; to measure something new is one description and the source that gives its readings.
public struct Measure: Codable, Equatable, Identifiable, Sendable {
    public enum Shape: String, Codable, Sendable {
        /// Over time.
        case course
        /// A whole and what is taken of it.
        case split
        /// The largest of many, in order.
        case bars
        /// Many of a kind side by side.
        case columns
    }

    public var id: String
    public var name: String
    /// percent, bytes, rate, celsius, minutes, heat, money:CODE, or a word that is written after the number.
    public var unit: String
    public var shape: Shape
    /// The ends of its scale; without an upper one it finds its own.
    public var least: Double?
    public var most: Double?
    public var ink: String
    /// Seconds from one reading to the next.
    public var every: Double
    /// Its size on the overview at first, and whether it stands there without being asked for.
    public var wide: Int
    public var high: Int
    public var shown: Bool
    /// The place that has more about it.
    public var opens: String

    public init(_ id: String, _ name: String, unit: String, shape: Shape = .course, least: Double? = 0, most: Double? = nil, ink: String = "",
                every: Double = 2, wide: Int = 1, high: Int = 1, shown: Bool = true, opens: String = "") {
        (self.id, self.name, self.unit, self.shape, self.least, self.most, self.ink) = (id, name, unit, shape, least, most, ink)
        (self.every, self.wide, self.high, self.shown, self.opens) = (every, wide, high, shown, opens)
    }

    /// One figure that rises and falls: what can stand in the menu bar and have a rule.
    public var isFigure: Bool { shape == .course || shape == .split }
}

/// Something with a name: how much, and in what; or in words.
public struct Fact: Equatable, Sendable {
    public var name: String
    public var value: Double
    public var unit: String
    public var said: String
    public init(_ name: String, _ value: Double = 0, unit: String = "", said: String = "") { (self.name, self.value, self.unit, self.said) = (name, value, unit, said) }
}

/// What a measure stood at.
public struct Reading: Equatable, Sendable {
    public var value: Double?
    public var note = ""
    /// What there is to add, on a line of its own.
    public var more: [Fact] = []
    /// The parts of `whole`, and other facts about it.
    public var parts: [Fact] = []
    public var whole = 0.0
    public var facts: [Fact] = []
    /// For columns: a value for each, and how many of them belong together under what name.
    public var values: [Double] = []
    public var groups: [Fact] = []
    /// For bars; `said` is what is struck to do something about it.
    public var rows: [Fact] = []
    public init(_ value: Double? = nil) { self.value = value }
}

public typealias Taken = (measure: Measure, reading: Reading)

/// Somewhere readings come from. What it gives may differ from one time to the next: disks come and go.
public protocol Source: AnyObject {
    /// Seconds between two readings; 0 for every round.
    var every: Double { get }
    func read(at now: TimeInterval) -> [Taken]
}

/// One that does something for its reading which nobody wants done for nothing: it is told which measures are on show anywhere.
public protocol ChosenSource: Source {
    var chosen: Set<String> { get set }
}

/// Units as the person wants them.
public struct Taste: Codable, Equatable, Sendable {
    public var bits = false
    public var fahrenheit = false
    public init(bits: Bool = false, fahrenheit: Bool = false) { (self.bits, self.fahrenheit) = (bits, fahrenheit) }
}

/// How every measure went: closely for the last minutes, by the minute for a day.
public struct History: Sendable {
    private struct Course: Sendable {
        var close: [(at: TimeInterval, value: Float)] = []
        var minutes: [(at: Int, sum: Float, count: Float)] = []
    }
    private var of: [String: Course] = [:]
    static let closely: TimeInterval = 630

    public init() {}

    public mutating func add(_ id: String, _ value: Double, at now: TimeInterval) {
        guard value.isFinite else { return }
        var c = of[id] ?? Course()
        c.close.append((now, Float(value)))
        // what is too old goes in one piece now and then, not one at a time
        if c.close.count > 64, let first = c.close.first, now - first.at > Self.closely + 120 { c.close.removeAll { now - $0.at > Self.closely } }
        let minute = Int(now / 60)
        if let last = c.minutes.last, last.at == minute {
            c.minutes[c.minutes.count - 1] = (minute, last.sum + Float(value), last.count + 1)
        } else {
            c.minutes.append((minute, Float(value), 1))
            if c.minutes.count > 1500 { c.minutes.removeFirst(60) }
        }
        of[id] = c
    }

    /// Forgets what is measured no longer.
    public mutating func keep(_ ids: Set<String>) { of = of.filter { ids.contains($0.key) } }

    /// `count` steps of `step` seconds up to now, the mean of each; nil where nothing was measured. A reading holds for `hold` seconds,
    /// so that what is read seldom has no gaps.
    public func course(_ id: String, count: Int, step: TimeInterval, hold: TimeInterval, now: TimeInterval) -> [Double?] {
        var sums = [Double](repeating: 0, count: count), counts = sums
        guard let c = of[id] else { return Array(repeating: nil, count: count) }
        let from = now - step * Double(count)
        var before: (at: TimeInterval, value: Double)?, latest = [(Double, TimeInterval)?](repeating: nil, count: count)
        func take(_ at: TimeInterval, _ value: Double, _ weight: Double) {
            guard at > from else { before = (at, value); return }
            let i = min(count - 1, max(0, Int(((at - from) / step).rounded(.up)) - 1))
            sums[i] += value * weight
            counts[i] += weight
            latest[i] = (value, at)
        }
        if step * Double(count) <= Self.closely {
            for r in c.close { take(r.at, Double(r.value), 1) }
        } else {
            for m in c.minutes { take(min(now, Double(m.at) * 60 + 30), Double(m.sum / m.count), Double(m.count)) }
        }
        var last = before.map { ($0.value, $0.at) }
        return (0..<count).map { i in
            if counts[i] > 0 { last = latest[i]; return sums[i] / counts[i] }
            if let (v, at) = last, from + step * Double(i + 1) - at <= hold { return v }
            return nil
        }
    }
}
