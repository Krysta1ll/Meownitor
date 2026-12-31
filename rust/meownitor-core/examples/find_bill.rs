//! Finds the billing tables this Mac's Google login can see, and reads a month of the first: `find_bill [2026-12]`. No figures are printed.
use meownitor_core::{gcp_bigquery::{discover_billing_tables, sync_month_from_bigquery}, gcp_models::GcpConfig};

fn main() {
    let mut config = GcpConfig::default();
    let found = discover_billing_tables(&config);
    println!("login {} ({}), {} tables", found.auth_ok, found.auth_source, found.tables.len());
    let Some(table) = found.tables.into_iter().next() else { return println!("{}", found.error.unwrap_or_default()) };
    (config.bq_project_id, config.bq_dataset, config.bq_table, config.bq_location) = (table.project_id, table.dataset_id, table.table_id, table.location);
    let month = std::env::args().nth(1).unwrap_or_else(|| "2026-12".into());
    match sync_month_from_bigquery(&config, &month) {
        Ok(_) => println!("{month}: read"),
        Err(e) => println!("{month}: {e}"),
    }
}
