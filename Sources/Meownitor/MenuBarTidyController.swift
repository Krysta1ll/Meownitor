import Foundation
import AppKit
import MeownitorCore
import ServiceManagement

public struct MenuBarTidyConfig: Codable, Equatable {
    public var pinnedAppIDs: [String] = []
    public var hiddenAppIDs: [String] = []
    /// Whose icons Meownitor keeps off the menu bar, and whether it does so. Not in the older versions' files.
    var tucked: [String]?
    var tucks: Bool?
}

/// The programs of the menu bar: which come first, which are not shown, and the rod they hang on when it is called (⌥\, or the other
/// button on Meownitor's item).
@MainActor
@Observable
public final class MenuBarTidyController: NSObject {
    public private(set) var discoveredApps: [StatusBarAppItem] = []
    public private(set) var isIslandVisible: Bool = false
    public private(set) var hasAccessibility: Bool = StatusBarAppScanner.hasAccessibilityPermission
    public private(set) var launchAtLogin: Bool = false

    public var onOpen: (() -> Void)?
    /// Somebody wants an icon off the menu bar.
    @ObservationIgnored var onTuck: ((String) -> Void)?
    /// Measurements that hang on the rod too.
    @ObservationIgnored var tags: @MainActor () -> [Told.Fact] = { [] }

    public var config: MenuBarTidyConfig {
        didSet { saveConfig() }
    }

    private let island = Floating("island")
    /// Keeps chosen icons away while that is switched on; off unless the person has read what it costs and switched it on.
    @ObservationIgnored let curtain = Curtain(me: Bundle.main.bundleIdentifier ?? "")
    private(set) var curtainNote = ""
    @ObservationIgnored private var curtainEars: [Any] = []
    @ObservationIgnored private var lowering: Task<Void, Never>?
    private var globalHotkeyMonitor: Any?
    private var localHotkeyMonitor: Any?
    private let configKey = "Meownitor.MenuBarTidyConfig.v4"

    public override init() {
        if let data = UserDefaults.standard.data(forKey: "Meownitor.MenuBarTidyConfig.v4"),
           let decoded = try? JSONDecoder().decode(MenuBarTidyConfig.self, from: data) {
            self.config = decoded
        } else {
            self.config = MenuBarTidyConfig()
        }
        super.init()
        refreshLoginItemStatus()

        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .milliseconds(350))
            guard let self else { return }
            self.installHotkeyMonitors()
            if self.tucks { self.drawCurtain() }
        }
    }

    // MARK: Icons off the bar

    var tucks: Bool { config.tucks == true }
    func isTucked(_ id: String) -> Bool { config.tucked?.contains(id) == true }
    func tuck(_ id: String) {
        var all = config.tucked ?? []
        if let i = all.firstIndex(of: id) { all.remove(at: i) } else { all.append(id) }
        config.tucked = all
        drawCurtain()
    }
    func setTucks(_ on: Bool) {
        curtain.end()
        curtainNote = ""
        if on {
            // elsewhere the system does not find this program among those allowed, and would take its own icon away too
            guard Bundle.main.bundlePath.hasPrefix("/Applications/") else { curtainNote = "要先把 Meownitor 放進「應用程式」"; return }
            guard curtain.exists else { curtainNote = "這版 macOS 不讓程式收圖示"; return }
        }
        config.tucks = on
        drawCurtain()
    }
    /// All icons back: on the way out, though the system does the same by itself when this program ends.
    func letGo() { curtain.end() }

    func drawCurtain() {
        guard tucks else {
            curtainEars.forEach { ($0 as? NSObjectProtocol).map(NSWorkspace.shared.notificationCenter.removeObserver); NSEvent.removeMonitor($0) }
            curtainEars = []
            return curtain.end()
        }
        if curtainEars.isEmpty { listenForCurtain() }
        curtain.draw(tucked: Set(config.tucked ?? []), running: Set(NSWorkspace.shared.runningApplications.compactMap { a in
            a.bundleIdentifier.map { .init($0, of: a.bundleURL.flatMap { StatusBarAppScanner.owner(of: $0.path) }) }
        }))
    }
    private func listenForCurtain() {
        curtain.changed = { [weak self] in
            guard let self, self.curtain.refused != nil else { return }
            // the system would not: say so, switch it off, and leave every icon where it is
            self.curtainNote = "這版 macOS 不讓程式收圖示，圖示都還在"
            self.config.tucks = false
        }
        for name in [NSWorkspace.didLaunchApplicationNotification, NSWorkspace.didTerminateApplicationNotification] {
            curtainEars.append(NSWorkspace.shared.notificationCenter.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in MainActor.assumeIsolated { self?.drawCurtain() } })
        }
        // while icons are kept away the clock and the system's own items take no click: the first one brings everything back for a while
        if let ear = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseDown, handler: { [weak self] _ in MainActor.assumeIsolated { self?.clicked() } }) { curtainEars.append(ear) }
    }
    private func clicked() {
        let at = NSEvent.mouseLocation
        guard let screen = NSScreen.screens.first(where: { $0.frame.contains(at) }), at.y >= screen.visibleFrame.maxY, at.x > screen.frame.midX, curtain.isDrawn || lowering != nil else { return }
        curtain.lift()
        lowering?.cancel()
        lowering = Task { try? await Task.sleep(for: .seconds(12)); if !Task.isCancelled { self.lowering = nil; self.curtain.lower() } }
    }

    public func refreshApps() {
        hasAccessibility = StatusBarAppScanner.hasAccessibilityPermission
        discoveredApps = StatusBarAppScanner.discoverApps(
            pinnedIDs: config.pinnedAppIDs,
            hiddenIDs: Set(config.hiddenAppIDs)
        )
    }

    public func toggleIsland() {
        if island.isOpen { return island.close() }
        refreshApps()
        Icons.shared.want(discoveredApps.compactMap { a in a.bundleURL.map { (a.id, $0.path) } })
        island.closed = { [weak self] in self?.isIslandVisible = false }
        island.open(acted: { [weak self] id, _ in
            guard let self else { return }
            self.island.close()
            if id == "go:line" { self.onOpen?() } else if let a = self.discoveredApps.first(where: { "cloth:\($0.id)" == id }) {
                // the rod is gone before the other program's menu opens
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.08) { self.triggerApp(a) }
            }
        }, context: { [weak self] in $0.flatMap { s in self?.menu(for: String(s.id.drop { $0 != ":" }.dropFirst())) } }) { [weak self] in
            guard let self else { return [] }
            return [("washing", Told.Washing(cloths: self.discoveredApps.map { .init(id: $0.id, name: $0.name, pinned: self.isPinned($0.id), quiet: $0.isMenuBarOnly) }, hidden: 0, preview: "", shown: [], access: true)), ("tags", self.tags())]
        }
        isIslandVisible = true
    }

    public func hideIsland() { island.close() }

    func menu(for id: String) -> NSMenu? {
        guard let a = discoveredApps.first(where: { $0.id == id }) else { return nil }
        let m = NSMenu()
        m.add("打開 \(a.name)") { self.island.close(); self.triggerApp(a) }
        m.add(isPinned(id) ? "不再排在前面" : "排在前面") { self.togglePin(id) }
        m.add("從選單列拿掉…") { self.island.close(); self.onTuck?(id) }
        m.add("不掛在這裡") { self.hideApp(id) }
        if let u = a.bundleURL { m.add("在 Finder 顯示") { NSWorkspace.shared.activateFileViewerSelecting([u]) } }
        m.addItem(.separator())
        m.add("結束 \(a.name)") { StatusBarAppScanner.quitApp(a); DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { self.refreshApps() } }
        return m
    }

    public func togglePin(_ appID: String) {
        if let idx = config.pinnedAppIDs.firstIndex(of: appID) {
            config.pinnedAppIDs.remove(at: idx)
        } else {
            config.pinnedAppIDs.append(appID)
        }
        refreshApps()
    }

    public func isPinned(_ appID: String) -> Bool {
        config.pinnedAppIDs.contains(appID)
    }

    public func hideApp(_ appID: String) {
        if !config.hiddenAppIDs.contains(appID) {
            config.hiddenAppIDs.append(appID)
        }
        refreshApps()
    }

    public func restoreHiddenApps() {
        config.hiddenAppIDs.removeAll()
        refreshApps()
    }

    public func triggerApp(_ app: StatusBarAppItem) {
        StatusBarAppScanner.activateOrTrigger(app)
    }

    public func requestAccessibility() {
        StatusBarAppScanner.requestAccessibilityPermission()
        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .seconds(1))
            self?.hasAccessibility = StatusBarAppScanner.hasAccessibilityPermission
        }
    }

    public func openSystemMenuBarSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.ControlCenter-Settings.extension") {
            NSWorkspace.shared.open(url)
        }
    }

    public func setLaunchAtLogin(_ enabled: Bool) {
        do {
            if enabled {
                try SMAppService.mainApp.register()
            } else {
                try SMAppService.mainApp.unregister()
            }
        } catch {
            // Best effort; reflect real system state below
        }
        refreshLoginItemStatus()
    }

    private func refreshLoginItemStatus() {
        launchAtLogin = (SMAppService.mainApp.status == .enabled)
    }

    private func installHotkeyMonitors() {
        // Option + \ (keyCode 42) toggles the rod
        let handler: (NSEvent) -> Bool = { [weak self] event in
            let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
            if event.keyCode == 42 && flags == .option {
                Task { @MainActor in
                    self?.toggleIsland()
                }
                return true
            }
            return false
        }
        globalHotkeyMonitor = NSEvent.addGlobalMonitorForEvents(matching: .keyDown) { event in
            _ = handler(event)
        }
        localHotkeyMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { event in
            handler(event) ? nil : event
        }
    }

    private func saveConfig() {
        if let data = try? JSONEncoder().encode(config) {
            UserDefaults.standard.set(data, forKey: configKey)
        }
    }
}
