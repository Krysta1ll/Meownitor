import Foundation

/// A measure of the person's own: a command, a file or an address that gives a number, read now and then. None is there until they
/// have written it themselves.
public struct OwnMeasure: Codable, Equatable, Identifiable, Sendable {
    public enum Kind: String, Codable, CaseIterable, Sendable {
        case command, file, address
        public var name: String { switch self { case .command: "指令"; case .file: "檔案"; case .address: "網址" } }
    }
    public var id: String
    public var name: String
    public var unit: String
    public var kind: Kind
    public var from: String
    public var every: Double
    /// Seconds after which it is given up.
    public var wait: Double
    public var most: Double?

    public init(id: String = UUID().uuidString, name: String = "", unit: String = "", kind: Kind = .command, from: String = "", every: Double = 60, wait: Double = 5, most: Double? = nil) {
        (self.id, self.name, self.unit, self.kind, self.from, self.every, self.wait, self.most) = (id, name, unit, kind, from, every, wait, most)
    }

    public enum Fault: LocalizedError, Equatable {
        case late(Double), failed(Int32), noNumber, address, answer(Int)
        public var errorDescription: String? {
            switch self {
            case .late(let s): "等了 \(Int(s)) 秒沒有回答"
            case .failed(let c): "指令沒有成功（\(c)）"
            case .noNumber: "裡面沒有數字"
            case .address: "網址要用 http 或 https"
            case .answer(let c): "對方回了 \(c)"
            }
        }
    }

    /// Its readings: one, or several if a list of `{"name", "value", "unit"}` comes back.
    public func read() async throws -> [Taken] {
        let data: Data
        switch kind {
        case .command: data = try await Self.run(from, within: wait)
        case .file:
            let path = PathAutocompleteEngine.normalizePath(from)
            data = try await Task.detached { try Data(contentsOf: URL(fileURLWithPath: path)) }.value
        case .address:
            guard let url = URL(string: from), ["http", "https"].contains(url.scheme) else { throw Fault.address }
            var ask = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: wait)
            ask.setValue("application/json, text/plain", forHTTPHeaderField: "Accept")
            let (body, answer) = try await URLSession.shared.data(for: ask)
            if let code = (answer as? HTTPURLResponse)?.statusCode, !(200..<300).contains(code) { throw Fault.answer(code) }
            data = body
        }
        return try taken(from: data)
    }

    /// Reads a plain number, `{"value": 1}`, or a list of such.
    public func taken(from data: Data) throws -> [Taken] {
        struct One: Decodable { var name: String? = nil, unit: String? = nil, value: Double, note: String? = nil, most: Double? = nil }
        let json = JSONDecoder()
        let all: [One]
        if let list = try? json.decode([One].self, from: data) { all = list }
        else if let one = try? json.decode(One.self, from: data) { all = [one] }
        else {
            // the first number of a text, as `wc` or `cat` give it
            let text = String(decoding: data.prefix(4096), as: UTF8.self)
            guard let word = text.split(whereSeparator: { $0.isWhitespace || $0 == "," || $0 == "%" }).first(where: { Double($0) != nil }), let v = Double(word), v.isFinite else { throw Fault.noNumber }
            all = [One(value: v)]
        }
        guard !all.isEmpty else { throw Fault.noNumber }
        return all.enumerated().map { i, one in
            let several = all.count > 1
            var m = Measure("own.\(id)" + (several ? ".\(one.name ?? String(i))" : ""), several ? "\(name) \(one.name ?? String(i + 1))" : name, unit: one.unit ?? unit, most: one.most ?? most, every: every)
            if one.value < 0 { m.least = nil }
            var r = Reading(one.value)
            r.note = one.note ?? ""
            return (m, r)
        }
    }

    /// Runs what the person has written in their shell. What takes too long is ended, and what says too much is cut off.
    static func run(_ command: String, within wait: Double) async throws -> Data {
        try await withCheckedThrowingContinuation { go in
            DispatchQueue.global(qos: .utility).async { go.resume(with: Result { try runNow(command, within: wait) }) }
        }
    }

    private static func runNow(_ command: String, within wait: Double) throws -> Data {
        let p = Process(), out = Pipe()
        p.executableURL = URL(fileURLWithPath: "/bin/zsh")
        p.arguments = ["-c", command]
        p.standardOutput = out
        p.standardError = FileHandle.nullDevice
        p.standardInput = FileHandle.nullDevice
        let done = DispatchSemaphore(value: 0), read = DispatchSemaphore(value: 0)
        p.terminationHandler = { _ in done.signal() }
        try p.run()
        nonisolated(unsafe) var data = Data()
        let pipe = out.fileHandleForReading
        DispatchQueue.global(qos: .utility).async {
            while let more = try? pipe.read(upToCount: 16_384), !more.isEmpty { if data.count < 65_536 { data.append(more) } }
            read.signal()
        }
        guard done.wait(timeout: .now() + wait) == .success else {
            p.terminate()
            if done.wait(timeout: .now() + 1) != .success { kill(p.processIdentifier, SIGKILL) }
            throw Fault.late(wait)
        }
        guard p.terminationStatus == 0 else { throw Fault.failed(p.terminationStatus) }
        guard read.wait(timeout: .now() + 1) == .success else { throw Fault.late(wait) }
        return data
    }
}
