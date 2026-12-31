import Foundation

public struct InstalledAppInfo: Identifiable, Sendable, Equatable {
    public let id: String            // bundle path
    public let name: String
    public let bundleIdentifier: String?
    /// What else it is called.
    public var also: [String] = []
    public let version: String
    public let path: String
    /// 0 until it has been measured.
    public var bundleSizeBytes: UInt64

    public init(
        name: String,
        bundleIdentifier: String?,
        version: String,
        path: String,
        bundleSizeBytes: UInt64
    ) {
        self.id = path
        self.name = name
        self.bundleIdentifier = bundleIdentifier
        self.version = version
        self.path = path
        self.bundleSizeBytes = bundleSizeBytes
    }
}

public enum LeftoverCategory: String, Sendable, CaseIterable {
    case appBundle = "應用程式本體"
    case appSupport = "應用資料"
    case caches = "快取檔案"
    case preferences = "偏好設定"
    case containers = "沙盒容器"
    case savedState = "視窗狀態"
    case logs = "日誌紀錄"
    case launchAgent = "開機啟動代理"
    case webData = "網路與 Cookie"
}

public struct AppLeftoverItem: Identifiable, Sendable, Equatable {
    public let id: String
    public let path: String
    /// What it is, in the catalog's words.
    public let kind: String
    public let isApp: Bool
    public let sizeBytes: UInt64

    public init(path: String, kind: String, isApp: Bool = false, sizeBytes: UInt64) {
        self.id = path
        self.path = path
        self.kind = kind
        self.isApp = isApp
        self.sizeBytes = sizeBytes
    }
}

public enum AppUninstallerScanner {
    /// Not this program, nor its first versions: what lies beside those is what this one still works with.
    private static func isOurs(_ id: String) -> Bool { id == "app.meowpuut.meownitor" || id.hasSuffix(Carry.olderName) }

    /// Lists the programs in the folders the catalog names.
    public static func listInstalledApps() async -> [InstalledAppInfo] {
        await Task.detached(priority: .utility) {
            let fm = FileManager.default
            let roots = Catalog.load().apps.flatMap(Catalog.expand)
            var found: [InstalledAppInfo] = []
            var seenPaths = Set<String>()

            for root in roots where fm.fileExists(atPath: root) {
                guard let entries = try? fm.contentsOfDirectory(atPath: root) else { continue }
                for entry in entries where !entry.hasPrefix(".") {
                    let full = "\(root)/\(entry)"
                    if entry.hasSuffix(".app") {
                        if let info = inspectAppBundle(at: full), !seenPaths.contains(info.path) {
                            seenPaths.insert(info.path)
                            found.append(info)
                        }
                    } else {
                        // Scan 1 level deep for vendor folders (e.g., Adobe Photoshop 2026/)
                        var isDir: ObjCBool = false
                        if fm.fileExists(atPath: full, isDirectory: &isDir), isDir.boolValue,
                           let subEntries = try? fm.contentsOfDirectory(atPath: full) {
                            for sub in subEntries where sub.hasSuffix(".app") {
                                let subPath = "\(full)/\(sub)"
                                if let info = inspectAppBundle(at: subPath), !seenPaths.contains(info.path) {
                                    seenPaths.insert(info.path)
                                    found.append(info)
                                }
                            }
                        }
                    }
                }
            }

            return found.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending }
        }.value
    }

    /// Looks through the places the catalog names for what belongs to `app`.
    public static func findLeftovers(for app: InstalledAppInfo) async -> [AppLeftoverItem] {
        await Task.detached(priority: .utility) {
            let fm = FileManager.default
                        var results: [AppLeftoverItem] = [
                AppLeftoverItem(path: app.path, kind: "本體", isApp: true, sizeBytes: app.bundleSizeBytes > 0 ? app.bundleSizeBytes : RustCoreBridge.size(of: app.path))
            ]

            let tokens = matchTokens(name: app.name, bundleIdentifier: app.bundleIdentifier)
            guard !tokens.isEmpty else { return results }


            var seen = Set<String>([app.path])
            for (dir, kind, allowNameMatch) in Catalog.load().leftovers.flatMap({ p in Catalog.expand(p.path).map { ($0, p.kind, p.by_name) } }) {
                guard let entries = try? fm.contentsOfDirectory(atPath: dir) else { continue }
                for entry in entries where !entry.hasPrefix(".") {
                    if matchesEntry(entry, bundleID: app.bundleIdentifier, nameTokens: allowNameMatch ? tokens : []) {
                        let full = "\(dir)/\(entry)"
                        if seen.contains(full) { continue }
                        seen.insert(full)
                        let size = itemSizeBytes(full)
                        results.append(AppLeftoverItem(path: full, kind: kind, sizeBytes: size))
                    }
                }
            }

            return results
        }.value
    }

    public static func matchesEntry(_ entry: String, bundleID: String?, nameTokens: [String]) -> Bool {
        let lower = entry.lowercased()
        if let bid = bundleID?.lowercased(), bid.count >= 5 {
            if lower == bid || lower.hasPrefix(bid + ".") || lower.contains("." + bid) {
                return true
            }
        }
        for tok in nameTokens {
            if lower == tok
                || lower == "\(tok).plist"
                || lower == "\(tok).savedstate"
                || (tok.count >= 6 && (lower.hasPrefix(tok + " ") || lower.hasPrefix(tok + "_") || lower.hasPrefix(tok + "-"))) {
                return true
            }
        }
        return false
    }

    public static func matchTokens(name: String, bundleIdentifier: String?) -> [String] {
        var set = Set<String>()
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if trimmed.count >= 4 {
            set.insert(trimmed)
            let noSpaces = trimmed.replacingOccurrences(of: " ", with: "")
            if noSpaces.count >= 4 { set.insert(noSpaces) }
        }
        if let bid = bundleIdentifier?.lowercased(), bid.count >= 5 {
            set.insert(bid)
        }
        return Array(set)
    }

    /// Safely moves selected paths (app bundle + leftovers) to macOS Trash.
    /// Automatically falls back to macOS's native Administrator authorization dialog
    /// for root-owned bundles (e.g. Adobe / Office `.pkg` installs).
    public static func trashItems(paths: [String]) -> (trashedCount: Int, freedBytes: UInt64, failed: [String]) {
        let fm = FileManager.default
        var count = 0
        var freed: UInt64 = 0
        var needsAdmin: [(path: String, size: UInt64)] = []

        for path in paths {
            guard fm.fileExists(atPath: path) else { continue }
            let sz = itemSizeBytes(path)
            do {
                try fm.trashItem(at: URL(fileURLWithPath: path), resultingItemURL: nil)
                count += 1
                freed += sz
            } catch {
                needsAdmin.append((path: path, size: sz))
            }
        }

        if needsAdmin.isEmpty {
            return (count, freed, [])
        }

        let adminResult = movePathsToTrashWithAdminPrivileges(needsAdmin.map(\.path))
        var failed: [String] = []
        for entry in needsAdmin {
            if !fm.fileExists(atPath: entry.path) {
                count += 1
                freed += entry.size
            } else {
                failed.append(URL(fileURLWithPath: entry.path).lastPathComponent)
            }
        }
        _ = adminResult
        return (count, freed, failed)
    }

    private static func movePathsToTrashWithAdminPrivileges(_ paths: [String]) -> Bool {
        let home = FileManager.default.homeDirectoryForCurrentUser.path
        let trashDir = "\(home)/.Trash"
        let allowedPrefixes = [
            "/Applications/",
            "\(home)/Applications/",
            "\(home)/Library/",
            "/Library/"
        ]

        var commands: [String] = []
        let stamp = Int(Date().timeIntervalSince1970)
        for (idx, path) in paths.enumerated() {
            guard allowedPrefixes.contains(where: { path.hasPrefix($0) }) else { continue }
            let baseName = URL(fileURLWithPath: path).lastPathComponent
            var target = "\(trashDir)/\(baseName)"
            if FileManager.default.fileExists(atPath: target) {
                target = "\(trashDir)/\(baseName)_\(stamp)_\(idx)"
            }
            let srcQ = shellSingleQuote(path)
            let dstQ = shellSingleQuote(target)
            commands.append("mv -f \(srcQ) \(dstQ)")
        }
        guard !commands.isEmpty else { return false }

        let shellScript = commands.joined(separator: " && ")
        let escapedForAppleScript = shellScript
            .replacingOccurrences(of: "\\", with: "\\\\")
            .replacingOccurrences(of: "\"", with: "\\\"")
        let appleScript = "do shell script \"\(escapedForAppleScript)\" with administrator privileges"

        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/osascript")
        proc.arguments = ["-e", appleScript]
        proc.standardOutput = FileHandle.nullDevice
        proc.standardError = FileHandle.nullDevice
        do {
            try proc.run()
            proc.waitUntilExit()
            return proc.terminationStatus == 0
        } catch {
            return false
        }
    }

    private static func shellSingleQuote(_ s: String) -> String {
        "'" + s.replacingOccurrences(of: "'", with: "'\\''") + "'"
    }

    private static func inspectAppBundle(at path: String) -> InstalledAppInfo? {
        let url = URL(fileURLWithPath: path)
        let bundle = Bundle(url: url)
        let bid = bundle?.bundleIdentifier
        if let bid, isOurs(bid) { return nil }
        if path.hasPrefix("/System/") { return nil }

        let name = (bundle?.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String)
            ?? (bundle?.object(forInfoDictionaryKey: "CFBundleName") as? String)
            ?? url.deletingPathExtension().lastPathComponent
        let version = (bundle?.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String) ?? ""

        var info = InstalledAppInfo(
            name: name.trimmingCharacters(in: .whitespacesAndNewlines),
            bundleIdentifier: bid,
            version: version,
            path: path,
            bundleSizeBytes: 0
        )
        info.also = [bundle?.object(forInfoDictionaryKey: "CFBundleName") as? String, url.deletingPathExtension().lastPathComponent].compactMap { $0 }.filter { $0 != info.name }
        return info
    }

    private static func itemSizeBytes(_ path: String) -> UInt64 {
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: path, isDirectory: &isDir) else { return 0 }
        if isDir.boolValue {
            return RustCoreBridge.size(of: path)
        }
        let attrs = try? FileManager.default.attributesOfItem(atPath: path)
        return (attrs?[.size] as? UInt64) ?? 0
    }
}
