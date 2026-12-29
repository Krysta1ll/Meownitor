import Foundation
import Darwin

public enum ProcessSortMode: String, CaseIterable, Identifiable, Sendable {
    case cpu
    case memory
    case name

    public var id: String { rawValue }
}

public enum ProcessCollector {
    /// Every program that runs, from the Rust core; from `ps` if that finds none.
    public static func fetchProcesses() -> [ProcessEntry] {
        let native = RustCoreBridge.fetchProcessesNative()
        return native.isEmpty ? fetchProcessesFallbackPs() : native
    }

    private static func fetchProcessesFallbackPs() -> [ProcessEntry] {
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/bin/ps")
        proc.arguments = ["-axo", "pid=,pcpu=,rss=,comm="]
        let pipe = Pipe()
        proc.standardOutput = pipe
        proc.standardError = FileHandle.nullDevice

        do {
            try proc.run()
        } catch {
            return []
        }

        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        proc.waitUntilExit()
        guard let output = String(data: data, encoding: .utf8) else { return [] }
        return parsePsOutput(output)
    }

    public static func parsePsOutput(_ output: String) -> [ProcessEntry] {
        var results: [ProcessEntry] = []
        for rawLine in output.split(whereSeparator: \.isNewline) {
            let line = rawLine.trimmingCharacters(in: .whitespaces)
            guard !line.isEmpty else { continue }

            let parts = line.split(maxSplits: 3, omittingEmptySubsequences: true, whereSeparator: \.isWhitespace)
            guard parts.count == 4,
                  let pid = Int32(parts[0]),
                  let cpu = Double(parts[1]),
                  let rssKB = UInt64(parts[2]) else {
                continue
            }

            let fullPath = String(parts[3]).trimmingCharacters(in: .whitespaces)
            let name = URL(fileURLWithPath: fullPath).lastPathComponent
            guard !name.isEmpty else { continue }

            results.append(ProcessEntry(
                id: pid,
                name: name,
                path: fullPath,
                cpuPercent: cpu,
                memoryBytes: rssKB * 1024
            ))
        }
        return results
    }

    public static func terminate(pid: Int32, force: Bool = false) -> Bool {
        guard pid > 1, pid != getpid() else { return false }
        let sig = force ? SIGKILL : SIGTERM
        return kill(pid, sig) == 0
    }
}
