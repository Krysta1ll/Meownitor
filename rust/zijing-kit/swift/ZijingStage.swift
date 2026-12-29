import AppKit

/// Shows a page painted in Rust (`zijing_kit::stage`) and hands back what is done to it. One picture, no view for any of its parts;
/// each spot is an accessibility element that can be reached with Tab and pressed with Space. Nothing runs while nothing changes.
@MainActor public final class ZijingStage: NSView {
    public struct Spot: Decodable, Equatable {
        public enum Kind: Int, Decodable { case button, toggle, slider, text, field }
        public let id: String, kind: Kind, x: Int, y: Int, w: Int, h: Int, name: String, value: String
        var rect: NSRect { NSRect(x: x, y: y, width: w, height: h) }
    }
    public struct Input: Equatable { public var width, height, scale: Int; public var night: Bool; public var over, down: String }
    /// RGBA pixels, `width * scale` across, and what can be done on them.
    public struct Picture { public let pixels: Data; public let spots: [Spot]
        public init(pixels: Data, spots: [Spot]) { (self.pixels, self.spots) = (pixels, spots) } }

    /// Paints the page as it is now.
    public var paint: ((Input) -> Picture?)?
    /// A spot was pressed; for a slider, how far along it, 0 to 1.
    public var act: ((Spot, Double) -> Void)?
    /// What was right-clicked, or nil for bare ground.
    public var context: ((Spot?) -> NSMenu?)?
    /// Where a field of the host's own belongs: called after each new layout.
    public var fields: (([Spot]) -> Void)?
    public private(set) var spots: [Spot] = []

    private var over = "", down = "", focused = ""
    private var stale = true
    private let ring = CAShapeLayer()

    public override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        layerContentsRedrawPolicy = .onSetNeedsDisplay
        layer?.magnificationFilter = .nearest
        layer?.contentsGravity = .topLeft
        ring.fillColor = nil
        ring.lineWidth = 2
        ring.lineDashPattern = [2, 2]
        layer?.addSublayer(ring)
    }
    public required init?(coder: NSCoder) { nil }
    public override var isFlipped: Bool { true }
    public override var acceptsFirstResponder: Bool { true }
    public override var wantsUpdateLayer: Bool { true }
    public override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    /// The host's state has changed. Several calls before the next picture make one picture.
    public func changed() { stale = true; needsDisplay = true }
    public override func setFrameSize(_ size: NSSize) { super.setFrameSize(size); changed() }
    public override func viewDidChangeBackingProperties() { changed() }
    public override func viewDidChangeEffectiveAppearance() { changed() }

    public override func updateLayer() {
        guard stale, let window, bounds.width >= 64, bounds.height >= 64 else { return }
        stale = false
        let scale = max(1, min(3, Int(window.backingScaleFactor.rounded())))
        let night = effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
        let input = Input(width: Int(bounds.width) & ~1, height: Int(bounds.height) & ~1, scale: scale, night: night, over: over, down: down)
        guard let picture = paint?(input) else { return }
        let (w, h) = (input.width * scale, input.height * scale)
        guard picture.pixels.count == w * h * 4, let data = CGDataProvider(data: picture.pixels as CFData) else { return }
        layer?.contentsScale = CGFloat(scale)
        layer?.contents = CGImage(width: w, height: h, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: w * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                  bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue), provider: data, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
        if picture.spots != spots {
            spots = picture.spots
            elements = nil
            fields?(spots)
            NSAccessibility.post(element: self, notification: .layoutChanged)
        }
        CATransaction.begin(); CATransaction.setDisableActions(true)
        ring.strokeColor = (night ? NSColor.white : .black).cgColor
        ring.path = spots.last { $0.id == focused }.map { CGPath(rect: $0.rect.insetBy(dx: -3, dy: -3), transform: nil) }
        CATransaction.commit()
    }

    // MARK: Pointer

    private func spot(_ event: NSEvent) -> Spot? {
        let at = convert(event.locationInWindow, from: nil)
        return spots.last { $0.kind != .text && $0.kind != .field && $0.rect.contains(at) }
    }
    private func along(_ s: Spot, _ event: NSEvent) -> Double {
        s.kind == .slider ? min(1, max(0, (convert(event.locationInWindow, from: nil).x - s.rect.minX) / s.rect.width)) : 1
    }
    public override func updateTrackingAreas() {
        trackingAreas.forEach(removeTrackingArea)
        addTrackingArea(NSTrackingArea(rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect], owner: self))
        super.updateTrackingAreas()
    }
    private func hover(_ id: String) { if id != over { over = id; changed() } }
    public override func mouseMoved(with event: NSEvent) { let s = spot(event); hover(s?.id ?? ""); (s == nil ? NSCursor.arrow : .pointingHand).set() }
    public override func mouseExited(with event: NSEvent) { hover(""); NSCursor.arrow.set() }
    public override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        focused = ""
        guard let s = spot(event) else { window?.performDrag(with: event); return }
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
        if let s = spot(event), s.id == was, s.kind != .slider { act?(s, 1) }
    }
    public override func menu(for event: NSEvent) -> NSMenu? { context?(spot(event)) }

    // MARK: Keys

    public override func keyDown(with event: NSEvent) {
        let order = spots.filter { $0.kind != .text && $0.kind != .field }
        let at = order.firstIndex { $0.id == focused }
        switch event.keyCode {
        case 48 where !order.isEmpty:
            let back = event.modifierFlags.contains(.shift)
            focused = order[at.map { ($0 + (back ? order.count - 1 : 1)) % order.count } ?? (back ? order.count - 1 : 0)].id
            changed()
        case 49, 36: if let at { act?(order[at], Double(order[at].value) ?? 1) } else { super.keyDown(with: event) }
        case 123, 124:
            guard let at, order[at].kind == .slider, let now = Double(order[at].value) else { return super.keyDown(with: event) }
            act?(order[at], min(1, max(0, now + (event.keyCode == 124 ? 0.05 : -0.05))))
        default: super.keyDown(with: event)
        }
    }

    // MARK: Accessibility

    private var elements: [Any]?
    public override func isAccessibilityElement() -> Bool { false }
    public override func accessibilityRole() -> NSAccessibility.Role? { .group }
    public override func accessibilityChildren() -> [Any]? {
        if elements == nil { elements = spots.filter { $0.kind != .field }.map { Element($0, self) } + subviews }
        return elements
    }
    private final class Element: NSAccessibilityElement {
        let spot: Spot
        weak var stage: ZijingStage?
        init(_ spot: Spot, _ stage: ZijingStage) {
            (self.spot, self.stage) = (spot, stage)
            super.init()
            setAccessibilityParent(stage)
            setAccessibilityLabel(spot.name)
            setAccessibilityFrameInParentSpace(NSRect(x: spot.rect.minX, y: stage.bounds.height - spot.rect.maxY, width: spot.rect.width, height: spot.rect.height))
            let role: NSAccessibility.Role = switch spot.kind { case .button: .button; case .toggle: .checkBox; case .slider: .slider; case .text, .field: .staticText }
            setAccessibilityRole(role)
            if spot.kind == .toggle { setAccessibilityValue(spot.value == "1") } else if !spot.value.isEmpty { setAccessibilityValue(spot.value) }
        }
        override func accessibilityPerformPress() -> Bool {
            guard spot.kind == .button || spot.kind == .toggle, let stage else { return false }
            // accessibility calls come on the main thread
            MainActor.assumeIsolated { stage.act?(spot, 1) }
            return true
        }
    }
}
