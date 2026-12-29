use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::date::{CivilDate, YearMonth};
use crate::gcp_models::{
    BqCreditConsumption, CreditGrant, CreditGrantStatus, CreditGrantView, CreditSource,
    DailySpendPoint, GcpAlertSeverity, GcpBillingAlert, GcpLedgerState,
    GcpMonthlyReport, Micros, MonthDataSource, ProjectCostBreakdown, RecurringGrantRule,
    ServiceCostBreakdown, SkuCostRow, UsageLineItem, MICROS_PER_UNIT,
};

pub fn format_money(micros: Micros, currency: &str) -> String {
    let negative = micros < 0;
    let abs = micros.unsigned_abs();
    let cents = (abs + 5_000) / 10_000; // round half-up to 2 decimals
    let whole = cents / 100;
    let frac = cents % 100;
    let prefix = meownitor_scene::unit::sign(currency);
    let sign = if negative { "-" } else { "" };
    format!("{sign}{prefix}{}.{frac:02}", format_with_commas(whole))
}

fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        let rem = s.len() - i;
        if i > 0 && rem % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn classify_service_category(service_name: &str) -> &'static str {
    let lower = service_name.to_ascii_lowercase();
    if lower.contains("compute")
        || lower.contains("kubernetes")
        || lower.contains("cloud run")
        || lower.contains("app engine")
        || lower.contains("functions")
    {
        "伺服器"
    } else if lower.contains("vertex")
        || lower.contains("gemini")
        || lower.contains("generative")
        || lower.contains("ai ")
        || lower.contains("ml ")
    {
        "AI"
    } else if lower.contains("storage")
        || lower.contains("filestore")
        || lower.contains("artifact")
    {
        "儲存"
    } else if lower.contains("network")
        || lower.contains("dns")
        || lower.contains("load balancing")
        || lower.contains("cdn")
        || lower.contains("vpc")
    {
        "網路"
    } else if lower.contains("sql")
        || lower.contains("bigquery")
        || lower.contains("firestore")
        || lower.contains("spanner")
        || lower.contains("redis")
        || lower.contains("bigtable")
    {
        "資料庫"
    } else if lower.contains("logging") || lower.contains("monitoring") || lower.contains("trace") {
        "監看"
    } else {
        "其他"
    }
}

/// Idempotently creates monthly credit grants from enabled recurring rules whenever their
/// issuance date (`day_of_month`) has arrived up through `today`.
pub fn materialize_recurring_grants(
    grants: &mut Vec<CreditGrant>,
    rules: &[RecurringGrantRule],
    today: CivilDate,
) -> bool {
    let mut changed = false;
    let current_ym = today.year_month();

    for rule in rules.iter().filter(|r| r.enabled && r.amount_micros > 0) {
        let day = rule.day_of_month.clamp(1, 28);
        let issue_date = CivilDate {
            year: current_ym.year,
            month: current_ym.month,
            day,
        };
        if today < issue_date {
            continue;
        }

        let deterministic_id = format!("rule:{}:{}", rule.id, current_ym.format());
        let already_exists = grants.iter().any(|g| {
            if g.id == deterministic_id {
                return true;
            }
            // Avoid duplicating a manually-recorded or synced monthly grant with same name & month
            if g.source == CreditSource::MonthlyBenefit && g.name == rule.name {
                if let Some(gd) = CivilDate::parse(&g.granted_on) {
                    return gd.year_month() == current_ym;
                }
            }
            false
        });

        if !already_exists {
            let expires = issue_date.add_months(rule.valid_months.max(1) as i32);
            grants.push(CreditGrant {
                id: deterministic_id,
                name: rule.name.clone(),
                source: CreditSource::MonthlyBenefit,
                currency: rule.currency.clone(),
                original_micros: rule.amount_micros,
                granted_on: issue_date.format(),
                expires_on: expires.format(),
                gcp_credit_id: None,
                baseline_consumed_micros: 0,
                notes: "每月自動入帳".to_string(),
            });
            changed = true;
        }
    }

    changed
}

/// Pure deterministic computation of the full monthly GCP billing & credit settlement report.
pub fn compute_monthly_report(
    state: &GcpLedgerState,
    billing_month_str: &str,
    today: CivilDate,
) -> GcpMonthlyReport {
    let target_ym = YearMonth::parse(billing_month_str).unwrap_or_else(|| today.year_month());
    let ym_key = target_ym.format();
    let month_start = target_ym.first_day();
    let month_end = target_ym.last_day();

    // Collect available months (synced + months where grants were issued + current month)
    let mut month_set = BTreeSet::new();
    month_set.insert(today.year_month().format());
    month_set.insert(ym_key.clone());
    for sm in &state.synced_months {
        if YearMonth::parse(&sm.billing_month).is_some() {
            month_set.insert(sm.billing_month.clone());
        }
    }
    for g in &state.grants {
        if let Some(d) = CivilDate::parse(&g.granted_on) {
            month_set.insert(d.year_month().format());
        }
    }
    let available_months: Vec<String> = month_set.into_iter().rev().collect();

    let synced_opt = state
        .synced_months
        .iter()
        .find(|m| m.billing_month == ym_key);
    let data_source = synced_opt
        .map(|s| s.source.clone())
        .unwrap_or(MonthDataSource::Empty);
    let usage_items: &[UsageLineItem] = synced_opt.map(|s| s.usage_items.as_slice()).unwrap_or(&[]);
    let daily_trend: Vec<DailySpendPoint> = synced_opt
        .map(|s| s.daily_trend.clone())
        .unwrap_or_default();
    let bq_credits: &[BqCreditConsumption] = synced_opt
        .map(|s| s.credit_consumptions.as_slice())
        .unwrap_or(&[]);

    // Aggregate usage totals
    let mut gross_spend_micros: Micros = 0;
    let mut discounts_micros: Micros = 0;
    let mut total_reported_promo_credits: Micros = 0;

    // Group by service & project
    let mut service_map: BTreeMap<String, Vec<&UsageLineItem>> = BTreeMap::new();
    let mut project_map: BTreeMap<String, (String, Micros, Micros, Micros)> = BTreeMap::new();

    for item in usage_items {
        let gross = item.gross_micros.max(0);
        let disc = item.discount_micros.max(0);
        let cred = item.promo_credit_micros.max(0);

        gross_spend_micros = gross_spend_micros.saturating_add(gross);
        discounts_micros = discounts_micros.saturating_add(disc);
        total_reported_promo_credits = total_reported_promo_credits.saturating_add(cred);

        service_map
            .entry(item.service_name.clone())
            .or_default()
            .push(item);

        let proj = project_map.entry(item.project_id.clone()).or_insert_with(|| {
            (
                if item.project_name.is_empty() {
                    item.project_id.clone()
                } else {
                    item.project_name.clone()
                },
                0,
                0,
                0,
            )
        });
        proj.1 = proj.1.saturating_add(gross);
        proj.2 = proj.2.saturating_add(disc);
        proj.3 = proj.3.saturating_add(cred);
    }

    // Build exact per-credit map from BigQuery consumption records
    let mut bq_credit_map: HashMap<&str, &BqCreditConsumption> = HashMap::new();
    for bc in bq_credits {
        bq_credit_map.insert(bc.gcp_credit_id.as_str(), bc);
    }

    // Sort grants by FIFO expiry order (earliest expires_on first)
    let mut sorted_grants: Vec<&CreditGrant> = state.grants.iter().collect();
    sorted_grants.sort_by(|a, b| {
        a.expires_on
            .cmp(&b.expires_on)
            .then_with(|| a.granted_on.cmp(&b.granted_on))
            .then_with(|| a.id.cmp(&b.id))
    });

    // Step 1: Apply exact BigQuery credit attribution + baseline calibration
    let mut grant_before: Vec<Micros> = Vec::with_capacity(sorted_grants.len());
    let mut grant_this_month: Vec<Micros> = Vec::with_capacity(sorted_grants.len());
    let mut attributed_this_month: Micros = 0;

    for g in &sorted_grants {
        let mut before = g.baseline_consumed_micros.max(0);
        let mut this_m: Micros = 0;

        if let Some(ref gcp_id) = g.gcp_credit_id {
            if let Some(bc) = bq_credit_map.get(gcp_id.as_str()) {
                before = before.saturating_add(bc.consumed_before_month_micros.max(0));
                this_m = bc.consumed_this_month_micros.max(0);
            }
        }
        // Clamp to grant original amount
        let orig = g.original_micros.max(0);
        before = before.min(orig);
        this_m = this_m.min(orig.saturating_sub(before));

        attributed_this_month = attributed_this_month.saturating_add(this_m);
        grant_before.push(before);
        grant_this_month.push(this_m);
    }

    // Step 2: FIFO deduction for any unattributed promotional credit deduction this month
    let mut unattributed = total_reported_promo_credits.saturating_sub(attributed_this_month);
    if unattributed > 0 {
        for (idx, g) in sorted_grants.iter().enumerate() {
            if unattributed <= 0 {
                break;
            }
            let granted = CivilDate::parse(&g.granted_on).unwrap_or(month_start);
            let expires = CivilDate::parse(&g.expires_on).unwrap_or(month_end);
            // Eligible if grant overlaps target billing month and hasn't expired before month start
            if granted > month_end || expires < month_start {
                continue;
            }
            let available = g
                .original_micros
                .max(0)
                .saturating_sub(grant_before[idx])
                .saturating_sub(grant_this_month[idx]);
            if available <= 0 {
                continue;
            }
            let take = unattributed.min(available);
            grant_this_month[idx] = grant_this_month[idx].saturating_add(take);
            unattributed = unattributed.saturating_sub(take);
        }
    }

    let credits_deducted_micros = if total_reported_promo_credits > 0 {
        total_reported_promo_credits
    } else {
        grant_this_month.iter().copied().sum::<Micros>()
    };
    let net_payable_micros = gross_spend_micros
        .saturating_sub(discounts_micros)
        .saturating_sub(credits_deducted_micros)
        .max(0);

    // Step 3: Build CreditGrantView rows & aggregate remaining/granted KPIs
    let mut grant_views: Vec<CreditGrantView> = Vec::with_capacity(sorted_grants.len());
    let mut granted_this_month_views: Vec<CreditGrantView> = Vec::new();
    let mut total_remaining_credit_micros: Micros = 0;
    let mut total_original_active_credit_micros: Micros = 0;
    let mut granted_this_month_micros: Micros = 0;

    for (idx, g) in sorted_grants.iter().enumerate() {
        let orig = g.original_micros.max(0);
        let before = grant_before[idx];
        let this_m = grant_this_month[idx];
        let remaining = orig.saturating_sub(before).saturating_sub(this_m).max(0);
        let granted_date = CivilDate::parse(&g.granted_on).unwrap_or(today);
        let expires_date = CivilDate::parse(&g.expires_on).unwrap_or(today);
        let days_until_expiry = today.days_until(expires_date);
        let is_granted_this_month = granted_date.year_month() == target_ym;

        let status = if days_until_expiry < 0 {
            CreditGrantStatus::Expired
        } else if remaining == 0 {
            CreditGrantStatus::Depleted
        } else if days_until_expiry <= state.config.expiring_soon_days as i64 {
            CreditGrantStatus::ExpiringSoon
        } else {
            CreditGrantStatus::Active
        };

        let remaining_percent = if orig > 0 {
            (remaining as f64 / orig as f64) * 100.0
        } else {
            0.0
        };

        let view = CreditGrantView {
            id: g.id.clone(),
            name: g.name.clone(),
            source: g.source.clone(),
            currency: g.currency.clone(),
            original_micros: orig,
            consumed_before_month_micros: before,
            consumed_this_month_micros: this_m,
            remaining_micros: remaining,
            remaining_percent,
            granted_on: g.granted_on.clone(),
            expires_on: g.expires_on.clone(),
            days_until_expiry,
            is_granted_this_month,
            status,
            gcp_credit_id: g.gcp_credit_id.clone(),
            notes: g.notes.clone(),
        };

        if matches!(status, CreditGrantStatus::Active | CreditGrantStatus::ExpiringSoon) {
            total_remaining_credit_micros = total_remaining_credit_micros.saturating_add(remaining);
            total_original_active_credit_micros =
                total_original_active_credit_micros.saturating_add(orig);
        }
        if is_granted_this_month {
            granted_this_month_micros = granted_this_month_micros.saturating_add(orig);
            granted_this_month_views.push(view.clone());
        }
        grant_views.push(view);
    }

    // Step 4: Service & Project breakdowns sorted descending by gross spend
    let mut services: Vec<ServiceCostBreakdown> = service_map
        .into_iter()
        .map(|(service_name, items)| {
            let mut s_gross: Micros = 0;
            let mut s_disc: Micros = 0;
            let mut s_cred: Micros = 0;
            let mut skus: Vec<SkuCostRow> = Vec::with_capacity(items.len());

            for it in items {
                let g = it.gross_micros.max(0);
                let d = it.discount_micros.max(0);
                let c = it.promo_credit_micros.max(0);
                let n = g.saturating_sub(d).saturating_sub(c).max(0);
                s_gross = s_gross.saturating_add(g);
                s_disc = s_disc.saturating_add(d);
                s_cred = s_cred.saturating_add(c);
                skus.push(SkuCostRow {
                    project_name: if it.project_name.is_empty() {
                        it.project_id.clone()
                    } else {
                        it.project_name.clone()
                    },
                    sku_id: it.sku_id.clone(),
                    sku_description: it.sku_description.clone(),
                    usage_amount: it.usage_amount,
                    usage_unit: it.usage_unit.clone(),
                    gross_micros: g,
                    discount_micros: d,
                    credit_micros: c,
                    net_micros: n,
                });
            }
            skus.sort_by(|a, b| b.gross_micros.cmp(&a.gross_micros));
            let s_net = s_gross.saturating_sub(s_disc).saturating_sub(s_cred).max(0);
            let share = if gross_spend_micros > 0 {
                (s_gross as f64 / gross_spend_micros as f64) * 100.0
            } else {
                0.0
            };

            ServiceCostBreakdown {
                category_label: classify_service_category(&service_name).to_string(),
                service_name,
                gross_micros: s_gross,
                discount_micros: s_disc,
                credit_micros: s_cred,
                net_micros: s_net,
                share_percent: share,
                sku_count: skus.len(),
                skus,
            }
        })
        .collect();
    services.sort_by(|a, b| b.gross_micros.cmp(&a.gross_micros));

    let mut projects: Vec<ProjectCostBreakdown> = project_map
        .into_iter()
        .map(|(project_id, (project_name, g, d, c))| {
            let n = g.saturating_sub(d).saturating_sub(c).max(0);
            let share = if gross_spend_micros > 0 {
                (g as f64 / gross_spend_micros as f64) * 100.0
            } else {
                0.0
            };
            ProjectCostBreakdown {
                project_id,
                project_name,
                gross_micros: g,
                discount_micros: d,
                credit_micros: c,
                net_micros: n,
                share_percent: share,
            }
        })
        .collect();
    projects.sort_by(|a, b| b.gross_micros.cmp(&a.gross_micros));

    // Step 5: Burn rate, month-end projection & runway days
    let total_days_in_month = target_ym.days_count() as i64;
    let elapsed_days = if target_ym == today.year_month() {
        (today.day as i64).clamp(1, total_days_in_month)
    } else {
        total_days_in_month
    };
    let daily_burn_micros = if elapsed_days > 0 {
        gross_spend_micros / elapsed_days
    } else {
        0
    };
    let remaining_days_in_month = (total_days_in_month - elapsed_days).max(0);
    let projected_extra_spend = daily_burn_micros.saturating_mul(remaining_days_in_month);
    let projected_month_end_gross_micros = gross_spend_micros.saturating_add(projected_extra_spend);
    let projected_month_end_net_micros = net_payable_micros
        .saturating_add(projected_extra_spend.saturating_sub(total_remaining_credit_micros).max(0));

    let estimated_runway_days = if daily_burn_micros > 0 && total_remaining_credit_micros > 0 {
        Some((total_remaining_credit_micros / daily_burn_micros).min(9999) as u32)
    } else {
        None
    };

    // Step 6: Evaluate billing alerts
    let currency = &state.config.currency;
    let mut alerts: Vec<GcpBillingAlert> = Vec::new();
    if state.config.alert_on_net_payable && net_payable_micros > 0 {
        alerts.push(GcpBillingAlert {
            code: "net_payable_nonzero".to_string(),
            severity: GcpAlertSeverity::Critical,
            title: "要自己付錢了".to_string(),
            message: format!(
                "這個月 {}",
                format_money(net_payable_micros, currency)
            ),
        });
    }
    if state.config.low_credit_alert_micros > 0
        && total_remaining_credit_micros < state.config.low_credit_alert_micros
    {
        alerts.push(GcpBillingAlert {
            code: "low_credit_balance".to_string(),
            severity: GcpAlertSeverity::Warning,
            title: "抵免額快用完".to_string(),
            message: format!(
                "剩 {}，低於 {}",
                format_money(total_remaining_credit_micros, currency),
                format_money(state.config.low_credit_alert_micros, currency)
            ),
        });
    }
    for gv in &grant_views {
        if gv.status == CreditGrantStatus::ExpiringSoon && gv.remaining_micros > 0 {
            alerts.push(GcpBillingAlert {
                code: format!("expiring:{}", gv.id),
                severity: GcpAlertSeverity::Warning,
                title: "抵免額快到期".to_string(),
                message: format!(
                    "{} 剩 {}，{} 到期，還有 {} 天",
                    gv.name,
                    format_money(gv.remaining_micros, &gv.currency),
                    gv.expires_on,
                    gv.days_until_expiry
                ),
            });
        }
    }

    GcpMonthlyReport {
        billing_month: ym_key,
        as_of_date: today.format(),
        currency: state.config.currency.clone(),
        billing_account_id: state.config.billing_account_id.clone(),
        billing_account_name: state.config.billing_account_name.clone(),
        data_source,
        last_sync_at_epoch: state.last_sync_at_epoch,
        last_sync_error: state.last_sync_error.clone(),
        bigquery_configured: state.config.has_bigquery_target(),
        total_remaining_credit_micros,
        total_original_active_credit_micros,
        granted_this_month_micros,
        gross_spend_this_month_micros: gross_spend_micros,
        discounts_this_month_micros: discounts_micros,
        credits_deducted_this_month_micros: credits_deducted_micros,
        net_payable_this_month_micros: net_payable_micros,
        daily_burn_micros,
        projected_month_end_gross_micros,
        projected_month_end_net_micros,
        estimated_runway_days,
        granted_this_month: granted_this_month_views,
        grants: grant_views,
        services,
        projects,
        daily_trend,
        alerts,
        available_months,
    }
}

/// Export monthly SKU breakdown to RFC-4180 CSV.
pub fn report_to_csv(report: &GcpMonthlyReport) -> String {
    let mut out = String::from(
        "BillingMonth,Service,Category,Project,SKU,UsageAmount,UsageUnit,Gross,Discount,CreditDeducted,NetPayable,Currency\n",
    );
    for svc in &report.services {
        for sku in &svc.skus {
            let line = format!(
                "{},{},{},{},{},{:.4},{},{:.2},{:.2},{:.2},{:.2},{}\n",
                csv_escape(&report.billing_month),
                csv_escape(&svc.service_name),
                csv_escape(&svc.category_label),
                csv_escape(&sku.project_name),
                csv_escape(&sku.sku_description),
                sku.usage_amount,
                csv_escape(&sku.usage_unit),
                sku.gross_micros as f64 / MICROS_PER_UNIT as f64,
                sku.discount_micros as f64 / MICROS_PER_UNIT as f64,
                sku.credit_micros as f64 / MICROS_PER_UNIT as f64,
                sku.net_micros as f64 / MICROS_PER_UNIT as f64,
                csv_escape(&report.currency),
            );
            out.push_str(&line);
        }
    }
    out
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gcp_models::{GcpConfig, SyncedMonthData};

    /// A made-up ledger with one month of use: a credit used up, one begun and one new.
    fn made_up_state() -> GcpLedgerState {
        let whole = |n: i64| n * MICROS_PER_UNIT;
        let grant = |id: &str, source, amount, on: &str, until: &str| CreditGrant {
            id: id.into(),
            name: id.into(),
            source,
            currency: "USD".into(),
            original_micros: whole(amount),
            granted_on: on.into(),
            expires_on: until.into(),
            gcp_credit_id: Some(format!("credit-{id}")),
            baseline_consumed_micros: 0,
            notes: String::new(),
        };
        let used = |project: &str, service: &str, amount| UsageLineItem {
            billing_month: "2026-12".into(),
            project_id: project.into(),
            project_name: project.into(),
            service_name: service.into(),
            sku_id: format!("{project}-{service}"),
            sku_description: service.into(),
            usage_amount: 1.0,
            usage_unit: "month".into(),
            gross_micros: whole(amount),
            promo_credit_micros: whole(amount),
            discount_micros: 0,
            currency: "USD".into(),
        };
        let taken = |id: &str, before, now| BqCreditConsumption {
            gcp_credit_id: format!("credit-{id}"),
            credit_full_name: id.into(),
            consumed_before_month_micros: whole(before),
            consumed_this_month_micros: whole(now),
            consumed_total_micros: whole(before + now),
        };
        GcpLedgerState {
            schema_version: 1,
            config: GcpConfig { low_credit_alert_micros: whole(1_000), ..GcpConfig::default() },
            grants: vec![
                grant("new", CreditSource::MonthlyBenefit, 2_000, "2026-12-05", "2027-12-05"),
                grant("begun", CreditSource::MonthlyBenefit, 1_000, "2026-11-05", "2027-11-05"),
                grant("trial", CreditSource::FreeTrial, 800, "2026-10-01", "2027-01-01"),
            ],
            recurring_rules: vec![],
            synced_months: vec![SyncedMonthData {
                billing_month: "2026-12".into(),
                source: MonthDataSource::SnapshotBaseline,
                synced_at_epoch: 0,
                usage_items: vec![
                    used("shop", "Vertex AI", 500),
                    used("weather", "Vertex AI", 100),
                    used("shop", "Gemini API", 400),
                    used("shop", "Compute Engine", 200),
                ],
                daily_trend: vec![],
                credit_consumptions: vec![taken("trial", 300, 500), taken("begun", 0, 700), taken("new", 0, 0)],
            }],
            last_sync_at_epoch: None,
            last_sync_error: None,
        }
    }

    #[test]
    fn fifo_deduction_consumes_earliest_expiring_grant_first_and_spills_cleanly() {
        let mut state = made_up_state();
        state.grants = vec![
            CreditGrant {
                id: "later".into(),
                name: "Dec Grant".into(),
                source: CreditSource::MonthlyBenefit,
                currency: "USD".into(),
                original_micros: 3_000 * MICROS_PER_UNIT,
                granted_on: "2026-12-18".into(),
                expires_on: "2027-12-18".into(),
                gcp_credit_id: None,
                baseline_consumed_micros: 0,
                notes: String::new(),
            },
            CreditGrant {
                id: "earlier".into(),
                name: "Nov Grant".into(),
                source: CreditSource::MonthlyBenefit,
                currency: "USD".into(),
                original_micros: 1_000 * MICROS_PER_UNIT,
                granted_on: "2026-11-18".into(),
                expires_on: "2027-11-18".into(),
                gcp_credit_id: None,
                baseline_consumed_micros: 0,
                notes: String::new(),
            },
        ];
        state.synced_months = vec![SyncedMonthData {
            billing_month: "2026-12".into(),
            source: MonthDataSource::BigQueryLive,
            synced_at_epoch: 100,
            usage_items: vec![UsageLineItem {
                billing_month: "2026-12".into(),
                project_id: "p1".into(),
                project_name: "Prod".into(),
                service_name: "Compute Engine".into(),
                sku_id: "vm-1".into(),
                sku_description: "N2 Core".into(),
                usage_amount: 100.0,
                usage_unit: "hour".into(),
                gross_micros: 1_500 * MICROS_PER_UNIT,
                promo_credit_micros: 1_500 * MICROS_PER_UNIT,
                discount_micros: 0,
                currency: "USD".into(),
            }],
            daily_trend: vec![],
            credit_consumptions: vec![],
        }];

        let report = compute_monthly_report(
            &state,
            "2026-12",
            CivilDate {
                year: 2026,
                month: 12,
                day: 20,
            },
        );

        assert_eq!(report.grants[0].id, "earlier");
        assert_eq!(report.grants[0].consumed_this_month_micros, 1_000 * MICROS_PER_UNIT);
        assert_eq!(report.grants[0].remaining_micros, 0);
        assert_eq!(report.grants[0].status, CreditGrantStatus::Depleted);

        assert_eq!(report.grants[1].id, "later");
        assert_eq!(report.grants[1].consumed_this_month_micros, 500 * MICROS_PER_UNIT);
        assert_eq!(report.grants[1].remaining_micros, 2_500 * MICROS_PER_UNIT);
        assert_eq!(report.total_remaining_credit_micros, 2_500 * MICROS_PER_UNIT);
        assert_eq!(report.granted_this_month_micros, 3_000 * MICROS_PER_UNIT);
        assert_eq!(report.net_payable_this_month_micros, 0);
    }

    #[test]
    fn recurring_grant_materialization_is_idempotent_and_respects_day_of_month() {
        let rules = vec![RecurringGrantRule {
            id: "monthly".into(),
            name: "Monthly".into(),
            amount_micros: 2_000 * MICROS_PER_UNIT,
            currency: "USD".into(),
            day_of_month: 18,
            valid_months: 12,
            enabled: true,
        }];
        let mut grants = Vec::new();

        // Before the 18th -> should NOT materialize
        let changed_early = materialize_recurring_grants(
            &mut grants,
            &rules,
            CivilDate { year: 2027, month: 1, day: 17 },
        );
        assert!(!changed_early);
        assert!(grants.is_empty());

        // On the 18th -> materializes once
        let changed_on = materialize_recurring_grants(
            &mut grants,
            &rules,
            CivilDate { year: 2027, month: 1, day: 18 },
        );
        assert!(changed_on);
        assert_eq!(grants.len(), 1);
        assert_eq!(grants[0].granted_on, "2027-01-18");
        assert_eq!(grants[0].expires_on, "2028-01-18");

        // Re-running on Jan 25 -> strictly idempotent
        let changed_again = materialize_recurring_grants(
            &mut grants,
            &rules,
            CivilDate { year: 2027, month: 1, day: 25 },
        );
        assert!(!changed_again);
        assert_eq!(grants.len(), 1);
    }

    #[test]
    fn a_month_adds_up() {
        let state = made_up_state();
        let report = compute_monthly_report(
            &state,
            "2026-12",
            CivilDate { year: 2026, month: 12, day: 21 },
        );
        // all of the new one and what is left of the one begun
        assert_eq!(report.total_remaining_credit_micros, 2_300 * MICROS_PER_UNIT);
        assert_eq!(report.granted_this_month_micros, 2_000 * MICROS_PER_UNIT);
        assert_eq!(report.gross_spend_this_month_micros, 1_200 * MICROS_PER_UNIT);
        assert_eq!(report.net_payable_this_month_micros, 0);
        assert_eq!(report.services[0].service_name, "Vertex AI");
        assert_eq!(report.services[2].category_label, "伺服器");
    }

    #[test]
    fn net_payable_and_expiring_soon_trigger_alerts() {
        let mut state = made_up_state();
        state.grants = vec![CreditGrant {
            id: "soon".into(),
            name: "Expiring Credit".into(),
            source: CreditSource::Promotional,
            currency: "USD".into(),
            original_micros: 500 * MICROS_PER_UNIT,
            granted_on: "2026-01-01".into(),
            expires_on: "2027-01-05".into(),
            gcp_credit_id: None,
            baseline_consumed_micros: 0,
            notes: String::new(),
        }];
        state.synced_months = vec![SyncedMonthData {
            billing_month: "2026-12".into(),
            source: MonthDataSource::BigQueryLive,
            synced_at_epoch: 100,
            usage_items: vec![UsageLineItem {
                billing_month: "2026-12".into(),
                project_id: "p1".into(),
                project_name: "Prod".into(),
                service_name: "Compute Engine".into(),
                sku_id: "vm".into(),
                sku_description: "VM".into(),
                usage_amount: 10.0,
                usage_unit: "h".into(),
                gross_micros: 200 * MICROS_PER_UNIT,
                promo_credit_micros: 120 * MICROS_PER_UNIT,
                discount_micros: 0,
                currency: "USD".into(),
            }],
            daily_trend: vec![],
            credit_consumptions: vec![],
        }];

        let report = compute_monthly_report(
            &state,
            "2026-12",
            CivilDate { year: 2026, month: 12, day: 30 },
        );
        assert_eq!(report.net_payable_this_month_micros, 80 * MICROS_PER_UNIT);
        assert!(report.alerts.iter().any(|a| a.code == "net_payable_nonzero"));
        assert!(report.alerts.iter().any(|a| a.code == "low_credit_balance"));
        assert!(report.alerts.iter().any(|a| a.code == "expiring:soon"));
    }
}
