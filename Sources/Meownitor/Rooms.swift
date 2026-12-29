import AppKit
import MeownitorCore

/// What fills the disk.
@MainActor @Observable final class Storeroom {
    private(set) var items: [CacheItem] = []
    private(set) var kinds: [Catalog.Kind] = []
    private(set) var scanning = false
    private(set) var at: Date?
    var picked: String?
    /// Only what may be thrown out is shown.
    var only = false
    var shown: [CacheItem] { only ? loose : items }
    var loose: [CacheItem] { items.filter { !$0.look } }
    private(set) var note = Told.Note()
    /// What was thrown out last, and where it lies in the trash.
    private(set) var last: (item: CacheItem, now: URL)?

    /// Finds what may be large, then measures it, several at once; each stands on the shelf as soon as it is known.
    func scan() {
        guard !scanning else { return }
        (scanning, items) = (true, [])
        Task {
            defer { (scanning, at) = (false, Date()) }
            let found = await Task.detached(priority: .utility) { () -> (Result<[CacheItem], Error>, [Catalog.Kind]) in (Result { try RustCoreBridge.findLarge() }, Catalog.load().kinds) }.value
            kinds = found.1
            guard case .success(var rest) = found.0 else { if case .failure(let e) = found.0 { note = .init(word: e.localizedDescription, bad: true) }; return }
            await withTaskGroup(of: CacheItem.self) { group in
                func next() { if let i = rest.popLast() { group.addTask(priority: .utility) { var i = i; i.size = RustCoreBridge.size(of: i.path); return i } } }
                for _ in 0..<max(2, ProcessInfo.processInfo.activeProcessorCount / 3) { next() }
                for await i in group {
                    if i.size >= Self.least { items.insert(i, at: items.firstIndex { $0.size < i.size } ?? items.count) }
                    next()
                }
            }
        }
    }
    /// What is smaller is not worth a sack.
    private static let least: UInt64 = 50 << 20

    func throwOut(_ i: CacheItem) {
        guard !i.look else { return }
        do {
            var now: NSURL?
            try FileManager.default.trashItem(at: URL(fileURLWithPath: i.path), resultingItemURL: &now)
            items.removeAll { $0.id == i.id }
            picked = nil
            last = now.map { (i, $0 as URL) }
            note = .init(word: "\(i.title) 在垃圾桶裡了，清空後多 \(RustCoreBridge.say(Double(i.size), "bytes"))", undo: last != nil)
        } catch { note = .init(word: "丟不掉：\(error.localizedDescription)", bad: true) }
    }
    func throwOutAll() {
        let all = loose
        Task {
            let gone = await Task.detached(priority: .userInitiated) { Set(all.filter { (try? FileManager.default.trashItem(at: URL(fileURLWithPath: $0.path), resultingItemURL: nil)) != nil }.map(\.id)) }.value
            items.removeAll { gone.contains($0.id) }
            (picked, last) = (nil, nil)
            let size = RustCoreBridge.say(Double(all.filter { gone.contains($0.id) }.reduce(0) { $0 + $1.size }), "bytes")
            note = gone.count == all.count ? .init(word: "\(gone.count) 件在垃圾桶裡了，清空後多 \(size)") : .init(word: "\(gone.count) 件在垃圾桶裡了，\(all.count - gone.count) 件丟不掉", bad: true)
        }
    }
    func undo() {
        guard let (i, now) = last else { return }
        do {
            try FileManager.default.moveItem(at: now, to: URL(fileURLWithPath: i.path))
            items = (items + [i]).sorted { $0.size > $1.size }
            note = .init(word: "\(i.title) 放回去了")
        } catch { note = .init(word: "放不回去：\(error.localizedDescription)", bad: true) }
        last = nil
    }
    func hush() { note = .init() }

    func told() -> Told.Store {
        .init(items: shown.map { i in
            let k = kinds.firstIndex { $0.id == i.kind }
            return .init(name: i.title, path: i.path, word: k.map { kinds[$0].name } ?? i.kind, hue: k ?? 0, size: i.size, locked: i.look)
        }, scanning: scanning, scanned: at.map { $0.formatted(date: .omitted, time: .shortened) } ?? "", picked: picked.flatMap { p in shown.firstIndex { $0.id == p } }.map { $0 + 1 } ?? 0, only: only, loose: loose.reduce(0) { $0 + $1.size }, loose_count: loose.count)
    }
}

/// Programs, and what belongs to the one that is picked.
@MainActor @Observable final class Quay {
    private(set) var apps: [InstalledAppInfo] = []
    private(set) var loading = false
    private(set) var picked: InstalledAppInfo?
    private(set) var cargo: [AppLeftoverItem] = []
    private(set) var scanning = false
    var on: Set<String> = []
    private(set) var note = Told.Note()

    /// The largest first, once they have been weighed.
    var bySize = false

    /// Lists them at once; how large each is follows.
    func load() {
        guard !loading else { return }
        loading = true
        Task {
            apps = await AppUninstallerScanner.listInstalledApps()
            Icons.shared.want(apps.map { ($0.path, $0.path) })
            var rest = apps.map(\.path)
            await withTaskGroup(of: (String, UInt64).self) { group in
                func next() { if let p = rest.popLast() { group.addTask(priority: .utility) { (p, RustCoreBridge.size(of: p)) } } }
                for _ in 0..<max(2, ProcessInfo.processInfo.activeProcessorCount / 3) { next() }
                for await (path, size) in group {
                    if let i = apps.firstIndex(where: { $0.path == path }) { apps[i].bundleSizeBytes = size }
                    next()
                }
            }
            loading = false
        }
    }
    func pick(_ id: String) {
        guard let a = apps.first(where: { $0.id == id }) else { return }
        (picked, cargo, on, scanning) = (a, [], [], true)
        Task {
            let found = await AppUninstallerScanner.findLeftovers(for: a)
            guard picked?.id == a.id else { return }
            (cargo, on, scanning) = (found, Set(found.map(\.id)), false)
        }
    }
    var chosen: [AppLeftoverItem] { cargo.filter { on.contains($0.id) } }
    var weight: UInt64 { chosen.reduce(0) { $0 + $1.sizeBytes } }

    func ship() {
        guard let a = picked else { return }
        let paths = chosen.map(\.path), whole = on.contains(a.path)
        if whole, let id = a.bundleIdentifier { NSRunningApplication.runningApplications(withBundleIdentifier: id).forEach { $0.terminate() } }
        Task {
            try? await Task.sleep(for: .milliseconds(300))
            let done = await Task.detached(priority: .userInitiated) { AppUninstallerScanner.trashItems(paths: paths) }.value
            let freed = RustCoreBridge.say(Double(done.freedBytes), "bytes")
            if done.failed.isEmpty {
                note = .init(word: "\(a.name) \(done.trashedCount) 件在垃圾桶裡了，清空後多 \(freed)")
            } else {
                note = .init(word: "\(done.trashedCount) 件在垃圾桶裡，這些拿不走：\(done.failed.joined(separator: "、"))", bad: true)
            }
            if whole, done.failed.isEmpty { apps.removeAll { $0.id == a.id }; (picked, cargo, on) = (nil, [], []) } else { pick(a.id) }
        }
    }
    func hush() { note = .init() }

    func told(_ query: String, blind: Bool) -> Told.Pier {
        func app(_ a: InstalledAppInfo) -> Told.App { .init(id: a.path, name: a.name, version: a.version, size: a.bundleSizeBytes) }
        let all = bySize ? apps.sorted { $0.bundleSizeBytes > $1.bundleSizeBytes } : apps
        return .init(by_size: bySize, apps: all.filter { query.isEmpty || $0.name.localizedCaseInsensitiveContains(query) || $0.bundleIdentifier?.localizedCaseInsensitiveContains(query) == true }.map(app), loading: loading, blind: blind, picked: picked.map(app),
                     about: picked.map { $0.bundleIdentifier ?? $0.path } ?? "", cargo: cargo.map { .init(id: $0.id, name: ($0.path as NSString).lastPathComponent, path: PathAutocompleteEngine.abbreviateHome($0.path), kind: $0.kind, size: $0.sizeBytes, on: on.contains($0.id), main: $0.isApp) }, scanning: scanning)
    }
}

/// The Dock: its items, and how it behaves.
@MainActor @Observable final class Rails {
    private(set) var now = DockSnapshot()
    var draft = DockSettings()
    var picked = ""
    private(set) var note = Told.Note()

    func load() {
        now = DockManager.readSnapshot()
        draft = now.settings
        Icons.shared.want(now.items.compactMap { i in i.path.map { ($0, $0) } })
    }
    private func done(_ word: String) { note = .init(word: word); load() }
    func hush() { note = .init() }

    /// How the Dock is set, as this macOS knows it.
    var options: [Setting] {
        func flip(_ id: String, _ name: String, _ key: WritableKeyPath<DockSettings, Bool>, off: Bool = false) -> Setting { .flip("dock.\(id)", name, draft[keyPath: key], off: off) { self.draft[keyPath: key] = $0 } }
        return [flip("grow", "放大", \.magnification), flip("hide", "自動隱藏", \.autoHide), flip("fast", "馬上出現", \.fastAutoHide, off: !draft.autoHide), flip("recent", "最近使用", \.showRecents), flip("dim", "隱藏的變淡", \.showHiddenDimmed), flip("running", "只留執行中", \.staticOnly),
                .slide("dock.size", "圖示", draft.tileSize, in: 24...80, by: 2, said: "\(Int(draft.tileSize))") { self.draft.tileSize = $0 },
                .slide("dock.large", "放大到", draft.largeSize, in: 40...128, by: 2, said: "\(Int(draft.largeSize))", off: !draft.magnification) { self.draft.largeSize = $0 }]
    }
    static let presets: [(id: String, name: String, change: (inout DockSettings) -> Void)] = [
        ("slim", "平常藏著", { $0.autoHide = true; $0.fastAutoHide = true; $0.showRecents = false; $0.showHiddenDimmed = true; $0.tileSize = 44; $0.magnification = true; $0.largeSize = 62 }),
        ("stay", "一直看得到", { $0.autoHide = false; $0.fastAutoHide = false; $0.showRecents = false; $0.showHiddenDimmed = true; $0.staticOnly = false; $0.tileSize = 42; $0.magnification = true; $0.largeSize = 58 }),
    ]
    func apply() { _ = DockManager.applySettings(draft); done("套用了") }
    func removeBroken() { done("清掉 \(DockManager.removeBrokenItems()) 個") }
    func addGap() { _ = DockManager.addSmallSpacer(); done("加了一格，可以在 Dock 上拖著排") }
    func restore() { if DockManager.restoreBackup() { done("還原了") } }
    func takeOut() {
        guard let i = now.items.first(where: { $0.id == picked }), DockManager.removeItem(section: i.section, at: i.index) else { return }
        picked = ""
        done("\(i.label) 不在 Dock 上了")
    }
    func told() -> Told.Station {
        .init(wagons: now.items.map { .init(id: $0.id, name: $0.label, path: $0.path ?? "", spacer: $0.isSpacer, broken: $0.isBroken) }, picked: picked, options: options.map(\.row), presets: Self.presets.map { .init(id: $0.id, name: $0.name) }, saved: now.hasBackup, changed: draft != now.settings)
    }
}
