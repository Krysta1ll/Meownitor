import AppKit
import MeownitorCore
import UserNotifications

/// What the person wants to see, and where. Nothing here names a measurement: these are the ids of whatever there is.
struct Arrangement: Codable, Equatable {
    struct Tile: Codable, Equatable { var id: String, wide: Int, high: Int }
    /// Nil until they have changed the overview; then what stands on it, in this order.
    var tiles: [Tile]?
    var bar: [String] = ["cpu", "memory"]
    var clock: [String] = ["memory", "disk.start", "battery", "net.down", "net.up"]
    var island: [String] = []
    /// What hangs in the window of the small house.
    var course = "cpu"
    var span = 0
    var taste = Taste()
    /// Seconds between two readings while something is looked at.
    var pace = 2

    /// The stretches of time the charts can show, each in sixty steps of so many seconds.
    static let spans: [(name: String, step: Int)] = [("2 分鐘", 2), ("10 分鐘", 10), ("1 小時", 60), ("24 小時", 1440)]
}

/// A number of the ledger, a program's name and the like: a question with what each answer does.
struct Ask {
    var title: String, lines: [String], answers: [(word: String, go: @MainActor () -> Void)]
}

/// Everything the scenes show, and the round in which it is measured.
@MainActor @Observable final class MonitorStore {
    private(set) var measures: [Measure] = []
    private(set) var readings: [String: Reading] = [:]
    @ObservationIgnored private(set) var history = History()
    private(set) var ringing: Set<String> = []
    private(set) var alarms: [(rule: Rule, alarm: Told.Alarm)] = []
    var alarm: Told.Alarm?
    private(set) var programs: [ProcessEntry] = []

    var arrangement: Arrangement { didSet { Self.keep(arrangement, "Meownitor.Arrangement.v1") } }
    var rules: [Rule] { didSet { Self.keep(rules, "Meownitor.AlertRules.v1") } }
    private(set) var own: [OwnMeasure] { didSet { Self.keep(own, "Meownitor.OwnMeasures.v1") } }
    /// What went wrong with one of them last.
    private(set) var faults: [String: String] = [:]

    var note = Told.Note()
    var ask: Ask?

    let tidy = MenuBarTidyController()
    let permissions = PermissionsManager()
    let finder = FinderPluginController()
    let billing = GcpBillingStore()

    /// Somebody looks at the measurements, or at the programs too.
    var looks = 0 { didSet { if looks > oldValue { wake() } } }
    var looksAtPrograms = false { didSet { if looksAtPrograms, !oldValue { wake() } } }
    @ObservationIgnored var onRound: (() -> Void)?

    private let machine = Machine()
    @ObservationIgnored private var book = RuleBook()
    @ObservationIgnored private var round: Task<Void, Never>?
    @ObservationIgnored private var rest: Task<Void, any Error>?
    @ObservationIgnored private var ownTaken: [String: [Taken]] = [:]
    @ObservationIgnored private var ownRounds: [String: Task<Void, Never>] = [:]

    init() {
        let old = Before.read()
        arrangement = Self.kept("Meownitor.Arrangement.v1") ?? old.arrangement
        rules = Self.kept("Meownitor.AlertRules.v1") ?? old.rules
        own = Self.kept("Meownitor.OwnMeasures.v1") ?? []
        if Bundle.isApp { UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { _, _ in } }
        own.forEach(follow)
        tidy.tags = { [weak self] in self.map { s in s.arrangement.island.compactMap(s.measure).map { .init(name: $0.name, said: s.said($0.id)) } } ?? [] }
        round = Task { [weak self] in
            while !Task.isCancelled {
                guard let self else { return }
                await self.measure()
                let rest = Task { try await Task.sleep(for: .seconds(self.looks > 0 ? self.arrangement.pace : max(3, self.arrangement.pace))) }
                self.rest = rest
                _ = try? await rest.value
            }
        }
    }

    private static func keep(_ v: some Encodable, _ key: String) { if let d = try? JSONEncoder().encode(v) { UserDefaults.standard.set(d, forKey: key) } }
    private static func kept<T: Decodable>(_ key: String) -> T? { UserDefaults.standard.data(forKey: key).flatMap { try? JSONDecoder().decode(T.self, from: $0) } }

    /// The next round now, not in its time.
    func wake() { rest?.cancel() }

    private func measure() async {
        let now = Date().timeIntervalSince1970
        let want = looks > 0 && looksAtPrograms
        let kept = Set(arrangement.bar + rules.filter(\.on).map(\.measure))
        let chosen = kept.union(arrangement.clock + arrangement.island + [arrangement.course]).union(measures.isEmpty ? [] : tiles.map(\.id))
        var taken = await machine.read(programs: want, needed: looks > 0 ? nil : kept, chosen: chosen, at: now)
        if want { programs = await machine.list() } else if !programs.isEmpty { programs = [] }
        taken += billing.taken + own.flatMap { ownTaken[$0.id] ?? [] }
        for (m, r) in taken where m.isFigure { if let v = r.value { history.add(m.id, v, at: now) } }
        history.keep(Set(taken.map(\.measure.id)))
        measures = taken.map(\.measure)
        readings = Dictionary(taken.map { ($0.measure.id, $0.reading) }, uniquingKeysWith: { a, _ in a })
        for rule in book.check(rules, readings.compactMapValues(\.value), at: now) { ring(rule, now) }
        if ringing != book.ringing { ringing = book.ringing }
        if alarm != nil, ringing.isEmpty { alarm = nil }
        onRound?()
    }

    // MARK: Figures

    func measure(_ id: String) -> Measure? { measures.first { $0.id == id } }
    func say(_ v: Double, _ unit: String) -> String { RustCoreBridge.say(v, unit, arrangement.taste) }
    func said(_ id: String) -> String {
        guard let m = measure(id), let v = readings[id]?.value else { return "—" }
        return say(v, m.unit)
    }
    var figures: [Measure] { measures.filter(\.isFigure) }

    /// What the menu bar says. Two of the same unit are told apart by name.
    var barTitle: String {
        let shown = arrangement.bar.compactMap(measure)
        // whole percents: the item is not to grow and shrink all the time
        func said(_ m: Measure) -> String { readings[m.id]?.value.map { say(m.unit == "percent" ? $0.rounded() : $0, m.unit) } ?? "—" }
        return shown.map { m in shown.filter { $0.unit == m.unit }.count > 1 ? "\(m.name) \(said(m))" : said(m) }.joined(separator: " · ")
    }

    /// A measurement as it is hung up, with its course over the stretch that is chosen.
    func panel(_ m: Measure, _ tile: Arrangement.Tile? = nil, span: Int? = nil) -> Told.Panel {
        let r = readings[m.id] ?? Reading()
        let step = Double(Arrangement.spans[span ?? arrangement.span].step)
        let fact = { (f: Fact) in Told.Fact(name: f.name, value: f.value, said: f.unit.isEmpty ? f.said : self.say(f.value, f.unit)) }
        let limits = rules.filter { $0.on && $0.measure == m.id }
        return Told.Panel(id: m.id, name: m.name, unit: m.unit, shape: m.shape.rawValue, ink: m.ink, value: r.value, note: r.note,
                          alarm: limits.contains { ringing.contains($0.id) }, wide: tile?.wide ?? m.wide, high: tile?.high ?? m.high,
                          course: m.shape == .course ? history.course(m.id, count: 60, step: step, hold: max(8, 3 * max(m.every, Double(arrangement.pace))), now: Date().timeIntervalSince1970) : [],
                          least: m.least, most: m.most, limits: limits.map(\.limit),
                          parts: r.parts.map(fact), whole: r.whole, facts: r.facts.map(fact), values: r.values, groups: r.groups.map(fact), rows: r.rows.map { Told.Fact(name: $0.name, value: $0.value, said: $0.said) }, opens: m.opens, more: r.more.map { [$0.name, fact($0).said].filter { !$0.isEmpty }.joined(separator: " ") }.joined(separator: "  "))
    }

    // MARK: The overview, as the person wants it

    var tiles: [Arrangement.Tile] { arrangement.tiles ?? measures.filter(\.shown).map { .init(id: $0.id, wide: $0.wide, high: $0.high) } }
    func change(_ change: (inout [Arrangement.Tile]) -> Void) {
        var all = tiles
        change(&all)
        arrangement.tiles = all
    }

    // MARK: Measures of one's own

    func save(own m: OwnMeasure) {
        if let i = own.firstIndex(where: { $0.id == m.id }) { own[i] = m } else {
            own.append(m)
            change { $0.append(.init(id: "own.\(m.id)", wide: 1, high: 1)) }
        }
        follow(m)
    }
    func drop(own id: String) {
        ownRounds.removeValue(forKey: id)?.cancel()
        (ownTaken[id], faults[id]) = (nil, nil)
        own.removeAll { $0.id == id }
        arrangement.tiles?.removeAll { $0.id.hasPrefix("own.\(id)") }
    }
    private func follow(_ m: OwnMeasure) {
        ownRounds.removeValue(forKey: m.id)?.cancel()
        ownRounds[m.id] = Task { [weak self] in
            while !Task.isCancelled {
                do {
                    let taken = try await m.read()
                    guard let self, !Task.isCancelled else { return }
                    // it stands on the overview from its first reading on, however many it turned out to be
                    if taken.count > 1, self.ownTaken[m.id] == nil {
                        self.arrangement.tiles?.removeAll { $0.id == "own.\(m.id)" }
                        for t in taken where !self.tiles.contains(where: { $0.id == t.measure.id }) { self.change { $0.append(.init(id: t.measure.id, wide: 1, high: 1)) } }
                    }
                    (self.ownTaken[m.id], self.faults[m.id]) = (taken, nil)
                } catch {
                    guard let self, !Task.isCancelled else { return }
                    self.faults[m.id] = error.localizedDescription
                    if self.ownTaken[m.id] == nil {
                        var r = Reading()
                        r.note = error.localizedDescription
                        self.ownTaken[m.id] = [(Measure("own.\(m.id)", m.name, unit: m.unit, every: m.every), r)]
                    } else {
                        for i in self.ownTaken[m.id]!.indices { self.ownTaken[m.id]![i].reading = { var r = Reading(); r.note = error.localizedDescription; return r }() }
                    }
                }
                try? await Task.sleep(for: .seconds(max(5, m.every)))
            }
        }
    }

    // MARK: Bells

    private func ring(_ rule: Rule, _ now: TimeInterval) {
        guard let m = measure(rule.measure) else { return }
        let new = Told.Alarm(title: "\(m.name)\(rule.over ? "超過" : "低於") \(say(rule.limit, m.unit))", message: "\(said(m.id))" + (rule.seconds > 0 ? "，連續 \(rule.seconds) 秒" : ""),
                             at: Date(timeIntervalSince1970: now).formatted(date: .omitted, time: .shortened), grave: rule.does != .write)
        alarms.insert((rule, new), at: 0)
        if alarms.count > 50 { alarms.removeLast(alarms.count - 50) }
        guard rule.does != .write else { return }
        alarm = new
        guard Bundle.isApp else { return }
        let c = UNMutableNotificationContent()
        (c.title, c.body) = (new.title, new.message)
        if rule.does == .sound { c.sound = .default }
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: UUID().uuidString, content: c, trigger: nil))
    }
    func forgetAlarms() { alarms = []; alarm = nil }

    // MARK: Programs

    /// Asks before a program is ended, and looks whether it has gone.
    func askToEnd(_ p: ProcessEntry) {
        ask = Ask(title: "結束 \(p.name)？", lines: ["處理器 \(say(p.cpuPercent, "percent"))，記憶體 \(say(Double(p.memoryBytes), "bytes"))", "沒存的東西會不見"],
                  answers: [("結束", { self.end(p, force: false) }), ("強制結束", { self.end(p, force: true) })])
    }
    func askToEnd(id: String) { if let n = Int32(id), let p = programs.first(where: { $0.id == n }) { askToEnd(p) } }
    private func end(_ p: ProcessEntry, force: Bool) {
        guard ProcessCollector.terminate(pid: p.id, force: force) else { note = .init(word: "\(p.name) 是系統的，不能從這裡結束", bad: true); return }
        Task {
            for _ in 0..<6 {
                try? await Task.sleep(for: .milliseconds(500))
                if kill(p.id, 0) != 0 { note = .init(word: "\(p.name) 結束了"); wake(); return }
            }
            note = .init(word: "\(p.name) 還在，可以再試一次強制結束", bad: true)
        }
    }
}

/// What the versions before 2 have kept, in the words of this one.
private struct Before {
    struct Bar: Decodable { var showCpu = true, showMemory = true, showNetwork = false }
    struct Limits: Decodable { var cpuThresholdPercent = 88.0, memoryThresholdPercent = 88.0, diskLowGB = 50.0, sustainedTicks = 15, notificationsEnabled = true }
    var arrangement = Arrangement(), rules: [Rule] = []

    static func read() -> Before {
        func kept<T: Decodable>(_ key: String) -> T? { UserDefaults.standard.data(forKey: key).flatMap { try? JSONDecoder().decode(T.self, from: $0) } }
        var b = Before()
        if let bar: Bar = kept("Meownitor.MenuBarPrefs.v2") {
            b.arrangement.bar = (bar.showCpu ? ["cpu"] : []) + (bar.showMemory ? ["memory"] : []) + (bar.showNetwork ? ["net.down"] : [])
        }
        let l = kept("Meownitor.AlertConfig.v2") ?? Limits(), does: Rule.Does = l.notificationsEnabled ? .sound : .write, whole = Double(ProcessInfo.processInfo.physicalMemory)
        b.rules = [Rule(id: "cpu", measure: "cpu", limit: l.cpuThresholdPercent, seconds: l.sustainedTicks * 2, does: does),
                   Rule(id: "memory", measure: "memory", limit: whole * l.memoryThresholdPercent / 100, seconds: l.sustainedTicks * 2, does: does),
                   Rule(id: "disk", measure: "disk.start", over: false, limit: l.diskLowGB * 1_073_741_824, seconds: 0, does: does)]
        return b
    }
}

extension Bundle { static var isApp: Bool { main.bundleURL.pathExtension == "app" && main.bundleIdentifier != nil } }
