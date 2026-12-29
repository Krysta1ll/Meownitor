import AppKit
import ApplicationServices
import MeownitorCore

/// Where Finder is: a small plate in the free part of its title bar, and the signpost it unfolds to (⌥L).
@MainActor
@Observable
public final class FinderAddressBarController {
    public var query: String = "~/" {
        didSet {
            if isExpanded { updateSuggestions() }
        }
    }
    public private(set) var currentFinderPath: String = ""
    public private(set) var frontWindowGeo: FinderWindowManager.FrontWindowGeometry?
    public private(set) var exactToolbarGap: CGRect?
    public private(set) var suggestions: [PathSuggestion] = []
    public private(set) var recentPaths: [String] = []
    public var selectedIndex: Int = 0
    public private(set) var errorMessage: String?
    public private(set) var copiedFlash: Bool = false
    public private(set) var isPillVisible: Bool = false
    public private(set) var isExpanded: Bool = false

    private var pillPanel: FloatingPanel?
    private var dropdownPanel: FloatingPanel?
    private var globalClickMonitor: Any?
    private var localKeyMonitor: Any?
    private var liveSyncTask: Task<Void, Never>?
    private let windowTracker = FinderWindowTracker()
    private let recentsKey = "Meownitor.FinderRecentPaths.v1"

    public init() {
        recentPaths = UserDefaults.standard.stringArray(forKey: recentsKey) ?? []
        configureWindowTracker()
    }

    /// The ways the catalog names, as far as they are there.
    @ObservationIgnored private lazy var marks: [Told.Way] = Catalog.load().marks.flatMap { m in
        Catalog.expand(m.path).filter { FileManager.default.fileExists(atPath: $0) }.map { .init(name: m.name.isEmpty ? ($0 as NSString).lastPathComponent : m.name, path: PathAutocompleteEngine.abbreviateHome($0), folder: true) }
    }

    private func told() -> [(String, (any Encodable)?)] {
        let been = suggestions.isEmpty
        let rows = been ? recentPaths.map { Told.Way(name: ($0 as NSString).lastPathComponent, path: PathAutocompleteEngine.abbreviateHome($0), folder: true) } : suggestions.map { Told.Way(name: $0.name, path: $0.displayPath, folder: $0.isDirectory) }
        return [("path", Told.Path(path: isExpanded ? query : PathAutocompleteEngine.abbreviateHome(currentFinderPath), copied: copiedFlash, rows: rows, at: selectedIndex, been: been, marks: marks, wrong: errorMessage ?? ""))]
    }
    private func follow(_ view: SceneView) {
        withObservationTracking { view.tell(told()) } onChange: { [weak self, weak view] in DispatchQueue.main.async { MainActor.assumeIsolated { if let view, view.window != nil { self?.follow(view) } } } }
    }
    private func act(_ id: String, _: Double) {
        switch id {
        case "plate:open": expandFromCompactClick()
        case "path:up": goUpParentDirectory()
        case "path:copy": copyCurrentPath()
        case "path:tab": submit(inNewTab: true)
        case "path:go": submit(inNewTab: false)
        default: if id.hasPrefix("way:") { navigateDirectly(to: String(id.dropFirst(4)), inNewTab: false) }
        }
    }

    private func configureWindowTracker() {
        windowTracker.onGeometryChanged = { [weak self] rect, title, gap in
            guard let self, self.isPillVisible else { return }
            let newGeo = FinderWindowManager.FrontWindowGeometry(
                path: self.currentFinderPath,
                left: Int(rect.minX),
                top: Int(rect.minY),
                right: Int(rect.maxX),
                bottom: Int(rect.maxY),
                title: title.isEmpty ? (self.frontWindowGeo?.title ?? "") : title
            )
            self.frontWindowGeo = newGeo
            self.exactToolbarGap = gap
            if let frame = self.computePillFrame() {
                self.pillPanel?.setFrame(frame, display: true)
                if self.pillPanel?.alphaValue == 0 { self.pillPanel?.alphaValue = 1 }
            } else {
                self.pillPanel?.alphaValue = 0
            }
        }

        windowTracker.onTitleChanged = { [weak self] in
            Task { @MainActor [weak self] in
                guard let self, !self.isExpanded else { return }
                await self.syncPathOnlyFromFinder()
            }
        }

        windowTracker.onDragFallbackStateChanged = { [weak self] dragging in
            guard let self, self.isPillVisible, !self.isExpanded, let p = self.pillPanel else { return }
            if dragging {
                p.alphaValue = 0
            } else {
                Task { @MainActor [weak self] in
                    guard let self else { return }
                    await self.syncFromFinder(forceUpdateQuery: true)
                    if let frame = self.computePillFrame() {
                        self.pillPanel?.setFrame(frame, display: true)
                        self.pillPanel?.alphaValue = 1
                    }
                }
            }
        }
    }

    /// Puts the plate into the free part of Finder's title bar.
    public func showDockedCompact() {
        windowTracker.start()
        startLiveSyncLoop()
        Task { @MainActor [weak self] in
            guard let self else { return }
            await self.syncFromFinder(forceUpdateQuery: !self.isExpanded)
            self.presentPillPanel()
        }
    }

    /// Unfolds it: ⌥L, or a click on the plate.
    public func show(initialPath: String? = nil) {
        errorMessage = nil
        copiedFlash = false

        Task { @MainActor [weak self] in
            guard let self else { return }
            await self.syncFromFinder(forceUpdateQuery: initialPath == nil)
            if let s = initialPath, !s.isEmpty {
                let abbr = PathAutocompleteEngine.abbreviateHome(s)
                self.query = abbr.hasSuffix("/") ? abbr : abbr + "/"
            } else if !self.query.hasSuffix("/") {
                self.query += "/"
            }
            self.isExpanded = true
            self.updateSuggestions()
            self.presentDropdownPanel()
            self.startLiveSyncLoop()
        }
    }

    public func toggle(initialPath: String? = nil) {
        if isExpanded {
            dismissDropdownOnly()
        } else {
            show(initialPath: initialPath)
        }
    }

    public func expandFromCompactClick() {
        guard !isExpanded else { return }
        if !query.hasSuffix("/") { query += "/" }
        isExpanded = true
        updateSuggestions()
        presentDropdownPanel()
    }

    public func dismissDropdownOnly() {
        guard isExpanded else { return }
        isExpanded = false
        errorMessage = nil
        removeMonitors()

        Task { @MainActor [weak self] in
            guard let self, !self.isExpanded else { return }
            self.dropdownPanel?.orderOut(nil)
            self.dropdownPanel?.contentView = nil
            self.dropdownPanel = nil // Reclaim dropdown memory immediately on close
            self.suggestions.removeAll(keepingCapacity: false)
            await self.syncFromFinder(forceUpdateQuery: true)
        }
    }

    public func hide() {
        windowTracker.stop()
        liveSyncTask?.cancel()
        liveSyncTask = nil
        removeMonitors()
        isExpanded = false
        dropdownPanel?.orderOut(nil)
        dropdownPanel?.contentView = nil
        dropdownPanel = nil
        suggestions.removeAll(keepingCapacity: false)

        guard isPillVisible, let p = pillPanel else { return }
        isPillVisible = false
        p.orderOut(nil)
        p.contentView = nil
        pillPanel = nil
    }

    public func goUpParentDirectory() {
        let base = currentFinderPath.isEmpty ? PathAutocompleteEngine.normalizePath(query) : currentFinderPath
        guard !base.isEmpty, base != "/" else { return }
        let parent = URL(fileURLWithPath: base).deletingLastPathComponent().path
        navigateDirectly(to: parent, inNewTab: false)
    }

    public func copyCurrentPath() {
        let pathToCopy = isExpanded
            ? PathAutocompleteEngine.normalizePath(query)
            : (currentFinderPath.isEmpty ? PathAutocompleteEngine.normalizePath(query) : currentFinderPath)
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(pathToCopy, forType: .string)
        copiedFlash = true
        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .seconds(1.2))
            self?.copiedFlash = false
        }
    }

    public func autocompleteSelected() {
        guard suggestions.indices.contains(selectedIndex) else { return }
        query = suggestions[selectedIndex].displayPath
    }

    public func submit(inNewTab: Bool) {
        var target = query
        let normalized = PathAutocompleteEngine.normalizePath(target)
        if !FileManager.default.fileExists(atPath: normalized),
           suggestions.indices.contains(selectedIndex) {
            target = suggestions[selectedIndex].fullPath
        }
        navigateDirectly(to: target, inNewTab: inNewTab)
    }

    public func navigateDirectly(to path: String, inNewTab: Bool) {
        let res = FinderWindowManager.navigate(to: path, inNewTab: inNewTab)
        if res.ok {
            errorMessage = nil
            currentFinderPath = res.resolvedPath
            query = PathAutocompleteEngine.abbreviateHome(res.resolvedPath)
            recordRecent(res.resolvedPath)
            dismissDropdownOnly()
            Task { @MainActor [weak self] in
                try? await Task.sleep(for: .milliseconds(120))
                await self?.syncFromFinder(forceUpdateQuery: true)
            }
        } else {
            errorMessage = res.message
        }
    }

    private func syncFromFinder(forceUpdateQuery: Bool) async {
        guard let geo = await FinderWindowManager.fetchFrontWindowGeometry() else { return }
        let changed = (frontWindowGeo != geo)
        frontWindowGeo = geo
        currentFinderPath = geo.path
        if forceUpdateQuery {
            let abbr = PathAutocompleteEngine.abbreviateHome(geo.path)
            if query != abbr { query = abbr }
        }
        if changed && isPillVisible, let frame = computePillFrame() {
            pillPanel?.setFrame(frame, display: true)
        }
    }

    private func syncPathOnlyFromFinder() async {
        guard let geo = await FinderWindowManager.fetchFrontWindowGeometry() else { return }
        currentFinderPath = geo.path
        let abbr = PathAutocompleteEngine.abbreviateHome(geo.path)
        if query != abbr { query = abbr }
        if frontWindowGeo == nil {
            frontWindowGeo = geo
            if isPillVisible, let frame = computePillFrame() {
                pillPanel?.setFrame(frame, display: true)
            }
        }
    }

    private func startLiveSyncLoop() {
        guard !AXIsProcessTrusted(), liveSyncTask == nil else { return }
        liveSyncTask = Task { @MainActor [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(3))
                guard let self else { break }
                let front = NSWorkspace.shared.frontmostApplication?.bundleIdentifier
                if front != "com.apple.finder" && front != Bundle.main.bundleIdentifier {
                    if self.isPillVisible { self.hide() }
                    break
                }
                if !self.isExpanded {
                    await self.syncFromFinder(forceUpdateQuery: true)
                }
            }
            self?.liveSyncTask = nil
        }
    }

    private func updateSuggestions() {
        errorMessage = nil
        suggestions = PathAutocompleteEngine.suggestions(for: query, limit: 7)
        selectedIndex = 0
    }

    private func recordRecent(_ path: String) {
        recentPaths.removeAll { $0 == path }
        recentPaths.insert(path, at: 0)
        if recentPaths.count > 8 { recentPaths = Array(recentPaths.prefix(8)) }
        UserDefaults.standard.set(recentPaths, forKey: recentsKey)
    }

    /// Exact pixel placement using real measured `AXToolbar` gap (zero overlap with any Finder button!).
    private func computePillFrame() -> NSRect? {
        let primaryScreen = NSScreen.screens.first ?? NSScreen.main
        let primaryHeight = primaryScreen?.frame.height ?? 982
        let visible = (NSScreen.main ?? primaryScreen)?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1512, height: 900)
        let pillHeight: CGFloat = 40 // 32pt pill + 4pt vertical padding

        // 1. Prefer real measured AXToolbar gap (exact unobstructed pixels between title and right controls!)
        if let gap = exactToolbarGap, gap.width >= 100 {
            let pillW = min(gap.width, 280)
            let x = gap.midX - pillW / 2.0 - 4 // account for 4pt horizontal view padding
            let gapBottomAppKit = primaryHeight - gap.maxY
            let y = gapBottomAppKit - 4
            return NSRect(x: x, y: y, width: pillW + 8, height: pillHeight)
        }

        guard let geo = frontWindowGeo else {
            return NSRect(x: visible.midX - 130, y: visible.maxY - pillHeight - 8, width: 260, height: pillHeight)
        }

        let winLeft = CGFloat(geo.left)
        let winTopAppKit = primaryHeight - CGFloat(geo.top)
        let winRight = CGFloat(geo.right)
        let winWidth = winRight - winLeft

        // 2. Conservative non-overlapping fallback when AXToolbar gap is unavailable or too narrow
        let approxTitleWidth = min(150, max(74, CGFloat(geo.title.count) * 9.5 + 24))
        let leftReserved: CGFloat = 290 + approxTitleWidth
        let rightReserved: CGFloat = 610
        let availableGap = winWidth - leftReserved - rightReserved

        if availableGap >= 110 {
            let pillW = min(availableGap - 8, 260)
            let x = winLeft + leftReserved + (availableGap - pillW) / 2.0
            let y = winTopAppKit - 46
            return NSRect(x: x, y: y, width: pillW, height: pillHeight)
        } else {
            // Narrow Finder window: perch cleanly centered right above Finder's top edge (never overlap buttons!)
            let pillW = min(max(winWidth - 80, 220), 320)
            let x = min(max(visible.minX + 12, winLeft + (winWidth - pillW) / 2.0), visible.maxX - pillW - 12)
            let y = min(visible.maxY - pillHeight - 4, winTopAppKit + 4)
            return NSRect(x: x, y: y, width: pillW, height: pillHeight)
        }
    }

    /// Pre-sized dropdown rect anchored directly below Finder's titlebar (ZERO NSWindow resizing!).
    private func computeDropdownFrame() -> NSRect {
        let primaryScreen = NSScreen.screens.first ?? NSScreen.main
        let primaryHeight = primaryScreen?.frame.height ?? 982
        let visible = (NSScreen.main ?? primaryScreen)?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1512, height: 900)
        let width: CGFloat = 580
        let height: CGFloat = 400

        if let geo = frontWindowGeo {
            let winCenterX = CGFloat(geo.left + geo.right) / 2.0
            let winTopAppKit = primaryHeight - CGFloat(geo.top)
            let x = min(max(visible.minX + 14, winCenterX - width / 2.0), visible.maxX - width - 14)
            let topY = min(visible.maxY - 8, winTopAppKit - 8)
            let y = max(visible.minY + 14, topY - height)
            return NSRect(x: x, y: y, width: width, height: height)
        }

        return NSRect(x: visible.midX - width / 2.0, y: visible.maxY - height - 16, width: width, height: height)
    }

    private func presentPillPanel() {
        guard let targetFrame = computePillFrame() else { return }

        let p: FloatingPanel
        if let existing = pillPanel {
            p = existing
            p.setFrame(targetFrame, display: true)
        } else {
            let view = SceneView("plate")
            view.stage.drags = false
            view.acted = { [weak self] in self?.act($0, $1) }
            p = FloatingPanel(view, level: NSWindow.Level.floating.rawValue)
            p.setFrame(targetFrame, display: true)
            follow(view)
            pillPanel = p
        }

        p.alphaValue = 1
        p.orderFrontRegardless()
        isPillVisible = true
    }

    private func presentDropdownPanel() {
        let targetFrame = computeDropdownFrame()

        let p: FloatingPanel
        if let existing = dropdownPanel {
            p = existing
            p.setFrame(targetFrame, display: false)
        } else {
            let view = SceneView("post")
            view.stage.drags = false
            view.acted = { [weak self] in self?.act($0, $1) }
            view.text = { [weak self] _ in self?.query ?? "" }
            view.written = { [weak self] in self?.query = $1 }
            view.escaped = { [weak self] in self?.dismissDropdownOnly() }
            p = FloatingPanel(view, level: FloatingPanel.above)
            p.setFrame(targetFrame, display: true)
            follow(view)
            dropdownPanel = p
        }

        NSApp.activate(ignoringOtherApps: true)
        p.makeKeyAndOrderFront(nil)
        installMonitors()

        (p.contentView as? SceneView)?.write(in: "text:path")
    }

    private func installMonitors() {
        removeMonitors()
        globalClickMonitor = NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { [weak self] _ in
            Task { @MainActor in
                guard let self, let p = self.dropdownPanel else { return }
                if p.frame.contains(NSEvent.mouseLocation) { return }
                if self.isExpanded {
                    self.dismissDropdownOnly()
                }
            }
        }
        localKeyMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            guard let self, self.isExpanded else { return event }
            let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
            switch event.keyCode {
            case 53: // Esc
                self.dismissDropdownOnly()
                return nil
            case 48: // Tab -> autocomplete
                self.autocompleteSelected()
                return nil
            case 125: // Down arrow
                if !self.suggestions.isEmpty {
                    self.selectedIndex = (self.selectedIndex + 1) % self.suggestions.count
                }
                return nil
            case 126: // Up arrow
                if !self.suggestions.isEmpty {
                    self.selectedIndex = (self.selectedIndex - 1 + self.suggestions.count) % self.suggestions.count
                }
                return nil
            case 36, 76: // Return / Enter
                self.submit(inNewTab: flags.contains(.command))
                return nil
            default:
                return event
            }
        }
    }

    private func removeMonitors() {
        if let m = globalClickMonitor { NSEvent.removeMonitor(m); globalClickMonitor = nil }
        if let k = localKeyMonitor { NSEvent.removeMonitor(k); localKeyMonitor = nil }
    }
}
