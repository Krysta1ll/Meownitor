use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{json, Value};

use crate::date::{now_unix_secs, YearMonth};
use crate::gcp_models::{
    amount_to_micros, BqCreditConsumption, DailySpendPoint, DiscoverBqResult, DiscoveredBqTable,
    GcpAuthMode, GcpConfig, MonthDataSource, SyncedMonthData, UsageLineItem,
};

struct CachedToken {
    token: String,
    source: String,
    expires_at: Instant,
}

static TOKEN_CACHE: OnceLock<Mutex<Option<CachedToken>>> = OnceLock::new();

/// With `native-tls` alone `ureq` has no HTTPS at all: the connector has to be given to it.
fn http_agent() -> ureq::Agent {
    let tls = native_tls::TlsConnector::new().expect("the system's own TLS");
    ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(tls))
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(20))
        .timeout_write(Duration::from_secs(10))
        .user_agent("Meownitor/2.0")
        .build()
}

#[derive(Deserialize)]
struct AdcAuthorizedUser {
    #[serde(rename = "type")]
    cred_type: String,
    client_id: Option<String>,
    client_secret: Option<String>,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    expires_in: Option<u64>,
}

fn adc_path() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("GOOGLE_APPLICATION_CREDENTIALS") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return Some(p);
        }
    }
    let home = std::env::var("HOME").ok()?;
    let p = PathBuf::from(home).join(".config/gcloud/application_default_credentials.json");
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

fn fetch_token_from_adc() -> Result<(String, u64), String> {
    let path = adc_path().ok_or_else(|| {
        "找不到 gcloud 的登入檔，先在終端機執行 gcloud auth application-default login".to_string()
    })?;
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("讀不到 gcloud 的登入檔：{e}"))?;
    let adc: AdcAuthorizedUser = serde_json::from_str(&raw)
        .map_err(|e| format!("gcloud 的登入檔壞了：{e}"))?;

    if adc.cred_type != "authorized_user" {
        return Err(format!(
            "目前 ADC 類型為 `{}`，請改用 `gcloud auth application-default login` 登入個人帳號，或在設定選擇 gcloud CLI 模式。",
            adc.cred_type
        ));
    }
    let client_id = adc.client_id.ok_or("ADC 缺少 client_id")?;
    let client_secret = adc.client_secret.ok_or("ADC 缺少 client_secret")?;
    let refresh_token = adc.refresh_token.ok_or("ADC 缺少 refresh_token")?;

    let resp = http_agent()
        .post("https://oauth2.googleapis.com/token")
        .send_form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("refresh_token", refresh_token.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .map_err(|e| format!("Google 沒有接受這次登入：{e}"))?;

    let parsed: OAuthTokenResponse = resp
        .into_json()
        .map_err(|e| format!("看不懂 Google 的回覆：{e}"))?;
    Ok((parsed.access_token, parsed.expires_in.unwrap_or(3000)))
}

fn resolve_gcloud_binary(configured: &str) -> Option<String> {
    let candidates = [
        configured.trim(),
        "/opt/homebrew/bin/gcloud",
        "/usr/local/bin/gcloud",
        "/usr/bin/gcloud",
    ];
    for c in candidates {
        if !c.is_empty() && PathBuf::from(c).exists() {
            return Some(c.to_string());
        }
    }
    None
}

fn fetch_token_from_gcloud(config: &GcpConfig) -> Result<(String, u64), String> {
    let bin = resolve_gcloud_binary(&config.gcloud_path)
        .ok_or_else(|| "找不到 gcloud，要先安裝，或改用憑證檔登入".to_string())?;

    let out = Command::new(&bin)
        .args(["auth", "print-access-token", "--quiet"])
        .output()
        .map_err(|e| format!("gcloud 沒有回應：{e}"))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "gcloud 沒登入，或登入過期了，在終端機執行 gcloud auth login：{}",
            stderr.trim()
        ));
    }
    let token = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if token.is_empty() {
        return Err("gcloud 沒有給出登入".to_string());
    }
    Ok((token, 2400))
}

fn get_access_token(config: &GcpConfig) -> Result<(String, String), String> {
    let cache = TOKEN_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some(ref c) = *guard {
            if Instant::now() < c.expires_at {
                return Ok((c.token.clone(), c.source.clone()));
            }
        }
    }

    let (token, ttl_secs, source) = match config.auth_mode {
        GcpAuthMode::AdcFile => {
            let (t, ttl) = fetch_token_from_adc()?;
            (t, ttl, "ADC OAuth2".to_string())
        }
        GcpAuthMode::GcloudCli => {
            let (t, ttl) = fetch_token_from_gcloud(config)?;
            (t, ttl, "gcloud CLI".to_string())
        }
        GcpAuthMode::Auto => match fetch_token_from_adc() {
            Ok((t, ttl)) => (t, ttl, "ADC OAuth2".to_string()),
            Err(adc_err) => match fetch_token_from_gcloud(config) {
                Ok((t, ttl)) => (t, ttl, "gcloud CLI".to_string()),
                Err(cli_err) => {
                    return Err(format!(
                        "登入不了 Google Cloud。\n1) {adc_err}\n2) {cli_err}\n在終端機執行 gcloud auth application-default login 再試"
                    ));
                }
            },
        },
    };

    let safe_ttl = ttl_secs.saturating_sub(120).max(60);
    if let Ok(mut guard) = cache.lock() {
        *guard = Some(CachedToken {
            token: token.clone(),
            source: source.clone(),
            expires_at: Instant::now() + Duration::from_secs(safe_ttl),
        });
    }
    Ok((token, source))
}

fn bq_get_json(url: &str, token: &str, quota_project: Option<&str>) -> Result<Value, String> {
    let mut req = http_agent()
        .get(url)
        .set("Authorization", &format!("Bearer {token}"));
    if let Some(qp) = quota_project.filter(|s| !s.trim().is_empty()) {
        req = req.set("X-Goog-User-Project", qp.trim());
    }
    match req.call() {
        Ok(resp) => resp
            .into_json::<Value>()
            .map_err(|e| format!("看不懂 BigQuery 的回覆：{e}")),
        Err(ureq::Error::Status(code, resp)) => {
            let body = resp.into_string().unwrap_or_default();
            Err(format!("BigQuery API HTTP {code}：{}", shorten_error(&body)))
        }
        Err(e) => Err(format!("連不上 BigQuery：{e}")),
    }
}

fn bq_run_query(
    project_id: &str,
    location: &str,
    token: &str,
    sql: &str,
    params: Value,
) -> Result<Vec<Vec<Option<String>>>, String> {
    let url = format!(
        "https://bigquery.googleapis.com/bigquery/v2/projects/{}/queries",
        project_id.trim()
    );
    let mut body = json!({
        "query": sql,
        "useLegacySql": false,
        "timeoutMs": 15000,
        "parameterMode": "NAMED",
        "queryParameters": params,
    });
    if !location.trim().is_empty() {
        body["location"] = Value::String(location.trim().to_string());
    }

    let resp = http_agent()
        .post(&url)
        .set("Authorization", &format!("Bearer {token}"))
        .set("X-Goog-User-Project", project_id.trim())
        .send_json(body);

    let json_val: Value = match resp {
        Ok(r) => r
            .into_json()
            .map_err(|e| format!("看不懂 BigQuery 的回覆：{e}"))?,
        Err(ureq::Error::Status(code, r)) => {
            let txt = r.into_string().unwrap_or_default();
            return Err(format!("BigQuery 查詢失敗 (HTTP {code})：{}", shorten_error(&txt)));
        }
        Err(e) => return Err(format!("連不上 BigQuery：{e}")),
    };

    let rows = json_val
        .get("rows")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let fields = row
            .get("f")
            .and_then(|f| f.as_array())
            .cloned()
            .unwrap_or_default();
        let parsed: Vec<Option<String>> = fields
            .into_iter()
            .map(|cell| {
                cell.get("v").and_then(|v| {
                    if v.is_null() {
                        None
                    } else if let Some(s) = v.as_str() {
                        Some(s.to_string())
                    } else {
                        Some(v.to_string())
                    }
                })
            })
            .collect();
        out.push(parsed);
    }
    Ok(out)
}

fn shorten_error(raw: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(raw) {
        if let Some(msg) = v.pointer("/error/message").and_then(|m| m.as_str()) {
            return msg.chars().take(240).collect();
        }
    }
    raw.trim().chars().take(240).collect()
}

fn validate_bq_ident(s: &str, label: &str) -> Result<String, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err(format!("還沒填{label}"));
    }
    let valid = t
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.');
    if !valid {
        return Err(format!("{label}裡有不能用的字：{t}"));
    }
    Ok(t.to_string())
}

/// Auto-discover accessible BigQuery projects, datasets, and GCP Billing Export tables.
pub fn discover_billing_tables(config: &GcpConfig) -> DiscoverBqResult {
    let (token, auth_source) = match get_access_token(config) {
        Ok(ok) => ok,
        Err(err) => {
            return DiscoverBqResult {
                auth_ok: false,
                auth_source: String::new(),
                tables: vec![],
                error: Some(err),
            };
        }
    };

    let mut project_ids: Vec<String> = Vec::new();
    if !config.bq_project_id.trim().is_empty() {
        project_ids.push(config.bq_project_id.trim().to_string());
    }

    // What could not be asked is told, or it would look as if there were no table.
    let mut refused: Vec<String> = Vec::new();
    match bq_get_json(
        "https://bigquery.googleapis.com/bigquery/v2/projects?maxResults=30",
        &token,
        None,
    ) {
        Err(e) => refused.push(e),
        Ok(proj_json) => if let Some(arr) = proj_json.get("projects").and_then(|p| p.as_array()) {
            for p in arr {
                if let Some(id) = p.get("id").and_then(|x| x.as_str()) {
                    if !project_ids.iter().any(|existing| existing == id) {
                        project_ids.push(id.to_string());
                    }
                }
            }
        }
    }

    let mut discovered = Vec::new();
    for pid in project_ids.into_iter().take(12) {
        let ds_url = format!(
            "https://bigquery.googleapis.com/bigquery/v2/projects/{pid}/datasets?maxResults=30"
        );
        let ds_json = match bq_get_json(&ds_url, &token, Some(&pid)) {
            Ok(v) => v,
            Err(e) => {
                refused.push(e);
                continue;
            }
        };
        let Some(datasets) = ds_json.get("datasets").and_then(|d| d.as_array()) else {
            continue;
        };

        for ds in datasets {
            let Some(dataset_id) = ds
                .pointer("/datasetReference/datasetId")
                .and_then(|x| x.as_str())
            else {
                continue;
            };
            let location = ds
                .get("location")
                .and_then(|x| x.as_str())
                .unwrap_or("US")
                .to_string();

            let tb_url = format!(
                "https://bigquery.googleapis.com/bigquery/v2/projects/{pid}/datasets/{dataset_id}/tables?maxResults=50"
            );
            let tb_json = match bq_get_json(&tb_url, &token, Some(&pid)) {
                Ok(v) => v,
                Err(e) => {
                    refused.push(e);
                    continue;
                }
            };
            let Some(tables) = tb_json.get("tables").and_then(|t| t.as_array()) else {
                continue;
            };

            for tb in tables {
                let Some(table_id) = tb
                    .pointer("/tableReference/tableId")
                    .and_then(|x| x.as_str())
                else {
                    continue;
                };
                if table_id.starts_with("gcp_billing_export_") {
                    discovered.push(DiscoveredBqTable {
                        project_id: pid.clone(),
                        dataset_id: dataset_id.to_string(),
                        table_id: table_id.to_string(),
                        location: location.clone(),
                    });
                }
            }
        }
    }

    let err = if !discovered.is_empty() {
        None
    } else if let Some(why) = refused.into_iter().next() {
        Some(format!("登入成功，但有些地方查不到。{why}"))
    } else {
        Some("登入成功，但 BigQuery 裡沒有帳單表。先在 Google Cloud 的帳單頁打開「匯出至 BigQuery」。".to_string())
    };

    DiscoverBqResult {
        auth_ok: true,
        auth_source,
        tables: discovered,
        error: err,
    }
}

/// Syncs service/SKU breakdown, daily spend trend, and per-credit consumption for `billing_month` (`YYYY-MM`).
pub fn sync_month_from_bigquery(
    config: &GcpConfig,
    billing_month_str: &str,
) -> Result<SyncedMonthData, String> {
    let ym = YearMonth::parse(billing_month_str)
        .ok_or_else(|| format!("月份格式錯誤：{billing_month_str}"))?;
    let proj = validate_bq_ident(&config.bq_project_id, "BigQuery 專案 ID")?;
    let dataset = validate_bq_ident(&config.bq_dataset, "BigQuery 資料集")?;
    let table = validate_bq_ident(&config.bq_table, "BigQuery 帳單表名")?;
    let fq_table = format!("`{proj}.{dataset}.{table}`");

    let (token, _source) = get_access_token(config)?;
    let invoice_month = ym.compact_yyyymm();
    let params = json!([
        {
            "name": "inv_month",
            "parameterType": { "type": "STRING" },
            "parameterValue": { "value": invoice_month }
        }
    ]);

    // 1. Service / Project / SKU breakdown
    let sku_sql = format!(
        r#"
        SELECT
          IFNULL(project.id, 'unassigned') AS project_id,
          IFNULL(project.name, IFNULL(project.id, '未歸屬')) AS project_name,
          IFNULL(service.description, 'Other') AS service_name,
          IFNULL(sku.id, '') AS sku_id,
          IFNULL(sku.description, 'Usage') AS sku_description,
          IFNULL(SUM(usage.amount_in_pricing_units), 0) AS usage_amt,
          IFNULL(ANY_VALUE(usage.pricing_unit), '') AS usage_unit,
          IFNULL(SUM(cost), 0) AS gross_cost,
          IFNULL(SUM((SELECT IFNULL(SUM(c.amount), 0) FROM UNNEST(credits) c WHERE c.type = 'PROMOTION')), 0) AS promo_credit,
          IFNULL(SUM((SELECT IFNULL(SUM(c.amount), 0) FROM UNNEST(credits) c WHERE c.type != 'PROMOTION')), 0) AS other_discount,
          IFNULL(ANY_VALUE(currency), @default_ccy) AS currency
        FROM {fq_table}
        WHERE invoice.month = @inv_month
        GROUP BY 1, 2, 3, 4, 5
        HAVING ABS(gross_cost) > 0.0001 OR ABS(promo_credit) > 0.0001 OR ABS(other_discount) > 0.0001
        ORDER BY gross_cost DESC
        LIMIT 250
        "#
    );

    let sku_params = json!([
        {
            "name": "inv_month",
            "parameterType": { "type": "STRING" },
            "parameterValue": { "value": invoice_month }
        },
        {
            "name": "default_ccy",
            "parameterType": { "type": "STRING" },
            "parameterValue": { "value": config.currency }
        }
    ]);

    let sku_rows = bq_run_query(&proj, &config.bq_location, &token, &sku_sql, sku_params)?;
    let mut usage_items = Vec::with_capacity(sku_rows.len());
    for row in sku_rows {
        if row.len() < 11 {
            continue;
        }
        let gross = parse_f64(&row[7]);
        let promo = (-parse_f64(&row[8])).max(0.0);
        let disc = (-parse_f64(&row[9])).max(0.0);
        usage_items.push(UsageLineItem {
            billing_month: ym.format(),
            project_id: cell_str(&row[0]),
            project_name: cell_str(&row[1]),
            service_name: cell_str(&row[2]),
            sku_id: cell_str(&row[3]),
            sku_description: cell_str(&row[4]),
            usage_amount: parse_f64(&row[5]),
            usage_unit: cell_str(&row[6]),
            gross_micros: amount_to_micros(gross),
            promo_credit_micros: amount_to_micros(promo),
            discount_micros: amount_to_micros(disc),
            currency: {
                let c = cell_str(&row[10]);
                if c.is_empty() {
                    config.currency.clone()
                } else {
                    c
                }
            },
        });
    }

    // 2. Daily burn trend
    let daily_sql = format!(
        r#"
        SELECT
          FORMAT_DATE('%Y-%m-%d', DATE(usage_start_time)) AS day_str,
          IFNULL(SUM(cost), 0) AS gross_cost,
          IFNULL(SUM((SELECT IFNULL(SUM(c.amount), 0) FROM UNNEST(credits) c WHERE c.type = 'PROMOTION')), 0) AS promo_credit,
          IFNULL(SUM((SELECT IFNULL(SUM(c.amount), 0) FROM UNNEST(credits) c WHERE c.type != 'PROMOTION')), 0) AS other_discount
        FROM {fq_table}
        WHERE invoice.month = @inv_month
        GROUP BY 1
        ORDER BY 1 ASC
        "#
    );
    let daily_rows = bq_run_query(&proj, &config.bq_location, &token, &daily_sql, params.clone())?;
    let mut daily_trend = Vec::with_capacity(daily_rows.len());
    for row in daily_rows {
        if row.len() < 4 {
            continue;
        }
        let g = amount_to_micros(parse_f64(&row[1]));
        let c = amount_to_micros((-parse_f64(&row[2])).max(0.0));
        let d = amount_to_micros((-parse_f64(&row[3])).max(0.0));
        let net = g.saturating_sub(c).saturating_sub(d).max(0);
        daily_trend.push(DailySpendPoint {
            date: cell_str(&row[0]),
            gross_micros: g,
            credit_micros: c,
            discount_micros: d,
            net_micros: net,
        });
    }

    // 3. Per-credit lifetime + current-month consumption
    let credit_sql = format!(
        r#"
        SELECT
          IFNULL(c.id, '') AS credit_id,
          IFNULL(ANY_VALUE(c.full_name), IFNULL(ANY_VALUE(c.name), 'Promotion')) AS full_name,
          IFNULL(SUM(IF(invoice.month = @inv_month, -c.amount, 0)), 0) AS this_month_used,
          IFNULL(SUM(IF(invoice.month < @inv_month, -c.amount, 0)), 0) AS before_month_used,
          IFNULL(SUM(IF(invoice.month <= @inv_month, -c.amount, 0)), 0) AS total_used
        FROM {fq_table}, UNNEST(credits) AS c
        WHERE c.type = 'PROMOTION' AND invoice.month <= @inv_month
        GROUP BY 1
        HAVING total_used > 0.0001
        "#
    );
    let credit_rows = bq_run_query(&proj, &config.bq_location, &token, &credit_sql, params)?;
    let mut credit_consumptions = Vec::with_capacity(credit_rows.len());
    for row in credit_rows {
        if row.len() < 5 {
            continue;
        }
        credit_consumptions.push(BqCreditConsumption {
            gcp_credit_id: cell_str(&row[0]),
            credit_full_name: cell_str(&row[1]),
            consumed_this_month_micros: amount_to_micros(parse_f64(&row[2]).max(0.0)),
            consumed_before_month_micros: amount_to_micros(parse_f64(&row[3]).max(0.0)),
            consumed_total_micros: amount_to_micros(parse_f64(&row[4]).max(0.0)),
        });
    }

    Ok(SyncedMonthData {
        billing_month: ym.format(),
        source: MonthDataSource::BigQueryLive,
        synced_at_epoch: now_unix_secs(),
        usage_items,
        daily_trend,
        credit_consumptions,
    })
}

fn cell_str(v: &Option<String>) -> String {
    v.clone().unwrap_or_default()
}

fn parse_f64(v: &Option<String>) -> f64 {
    v.as_deref()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether HTTPS is spoken at all; nobody has to answer.
    #[test]
    fn the_agent_speaks_https() {
        let e = http_agent().get("https://127.0.0.1:1/").call().unwrap_err();
        assert_eq!(e.kind(), ureq::ErrorKind::ConnectionFailed, "{e}");
    }
}
