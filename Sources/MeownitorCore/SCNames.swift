import SystemConfiguration

/// What the system calls its network interfaces.
enum SCNames {
    static func all() -> [(String, String)] {
        ((SCNetworkInterfaceCopyAll() as? [SCNetworkInterface]) ?? []).compactMap { i in
            guard let id = SCNetworkInterfaceGetBSDName(i) as String?, let name = SCNetworkInterfaceGetLocalizedDisplayName(i) as String? else { return nil }
            return (id, name)
        }
    }
}
