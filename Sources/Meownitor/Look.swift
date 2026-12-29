import AppKit

/// By day, by night, or as the system goes.
@MainActor @Observable final class Look {
    static let shared = Look()
    enum Way: String, CaseIterable { case system, light, dark
        var name: String { switch self { case .system: "跟著系統"; case .light: "白天"; case .dark: "晚上" } }
        var appearance: NSAppearance? { switch self { case .system: nil; case .light: NSAppearance(named: .aqua); case .dark: NSAppearance(named: .darkAqua) } }
    }
    private static let key = "Meownitor.ZjAppearance.v2"
    var way: Way { didSet { UserDefaults.standard.set(way.rawValue, forKey: Self.key); NSApp.appearance = way.appearance } }
    private init() { way = UserDefaults.standard.string(forKey: Self.key).flatMap(Way.init) ?? .system }
}
