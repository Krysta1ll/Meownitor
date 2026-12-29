import Foundation
import AppKit
import CoreGraphics
import ApplicationServices
import MeownitorCore

public struct StatusBarAppItem: Identifiable, Equatable {
    public let id: String            // canonical top-level bundle path or bundleIdentifier
    public let pid: pid_t
    public let name: String
    public let bundleIdentifier: String?
    public let bundleURL: URL?
    public let isMenuBarOnly: Bool

    public static func == (lhs: StatusBarAppItem, rhs: StatusBarAppItem) -> Bool {
        lhs.id == rhs.id && lhs.pid == rhs.pid && lhs.name == rhs.name
    }
}

@MainActor
public enum StatusBarAppScanner {
    private static let ignoredBundleIDs: Set<String> = [
        "app.meowpuut.meownitor"
    ]

    /// Discovers running user applications and background menu-bar apps by resolving
    /// nested Helpers/Extensions up to their enclosing top-level `.app` bundle.
    public static func discoverApps(
        pinnedIDs: [String] = [],
        hiddenIDs: Set<String> = []
    ) -> [StatusBarAppItem] {
        let quiet = Catalog.load().quiet_programs
        let selfPID = ProcessInfo.processInfo.processIdentifier
        var seen = Set<String>()
        var collected: [StatusBarAppItem] = []

        // Prefer regular/accessory apps first so we pick the main PID over a helper PID
        let sortedRunning = NSWorkspace.shared.runningApplications.sorted { a, b in
            policyRank(a.activationPolicy) < policyRank(b.activationPolicy)
        }

        for app in sortedRunning {
            if app.processIdentifier == selfPID || app.isTerminated { continue }
            guard let rawPath = app.bundleURL?.path else { continue }
            guard let topAppURL = enclosingUserAppBundle(for: rawPath) else { continue }

            let bundle = Bundle(url: topAppURL)
            let bid = bundle?.bundleIdentifier ?? app.bundleIdentifier
            if let bid, ignoredBundleIDs.contains(bid) { continue }
            if let bid, quiet.contains(where: bid.hasPrefix) { continue }

            let canonicalID = bid ?? topAppURL.path
            if hiddenIDs.contains(canonicalID) || seen.contains(canonicalID) { continue }
            seen.insert(canonicalID)

            let displayName = (bundle?.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String)
                ?? (bundle?.object(forInfoDictionaryKey: "CFBundleName") as? String)
                ?? topAppURL.deletingPathExtension().lastPathComponent
            let cleanName = displayName.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !cleanName.isEmpty else { continue }

            let isMenuBarOnly = (app.activationPolicy != .regular) || (bundle?.object(forInfoDictionaryKey: "LSUIElement") as? Bool == true)

            collected.append(StatusBarAppItem(
                id: canonicalID,
                pid: app.processIdentifier,
                name: cleanName,
                bundleIdentifier: bid,
                bundleURL: topAppURL,
                isMenuBarOnly: isMenuBarOnly
            ))
        }

        let pinnedOrder = Dictionary(uniqueKeysWithValues: pinnedIDs.enumerated().map { ($1, $0) })
        return collected.sorted { a, b in
            let pa = pinnedOrder[a.id]
            let pb = pinnedOrder[b.id]
            if let pa, let pb { return pa < pb }
            if pa != nil { return true }
            if pb != nil { return false }
            if a.isMenuBarOnly != b.isMenuBarOnly { return a.isMenuBarOnly }
            return a.name.localizedCaseInsensitiveCompare(b.name) == .orderedAscending
        }
    }

    /// The program that what lies at `path` is a part of.
    static func owner(of path: String) -> String? { enclosingUserAppBundle(for: path).flatMap { Bundle(url: $0)?.bundleIdentifier } }

    public static var hasAccessibilityPermission: Bool {
        AXIsProcessTrusted()
    }

    public static func requestAccessibilityPermission() {
        let key = "AXTrustedCheckOptionPrompt" as CFString
        let opts = [key: true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(opts)
    }

    public static func activateOrTrigger(_ item: StatusBarAppItem) {
        if hasAccessibilityPermission && triggerExtrasMenuBarItem(pid: item.pid) {
            return
        }
        if let bid = item.bundleIdentifier,
           let mainApp = NSRunningApplication.runningApplications(withBundleIdentifier: bid).first(where: { !$0.isTerminated }) {
            if hasAccessibilityPermission && triggerExtrasMenuBarItem(pid: mainApp.processIdentifier) {
                return
            }
            if mainApp.activate(options: [.activateAllWindows]) {
                return
            }
        }
        if let url = item.bundleURL {
            let config = NSWorkspace.OpenConfiguration()
            config.activates = true
            NSWorkspace.shared.openApplication(at: url, configuration: config)
        }
    }

    public static func quitApp(_ item: StatusBarAppItem) {
        if let bid = item.bundleIdentifier {
            for proc in NSRunningApplication.runningApplications(withBundleIdentifier: bid) {
                proc.terminate()
            }
        } else {
            NSRunningApplication(processIdentifier: item.pid)?.terminate()
        }
    }

    private static func policyRank(_ policy: NSApplication.ActivationPolicy) -> Int {
        switch policy {
        case .regular: return 0
        case .accessory: return 1
        case .prohibited: return 2
        @unknown default: return 3
        }
    }

    /// Walks up nested `.app/Contents/...` helper/extension paths to the top-level user `.app`.
    private static func enclosingUserAppBundle(for path: String) -> URL? {
        let allowedRoots = [
            "/Applications/",
            NSHomeDirectory() + "/Applications/",
            "/Library/Input Methods/"
        ]
        guard allowedRoots.contains(where: { path.hasPrefix($0) }) else { return nil }

        // Find the first `.app` segment right under the allowed root
        let components = (path as NSString).pathComponents
        var built = ""
        for comp in components {
            if comp == "/" {
                built = "/"
                continue
            }
            built = (built as NSString).appendingPathComponent(comp)
            if comp.hasSuffix(".app") {
                return URL(fileURLWithPath: built)
            }
        }
        return nil
    }

    private static func triggerExtrasMenuBarItem(pid: pid_t) -> Bool {
        let axApp = AXUIElementCreateApplication(pid)
        var extrasRef: CFTypeRef?
        let err = AXUIElementCopyAttributeValue(axApp, kAXExtrasMenuBarAttribute as CFString, &extrasRef)
        guard err == .success, let extras = extrasRef else { return false }

        let extrasElem = extras as! AXUIElement
        var childrenRef: CFTypeRef?
        let childErr = AXUIElementCopyAttributeValue(extrasElem, kAXChildrenAttribute as CFString, &childrenRef)
        guard childErr == .success, let children = childrenRef as? [AXUIElement], let first = children.first else {
            return false
        }

        return AXUIElementPerformAction(first, kAXPressAction as CFString) == .success
    }
}
