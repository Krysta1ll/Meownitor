import AppKit
import MeownitorCore

/// The window: which place it shows, what that place is told, and what is done when something in it is struck.
@MainActor final class Lookout: NSObject, NSWindowDelegate, NSMenuItemValidation {
    static let places: [(id: String, name: String)] = [("view", "總覽"), ("field", "程式"), ("stall", "帳單"), ("store", "清理"), ("pier", "卸載"), ("house", "Finder"), ("station", "Dock"), ("line", "選單列"), ("tower", "提醒")]

    /// What only this window knows.
    @MainActor @Observable final class State {
        var place = "view"
        var editing = false
        var sort = ProcessSortMode.cpu
        var kind = 0
        var find: [String: String] = [:]
        var draft: GcpConfig?
        var form: Form?
    }

    let store: MonitorStore
    let state = State()
    private let statusBar: MainStatusBarController
    private let room = Storeroom.shared, quay = Quay(), rails = Rails()
    private var window: NSWindow?
    private var view: SceneView?
    /// The settings that are on show, by their ids.
    private var settings: [String: Setting] = [:]
    private var waiting = false
    private var hush: Task<Void, Never>?
    private var noted = ""

    init(store: MonitorStore, statusBar: MainStatusBarController) { (self.store, self.statusBar) = (store, statusBar) }

    // MARK: The window

    func open(_ place: String? = nil) {
        if window == nil {
            NSApp.setActivationPolicy(.regular)
            let w = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1120, height: 740), styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView], backing: .buffered, defer: false)
            w.title = "Meownitor"
            (w.titleVisibility, w.titlebarAppearsTransparent, w.isReleasedWhenClosed) = (.hidden, true, false)
            w.contentMinSize = NSSize(width: 960, height: 640)
            let v = SceneView(state.place)
            v.acted = { [weak self] in self?.act($0, $1) }
            v.text = { [weak self] in self?.text($0) ?? "" }
            v.written = { [weak self] in self?.write($0, $1) }
            v.entered = { [weak self] id in if id.hasPrefix("text:"), self?.state.form != nil { self?.act("yes:form", 1) } }
            v.escaped = { [weak self] in self?.escape() }
            v.stage.context = { [weak self] in self?.menu(for: $0) }
            w.contentView = v
            w.delegate = self
            w.center()
            w.setFrameAutosaveName("Meownitor")
            (window, view) = (w, v)
            store.looks += 1
            enter(place ?? state.place)
        } else if let place { enter(place) }
        window?.makeKeyAndOrderFront(nil)
        window?.makeFirstResponder(view?.stage)
        NSApp.activate()
    }

    func windowWillClose(_ note: Notification) {
        (view, window) = (nil, nil)
        settings = [:]
        store.looks -= 1
        store.looksAtPrograms = statusBar.isOpen
        (state.form, state.draft, state.editing) = (nil, nil, false)
        NSApp.setActivationPolicy(.accessory)
    }

    private func enter(_ place: String) {
        guard Self.places.contains(where: { $0.id == place }) else { return }
        state.place = place
        view?.go(place)
        store.looksAtPrograms = place == "view" || place == "field" || statusBar.isOpen
        switch place {
        case "store": if room.items.isEmpty { room.scan() }
        case "pier": store.permissions.refreshStatus(); if quay.apps.isEmpty { quay.load() }
        case "house": store.finder.refreshWindows()
        case "station": rails.load()
        case "line": store.tidy.refreshApps(); wantCloths()
        case "tower": store.permissions.refreshStatus()
        case "stall": if store.billing.report == nil { store.billing.reloadFromDisk() }
        default: break
        }
        tell()
    }
    private func wantCloths() { Icons.shared.want(store.tidy.discoveredApps.compactMap { a in a.bundleURL.map { (a.id, $0.path) } }) }

    // MARK: What the place is told

    /// Tells it, and again whenever something it was told of has changed.
    private func tell() {
        guard let view else { return }
        withObservationTracking {
            settings = [:]
            let parts = self.parts()
            view.tell(parts)
        } onChange: { [weak self] in
            DispatchQueue.main.async { MainActor.assumeIsolated { self?.later() } }
        }
    }
    private func later() {
        guard !waiting else { return }
        waiting = true
        DispatchQueue.main.async { MainActor.assumeIsolated { self.waiting = false; self.tell() } }
    }

    private func show(_ all: [Setting]) -> [Told.Row] {
        for s in all { settings[s.row.id] = s }
        return all.map(\.row)
    }

    private func parts() -> [(String, (any Encodable)?)] {
        let s = store, place = state.place
        let note = [s.note, room.note, quay.note, rails.note, .init(word: s.finder.statusNote ?? ""), billNote].first { !$0.word.isEmpty } ?? .init()
        hushLater(note)
        var out: [(String, (any Encodable)?)] = [
            ("mood", Told.Mood(busy: (s.readings["cpu"]?.value ?? 0) / 100, alarm: s.alarm, alarms: s.alarms.count)),
            ("note", note),
            ("ask", s.ask.map { a in Told.Question(title: a.title, lines: a.lines, answers: a.answers.enumerated().map { .init(id: "yes:\($0)", word: $1.word) } + [.init(id: "no", word: "取消")]) } ?? .init()),
        ]
        switch place {
        case "view":
            let tiles = s.tiles, shown = Set(tiles.map(\.id))
            out.append(("overview", Told.Overview(about: about, panels: tiles.compactMap { t in s.measure(t.id).map { s.panel($0, t) } }, spans: Arrangement.spans.map(\.name), span: s.arrangement.span, step: Arrangement.spans[s.arrangement.span].step,
                                                  taste: s.arrangement.taste, editing: state.editing, others: s.measures.filter { !shown.contains($0.id) }.map { .init(id: $0.id, name: $0.name) })))
            out.append(("coins", s.billing.report.map { r in Double(r.total_remaining_credit_micros) / Double(max(1, r.total_original_active_credit_micros)) } ?? 0))
        case "field":
            let find = state.find["programs"] ?? ""
            let all = s.programs.filter { find.isEmpty || $0.name.localizedCaseInsensitiveContains(find) || String($0.id).hasPrefix(find) }
            let rows = switch state.sort { case .cpu: all.sorted { $0.cpuPercent > $1.cpuPercent }; case .memory: all.sorted { $0.memoryBytes > $1.memoryBytes }; case .name: all.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending } }
            out.append(("programs", Told.Programs(rows: rows.map(Told.Program.init), sort: ProcessSortMode.allCases.firstIndex(of: state.sort) ?? 0, total: s.programs.count)))
        case "stall":
            let b = s.billing
            let link = GcpBillingStore.link({ self.state.draft ?? b.config }, { self.state.draft = $0 }), options = b.options
            _ = show(link + options)
            out.append(("bill", b.told(kind: state.kind, draft: state.draft ?? b.config, rows: link, options: options)))
            out.append(("balance", b.report.map { RustCoreBridge.money($0.total_remaining_credit_micros, $0.currency) } ?? "—"))
            out.append(("coins", b.report.map { r in Double(r.total_remaining_credit_micros) / Double(max(1, r.total_original_active_credit_micros)) } ?? 0))
        case "store":
            out.append(("store", room.told()))
            out.append(("disks", disks))
        case "pier": out.append(("pier", quay.told(state.find["apps"] ?? "", blind: !s.permissions.hasFullDiskAccess)))
        case "house":
            let find = state.find["panes"] ?? ""
            out.append(("house", Told.House(panes: s.finder.panes.filter { find.isEmpty || $0.title.localizedCaseInsensitiveContains(find) || $0.path.localizedCaseInsensitiveContains(find) }, options: show(s.finder.options))))
        case "station": _ = show(rails.options); out.append(("station", rails.told()))
        case "line":
            let a = s.arrangement
            out.append(("washing", Told.Washing(cloths: s.tidy.discoveredApps.map { .init(id: $0.id, name: $0.name, pinned: s.tidy.isPinned($0.id), quiet: $0.isMenuBarOnly) }, hidden: s.tidy.config.hiddenAppIDs.count, preview: s.barTitle,
                                                shown: s.figures.map { .init(id: $0.id, name: $0.name, said: s.said($0.id), bar: a.bar.contains($0.id), clock: a.clock.contains($0.id) || a.course == $0.id, island: a.island.contains($0.id)) }, access: s.permissions.hasAccessibility)))
        case "tower":
            let p = s.permissions
            func key(_ id: String, _ name: String, _ has: Bool, off: Bool = false) -> Told.Row { .init(id: id, name: name, kind: "", at: has ? 1 : 0, off: off) }
            out.append(("tower", Told.Tower(alarms: s.alarms.map(\.alarm), rules: s.rules.map(watch), taste: s.arrangement.taste,
                                            keys: [key("disk", "完整磁碟", p.hasFullDiskAccess), key("access", PermissionsManager.accessName, p.hasAccessibility), key("notes", "通知", p.hasNotifications), key("apps", "管理 App", true, off: true)],
                                            options: show([.pick("look", "", Look.Way.allCases.map(\.name), Look.Way.allCases.firstIndex(of: Look.shared.way) ?? 0) { Look.shared.way = Look.Way.allCases[$0] }]))))
        default: break
        }
        out.append(("form", state.form.map { f in Told.Form(title: f.title, note: f.note, bad: f.bad, rows: show(f.rows()), instant: f.instant, drop: f.drop == nil ? "" : "drop:form") } ?? .init()))
        return out
    }

    /// Good news goes by itself after a while; what went wrong stays until it is put away.
    private func hushLater(_ n: Told.Note) {
        guard n.word != noted else { return }
        noted = n.word
        hush?.cancel()
        guard !n.word.isEmpty, !n.bad else { return }
        hush = Task { try? await Task.sleep(for: .seconds(n.undo ? 20 : 6)); if !Task.isCancelled { self.act("hush", 1) } }
    }
    private var billNote: Told.Note {
        if case .failed(let why) = store.billing.syncState { return .init(word: why.replacingOccurrences(of: "\n", with: "  "), bad: true) }
        return .init(word: store.billing.statusToast ?? "")
    }
    private lazy var machine = [sysctlText("machdep.cpu.brand_string"), RustCoreBridge.say(Double(ProcessInfo.processInfo.physicalMemory), "bytes")].compactMap { $0 }.joined(separator: " · ")
    private var about: String { "\(machine) · 開機 \(RustCoreBridge.say((ProcessInfo.processInfo.systemUptime / 60).rounded(.down), "minutes"))" }
    private var disks: [Told.Disk] {
        store.measures.filter { $0.id.hasPrefix("disk.") && $0.shape == .split }.compactMap { m in
            guard let r = store.readings[m.id], let free = r.value else { return nil }
            return .init(name: m.name, used: UInt64(max(0, r.whole - free)), total: UInt64(r.whole), free: UInt64(max(0, free)), low: store.rules.contains { $0.on && $0.measure == m.id && $0.broken(by: free) })
        }
    }
    private func watch(_ r: Rule) -> Told.Watch {
        let m = store.measure(r.measure), v = store.readings[r.measure]?.value
        let most = m?.most ?? max(r.limit * 1.6, v ?? 0, 1)
        return .init(id: r.id, name: m?.name ?? r.measure, unit: m?.unit ?? "", value: v, least: m?.least ?? min(0, r.limit), most: most, limit: r.limit, over: r.over, seconds: r.seconds, does: r.does.name, on: r.on, ringing: store.ringing.contains(r.id))
    }

    // MARK: The settings

    private func options() -> Form {
        let f = Form("設定")
        f.instant = true
        f.rows = { [store, state] in
            let paces = [1, 2, 5, 10], ways = Look.Way.allCases, a = store.arrangement
            let courses = store.measures.filter { $0.shape == .course }
            var all: [Setting] = []
            all.append(.pick("pace", "多久量一次", paces.map { "\($0) 秒" }, paces.firstIndex(of: a.pace) ?? 1) { store.arrangement.pace = paces[$0] })
            all.append(.pick("bits", "網路用", ["位元組 MB/s", "位元 Mbit/s"], a.taste.bits ? 1 : 0) { store.arrangement.taste.bits = $0 == 1 })
            all.append(.pick("fahrenheit", "溫度用", ["°C", "°F"], a.taste.fahrenheit ? 1 : 0) { store.arrangement.taste.fahrenheit = $0 == 1 })
            all.append(.pick("look", "看起來", ways.map(\.name), ways.firstIndex(of: Look.shared.way) ?? 0) { Look.shared.way = ways[$0] })
            all.append(.choose("course", "小窗裡的圖", courses.map(\.name), courses.firstIndex { $0.id == a.course } ?? 0) { store.arrangement.course = courses[$0].id })
            all.append(.flip("login", "登入時打開", store.tidy.launchAtLogin) { store.tidy.setLaunchAtLogin($0) })
            let often = [0, 1, 7, 30]
            all.append(.pick("clean", "自動清理", ["不要", "每天", "每週", "每月"], often.firstIndex(of: Storeroom.shared.every) ?? 0) { Storeroom.shared.every = often[$0] })
            all.append(.act("catalog", "清理和卸載的清單", "打開檔案") {
                do { try RustCoreBridge.writeCatalog(); NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: RustCoreBridge.catalogPath)]) } catch { store.note = .init(word: error.localizedDescription, bad: true) }
            })
            for m in store.own { all.append(.act("own.\(m.id)", m.name, "編輯") { state.form = .own(m, store) }) }
            all.append(.act("own.new", "自己加一個", "新增") { state.form = .own(nil, store) })
            return all
        }
        return f
    }
    /// Taking icons off the menu bar: the system's own way first, then Meownitor's with what it costs.
    private func tuck(_ id: String?) -> Form {
        let f = Form("收起選單列的圖示"), t = store.tidy
        f.instant = true
        f.rows = {
            let name = id.flatMap { i in t.discoveredApps.first { $0.id == i }?.name }
            f.note = t.curtainNote
            f.bad = !t.curtainNote.isEmpty
            var all: [Setting] = [.say("a", "穩當的辦法：在系統設定的選單列裡，把\(name.map { " \($0) " } ?? "不要的")關掉。"), .say("b", "關掉後，在 Meownitor 的懸浮列按它就能打開。"),
                                  .act("system", "系統設定", "打開") { t.openSystemMenuBarSettings() },
                                  .say("c", "或者讓 Meownitor 收。這辦法 Apple 沒公開，macOS 27.4 測試版已經擋掉。"), .say("d", "開著時要先點一下，時鐘和通知中心才有反應，"), .say("e", "也看不到麥克風、相機正在用的提示。Meownitor 一關就全部回來。"),
                                  .flip("tucks", "讓 Meownitor 收", t.tucks) { t.setTucks($0) }]
            if t.tucks { all += t.discoveredApps.map { a in .flip("tuck.\(a.id)", a.name, t.isTucked(a.id)) { _ in t.tuck(a.id) } } }
            return all
        }
        return f
    }
    func openTuck(_ id: String?) { open("line"); state.form = tuck(id) }
    @objc func openOptions() { open(); state.form = options() }
    @objc func find() { if view?.write(in: "find:") != true { open("field"); DispatchQueue.main.async { self.view?.write(in: "find:") } } }
    @objc func refresh() {
        switch state.place { case "store": room.scan(); case "pier": quay.load(); case "house": store.finder.refreshWindows(); case "station": rails.load(); case "line": store.tidy.refreshApps(); wantCloths(); default: store.wake() }
    }
    @objc func undoLast() { room.undo() }
    func validateMenuItem(_ item: NSMenuItem) -> Bool { item.action != #selector(undoLast) || !room.ledger.batches.isEmpty }

    // MARK: Fields

    private func text(_ id: String) -> String {
        if id.hasPrefix("find:") { return state.find[String(id.dropFirst(5))] ?? "" }
        return settings[String(id.dropFirst(5))]?.text() ?? ""
    }
    private func write(_ id: String, _ s: String) {
        if id.hasPrefix("find:") { state.find[String(id.dropFirst(5))] = s } else { settings[String(id.dropFirst(5))]?.set(.write(s)) }
    }
    private func escape() {
        if store.ask != nil { store.ask = nil } else if state.form != nil { state.form = nil } else if state.editing { state.editing = false } else if state.place != "view" { enter("view") }
    }

    // MARK: What is struck

    private func act(_ id: String, _ v: Double) {
        let p = id.split(separator: ":", maxSplits: 2, omittingEmptySubsequences: false).map(String.init), what = p.count > 1 ? p[1] : "", rest = p.count > 2 ? p[2] : ""
        let tail = p.count > 1 ? String(id.dropFirst(p[0].count + 1)) : ""
        let s = store
        switch p[0] {
        case "go": enter(what)
        case "no": escape()
        case "yes":
            if what == "form" {
                guard let f = state.form else { return }
                if let wrong = f.save() { (f.note, f.bad) = (wrong, true) } else {
                    // a new bell hangs last: there it is seen
                    let rang = f.title == Form.newRule
                    state.form = nil
                    if rang { DispatchQueue.main.async { self.view?.strike("page:999") } }
                }
            } else if let n = Int(what), let a = s.ask, a.answers.indices.contains(n) { s.ask = nil; a.answers[n].go() }
        case "drop": state.form?.drop?(); state.form = nil
        case "hush": if what == "alarm" { s.alarm = nil } else { s.note = .init(); room.hush(); quay.hush(); rails.hush(); s.finder.hush(); s.billing.dismissToast() }
        case "undo": room.undo()
        // every option anywhere
        case "flip": settings[tail]?.set(.flip)
        case "do": settings[tail]?.set(.act)
        case "slide": settings[tail]?.set(.slide(v))
        case "pick", "step": if let n = Int(rest) { settings[what]?.set(p[0] == "pick" ? .pick(n) : .step(n)) }
        case "menu": choose(tail, id)
        // the overview
        case "span": s.arrangement.span = Int(what) ?? 0
        case "tiles":
            switch what { case "edit": state.editing.toggle(); case "own": state.form = .own(nil, s); case "options": state.form = options(); default: s.arrangement.tiles = nil }
        case "tile": arrange(what, rest)
        // programs
        case "kill": s.askToEnd(id: what)
        case "row": s.askToEnd(id: what)
        case "sort": state.sort = ProcessSortMode.allCases[min(2, Int(what) ?? 0)]
        case "again": switch what { case "apps": quay.load(); default: refresh() }
        // the ledger
        case "bill": bill(what, rest)
        case "month": s.billing.turnMonth(what == "later" ? 1 : -1)
        case "kind": state.kind = Int(what) ?? 0
        case "grant":
            if what == "new" { state.form = .grant(nil, s.billing) } else if let g = s.billing.grants.first(where: { $0.id == rest }) {
                if what == "edit" { state.form = .grant(g, s.billing) } else { s.ask = Ask(title: "刪除 \(g.name)？", lines: ["\(RustCoreBridge.money(g.original_micros, g.currency))，\(g.granted_on) 入帳", "刪了不能復原"], answers: [("刪除", { s.billing.deleteGrant(id: rest) })]) }
            }
        case "due":
            if what == "new" { state.form = .due(nil, s.billing) } else if var r = s.billing.recurringRules.first(where: { $0.id == rest }) {
                switch what {
                case "edit": state.form = .due(r, s.billing)
                case "flip": r.enabled.toggle(); s.billing.upsertRule(r)
                default: s.ask = Ask(title: "刪除 \(r.name)？", lines: ["之後不再自動入帳", "刪了不能復原"], answers: [("刪除", { s.billing.deleteRule(id: rest) })])
                }
            }
        // the storehouse
        case "sack":
            switch what {
            case "show": if let i = picked { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: i.path)]) }
            case "throw": if let i = picked { throwOut([i]) }
            case "keep": if let i = picked { room.keep(i) }
            default:
                guard let n = Int(what), room.shown.indices.contains(n) else { return }
                let i = room.shown[n]
                if rest == "tick" { room.toggle(i) } else if v == 2 { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: i.path)]) } else { room.picked = rest == "off" || room.picked == i.id ? nil : i.id }
            }
        case "store":
            switch what {
            case "tab": (room.tab, room.picked) = (rest, nil)
            case "go": throwOut(room.chosen)
            case "suggest": room.suggest()
            case "none": room.tickNone()
            case "back": room.undo()
            case "forget":
                s.ask = Ask(title: "永久刪除 \(RustCoreBridge.say(Double(room.ledger.size), "bytes"))？", lines: ["只刪從這裡清掉的，垃圾桶裡別的東西不動", "刪了就不能放回去"], answers: [("永久刪除", { self.room.forget() })])
            default: room.scan()
            }
        // the pier
        case "app": quay.pick(tail)
        case "apps": quay.bySize = what == "1"
        case "tick": if quay.on.contains(tail) { quay.on.remove(tail) } else { quay.on.insert(tail) }
        case "show": NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: tail)])
        case "pier":
            guard let a = quay.picked, !quay.chosen.isEmpty else { return }
            var lines = ["\(quay.chosen.count) 件，\(RustCoreBridge.say(Double(quay.weight), "bytes"))，放進垃圾桶"]
            if quay.on.contains(a.path), let b = a.bundleIdentifier, !NSRunningApplication.runningApplications(withBundleIdentifier: b).isEmpty { lines.append("它正在執行，會先關掉") }
            s.ask = Ask(title: "卸載 \(a.name)？", lines: lines, answers: [("運走", { self.quay.ship() })])
        case "allow":
            switch what { case "disk": s.permissions.openFullDiskAccessSettings(); case "access":
                s.ask = Ask(title: "打開「\(PermissionsManager.accessName)」？", lines: ["到處都能用快速鍵，懸浮列能打開別的程式的選單", "給了以後，Meownitor 看得到也動得了其他程式", "不給也可以，其他功能照常"], answers: [("去打開", { s.permissions.requestAccessibility() })])
             case "notes": s.permissions.requestNotifications(); default: s.permissions.openAppManagementSettings() }
        // Finder
        case "pane": if let w = pane(what) { s.finder.focusWindow(w) }
        case "close": if let w = pane(what) { s.finder.closeWindow(w) }
        case "panes": switch what { case "merge": s.finder.mergeAllToTabs(); case "tile": s.finder.tileTopTwo(); default: s.finder.deduplicate() }
        case "plate": s.finder.addressBar.show()
        case "sill": s.finder.toggleHUD()
        case "house": if what == "tabs" { s.finder.enableTabFriendlyDefaults() } else { s.finder.openFinderExtensionsSettings() }
        // the Dock
        case "wagon": rails.picked = rails.picked == tail ? "" : tail
        case "dock":
            switch what { case "apply": rails.apply(); case "broken": rails.removeBroken(); case "gap": rails.addGap(); case "undo": rails.restore(); case "out": rails.takeOut()
            default: if let p = Rails.presets.first(where: { $0.id == rest }) { p.change(&rails.draft) } }
        // the menu bar
        case "cloth": if what == "all" { s.tidy.restoreHiddenApps() } else if let a = s.tidy.discoveredApps.first(where: { $0.id == tail }) { s.tidy.triggerApp(a) }
        case "peg": s.tidy.togglePin(tail)
        case "island": s.tidy.toggleIsland()
        case "shown": shown(what, rest)
        case "bar": if what == "tuck" { state.form = tuck(nil) } else if what == "right" { statusBar.prioritizeRightSidePosition() } else { s.tidy.openSystemMenuBarSettings() }
        // the bells
        case "rule":
            if what == "new" { state.form = .rule(nil, s) } else if let i = s.rules.firstIndex(where: { $0.id == rest }) { if what == "edit" { state.form = .rule(s.rules[i], s) } else { s.rules[i].on.toggle() } }
        case "limit":
            guard let i = s.rules.firstIndex(where: { $0.id == tail }) else { return }
            let w = watch(s.rules[i]), raw = w.least + (1 - v) * (w.most - w.least), size = pow(10, (log10(max(1e-9, w.most - w.least)) - 2).rounded(.down))
            s.rules[i].limit = (raw / size).rounded() * size
        case "tower": s.forgetAlarms()
        default: break
        }
    }

    private var picked: JunkItem? { room.items.first { $0.id == room.picked } }

    /// Says what it means before anything goes that does not come back by itself.
    private func throwOut(_ all: [JunkItem]) {
        guard !all.isEmpty else { return }
        let size = RustCoreBridge.say(Double(all.reduce(0) { $0 + $1.size }), "bytes")
        let machines = all.filter { $0.simulator != nil }, left = all.filter(\.left), fetched = all.filter { $0.ask && $0.simulator == nil && !$0.left }
        var lines = [machines.count == all.count ? "模擬器是測試 App 用的假 iPhone。會直接刪除，不能放回去" : "\(size)，先放進垃圾桶，可以放回去"]
        if !machines.isEmpty, machines.count < all.count { lines.append("\(machines.count) 台模擬器（測試用的假 iPhone）會直接刪除，不能放回去") }
        if !fetched.isEmpty { lines.append(fetched.count == 1 ? "\(fetched[0].title)：\(fetched[0].after)" : "\(fetched.count) 件要用時得重新下載或重做") }
        if !left.isEmpty { lines.append("\(left.count) 件是找不到的程式留下的，裡面可能有它的資料") }
        store.ask = Ask(title: all.count == 1 ? "清掉 \(all[0].title)？" : "清掉 \(all.count) 件？", lines: lines, answers: [("清掉", { self.room.throwOut(all) })])
    }
    private func pane(_ id: String) -> FinderWindowInfo? { store.finder.windows.first { String($0.id) == id } }

    private func arrange(_ what: String, _ id: String) {
        store.change { t in
            guard let i = t.firstIndex(where: { $0.id == id }) else {
                if what == "add", let m = store.measure(id) { t.append(.init(id: id, wide: m.wide, high: m.high)) }
                return
            }
            switch what {
            case "left" where i > 0: t.swapAt(i, i - 1)
            case "right" where i + 1 < t.count: t.swapAt(i, i + 1)
            case "size":
                let sizes = [(1, 1), (2, 1), (1, 2), (2, 2), (3, 2)], n = sizes.firstIndex { $0 == (t[i].wide, t[i].high) } ?? -1
                (t[i].wide, t[i].high) = sizes[(n + 1) % sizes.count]
            case "drop": t.remove(at: i)
            default: break
            }
        }
    }
    private func shown(_ place: String, _ id: String) {
        let key: WritableKeyPath<Arrangement, [String]> = place == "bar" ? \.bar : place == "clock" ? \.clock : \.island
        if let i = store.arrangement[keyPath: key].firstIndex(of: id) { store.arrangement[keyPath: key].remove(at: i) } else { store.arrangement[keyPath: key].append(id) }
        store.onRound?()
    }
    private func bill(_ what: String, _ rest: String) {
        let b = store.billing
        switch what {
        case "sync": if b.config.bq_dataset.isEmpty || b.config.bq_table.isEmpty { view?.strike("tab:2"); b.discoverBigQuery() } else { b.syncBigQueryNow() }
        case "csv": b.exportMonthlyCsv()
        case "find": b.discoverBigQuery()
        case "console": if let u = URL(string: "https://console.cloud.google.com/billing" + (b.config.billing_account_id.isEmpty ? "" : "/\(b.config.billing_account_id)/export/bigquery")) { NSWorkspace.shared.open(u) }
        case "use": if let i = Int(rest), b.discoveredTables.indices.contains(i) { state.draft = nil; b.applyDiscoveredTable(b.discoveredTables[i]) }
        default: if let d = state.draft { b.saveConfig(d); state.draft = nil }
        }
    }

    /// The menu of a setting that is one of many.
    private func choose(_ id: String, _ spot: String) {
        guard let s = settings[id], let view, let at = view.stage.spots.last(where: { $0.id == spot }) else { return }
        let m = NSMenu()
        for (i, word) in s.row.words.enumerated() { let item = m.add(word) { s.set(.pick(i)) }; item.state = i == s.row.at ? .on : .off }
        m.popUp(positioning: m.items.indices.contains(s.row.at) ? m.items[s.row.at] : nil, at: NSPoint(x: at.x, y: at.y), in: view.stage)
    }

    // MARK: The other button

    private func menu(for spot: ZijingStage.Spot?) -> NSMenu? {
        guard let spot, let i = spot.id.firstIndex(of: ":") else { return nil }
        let head = spot.id[..<i], id = String(spot.id[spot.id.index(after: i)...])
        let m = NSMenu()
        func reveal(_ path: String) {
            guard !path.isEmpty else { return }
            m.add("在 Finder 顯示") { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)]) }
            m.add("拷貝路徑") { NSPasteboard.general.clearContents(); NSPasteboard.general.setString(path, forType: .string) }
        }
        switch head {
        case "row", "kill":
            guard let p = store.programs.first(where: { String($0.id) == id }) else { return nil }
            m.add("結束…") { self.store.askToEnd(p) }
            m.addItem(.separator())
            reveal(p.path)
            m.add("拷貝 PID") { NSPasteboard.general.clearContents(); NSPasteboard.general.setString(id, forType: .string) }
        case "sack":
            guard let n = Int(id), room.shown.indices.contains(n) else { return nil }
            let i = room.shown[n]
            if i.canGo, !room.isKept(i) { m.add("清掉…") { self.throwOut([i]) } }
            if !i.look { m.add(room.isKept(i) ? "不用留著" : "一直留著") { self.room.keep(i) }; m.addItem(.separator()) }
            reveal(i.path)
        case "app": m.add("看它留下什麼") { self.quay.pick(id) }; reveal(id)
        case "tick": reveal(id)
        case "pane":
            guard let w = pane(id) else { return nil }
            m.add("到前面") { self.store.finder.focusWindow(w) }
            m.add("關閉") { self.store.finder.closeWindow(w) }
            reveal(PathAutocompleteEngine.normalizePath(w.path))
        case "wagon": if let w = rails.now.items.first(where: { $0.id == id }) { m.add("移出 Dock") { self.rails.picked = id; self.rails.takeOut() }; reveal(w.path ?? "") }
        case "cloth", "peg": return store.tidy.menu(for: id)
        case "limit", "rule": if let r = store.rules.first(where: { id.hasSuffix($0.id) }) { m.add("編輯…") { self.state.form = .rule(r, self.store) }; m.add("刪除") { self.store.rules.removeAll { $0.id == r.id } } }
        default: return nil
        }
        return m.items.isEmpty ? nil : m
    }
}

extension Told.Program { init(_ p: ProcessEntry) { self.init(id: p.id, name: p.name, path: p.path, cpu: p.cpuPercent, memory: p.memoryBytes) } }

/// A menu item that knows itself what it does.
private final class DoItem: NSMenuItem {
    let go: @MainActor () -> Void
    init(_ title: String, _ go: @escaping @MainActor () -> Void) { self.go = go; super.init(title: title, action: #selector(act), keyEquivalent: ""); target = self }
    required init(coder: NSCoder) { fatalError("not from a file") }
    @objc @MainActor func act() { go() }
}
extension NSMenu { @MainActor @discardableResult func add(_ title: String, _ go: @escaping @MainActor () -> Void) -> NSMenuItem { let i = DoItem(title, go); addItem(i); return i } }
