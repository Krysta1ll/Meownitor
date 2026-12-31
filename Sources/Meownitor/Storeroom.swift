import AppKit
import MeownitorCore
import UserNotifications

/// What can be cleaned away: found, ticked, thrown out, put back.
@MainActor @Observable final class Storeroom {
    static let shared = Storeroom()

    private(set) var items: [JunkItem] = []
    private(set) var groups: [Catalog.Kind] = []
    private(set) var kinds: [Catalog.Kind] = []
    private(set) var scanning = false
    private(set) var at: Date?
    /// What it is at while it throws out or deletes.
    private(set) var working = ""
    var picked: String?
    /// A group, or all that may go, or what may only be looked at.
    var tab = Storeroom.free
    static let free = "free", look = "look"
    private(set) var on: Set<String> = []
    private(set) var ledger = Junk.Ledger()
    private(set) var note = Told.Note()

    /// What the person never wants to see go.
    private(set) var keeps = Set(UserDefaults.standard.stringArray(forKey: "Meownitor.Kept.v1") ?? []) { didSet { UserDefaults.standard.set(keeps.sorted(), forKey: "Meownitor.Kept.v1") } }
    /// Days from one cleaning by itself to the next; 0 for none.
    var every = UserDefaults.standard.integer(forKey: "Meownitor.CleanEvery.v1") { didSet { UserDefaults.standard.set(every, forKey: "Meownitor.CleanEvery.v1") } }
    @ObservationIgnored private var hours: Task<Void, Never>?

    // MARK: What is shown

    func group(of i: JunkItem) -> String { i.look ? Self.look : kinds.first { $0.id == i.kind }.map(\.group) ?? "" }
    func isKept(_ i: JunkItem) -> Bool { keeps.contains(i.id) }
    private func shows(_ i: JunkItem, in tab: String) -> Bool { tab == Self.free ? !i.look : group(of: i) == tab }
    var shown: [JunkItem] { items.filter { shows($0, in: tab) } }
    var chosen: [JunkItem] { items.filter { on.contains($0.id) && $0.canGo && !isKept($0) } }
    private static func sum(_ all: [JunkItem]) -> UInt64 { all.reduce(0) { $0 + $1.size } }

    func toggle(_ i: JunkItem) {
        guard i.canGo, !isKept(i) else { return }
        if on.contains(i.id) { on.remove(i.id) } else { on.insert(i.id) }
    }
    /// Those that come back by themselves, and none besides.
    func suggest() { let now = Date().timeIntervalSince1970; on = Set(items.filter { $0.isProposed(at: now) && !isKept($0) }.map(\.id)) }
    func tickNone() { on = [] }
    func keep(_ i: JunkItem) {
        if isKept(i) { keeps.remove(i.id) } else { keeps.insert(i.id); on.remove(i.id) }
    }

    // MARK: Finding

    func scan() { Task { await look() } }

    /// Finds, then weighs, several at once; each stands on the shelf as soon as it is known.
    private func look() async {
        guard !scanning, working.isEmpty else { return }
        (scanning, items, on, picked) = (true, [], [], nil)
        defer { (scanning, at) = (false, Date()) }
        let found: Result<[JunkItem], Error>
        (found, groups, kinds, ledger) = await Task.detached(priority: .utility) {
            let r: Result<[JunkItem], Error>
            do { r = .success(Junk.asked(try await Junk.find())) } catch { r = .failure(error) }
            let c = Catalog.load()
            return (r, c.groups, c.kinds, Junk.ledger())
        }.value
        guard case .success(var rest) = found else { if case .failure(let e) = found { note = .init(word: e.localizedDescription, bad: true) }; return }
        let now = Date().timeIntervalSince1970
        await withTaskGroup(of: JunkItem?.self) { group in
            func next() { if let i = rest.popLast() { group.addTask(priority: .utility) { Junk.weighed(i, now: now) } } }
            for _ in 0..<max(2, ProcessInfo.processInfo.activeProcessorCount / 3) { next() }
            for await i in group {
                if let i {
                    items.insert(i, at: items.firstIndex { $0.size < i.size } ?? items.count)
                    if i.isProposed(at: now), !isKept(i) { on.insert(i.id) }
                }
                next()
            }
        }
    }

    // MARK: Throwing out

    func throwOut(_ all: [JunkItem]) { Task { await clean(all) } }

    @discardableResult private func clean(_ all: [JunkItem]) async -> Junk.Outcome? {
        guard !all.isEmpty, working.isEmpty else { return nil }
        working = "正在清"
        defer { working = "" }
        let before = ledger
        let done = await Task.detached(priority: .userInitiated) { () -> Junk.Outcome in
            Junk.throwOut(all, kept: { b in var l = before; l.batches.append(b); try? Junk.write(l) }, step: { n in Task { @MainActor in if !self.working.isEmpty { self.working = "第 \(n + 1) 件，共 \(all.count) 件" } } })
        }.value
        if !done.batch.gone.isEmpty { ledger.batches.append(done.batch) }
        ledger.freed += done.forGood
        save()
        items.removeAll { done.out.contains($0.id) }
        on.subtract(done.out)
        picked = nil
        let size = RustCoreBridge.say(Double(done.batch.size), "bytes"), gone = RustCoreBridge.say(Double(done.forGood), "bytes")
        var said = [done.batch.gone.isEmpty ? nil : "\(size) 在垃圾桶裡了", done.forGood > 0 ? "刪掉了 \(gone) 的模擬器" : nil].compactMap { $0 }
        if let s = done.stayed.first { said.append(done.stayed.count == 1 ? "\(s.title) 沒清：\(s.why)" : "\(done.stayed.count) 件沒清，例如 \(s.title)：\(s.why)") }
        note = .init(word: said.joined(separator: "，"), bad: done.out.isEmpty, undo: !done.batch.gone.isEmpty)
        return done
    }
    private func save() { do { try Junk.write(ledger) } catch { note = .init(word: "記不下清了什麼：\(error.localizedDescription)", bad: true) } }

    /// The last of what went into the trash comes back.
    func undo() {
        guard working.isEmpty, let last = ledger.batches.last else { return }
        working = "正在放回去"
        Task {
            let rest = await Task.detached(priority: .userInitiated) { Junk.putBack(last) }.value
            ledger.batches.removeLast()
            if !rest.gone.isEmpty { ledger.batches.append(rest) }
            save()
            working = ""
            let back = last.gone.count - rest.gone.count
            note = rest.gone.isEmpty ? .init(word: "都放回去了") : .init(word: "\(back) 件放回去了，\(rest.gone.count) 件原來的地方已經有新的，留在垃圾桶", bad: back == 0)
            scan()
        }
    }

    /// All that lies in the trash from here goes for good; what else is in there stays.
    func forget() {
        guard working.isEmpty, !ledger.batches.isEmpty else { return }
        working = "正在刪除"
        let all = ledger.batches, size = ledger.size
        Task {
            let rest = await Task.detached(priority: .userInitiated) { all.map(Junk.forget).filter { !$0.gone.isEmpty } }.value
            ledger.batches = rest
            ledger.freed += size - ledger.size
            save()
            working = ""
            note = .init(word: rest.isEmpty ? "多出 \(RustCoreBridge.say(Double(size), "bytes")) 了" : "還有 \(RustCoreBridge.say(Double(ledger.size), "bytes")) 刪不掉", bad: !rest.isEmpty)
        }
    }
    func hush() { note = .init() }

    // MARK: By itself

    /// Looks every hour whether it is time. Only what is proposed goes, and only to the trash.
    func start() {
        ledger = Junk.ledger()
        hours = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(300))
                await self?.cleanIfDue()
                try? await Task.sleep(for: .seconds(3300))
            }
        }
    }
    private func cleanIfDue() async {
        let key = "Meownitor.CleanedAt.v1", now = Date().timeIntervalSince1970, last = UserDefaults.standard.double(forKey: key)
        // nobody's ticks are taken away while they look at the shelves
        guard every > 0, now - last >= Double(every) * 86_400 - 1800, !scanning, working.isEmpty, NSApp.windows.allSatisfy({ !$0.isVisible || $0.level != .normal }) else { return }
        UserDefaults.standard.set(now, forKey: key)
        await look()
        suggest()
        guard let done = await clean(chosen), !done.batch.gone.isEmpty, Bundle.isApp else { return }
        let c = UNMutableNotificationContent()
        (c.title, c.body) = ("清好了", "\(RustCoreBridge.say(Double(done.batch.size), "bytes")) 的快取和舊檔案在垃圾桶裡，可以放回去")
        try? await UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: UUID().uuidString, content: c, trigger: nil))
    }

    // MARK: The scene

    func told() -> Told.Store {
        let shown = self.shown, now = Date().timeIntervalSince1970, chosen = self.chosen
        let tabs = [(Self.free, "可以清")] + groups.map { ($0.id, $0.name) } + [(Self.look, "自己決定")]
        return .init(items: shown.map { i in
            let k = kinds.firstIndex { $0.id == i.kind }, kept = isKept(i)
            return .init(name: i.title, path: i.paths.count > 1 && !i.left ? "\(i.path) 等 \(i.paths.count) 處" : i.path, word: k.map { kinds[$0].name } ?? i.kind, hue: k ?? 0, size: i.size, locked: i.look, on: on.contains(i.id) && i.canGo && !kept, kept: kept, busy: i.busy ?? "",
                         after: i.busy.map { "\($0) 正在用。先結束它，再重新掃描" } ?? (kept ? "你說過要留著" : [i.after, i.within.isEmpty ? "" : "裡面另外列出的 \(i.within.count) 處沒算進來"].filter { !$0.isEmpty }.joined(separator: "。")), age: i.newest == 0 ? "" : i.age(at: now) == 0 ? "今天用過" : "\(i.age(at: now)) 天沒動過")
        }, scanning: scanning, scanned: at.map { $0.formatted(date: .omitted, time: .shortened) } ?? "", picked: picked.flatMap { p in shown.firstIndex { $0.id == p } }.map { $0 + 1 } ?? 0,
        tabs: tabs.map { id, name in .init(id: id, name: name, size: Self.sum(items.filter { shows($0, in: id) })) }.filter { $0.size > 0 || $0.id == Self.free }, tab: tab,
        chosen: Self.sum(chosen), chosen_count: chosen.count, working: working, trashed: ledger.size, freed: ledger.freed)
    }
}
