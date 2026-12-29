import AppKit
import CMeownitor
import MeownitorCore

/// One place, painted in Rust, in a view: the picture, the native fields that lie on it, and the clock for what moves.
@MainActor final class SceneView: NSView, NSTextFieldDelegate {
    let stage = ZijingStage(frame: .zero)
    /// What is struck and is not only a matter of the picture: the id, and how far along or how many clicks.
    var acted: ((String, Double) -> Void)?
    /// What a field holds, what is written into it, and Return in it.
    var text: ((String) -> String)?
    var written: ((String, String) -> Void)?
    var entered: ((String) -> Void)?
    var escaped: (() -> Void)?

    private let scene: OpaquePointer
    private var inputs: [String: NSTextField] = [:]
    private var said: [String: Data] = [:]
    private static let begun = CACurrentMediaTime()

    init(_ place: String) {
        scene = meow_new(place)
        super.init(frame: .zero)
        stage.autoresizingMask = [.width, .height]
        addSubview(stage)
        stage.paint = { [weak self] in self?.paint($0) }
        stage.act = { [weak self] in self?.strike($0.id, $1) }
        stage.scrolled = { [scene] id, by in meow_scroll(scene, String(id.drop { $0 != ":" }.dropFirst()), Int32(clamping: by)) }
        stage.fields = { [weak self] in self?.lay($0) }
        stage.escaped = { [weak self] in self?.escape() }
        Icons.shared.listen(self) { [weak self] key, dots in
            guard let self else { return }
            meow_icon(self.scene, key, dots)
            self.stage.changed()
        }
    }
    required init?(coder: NSCoder) { nil }
    isolated deinit { Icons.shared.forget(self); meow_free(scene) }

    func go(_ place: String) { meow_go(scene, place); stage.changed() }

    /// Tells the parts that are not nil; what is the same as last time is not told again.
    func tell(_ parts: [(String, (any Encodable)?)]) {
        let json = JSONEncoder()
        var new = false
        for (name, part) in parts {
            guard let part, let data = try? json.encode(part), said[name] != data else { continue }
            said[name] = data
            let fits = meow_tell(scene, "{\"\(name)\":\(String(decoding: data, as: UTF8.self))}")
            assert(fits, "\(name) does not fit what the scene knows")
            new = true
        }
        if new { stage.changed() }
        for (id, f) in inputs where f.currentEditor() == nil { f.stringValue = text?(id) ?? "" }
    }

    /// How large it has to be, no wider than `most`.
    func size(most: CGFloat = 960) -> NSSize {
        var (w, h): (Int32, Int32) = (0, 0)
        meow_size(scene, Int32(most), &w, &h)
        return NSSize(width: Int(w), height: Int(h))
    }

    /// Does what a spot does, as if it had been struck.
    func strike(_ id: String, _ value: Double = 1) {
        if id.hasPrefix("roll:") {
            meow_roll(scene, String(id.dropFirst(5)), Float(value))
            stage.changed()
        } else if meow_act(scene, id) {
            stage.changed()
        } else {
            acted?(id, value)
        }
    }

    private func escape() {
        if stage.spots.contains(where: { $0.id == "shut" }) { strike("shut") } else { escaped?() }
    }

    private func paint(_ i: ZijingStage.Input) -> ZijingStage.Picture? {
        let still = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        let t = still ? 2 : (CACurrentMediaTime() - Self.begun).truncatingRemainder(dividingBy: 3600)
        guard let px = meow_paint(scene, Int32(i.width), Int32(i.height), i.night, Float(t), i.over, i.down, Int32(i.pointer?.x ?? -1), Int32(i.pointer?.y ?? -1)),
              let text = meow_spots(scene) else { return nil }
        let spots = (try? JSONDecoder().decode([ZijingStage.Spot].self, from: Data(bytes: text, count: strlen(text)))) ?? []
        return .init(pixels: Data(bytes: px, count: i.width * i.height * 4), spots: spots, beat: Int(meow_beat(scene)))
    }

    // MARK: Fields

    private func lay(_ spots: [ZijingStage.Spot]) {
        let night = effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
        let ink = night ? NSColor(srgbRed: 0.94, green: 0.91, blue: 0.85, alpha: 1) : NSColor(srgbRed: 0.12, green: 0.11, blue: 0.10, alpha: 1)
        let fields = spots.filter { $0.kind == .field && $0.h >= 14 }
        for (id, f) in inputs where !fields.contains(where: { $0.id == id }) { f.removeFromSuperview(); inputs[id] = nil }
        for s in fields {
            let f = inputs[s.id] ?? {
                let f = Field(string: text?(s.id) ?? "")
                f.identifier = .init(s.id)
                (f.isBordered, f.drawsBackground, f.focusRingType, f.usesSingleLineMode) = (false, false, .none, true)
                f.lineBreakMode = .byTruncatingHead
                f.cell?.isScrollable = true
                f.delegate = self
                stage.addSubview(f)
                inputs[s.id] = f
                return f
            }()
            f.font = Letters.font
            f.textColor = ink
            f.placeholderAttributedString = NSAttributedString(string: s.value, attributes: [.font: Letters.font, .foregroundColor: ink.withAlphaComponent(0.62)])
            f.setAccessibilityLabel(s.name)
            f.frame = NSRect(x: s.x - 2, y: s.y, width: s.w + 2, height: 16)
        }
        if window?.firstResponder === window || window?.firstResponder == nil { window?.makeFirstResponder(stage) }
    }
    override func viewDidChangeEffectiveAppearance() { lay(stage.spots) }

    /// Puts the cursor into a field whose id begins so.
    @discardableResult func write(in id: String) -> Bool {
        guard let f = inputs.first(where: { $0.key.hasPrefix(id) })?.value else { return false }
        window?.makeFirstResponder(f)
        return true
    }
    func controlTextDidChange(_ note: Notification) {
        guard let f = note.object as? NSTextField, let id = f.identifier?.rawValue else { return }
        written?(id, f.stringValue)
    }
    func control(_ control: NSControl, textView: NSTextView, doCommandBy command: Selector) -> Bool {
        guard let id = control.identifier?.rawValue else { return false }
        switch command {
        case #selector(insertNewline): entered?(id)
        case #selector(cancelOperation):
            if id.hasPrefix("find:"), !control.stringValue.isEmpty { control.stringValue = ""; written?(id, "") } else { window?.makeFirstResponder(stage); if !id.hasPrefix("find:") { escaped?() } }
        default: return false
        }
        return true
    }
}

/// A field that also tells what an assistive program has written into it: AppKit only tells of the keyboard.
private final class Field: NSTextField {
    override class var cellClass: AnyClass? { get { Cell.self } set {} }
    private final class Cell: NSTextFieldCell {
        override func setAccessibilityValue(_ value: Any?) {
            super.setAccessibilityValue(value)
            guard let f = controlView as? NSTextField, let s = value as? String ?? (value as? NSAttributedString)?.string else { return }
            f.stringValue = s
            f.delegate?.controlTextDidChange?(Notification(name: NSControl.textDidChangeNotification, object: f))
        }
    }
}

/// 俐方體 11, from the app itself.
@MainActor enum Letters {
    static let font: NSFont = {
        guard let folder = Bundle.main.resourceURL?.appendingPathComponent("Fonts") else { return .systemFont(ofSize: 12) }
        for name in ["pixel_a.ttf", "pixel_b.otf"] { CTFontManagerRegisterFontsForURL(folder.appendingPathComponent(name) as CFURL, .process, nil) }
        let of = CTFontManagerCreateFontDescriptorsFromURL(folder.appendingPathComponent("pixel_a.ttf") as CFURL) as? [NSFontDescriptor]
        return of?.first.flatMap { NSFont(descriptor: $0, size: 12) } ?? .systemFont(ofSize: 12)
    }()
}

/// The icons of programs, cut to sixteen dots a side, each once.
@MainActor final class Icons {
    static let shared = Icons()
    private var done: [String: [UInt32]] = [:]
    private var waiting: Set<String> = []
    private var ears: [ObjectIdentifier: (String, [UInt32]) -> Void] = [:]

    func listen(_ who: AnyObject, _ hear: @escaping (String, [UInt32]) -> Void) {
        ears[ObjectIdentifier(who)] = hear
        for (key, dots) in done { hear(key, dots) }
    }
    func forget(_ who: AnyObject) { ears[ObjectIdentifier(who)] = nil }

    /// Fetches the icons of the files at `paths` that are not here yet, a few at a time, to be known by their keys.
    func want(_ of: [(key: String, path: String)]) {
        let new = of.filter { !$0.path.isEmpty && done[$0.key] == nil && waiting.insert($0.key).inserted }
        guard !new.isEmpty else { return }
        Task {
            for (key, path) in new {
                let dots = Self.cut(NSWorkspace.shared.icon(forFile: path))
                done[key] = dots
                waiting.remove(key)
                for hear in ears.values { hear(key, dots) }
                await Task.yield()
            }
        }
    }

    private static func cut(_ icon: NSImage) -> [UInt32] {
        let n = 16
        var px = [UInt32](repeating: 0, count: n * n)
        px.withUnsafeMutableBytes { bytes in
            guard let c = CGContext(data: bytes.baseAddress, width: n, height: n, bitsPerComponent: 8, bytesPerRow: n * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return }
            c.interpolationQuality = .high
            // the margin the system leaves round an icon is not wanted here
            let r = CGRect(x: 0, y: 0, width: n, height: n).insetBy(dx: -1.6, dy: -1.6)
            var from = CGRect(x: 0, y: 0, width: 64, height: 64)
            if let image = icon.cgImage(forProposedRect: &from, context: nil, hints: nil) { c.draw(image, in: r) }
        }
        // the colour itself, without its share of nothing
        return px.map { p in
            let a = p >> 24
            guard a > 0 else { return 0 }
            let f = { (s: UInt32) in min(255, (p >> s & 255) * 255 / a) << s }
            return a << 24 | f(16) | f(8) | f(0)
        }
    }
}
