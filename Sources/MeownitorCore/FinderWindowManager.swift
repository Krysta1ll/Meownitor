import Foundation

public struct FinderWindowInfo: Identifiable, Sendable, Equatable {
    public let id: Int
    public let zIndex: Int
    public let title: String
    public let path: String
    public let parentName: String
    public let boundsKey: String
    public let isDuplicatePath: Bool

    public init(
        id: Int,
        zIndex: Int,
        title: String,
        path: String,
        parentName: String,
        boundsKey: String = "",
        isDuplicatePath: Bool = false
    ) {
        self.id = id
        self.zIndex = zIndex
        self.title = title
        self.path = path
        self.parentName = parentName
        self.boundsKey = boundsKey
        self.isDuplicatePath = isDuplicatePath
    }
}

public enum FinderWindowManager {
    /// Parses tab-separated AppleScript output (`id\tzIndex\ttitle\tpath\tbounds`) and marks duplicate paths.
    public static func parseWindowList(_ raw: String) -> [FinderWindowInfo] {
        var seenPaths = Set<String>()
        var results: [FinderWindowInfo] = []

        for line in raw.split(whereSeparator: \.isNewline) {
            let parts = line.split(separator: "\t", maxSplits: 4, omittingEmptySubsequences: false)
            guard parts.count >= 4,
                  let wid = Int(parts[0].trimmingCharacters(in: .whitespaces)),
                  let zIdx = Int(parts[1].trimmingCharacters(in: .whitespaces)) else {
                continue
            }
            let title = String(parts[2]).trimmingCharacters(in: .whitespacesAndNewlines)
            var path = String(parts[3]).trimmingCharacters(in: .whitespacesAndNewlines)
            if path.count > 1 && path.hasSuffix("/") {
                path.removeLast()
            }
            let bounds = parts.count >= 5 ? String(parts[4]).trimmingCharacters(in: .whitespacesAndNewlines) : "\(wid)"
            let url = URL(fileURLWithPath: path)
            let parent = url.deletingLastPathComponent().lastPathComponent
            let isDup = seenPaths.contains(path)
            seenPaths.insert(path)

            results.append(FinderWindowInfo(
                id: wid,
                zIndex: zIdx,
                title: title.isEmpty ? url.lastPathComponent : title,
                path: path,
                parentName: parent,
                boundsKey: bounds.isEmpty ? "\(wid)" : bounds,
                isDuplicatePath: isDup
            ))
        }
        return results
    }

    /// Tabs inside the same native Finder window share identical bounds;
    /// multiple distinct bounds mean multiple separate Finder windows exist.
    public static func distinctWindowGroupCount(in windows: [FinderWindowInfo]) -> Int {
        Set(windows.map(\.boundsKey)).count
    }

    public struct FrontWindowGeometry: Sendable, Equatable {
        public let path: String
        public let left: Int
        public let top: Int
        public let right: Int
        public let bottom: Int
        public let title: String

        public init(path: String, left: Int, top: Int, right: Int, bottom: Int, title: String) {
            self.path = path
            self.left = left
            self.top = top
            self.right = right
            self.bottom = bottom
            self.title = title
        }
    }

    /// Fast single-call query returning the frontmost Finder window's active path and screen bounds.
    public static func fetchFrontWindowGeometry() async -> FrontWindowGeometry? {
        await Task.detached(priority: .utility) {
            let script = """
            tell application "Finder"
                if (count of Finder windows) is 0 then return ""
                set w to front Finder window
                try
                    set p to POSIX path of (target of w as alias)
                    set n to name of w
                    set b to bounds of w
                    return p & "\t" & n & "\t" & (item 1 of b) & "\t" & (item 2 of b) & "\t" & (item 3 of b) & "\t" & (item 4 of b)
                end try
                return ""
            end tell
            """
            guard let raw = runAppleScript(script)?.trimmingCharacters(in: .whitespacesAndNewlines),
                  !raw.isEmpty else {
                return nil
            }
            let parts = raw.split(separator: "\t", omittingEmptySubsequences: false)
            guard parts.count == 6,
                  let l = Int(parts[2]), let t = Int(parts[3]),
                  let r = Int(parts[4]), let b = Int(parts[5]) else {
                return nil
            }
            var path = String(parts[0])
            if path.count > 1 && path.hasSuffix("/") { path.removeLast() }
            return FrontWindowGeometry(path: path, left: l, top: t, right: r, bottom: b, title: String(parts[1]))
        }.value
    }

    public static func fetchWindows() async -> [FinderWindowInfo] {
        await Task.detached(priority: .utility) {
            let script = """
            tell application "Finder"
                if (count of Finder windows) is 0 then return ""
                set out to ""
                set idx to 1
                repeat with w in (every Finder window)
                    try
                        set p to POSIX path of (target of w as alias)
                        set n to name of w
                        set wid to id of w
                        set b to bounds of w
                        set bStr to ((item 1 of b) as text) & "," & ((item 2 of b) as text) & "," & ((item 3 of b) as text) & "," & ((item 4 of b) as text)
                        set out to out & wid & "\t" & idx & "\t" & n & "\t" & p & "\t" & bStr & linefeed
                        set idx to idx + 1
                    end try
                end repeat
                return out
            end tell
            """
            let raw = runAppleScript(script) ?? ""
            return parseWindowList(raw)
        }.value
    }

    public static func focusWindow(id: Int) {
        let script = """
        tell application "Finder"
            activate
            try
                set targetWin to (first Finder window whose id is \(id))
                set collapsed of targetWin to false
                set index of targetWin to 1
            end try
        end tell
        """
        _ = runAppleScript(script)
    }

    public static func closeWindow(id: Int) {
        let script = """
        tell application "Finder"
            try
                close (first Finder window whose id is \(id))
            end try
        end tell
        """
        _ = runAppleScript(script)
    }

    public static func deduplicateWindows() async -> Int {
        let windows = await fetchWindows()
        let dupIDs = windows.filter(\.isDuplicatePath).map(\.id)
        guard !dupIDs.isEmpty else { return 0 }
        await Task.detached(priority: .userInitiated) {
            for id in dupIDs {
                closeWindow(id: id)
            }
        }.value
        return dupIDs.count
    }

    /// Merges all separate Finder windows into one native browser-tabbed Finder window
    /// and ensures Finder's Tab Bar is visible.
    public static func mergeAllWindowsIntoTabs() async -> Bool {
        await Task.detached(priority: .userInitiated) {
            let script = """
            tell application "Finder" to activate
            delay 0.08
            tell application "System Events"
                tell process "Finder"
                    set merged to false
                    repeat with mbi in menu bar items of menu bar 1
                        set mbName to name of mbi
                        if mbName is "Window" or mbName is "視窗" or mbName is "窗口" then
                            repeat with mi in menu items of menu 1 of mbi
                                try
                                    set miName to name of mi
                                    if miName is "Merge All Windows" or miName is "合併所有視窗" or miName is "合并所有窗口" then
                                        click mi
                                        set merged to true
                                        exit repeat
                                    end if
                                end try
                            end repeat
                        else if mbName is "View" or mbName is "顯示方式" or mbName is "显示" then
                            repeat with mi in menu items of menu 1 of mbi
                                try
                                    set miName to name of mi
                                    if miName is "Show Tab Bar" or miName is "顯示標籤頁列" or miName is "显示标签页栏" then
                                        click mi
                                        exit repeat
                                    end if
                                end try
                            end repeat
                        end if
                    end repeat
                    if merged then return "OK"
                end tell
            end tell
            return "NOT_FOUND"
            """
            let out = runAppleScript(script)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
            return out == "OK"
        }.value
    }

    public static func tileTopTwoSideBySide(screenWidth: Int, screenHeight: Int, menuBarHeight: Int = 36) async -> Bool {
        await Task.detached(priority: .userInitiated) {
            let margin = 12
            let gap = 10
            let topY = menuBarHeight + margin
            let bottomY = screenHeight - 24
            let halfW = (screenWidth - margin * 2 - gap) / 2
            let leftBounds = "{\(margin), \(topY), \(margin + halfW), \(bottomY)}"
            let rightX = margin + halfW + gap
            let rightBounds = "{\(rightX), \(topY), \(rightX + halfW), \(bottomY)}"

            let script = """
            tell application "Finder"
                activate
                if (count of Finder windows) < 2 then return "NEED_TWO"
                set collapsed of Finder window 1 to false
                set collapsed of Finder window 2 to false
                set bounds of Finder window 1 to \(leftBounds)
                set bounds of Finder window 2 to \(rightBounds)
                set index of Finder window 2 to 2
                set index of Finder window 1 to 1
                return "OK"
            end tell
            """
            let out = runAppleScript(script)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
            return out == "OK"
        }.value
    }

    /// Navigates the active Finder tab in-place (like a browser address bar), or opens in a new tab.
    /// If `path` points to a regular file, reveals and selects that file in Finder.
    public static func navigate(to rawPath: String, inNewTab: Bool = false) -> (ok: Bool, resolvedPath: String, message: String) {
        let resolved = PathAutocompleteEngine.normalizePath(rawPath)
        guard !resolved.isEmpty else {
            return (false, "", "還沒寫路徑")
        }
        var isDir: ObjCBool = false
        guard FileManager.default.fileExists(atPath: resolved, isDirectory: &isDir) else {
            return (false, resolved, "找不到 \(PathAutocompleteEngine.abbreviateHome(resolved))")
        }

        if !isDir.boolValue {
            runProcess("/usr/bin/open", ["-R", resolved])
            return (true, resolved, "")
        }

        if inNewTab {
            runProcess("/usr/bin/open", [resolved])
            return (true, resolved, "")
        }

        let escaped = resolved
            .replacingOccurrences(of: "\\", with: "\\\\")
            .replacingOccurrences(of: "\"", with: "\\\"")
        let script = """
        tell application "Finder"
            activate
            set targetAlias to (POSIX file "\(escaped)" as alias)
            if (count of Finder windows) is 0 then
                open targetAlias
            else
                set target of front Finder window to targetAlias
            end if
            return "OK"
        end tell
        """
        let out = runAppleScript(script)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if out == "OK" {
            return (true, resolved, "")
        }
        // Fallback if Finder automation wasn't authorized yet
        runProcess("/usr/bin/open", [resolved])
        return (true, resolved, "")
    }

    /// Enables system-wide & Finder browser-style tabbing (`AppleWindowTabbingMode = always`,
    /// `FinderSpawnTab = true`, clean bottom without redundant Path Bar).
    public static func enableTabFriendlyFinderDefaults() {
        runProcess("/usr/bin/defaults", ["write", "-g", "AppleWindowTabbingMode", "-string", "always"])
        runProcess("/usr/bin/defaults", ["write", "com.apple.finder", "FinderSpawnTab", "-bool", "true"])
        runProcess("/usr/bin/defaults", ["write", "com.apple.finder", "NSWindowTabbingMode", "-string", "always"])
        runProcess("/usr/bin/defaults", ["write", "com.apple.finder", "ShowPathbar", "-bool", "false"])
    }

    private static func runAppleScript(_ source: String) -> String? {
        if let script = NSAppleScript(source: source) {
            var errorInfo: NSDictionary?
            let descriptor = script.executeAndReturnError(&errorInfo)
            if errorInfo == nil {
                return descriptor.stringValue ?? ""
            }
        }
        return nil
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
