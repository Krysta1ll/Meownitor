import AppKit
import Foundation

/// Something that can be cleaned away (`rust/meownitor-core/src/junk.rs`).
public struct JunkItem: Identifiable, Sendable, Equatable, Decodable {
    public var id: String { kind + ":" + path }
    public var title: String
    /// What is shown of it, and all that belongs to it.
    public var path: String, paths: [String]
    /// One of the catalog's kinds.
    public var kind: String
    /// Only to be looked at.
    public var look: Bool
    /// Goes only when the person says so.
    public var ask: Bool
    /// Proposed only when nothing was written in it for so many days.
    public var days: Int
    /// What it means when it is gone.
    public var after: String
    /// The program it belongs to.
    public var owner: String
    /// Under the name of a program that was not found.
    public var left: Bool
    public var size: UInt64 = 0
    /// Seconds since 1970; 0 without any file.
    public var newest = 0.0
    /// What lies in it and stands on the shelves by itself: that is counted there.
    public var within: [String] = []
    /// A program that is at work in it.
    public var busy: String?
    /// It is this simulator: Apple's own tool takes it away, for good.
    public var simulator: String?

    private enum CodingKeys: CodingKey { case title, path, paths, kind, look, ask, days, after, owner, left }

    public init(title: String, path: String, kind: String, look: Bool = false, ask: Bool = false, days: Int = 0, after: String = "", owner: String = "", left: Bool = false) {
        (self.title, self.path, paths, self.kind, self.look, self.ask, self.days, self.after, self.owner, self.left) = (title, path, [path], kind, look, ask, days, after, owner, left)
    }

    public func age(at now: Double) -> Int { newest > 0 ? max(0, Int((now - newest) / 86_400)) : 0 }
    public var canGo: Bool { !look && busy == nil }
    /// Whether it is ticked without being asked for: it comes back by itself, and nobody is at it.
    public func isProposed(at now: Double) -> Bool { canGo && !ask && (days == 0 || newest == 0 || age(at: now) >= days) }
}

/// What went into the trash in one go, and where each thing lies there.
public struct Batch: Codable, Sendable, Equatable {
    public struct Gone: Codable, Sendable, Equatable {
        public var from: String, now: String, size: UInt64
        /// The file itself: by its name alone it could be another by now.
        public var file: UInt64
    }
    public var at: Double
    public var gone: [Gone] = []
    public var size: UInt64 { gone.reduce(0) { $0 + $1.size } }
    public init(at: Double) { self.at = at }
}

/// Finds, throws out, puts back and forgets. Everything goes to the trash first; for good goes only what lies there and was put
/// there from here.
public enum Junk {
    // MARK: Finding

    public static func find() async throws -> [JunkItem] {
        let apps = await AppUninstallerScanner.listInstalledApps().map { RustCoreBridge.Installed(id: $0.bundleIdentifier ?? "", name: $0.name, also: $0.also) }
        let all = try RustCoreBridge.findJunk(apps + running(besides: Set(apps.map(\.id))))
        let simulators = simulators()
        return parted(all.compactMap { i in
            guard i.left else { return !simulators.isEmpty && i.path.hasSuffix("/CoreSimulator/Devices") ? nil : i }
            // a program may lie where nobody looked: the system knows
            return isKnown(i.owner) ? nil : i
        } + simulators)
    }

    /// Nothing is counted twice: what lies in another thing belongs to itself.
    static func parted(_ all: [JunkItem]) -> [JunkItem] {
        let paths = all.flatMap(\.paths)
        return all.map { item in
            var i = item
            i.within = paths.filter { p in !i.paths.contains(p) && i.paths.contains { p.hasPrefix($0 + "/") } }
            return i
        }
    }

    private static func running(besides known: Set<String>) -> [RustCoreBridge.Installed] {
        NSWorkspace.shared.runningApplications.compactMap { a in
            guard let id = a.bundleIdentifier, !known.contains(id) else { return nil }
            return .init(id: id, name: a.localizedName ?? id, also: [])
        }
    }

    /// `com.maker.Program.helper` is known by `com.maker.Program` too.
    static func isKnown(_ id: String) -> Bool {
        var parts = id.split(separator: ".")
        while parts.count >= 2 {
            if NSWorkspace.shared.urlForApplication(withBundleIdentifier: parts.joined(separator: ".")) != nil { return true }
            parts.removeLast()
        }
        return false
    }

    /// Weighs it, and gives nil where it is not worth being shown.
    public static func weighed(_ item: JunkItem, now: Double = Date().timeIntervalSince1970) -> JunkItem? {
        var i = item
        let m = RustCoreBridge.measure(i.paths, except: i.within)
        (i.size, i.newest) = (m.bytes, i.simulator == nil ? m.newest : i.newest)
        guard i.size >= least(i.kind) else { return nil }
        // somebody may just have taken the program away to bring it back
        if i.left, i.age(at: now) < 60 { return nil }
        return i
    }
    /// What is smaller is not worth a sack.
    static func least(_ kind: String) -> UInt64 { ["log", "install", "left"].contains(kind) ? 1 << 20 : 10 << 20 }

    /// Says for each who is at work in it: the program it belongs to, or whoever has a file of it open.
    public static func asked(_ items: [JunkItem]) -> [JunkItem] {
        let apps = NSWorkspace.shared.runningApplications.compactMap { a in a.bundleIdentifier.map { ($0.lowercased(), a.localizedName ?? $0) } }
        // whether the person has their pictures open does not matter: nothing goes there
        let paths = items.flatMap { $0.look ? [] : $0.paths }
        let held = (try? RustCoreBridge.holders(paths)) ?? []
        var at = 0
        return items.map { item in
            var i = item
            if i.look { return i }
            defer { at += i.paths.count }
            let owner = i.owner.lowercased()
            i.busy = apps.first { !owner.isEmpty && ($0.0 == owner || $0.0.hasPrefix(owner + ".")) }?.1 ?? (at..<at + i.paths.count).lazy.compactMap { held.indices.contains($0) ? held[$0] : nil }.first
            return i
        }
    }

    // MARK: Simulators

    static func simulators(in folder: String = NSHomeDirectory() + "/Library/Developer/CoreSimulator/Devices") -> [JunkItem] {
        guard FileManager.default.isExecutableFile(atPath: "/usr/bin/xcrun") else { return [] }
        return ((try? FileManager.default.contentsOfDirectory(atPath: folder)) ?? []).sorted().compactMap { id in
            guard UUID(uuidString: id) != nil, let data = FileManager.default.contents(atPath: "\(folder)/\(id)/device.plist"),
                  let d = try? PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any], d["isDeleted"] as? Bool != true, let name = d["name"] as? String else { return nil }
            // com.apple.CoreSimulator.SimRuntime.iOS-27-2
            let system = (d["runtime"] as? String ?? "").split(separator: ".").last.map { s in let p = s.split(separator: "-"); return "\(p.first ?? "") \(p.dropFirst().prefix { Int($0) != nil }.joined(separator: "."))" } ?? ""
            var i = JunkItem(title: "\(name) \(system)", path: "\(folder)/\(id)", kind: "sim", ask: true, after: "Mac 裡假裝成 iPhone 或 iPad 的測試機，做 App 時用。裡面的 App 和資料一起刪掉，不能放回去")
            (i.simulator, i.newest) = (id, (d["lastUsedAt"] as? Date ?? d["lastBootedAt"] as? Date)?.timeIntervalSince1970 ?? 0)
            // 1 is shut down
            if d["state"] as? Int ?? 1 != 1 { i.busy = "模擬器" }
            return i
        }
    }

    private static func delete(simulator id: String) -> String? {
        let p = Process(), pipe = Pipe()
        (p.executableURL, p.arguments, p.standardError, p.standardOutput) = (URL(fileURLWithPath: "/usr/bin/xcrun"), ["simctl", "delete", id], pipe, FileHandle.nullDevice)
        do { try p.run() } catch { return error.localizedDescription }
        let said = pipe.fileHandleForReading.readDataToEndOfFile()
        p.waitUntilExit()
        return p.terminationStatus == 0 ? nil : String(decoding: said, as: UTF8.self).split(separator: "\n").first.map(String.init) ?? "simctl \(p.terminationStatus)"
    }

    // MARK: Throwing out

    public struct Outcome: Sendable {
        public var batch: Batch
        /// What went altogether, and how much of it for good at once.
        public var out: Set<String> = [], forGood: UInt64 = 0
        public var stayed: [(title: String, why: String)] = []
    }

    /// Looks once more who is at it and whether it may go, then moves it to the trash, one thing after the other. `kept` hears of
    /// every step, so that nothing is lost if it ends halfway.
    public static func throwOut(_ items: [JunkItem], home: String = NSHomeDirectory(), kept: (Batch) -> Void, step: (Int) -> Void = { _ in }) -> Outcome {
        var o = Outcome(batch: Batch(at: Date().timeIntervalSince1970))
        for (n, i) in asked(items).enumerated() {
            step(n)
            if i.look { o.stayed.append((i.title, "這要你自己決定")); continue }
            if let who = i.busy { o.stayed.append((i.title, "\(who) 正在用")); continue }
            if let id = i.simulator {
                if let why = delete(simulator: id) { o.stayed.append((i.title, why)) } else { o.out.insert(i.id); o.forGood += i.size }
                continue
            }
            let refused = (try? RustCoreBridge.refusals(i.paths, home: home)) ?? i.paths.map { _ in "檢查不了" }
            var why: String?, first = true
            for (path, no) in zip(i.paths, refused) {
                if let no { why = why ?? no; continue }
                do {
                    var now: NSURL?
                    try FileManager.default.trashItem(at: URL(fileURLWithPath: path), resultingItemURL: &now)
                    guard let p = now?.path else { continue }
                    o.batch.gone.append(.init(from: path, now: p, size: first ? i.size : 0, file: file(p) ?? 0))
                    first = false
                    kept(o.batch)
                } catch { why = why ?? error.localizedDescription }
            }
            if first { o.stayed.append((i.title, why ?? "已經不在了")) } else { o.out.insert(i.id) }
        }
        return o
    }

    private static func file(_ path: String) -> UInt64? { (try? FileManager.default.attributesOfItem(atPath: path)[.systemFileNumber] as? UInt64) ?? nil }

    /// Whether it still lies in a trash and is what was put there.
    static func isThere(_ g: Batch.Gone) -> Bool {
        let parts = URL(fileURLWithPath: g.now).standardizedFileURL.pathComponents
        return (parts.contains(".Trash") || parts.contains(".Trashes")) && g.file != 0 && file(g.now) == g.file
    }

    /// Gives back what could not be put back: where something new stands by now, that stays.
    public static func putBack(_ b: Batch) -> Batch {
        var rest = b
        rest.gone = b.gone.filter { g in
            guard isThere(g) else { return false }
            guard !FileManager.default.fileExists(atPath: g.from) else { return true }
            do {
                try FileManager.default.createDirectory(atPath: (g.from as NSString).deletingLastPathComponent, withIntermediateDirectories: true)
                try FileManager.default.moveItem(atPath: g.now, toPath: g.from)
                return false
            } catch { return true }
        }
        return rest
    }

    /// Takes it out of the trash for good. Gives back what is still there.
    public static func forget(_ b: Batch) -> Batch {
        var rest = b
        rest.gone = b.gone.filter { g in isThere(g) && (try? FileManager.default.removeItem(atPath: g.now)) == nil }
        return rest
    }

    // MARK: What is kept of it

    /// What still lies in the trash from here, the latest last, and how much has gone for good so far.
    public struct Ledger: Codable, Sendable, Equatable {
        public var batches: [Batch] = [], freed: UInt64 = 0
        public init() {}
        public var size: UInt64 { batches.reduce(0) { $0 + $1.size } }

        /// Without what the person has emptied from the trash themself, or put back in Finder.
        public func pruned() -> Ledger {
            var l = self
            l.batches = batches.compactMap { b in
                var left = b
                left.gone = b.gone.filter(Junk.isThere)
                return left.gone.isEmpty ? nil : left
            }
            return l
        }
    }
    private static var ledgerPath: String { RustCoreBridge.defaultDataDir + "/cleaned.json" }
    public static func ledger() -> Ledger { (FileManager.default.contents(atPath: ledgerPath).flatMap { try? JSONDecoder().decode(Ledger.self, from: $0) } ?? Ledger()).pruned() }
    public static func write(_ l: Ledger) throws {
        try FileManager.default.createDirectory(atPath: RustCoreBridge.defaultDataDir, withIntermediateDirectories: true)
        try JSONEncoder().encode(l).write(to: URL(fileURLWithPath: ledgerPath), options: .atomic)
    }
}
