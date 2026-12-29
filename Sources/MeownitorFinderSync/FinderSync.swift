import Cocoa
import FinderSync

@objc(MeownitorFinderSync)
final class MeownitorFinderSync: FIFinderSync {
    override init() {
        super.init()
        FIFinderSyncController.default().directoryURLs = [URL(fileURLWithPath: "/")]
    }

    override var toolbarItemName: String {
        "Meownitor"
    }

    override var toolbarItemToolTip: String {
        "整理 Finder 視窗"
    }

    override var toolbarItemImage: NSImage {
        if let img = NSImage(systemSymbolName: "macwindow.on.rectangle", accessibilityDescription: "Meownitor") {
            img.isTemplate = true
            return img
        }
        return NSImage(named: NSImage.actionTemplateName) ?? NSImage()
    }

    override func menu(for menuKind: FIMenuKind) -> NSMenu? {
        guard menuKind == .toolbarItemMenu || menuKind == .contextualMenuForContainer else {
            return nil
        }
        let menu = NSMenu(title: "Meownitor")

        addItem(menu, title: "路徑列 ⌥L", action: #selector(openAddressBar), symbol: "link")
        addItem(menu, title: "速切列 ⌥F", action: #selector(openHUD), symbol: "sparkles")
        menu.addItem(.separator())
        addItem(menu, title: "合成分頁", action: #selector(mergeTabs), symbol: "rectangle.stack")
        addItem(menu, title: "左右並排", action: #selector(tileWindows), symbol: "rectangle.split.2x1")
        addItem(menu, title: "關掉重複", action: #selector(dedupWindows), symbol: "sparkles.rectangle.stack")
        menu.addItem(.separator())
        addItem(menu, title: "新視窗預設用分頁", action: #selector(enableTabDefaults), symbol: "macwindow.badge.plus")

        return menu
    }

    private func addItem(_ menu: NSMenu, title: String, action: Selector, symbol: String) {
        let item = NSMenuItem(title: title, action: action, keyEquivalent: "")
        item.target = self
        if let img = NSImage(systemSymbolName: symbol, accessibilityDescription: title) {
            img.isTemplate = true
            item.image = img
        }
        menu.addItem(item)
    }

    private func send(_ path: String) {
        guard let url = URL(string: "meownitor://finder/\(path)") else { return }
        NSWorkspace.shared.open(url)
    }

    @objc private func openAddressBar(_ sender: AnyObject?) { send("address") }
    @objc private func openHUD(_ sender: AnyObject?) { send("hud") }
    @objc private func mergeTabs(_ sender: AnyObject?) { send("merge") }
    @objc private func tileWindows(_ sender: AnyObject?) { send("tile") }
    @objc private func dedupWindows(_ sender: AnyObject?) { send("dedup") }
    @objc private func enableTabDefaults(_ sender: AnyObject?) { send("tabs") }
}
