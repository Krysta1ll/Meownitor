import AppKit
import MeownitorCore

/// The item in the menu bar: what the person wants to read there. A click opens the small house, the other button the floating rod.
@MainActor final class MainStatusBarController: NSObject, NSPopoverDelegate {
    private let store: MonitorStore
    private var item: NSStatusItem?
    private var popover: NSPopover?
    private var view: SceneView?
    private var last = (title: "", alarm: false)
    private let autosave = "Meownitor.MainStatus"
    var onOpen: ((String?) -> Void)?
    var isOpen: Bool { popover != nil }

    init(store: MonitorStore) { self.store = store }

    func start() {
        guard item == nil else { return }
        // a new item stands as far right as others may
        let key = "Meownitor.MainStatusPriorityInit.v2"
        if !UserDefaults.standard.bool(forKey: key) { place(); UserDefaults.standard.set(true, forKey: key) }
        make()
        store.onRound = { [weak self] in self?.write() }
    }
    private func place() {
        UserDefaults.standard.set(290.0, forKey: "NSStatusItem Preferred Position \(autosave)")
        UserDefaults.standard.set(true, forKey: "NSStatusItem Visible \(autosave)")
    }
    func prioritizeRightSidePosition() {
        place()
        if let item { NSStatusBar.system.removeStatusItem(item) }
        last = ("", false)
        make()
    }
    private func make() {
        let i = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        i.autosaveName = autosave
        i.isVisible = true
        if let b = i.button {
            (b.target, b.action, b.imagePosition) = (self, #selector(struck), .imageLeading)
            b.sendAction(on: [.leftMouseUp, .rightMouseUp])
            b.font = .monospacedDigitSystemFont(ofSize: 12.5, weight: .medium)
            b.image = Self.mark(false)
            b.setAccessibilityLabel("Meownitor")
        }
        item = i
        write()
    }

    /// Two ears; wide eyes while something is wrong.
    private static func mark(_ alarm: Bool) -> NSImage {
        let rows = alarm ? ["a.....a", "aa...aa", "aaaaaaa", "a..a..a", "a..a..a", "aaaaaaa", ".aa.aa.", "..aaa.."] : ["a.....a", "aa...aa", "aaaaaaa", "aaaaaaa", "a.aaa.a", "aaaaaaa", "aaa.aaa", ".aaaaa."]
        let image = NSImage(size: NSSize(width: 16, height: 16), flipped: true) { _ in
            NSColor.black.setFill()
            for (y, row) in rows.enumerated() { for (x, c) in row.enumerated() where c == "a" { NSRect(x: 1 + x * 2, y: y * 2, width: 2, height: 2).fill() } }
            return true
        }
        image.isTemplate = true
        return image
    }

    private func write() {
        guard let b = item?.button else { return }
        let title = store.barTitle, alarm = store.alarm != nil
        if alarm != last.alarm { b.image = Self.mark(alarm) }
        if title != last.title {
            b.title = title.isEmpty ? "" : " " + title
            b.toolTip = store.arrangement.bar.compactMap(store.measure).map { "\($0.name) \(store.said($0.id))" }.joined(separator: "\n")
        }
        last = (title, alarm)
    }

    @objc private func struck(_ b: NSStatusBarButton) {
        let e = NSApp.currentEvent
        if e?.type == .rightMouseUp || e?.modifierFlags.contains(.control) == true {
            close()
            store.tidy.toggleIsland()
        } else if popover != nil { close() } else {
            store.tidy.hideIsland()
            open(from: b)
        }
    }

    // MARK: The small house

    private func open(from b: NSStatusBarButton) {
        let v = SceneView("clock")
        v.stage.drags = false
        v.escaped = { [weak self] in if self?.store.ask != nil { self?.store.ask = nil } else { self?.close() } }
        v.acted = { [weak self] in self?.act($0, $1) }
        view = v
        let c = NSViewController()
        c.view = v
        let p = NSPopover()
        (p.behavior, p.delegate, p.contentViewController) = (.transient, self, c)
        popover = p
        store.looks += 1
        store.looksAtPrograms = true
        tell()
        p.show(relativeTo: b.bounds, of: b, preferredEdge: .minY)
        v.window?.makeKey()
        v.window?.makeFirstResponder(v.stage)
    }
    func close() { popover?.performClose(nil) }
    func popoverDidClose(_ note: Notification) {
        (popover, view) = (nil, nil)
        store.ask = nil
        store.looks -= 1
        if store.looks == 0 { store.looksAtPrograms = false }
    }

    private func tell() {
        guard let view else { return }
        withObservationTracking {
            let s = store, a = s.arrangement
            let course = s.measure(a.course) ?? s.measure("cpu")
            view.tell([
                ("mood", Told.Mood(busy: (s.readings["cpu"]?.value ?? 0) / 100, alarm: s.alarm, alarms: s.alarms.count)),
                ("clock", Told.Clock(course: course.map { s.panel($0, span: 0) } ?? .init(), facts: a.clock.compactMap(s.measure).map { s.panel($0, span: 0) }, taste: a.taste, step: Arrangement.spans[0].step)),
                ("programs", Told.Programs(rows: s.programs.sorted { $0.cpuPercent > $1.cpuPercent }.prefix(5).map(Told.Program.init), sort: 0, total: s.programs.count)),
                ("ask", s.ask.map { a in Told.Question(title: a.title, lines: a.lines, answers: a.answers.enumerated().map { .init(id: "yes:\($0)", word: $1.word) } + [.init(id: "no", word: "取消")]) } ?? .init()),
                ("note", s.note),
            ])
            let size = view.size()
            if popover?.contentSize != size { popover?.contentSize = size }
        } onChange: { [weak self] in DispatchQueue.main.async { MainActor.assumeIsolated { self?.tell() } } }
    }

    private func act(_ id: String, _ v: Double) {
        let what = String(id.drop { $0 != ":" }.dropFirst())
        switch id.prefix(while: { $0 != ":" }) {
        case "go": close(); onOpen?(what)
        case "kill": store.askToEnd(id: what)
        case "yes": if let n = Int(what), let a = store.ask { store.ask = nil; a.answers[n].go() }
        case "no": store.ask = nil
        case "hush": if what == "alarm" { store.alarm = nil } else { store.note = .init() }
        case "island": close(); store.tidy.toggleIsland()
        case "quit": NSApp.terminate(nil)
        default: break
        }
    }
}
