import Foundation
import AppKit
import UserNotifications
import MeownitorCore

public enum GcpSyncState: Equatable, Sendable {
    case idle
    case syncing
    case discovering
    case failed(String)

    public var isBusy: Bool {
        switch self {
        case .syncing, .discovering: return true
        case .idle, .failed: return false
        }
    }
}

@MainActor
@Observable
public final class GcpBillingStore {
    public private(set) var selectedMonth: String = RustCoreBridge.currentYearMonthString()
    public private(set) var report: GcpMonthlyReport?
    public private(set) var config: GcpConfig = GcpConfig()
    public private(set) var grants: [CreditGrant] = []
    public private(set) var recurringRules: [RecurringGrantRule] = []
    public private(set) var syncState: GcpSyncState = .idle
    public private(set) var discoveredTables: [DiscoveredBqTable] = []
    public private(set) var discoveryMessage: String?
    public private(set) var statusToast: String?

    public var onBalanceUpdated: (() -> Void)?

    private var generation: UInt64 = 0
    private var backgroundLoop: Task<Void, Never>?
    private var notifiedAlertCodes: Set<String> = []

    public init() {
        reloadFromDisk()
        startAutoRefreshLoop()
    }

    /// Whether there is a ledger at all: an account, or credits that have been written down.
    public var isKept: Bool { !config.billing_account_id.isEmpty || !grants.isEmpty || !(report?.services.isEmpty ?? true) }

    /// The ledger as measurements, for everything that shows some.
    var taken: [Taken] {
        guard isKept, let r = report else { return [] }
        let unit = "money:\(r.currency)"
        var left = Reading(Double(r.total_remaining_credit_micros) / 1_000_000)
        left.note = r.estimated_runway_days.map { "還能撐 \($0) 天" } ?? ""
        return [(Measure("bill.left", "抵免額", unit: unit, ink: "gold", every: 60, shown: false, opens: "go:stall"), left),
                (Measure("bill.paid", "這個月自己付", unit: unit, ink: "red", every: 60, shown: false, opens: "go:stall"), Reading(Double(r.net_payable_this_month_micros) / 1_000_000))]
    }

    public func reloadFromDisk() {
        let month = selectedMonth
        let gen = nextGen()
        Task {
            let result = await Task.detached(priority: .utility) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    let rep = try RustCoreBridge.loadGcpReport(billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value

            guard self.generation == gen else { return }
            switch result {
            case .success(let (rep, st)):
                self.report = rep
                self.config = st.config
                self.grants = st.grants
                self.recurringRules = st.recurring_rules
                self.onBalanceUpdated?()
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func selectMonth(_ month: String) {
        guard month != selectedMonth else { return }
        selectedMonth = month
        reloadFromDisk()
    }

    public func saveConfig(_ updated: GcpConfig) {
        let month = selectedMonth
        let gen = nextGen()
        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    let rep = try RustCoreBridge.saveGcpConfig(updated, billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let (rep, st)):
                self.report = rep
                self.config = st.config
                self.grants = st.grants
                self.recurringRules = st.recurring_rules
                self.statusToast = "存好了"
                self.onBalanceUpdated?()
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func upsertGrant(_ grant: CreditGrant) {
        let month = selectedMonth
        let gen = nextGen()
        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    let rep = try RustCoreBridge.upsertGcpGrant(grant, billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let (rep, st)):
                self.report = rep
                self.grants = st.grants
                self.statusToast = "\(grant.name) 記下了"
                self.onBalanceUpdated?()
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func deleteGrant(id: String) {
        let month = selectedMonth
        let gen = nextGen()
        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    let rep = try RustCoreBridge.deleteGcpGrant(id: id, billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let (rep, st)):
                self.report = rep
                self.grants = st.grants
                self.statusToast = "刪掉了"
                self.onBalanceUpdated?()
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func upsertRule(_ rule: RecurringGrantRule) {
        let month = selectedMonth
        let gen = nextGen()
        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    let rep = try RustCoreBridge.upsertGcpRule(rule, billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let (rep, st)):
                self.report = rep
                self.grants = st.grants
                self.recurringRules = st.recurring_rules
                self.statusToast = "\(rule.name) 記下了"
                self.onBalanceUpdated?()
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func deleteRule(id: String) {
        let month = selectedMonth
        let gen = nextGen()
        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    let rep = try RustCoreBridge.deleteGcpRule(id: id, billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let (rep, st)):
                self.report = rep
                self.grants = st.grants
                self.recurringRules = st.recurring_rules
                self.statusToast = "刪掉了"
                self.onBalanceUpdated?()
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func discoverBigQuery() {
        guard !syncState.isBusy else { return }
        syncState = .discovering
        discoveryMessage = nil
        let gen = nextGen()
        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<DiscoverBqResult, Error> in
                do {
                    return .success(try RustCoreBridge.discoverBigQueryTables())
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let found):
                self.discoveredTables = found.tables
                if found.auth_ok && !found.tables.isEmpty {
                    self.discoveryMessage = "找到 \(found.tables.count) 張帳單表"
                    self.syncState = .idle
                } else {
                    self.discoveryMessage = found.error ?? "沒有找到帳單表"
                    self.syncState = .idle
                }
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func applyDiscoveredTable(_ table: DiscoveredBqTable) {
        var next = config
        next.bq_project_id = table.project_id
        next.bq_dataset = table.dataset_id
        next.bq_table = table.table_id
        next.bq_location = table.location
        let configToSave = next
        let month = selectedMonth
        let gen = nextGen()
        syncState = .syncing

        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    _ = try RustCoreBridge.saveGcpConfig(configToSave, billingMonth: month)
                    let rep = try RustCoreBridge.syncBigQueryMonth(billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let (rep, st)):
                self.report = rep
                self.config = st.config
                self.grants = st.grants
                self.syncState = .idle
                self.statusToast = "同步好了"
                self.emitBillingNotificationsIfNeeded(rep)
                self.onBalanceUpdated?()
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func syncBigQueryNow(silent: Bool = false) {
        guard !syncState.isBusy else { return }
        if !silent {
            syncState = .syncing
        }
        let month = selectedMonth
        let gen = nextGen()
        Task {
            let res = await Task.detached(priority: .utility) { () -> Result<(GcpMonthlyReport, GcpLedgerStateSnapshot), Error> in
                do {
                    let rep = try RustCoreBridge.syncBigQueryMonth(billingMonth: month)
                    let st = try RustCoreBridge.loadGcpState()
                    return .success((rep, st))
                } catch {
                    return .failure(error)
                }
            }.value
            guard self.generation == gen else { return }
            switch res {
            case .success(let (rep, st)):
                self.report = rep
                self.config = st.config
                self.grants = st.grants
                self.syncState = .idle
                if !silent {
                    self.statusToast = "同步好了，\(rep.services.count) 項服務"
                }
                self.emitBillingNotificationsIfNeeded(rep)
                self.onBalanceUpdated?()
            case .failure(let err):
                if !silent {
                    self.syncState = .failed(err.localizedDescription)
                }
            }
        }
    }

    public func exportMonthlyCsv() {
        let month = selectedMonth
        Task {
            let res = await Task.detached(priority: .userInitiated) { () -> Result<String, Error> in
                do {
                    return .success(try RustCoreBridge.exportCsv(billingMonth: month))
                } catch {
                    return .failure(error)
                }
            }.value

            switch res {
            case .success(let csv):
                let panel = NSSavePanel()
                panel.allowedContentTypes = [.commaSeparatedText]
                panel.nameFieldStringValue = "billing-\(month).csv"
                panel.title = "匯出帳單"
                if panel.runModal() == .OK, let url = panel.url {
                    do {
                        try csv.write(to: url, atomically: true, encoding: .utf8)
                        self.statusToast = "存成 \(url.lastPathComponent)"
                    } catch {
                        self.syncState = .failed("存不進去：\(error.localizedDescription)")
                    }
                }
            case .failure(let err):
                self.syncState = .failed(err.localizedDescription)
            }
        }
    }

    public func dismissToast() {
        statusToast = nil
        if case .failed = syncState {
            syncState = .idle
        }
    }

    private func nextGen() -> UInt64 {
        generation &+= 1
        return generation
    }

    private func startAutoRefreshLoop() {
        guard backgroundLoop == nil else { return }
        backgroundLoop = Task { [weak self] in
            while !Task.isCancelled {
                guard let self else { break }
                let mins = max(5, Int(self.config.refresh_interval_minutes))
                try? await Task.sleep(for: .seconds(mins * 60))
                if Task.isCancelled { break }
                if self.config.bq_dataset.isEmpty == false && self.config.bq_table.isEmpty == false {
                    self.syncBigQueryNow(silent: true)
                } else {
                    self.reloadFromDisk()
                }
            }
        }
    }

    private func emitBillingNotificationsIfNeeded(_ rep: GcpMonthlyReport) {
        guard Bundle.main.bundleURL.pathExtension == "app", Bundle.main.bundleIdentifier != nil else { return }
        for alert in rep.alerts where alert.severity != .info {
            let key = "\(rep.billing_month)::\(alert.code)"
            if notifiedAlertCodes.insert(key).inserted {
                let content = UNMutableNotificationContent()
                content.title = alert.title
                content.body = alert.message
                content.sound = .default
                let req = UNNotificationRequest(identifier: "gcp-\(key)", content: content, trigger: nil)
                UNUserNotificationCenter.current().add(req)
            }
        }
    }
}
