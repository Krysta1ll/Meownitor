import AppKit
import MeownitorCore

public struct FinderPluginConfig: Codable, Equatable {
    // both work on Finder unasked: only for whoever switches them on
    public var autoMergeIntoTabs: Bool = false
    public var alwaysShowAddressBarInFinder: Bool = false
    public var autoShowHUDOnFinder: Bool = false
    public var minWindowsForAutoShow: Int = 2
}

/// The windows of Finder: the sill they stand on side by side, the path bar, and `meownitor://finder/*` commands
/// triggered by the embedded `MeownitorFinderSync.appex` Finder toolbar extension.
@MainActor
@Observable
public final class FinderPluginController {
    public private(set) var windows: [FinderWindowInfo] = []
    public var isHUDVisible: Bool { sill.isOpen }
    public private(set) var statusNote: String?
    func hush() { statusNote = nil }
    public let addressBar = FinderAddressBarController()

    public var config: FinderPluginConfig {
        didSet { saveConfig() }
    }

    private let sill = Floating("sill", shy: false)
    private var appObserver: NSObjectProtocol?
    private var lastAutoMergeAt: Date = .distantPast
    private var globalHotkey: Any?
    private var localHotkey: Any?
    private let configKey = "Meownitor.FinderPluginConfig.v3"

    public init() {
        if let data = UserDefaults.standard.data(forKey: "Meownitor.FinderPluginConfig.v3"),
           let decoded = try? JSONDecoder().decode(FinderPluginConfig.self, from: data) {
            self.config = decoded
        } else {
            self.config = FinderPluginConfig()
        }

        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .milliseconds(450))
            self?.setupObservers()
        }
    }

    public func refreshWindows() {
        Task { @MainActor [weak self] in
            guard let self else { return }
            let list = await FinderWindowManager.fetchWindows()
            self.windows = list
            if list.isEmpty { self.hideHUD() }
        }
    }

    public func toggleHUD() {
        if isHUDVisible {
            hideHUD()
        } else {
            showHUD(force: true)
        }
    }

    public func showHUD(force: Bool = false) {
        Task { @MainActor [weak self] in
            guard let self else { return }
            let list = await FinderWindowManager.fetchWindows()
            self.windows = list
            if !force && list.count < self.config.minWindowsForAutoShow {
                self.hideHUD()
                return
            }
            self.presentHUDPanel()
        }
    }

    public func hideHUD() { sill.close() }

    var panes: [Told.Pane] { windows.map { .init(id: $0.id, title: $0.title, path: PathAutocompleteEngine.abbreviateHome($0.path), front: $0.zIndex == 1, twice: $0.isDuplicatePath) } }

    var options: [Setting] {
        [.flip("house.address", "常駐路徑列", config.alwaysShowAddressBarInFinder) { self.config.alwaysShowAddressBarInFinder = $0 },
         .flip("house.merge", "自動合成分頁", config.autoMergeIntoTabs) { self.config.autoMergeIntoTabs = $0 },
         .flip("house.strip", "自動出現速切列", config.autoShowHUDOnFinder) { self.config.autoShowHUDOnFinder = $0 }]
    }

    public func focusWindow(_ win: FinderWindowInfo) {
        FinderWindowManager.focusWindow(id: win.id)
        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .milliseconds(150))
            self?.refreshWindows()
        }
    }

    public func closeWindow(_ win: FinderWindowInfo) {
        FinderWindowManager.closeWindow(id: win.id)
        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .milliseconds(150))
            self?.refreshWindows()
        }
    }

    public func mergeAllToTabs() {
        Task { @MainActor [weak self] in
            let ok = await FinderWindowManager.mergeAllWindowsIntoTabs()
            self?.statusNote = ok
                ? "合成一個視窗了"
                : "還少一個權限，到「提醒」打開"
            try? await Task.sleep(for: .milliseconds(250))
            self?.refreshWindows()
        }
    }

    public func deduplicate() {
        Task { @MainActor [weak self] in
            let removed = await FinderWindowManager.deduplicateWindows()
            self?.statusNote = removed > 0 ? "關掉 \(removed) 個" : "沒有重複的"
            self?.refreshWindows()
        }
    }

    public func tileTopTwo() {
        let frame = NSScreen.main?.frame ?? NSRect(x: 0, y: 0, width: 1512, height: 982)
        Task { @MainActor [weak self] in
            let ok = await FinderWindowManager.tileTopTwoSideBySide(
                screenWidth: Int(frame.width),
                screenHeight: Int(frame.height)
            )
            self?.statusNote = ok ? "排好了" : "要開著兩個視窗才能並排"
            self?.refreshWindows()
        }
    }

    public func enableTabFriendlyDefaults() {
        FinderWindowManager.enableTabFriendlyFinderDefaults()
        statusNote = "之後的新視窗會用分頁，並有路徑列"
    }

    public func openFinderExtensionsSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.ExtensionsPreferences") {
            NSWorkspace.shared.open(url)
        }
    }

    private func autoMergeIfScattered() async {
        // Cooldown prevents repeated clicks if Accessibility isn't granted yet
        guard Date().timeIntervalSince(lastAutoMergeAt) > 2.5 else { return }
        let list = await FinderWindowManager.fetchWindows()
        self.windows = list
        let distinctGroups = FinderWindowManager.distinctWindowGroupCount(in: list)
        guard distinctGroups >= 2 else { return }
        lastAutoMergeAt = Date()
        _ = await FinderWindowManager.mergeAllWindowsIntoTabs()
        try? await Task.sleep(for: .milliseconds(200))
        self.windows = await FinderWindowManager.fetchWindows()
    }

    /// Handles `meownitor://finder/<action>` callbacks from `MeownitorFinderSync.appex`.
    public func handleIncomingURL(_ url: URL) {
        guard url.scheme == "meownitor", url.host == "finder" else { return }
        switch url.path {
        case "/address":
            addressBar.show()
        case "/hud":
            showHUD(force: true)
        case "/merge":
            mergeAllToTabs()
        case "/dedup":
            deduplicate()
        case "/tile":
            tileTopTwo()
        case "/tabs":
            enableTabFriendlyDefaults()
        default:
            addressBar.show()
        }
    }

    private func setupObservers() {
        appObserver = NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification,
            object: nil,
            queue: .main
        ) { [weak self] note in
            let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
            let isFinder = app?.bundleIdentifier == "com.apple.finder"
            Task { @MainActor [weak self] in
                guard let self else { return }
                if isFinder {
                    if self.config.autoMergeIntoTabs {
                        await self.autoMergeIfScattered()
                    }
                    if self.config.alwaysShowAddressBarInFinder {
                        self.addressBar.showDockedCompact()
                    }
                    if self.config.autoShowHUDOnFinder {
                        self.showHUD(force: false)
                    }
                } else if app?.bundleIdentifier != Bundle.main.bundleIdentifier {
                    self.hideHUD()
                    self.addressBar.hide()
                }
            }
        }

        // Option + F (keyCode 3) toggles Finder Switcher HUD; Option + L (keyCode 37) opens Browser Address Bar
        let keyHandler: (NSEvent) -> Bool = { [weak self] event in
            let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
            guard flags == .option else { return false }
            if event.keyCode == 3 {
                Task { @MainActor in self?.toggleHUD() }
                return true
            }
            if event.keyCode == 37 {
                Task { @MainActor in self?.addressBar.toggle() }
                return true
            }
            return false
        }
        globalHotkey = NSEvent.addGlobalMonitorForEvents(matching: .keyDown) { ev in _ = keyHandler(ev) }
        localHotkey = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { ev in keyHandler(ev) ? nil : ev }

        // If Finder is already frontmost when Meownitor finishes launching, dock the bar immediately
        if NSWorkspace.shared.frontmostApplication?.bundleIdentifier == "com.apple.finder" && config.alwaysShowAddressBarInFinder {
            addressBar.showDockedCompact()
        }
    }

    private func presentHUDPanel() {
        sill.open(acted: { [weak self] id, _ in
            guard let self else { return }
            let what = String(id.drop { $0 != ":" }.dropFirst())
            let w = self.windows.first { String($0.id) == what }
            switch id.prefix(while: { $0 != ":" }) {
            case "pane": if let w { self.focusWindow(w) }
            case "close": if let w { self.closeWindow(w) }
            case "panes": switch what { case "merge": self.mergeAllToTabs(); case "tile": self.tileTopTwo(); default: self.deduplicate() }
            case "plate": self.hideHUD(); self.addressBar.show()
            default: self.hideHUD()
            }
        }) { [weak self] in self.map { [("house", Told.House(panes: $0.panes, options: []))] } ?? [] }
    }

    private func saveConfig() {
        if let data = try? JSONEncoder().encode(config) {
            UserDefaults.standard.set(data, forKey: configKey)
        }
    }
}
