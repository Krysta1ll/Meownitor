import AppKit
import MeownitorCore

final class FloatingPanel: NSPanel {
    override var canBecomeKey: Bool { true }
    init(_ view: NSView, level: Int) {
        super.init(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        (backgroundColor, isOpaque, hasShadow, acceptsMouseMovedEvents) = (.clear, false, false, true)
        self.level = .init(rawValue: level)
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .transient]
        contentView = view
    }
    static let above = Int(CGWindowLevelForKey(.popUpMenuWindow)) + 2
}

/// A scene that comes down from under the menu bar, over everything, and goes when something else is struck or with Esc.
@MainActor final class Floating {
    private var panel: FloatingPanel?
    private(set) var view: SceneView?
    private var ears: [Any] = []
    private let place: String
    /// Whether a click elsewhere sends it away.
    private let shy: Bool
    var isOpen: Bool { view != nil }
    var closed: (() -> Void)?

    init(_ place: String, shy: Bool = true) { (self.place, self.shy) = (place, shy) }

    /// `tell` is asked again whenever something it read has changed.
    func open(acted: @escaping (String, Double) -> Void, context: ((ZijingStage.Spot?) -> NSMenu?)? = nil, tell: @escaping @MainActor () -> [(String, (any Encodable)?)]) {
        guard view == nil else { return }
        let v = SceneView(place)
        v.stage.drags = false
        (v.acted, v.stage.context, v.escaped) = (acted, context, { [weak self] in self?.close() })
        view = v
        let p = FloatingPanel(v, level: FloatingPanel.above)
        panel = p
        follow(tell)
        p.alphaValue = 0
        p.setFrame(frame.offsetBy(dx: 0, dy: 8), display: true)
        p.orderFrontRegardless()
        if shy { p.makeKey(); p.makeFirstResponder(v.stage) }
        NSAnimationContext.runAnimationGroup { c in
            c.duration = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion ? 0 : 0.18
            p.animator().alphaValue = 1
            p.animator().setFrame(frame, display: true)
        }
        if shy {
            // clicks in other programs come from outside, those in this one from within
            if let e = NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown], handler: { [weak self] _ in MainActor.assumeIsolated { self?.close() } }) { ears.append(e) }
            if let e = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown], handler: { [weak self] e in MainActor.assumeIsolated { if e.window !== self?.panel { self?.close() } }; return e }) { ears.append(e) }
        }
    }

    func close() {
        guard let p = panel else { return }
        ears.forEach(NSEvent.removeMonitor)
        (ears, panel, view) = ([], nil, nil)
        closed?()
        NSAnimationContext.runAnimationGroup { c in
            c.duration = 0.14
            p.animator().alphaValue = 0
        } completionHandler: { MainActor.assumeIsolated { p.orderOut(nil); p.contentView = nil } }
    }

    private var frame: NSRect {
        let at = NSEvent.mouseLocation
        let screen = (NSScreen.screens.first { $0.frame.contains(at) } ?? NSScreen.main)?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        let s = view?.size(most: screen.width - 40) ?? .zero
        return NSRect(x: (screen.midX - s.width / 2).rounded(), y: screen.maxY - s.height - 6, width: s.width, height: s.height)
    }
    private func follow(_ tell: @escaping @MainActor () -> [(String, (any Encodable)?)]) {
        guard let view else { return }
        withObservationTracking { view.tell(tell()) } onChange: { [weak self] in DispatchQueue.main.async { MainActor.assumeIsolated { self?.follow(tell) } } }
        if let panel, panel.isVisible, panel.frame.size != frame.size { panel.setFrame(frame, display: true) }
    }
}
