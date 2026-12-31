import Darwin
import Foundation
import IOKit
import IOKit.ps

/// This machine, whatever it has: asks every source when its time has come and keeps the last readings of the others.
public actor Machine {
    private var sources: [(source: any Source, at: TimeInterval, last: [Taken])]
    private let programs = ProgramSource()

    public init(_ sources: [any Source]? = nil) {
        let warmth = WarmthSource()
        self.sources = (sources ?? [ProcessorSource(), GraphicsSource(), MemorySource(), NetworkSource(), DiskSource(), DiskTrafficSource(), BatterySource(warmth: warmth), warmth, HeatSource(), ChipPowerSource(), WifiSource(), DelaySource()]).map { ($0, -.infinity, []) }
    }

    /// `needed` are the measures somebody waits for while no window is open; the others are then only read often enough for their charts.
    /// Nil: somebody looks, and all of them are needed.
    public func read(programs wanted: Bool, needed: Set<String>? = nil, chosen: Set<String> = [], at now: TimeInterval) -> [Taken] {
        for i in sources.indices {
            let s = sources[i]
            let rest = needed.map { n in max(s.source.every * 2.5, s.last.contains { n.contains($0.measure.id) } ? 0 : Self.seldom) } ?? s.source.every
            guard now - s.at >= rest - 0.5 else { continue }
            (s.source as? any ChosenSource)?.chosen = chosen
            sources[i].last = sources[i].source.read(at: now)
            sources[i].at = now
        }
        var all = sources.flatMap(\.last)
        // after the whole processor come the programs, then its cores
        if wanted { all.insert(contentsOf: programs.read(at: now), at: min(1, all.count)) }
        return all
    }

    /// Both this and the 2.5 above are shorter than what a chart takes for a gap.
    private static let seldom = 6.0

    /// The program list of the last reading, for the place that shows all of it.
    public func list() -> [ProcessEntry] { programs.last }
}

private func sysctl<T: BitwiseCopyable>(_ name: String, as zero: T) -> T? {
    var v = zero, size = MemoryLayout<T>.size
    return sysctlbyname(name, &v, &size, nil, 0) == 0 && size == MemoryLayout<T>.size ? v : nil
}

public func sysctlText(_ name: String) -> String? {
    var size = 0
    guard sysctlbyname(name, nil, &size, nil, 0) == 0, size > 1 else { return nil }
    var bytes = [UInt8](repeating: 0, count: size)
    guard sysctlbyname(name, &bytes, &size, nil, 0) == 0 else { return nil }
    return String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
}

/// Every service of a class, with its properties.
private func services(_ kind: String, _ body: (io_registry_entry_t) -> Void) {
    var all: io_iterator_t = 0
    guard IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching(kind), &all) == KERN_SUCCESS else { return }
    defer { IOObjectRelease(all) }
    while case let s = IOIteratorNext(all), s != 0 { body(s); IOObjectRelease(s) }
}

private func property(_ of: io_registry_entry_t, _ key: String) -> Any? {
    IORegistryEntryCreateCFProperty(of, key as CFString, kCFAllocatorDefault, 0)?.takeRetainedValue()
}

/// The day by the clock on the wall. ISO dates count in Greenwich unless they are told where they are.
func dayName(_ at: TimeInterval, _ zone: TimeZone = .current) -> String {
    Date(timeIntervalSince1970: at).formatted(Date.ISO8601FormatStyle(timeZone: zone).year().month().day())
}

// MARK: Processor

public final class ProcessorSource: Source {
    public let every = 0.0
    private var before: [[UInt32]] = []
    private lazy var groups = Self.kinds()

    public init() {}

    public func read(at now: TimeInterval) -> [Taken] {
        var count: natural_t = 0, info: processor_info_array_t?, size: mach_msg_type_number_t = 0
        guard host_processor_info(mach_host_self(), PROCESSOR_CPU_LOAD_INFO, &count, &info, &size) == KERN_SUCCESS, let info else { return [] }
        defer { vm_deallocate(mach_task_self_, vm_address_t(bitPattern: info), vm_size_t(Int(size) * MemoryLayout<integer_t>.stride)) }
        let states = Int(CPU_STATE_MAX)
        let ticks = (0..<Int(count)).map { i in (0..<states).map { UInt32(bitPattern: info[i * states + $0]) } }
        defer { before = ticks }
        var cores = Reading(), all = Reading()
        cores.groups = groups.reduce(0) { $0 + Int($1.value) } == ticks.count ? groups : []
        cores.note = "\(ticks.count) 個"
        if before.count == ticks.count {
            var sum = [Double](repeating: 0, count: states)
            cores.values = zip(ticks, before).map { now, then in
                let d = zip(now, then).map { Double($0 &- $1) }
                for i in d.indices { sum[i] += d[i] }
                let whole = d.reduce(0, +)
                return whole > 0 ? (1 - d[Int(CPU_STATE_IDLE)] / whole) * 100 : 0
            }
            let whole = max(1, sum.reduce(0, +))
            let system = sum[Int(CPU_STATE_SYSTEM)] / whole * 100, busy = (1 - sum[Int(CPU_STATE_IDLE)] / whole) * 100
            all.value = busy
            var load = [Double](repeating: 0, count: 3)
            getloadavg(&load, 3)
            all.note = String(format: "程式 %.0f%%  系統 %.0f%%  負載 %.1f", busy - system, system, load[0])
        } else {
            cores.values = ticks.map { _ in 0 }
        }
        return [(Measure("cpu", "處理器", unit: "percent", most: 100, wide: 2, high: 2), all),
                (Measure("cores", "核心", unit: "percent", shape: .columns, most: 100, wide: ticks.count > 24 ? 2 : 1), cores)]
    }

    /// How many cores of which kind, in the order the system counts them. The device tree marks each core's cluster by a letter; the
    /// names come from the system, its fastest kind first.
    private static func kinds() -> [Fact] {
        let levels = Int(sysctl("hw.nperflevels", as: Int32(0)) ?? 0)
        guard levels > 1 else { return [] }
        var at: [(Int32, String)] = []
        let cpus = IORegistryEntryFromPath(kIOMainPortDefault, "IODeviceTree:/cpus")
        guard cpus != 0 else { return [] }
        defer { IOObjectRelease(cpus) }
        var all: io_iterator_t = 0
        guard IORegistryEntryGetChildIterator(cpus, "IODeviceTree", &all) == KERN_SUCCESS else { return [] }
        defer { IOObjectRelease(all) }
        while case let c = IOIteratorNext(all), c != 0 {
            if let id = property(c, "cpu-id") as? Data, id.count >= 4, let kind = property(c, "cluster-type") as? Data {
                at.append((id.withUnsafeBytes { $0.loadUnaligned(as: Int32.self) }, String(decoding: kind.prefix { $0 != 0 }, as: UTF8.self)))
            }
            IOObjectRelease(c)
        }
        let order = at.sorted { $0.0 < $1.0 }.map(\.1)
        let letters = ["P", "M", "E"].filter(order.contains)
        guard letters.count == levels else { return [] }
        let words = ["Super": "超級", "Performance": "效能", "Efficiency": "效率"]
        var runs: [Fact] = []
        for letter in order {
            guard let level = letters.firstIndex(of: letter) else { return [] }
            let name = sysctlText("hw.perflevel\(level).name") ?? letter
            let word = words[name] ?? name
            if runs.last?.name == word { runs[runs.count - 1].value += 1 } else { runs.append(Fact(word, 1)) }
        }
        return runs
    }
}

// MARK: Graphics

public final class GraphicsSource: Source {
    public let every = 0.0
    public init() {}
    public func read(at now: TimeInterval) -> [Taken] {
        var all: [(String, Double)] = []
        services("IOAccelerator") { s in
            guard let stats = property(s, "PerformanceStatistics") as? [String: Any], let v = stats["Device Utilization %"] as? Double else { return }
            all.append((property(s, "model") as? String ?? "", v))
        }
        return all.enumerated().map { i, g in
            var r = Reading(g.1)
            r.note = g.0
            return (Measure(i == 0 ? "gpu" : "gpu.\(i)", all.count > 1 ? "顯示晶片 \(i + 1)" : "顯示晶片", unit: "percent", most: 100, ink: "green"), r)
        }
    }
}

// MARK: Memory

public final class MemorySource: Source {
    public let every = 0.0
    private let total = Double(ProcessInfo.processInfo.physicalMemory)
    public init() {}

    public func read(at now: TimeInterval) -> [Taken] {
        var v = vm_statistics64(), n = mach_msg_type_number_t(MemoryLayout<vm_statistics64>.size / MemoryLayout<integer_t>.size)
        let ok = withUnsafeMutablePointer(to: &v) { p in p.withMemoryRebound(to: integer_t.self, capacity: Int(n)) { host_statistics64(mach_host_self(), HOST_VM_INFO64, $0, &n) } }
        guard ok == KERN_SUCCESS else { return [] }
        let page = Double(sysconf(_SC_PAGESIZE))
        let parts = [Fact("使用中", Double(v.active_count) * page, unit: "bytes"), Fact("固定", Double(v.wire_count) * page, unit: "bytes"), Fact("壓縮", Double(v.compressor_page_count) * page, unit: "bytes")]
        var r = Reading(min(total, parts.reduce(0) { $0 + $1.value }))
        r.parts = parts
        r.whole = total
        r.note = "全部 " + RustCoreBridge.say(total, "bytes")
        let swap = sysctl("vm.swapusage", as: xsw_usage()).map { Double($0.xsu_used) }
        let pressure = sysctl("kern.memorystatus_vm_pressure_level", as: Int32(0)) ?? 0
        r.facts = [Fact("壓力", said: [1: "正常", 2: "偏高", 4: "吃緊"][pressure] ?? "不明"), Fact("交換", swap ?? 0, unit: "bytes")]
        return [(Measure("memory", "記憶體", unit: "bytes", most: total, wide: 2), r), (Measure("swap", "交換", unit: "bytes", ink: "gold", shown: false), Reading(swap))]
    }
}

// MARK: Network

/// What went through each interface, and all of it since midnight.
public final class NetworkSource: Source {
    public struct Day: Codable, Equatable, Sendable {
        public var day = "", down = 0.0, up = 0.0
        /// The counters when they were last looked at, and since when the system has been up: a new start begins them at nought.
        var lastDown = 0.0, lastUp = 0.0, boot = 0.0
        public init() {}

        /// Adds what has come since the last look, also what came while nobody looked.
        public mutating func count(down: Double, up: Double, day: String, boot: Double) {
            let same = abs(boot - self.boot) < 60
            if day != self.day { (self.down, self.up) = (0, 0) }
            if self.day == day || same {
                self.down += max(0, same ? down - lastDown : down)
                self.up += max(0, same ? up - lastUp : up)
            }
            (self.day, lastDown, lastUp, self.boot) = (day, down, up, boot)
        }
    }

    public let every = 0.0
    private var before: [String: (UInt64, UInt64)] = [:]
    private var at: TimeInterval = 0
    private var today: Day
    private let boot: Double
    private let store = UserDefaults.standard
    private static let key = "Meownitor.NetworkDay.v1"
    private var saved: TimeInterval = 0
    private var names: [String: String] = [:]

    public init() {
        today = store.data(forKey: Self.key).flatMap { try? JSONDecoder().decode(Day.self, from: $0) } ?? Day()
        boot = sysctl("kern.boottime", as: timeval()).map { Double($0.tv_sec) } ?? 0
    }

    public func read(at now: TimeInterval) -> [Taken] {
        let all = Self.counters()
        defer { (before, at) = (all, now) }
        let gone = max(0.1, now - at)
        func rate(_ name: String) -> (Double, Double)? {
            guard at > 0, let a = before[name], let b = all[name] else { return nil }
            return (Double(b.0 >= a.0 ? b.0 - a.0 : 0) / gone, Double(b.1 >= a.1 ? b.1 - a.1 : 0) / gone)
        }
        // what goes through a tunnel goes through a real interface as well
        let real = all.keys.filter { !$0.hasPrefix("utun") && !$0.hasPrefix("bridge") }
        let rates = real.compactMap(rate)
        let sum = real.reduce((0.0, 0.0)) { ($0.0 + Double(all[$1]!.0), $0.1 + Double(all[$1]!.1)) }
        today.count(down: sum.0, up: sum.1, day: dayName(now), boot: boot)
        if now - saved > 60, let data = try? JSONEncoder().encode(today) { store.set(data, forKey: Self.key); saved = now }

        var down = Reading(rates.isEmpty ? nil : rates.reduce(0) { $0 + $1.0 }), up = Reading(rates.isEmpty ? nil : rates.reduce(0) { $0 + $1.1 })
        down.note = "今天 " + RustCoreBridge.say(today.down, "bytes")
        up.note = "今天 " + RustCoreBridge.say(today.up, "bytes")
        var out: [Taken] = [(Measure("net.down", "下載", unit: "rate", ink: "green"), down), (Measure("net.up", "上傳", unit: "rate"), up),
                            (Measure("net.today", "今天的流量", unit: "bytes", shown: false), Reading(today.down + today.up))]
        // each by itself where more than one is in use
        let busy = all.keys.filter { all[$0]!.0 > 1_000_000 }.sorted()
        if busy.count > 1 {
            for name in busy {
                var r = Reading(rate(name).map { $0.0 + $0.1 })
                r.note = name
                out.append((Measure("net.\(name)", title(name), unit: "rate", ink: "green", shown: false), r))
            }
        }
        return out
    }

    private func title(_ name: String) -> String {
        if names[name] == nil {
            for i in SCNames.all() { names[i.0] = i.1 }
            if names[name] == nil { names[name] = name.hasPrefix("utun") ? "VPN \(name.dropFirst(4))" : name }
        }
        return names[name]!
    }

    private static func counters() -> [String: (UInt64, UInt64)] {
        var first: UnsafeMutablePointer<ifaddrs>?
        guard getifaddrs(&first) == 0 else { return [:] }
        defer { freeifaddrs(first) }
        var all: [String: (UInt64, UInt64)] = [:]
        var next = first
        while let a = next?.pointee {
            next = a.ifa_next
            guard a.ifa_addr?.pointee.sa_family == UInt8(AF_LINK), Int32(a.ifa_flags) & IFF_LOOPBACK == 0, Int32(a.ifa_flags) & IFF_UP != 0, let d = a.ifa_data?.assumingMemoryBound(to: if_data.self).pointee else { continue }
            let name = String(cString: a.ifa_name)
            // the wide counters; the ones here turn over at 4 GB
            guard ["en", "utun", "bridge", "pdp_ip", "ppp"].contains(where: name.hasPrefix) else { continue }
            all[name] = wide(name) ?? (UInt64(d.ifi_ibytes), UInt64(d.ifi_obytes))
        }
        return all
    }

    private static func wide(_ name: String) -> (UInt64, UInt64)? {
        var mib: [Int32] = [CTL_NET, PF_LINK, NETLINK_GENERIC, IFMIB_IFDATA, Int32(if_nametoindex(name)), IFDATA_GENERAL]
        var d = ifmibdata(), size = MemoryLayout<ifmibdata>.size
        guard Darwin.sysctl(&mib, 6, &d, &size, nil, 0) == 0 else { return nil }
        return (d.ifmd_data.ifi_ibytes, d.ifmd_data.ifi_obytes)
    }
}

// MARK: Disks

/// A disk as a place to keep things in.
public struct Volume: Equatable, Sendable {
    public var id: String, name: String, path: String, total: Double, free: Double
}

public final class DiskSource: Source {
    public let every = 20.0
    public init() {}

    /// Every disk the Finder shows. Volumes that share one container are one disk.
    public static func volumes() -> [Volume] {
        let keys: Set<URLResourceKey> = [.volumeUUIDStringKey, .volumeLocalizedNameKey, .volumeTotalCapacityKey, .volumeAvailableCapacityKey, .volumeAvailableCapacityForImportantUsageKey, .volumeIsLocalKey, .volumeIsRootFileSystemKey, .volumeIsReadOnlyKey]
        var seen: Set<String> = []
        return (FileManager.default.mountedVolumeURLs(includingResourceValuesForKeys: Array(keys), options: .skipHiddenVolumes) ?? []).compactMap { url in
            guard let v = try? url.resourceValues(forKeys: keys), let total = v.volumeTotalCapacity, total > 0 else { return nil }
            let root = v.volumeIsRootFileSystem == true
            // an image that is only read is no place to keep things in
            guard root || v.volumeIsReadOnly != true, v.volumeIsLocal != false else { return nil }
            let plain = v.volumeAvailableCapacity ?? 0
            guard seen.insert("\(total)/\(plain)").inserted else { return nil }
            let important = Int(v.volumeAvailableCapacityForImportantUsage ?? 0)
            return Volume(id: root ? "start" : v.volumeUUIDString ?? url.path, name: v.volumeLocalizedName ?? url.lastPathComponent, path: url.path, total: Double(total), free: Double(important > 0 ? important : plain))
        }
    }

    public func read(at now: TimeInterval) -> [Taken] {
        Self.volumes().map { v in
            var r = Reading(v.free)
            r.note = "可用"
            r.whole = v.total
            r.parts = [Fact("用了", v.total - v.free, unit: "bytes")]
            r.facts = [Fact("用了", v.total - v.free, unit: "bytes"), Fact("全部", v.total, unit: "bytes")]
            return (Measure("disk.\(v.id)", v.name, unit: "bytes", shape: .split, most: v.total, every: every, opens: "go:store"), r)
        }
    }
}

public final class DiskTrafficSource: Source {
    public let every = 0.0
    private var before: (Double, Double)?
    private var at: TimeInterval = 0
    public init() {}
    public func read(at now: TimeInterval) -> [Taken] {
        var sum = (0.0, 0.0)
        services("IOBlockStorageDriver") { s in
            guard let v = property(s, "Statistics") as? [String: Any] else { return }
            sum.0 += v["Bytes (Read)"] as? Double ?? 0
            sum.1 += v["Bytes (Write)"] as? Double ?? 0
        }
        defer { (before, at) = (sum, now) }
        let gone = max(0.1, now - at)
        let rate = before.map { (max(0, sum.0 - $0.0) / gone, max(0, sum.1 - $0.1) / gone) }
        return [(Measure("disk.read", "磁碟讀取", unit: "rate", shown: false), Reading(rate?.0)), (Measure("disk.write", "磁碟寫入", unit: "rate", ink: "gold", shown: false), Reading(rate?.1))]
    }
}

// MARK: Power and warmth

/// What goes in and out, in watts, as the battery's own controller tells it; nil is what this Mac does not say.
public struct Power: Equatable, Sendable {
    /// From the charger into the Mac.
    public var taken: Double?
    /// Into the battery; below zero it is drawn from.
    public var stored: Double?
    /// What the whole Mac uses, wherever it comes from.
    public var used: Double?
    /// The most the charger can give.
    public var charger: Double?

    public init(_ battery: [String: Any]) {
        func number(_ v: Any?) -> Double? { (v as? NSNumber).map { Double($0.int64Value) } }
        let telling = battery["PowerTelemetryData"] as? [String: Any], adapter = battery["AdapterDetails"] as? [String: Any]
        // what is below zero comes as a number without a sign
        if let volts = number(battery["Voltage"]), let amperes = number(battery["Amperage"]) { stored = volts * amperes / 1e6 }
        used = number(telling?["SystemLoad"]).map { $0 / 1000 }.flatMap { $0 > 0 ? $0 : nil }
        guard battery["ExternalConnected"] as? Bool == true else { return }
        taken = number(telling?["SystemPowerIn"]).map { $0 / 1000 }.flatMap { $0 > 0 ? $0 : nil }
        charger = number(adapter?["Watts"]).flatMap { $0 > 0 ? $0 : nil }
    }

    /// The more telling first.
    public var facts: [Fact] {
        func watts(_ name: String, _ v: Double) -> Fact { Fact(name, v < 10 ? (v * 10).rounded() / 10 : v.rounded(), unit: "W") }
        let into = stored ?? 0
        let flow = if into >= 0.5 { [watts("充電", into)] } else {
            // a charger too small for what the Mac does leaves the rest to the battery
            [taken.map { watts("供電", $0) }, into <= -0.5 ? watts(taken == nil ? "用電" : "電池補", -into) : nil].compactMap { $0 }
        }
        return flow + (charger.map { [watts("充電器", $0)] } ?? [])
    }
}

public final class BatterySource: Source {
    public let every = 10.0
    private let warmth: WarmthSource?
    public init(warmth: WarmthSource? = nil) { self.warmth = warmth }

    public func read(at now: TimeInterval) -> [Taken] {
        guard let info = IOPSCopyPowerSourcesInfo()?.takeRetainedValue(), let list = IOPSCopyPowerSourcesList(info)?.takeRetainedValue() as? [CFTypeRef] else { return [] }
        let all = list.compactMap { IOPSGetPowerSourceDescription(info, $0)?.takeUnretainedValue() as? [String: Any] }.filter { $0[kIOPSIsPresentKey] as? Bool != false }
        var out: [Taken] = []
        let inside = Self.inside()
        for (i, d) in all.enumerated() {
            let most = d[kIOPSMaxCapacityKey] as? Double ?? 100
            var r = Reading((d[kIOPSCurrentCapacityKey] as? Double ?? 0) / max(1, most) * 100)
            let charging = d[kIOPSIsChargingKey] as? Bool ?? false, plugged = d[kIOPSPowerSourceStateKey] as? String == kIOPSACPowerValue
            let left = d[charging ? kIOPSTimeToFullChargeKey : kIOPSTimeToEmptyKey] as? Double ?? -1
            r.note = left > 0 && (charging || !plugged) ? (charging ? "充滿還要 " : "還能用 ") + RustCoreBridge.say(left, "minutes") : charging ? "充電中" : plugged ? "接著電" : "用電池"
            let internalOne = d[kIOPSTypeKey] as? String == kIOPSInternalBatteryType
            if internalOne {
                r.more = inside.power.facts + (warmth?.hottest(["battery"]).map { [Fact("", $0.rounded(), unit: "celsius")] } ?? [])
            }
            let name = internalOne ? "電池" : d[kIOPSNameKey] as? String ?? "電源 \(i + 1)"
            out.append((Measure(i == 0 ? "battery" : "battery.\(i)", name, unit: "percent", most: 100, ink: "green", every: every), r))
        }
        if let v = inside.health {
            var r = Reading(v)
            r.note = v >= 80 ? "正常" : "該換了"
            (r.parts, r.whole) = ([Fact("還有", v, unit: "percent")], 100)
            r.facts = [inside.rounds.map { Fact("循環", said: "\($0) 次") }, inside.holds.map { Fact("容量", $0, unit: "mAh") }].compactMap { $0 }
            out.append((Measure("battery.health", "電池健康", unit: "percent", shape: .split, most: 100, ink: "green", every: every), r))
        }
        if let v = inside.power.used { out.append((Measure("power.mac", "整機用電", unit: "W", ink: "red", every: every), Reading(v))) }
        if let v = inside.power.taken { out.append((Measure("power.in", "供電", unit: "W", ink: "gold", every: every, shown: false), Reading(v))) }
        if let v = inside.power.stored { out.append((Measure("power.battery", "充電功率", unit: "W", least: nil, ink: "green", every: every, shown: false), Reading(v))) }
        return out
    }

    /// Newer systems keep these in a dictionary of their own.
    private static func inside() -> (health: Double?, holds: Double?, rounds: Int?, power: Power) {
        var out: (health: Double?, holds: Double?, rounds: Int?, power: Power) = (nil, nil, nil, Power([:]))
        services("AppleSmartBattery") { s in
            let more = property(s, "BatteryData") as? [String: Any]
            func at(_ key: String) -> Double? { property(s, key) as? Double ?? more?[key] as? Double }
            if let design = at("DesignCapacity"), let now = at("NominalChargeCapacity") ?? at("AppleRawMaxCapacity"), design > 100, now > 100 { out.holds = now; out.health = min(100, now / design * 100) }
            out.rounds = property(s, "CycleCount") as? Int
            out.power = Power(Dictionary(["Voltage", "Amperage", "ExternalConnected", "PowerTelemetryData", "AdapterDetails"].compactMap { k in property(s, k).map { (k, $0) } }) { a, _ in a })
        }
        return out
    }
}

/// The temperature sensors a Mac has, by what they sit on. There is no public way to them, so they are looked up when the app runs:
/// where the system no longer has one, there is simply no such measurement.
public final class WarmthSource: Source {
    public let every = 10.0
    private let sensors: [(name: String, sensor: AnyObject)]
    private let client: AnyObject?
    private let event: (@convention(c) (AnyObject, Int64, Int32, Int64) -> Unmanaged<AnyObject>?)?
    private let value: (@convention(c) (AnyObject, Int32) -> Double)?

    public init() {
        let me = dlopen(nil, RTLD_NOW)
        func find<T>(_ name: String) -> T? { dlsym(me, "IOHID" + name).map { unsafeBitCast($0, to: T.self) } }
        event = find("ServiceClientCopyEvent")
        value = find("EventGetFloatValue")
        guard let create: @convention(c) (CFAllocator?) -> Unmanaged<AnyObject>? = find("EventSystemClientCreate"), let match: @convention(c) (AnyObject, CFDictionary) -> Int32 = find("EventSystemClientSetMatching"),
              let all: @convention(c) (AnyObject) -> Unmanaged<CFArray>? = find("EventSystemClientCopyServices"), let property: @convention(c) (AnyObject, CFString) -> Unmanaged<AnyObject>? = find("ServiceClientCopyProperty"), let c = create(nil)?.takeRetainedValue() else { (sensors, client) = ([], nil); return }
        // Apple's own page of the table of uses, temperature
        _ = match(c, ["PrimaryUsagePage": 0xff00, "PrimaryUsage": 5] as CFDictionary)
        client = c
        sensors = ((all(c)?.takeRetainedValue() as? [AnyObject]) ?? []).compactMap { s in (property(s, "Product" as CFString)?.takeRetainedValue() as? String).map { ($0, s) } }
    }

    /// The hottest of the sensors whose names have one of these words.
    func hottest(_ words: [String]) -> Double? {
        guard let event, let value else { return nil }
        return sensors.filter { s in words.contains { s.name.localizedCaseInsensitiveContains($0) } }
            .compactMap { event($0.sensor, 15, 0, 0)?.takeRetainedValue() }.map { value($0, 15 << 16) }.filter { $0 > 0 && $0 < 130 }.max()
    }

    public func read(at now: TimeInterval) -> [Taken] {
        func one(_ id: String, _ name: String, _ words: [String], most: Double, shown: Bool) -> Taken? {
            hottest(words).map { (Measure(id, name, unit: "celsius", least: 0, most: most, ink: "red", every: every, shown: shown), Reading($0)) }
        }
        return [one("warmth.chip", "晶片溫度", ["tdie", "CPU", "SOC MTR", "PMGR"], most: 110, shown: true), one("warmth.battery", "電池溫度", ["battery"], most: 60, shown: false), one("warmth.disk", "磁碟溫度", ["NAND"], most: 90, shown: false)].compactMap { $0 }
    }
}

/// How far the system holds back because it is hot: every Mac says so, whatever sensors it has.
public final class HeatSource: Source {
    public let every = 0.0
    public init() {}
    public func read(at now: TimeInterval) -> [Taken] {
        [(Measure("heat", "散熱", unit: "heat", most: 3, ink: "red", shown: false), Reading(Double(ProcessInfo.processInfo.thermalState.rawValue)))]
    }
}

// MARK: Programs

final class ProgramSource: Source {
    let every = 0.0
    private(set) var last: [ProcessEntry] = []
    func read(at now: TimeInterval) -> [Taken] {
        last = ProcessCollector.fetchProcesses()
        var r = Reading()
        r.note = "\(last.count) 個"
        r.rows = last.sorted { $0.cpuPercent > $1.cpuPercent }.prefix(20).map { Fact($0.name, $0.cpuPercent, said: "kill:\($0.id)") }
        return [(Measure("programs", "最忙的程式", unit: "percent", shape: .bars, high: 2, opens: "go:field"), r)]
    }
}
