import AppKit
import MeownitorCore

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
