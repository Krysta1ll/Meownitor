import CMeownitor
import Foundation

/// What can take the icons of programs off the menu bar. The real one is private to Apple; the tests have a stand-in.
@MainActor public protocol BarCloth {
    var exists: Bool { get }
    /// Shows only `allowed` from now on, until what is given back is dropped.
    func hang(allowing allowed: [String], _ answer: @escaping @MainActor (Result<AnyObject, Curtain.Refused>) -> Void)
    func drop(_ held: AnyObject)
}

/// Keeps chosen icons off the menu bar while it is on. It changes no setting anywhere: what it holds is held by this process alone, so
/// when that quits, crashes or is thrown away the system puts every icon back.
@MainActor public final class Curtain {
    public struct Refused: Error, Equatable { public var why: String; public init(_ why: String) { self.why = why } }
    /// A running program: its own identifier, and that of the program it is a part of.
    public struct Running: Hashable { public var id: String, of: String; public init(_ id: String, of: String? = nil) { (self.id, self.of) = (id, of ?? id) } }

    private let cloth: any BarCloth
    private let me: String
    private var held: AnyObject?
    private var hung: Set<String>?
    /// Counts what has been asked for: an answer to an older question is dropped at once.
    private var asked = 0
    private var wanted: (tucked: Set<String>, running: Set<Running>) = ([], [])
    private var lifted = false
    /// Why the system would not; then nothing more is tried until it is switched on anew.
    public private(set) var refused: Refused?
    public var changed: (() -> Void)?
    public var isDrawn: Bool { held != nil }
    public var exists: Bool { cloth.exists }

    public init(_ cloth: any BarCloth = PrivateCloth(), me: String) { (self.cloth, self.me) = (cloth, me) }

    /// Keeps the icons of `tucked` away among the programs that run. Nothing tucked: nothing is held.
    public func draw(tucked: Set<String>, running: Set<Running>) {
        wanted = (tucked, running)
        guard refused == nil, !lifted else { return }
        guard !tucked.isEmpty else { return release() }
        let allowed = Set(running.filter { !tucked.contains($0.id) && !tucked.contains($0.of) }.map(\.id)).union([me])
        guard allowed != hung else { return }
        hung = allowed
        asked += 1
        let mine = asked
        cloth.hang(allowing: allowed.sorted()) { [weak self] answer in
            guard let self else { if case .success(let new) = answer { self?.cloth.drop(new) }; return }
            switch answer {
            case .success(let new):
                guard mine == asked else { return cloth.drop(new) }
                // the new one hangs before the old one goes, so that nothing flashes up
                let old = held
                held = new
                if let old { cloth.drop(old) }
            case .failure(let why):
                guard mine == asked else { return }
                release()
                refused = why
            }
            changed?()
        }
    }

    /// Shows everything for a moment, as for a click on the clock, which the system does not take while icons are kept away.
    public func lift() { lifted = true; release() }
    public func lower() { lifted = false; draw(tucked: wanted.tucked, running: wanted.running) }

    /// Puts everything back. Also what makes a new try possible after a refusal.
    public func end() { (refused, lifted, wanted) = (nil, false, ([], [])); release() }

    private func release() {
        asked += 1
        hung = nil
        if let held { cloth.drop(held) }
        held = nil
        changed?()
    }
}

@MainActor public struct PrivateCloth: BarCloth {
    nonisolated public init() {}
    public var exists: Bool { bar_curtain_exists() }
    public func hang(allowing allowed: [String], _ answer: @escaping @MainActor (Result<AnyObject, Curtain.Refused>) -> Void) {
        bar_curtain_hang(allowed) { held, why in
            nonisolated(unsafe) let held = held as AnyObject?
            MainActor.assumeIsolated { answer(held.map { .success($0) } ?? .failure(.init(why ?? ""))) }
        }
    }
    public func drop(_ held: AnyObject) { bar_curtain_drop(held) }
}
