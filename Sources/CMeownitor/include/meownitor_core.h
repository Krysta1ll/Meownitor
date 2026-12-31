#ifndef MEOWNITOR_CORE_H
#define MEOWNITOR_CORE_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

void meow_core_free_string(char *ptr);

char *meow_core_processes_json(void);
char *meow_core_find_json(const char *home_dir, const char *own_catalog, const char *apps);
uint64_t meow_core_measure(const char *paths, const char *except, double *newest);
char *meow_core_holders_json(const char *paths);
char *meow_core_may_not_go_json(const char *home_dir, const char *own_catalog, const char *paths);
char *meow_core_catalog_json(const char *own_catalog);
char *meow_core_catalog_text(void);
char *meow_core_say(const char *unit, double value, bool bits, bool fahrenheit);
uint64_t meow_core_dir_size_bytes(const char *path);

char *meow_core_gcp_load_report_json(const char *data_dir, const char *billing_month);
char *meow_core_gcp_get_state_json(const char *data_dir);
char *meow_core_gcp_save_config_json(const char *data_dir, const char *config_json, const char *billing_month);
char *meow_core_gcp_upsert_grant_json(const char *data_dir, const char *grant_json, const char *billing_month);
char *meow_core_gcp_delete_grant_json(const char *data_dir, const char *grant_id, const char *billing_month);
char *meow_core_gcp_upsert_rule_json(const char *data_dir, const char *rule_json, const char *billing_month);
char *meow_core_gcp_delete_rule_json(const char *data_dir, const char *rule_id, const char *billing_month);
char *meow_core_gcp_discover_bq_json(const char *data_dir);
char *meow_core_gcp_sync_bigquery_json(const char *data_dir, const char *billing_month);
char *meow_core_gcp_export_csv(const char *data_dir, const char *billing_month);

/* The scenes (rust/meownitor-scene/src/ffi.rs). What is given back stays good until the next call on the same handle. */
typedef struct Meow Meow;
Meow *meow_new(const char *place);
void meow_free(Meow *m);
bool meow_go(Meow *m, const char *place);
bool meow_tell(Meow *m, const char *json);
void meow_icon(Meow *m, const char *key, const uint32_t *rgba);
const uint32_t *meow_paint(Meow *m, int32_t w, int32_t h, bool night, float t, const char *over, const char *down, int32_t px, int32_t py);
const char *meow_spots(const Meow *m);
int32_t meow_beat(const Meow *m);
bool meow_act(Meow *m, const char *id);
void meow_scroll(Meow *m, const char *id, int32_t by);
void meow_roll(Meow *m, const char *id, float to);
void meow_size(Meow *m, int32_t most, int32_t *w, int32_t *h);

#ifdef __cplusplus
}
#endif

#endif /* MEOWNITOR_CORE_H */
