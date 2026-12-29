import Foundation

/// The first versions had another name and another identifier, under which macOS keeps their settings. They are taken over once.
public enum Carry {
    static let olderName = ".PulseMac"
    static let finder = "Meownitor.FinderPluginConfig.v3"
    static let done = "Meownitor.CarriedOver"

    public static func over() {
        let folder = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Preferences")
        over(from: { olderDomain(in: folder).flatMap(UserDefaults.standard.persistentDomain(forName:)) }, to: .standard)
    }

    /// The domain of the older versions, told by the end of its name.
    static func olderDomain(in folder: URL) -> String? {
        (try? FileManager.default.contentsOfDirectory(atPath: folder.path))?.sorted().first { $0.hasSuffix(olderName + ".plist") }.map { String($0.dropLast(".plist".count)) }
    }

    /// Copies what is not set yet; the older settings stay as they are, for whoever goes back.
    static func over(from older: () -> [String: Any]?, to new: UserDefaults) {
        guard new.object(forKey: done) == nil else { return }
        if let older = older(), !older.isEmpty {
            for (key, value) in older {
                let key = key.replacingOccurrences(of: "PulseMac.", with: "Meownitor.")
                if new.object(forKey: key) == nil { new.set(value, forKey: key) }
            }
            // these were on without ever being written down, and are off for new people: who had them keeps them
            if new.object(forKey: finder) == nil {
                new.set(Data(#"{"autoMergeIntoTabs":true,"alwaysShowAddressBarInFinder":true,"autoShowHUDOnFinder":false,"minWindowsForAutoShow":2}"#.utf8), forKey: finder)
            }
        }
        new.set(true, forKey: done)
    }
}
