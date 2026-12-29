use serde::{Deserialize, Serialize};

/// Exact currency amount in micro-units: 1_000_000 micros == 1.00 currency unit.
pub type Micros = i64;
pub const MICROS_PER_UNIT: i64 = 1_000_000;

pub fn amount_to_micros(v: f64) -> Micros {
    if !v.is_finite() {
        return 0;
    }
    (v * MICROS_PER_UNIT as f64).round() as i64
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GcpAuthMode {
    Auto,
    AdcFile,
    GcloudCli,
}

impl Default for GcpAuthMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GcpConfig {
    pub billing_account_id: String,
    pub billing_account_name: String,
    pub currency: String,
    pub bq_project_id: String,
    pub bq_dataset: String,
    pub bq_table: String,
    pub bq_location: String,
    #[serde(default)]
    pub auth_mode: GcpAuthMode,
    #[serde(default)]
    pub gcloud_path: String,
    pub refresh_interval_minutes: u32,
    pub low_credit_alert_micros: Micros,
    pub alert_on_net_payable: bool,
    pub expiring_soon_days: u32,
    pub show_in_menu_bar: bool,
}

impl Default for GcpConfig {
    fn default() -> Self {
        Self {
            billing_account_id: String::new(),
            billing_account_name: String::new(),
            currency: "USD".to_string(),
            bq_project_id: String::new(),
            bq_dataset: String::new(),
            bq_table: String::new(),
            bq_location: "US".to_string(),
            auth_mode: GcpAuthMode::Auto,
            gcloud_path: String::new(),
            refresh_interval_minutes: 30,
            low_credit_alert_micros: 0,
            alert_on_net_payable: true,
            expiring_soon_days: 14,
            show_in_menu_bar: false,
        }
    }
}

impl GcpConfig {
    pub fn has_bigquery_target(&self) -> bool {
        !self.bq_project_id.trim().is_empty()
            && !self.bq_dataset.trim().is_empty()
            && !self.bq_table.trim().is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CreditSource {
    MonthlyBenefit,
    Promotional,
    FreeTrial,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreditGrant {
    pub id: String,
    pub name: String,
    pub source: CreditSource,
    pub currency: String,
    pub original_micros: Micros,
    /// `YYYY-MM-DD`
    pub granted_on: String,
    /// `YYYY-MM-DD`
    pub expires_on: String,
    /// Optional exact BigQuery `credits.id` for 1-to-1 attribution
    #[serde(default)]
    pub gcp_credit_id: Option<String>,
    /// Consumed amount accrued before BigQuery export started (calibration baseline)
    #[serde(default)]
    pub baseline_consumed_micros: Micros,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecurringGrantRule {
    pub id: String,
    pub name: String,
    pub amount_micros: Micros,
    pub currency: String,
    /// 1..=28
    pub day_of_month: u8,
    /// e.g. 12 months
    pub valid_months: u8,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UsageLineItem {
    pub billing_month: String,
    pub project_id: String,
    pub project_name: String,
    pub service_name: String,
    pub sku_id: String,
    pub sku_description: String,
    pub usage_amount: f64,
    pub usage_unit: String,
    pub gross_micros: Micros,
    /// Non-negative promotional credit deduction magnitude
    pub promo_credit_micros: Micros,
    /// Non-negative non-promotional discount (e.g. spend-based / CUD / SUD)
    pub discount_micros: Micros,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailySpendPoint {
    pub date: String,
    pub gross_micros: Micros,
    pub credit_micros: Micros,
    pub discount_micros: Micros,
    pub net_micros: Micros,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BqCreditConsumption {
    pub gcp_credit_id: String,
    pub credit_full_name: String,
    pub consumed_this_month_micros: Micros,
    pub consumed_before_month_micros: Micros,
    pub consumed_total_micros: Micros,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MonthDataSource {
    BigQueryLive,
    SnapshotBaseline,
    Empty,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncedMonthData {
    pub billing_month: String,
    pub source: MonthDataSource,
    pub synced_at_epoch: u64,
    pub usage_items: Vec<UsageLineItem>,
    pub daily_trend: Vec<DailySpendPoint>,
    pub credit_consumptions: Vec<BqCreditConsumption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GcpLedgerState {
    pub schema_version: u32,
    pub config: GcpConfig,
    pub grants: Vec<CreditGrant>,
    pub recurring_rules: Vec<RecurringGrantRule>,
    pub synced_months: Vec<SyncedMonthData>,
    pub last_sync_at_epoch: Option<u64>,
    pub last_sync_error: Option<String>,
}

impl Default for GcpLedgerState {
    fn default() -> Self {
        Self { schema_version: 1, config: GcpConfig::default(), grants: vec![], recurring_rules: vec![], synced_months: vec![], last_sync_at_epoch: None, last_sync_error: None }
    }
}

// MARK: - Computed View Models (Derived Purely on Read)

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CreditGrantStatus {
    Active,
    ExpiringSoon,
    Depleted,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreditGrantView {
    pub id: String,
    pub name: String,
    pub source: CreditSource,
    pub currency: String,
    pub original_micros: Micros,
    pub consumed_before_month_micros: Micros,
    pub consumed_this_month_micros: Micros,
    pub remaining_micros: Micros,
    pub remaining_percent: f64,
    pub granted_on: String,
    pub expires_on: String,
    pub days_until_expiry: i64,
    pub is_granted_this_month: bool,
    pub status: CreditGrantStatus,
    pub gcp_credit_id: Option<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkuCostRow {
    pub project_name: String,
    pub sku_id: String,
    pub sku_description: String,
    pub usage_amount: f64,
    pub usage_unit: String,
    pub gross_micros: Micros,
    pub discount_micros: Micros,
    pub credit_micros: Micros,
    pub net_micros: Micros,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ServiceCostBreakdown {
    pub service_name: String,
    pub category_label: String,
    pub gross_micros: Micros,
    pub discount_micros: Micros,
    pub credit_micros: Micros,
    pub net_micros: Micros,
    pub share_percent: f64,
    pub sku_count: usize,
    pub skus: Vec<SkuCostRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectCostBreakdown {
    pub project_id: String,
    pub project_name: String,
    pub gross_micros: Micros,
    pub discount_micros: Micros,
    pub credit_micros: Micros,
    pub net_micros: Micros,
    pub share_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GcpAlertSeverity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GcpBillingAlert {
    pub code: String,
    pub severity: GcpAlertSeverity,
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GcpMonthlyReport {
    pub billing_month: String,
    pub as_of_date: String,
    pub currency: String,
    pub billing_account_id: String,
    pub billing_account_name: String,
    pub data_source: MonthDataSource,
    pub last_sync_at_epoch: Option<u64>,
    pub last_sync_error: Option<String>,
    pub bigquery_configured: bool,

    // Headline KPIs
    pub total_remaining_credit_micros: Micros,
    pub total_original_active_credit_micros: Micros,
    pub granted_this_month_micros: Micros,
    pub gross_spend_this_month_micros: Micros,
    pub discounts_this_month_micros: Micros,
    pub credits_deducted_this_month_micros: Micros,
    pub net_payable_this_month_micros: Micros,

    // Burn & Forecast
    pub daily_burn_micros: Micros,
    pub projected_month_end_gross_micros: Micros,
    pub projected_month_end_net_micros: Micros,
    pub estimated_runway_days: Option<u32>,

    // Detailed Breakdowns
    pub granted_this_month: Vec<CreditGrantView>,
    pub grants: Vec<CreditGrantView>,
    pub services: Vec<ServiceCostBreakdown>,
    pub projects: Vec<ProjectCostBreakdown>,
    pub daily_trend: Vec<DailySpendPoint>,
    pub alerts: Vec<GcpBillingAlert>,
    pub available_months: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredBqTable {
    pub project_id: String,
    pub dataset_id: String,
    pub table_id: String,
    pub location: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoverBqResult {
    pub auth_ok: bool,
    pub auth_source: String,
    pub tables: Vec<DiscoveredBqTable>,
    pub error: Option<String>,
}
