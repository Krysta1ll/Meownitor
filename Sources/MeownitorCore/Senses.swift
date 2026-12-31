import CMeownitor
import CoreWLAN
import Foundation
import Network

// MARK: What the chip uses

/// What the parts of the chip have used, as the system counts it. There is no public way to it, so it is looked up when the app
/// runs. Which parts are counted differs: since macOS 27 the processor's stand at nought for a program without rights of its own.
private final class EnergyBook {
    private typealias Text = @convention(c) (CFDictionary) -> Unmanaged<CFString>?
    private let subscription: AnyObject, channels: CFMutableDictionary
    private let samples: @convention(c) (AnyObject, CFMutableDictionary, CFTypeRef?) -> Unmanaged<CFDictionary>?
    private let difference: @convention(c) (CFDictionary, CFDictionary, CFTypeRef?) -> Unmanaged<CFDictionary>?
    private let number: @convention(c) (CFDictionary, Int32) -> Int64
    private let name: Text, unit: Text
    private var before: (book: CFDictionary, at: TimeInterval)?

    init?() {
        guard let lib = dlopen("/usr/lib/libIOReport.dylib", RTLD_NOW) else { return nil }
        func find<T>(_ name: String) -> T? { dlsym(lib, "IOReport" + name).map { unsafeBitCast($0, to: T.self) } }
        guard let group: @convention(c) (CFString, CFString?, UInt64, UInt64, UInt64) -> Unmanaged<CFMutableDictionary>? = find("CopyChannelsInGroup"),
              let subscribe: @convention(c) (UnsafeRawPointer?, CFMutableDictionary, UnsafeMutablePointer<Unmanaged<CFMutableDictionary>?>, UInt64, CFTypeRef?) -> Unmanaged<AnyObject>? = find("CreateSubscription"),
              let samples: @convention(c) (AnyObject, CFMutableDictionary, CFTypeRef?) -> Unmanaged<CFDictionary>? = find("CreateSamples"),
              let difference: @convention(c) (CFDictionary, CFDictionary, CFTypeRef?) -> Unmanaged<CFDictionary>? = find("CreateSamplesDelta"),
              let number: @convention(c) (CFDictionary, Int32) -> Int64 = find("SimpleGetIntegerValue"), let name: Text = find("ChannelGetChannelName"), let unit: Text = find("ChannelGetUnitLabel"),
              let all = group("Energy Model" as CFString, nil, 0, 0, 0)?.takeRetainedValue() else { return nil }
        // three of some hundred, or every look would cost more than it tells
        let few = NSMutableDictionary(dictionary: all as NSDictionary)
        few["IOReportChannels"] = NSMutableArray(array: ((few["IOReportChannels"] as? [NSDictionary]) ?? []).filter { Self.parts[(name($0)?.takeUnretainedValue() as String?) ?? ""] != nil })
        var given: Unmanaged<CFMutableDictionary>?
        guard let s = subscribe(nil, few, &given, 0, nil)?.takeRetainedValue(), let channels = given?.takeUnretainedValue() else { return nil }
        (subscription, self.channels, self.samples, self.difference, self.number, self.name, self.unit) = (s, channels, samples, difference, number, name, unit)
    }

    private static let parts = ["CPU Energy": "cpu", "GPU Energy": "gpu", "ANE Energy": "ane"]
    private static let joules = ["mJ": 1e-3, "uJ": 1e-6, "nJ": 1e-9]

    /// Watts since the last look, by part. What is not counted is missing.
    func read(at now: TimeInterval) -> [String: Double] {
        guard let book = samples(subscription, channels, nil)?.takeRetainedValue() else { return [:] }
        defer { before = (book, now) }
        guard let before, now - before.at > 0.5, let gone = difference(before.book, book, nil)?.takeRetainedValue() as NSDictionary? else { return [:] }
        var out: [String: Double] = [:]
        for c in gone["IOReportChannels"] as? [NSDictionary] ?? [] {
            guard let part = Self.parts[(name(c)?.takeUnretainedValue() as String?) ?? ""], let step = Self.joules[((unit(c)?.takeUnretainedValue() as String?) ?? "").trimmingCharacters(in: .whitespaces)] else { continue }
            let used = Double(number(c, 0)) * step / (now - before.at)
            if used > 0 { out[part, default: 0] += used }
        }
        return out
    }
}

public final class ChipPowerSource: Source {
    public let every = 0.0
    private let book = EnergyBook()
    /// Parts that have shown once that they are counted: from then on, nothing used is nought and not unknown.
    private var counted: Set<String> = []
    public init() {}

    public func read(at now: TimeInterval) -> [Taken] {
        let parts = book?.read(at: now) ?? [:]
        counted.formUnion(parts.keys)
        func used(_ part: String) -> Double? { counted.contains(part) ? parts[part] ?? 0 : nil }
        // the power that turns to heat under the cooler: measured against a known load it follows the chip as a whole
        let sensed = Double(smc_number("PHPC"))
        let whole = sensed.isFinite && sensed > 0 && sensed < 1000 ? sensed : used("cpu").map { $0 + (used("gpu") ?? 0) + (used("ane") ?? 0) }
        var out: [Taken] = []
        if let whole {
            var r = Reading(whole)
            r.more = [("處理器", used("cpu")), ("顯示晶片", used("gpu"))].compactMap { n, v in v.map { Fact(n, ($0 * 10).rounded() / 10, unit: "W") } }
            out.append((Measure("power.chip", "晶片用電", unit: "W", ink: "red"), r))
        }
        if let v = used("cpu") { out.append((Measure("power.cpu", "處理器用電", unit: "W", ink: "red", shown: false), Reading(v))) }
        if let v = used("gpu") { out.append((Measure("power.gpu", "顯示晶片用電", unit: "W", ink: "green", shown: false), Reading(v))) }
        return out
    }
}

// MARK: Wi-Fi

public final class WifiSource: Source {
    public let every = 5.0
    public init() {}

    /// What the strength comes to, for somebody who does not think in dBm.
    static func word(_ dBm: Int) -> String { dBm >= -60 ? "很強" : dBm >= -70 ? "夠用" : dBm >= -80 ? "偏弱" : "很弱" }

    public func read(at now: TimeInterval) -> [Taken] {
        // nought is how it says that it is connected to nothing
        guard let i = CWWiFiClient.shared().interface(), i.powerOn(), i.rssiValue() != 0 else { return [] }
        var r = Reading(Double(i.rssiValue()))
        r.note = Self.word(i.rssiValue())
        r.more = [Fact("連線", i.transmitRate().rounded(), unit: "Mbps")] + (i.wlanChannel().map { c in
            [Fact("頻道", said: "\(c.channelNumber)"), Fact("", said: [.band2GHz: "2.4 GHz", .band5GHz: "5 GHz", .band6GHz: "6 GHz"][c.channelBand] ?? "")]
        } ?? [])
        return [(Measure("wifi.signal", "Wi-Fi 訊號", unit: "dBm", least: -90, most: -30, every: every), r),
                (Measure("wifi.rate", "Wi-Fi 速度", unit: "Mbps", every: every, shown: false), Reading(i.transmitRate()))]
    }
}

// MARK: How far the net is

/// When the net was gone today.
public struct Outages: Codable, Equatable, Sendable {
    public var day = "", count = 0
    /// Of the last one: when it began, and how long it was, as far as it is over.
    public var began = 0.0, lasted: Double?
    private var missed = 0, first = 0.0, heard = 0.0
    public init() {}

    public var isOut: Bool { count > 0 && lasted == nil }

    /// An answer that came or did not. One alone that did not is no outage yet, and while the Mac sleeps nobody asks.
    public mutating func hear(_ answered: Bool, at now: Double, day: String) {
        if now - heard > 120 { missed = 0; if isOut { lasted = max(0, heard - began) } }
        heard = now
        if day != self.day { (self.day, count) = (day, isOut ? 1 : 0) }
        if answered {
            if isOut { lasted = now - began }
            missed = 0
        } else {
            missed += 1
            if missed == 1 { first = now }
            if missed == 2, !isOut { (count, began, lasted) = (count + 1, first, nil) }
        }
    }
}

/// How long the way to the net and back takes. It greets the address with which every Mac finds out whether it is online, and sends
/// nothing; only while somebody has the figure on show.
public final class DelaySource: ChosenSource {
    public static let id = "net.delay"
    public let every = 10.0
    public var chosen: Set<String> = []
    private struct Heard { var delay: Double?; var out = Outages(); var asking = false; var known = false }
    private let heard: Locked<Heard>
    private static let key = "Meownitor.Outages.v1"
    private static let patience = 4.0

    public init() {
        heard = Locked(Heard(out: UserDefaults.standard.data(forKey: Self.key).flatMap { try? JSONDecoder().decode(Outages.self, from: $0) } ?? Outages()))
    }

    public func read(at now: TimeInterval) -> [Taken] {
        let m = Measure(Self.id, "網路延遲", unit: "ms", ink: "gold", every: every)
        guard chosen.contains(Self.id) else { return [(m, Reading())] }
        let begin = heard.with { h in defer { h.asking = true }; return !h.asking }
        if begin { greet() }
        let h = heard.with { $0 }
        var r = Reading(h.delay)
        guard h.known else { return [(m, r)] }
        r.note = h.out.isOut ? "斷線" : h.out.count > 0 ? "今天斷線 \(h.out.count) 次" : "今天沒斷過"
        if h.out.count > 0 {
            let at = Date(timeIntervalSince1970: h.out.began).formatted(date: .omitted, time: .shortened)
            r.more = [Fact(h.out.isOut ? "從" : "上次", said: at)] + (h.out.lasted.map { [Fact("共", max(1, ($0 / 60).rounded()), unit: "minutes")] } ?? [])
        }
        return [(m, r)]
    }

    private func greet() {
        let line = NWConnection(host: "captive.apple.com", port: 80, using: .tcp), heard = self.heard
        let queue = DispatchQueue(label: "meownitor.delay")
        let done: @Sendable (Double?) -> Void = { delay in
            // only the first word counts: letting go of the line speaks as well
            guard line.stateUpdateHandler != nil else { return }
            line.stateUpdateHandler = nil
            line.cancel()
            let now = Date().timeIntervalSince1970
            let out = heard.with { h in
                h.delay = delay
                h.out.hear(delay != nil, at: now, day: dayName(now))
                (h.asking, h.known) = (false, true)
                return h.out
            }
            if let data = try? JSONEncoder().encode(out) { UserDefaults.standard.set(data, forKey: Self.key) }
        }
        line.stateUpdateHandler = { state in
            switch state {
            case .ready:
                // the handshake alone, without the look into the address book
                line.requestEstablishmentReport(queue: queue) { report in done(report?.handshakes.last.map { $0.handshakeRTT * 1000 }) }
            case .failed: done(nil)
            default: break
            }
        }
        line.start(queue: queue)
        queue.asyncAfter(deadline: .now() + Self.patience) { done(nil) }
    }
}

/// A value more than one queue comes to.
final class Locked<T>: @unchecked Sendable {
    private var value: T
    private let lock = NSLock()
    init(_ value: T) { self.value = value }
    func with<R>(_ body: (inout T) -> R) -> R { lock.withLock { body(&value) } }
}
