import AppKit
import MeownitorCore

/// Lives in the menu bar; the window is made when it is opened and gone when it is closed.
@MainActor final class AppDelegate: NSObject, NSApplicationDelegate {
    private let store = MonitorStore()
    private lazy var statusBar = MainStatusBarController(store: store)
    private lazy var lookout = Lookout(store: store, statusBar: statusBar)

    func applicationDidFinishLaunching(_ note: Notification) {
        NSApp.setActivationPolicy(.accessory)
        NSApp.appearance = Look.shared.way.appearance
        NSApp.mainMenu = menu()
        statusBar.onOpen = { [weak self] in self?.lookout.open($0) }
        store.tidy.onOpen = { [weak self] in self?.lookout.open("line") }
        store.tidy.onTuck = { [weak self] in self?.lookout.openTuck($0) }
        statusBar.start()
        Storeroom.shared.start()
    }
    func applicationWillTerminate(_ note: Notification) { store.tidy.letGo() }
    func applicationShouldTerminateAfterLastWindowClosed(_ app: NSApplication) -> Bool { false }
    func applicationShouldHandleReopen(_ app: NSApplication, hasVisibleWindows: Bool) -> Bool { lookout.open(); return true }

    func application(_ app: NSApplication, open urls: [URL]) {
        for url in urls {
            guard url.host == "open" else { store.finder.handleIncomingURL(url); continue }
            // the names of the older versions
            let name = url.lastPathComponent
            lookout.open(["gcp": "stall", "overview": "view", "alerts": "tower"][name] ?? name)
        }
    }

    private func menu() -> NSMenu {
        let bar = NSMenu()
        func add(_ title: String, _ items: [(String, Selector, String, AnyObject?)?]) {
            let m = NSMenu(title: title)
            for i in items {
                guard let (name, act, key, to) = i else { m.addItem(.separator()); continue }
                m.addItem(withTitle: name, action: act, keyEquivalent: key).target = to
            }
            let item = NSMenuItem()
            item.submenu = m
            bar.addItem(item)
        }
        add("Meownitor", [("關於 Meownitor", #selector(NSApplication.orderFrontStandardAboutPanel(_:)), "", nil), nil, ("設定…", #selector(Lookout.openOptions), ",", lookout), nil,
                          ("隱藏 Meownitor", #selector(NSApplication.hide(_:)), "h", nil), ("結束 Meownitor", #selector(NSApplication.terminate(_:)), "q", nil)])
        add("編輯", [("還原", Selector(("undo:")), "z", nil), ("把丟掉的放回去", #selector(Lookout.undoLast), "Z", lookout), nil, ("剪下", #selector(NSText.cut(_:)), "x", nil), ("拷貝", #selector(NSText.copy(_:)), "c", nil),
                   ("貼上", #selector(NSText.paste(_:)), "v", nil), ("全選", #selector(NSText.selectAll(_:)), "a", nil), nil, ("尋找", #selector(Lookout.find), "f", lookout), ("重新整理", #selector(Lookout.refresh), "r", lookout)])
        add("前往", Lookout.places.enumerated().map { ($1.name, #selector(walk), "\($0 + 1)", self) })
        add("視窗", [("縮到最小", #selector(NSWindow.performMiniaturize(_:)), "m", nil), ("關閉", #selector(NSWindow.performClose(_:)), "w", nil)])
        return bar
    }
    @objc private func walk(_ item: NSMenuItem) { if let n = Int(item.keyEquivalent) { lookout.open(Lookout.places[n - 1].id) } }
}

@main @MainActor enum Meownitor {
    private static let delegate = AppDelegate()
    static func main() {
        // before anything reads a setting
        Carry.over()
        NSApplication.shared.delegate = delegate
        NSApplication.shared.run()
    }
}
