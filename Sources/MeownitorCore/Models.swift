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

/// Something that fills the disk.
public struct CacheItem: Identifiable, Sendable, Equatable, Decodable {
    public var id: String { path }
    public let title: String
    public let path: String
    /// One of the catalog's kinds.
    public let kind: String
    public var size: UInt64 = 0
    /// Only to be looked at: not safe to throw out from here.
    public let look: Bool

    private enum CodingKeys: CodingKey { case title, path, kind, look }
}
