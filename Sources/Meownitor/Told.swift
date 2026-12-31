import Foundation
import MeownitorCore

/// What a scene is told, by the names of `rust/meownitor-scene/src/told.rs`.
enum Told {
    struct Fact: Encodable { var name: String, value = 0.0, said = "" }
    struct Panel: Encodable {
        var id = "", name = "", unit = "", shape = "course", ink = "", value: Double?, note = "", alarm = false, wide = 1, high = 1
        var course: [Double?] = [], least: Double?, most: Double?, limits: [Double] = []
        var parts: [Fact] = [], whole = 0.0, facts: [Fact] = [], values: [Double] = [], groups: [Fact] = [], rows: [Fact] = [], opens = "", more = ""
    }
    struct Choice: Encodable { var id: String, name: String }
    struct Overview: Encodable { var about: String, panels: [Panel], spans: [String], span: Int, step: Int, taste: Taste, editing: Bool, others: [Choice] }
    struct Alarm: Encodable { var title: String, message: String, at: String, grave: Bool }
    struct Mood: Encodable { var busy: Double, alarm: Alarm?, alarms: Int }
    struct Disk: Encodable { var name: String, used: UInt64, total: UInt64, free: UInt64, low: Bool }
    struct Program: Encodable { var id: Int32, name: String, path: String, cpu: Double, memory: UInt64 }
    struct Programs: Encodable { var rows: [Program], sort: Int, total: Int }
    struct Answer: Encodable { var id: String, word: String }
    struct Question: Encodable { var title = "", lines: [String] = [], answers: [Answer] = [] }
    struct Note: Encodable { var word = "", bad = false, undo = false }
    /// Something that can be set, wherever it is shown.
    struct Row: Encodable { var id: String, name: String, kind: String, words: [String] = [], at = 0, part = 0.0, value = "", hint = "", off = false }
    struct Form: Encodable { var title = "", note = "", bad = false, rows: [Row] = [], instant = false, drop = "" }
    struct Line: Encodable { var id: String, name: String, value = "", note = "", red = false }
    struct Day: Encodable { var day: String, value: String, credit: Double, paid: Double }
    struct Share: Encodable { var name: String, value: String, note = "", part: Double }
    struct Service: Encodable { var name: String, kind: String, value: String, note: String, part: Double, red: Bool, items: [Line] }
    struct Grant: Encodable { var id: String, name: String, status: String, warn: Bool, fresh: Bool, left: String, whole = "", note: String, until: String, before: Double, now: Double, rest: Double, mine: Bool }
    struct Due: Encodable { var id: String, name: String, note: String, on: Bool }
    struct Bill: Encodable {
        var ready = false, month = "", earlier = false, later = false, account = "", source = "", synced = "", low = false, runway = ""
        var sums: [Line] = [], alerts: [Line] = [], days: [Day] = [], day_most = "", projects: [Share] = [], kinds: [String] = [], kind = 0, services: [Service] = []
        var fresh: [Line] = [], fresh_sum = "", grants: [Grant] = [], rules: [Due] = []
        var busy = "", found = "", tables: [Line] = [], rows: [Row] = [], options: [Row] = [], changed = false
    }
    struct Sack: Encodable { var name: String, path: String, word: String, hue: Int, size: UInt64, locked: Bool, on: Bool, kept: Bool, busy: String, after: String, age: String }
    struct Shelf: Encodable { var id: String, name: String, size: UInt64 }
    struct Store: Encodable { var items: [Sack], scanning: Bool, scanned: String, picked: Int, tabs: [Shelf], tab: String, chosen: UInt64, chosen_count: Int, working: String, trashed: UInt64, freed: UInt64 }
    struct App: Encodable { var id: String, name: String, version: String, size: UInt64 }
    struct Cargo: Encodable { var id: String, name: String, path: String, kind: String, size: UInt64, on: Bool, main: Bool }
    struct Pier: Encodable { var by_size: Bool, apps: [App], loading: Bool, blind: Bool, picked: App?, about: String, cargo: [Cargo], scanning: Bool }
    struct Pane: Encodable { var id: Int, title: String, path: String, front: Bool, twice: Bool }
    struct House: Encodable { var panes: [Pane], options: [Row] }
    struct Wagon: Encodable { var id: String, name: String, path: String, spacer: Bool, broken: Bool }
    struct Station: Encodable { var wagons: [Wagon], picked: String, options: [Row], presets: [Choice], saved: Bool, changed: Bool }
    struct Cloth: Encodable { var id: String, name: String, pinned: Bool, quiet: Bool }
    struct Shown: Encodable { var id: String, name: String, said: String, bar: Bool, clock: Bool, island: Bool }
    struct Washing: Encodable { var cloths: [Cloth], hidden: Int, preview: String, shown: [Shown], access: Bool }
    struct Watch: Encodable { var id: String, name: String, unit: String, value: Double?, least: Double, most: Double, limit: Double, over: Bool, seconds: Int, does: String, on: Bool, ringing: Bool }
    struct Tower: Encodable { var alarms: [Alarm], rules: [Watch], taste: Taste, keys: [Row], options: [Row] }
    struct Clock: Encodable { var course: Panel, facts: [Panel], taste: Taste, step: Int }
    struct Way: Encodable { var name: String, path: String, folder: Bool }
    struct Path: Encodable { var path: String, copied: Bool, rows: [Way], at: Int, been: Bool, marks: [Way], wrong: String }
}

/// Something that can be set: how it stands, and what a stroke on it does. Every place, the settings and every form show these the
/// same way, so a new one needs nothing drawn for it.
struct Setting {
    enum Change { case flip, pick(Int), step(Int), slide(Double), write(String), act }
    var row: Told.Row
    var text: () -> String = { "" }
    var set: @MainActor (Change) -> Void

    @MainActor static func flip(_ id: String, _ name: String, _ on: Bool, off: Bool = false, _ set: @escaping @MainActor (Bool) -> Void) -> Setting {
        Setting(row: .init(id: id, name: name, kind: "switch", at: on ? 1 : 0, off: off)) { _ in set(!on) }
    }
    @MainActor static func pick(_ id: String, _ name: String, _ words: [String], _ at: Int, _ set: @escaping @MainActor (Int) -> Void) -> Setting {
        Setting(row: .init(id: id, name: name, kind: words.count > 5 ? "choose" : "pick", words: words, at: at)) {
            switch $0 { case .pick(let i): set(i); case .step(let by) where !words.isEmpty: set((at + by + words.count) % words.count); default: break }
        }
    }
    /// One of many: chosen from a menu, or stepped through.
    @MainActor static func choose(_ id: String, _ name: String, _ words: [String], _ at: Int, _ set: @escaping @MainActor (Int) -> Void) -> Setting {
        var s = pick(id, name, words, at, set)
        s.row.kind = "choose"
        return s
    }
    @MainActor static func step(_ id: String, _ name: String, _ value: Int, by: Int = 1, in range: ClosedRange<Int>, _ unit: String, _ set: @escaping @MainActor (Int) -> Void) -> Setting {
        Setting(row: .init(id: id, name: name, kind: "step", value: "\(value) \(unit)")) { if case .step(let n) = $0 { set(min(range.upperBound, max(range.lowerBound, value + n * by))) } }
    }
    @MainActor static func slide(_ id: String, _ name: String, _ value: Double, in range: ClosedRange<Double>, by: Double, said: String, off: Bool = false, _ set: @escaping @MainActor (Double) -> Void) -> Setting {
        let wide = range.upperBound - range.lowerBound
        return Setting(row: .init(id: id, name: name, kind: "slide", part: wide > 0 ? (value - range.lowerBound) / wide : 0, value: said, off: off)) {
            if case .slide(let k) = $0 { set(((range.lowerBound + k * wide) / by).rounded() * by) }
        }
    }
    @MainActor static func write(_ id: String, _ name: String, hint: String = "", _ get: @escaping () -> String, _ set: @escaping @MainActor (String) -> Void) -> Setting {
        Setting(row: .init(id: id, name: name, kind: "text", hint: hint), text: get) { if case .write(let s) = $0 { set(s) } }
    }
    /// Only something to be read.
    @MainActor static func say(_ id: String, _ words: String) -> Setting { Setting(row: .init(id: id, name: words, kind: "words")) { _ in } }
    @MainActor static func act(_ id: String, _ name: String, _ word: String, _ go: @escaping @MainActor () -> Void) -> Setting {
        Setting(row: .init(id: id, name: name, kind: "act", value: word)) { _ in go() }
    }
}
