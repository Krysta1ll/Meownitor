import Foundation

/// Rings when a measure has been over (or under) a limit for some time.
public struct Rule: Codable, Equatable, Identifiable, Sendable {
    public enum Does: String, Codable, CaseIterable, Sendable {
        case notify, sound, write
        public var name: String { switch self { case .notify: "通知"; case .sound: "通知和聲音"; case .write: "只記下來" } }
    }
    public var id: String
    public var measure: String
    public var over: Bool
    public var limit: Double
    public var seconds: Int
    public var does: Does
    public var on: Bool

    public init(id: String = UUID().uuidString, measure: String, over: Bool = true, limit: Double, seconds: Int = 30, does: Does = .notify, on: Bool = true) {
        (self.id, self.measure, self.over, self.limit, self.seconds, self.does, self.on) = (id, measure, over, limit, seconds, does, on)
    }

    public func broken(by value: Double) -> Bool { over ? value >= limit : value <= limit }
}

/// Which rules are being broken, since when, and when each rang last.
public struct RuleBook: Sendable {
    /// Seconds a rule keeps quiet after it has rung.
    public static let quiet: TimeInterval = 300
    private var since: [String: TimeInterval] = [:]
    private var rang: [String: TimeInterval] = [:]
    /// The rules that have been broken for as long as they say.
    public private(set) var ringing: Set<String> = []

    public init() {}

    /// The rules that begin to ring now.
    public mutating func check(_ rules: [Rule], _ values: [String: Double], at now: TimeInterval) -> [Rule] {
        ringing = []
        var new: [Rule] = []
        for r in rules {
            guard r.on, let v = values[r.measure], r.broken(by: v) else { since[r.id] = nil; continue }
            let from = since[r.id] ?? now
            since[r.id] = from
            guard now - from >= Double(r.seconds) else { continue }
            ringing.insert(r.id)
            if now - (rang[r.id] ?? -.infinity) >= Self.quiet { rang[r.id] = now; new.append(r) }
        }
        return new
    }
}
