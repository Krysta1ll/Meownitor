import Foundation

public struct ProcessEntry: Identifiable, Sendable, Equatable {
    public let id: Int32
    public let name: String
    public let path: String
    public let cpuPercent: Double
    public let memoryBytes: UInt64

    public init(id: Int32, name: String, path: String, cpuPercent: Double, memoryBytes: UInt64) {
        self.id = id
        self.name = name
        self.path = path
        self.cpuPercent = cpuPercent
        self.memoryBytes = memoryBytes
    }
}
