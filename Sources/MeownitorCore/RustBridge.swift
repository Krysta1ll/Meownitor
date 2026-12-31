import Foundation
import CMeownitor

// MARK: - Rust FFI Envelope

private struct RustEnvelope<T: Decodable>: Decodable {
    let ok: Bool
    let data: T?
    let error: String?
}

public enum RustBackendError: LocalizedError, Sendable {
    case nullPointer
    case invalidUtf8
    case backendFailure(String)
    case decodingFailed(String)

    public var errorDescription: String? {
        switch self {
        case .nullPointer: return "沒有得到回答"
        case .invalidUtf8: return "得到的資料讀不懂"
        case .backendFailure(let msg): return msg
        case .decodingFailed(let msg): return "得到的資料讀不懂：\(msg)"
        }
    }
}

private func consumeRustJSON<T: Decodable>(_ ptr: UnsafeMutablePointer<CChar>?, as type: T.Type) throws -> T {
    guard let ptr else { throw RustBackendError.nullPointer }
    defer { meow_core_free_string(ptr) }
    guard let data = String(cString: ptr).data(using: .utf8) else {
        throw RustBackendError.invalidUtf8
    }
    let env: RustEnvelope<T>
    do {
        env = try JSONDecoder().decode(RustEnvelope<T>.self, from: data)
    } catch {
        throw RustBackendError.decodingFailed(error.localizedDescription)
    }
    if env.ok, let payload = env.data {
        return payload
    }
    throw RustBackendError.backendFailure(env.error ?? "不明的錯誤")
}

// MARK: - Native Telemetry DTOs

private struct RustProcessDTO: Decodable {
    let id: Int32
    let name: String
    let path: String
    let cpu_percent: Double
    let memory_bytes: UInt64
}

// MARK: - GCP Billing Domain Models (1-to-1 with Rust `gcp_models.rs`)

public enum GcpAuthMode: String, Codable, CaseIterable, Sendable, Identifiable {
    case auto = "auto"
    case adcFile = "adc_file"
    case gcloudCli = "gcloud_cli"

    public var id: String { rawValue }
    public var displayName: String {
        switch self {
        case .auto: return "自動"
        case .adcFile: return "憑證檔"
        case .gcloudCli: return "gcloud"
        }
    }
}

public struct GcpConfig: Codable, Equatable, Sendable {
    public var billing_account_id: String
    public var billing_account_name: String
    public var currency: String
    public var bq_project_id: String
    public var bq_dataset: String
    public var bq_table: String
    public var bq_location: String
    public var auth_mode: GcpAuthMode
    public var gcloud_path: String
    public var refresh_interval_minutes: UInt32
    public var low_credit_alert_micros: Int64
    public var alert_on_net_payable: Bool
    public var expiring_soon_days: UInt32
    public var show_in_menu_bar: Bool

    public init(
        billing_account_id: String = "",
        billing_account_name: String = "",
        currency: String = "USD",
        bq_project_id: String = "",
        bq_dataset: String = "",
        bq_table: String = "",
        bq_location: String = "US",
        auth_mode: GcpAuthMode = .auto,
        gcloud_path: String = "",
        refresh_interval_minutes: UInt32 = 30,
        low_credit_alert_micros: Int64 = 0,
        alert_on_net_payable: Bool = true,
        expiring_soon_days: UInt32 = 14,
        show_in_menu_bar: Bool = false
    ) {
        self.billing_account_id = billing_account_id
        self.billing_account_name = billing_account_name
        self.currency = currency
        self.bq_project_id = bq_project_id
        self.bq_dataset = bq_dataset
        self.bq_table = bq_table
        self.bq_location = bq_location
        self.auth_mode = auth_mode
        self.gcloud_path = gcloud_path
        self.refresh_interval_minutes = refresh_interval_minutes
        self.low_credit_alert_micros = low_credit_alert_micros
        self.alert_on_net_payable = alert_on_net_payable
        self.expiring_soon_days = expiring_soon_days
        self.show_in_menu_bar = show_in_menu_bar
    }
}

public enum CreditSource: String, Codable, CaseIterable, Sendable, Identifiable {
    case monthlyBenefit = "monthly_benefit"
    case promotional = "promotional"
    case freeTrial = "free_trial"
    case manual = "manual"

    public var id: String { rawValue }
    public var displayName: String {
        switch self {
        case .monthlyBenefit: return "每月"
        case .promotional: return "促銷"
        case .freeTrial: return "試用"
        case .manual: return "手動"
        }
    }
}

public struct CreditGrant: Codable, Identifiable, Equatable, Sendable {
    public var id: String
    public var name: String
    public var source: CreditSource
    public var currency: String
    public var original_micros: Int64
    public var granted_on: String
    public var expires_on: String
    public var gcp_credit_id: String?
    public var baseline_consumed_micros: Int64
    public var notes: String

    public init(
        id: String = UUID().uuidString,
        name: String,
        source: CreditSource = .monthlyBenefit,
        currency: String,
        original_micros: Int64,
        granted_on: String,
        expires_on: String,
        gcp_credit_id: String? = nil,
        baseline_consumed_micros: Int64 = 0,
        notes: String = ""
    ) {
        self.id = id
        self.name = name
        self.source = source
        self.currency = currency
        self.original_micros = original_micros
        self.granted_on = granted_on
        self.expires_on = expires_on
        self.gcp_credit_id = gcp_credit_id
        self.baseline_consumed_micros = baseline_consumed_micros
        self.notes = notes
    }
}

public struct RecurringGrantRule: Codable, Identifiable, Equatable, Sendable {
    public var id: String
    public var name: String
    public var amount_micros: Int64
    public var currency: String
    public var day_of_month: UInt8
    public var valid_months: UInt8
    public var enabled: Bool

    public init(
        id: String = UUID().uuidString,
        name: String,
        amount_micros: Int64,
        currency: String,
        day_of_month: UInt8 = 18,
        valid_months: UInt8 = 12,
        enabled: Bool = true
    ) {
        self.id = id
        self.name = name
        self.amount_micros = amount_micros
        self.currency = currency
        self.day_of_month = day_of_month
        self.valid_months = valid_months
        self.enabled = enabled
    }
}

public struct GcpLedgerStateSnapshot: Codable, Sendable {
    public let schema_version: UInt32
    public let config: GcpConfig
    public let grants: [CreditGrant]
    public let recurring_rules: [RecurringGrantRule]
    public let last_sync_at_epoch: UInt64?
    public let last_sync_error: String?
}

public enum MonthDataSource: String, Codable, Sendable {
    case bigQueryLive = "big_query_live"
    case snapshotBaseline = "snapshot_baseline"
    case empty = "empty"

    public var badgeLabel: String {
        switch self {
        case .bigQueryLive: return "BigQuery"
        case .snapshotBaseline: return "還沒連 BigQuery"
        case .empty: return "這個月還沒有資料"
        }
    }
}

public enum CreditGrantStatus: String, Codable, Sendable {
    case active = "active"
    case expiringSoon = "expiring_soon"
    case depleted = "depleted"
    case expired = "expired"

    public var label: String {
        switch self {
        case .active: return "能用"
        case .expiringSoon: return "快到期"
        case .depleted: return "用完"
        case .expired: return "過期"
        }
    }
}

public struct CreditGrantView: Codable, Identifiable, Equatable, Sendable {
    public let id: String
    public let name: String
    public let source: CreditSource
    public let currency: String
    public let original_micros: Int64
    public let consumed_before_month_micros: Int64
    public let consumed_this_month_micros: Int64
    public let remaining_micros: Int64
    public let remaining_percent: Double
    public let granted_on: String
    public let expires_on: String
    public let days_until_expiry: Int64
    public let is_granted_this_month: Bool
    public let status: CreditGrantStatus
    public let gcp_credit_id: String?
    public let notes: String
}

public struct SkuCostRow: Codable, Identifiable, Equatable, Sendable {
    public var id: String { "\(project_name)::\(sku_id)::\(sku_description)" }
    public let project_name: String
    public let sku_id: String
    public let sku_description: String
    public let usage_amount: Double
    public let usage_unit: String
    public let gross_micros: Int64
    public let discount_micros: Int64
    public let credit_micros: Int64
    public let net_micros: Int64
}

public struct ServiceCostBreakdown: Codable, Identifiable, Equatable, Sendable {
    public var id: String { service_name }
    public let service_name: String
    public let category_label: String
    public let gross_micros: Int64
    public let discount_micros: Int64
    public let credit_micros: Int64
    public let net_micros: Int64
    public let share_percent: Double
    public let sku_count: Int
    public let skus: [SkuCostRow]
}

public struct ProjectCostBreakdown: Codable, Identifiable, Equatable, Sendable {
    public var id: String { project_id }
    public let project_id: String
    public let project_name: String
    public let gross_micros: Int64
    public let discount_micros: Int64
    public let credit_micros: Int64
    public let net_micros: Int64
    public let share_percent: Double
}

public struct DailySpendPoint: Codable, Identifiable, Equatable, Sendable {
    public var id: String { date }
    public let date: String
    public let gross_micros: Int64
    public let credit_micros: Int64
    public let discount_micros: Int64
    public let net_micros: Int64
}

public enum GcpAlertSeverity: String, Codable, Sendable {
    case info = "info"
    case warning = "warning"
    case critical = "critical"
}

public struct GcpBillingAlert: Codable, Identifiable, Equatable, Sendable {
    public var id: String { code }
    public let code: String
    public let severity: GcpAlertSeverity
    public let title: String
    public let message: String
}

public struct GcpMonthlyReport: Codable, Equatable, Sendable {
    public let billing_month: String
    public let as_of_date: String
    public let currency: String
    public let billing_account_id: String
    public let billing_account_name: String
    public let data_source: MonthDataSource
    public let last_sync_at_epoch: UInt64?
    public let last_sync_error: String?
    public let bigquery_configured: Bool

    public let total_remaining_credit_micros: Int64
    public let total_original_active_credit_micros: Int64
    public let granted_this_month_micros: Int64
    public let gross_spend_this_month_micros: Int64
    public let discounts_this_month_micros: Int64
    public let credits_deducted_this_month_micros: Int64
    public let net_payable_this_month_micros: Int64

    public let daily_burn_micros: Int64
    public let projected_month_end_gross_micros: Int64
    public let projected_month_end_net_micros: Int64
    public let estimated_runway_days: UInt32?

    public let granted_this_month: [CreditGrantView]
    public let grants: [CreditGrantView]
    public let services: [ServiceCostBreakdown]
    public let projects: [ProjectCostBreakdown]
    public let daily_trend: [DailySpendPoint]
    public let alerts: [GcpBillingAlert]
    public let available_months: [String]
}

public struct DiscoveredBqTable: Codable, Identifiable, Equatable, Sendable {
    public var id: String { "\(project_id).\(dataset_id).\(table_id)" }
    public let project_id: String
    public let dataset_id: String
    public let table_id: String
    public let location: String
}

public struct DiscoverBqResult: Codable, Equatable, Sendable {
    public let auth_ok: Bool
    public let auth_source: String
    public let tables: [DiscoveredBqTable]
    public let error: String?
}

// MARK: - Rust Core Facade

public enum RustCoreBridge {
    public static var defaultDataDir: String {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? URL(fileURLWithPath: NSHomeDirectory()).appendingPathComponent("Library/Application Support")
        // where the first versions, under another name, already keep a ledger, it stays
        let older = base.appendingPathComponent("PulseMac", isDirectory: true).path
        return FileManager.default.fileExists(atPath: older) ? older : base.appendingPathComponent("Meownitor", isDirectory: true).path
    }

    public static func currentYearMonthString() -> String {
        let comps = Calendar.current.dateComponents([.year, .month], from: Date())
        return String(format: "%04d-%02d", comps.year ?? 2026, comps.month ?? 12)
    }

    public static func fetchProcessesNative() -> [ProcessEntry] {
        guard let list = try? consumeRustJSON(meow_core_processes_json(), as: [RustProcessDTO].self) else {
            return []
        }
        return list.map {
            ProcessEntry(
                id: $0.id,
                name: $0.name,
                path: $0.path,
                cpuPercent: $0.cpu_percent,
                memoryBytes: $0.memory_bytes
            )
        }
    }

    /// The person's own list of places; its parts stand in for those of the built-in one.
    public static var catalogPath: String { defaultDataDir + "/catalog.json" }

    private static func json(_ v: some Encodable) -> String { (try? JSONEncoder().encode(v)).map { String(decoding: $0, as: UTF8.self) } ?? "null" }

    struct Installed: Encodable { var id: String, name: String, also: [String] }

    /// What can be cleaned away, not yet measured.
    static func findJunk(_ apps: [Installed], home: String = NSHomeDirectory()) throws -> [JunkItem] {
        try consumeRustJSON(home.withCString { h in catalogPath.withCString { c in json(apps).withCString { meow_core_find_json(h, c, $0) } } }, as: [JunkItem].self)
    }
    /// How much more room there would be without them, leaving out what is counted elsewhere; and when a file in them was last written.
    static func measure(_ paths: [String], except: [String] = []) -> (bytes: UInt64, newest: Double) {
        var newest = 0.0
        let bytes = json(paths).withCString { p in json(except).withCString { meow_core_measure(p, $0, &newest) } }
        return (bytes, newest)
    }
    /// For each, a program that is at work in it.
    static func holders(_ paths: [String]) throws -> [String?] {
        try consumeRustJSON(json(paths).withCString { meow_core_holders_json($0) }, as: [String?].self)
    }
    /// For each, why it must not go.
    static func refusals(_ paths: [String], home: String = NSHomeDirectory()) throws -> [String?] {
        try consumeRustJSON(home.withCString { h in catalogPath.withCString { c in json(paths).withCString { meow_core_may_not_go_json(h, c, $0) } } }, as: [String?].self)
    }

    public static func catalog() throws -> Catalog {
        try consumeRustJSON(catalogPath.withCString { meow_core_catalog_json($0) }, as: Catalog.self)
    }

    /// Writes the built-in list to where one's own is read, if there is none yet.
    public static func writeCatalog() throws {
        guard !FileManager.default.fileExists(atPath: catalogPath), let p = meow_core_catalog_text() else { return }
        defer { meow_core_free_string(p) }
        try FileManager.default.createDirectory(atPath: defaultDataDir, withIntermediateDirectories: true)
        try String(cString: p).write(toFile: catalogPath, atomically: true, encoding: .utf8)
    }

    public static func say(_ value: Double, _ unit: String, _ taste: Taste = Taste()) -> String {
        guard let p = unit.withCString({ meow_core_say($0, value, taste.bits, taste.fahrenheit) }) else { return "" }
        defer { meow_core_free_string(p) }
        return String(cString: p)
    }

    /// How much more room there would be without a file or folder.
    public static func size(of path: String) -> UInt64 { path.withCString { meow_core_dir_size_bytes($0) } }

    public static func loadGcpReport(dataDir: String = defaultDataDir, billingMonth: String) throws -> GcpMonthlyReport {
        try dataDir.withCString { d in
            try billingMonth.withCString { m in
                try consumeRustJSON(meow_core_gcp_load_report_json(d, m), as: GcpMonthlyReport.self)
            }
        }
    }

    public static func loadGcpState(dataDir: String = defaultDataDir) throws -> GcpLedgerStateSnapshot {
        try dataDir.withCString { d in
            try consumeRustJSON(meow_core_gcp_get_state_json(d), as: GcpLedgerStateSnapshot.self)
        }
    }

    public static func saveGcpConfig(_ config: GcpConfig, dataDir: String = defaultDataDir, billingMonth: String) throws -> GcpMonthlyReport {
        let encoded = try String(data: JSONEncoder().encode(config), encoding: .utf8) ?? "{}"
        return try dataDir.withCString { d in
            try encoded.withCString { cfg in
                try billingMonth.withCString { m in
                    try consumeRustJSON(meow_core_gcp_save_config_json(d, cfg, m), as: GcpMonthlyReport.self)
                }
            }
        }
    }

    public static func upsertGcpGrant(_ grant: CreditGrant, dataDir: String = defaultDataDir, billingMonth: String) throws -> GcpMonthlyReport {
        let encoded = try String(data: JSONEncoder().encode(grant), encoding: .utf8) ?? "{}"
        return try dataDir.withCString { d in
            try encoded.withCString { g in
                try billingMonth.withCString { m in
                    try consumeRustJSON(meow_core_gcp_upsert_grant_json(d, g, m), as: GcpMonthlyReport.self)
                }
            }
        }
    }

    public static func deleteGcpGrant(id: String, dataDir: String = defaultDataDir, billingMonth: String) throws -> GcpMonthlyReport {
        try dataDir.withCString { d in
            try id.withCString { gid in
                try billingMonth.withCString { m in
                    try consumeRustJSON(meow_core_gcp_delete_grant_json(d, gid, m), as: GcpMonthlyReport.self)
                }
            }
        }
    }

    public static func upsertGcpRule(_ rule: RecurringGrantRule, dataDir: String = defaultDataDir, billingMonth: String) throws -> GcpMonthlyReport {
        let encoded = try String(data: JSONEncoder().encode(rule), encoding: .utf8) ?? "{}"
        return try dataDir.withCString { d in
            try encoded.withCString { r in
                try billingMonth.withCString { m in
                    try consumeRustJSON(meow_core_gcp_upsert_rule_json(d, r, m), as: GcpMonthlyReport.self)
                }
            }
        }
    }

    public static func deleteGcpRule(id: String, dataDir: String = defaultDataDir, billingMonth: String) throws -> GcpMonthlyReport {
        try dataDir.withCString { d in
            try id.withCString { rid in
                try billingMonth.withCString { m in
                    try consumeRustJSON(meow_core_gcp_delete_rule_json(d, rid, m), as: GcpMonthlyReport.self)
                }
            }
        }
    }

    public static func discoverBigQueryTables(dataDir: String = defaultDataDir) throws -> DiscoverBqResult {
        try dataDir.withCString { d in
            try consumeRustJSON(meow_core_gcp_discover_bq_json(d), as: DiscoverBqResult.self)
        }
    }

    public static func syncBigQueryMonth(dataDir: String = defaultDataDir, billingMonth: String) throws -> GcpMonthlyReport {
        try dataDir.withCString { d in
            try billingMonth.withCString { m in
                try consumeRustJSON(meow_core_gcp_sync_bigquery_json(d, m), as: GcpMonthlyReport.self)
            }
        }
    }

    public static func exportCsv(dataDir: String = defaultDataDir, billingMonth: String) throws -> String {
        try dataDir.withCString { d in
            try billingMonth.withCString { m in
                try consumeRustJSON(meow_core_gcp_export_csv(d, m), as: String.self)
            }
        }
    }

    public static func money(_ micros: Int64, _ currency: String, signed: Bool = false) -> String {
        (signed && micros > 0 ? "+" : "") + say(Double(micros) / 1_000_000, "money:\(currency)")
    }
}

/// Which places are looked at (`rust/meownitor-core/data/catalog.json`).
public struct Catalog: Codable, Sendable {
    public struct Kind: Codable, Sendable { public var id: String, name: String, group: String }
    public struct Place: Codable, Sendable { public var name: String, path: String, kind: String, look: Bool, by_name: Bool }
    public var groups: [Kind]
    public var kinds: [Kind]
    public var apps: [String]
    public var leftovers: [Place]
    public var marks: [Place]
    public var quiet_programs: [String]

    /// The built-in one if the person's own cannot be read.
    public static func load() -> Catalog { (try? RustCoreBridge.catalog()) ?? Catalog(groups: [], kinds: [], apps: [], leftovers: [], marks: [], quiet_programs: []) }

    /// `~` is the home; `/*` at the end stands for every folder in it.
    public static func expand(_ path: String) -> [String] {
        let full = PathAutocompleteEngine.normalizePath(path)
        guard full.hasSuffix("/*") else { return [full] }
        let parent = String(full.dropLast(2))
        return ((try? FileManager.default.contentsOfDirectory(atPath: parent)) ?? []).filter { !$0.hasPrefix(".") }.sorted().map { parent + "/" + $0 }
    }
}
