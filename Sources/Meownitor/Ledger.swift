import AppKit
import MeownitorCore

/// The ledger in words, and the forms it is written in.
@MainActor extension GcpBillingStore {
    /// A currency code as the ledger keeps it.
    private static func code(_ s: String) -> String { String(s.uppercased().filter(\.isLetter).prefix(3)) }

    func told(kind: Int, draft: GcpConfig, rows: [Setting], options: [Setting]) -> Told.Bill {
        var b = Told.Bill()
        b.rows = rows.map(\.row)
        b.options = options.map(\.row)
        b.changed = draft != config
        b.busy = switch syncState { case .syncing: "同步中"; case .discovering: "尋找中"; default: "" }
        b.found = discoveryMessage ?? ""
        b.tables = discoveredTables.enumerated().map { .init(id: "\($0)", name: "\($1.dataset_id).\($1.table_id)", note: "\($1.project_id)  \($1.location)") }
        guard let r = report else { return b }
        let c = r.currency, say = { RustCoreBridge.money($0, c) }
        b.ready = true
        b.month = r.billing_month
        if let i = r.available_months.sorted().firstIndex(of: selectedMonth) { (b.earlier, b.later) = (i > 0, i + 1 < r.available_months.count) }
        b.account = r.billing_account_name.isEmpty ? r.billing_account_id : r.billing_account_name
        b.source = r.data_source.badgeLabel
        b.synced = r.last_sync_at_epoch.map { Date(timeIntervalSince1970: Double($0)).formatted(.relative(presentation: .numeric).locale(Locale(identifier: "zh_TW"))) + "同步" } ?? ""
        b.low = config.low_credit_alert_micros > 0 && r.total_remaining_credit_micros < config.low_credit_alert_micros
        b.runway = r.estimated_runway_days.map { "照這樣用，還能撐 \($0) 天" } ?? ""
        b.sums = [.init(id: "in", name: "贈送", value: RustCoreBridge.money(r.granted_this_month_micros, c, signed: true)), .init(id: "used", name: "用掉", value: say(r.gross_spend_this_month_micros))]
        if r.discounts_this_month_micros != 0 { b.sums.append(.init(id: "discount", name: "折扣", value: say(-r.discounts_this_month_micros))) }
        b.sums += [.init(id: "credit", name: "抵免", value: say(-r.credits_deducted_this_month_micros)), .init(id: "day", name: "平均一天", value: say(r.daily_burn_micros)),
                   .init(id: "end", name: "月底大概", value: say(r.projected_month_end_gross_micros)), .init(id: "paid", name: "自己付", value: say(r.net_payable_this_month_micros), red: r.net_payable_this_month_micros > 0)]
        b.alerts = r.alerts.map { .init(id: $0.code, name: $0.title, note: $0.message, red: $0.severity == .critical) }
        let most = r.daily_trend.map { max(0, $0.credit_micros + $0.discount_micros) + max(0, $0.net_micros) }.max() ?? 0
        if most > 0 {
            b.days = r.daily_trend.map { .init(day: String(Int($0.date.suffix(2)) ?? 0), value: say($0.gross_micros), credit: Double(max(0, $0.credit_micros + $0.discount_micros)) / Double(most), paid: Double(max(0, $0.net_micros)) / Double(most)) }
            b.day_most = say(most)
        }
        b.projects = r.projects.map { .init(name: $0.project_name, value: say($0.gross_micros), part: $0.share_percent / 100) }
        b.kinds = ["全部"] + kinds
        b.kind = min(kind, b.kinds.count - 1)
        b.services = r.services.filter { b.kind == 0 || $0.category_label == b.kinds[b.kind] }.map { v in
            .init(name: v.service_name, kind: v.category_label, value: say(v.gross_micros), note: "抵免 \(say(-v.credit_micros))  自己付 \(say(v.net_micros))", part: v.share_percent / 100, red: v.net_micros > 0,
                  items: v.skus.map { .init(id: $0.id, name: $0.sku_description, value: say($0.gross_micros), note: "\($0.project_name)  \($0.usage_amount.formatted(.number.precision(.fractionLength(0...2)))) \($0.usage_unit)") })
        }
        b.fresh = r.granted_this_month.map { .init(id: $0.id, name: $0.name, value: say($0.original_micros), note: "\($0.granted_on.suffix(5)) 入帳，\($0.expires_on) 到期") }
        b.fresh_sum = RustCoreBridge.money(r.granted_this_month_micros, c, signed: true)
        b.grants = r.grants.map { g in
            let of = { (v: Int64) in Double(v) / Double(max(1, g.original_micros)) }, say = { RustCoreBridge.money($0, g.currency) }
            return .init(id: g.id, name: g.name, status: g.is_granted_this_month && g.status == .active ? "新入帳" : g.status.label, warn: g.status == .expiringSoon || g.status == .expired && g.remaining_micros > 0, fresh: g.is_granted_this_month,
                         left: say(g.remaining_micros), note: "原本 \(say(g.original_micros))  之前 \(say(g.consumed_before_month_micros))  這個月 \(say(g.consumed_this_month_micros))",
                         until: "\(g.granted_on) 到 \(g.expires_on)，" + (g.days_until_expiry >= 0 ? "還有 \(g.days_until_expiry) 天" : "過期了"),
                         before: of(g.consumed_before_month_micros), now: of(g.consumed_this_month_micros), rest: of(g.remaining_micros), mine: grants.contains { $0.id == g.id })
        }
        b.rules = recurringRules.map { .init(id: $0.id, name: $0.name, note: "\($0.day_of_month) 號入帳 \(RustCoreBridge.money($0.amount_micros, $0.currency))，用 \($0.valid_months) 個月", on: $0.enabled) }
        return b
    }

    private var kinds: [String] { Array(Set(report?.services.map(\.category_label) ?? [])).sorted() }

    func turnMonth(_ by: Int) {
        guard let all = report?.available_months.sorted(), let i = all.firstIndex(of: selectedMonth), all.indices.contains(i + by) else { return }
        selectMonth(all[i + by])
    }

    /// Where the bill comes from.
    static func link(_ get: @escaping @MainActor () -> GcpConfig, _ set: @escaping @MainActor (GcpConfig) -> Void) -> [Setting] {
        func write(_ id: String, _ name: String, _ hint: String, _ key: WritableKeyPath<GcpConfig, String>) -> Setting {
            .write("bill.\(id)", name, hint: hint, { MainActor.assumeIsolated { get()[keyPath: key] } }) { var c = get(); c[keyPath: key] = id == "currency" ? code($0) : $0.trimmingCharacters(in: .whitespaces); set(c) }
        }
        let c = get(), minutes: [UInt32] = [15, 30, 60, 120]
        return [write("account", "帳單帳戶", "XXXXXX-XXXXXX-XXXXXX", \.billing_account_id), write("name", "叫它什麼", "", \.billing_account_name), write("currency", "幣別", "USD", \.currency),
                write("project", "專案", "", \.bq_project_id), write("dataset", "資料集", "", \.bq_dataset), write("table", "帳單表", "gcp_billing_export_v1_…", \.bq_table), write("region", "地區", "US", \.bq_location),
                .pick("bill.auth", "登入方式", GcpAuthMode.allCases.map(\.displayName), GcpAuthMode.allCases.firstIndex(of: c.auth_mode) ?? 0) { var c = get(); c.auth_mode = GcpAuthMode.allCases[$0]; set(c) },
                .pick("bill.every", "自動同步", ["15 分", "30 分", "1 小時", "2 小時"], minutes.firstIndex(of: c.refresh_interval_minutes) ?? 1) { var c = get(); c.refresh_interval_minutes = minutes[$0]; set(c) }]
    }

    /// What it tells of by itself.
    var options: [Setting] {
        let c = config, whole = Double(max(report?.total_original_active_credit_micros ?? 0, c.low_credit_alert_micros * 2, 1_000_000_000)) / 1_000_000
        let step = pow(10, max(0, (log10(whole) - 2).rounded(.down)))
        func change(_ f: (inout GcpConfig) -> Void) { var c = config; f(&c); saveConfig(c) }
        return [.slide("bill.limit", "低於就提醒", Double(c.low_credit_alert_micros) / 1_000_000, in: 0...whole, by: step, said: c.low_credit_alert_micros == 0 ? "不用" : RustCoreBridge.money(c.low_credit_alert_micros, c.currency)) { v in change { $0.low_credit_alert_micros = Int64(v * 1_000_000) } },
                .flip("bill.paid", "要自己付錢時提醒", c.alert_on_net_payable) { on in change { $0.alert_on_net_payable = on } }]
    }
}

/// A form that is being filled in: its rows follow what has been written so far.
@MainActor @Observable final class Form {
    var title: String
    var note = ""
    var bad = false
    /// What is changed holds at once; else it is kept only when `save` finds nothing wrong with it.
    var instant = false
    var drop: (() -> Void)?
    @ObservationIgnored var rows: () -> [Setting] = { [] }
    @ObservationIgnored var save: () -> String? = { nil }
    init(_ title: String) { self.title = title }
}

@MainActor @Observable private final class Draft<T> { var of: T; init(_ of: T) { self.of = of } }

@MainActor extension Form {
    private static func day(_ d: Date) -> String { d.formatted(.iso8601.year().month().day()) }
    private static func isDay(_ s: String) -> Bool { (try? Date(s, strategy: .iso8601.year().month().day())) != nil }
    private static func micros(_ s: String) -> Int64? { Double(s.replacingOccurrences(of: ",", with: "")).flatMap { $0 >= 0 && $0 < 9e11 ? Int64(($0 * 1_000_000).rounded()) : nil } }

    static func grant(_ old: CreditGrant?, _ bill: GcpBillingStore) -> Form {
        struct Sheet { var name = "", source = 0, sum = "", from = "", to = "", used = "", id = "", notes = "" }
        let d = Draft(Sheet()), today = Date(), all = CreditSource.allCases
        if let g = old {
            d.of = Sheet(name: g.name, source: all.firstIndex(of: g.source) ?? 0, sum: String(format: "%.2f", Double(g.original_micros) / 1e6), from: g.granted_on, to: g.expires_on, used: String(format: "%.2f", Double(g.baseline_consumed_micros) / 1e6), id: g.gcp_credit_id ?? "", notes: g.notes)
        } else {
            (d.of.from, d.of.to) = (day(today), day(Calendar.current.date(byAdding: .year, value: 1, to: today) ?? today))
        }
        let currency = old?.currency ?? bill.config.currency
        let f = Form(old == nil ? "新的抵免額" : "改抵免額")
        func write(_ id: String, _ name: String, _ hint: String, _ key: WritableKeyPath<Sheet, String>) -> Setting { .write("grant.\(id)", name, hint: hint, { MainActor.assumeIsolated { d.of[keyPath: key] } }) { d.of[keyPath: key] = $0 } }
        f.rows = { [write("name", "名稱", "抵免額", \.name), .pick("grant.source", "來源", all.map(\.displayName), d.of.source) { d.of.source = $0 }, write("sum", "金額 \(currency)", "100.00", \.sum),
                    write("from", "入帳", "2026-01-31", \.from), write("to", "到期", "2027-01-31", \.to), write("used", "之前用掉", "0.00", \.used), write("id", "Credit ID", "可以不填", \.id), write("notes", "備註", "可以不填", \.notes)] }
        f.save = {
            guard let sum = micros(d.of.sum), sum > 0 else { return "金額要是大於 0 的數字" }
            guard isDay(d.of.from), isDay(d.of.to), d.of.from <= d.of.to else { return "日期像 2026-01-31，到期在入帳之後" }
            guard let used = micros(d.of.used.isEmpty ? "0" : d.of.used), used <= sum else { return "用掉的不能比金額多" }
            let name = d.of.name.trimmingCharacters(in: .whitespaces), id = d.of.id.trimmingCharacters(in: .whitespaces)
            bill.upsertGrant(CreditGrant(id: old?.id ?? UUID().uuidString, name: name.isEmpty ? "抵免額" : name, source: all[d.of.source], currency: currency, original_micros: sum, granted_on: d.of.from, expires_on: d.of.to, gcp_credit_id: id.isEmpty ? nil : id, baseline_consumed_micros: used, notes: d.of.notes))
            return nil
        }
        return f
    }

    static func due(_ old: RecurringGrantRule?, _ bill: GcpBillingStore) -> Form {
        let currency = old?.currency ?? bill.config.currency
        let d = Draft((name: old?.name ?? "", sum: old.map { String(format: "%.2f", Double($0.amount_micros) / 1e6) } ?? "", day: Int(old?.day_of_month ?? 1), months: Int(old?.valid_months ?? 12), on: old?.enabled ?? true))
        let f = Form(old == nil ? "每月自動入帳" : "改自動入帳")
        f.rows = { [.write("due.name", "名稱", hint: "每月抵免額", { MainActor.assumeIsolated { d.of.name } }) { d.of.name = $0 }, .write("due.sum", "金額 \(currency)", hint: "100.00", { MainActor.assumeIsolated { d.of.sum } }) { d.of.sum = $0 },
                    .step("due.day", "入帳日", d.of.day, in: 1...28, "號") { d.of.day = $0 }, .step("due.months", "能用", d.of.months, in: 1...36, "個月") { d.of.months = $0 }, .flip("due.on", "自動入帳", d.of.on) { d.of.on = $0 }] }
        f.save = {
            guard let sum = micros(d.of.sum), sum > 0 else { return "金額要是大於 0 的數字" }
            let name = d.of.name.trimmingCharacters(in: .whitespaces)
            bill.upsertRule(RecurringGrantRule(id: old?.id ?? UUID().uuidString, name: name.isEmpty ? "每月抵免額" : name, amount_micros: sum, currency: currency, day_of_month: UInt8(d.of.day), valid_months: UInt8(d.of.months), enabled: d.of.on))
            return nil
        }
        return f
    }

    static let newRule = "新的提醒"
    /// A rule over any measurement there is.
    static func rule(_ old: Rule?, _ store: MonitorStore) -> Form {
        let all = store.figures.filter { $0.unit != "minutes" }
        let first = old?.measure ?? all.first?.id ?? "cpu"
        let d = Draft((measure: first, over: old?.over ?? !first.hasPrefix("disk."), limit: "", seconds: old?.seconds ?? 30, does: old?.does ?? .notify))
        /// What is written stands in the unit people read: a share in percent of the whole, sums of bytes in GB, speeds in MB.
        func scale(_ id: String) -> (Double, String) { switch store.measure(id)?.unit { case "bytes": (1_073_741_824, "GB"); case "rate": (1_048_576, "MB/s"); case "celsius": (1, "°C"); case "percent": (1, "%"); case let u?: (1, u.hasPrefix("money:") ? String(u.dropFirst(6)) : u); case nil: (1, "") } }
        func fill() {
            let k = scale(d.of.measure).0, m = store.measure(d.of.measure), now = store.readings[d.of.measure]?.value ?? 0
            let v = m?.most.map { d.of.over ? $0 * 0.9 : $0 * 0.1 } ?? (d.of.over ? now * 2 : now / 2)
            d.of.limit = (v / k).formatted(.number.precision(.significantDigits(1...3)).grouping(.never))
        }
        if let old { d.of.limit = (old.limit / scale(old.measure).0).formatted(.number.precision(.fractionLength(0...2)).grouping(.never)) } else { fill() }
        let f = Form(old == nil ? newRule : "改提醒")
        f.rows = {
            let (_, unit) = scale(d.of.measure)
            return [.choose("rule.measure", "看著", all.map(\.name), all.firstIndex { $0.id == d.of.measure } ?? 0) { d.of.measure = all[$0].id; d.of.over = all[$0].shape != .split; fill() },
                    .pick("rule.over", "在它", ["超過", "低於"], d.of.over ? 0 : 1) { d.of.over = $0 == 0; fill() },
                    .write("rule.limit", unit.isEmpty ? "多少" : "多少 \(unit)", { MainActor.assumeIsolated { d.of.limit } }) { d.of.limit = $0 },
                    .step("rule.seconds", "連續", d.of.seconds, by: 10, in: 0...3600, "秒") { d.of.seconds = $0 },
                    .pick("rule.does", "就", Rule.Does.allCases.map(\.name), Rule.Does.allCases.firstIndex(of: d.of.does) ?? 0) { d.of.does = Rule.Does.allCases[$0] }]
        }
        f.save = {
            guard let v = Double(d.of.limit.replacingOccurrences(of: ",", with: "")), v.isFinite else { return "多少要是數字" }
            let new = Rule(id: old?.id ?? UUID().uuidString, measure: d.of.measure, over: d.of.over, limit: v * scale(d.of.measure).0, seconds: d.of.seconds, does: d.of.does, on: old?.on ?? true)
            if let i = store.rules.firstIndex(where: { $0.id == new.id }) { store.rules[i] = new } else { store.rules.append(new) }
            return nil
        }
        if let old { f.drop = { store.rules.removeAll { $0.id == old.id } } }
        return f
    }

    /// A measurement of one's own.
    static func own(_ old: OwnMeasure?, _ store: MonitorStore) -> Form {
        let d = Draft(old ?? OwnMeasure()), most = Draft(old?.most.map { "\($0)" } ?? "")
        let f = Form(old == nil ? "自己加一個" : "改 \(old!.name)")
        f.note = old.flatMap { store.faults[$0.id] } ?? ""
        f.bad = !f.note.isEmpty
        f.rows = {
            let hint = switch d.of.kind { case .command: "ls ~/Downloads | wc -l"; case .file: "~/orders.json"; case .address: "https://example.com/count.json" }
            return [.write("own.name", "名稱", hint: "下載裡有幾個", { MainActor.assumeIsolated { d.of.name } }) { d.of.name = $0 }, .write("own.unit", "單位", hint: "個", { MainActor.assumeIsolated { d.of.unit } }) { d.of.unit = $0 },
                    .pick("own.kind", "從哪裡", OwnMeasure.Kind.allCases.map(\.name), OwnMeasure.Kind.allCases.firstIndex(of: d.of.kind) ?? 0) { d.of.kind = OwnMeasure.Kind.allCases[$0] },
                    .write("own.from", d.of.kind.name, hint: hint, { MainActor.assumeIsolated { d.of.from } }) { d.of.from = $0 }, .step("own.every", "每隔", Int(d.of.every), by: d.of.every < 60 ? 5 : 60, in: 5...3600, "秒") { d.of.every = Double($0) },
                    .step("own.wait", "最多等", Int(d.of.wait), in: 1...30, "秒") { d.of.wait = Double($0) }, .write("own.most", "最大值", hint: "可以不填", { MainActor.assumeIsolated { most.of } }) { most.of = $0 },
                    .act("own.try", "試一次", "試試看") {
                        let m = d.of
                        (f.note, f.bad) = ("…", false)
                        Task {
                            do { let r = try await m.read(); (f.note, f.bad) = (r.prefix(3).map { store.say($0.reading.value ?? 0, $0.measure.unit) }.joined(separator: "，"), false) }
                            catch { (f.note, f.bad) = (error.localizedDescription, true) }
                        }
                    }]
        }
        f.save = {
            d.of.name = d.of.name.trimmingCharacters(in: .whitespaces)
            d.of.most = Double(most.of)
            guard !d.of.name.isEmpty else { return "給它一個名稱" }
            guard !d.of.from.trimmingCharacters(in: .whitespaces).isEmpty else { return "還沒寫\(d.of.kind.name)" }
            store.save(own: d.of)
            return nil
        }
        if let old { f.drop = { store.drop(own: old.id) } }
        return f
    }
}
