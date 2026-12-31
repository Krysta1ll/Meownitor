import Foundation
import Testing
@testable import MeownitorCore

@Test func historyMeansGapsAndHolds() {
    var h = History()
    for i in 0..<30 { h.add("a", Double(i), at: 1000 + Double(i) * 2) }          // two seconds apart, until 1058
    #expect(h.course("a", count: 4, step: 2, hold: 5, now: 1058) == [26, 27, 28, 29])
    #expect(h.course("a", count: 3, step: 4, hold: 5, now: 1066) == [28.5, 29, nil])   // held for a while, then a gap
    #expect(h.course("b", count: 2, step: 2, hold: 5, now: 1058) == [nil, nil])
    // by the minute for longer stretches
    for m in 0..<120 { h.add("m", m < 60 ? 10 : 30, at: 60_000 + Double(m) * 60) }
    let day = h.course("m", count: 60, step: 120, hold: 200, now: 60_000 + 7200)
    #expect(day.first == 10 && day.last == 30)
}

@Test func aRuleRingsOnceAfterItsTimeAndAgainWhenItHasBeenQuiet() {
    var book = RuleBook()
    let over = Rule(id: "a", measure: "cpu", limit: 80, seconds: 4), under = Rule(id: "b", measure: "disk", over: false, limit: 50, seconds: 0)
    #expect(book.check([over, under], ["cpu": 90, "disk": 60], at: 0).isEmpty)
    #expect(book.check([over, under], ["cpu": 90, "disk": 40], at: 2).map(\.id) == ["b"])
    #expect(book.check([over, under], ["cpu": 95, "disk": 40], at: 4).map(\.id) == ["a"])
    #expect(book.ringing == ["a", "b"])
    #expect(book.check([over, under], ["cpu": 95], at: 6).isEmpty)               // both have just rung
    #expect(book.check([over], ["cpu": 10], at: 8).isEmpty && book.ringing.isEmpty)
    #expect(book.check([over], ["cpu": 95], at: 400).isEmpty)                    // the time begins anew
    #expect(book.check([over], ["cpu": 95], at: 404).map(\.id) == ["a"])
}

@Test func anOwnMeasureReadsNumbersObjectsAndListsAndGivesUp() async throws {
    let own = OwnMeasure(id: "x", name: "訂單", unit: "筆")
    #expect(try own.taken(from: Data("  42 files\n".utf8)).first?.reading.value == 42)
    #expect(try own.taken(from: Data(#"{"value": 3.5, "unit": "度"}"#.utf8)).first?.measure.unit == "度")
    let two = try own.taken(from: Data(#"[{"name":"甲","value":1},{"name":"乙","value":2}]"#.utf8))
    #expect(two.map(\.measure.id) == ["own.x.甲", "own.x.乙"] && two[1].measure.name == "訂單 乙")
    #expect(throws: OwnMeasure.Fault.noNumber) { try own.taken(from: Data("none".utf8)) }
    let echo = OwnMeasure(id: "e", name: "e", from: "echo 7")
    #expect(try await echo.read().first?.reading.value == 7)
    let slow = OwnMeasure(id: "s", name: "s", from: "sleep 9; echo 1", wait: 1)
    await #expect(throws: OwnMeasure.Fault.late(1)) { try await slow.read() }
    await #expect(throws: OwnMeasure.Fault.address) { try await OwnMeasure(id: "u", kind: .address, from: "file:///etc/hosts").read() }
}

@Test func theDaysTrafficGoesOnOverARestartAndBeginsAnewAtMidnight() {
    var d = NetworkSource.Day()
    d.count(down: 1000, up: 10, day: "1", boot: 5000)                            // the first look: what came before is unknown
    #expect(d.down == 0)
    d.count(down: 1500, up: 20, day: "1", boot: 5000)
    #expect(d.down == 500 && d.up == 10)
    d.count(down: 200, up: 5, day: "1", boot: 9000)                              // the Mac was started again
    #expect(d.down == 700 && d.up == 15)
    d.count(down: 260, up: 5, day: "2", boot: 9000)
    #expect(d.down == 60 && d.up == 0)
}

/// Every source gives readings that hold together on whatever machine this runs.
@Test func thisMachineCanBeRead() async throws {
    let m = Machine()
    _ = await m.read(programs: true, at: 1)
    try await Task.sleep(for: .milliseconds(200))
    let all = await m.read(programs: true, at: 3)
    #expect(Set(all.map(\.measure.id)).count == all.count)
    let cores = try #require(all.first { $0.measure.id == "cores" }?.reading)
    #expect(cores.values.count == ProcessInfo.processInfo.processorCount)
    #expect(cores.groups.isEmpty || Int(cores.groups.reduce(0) { $0 + $1.value }) == cores.values.count)
    let memory = try #require(all.first { $0.measure.id == "memory" }?.reading)
    #expect(memory.value! > 0 && memory.value! <= memory.whole)
    #expect(all.contains { $0.measure.id == "disk.start" })
    #expect(all.first { $0.measure.id == "programs" }?.reading.rows.isEmpty == false)
}

@Test func processParserHandlesValidAndMalformedLines() {
    let sample = """
      123  45.2  204800 /Applications/Safari.app/Contents/MacOS/Safari
      456   0.5   10240 /usr/libexec/logd
    invalid line
    """
    let parsed = ProcessCollector.parsePsOutput(sample)
    #expect(parsed.count == 2)
    #expect(parsed[0].id == 123)
    #expect(parsed[0].name == "Safari")
    #expect(abs(parsed[0].cpuPercent - 45.2) < 0.01)
    #expect(parsed[0].memoryBytes == 204800 * 1024)
}

@Test func appUninstallerMatcherAvoidsFalsePositives() {
    let tokens = AppUninstallerScanner.matchTokens(name: "Spotify", bundleIdentifier: "com.spotify.client")
    #expect(AppUninstallerScanner.matchesEntry("com.spotify.client.plist", bundleID: "com.spotify.client", nameTokens: tokens))
    #expect(AppUninstallerScanner.matchesEntry("Spotify", bundleID: "com.spotify.client", nameTokens: tokens))
    #expect(!AppUninstallerScanner.matchesEntry("com.apple.Safari.plist", bundleID: "com.spotify.client", nameTokens: tokens))
}

@Test func dockSectionParserDetectsSpacerAndBrokenItems() {
    let raw: [[String: Any]] = [
        ["tile-type": "small-spacer-tile"],
        [
            "tile-type": "file-tile",
            "tile-data": [
                "file-label": "MissingApp",
                "file-data": ["_CFURLString": "file:///Applications/DoesNotExist_999999.app/"]
            ]
        ]
    ]
    let parsed = DockManager.parseSection(raw, section: "persistent-apps")
    #expect(parsed.count == 2)
    #expect(parsed[0].isSpacer == true)
    #expect(parsed[0].isBroken == false)
    #expect(parsed[1].label == "MissingApp")
    #expect(parsed[1].isBroken == true)
}

@Test func finderWindowParserMarksDuplicatePaths() {
    let raw = """
    101\t1\tProjects\t/Users/test/Documents/Projects/\t100,100,900,600
    102\t2\tDownloads\t/Users/test/Downloads/\t100,100,900,600
    103\t3\tProjects\t/Users/test/Documents/Projects/\t200,150,1000,650
    """
    let wins = FinderWindowManager.parseWindowList(raw)
    #expect(wins.count == 3)
    #expect(wins[0].id == 101)
    #expect(wins[0].parentName == "Documents")
    #expect(wins[0].isDuplicatePath == false)
    #expect(wins[2].isDuplicatePath == true)
    #expect(FinderWindowManager.distinctWindowGroupCount(in: wins) == 2)
}

@Test func pathAutocompleteNormalizesQuotesUrlsAndTilde() {
    let home = "/Users/tester"
    #expect(PathAutocompleteEngine.normalizePath("  ~/Documents/Work  ", homeDirectory: home) == "/Users/tester/Documents/Work")
    #expect(PathAutocompleteEngine.normalizePath("\"/Applications/Meownitor.app\"", homeDirectory: home) == "/Applications/Meownitor.app")
    #expect(PathAutocompleteEngine.normalizePath("file:///Users/tester/My%20Drive", homeDirectory: home) == "/Users/tester/My Drive")
    #expect(PathAutocompleteEngine.abbreviateHome("/Users/tester/Downloads", homeDirectory: home) == "~/Downloads")
}

@Test func rustBridgeGcpLedgerRoundTripAndNativeProcesses() throws {
    let tmpDir = FileManager.default.temporaryDirectory
        .appendingPathComponent("meownitor-ffi-test-\(UUID().uuidString)", isDirectory: true)
    defer { try? FileManager.default.removeItem(at: tmpDir) }

    // a new ledger is empty: no account, no project, no sums
    let report = try RustCoreBridge.loadGcpReport(dataDir: tmpDir.path, billingMonth: "2026-12")
    #expect(report.billing_account_id.isEmpty && report.services.isEmpty && report.total_remaining_credit_micros == 0)

    // Add a custom grant via Rust FFI and verify immediate balance update
    let bonus = CreditGrant(
        id: "test-bonus",
        name: "Bonus Credit",
        source: .promotional,
        currency: "TWD",
        original_micros: 500_000_000,
        granted_on: "2026-12-25",
        expires_on: "2027-12-25"
    )
    let updated = try RustCoreBridge.upsertGcpGrant(bonus, dataDir: tmpDir.path, billingMonth: "2026-12")
    #expect(updated.total_remaining_credit_micros == 500_000_000)
    #expect(updated.granted_this_month_micros == 500_000_000)

    let csv = try RustCoreBridge.exportCsv(dataDir: tmpDir.path, billingMonth: "2026-12")
    #expect(!csv.isEmpty)

    let procs = RustCoreBridge.fetchProcessesNative()
    #expect(procs.contains { $0.id == getpid() })
}

/// Stands in for the menu bar: knows who is allowed, answers when it is told to.
@MainActor private final class StandIn: BarCloth {
    final class Held { let allowed: [String]; init(_ a: [String]) { allowed = a } }
    var exists = true, no: Curtain.Refused?
    var held: [Held] = [], asked = 0, waiting: [() -> Void] = [], late = false, least = Int.max
    func hang(allowing allowed: [String], _ answer: @escaping @MainActor (Result<AnyObject, Curtain.Refused>) -> Void) {
        asked += 1
        let go = { [self] in if let no { answer(.failure(no)) } else { let h = Held(allowed); held.append(h); answer(.success(h)) } }
        if late { waiting.append(go) } else { go() }
    }
    func drop(_ h: AnyObject) { held.removeAll { $0 === h }; least = min(least, held.count) }
    /// What the bar shows of `all`: several held at once add up.
    func shows(_ all: [String]) -> [String] { held.isEmpty ? all : all.filter { id in held.contains { $0.allowed.contains(id) } } }
}

@MainActor @Test func theCurtainKeepsAwayWhatWasChosenAndAlwaysLetsGo() {
    let bar = StandIn(), c = Curtain(bar, me: "me"), all = ["me", "a", "b", "b.helper"]
    let running: Set<Curtain.Running> = [.init("a"), .init("b"), .init("b.helper", of: "b")]
    c.draw(tucked: [], running: running)
    #expect(bar.asked == 0 && bar.shows(all) == all)
    c.draw(tucked: ["b"], running: running)
    #expect(bar.shows(all) == ["me", "a"] && c.isDrawn)
    c.draw(tucked: ["b"], running: running)
    #expect(bar.asked == 1)                                        // nothing new, nothing asked
    // a program that starts is let in, and between the two there is no moment without a curtain
    bar.least = .max
    c.draw(tucked: ["b"], running: running.union([.init("new")]))
    #expect(bar.shows(all + ["new"]) == ["me", "a", "new"] && bar.held.count == 1 && bar.least == 1)
    c.lift()
    #expect(bar.shows(all) == all)
    c.lower()
    #expect(bar.shows(all) == ["me", "a"])
    c.end()
    #expect(bar.held.isEmpty && !c.isDrawn)
}

@MainActor @Test func aLateAnswerOrARefusalLeavesNoIconAway() {
    let bar = StandIn(), c = Curtain(bar, me: "me")
    bar.late = true
    c.draw(tucked: ["b"], running: [.init("a"), .init("b")])
    c.end()                                                        // switched off before the system has answered
    bar.waiting.forEach { $0() }
    #expect(bar.held.isEmpty && !c.isDrawn)
    (bar.late, bar.no) = (false, .init("blocked"))
    c.draw(tucked: ["b"], running: [.init("b")])
    #expect(c.refused == .init("blocked") && bar.held.isEmpty)
    let before = bar.asked
    c.draw(tucked: ["b"], running: [.init("a"), .init("b")])
    #expect(bar.asked == before)                                   // refused once is enough
    c.end()
    #expect(c.refused == nil)
}

/// Settings that never reach the disk.
private final class Loose: UserDefaults, @unchecked Sendable {
    var kept: [String: Any] = [:]
    override func object(forKey key: String) -> Any? { kept[key] }
    override func set(_ value: Any?, forKey key: String) { kept[key] = value }
}

@Test func settingsOfTheFirstVersionsComeAlongOnce() throws {
    let new = Loose()
    var older: [String: Any] = ["PulseMac.AlertConfig.v2": Data([1, 2]), "NSStatusItem Preferred Position PulseMac.MainStatus": 290.0, "PulseMac.ZjAppearance.v2": "night"]
    new.kept["Meownitor.ZjAppearance.v2"] = "day"
    Carry.over(from: { older }, to: new)
    #expect(new.kept["Meownitor.AlertConfig.v2"] as? Data == Data([1, 2]))
    #expect(new.kept["NSStatusItem Preferred Position Meownitor.MainStatus"] as? Double == 290)
    #expect(new.kept["Meownitor.ZjAppearance.v2"] as? String == "day")       // what is set already stays
    #expect((new.kept[Carry.finder] as? Data).map { String(decoding: $0, as: UTF8.self) }?.contains(#""autoMergeIntoTabs":true"#) == true)
    let fresh = Loose(), chosen = Loose()
    Carry.over(from: { nil }, to: fresh)
    #expect(fresh.kept.keys.sorted() == [Carry.done])                        // somebody new gets nothing
    Carry.over(from: { ["PulseMac.FinderPluginConfig.v3": Data([9])] }, to: chosen)
    #expect(chosen.kept[Carry.finder] as? Data == Data([9]))                 // what was chosen before stays chosen
    older["PulseMac.AlertConfig.v2"] = Data([3])
    Carry.over(from: { older }, to: new)
    #expect(new.kept["Meownitor.AlertConfig.v2"] as? Data == Data([1, 2]))   // only once

    let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    #expect(Carry.olderDomain(in: folder) == nil)
    for n in ["com.apple.dock.plist", "org.someone.PulseMac.plist", "org.someone.PulseMac.FinderSync.plist"] { try Data().write(to: folder.appendingPathComponent(n)) }
    #expect(Carry.olderDomain(in: folder) == "org.someone.PulseMac")
}

@Test func whatNobodyWaitsForIsReadSeldom() async {
    final class Counted: Source, @unchecked Sendable {
        let every = 0.0, id: String
        var reads = 0
        init(_ id: String) { self.id = id }
        func read(at now: TimeInterval) -> [Taken] { reads += 1; return [(Measure(id, id, unit: "percent"), Reading())] }
    }
    let bar = Counted("bar"), other = Counted("other"), m = Machine([bar, other])
    for t in stride(from: 0.0, through: 12, by: 3) { _ = await m.read(programs: false, needed: ["bar"], at: t) }
    #expect(bar.reads == 5 && other.reads == 3)
    _ = await m.read(programs: false, at: 13)
    #expect(bar.reads == 6 && other.reads == 4)
}

@Test func aBatteryTellsItsWatts() {
    let brick: [String: Any] = ["Watts": 96]
    let charging = Power(["Voltage": 12800, "Amperage": 4200, "ExternalConnected": true, "AdapterDetails": brick, "PowerTelemetryData": ["SystemPowerIn": 68400]])
    #expect(charging.facts == [Fact("充電", 54, unit: "W"), Fact("充電器", 96, unit: "W")])
    // full: next to nothing goes into it, and what comes in is for the Mac. The -8 mA are written without a sign
    let full = Power(["Voltage": 13281, "Amperage": NSNumber(value: UInt64(bitPattern: -8)), "ExternalConnected": true, "AdapterDetails": brick, "PowerTelemetryData": ["SystemPowerIn": 11428]])
    #expect(full.facts == [Fact("供電", 11, unit: "W"), Fact("充電器", 96, unit: "W")])
    // it works harder than the charger can give
    let short = Power(["Voltage": 12000, "Amperage": NSNumber(value: UInt64(bitPattern: -3250)), "ExternalConnected": true, "AdapterDetails": ["Watts": 35], "PowerTelemetryData": ["SystemPowerIn": 32600, "SystemLoad": 71883]])
    #expect(short.facts == [Fact("供電", 33, unit: "W"), Fact("電池補", 39, unit: "W"), Fact("充電器", 35, unit: "W")] && short.used == 71.883)
    // unplugged, the controller still remembers the charger it had
    let away = Power(["Voltage": 12000, "Amperage": NSNumber(value: UInt64(bitPattern: -700)), "ExternalConnected": false, "AdapterDetails": brick, "PowerTelemetryData": ["SystemPowerIn": 11428]])
    #expect(away.facts == [Fact("用電", 8.4, unit: "W")] && away.taken == nil)
    #expect(Power([:]).facts.isEmpty)
}

@Test func anOutageIsCountedOnceAndHasALength() {
    var o = Outages()
    func hear(_ yes: Bool, _ at: Double, _ day: String = "a") { o.hear(yes, at: at, day: day) }
    hear(true, 0); hear(false, 10); hear(true, 20)
    #expect(o.count == 0)   // one lost answer is none
    hear(false, 30); hear(false, 40); hear(false, 50)
    #expect(o.count == 1 && o.isOut && o.began == 30)
    hear(true, 90)
    #expect(o.count == 1 && !o.isOut && o.lasted == 60)
    // the lid was closed over it: neither a new one nor hours of it
    hear(false, 100); hear(false, 110); hear(false, 9000)
    #expect(o.count == 2 && o.lasted == 10)
    hear(false, 9010)
    #expect(o.count == 3 && o.isOut)
    hear(false, 9020, "b")
    #expect(o.count == 1 && o.isOut)
    hear(true, 9030, "b"); hear(true, 9040, "c")
    #expect(o.count == 0)
}

@Test func theDayBeginsAtMidnightHere() {
    let taipei = TimeZone(identifier: "Asia/Taipei")!   // 1767196800 is 2026-01-01 00:00 there and still 2025 in Greenwich
    #expect(dayName(1_767_196_800, taipei) == "2026-01-01" && dayName(1_767_196_799, taipei) == "2025-12-31")
}

/// A home of its own, with a cache in it. What goes to the trash from here is taken out of it again by the test.
private func madeUpHome(_ caches: [String]) throws -> (home: String, items: [JunkItem]) {
    let home = FileManager.default.temporaryDirectory.resolvingSymlinksInPath().appendingPathComponent("meownitor-\(UUID().uuidString)").path
    let real = realpath(FileManager.default.temporaryDirectory.path, nil).map { p in defer { free(p) }; return String(cString: p) + "/" + (home as NSString).lastPathComponent } ?? home
    for c in caches {
        try FileManager.default.createDirectory(atPath: "\(real)/Library/Caches/\(c)", withIntermediateDirectories: true)
        try Data(count: 20_000).write(to: URL(fileURLWithPath: "\(real)/Library/Caches/\(c)/a"))
    }
    return (real, caches.map { JunkItem(title: $0, path: "\(real)/Library/Caches/\($0)", kind: "cache") })
}

@Test func whatIsThrownOutCanComeBack() throws {
    let (home, items) = try madeUpHome(["one-\(UUID().uuidString)", "two-\(UUID().uuidString)"])
    defer { try? FileManager.default.removeItem(atPath: home) }
    var steps: [Int] = []
    let o = Junk.throwOut(items, home: home, kept: { steps.append($0.gone.count) })
    #expect(o.out.count == 2 && o.stayed.isEmpty && steps == [1, 2])
    #expect(items.allSatisfy { !FileManager.default.fileExists(atPath: $0.path) })
    // the second has grown again meanwhile: the new one stays, the old one remains in the trash
    try FileManager.default.createDirectory(atPath: items[1].path, withIntermediateDirectories: true)
    let rest = Junk.putBack(o.batch)
    #expect(FileManager.default.fileExists(atPath: items[0].path + "/a") && !FileManager.default.fileExists(atPath: items[1].path + "/a"))
    #expect(rest.gone.map(\.from) == [items[1].path])
    #expect(Junk.forget(rest).gone.isEmpty && !FileManager.default.fileExists(atPath: rest.gone[0].now))
}

@Test func onlyWhatWasPutThereIsForgotten() throws {
    let (home, items) = try madeUpHome(["mine-\(UUID().uuidString)"])
    defer { try? FileManager.default.removeItem(atPath: home) }
    let b = Junk.throwOut(items, home: home, kept: { _ in }).batch
    let g = b.gone[0]
    // another thing of the same name, and a ledger that points out of the trash
    var other = b
    other.gone[0].file += 1
    #expect(Junk.forget(other).gone.isEmpty && FileManager.default.fileExists(atPath: g.now))
    other.gone[0] = .init(from: g.from, now: home + "/Library", size: 0, file: try FileManager.default.attributesOfItem(atPath: home + "/Library")[.systemFileNumber] as! UInt64)
    #expect(Junk.forget(other).gone.isEmpty && FileManager.default.fileExists(atPath: home + "/Library"))
    #expect(Junk.forget(b).gone.isEmpty && !FileManager.default.fileExists(atPath: g.now))
}

@Test func nothingGoesThatMustNot() throws {
    let (home, items) = try madeUpHome(["fine-\(UUID().uuidString)", "open"])
    defer { try? FileManager.default.removeItem(atPath: home) }
    var link = items[0], look = items[0]
    link.paths = [home + "/Library/Caches/link"]
    try FileManager.default.createSymbolicLink(atPath: link.paths[0], withDestinationPath: items[0].path)
    look.look = true
    var whole = items[0]
    whole.paths = [home + "/Library/Caches"]
    // somebody else has a file of it open
    let tail = Process()
    (tail.executableURL, tail.arguments, tail.standardOutput) = (URL(fileURLWithPath: "/usr/bin/tail"), ["-f", items[1].path + "/a"], FileHandle.nullDevice)
    try tail.run()
    defer { tail.terminate() }
    for _ in 0..<40 where Junk.asked([items[1]])[0].busy == nil { usleep(50_000) }
    let o = Junk.throwOut([link, look, whole, items[1]], home: home, kept: { _ in })
    #expect(o.batch.gone.isEmpty && o.stayed.count == 4)
    #expect(FileManager.default.fileExists(atPath: items[0].path + "/a") && FileManager.default.fileExists(atPath: items[1].path + "/a"))
}

@Test func onlyWhatComesBackByItselfIsProposed() {
    let day = 86_400.0, now = 1000 * day
    func item(_ ask: Bool = false, look: Bool = false, days: Int = 0, age: Double = 0, busy: String? = nil) -> Bool {
        var i = JunkItem(title: "", path: "", kind: "", look: look, ask: ask, days: days)
        (i.newest, i.busy) = (now - age * day, busy)
        return i.isProposed(at: now)
    }
    #expect(item() && item(days: 14, age: 20))
    #expect(!item(true) && !item(look: true) && !item(days: 14, age: 3) && !item(busy: "Safari"))
}
