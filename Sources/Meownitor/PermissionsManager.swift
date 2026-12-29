import Foundation
import AppKit
import ApplicationServices
import UserNotifications

@MainActor
@Observable
public final class PermissionsManager {
    public private(set) var hasAccessibility: Bool = false
    public private(set) var hasFullDiskAccess: Bool = false
    public private(set) var hasNotifications: Bool = false

    /// What System Settings calls the right to see and work other programs: since macOS 27.3 only aids for the disabled are listed
    /// under the old name.
    static let accessName = if #available(macOS 27.3, *) { "覆蓋系統防護" } else { "輔助使用" }

    private var activeObserver: NSObjectProtocol?

    public init() {
        refreshStatus()
        activeObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.didBecomeActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            Task { @MainActor in
                self?.refreshStatus()
            }
        }
    }

    public func refreshStatus() {
        hasAccessibility = AXIsProcessTrusted()
        hasFullDiskAccess = probeFullDiskAccess()
        refreshNotificationStatus()
    }

    /// Triggers macOS native Accessibility permission dialog and registers Meownitor in the list.
    public func requestAccessibility() {
        let key = "AXTrustedCheckOptionPrompt" as CFString
        let opts = [key: true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(opts)
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(url)
        }
        scheduleDelayedRefresh()
    }

    /// Triggers macOS native Notification authorization prompt (or opens Notification settings if denied).
    public func requestNotifications() {
        guard Bundle.main.bundleURL.pathExtension == "app", Bundle.main.bundleIdentifier != nil else { return }
        UNUserNotificationCenter.current().getNotificationSettings { settings in
            let status = settings.authorizationStatus
            Task { @MainActor in
                switch status {
                case .notDetermined:
                    _ = try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge])
                    self.refreshNotificationStatus()
                case .denied:
                    if let url = URL(string: "x-apple.systempreferences:com.apple.Notifications-Settings.extension") {
                        NSWorkspace.shared.open(url)
                    }
                default:
                    self.hasNotifications = true
                }
            }
        }
    }

    public func openFullDiskAccessSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles") {
            NSWorkspace.shared.open(url)
        }
        scheduleDelayedRefresh()
    }

    public func openAppManagementSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_AppManagement") {
            NSWorkspace.shared.open(url)
        }
    }

    private func probeFullDiskAccess() -> Bool {
        let home = NSHomeDirectory()
        // Standard read-only macOS Full Disk Access probe on protected user Library folders
        let protectedPaths = [
            "\(home)/Library/Safari",
            "\(home)/Library/Mail",
            "\(home)/Library/Messages"
        ]
        let fm = FileManager.default
        for p in protectedPaths where fm.fileExists(atPath: p) {
            if (try? fm.contentsOfDirectory(atPath: p)) != nil {
                return true
            }
        }
        return false
    }

    private func refreshNotificationStatus() {
        guard Bundle.main.bundleURL.pathExtension == "app", Bundle.main.bundleIdentifier != nil else {
            hasNotifications = false
            return
        }
        UNUserNotificationCenter.current().getNotificationSettings { settings in
            let granted = settings.authorizationStatus == .authorized || settings.authorizationStatus == .provisional
            Task { @MainActor in
                self.hasNotifications = granted
            }
        }
    }

    private func scheduleDelayedRefresh() {
        Task { @MainActor [weak self] in
            for _ in 0..<4 {
                try? await Task.sleep(for: .seconds(1.5))
                self?.refreshStatus()
            }
        }
    }
}
