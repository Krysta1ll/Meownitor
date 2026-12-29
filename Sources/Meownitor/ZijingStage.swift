import AppKit

/// Shows a page painted in Rust (`zijing_kit::stage`) and hands back what is done to it. One picture, no view for any of its parts;
/// each spot is an accessibility element that can be reached with Tab and pressed with Space. Nothing runs while nothing changes.
///
/// More than the kit's own: lists that are wheeled, upright sliders, figures read off a chart under the pointer, names on hover, pages
/// that move by themselves for as long as they are seen, and pictures of one pixel a point that the graphics processor enlarges.
@MainActor public final class ZijingStage: NSView, NSViewToolTipOwner, NSViewLayerContentScaleDelegate {
    public struct Spot: Decodable, Equatable, Sendable {
        public enum Kind: Int, Decodable, Sendable { case button, toggle, slider, text, field, scroll, chart }
        public let id: String, kind: Kind, x: Int, y: Int, w: Int, h: Int, name: String, value: String
        var rect: NSRect { NSRect(x: x, y: y, width: w, height: h) }
        var acts: Bool { kind == .button || kind == .toggle || kind == .slider }
        var upright: Bool { h > w }
    }
    public struct Input: Equatable { public var width, height: Int; public var night: Bool; public var over, down: String; public var pointer: NSPoint? }
    /// Pixels with blue first, one a point, what can be done on them, and after how many milliseconds the picture is another one by itself.
    public struct Picture { public let pixels: Data; public let spots: [Spot]; public let beat: Int }

    /// Paints the page as it is now.
    public var paint: ((Input) -> Picture?)?
    /// A spot was pressed; for a slider, how far along it, 0 to 1. Twice for a double click: then with 2.
    public var act: ((Spot, Double) -> Void)?
    /// What was right-clicked, or nil for bare ground.
    public var context: ((Spot?) -> NSMenu?)?
    /// Where a field of the host's own belongs: called after each new layout.
    public var fields: (([Spot]) -> Void)?
    /// A list was moved by so many points.
    public var scrolled: ((String, Int) -> Void)?
    public var escaped: (() -> Void)?
    /// Bare ground moves the window.
    public var drags = true
    public private(set) var spots: [Spot] = []

    private var over = "", down = "", focused = "", pointer: NSPoint?
    private var stale = true
    private var turned = 0.0
    private var clock: Timer?
    private let ring = CAShapeLayer()

    public override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        layerContentsRedrawPolicy = .onSetNeedsDisplay
        layer?.magnificationFilter = .nearest
        layer?.contentsGravity = .topLeft
        layer?.contentsScale = 1
        ring.fillColor = nil
        ring.lineWidth = 2
        ring.lineDashPattern = [2, 2]
        layer?.addSublayer(ring)
        NotificationCenter.default.addObserver(self, selector: #selector(seen), name: NSWindow.didChangeOcclusionStateNotification, object: nil)
    }
    public required init?(coder: NSCoder) { nil }
    public override var isFlipped: Bool { true }
    public override var acceptsFirstResponder: Bool { true }
    public override var wantsUpdateLayer: Bool { true }
    public override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    public func layer(_ layer: CALayer, shouldInheritContentsScale newScale: CGFloat, from window: NSWindow) -> Bool { false }

    /// The host's state has changed. Several calls before the next picture make one picture.
    public func changed() { stale = true; needsDisplay = true }
    public override func setFrameSize(_ size: NSSize) { super.setFrameSize(size); changed() }
    public override func viewDidChangeBackingProperties() { layer?.contentsScale = 1; changed() }
    public override func viewDidChangeEffectiveAppearance() { changed() }
    public override func viewWillMove(toWindow window: NSWindow?) { if window == nil { clock?.invalidate(); clock = nil } }

    private var isSeen: Bool { window?.occlusionState.contains(.visible) == true && !isHiddenOrHasHiddenAncestor }
    @objc private func seen(_ note: Notification) { if note.object as? NSWindow === window, isSeen, clock == nil { changed() } }

    public override func updateLayer() {
        guard stale, window != nil, bounds.width >= 32, bounds.height >= 32 else { return }
        stale = false
        let night = effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
        let input = Input(width: Int(bounds.width) & ~1, height: Int(bounds.height) & ~1, night: night, over: over, down: down, pointer: pointer)
        guard let picture = paint?(input) else { return }
        let (w, h) = (input.width, input.height)
        guard picture.pixels.count == w * h * 4, let data = CGDataProvider(data: picture.pixels as CFData) else { return }
        CATransaction.begin(); CATransaction.setDisableActions(true)
        layer?.contents = CGImage(width: w, height: h, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: w * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                  bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue), provider: data, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
        if picture.spots != spots {
            let moved = picture.spots.map(\.id) != spots.map(\.id) || zip(picture.spots, spots).contains { $0.rect != $1.rect }
            spots = picture.spots
            elements = nil
            if moved {
                fields?(spots)
                removeAllToolTips()
                for s in spots where s.acts && !s.name.isEmpty { addToolTip(s.rect, owner: self, userData: nil) }
                NSAccessibility.post(element: self, notification: .layoutChanged)
            }
        }
        ring.strokeColor = (night ? NSColor.white : .black).cgColor
        ring.path = spots.last { $0.id == focused }.map { CGPath(rect: $0.rect.insetBy(dx: -3, dy: -3), transform: nil) }
        CATransaction.commit()
        clock?.invalidate()
        clock = nil
        if picture.beat > 0, isSeen, !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            let t = Timer(timeInterval: max(1 / 60, Double(picture.beat) / 1000), repeats: false) { [weak self] _ in
                MainActor.assumeIsolated { guard let self else { return }; self.clock = nil; if self.isSeen { self.changed() } }
            }
            t.tolerance = t.timeInterval / 4
            RunLoop.main.add(t, forMode: .common)
            clock = t
        }
    }

    // MARK: Pointer

    private func spot(at: NSPoint) -> Spot? { spots.last { $0.acts && $0.rect.contains(at) } }
    private func spot(_ event: NSEvent) -> Spot? { spot(at: convert(event.locationInWindow, from: nil)) }
    private func along(_ s: Spot, _ event: NSEvent) -> Double {
        guard s.kind == .slider else { return 1 }
        let at = convert(event.locationInWindow, from: nil)
        return min(1, max(0, s.upright ? (at.y - s.rect.minY) / s.rect.height : (at.x - s.rect.minX) / s.rect.width))
    }
    public override func updateTrackingAreas() {
        trackingAreas.forEach(removeTrackingArea)
        addTrackingArea(NSTrackingArea(rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .activeAlways, .inVisibleRect], owner: self))
        super.updateTrackingAreas()
    }
    private func hover(_ id: String, _ at: NSPoint?) {
        // on a chart every other point is another figure
        let dot = at.map { NSPoint(x: ($0.x / 2).rounded(.down) * 2, y: ($0.y / 2).rounded(.down) * 2) }
        if id != over || dot != pointer { (over, pointer) = (id, dot); changed() }
    }
    public override func mouseMoved(with event: NSEvent) {
        let at = convert(event.locationInWindow, from: nil), s = spot(at: at)
        hover(s?.id ?? "", spots.contains { $0.kind == .chart && $0.rect.contains(at) } ? at : nil)
        if !spots.contains(where: { $0.kind == .field && $0.rect.contains(at) }) { (s == nil ? NSCursor.arrow : .pointingHand).set() }
    }
    public override func mouseExited(with event: NSEvent) { hover("", nil); NSCursor.arrow.set() }
    public override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        focused = ""
        guard let s = spot(event) else { if drags { window?.performDrag(with: event) }; return }
        down = s.id
        changed()
        if s.kind == .slider { act?(s, along(s, event)) }
    }
    public override func mouseDragged(with event: NSEvent) {
        if let s = spots.last(where: { $0.id == down && $0.kind == .slider }) { act?(s, along(s, event)) }
    }
    public override func mouseUp(with event: NSEvent) {
        let was = down
        down = ""
        changed()
        if let s = spot(event), s.id == was, s.kind != .slider { act?(s, event.clickCount == 2 ? 2 : 1) }
    }
    public override func menu(for event: NSEvent) -> NSMenu? { context?(spot(event)) }

    public override func scrollWheel(with event: NSEvent) {
        let at = convert(event.locationInWindow, from: nil)
        guard let s = spots.last(where: { $0.kind == .scroll && $0.rect.contains(at) }) else { return super.scrollWheel(with: event) }
        let by = abs(event.scrollingDeltaY) >= abs(event.scrollingDeltaX) ? event.scrollingDeltaY : event.scrollingDeltaX
        turned -= by * (event.hasPreciseScrollingDeltas ? 1 : 12)
        let whole = Int(turned / 2) * 2
        guard whole != 0 else { return }
        turned -= Double(whole)
        scrolled?(s.id, whole)
        changed()
    }
    public func view(_ view: NSView, stringForToolTip tag: NSView.ToolTipTag, point: NSPoint, userData data: UnsafeMutableRawPointer?) -> String { spot(at: point)?.name ?? "" }

    // MARK: Keys

    public override func cancelOperation(_ sender: Any?) { escaped?() }
    public override func keyDown(with event: NSEvent) {
        let order = spots.filter(\.acts)
        let at = order.firstIndex { $0.id == focused }
        switch event.keyCode {
        case 48 where !order.isEmpty:
            let back = event.modifierFlags.contains(.shift)
            focused = order[at.map { ($0 + (back ? order.count - 1 : 1)) % order.count } ?? (back ? order.count - 1 : 0)].id
            over = focused
            changed()
        case 53: escaped?()
        case 49, 36, 76:
            // Return takes the answer that does it, if a question is open and nothing else is chosen
            if let at { act?(order[at], Double(order[at].value) ?? 1) } else if event.keyCode != 49, let yes = order.first(where: { $0.id.hasPrefix("yes:") }) { act?(yes, 1) } else { super.keyDown(with: event) }
        case 123, 124, 125, 126:
            let less = event.keyCode == 123 || event.keyCode == 126
            if let at, order[at].kind == .slider, let now = Double(order[at].value) { act?(order[at], min(1, max(0, now + (less ? -0.05 : 0.05)))) } else { roll(less ? -44 : 44) }
        case 116: roll(-400)
        case 121: roll(400)
        case 115: roll(-1_000_000)
        case 119: roll(1_000_000)
        default: super.keyDown(with: event)
        }
    }
    /// The longest list there is.
    private func roll(_ by: Int) {
        guard let s = spots.filter({ $0.kind == .scroll }).max(by: { $0.w * $0.h < $1.w * $1.h }) else { return }
        scrolled?(s.id, by)
        changed()
    }

    // MARK: Accessibility

    private var elements: [Any]?
    public override func isAccessibilityElement() -> Bool { false }
    public override func accessibilityRole() -> NSAccessibility.Role? { .group }
    public override func accessibilityChildren() -> [Any]? {
        if elements == nil { elements = spots.filter { $0.kind != .field && $0.kind != .scroll }.map { Element($0, self, bounds.height) } + subviews }
        return elements
    }
    private final class Element: NSAccessibilityElement {
        let spot: Spot
        weak var stage: ZijingStage?
        init(_ spot: Spot, _ stage: ZijingStage, _ high: CGFloat) {
            (self.spot, self.stage) = (spot, stage)
            super.init()
            setAccessibilityParent(stage)
            setAccessibilityLabel(spot.name)
            setAccessibilityIdentifier(spot.id)
            setAccessibilityFrameInParentSpace(NSRect(x: spot.rect.minX, y: high - spot.rect.maxY, width: spot.rect.width, height: spot.rect.height))
            let role: NSAccessibility.Role = switch spot.kind { case .button: .button; case .toggle: .checkBox; case .slider: .slider; case .chart: .image; case .text, .field, .scroll: .staticText }
            setAccessibilityRole(role)
            if spot.kind == .toggle { setAccessibilityValue(spot.value == "1") } else if !spot.value.isEmpty { setAccessibilityValue(spot.value) }
        }
        override func accessibilityPerformPress() -> Bool {
            let spot = spot
            guard spot.kind == .button || spot.kind == .toggle, let stage else { return false }
            // accessibility calls come on the main thread
            MainActor.assumeIsolated { stage.act?(spot, 1) }
            return true
        }
        private func slide(_ by: Double) -> Bool {
            let spot = spot
            guard spot.kind == .slider, let now = Double(spot.value), let stage else { return false }
            MainActor.assumeIsolated { stage.act?(spot, min(1, max(0, now + by))) }
            return true
        }
        // an upright one has its most at the top, the bar of a list its end below
        private var more: Double { spot.upright && !spot.id.hasPrefix("roll:") ? -0.05 : 0.05 }
        override func accessibilityPerformIncrement() -> Bool { slide(more) }
        override func accessibilityPerformDecrement() -> Bool { slide(-more) }
    }
}
