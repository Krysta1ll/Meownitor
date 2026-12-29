import Foundation
import AppKit
import ApplicationServices

/// Zero-latency native macOS `AXObserver` tracker for Finder's focused window geometry.
/// Fires at display refresh rate (60–120Hz) on `kAXMoved`, `kAXResized`, `kAXFocusedWindowChanged`,
/// and `kAXTitleChanged` without spawning AppleScript during window drags.
@MainActor
final class FinderWindowTracker {
    /// Emits `(windowRect, title, exactToolbarGapRectInTopLeftCoords?)` at display refresh rate.
    var onGeometryChanged: ((CGRect, String, CGRect?) -> Void)?
    var onTitleChanged: (() -> Void)?
    var onDragFallbackStateChanged: ((Bool) -> Void)?

    private var observer: AXObserver?
    private var observedPID: pid_t = 0
    private var dragMonitor: Any?
    private var mouseUpMonitor: Any?
    private var isFallbackDragging: Bool = false

    func start() {
        stop()
        guard let finderApp = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").first else {
            return
        }

        if AXIsProcessTrusted() {
            attachAXObserver(to: finderApp.processIdentifier)
            emitCurrentGeometry()
        } else {
            installDragFallbackMonitors()
        }
    }

    func stop() {
        if let obs = observer {
            CFRunLoopRemoveSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(obs), .defaultMode)
            observer = nil
        }
        observedPID = 0
        if let m = dragMonitor { NSEvent.removeMonitor(m); dragMonitor = nil }
        if let u = mouseUpMonitor { NSEvent.removeMonitor(u); mouseUpMonitor = nil }
        isFallbackDragging = false
    }

    /// Reads the frontmost Finder window's exact screen rect, title, and largest empty gap inside `AXToolbar`.
    func readFocusedWindow() -> (rect: CGRect, title: String, toolbarGap: CGRect?)? {
        guard observedPID != 0, AXIsProcessTrusted() else { return nil }
        let axApp = AXUIElementCreateApplication(observedPID)
        var winRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(axApp, kAXFocusedWindowAttribute as CFString, &winRef) == .success,
              let winObj = winRef else {
            return nil
        }
        let win = winObj as! AXUIElement

        guard let winRect = readElementFrame(win), winRect.width > 200, winRect.height > 120 else {
            return nil
        }

        var titleRef: CFTypeRef?
        let title = (AXUIElementCopyAttributeValue(win, kAXTitleAttribute as CFString, &titleRef) == .success)
            ? (titleRef as? String ?? "")
            : ""

        let gap = measureLargestToolbarGap(in: win, windowRect: winRect)
        return (winRect, title, gap)
    }

    private func readElementFrame(_ elem: AXUIElement) -> CGRect? {
        var posRef: CFTypeRef?
        var sizeRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(elem, kAXPositionAttribute as CFString, &posRef) == .success,
              AXUIElementCopyAttributeValue(elem, kAXSizeAttribute as CFString, &sizeRef) == .success,
              let posVal = posRef, let sizeVal = sizeRef else {
            return nil
        }
        var pos = CGPoint.zero
        var size = CGSize.zero
        guard AXValueGetValue(posVal as! AXValue, .cgPoint, &pos),
              AXValueGetValue(sizeVal as! AXValue, .cgSize, &size) else {
            return nil
        }
        return CGRect(origin: pos, size: size)
    }

    /// Inspects real AXToolbar children frames to find the exact unobstructed gap between title and right controls.
    private func measureLargestToolbarGap(in win: AXUIElement, windowRect: CGRect) -> CGRect? {
        var childrenRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(win, kAXChildrenAttribute as CFString, &childrenRef) == .success,
              let winChildren = childrenRef as? [AXUIElement] else {
            return nil
        }

        var toolbar: AXUIElement?
        for child in winChildren {
            var roleRef: CFTypeRef?
            if AXUIElementCopyAttributeValue(child, kAXRoleAttribute as CFString, &roleRef) == .success,
               (roleRef as? String) == "AXToolbar" {
                toolbar = child
                break
            }
        }
        guard let tb = toolbar, let tbFrame = readElementFrame(tb) else { return nil }

        var tbChildrenRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(tb, kAXChildrenAttribute as CFString, &tbChildrenRef) == .success,
              let items = tbChildrenRef as? [AXUIElement], !items.isEmpty else {
            return nil
        }

        var occupied: [(minX: CGFloat, maxX: CGFloat)] = []
        for item in items {
            guard let f = readElementFrame(item),
                  f.width >= 6,
                  f.width < tbFrame.width * 0.55,
                  f.minX >= windowRect.minX - 2,
                  f.maxX <= windowRect.maxX + 2 else {
                continue
            }
            occupied.append((f.minX, f.maxX))
        }
        guard occupied.count >= 2 else { return nil }

        // Merge overlapping horizontal intervals so grouped pills count as solid obstacles
        occupied.sort { $0.minX < $1.minX }
        var merged: [(minX: CGFloat, maxX: CGFloat)] = []
        for seg in occupied {
            if var last = merged.last, seg.minX <= last.maxX + 2 {
                last.maxX = max(last.maxX, seg.maxX)
                merged[merged.count - 1] = last
            } else {
                merged.append(seg)
            }
        }

        var bestGap: (left: CGFloat, right: CGFloat) = (0, 0)
        for i in 0..<(merged.count - 1) {
            let left = merged[i].maxX
            let right = merged[i + 1].minX
            if right - left > bestGap.right - bestGap.left {
                bestGap = (left, right)
            }
        }

        let inset: CGFloat = 10
        let safeLeft = bestGap.left + inset
        let safeRight = bestGap.right - inset
        let safeWidth = safeRight - safeLeft
        guard safeWidth >= 100 else { return nil }

        return CGRect(
            x: safeLeft,
            y: tbFrame.midY - 16,
            width: safeWidth,
            height: 32
        )
    }

    private func attachAXObserver(to pid: pid_t) {
        var obs: AXObserver?
        let callback: AXObserverCallback = { _, _, notification, refcon in
            guard let refcon else { return }
            let tracker = Unmanaged<FinderWindowTracker>.fromOpaque(refcon).takeUnretainedValue()
            let notifName = notification as String
            Task { @MainActor in
                tracker.handleAXNotification(notifName)
            }
        }

        guard AXObserverCreate(pid, callback, &obs) == .success, let created = obs else {
            installDragFallbackMonitors()
            return
        }

        observedPID = pid
        observer = created
        let axApp = AXUIElementCreateApplication(pid)
        let refcon = Unmanaged.passUnretained(self).toOpaque()

        let notifications = [
            kAXMovedNotification,
            kAXResizedNotification,
            kAXFocusedWindowChangedNotification,
            kAXMainWindowChangedNotification,
            kAXTitleChangedNotification,
            kAXWindowMiniaturizedNotification,
            kAXWindowDeminiaturizedNotification
        ]
        for notif in notifications {
            AXObserverAddNotification(created, axApp, notif as CFString, refcon)
        }

        CFRunLoopAddSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(created), .defaultMode)
    }

    private func handleAXNotification(_ name: String) {
        emitCurrentGeometry()
        if name == kAXTitleChangedNotification || name == kAXFocusedWindowChangedNotification || name == kAXMainWindowChangedNotification {
            onTitleChanged?()
        }
    }

    private func emitCurrentGeometry() {
        if let info = readFocusedWindow() {
            onGeometryChanged?(info.rect, info.title, info.toolbarGap)
        }
    }

    /// If Accessibility isn't enabled yet, smoothly fades out during drag and snaps back cleanly on mouse-up.
    private func installDragFallbackMonitors() {
        dragMonitor = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseDragged) { [weak self] _ in
            Task { @MainActor in
                guard let self, !self.isFallbackDragging else { return }
                self.isFallbackDragging = true
                self.onDragFallbackStateChanged?(true)
            }
        }
        mouseUpMonitor = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseUp) { [weak self] _ in
            Task { @MainActor in
                guard let self, self.isFallbackDragging else { return }
                self.isFallbackDragging = false
                self.onDragFallbackStateChanged?(false)
            }
        }
    }
}
