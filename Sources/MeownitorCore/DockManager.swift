import Foundation

public struct DockItemEntry: Identifiable, Sendable, Equatable {
    public let id: String
    public let index: Int
    public let section: String      // "persistent-apps" or "persistent-others"
    public let label: String
    public let path: String?
    public let isSpacer: Bool
    public let isBroken: Bool

    public init(
        id: String,
        index: Int,
        section: String,
        label: String,
        path: String?,
        isSpacer: Bool,
        isBroken: Bool
    ) {
        self.id = id
        self.index = index
        self.section = section
        self.label = label
        self.path = path
        self.isSpacer = isSpacer
        self.isBroken = isBroken
    }
}

public struct DockSettings: Sendable, Equatable {
    public var tileSize: Double
    public var magnification: Bool
    public var largeSize: Double
    public var autoHide: Bool
    public var fastAutoHide: Bool
    public var showRecents: Bool
    public var showHiddenDimmed: Bool
    public var staticOnly: Bool

    public init(
        tileSize: Double = 48,
        magnification: Bool = false,
        largeSize: Double = 72,
        autoHide: Bool = false,
        fastAutoHide: Bool = false,
        showRecents: Bool = true,
        showHiddenDimmed: Bool = false,
        staticOnly: Bool = false
    ) {
        self.tileSize = tileSize
        self.magnification = magnification
        self.largeSize = largeSize
        self.autoHide = autoHide
        self.fastAutoHide = fastAutoHide
        self.showRecents = showRecents
        self.showHiddenDimmed = showHiddenDimmed
        self.staticOnly = staticOnly
    }
}

public struct DockSnapshot: Sendable, Equatable {
    public let settings: DockSettings
    public let items: [DockItemEntry]
    public let hasBackup: Bool

    public var brokenItems: [DockItemEntry] {
        items.filter(\.isBroken)
    }

    public init(settings: DockSettings = DockSettings(), items: [DockItemEntry] = [], hasBackup: Bool = false) {
        self.settings = settings
        self.items = items
        self.hasBackup = hasBackup
    }
}

public enum DockManager {
    private static var plistURL: URL {
        FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Preferences/com.apple.dock.plist")
    }

    /// The Dock as it was before the first change.
    private static let backupURL = URL(fileURLWithPath: RustCoreBridge.defaultDataDir).appendingPathComponent("Dock_Backup_Original.plist")

    public static func readSnapshot() -> DockSnapshot {
        guard let data = try? Data(contentsOf: plistURL),
              let dict = try? PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any] else {
            return DockSnapshot(hasBackup: FileManager.default.fileExists(atPath: backupURL.path))
        }

        let tileSize = (dict["tilesize"] as? Double) ?? Double((dict["tilesize"] as? Int) ?? 48)
        let magnification = (dict["magnification"] as? Bool) ?? false
        let largeSize = (dict["largesize"] as? Double) ?? Double((dict["largesize"] as? Int) ?? 72)
        let autoHide = (dict["autohide"] as? Bool) ?? false
        let delay = (dict["autohide-delay"] as? Double) ?? 0.5
        let speed = (dict["autohide-time-modifier"] as? Double) ?? 0.5
        let showRecents = (dict["show-recents"] as? Bool) ?? true
        let showHidden = (dict["showhidden"] as? Bool) ?? false
        let staticOnly = (dict["static-only"] as? Bool) ?? false

        let settings = DockSettings(
            tileSize: min(80, max(24, tileSize)),
            magnification: magnification,
            largeSize: min(128, max(40, largeSize)),
            autoHide: autoHide,
            fastAutoHide: delay <= 0.05 && speed <= 0.3,
            showRecents: showRecents,
            showHiddenDimmed: showHidden,
            staticOnly: staticOnly
        )

        var entries: [DockItemEntry] = []
        entries.append(contentsOf: parseSection(dict["persistent-apps"] as? [[String: Any]] ?? [], section: "persistent-apps"))
        entries.append(contentsOf: parseSection(dict["persistent-others"] as? [[String: Any]] ?? [], section: "persistent-others"))

        return DockSnapshot(
            settings: settings,
            items: entries,
            hasBackup: FileManager.default.fileExists(atPath: backupURL.path)
        )
    }

    public static func parseSection(_ array: [[String: Any]], section: String) -> [DockItemEntry] {
        let fm = FileManager.default
        var results: [DockItemEntry] = []

        for (idx, item) in array.enumerated() {
            let tileType = item["tile-type"] as? String ?? ""
            if tileType == "small-spacer-tile" || tileType == "spacer-tile" {
                results.append(DockItemEntry(
                    id: "\(section)-\(idx)-spacer",
                    index: idx,
                    section: section,
                    label: "空白",
                    path: nil,
                    isSpacer: true,
                    isBroken: false
                ))
                continue
            }

            let tileData = item["tile-data"] as? [String: Any]
            let fileData = tileData?["file-data"] as? [String: Any]
            let rawURLString = fileData?["_CFURLString"] as? String
            var resolvedPath: String?
            if let raw = rawURLString {
                if let url = URL(string: raw), url.isFileURL {
                    resolvedPath = url.path
                } else if raw.hasPrefix("/") {
                    resolvedPath = raw
                }
            }

            let label = (tileData?["file-label"] as? String)
                ?? resolvedPath.map { URL(fileURLWithPath: $0).deletingPathExtension().lastPathComponent }
                ?? "不明"

            let isBroken: Bool
            if let p = resolvedPath {
                isBroken = !fm.fileExists(atPath: p)
            } else {
                isBroken = false
            }

            results.append(DockItemEntry(
                id: "\(section)-\(idx)-\(label)",
                index: idx,
                section: section,
                label: label,
                path: resolvedPath,
                isSpacer: false,
                isBroken: isBroken
            ))
        }
        return results
    }

    public static func ensureBackupIfNeeded() {
        let fm = FileManager.default
        guard !fm.fileExists(atPath: backupURL.path) else { return }
        try? fm.createDirectory(at: backupURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try? fm.copyItem(at: plistURL, to: backupURL)
    }

    public static func applySettings(_ s: DockSettings) -> Bool {
        ensureBackupIfNeeded()
        runDefaults(["write", "com.apple.dock", "tilesize", "-int", "\(Int(s.tileSize))"])
        runDefaults(["write", "com.apple.dock", "magnification", "-bool", s.magnification ? "true" : "false"])
        runDefaults(["write", "com.apple.dock", "largesize", "-int", "\(Int(s.largeSize))"])
        runDefaults(["write", "com.apple.dock", "autohide", "-bool", s.autoHide ? "true" : "false"])
        if s.fastAutoHide {
            runDefaults(["write", "com.apple.dock", "autohide-delay", "-float", "0.0"])
            runDefaults(["write", "com.apple.dock", "autohide-time-modifier", "-float", "0.22"])
        } else {
            runDefaults(["delete", "com.apple.dock", "autohide-delay"])
            runDefaults(["delete", "com.apple.dock", "autohide-time-modifier"])
        }
        runDefaults(["write", "com.apple.dock", "show-recents", "-bool", s.showRecents ? "true" : "false"])
        runDefaults(["write", "com.apple.dock", "showhidden", "-bool", s.showHiddenDimmed ? "true" : "false"])
        runDefaults(["write", "com.apple.dock", "static-only", "-bool", s.staticOnly ? "true" : "false"])
        restartDock()
        return true
    }

    public static func removeBrokenItems() -> Int {
        ensureBackupIfNeeded()
        guard var dict = loadMutablePlist() else { return 0 }
        let fm = FileManager.default
        var removed = 0

        for section in ["persistent-apps", "persistent-others"] {
            guard let arr = dict[section] as? [[String: Any]] else { continue }
            var kept: [[String: Any]] = []
            for item in arr {
                let tileData = item["tile-data"] as? [String: Any]
                let fileData = tileData?["file-data"] as? [String: Any]
                if let raw = fileData?["_CFURLString"] as? String {
                    let path = URL(string: raw)?.isFileURL == true ? URL(string: raw)?.path : (raw.hasPrefix("/") ? raw : nil)
                    if let p = path, !fm.fileExists(atPath: p) {
                        removed += 1
                        continue
                    }
                }
                kept.append(item)
            }
            dict[section] = kept
        }

        if removed > 0, savePlist(dict) {
            restartDock()
        }
        return removed
    }

    public static func removeItem(section: String, at index: Int) -> Bool {
        ensureBackupIfNeeded()
        guard var dict = loadMutablePlist(),
              var arr = dict[section] as? [[String: Any]],
              index >= 0 && index < arr.count else {
            return false
        }
        arr.remove(at: index)
        dict[section] = arr
        guard savePlist(dict) else { return false }
        restartDock()
        return true
    }

    public static func addSmallSpacer() -> Bool {
        ensureBackupIfNeeded()
        runDefaults(["write", "com.apple.dock", "persistent-apps", "-array-add", "{tile-type=\"small-spacer-tile\";}"])
        restartDock()
        return true
    }

    public static func restoreBackup() -> Bool {
        let fm = FileManager.default
        guard fm.fileExists(atPath: backupURL.path) else { return false }
        runProcess("/usr/bin/defaults", ["import", "com.apple.dock", backupURL.path])
        restartDock()
        return true
    }

    private static func loadMutablePlist() -> [String: Any]? {
        guard let data = try? Data(contentsOf: plistURL),
              let dict = try? PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any] else {
            return nil
        }
        return dict
    }

    private static func savePlist(_ dict: [String: Any]) -> Bool {
        guard let data = try? PropertyListSerialization.data(fromPropertyList: dict, format: .binary, options: 0) else {
            return false
        }
        do {
            let tmp = FileManager.default.temporaryDirectory.appendingPathComponent("meownitor_dock_tmp.plist")
            try data.write(to: tmp, options: .atomic)
            runProcess("/usr/bin/defaults", ["import", "com.apple.dock", tmp.path])
            try? FileManager.default.removeItem(at: tmp)
            return true
        } catch {
            return false
        }
    }

    private static func runDefaults(_ args: [String]) {
        runProcess("/usr/bin/defaults", args)
    }

    private static func restartDock() {
        runProcess("/usr/bin/killall", ["Dock"])
    }

    private static func runProcess(_ exec: String, _ args: [String]) {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: exec)
        p.arguments = args
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        try? p.run()
        p.waitUntilExit()
    }
}
