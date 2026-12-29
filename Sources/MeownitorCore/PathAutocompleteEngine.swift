import Foundation

public struct PathSuggestion: Identifiable, Sendable, Equatable {
    public let id: String
    public let name: String
    public let fullPath: String
    public let displayPath: String
    public let isDirectory: Bool

    public init(name: String, fullPath: String, displayPath: String, isDirectory: Bool) {
        self.id = fullPath
        self.name = name
        self.fullPath = fullPath
        self.displayPath = displayPath
        self.isDirectory = isDirectory
    }
}

public enum PathAutocompleteEngine {
    /// Normalizes user-typed or pasted paths: trims quotes, decodes `file://` URLs, and expands `~`.
    public static func normalizePath(_ raw: String, homeDirectory: String = FileManager.default.homeDirectoryForCurrentUser.path) -> String {
        var s = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if (s.hasPrefix("\"") && s.hasSuffix("\"")) || (s.hasPrefix("'") && s.hasSuffix("'")) {
            if s.count >= 2 {
                s = String(s.dropFirst().dropLast())
            }
        }
        if s.lowercased().hasPrefix("file://"), let url = URL(string: s), url.isFileURL {
            s = url.path
        }
        if s == "~" {
            return homeDirectory
        }
        if s.hasPrefix("~/") {
            return homeDirectory + String(s.dropFirst())
        }
        return s
    }

    public static func abbreviateHome(_ path: String, homeDirectory: String = FileManager.default.homeDirectoryForCurrentUser.path) -> String {
        if path == homeDirectory { return "~" }
        if path.hasPrefix(homeDirectory + "/") {
            return "~" + String(path.dropFirst(homeDirectory.count))
        }
        return path
    }

    /// Computes live filesystem completions like a browser omnibox / shell path completer.
    public static func suggestions(
        for rawInput: String,
        limit: Int = 8,
        homeDirectory: String = FileManager.default.homeDirectoryForCurrentUser.path
    ) -> [PathSuggestion] {
        let normalized = normalizePath(rawInput, homeDirectory: homeDirectory)
        guard !normalized.isEmpty else { return [] }

        let fm = FileManager.default
        let dirPath: String
        let prefix: String

        if normalized.hasSuffix("/") {
            dirPath = normalized
            prefix = ""
        } else {
            let url = URL(fileURLWithPath: normalized)
            dirPath = url.deletingLastPathComponent().path
            prefix = url.lastPathComponent
        }

        guard let entries = try? fm.contentsOfDirectory(atPath: dirPath) else {
            return []
        }

        let showHidden = prefix.hasPrefix(".")
        let lowerPrefix = prefix.lowercased()

        var prefixMatches: [PathSuggestion] = []
        var containsMatches: [PathSuggestion] = []

        for entry in entries {
            if !showHidden && entry.hasPrefix(".") { continue }
            let lowerEntry = entry.lowercased()
            let isPrefix = lowerPrefix.isEmpty || lowerEntry.hasPrefix(lowerPrefix)
            let isContains = !isPrefix && lowerEntry.contains(lowerPrefix)
            guard isPrefix || isContains else { continue }

            let full = dirPath == "/" ? "/\(entry)" : "\(dirPath)/\(entry)"
            var isDir: ObjCBool = false
            fm.fileExists(atPath: full, isDirectory: &isDir)

            let suggestion = PathSuggestion(
                name: entry,
                fullPath: full,
                displayPath: abbreviateHome(full, homeDirectory: homeDirectory) + (isDir.boolValue ? "/" : ""),
                isDirectory: isDir.boolValue
            )
            if isPrefix {
                prefixMatches.append(suggestion)
            } else {
                containsMatches.append(suggestion)
            }
        }

        let sortRule: (PathSuggestion, PathSuggestion) -> Bool = { a, b in
            if a.isDirectory != b.isDirectory { return a.isDirectory }
            return a.name.localizedCaseInsensitiveCompare(b.name) == .orderedAscending
        }

        prefixMatches.sort(by: sortRule)
        containsMatches.sort(by: sortRule)
        return Array((prefixMatches + containsMatches).prefix(limit))
    }
}
