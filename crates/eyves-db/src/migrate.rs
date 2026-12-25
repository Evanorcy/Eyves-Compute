// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_db.go:538-644`
// (`ensureSchemaMigrationsOn`, `ensureColumnOn`, `columnExistsOn`, `pgColumnDef`)
// (Apache-2.0). See NOTICE.

//! Turning the two lifted lists into the statements a boot has to run.
//!
//! Upstream needs a live `*sql.DB` for this, so none of it is unit-tested on the Go side;
//! here the whole decision is a pure function over a `column_exists` predicate
//! ([`migration_plan`]), which makes the interesting cases testable — including the ones
//! that only show up in production:
//!
//! * a **fresh** database: the baseline DDL already contains 172 of the 173 historical
//!   columns, so exactly one `ALTER` fires and every backfill still runs once;
//! * a **converged** database: zero `ALTER`s, and only the three self-guarding `UPDATE`s
//!   remain — which is exactly the property the Go comment at `store_db.go:592-596` fights
//!   for. Without the `IS NULL` predicate they would rewrite the whole table on every boot
//!   (100k containers = 100k row updates per restart) even though the write is a no-op.
//! The `ALTER` statement is built by concatenation, as upstream does, because `ALTER TABLE`
//! cannot bind an identifier. Both halves come from [`crate::column_migrations::COLUMN_MIGRATIONS`],
//! a compile-time list that never touches user input; `migrations_3_rows_are_well_formed` pins
//! the names to `[a-z0-9_]` so that stays true.

use crate::column_migrations::{COLUMN_MIGRATIONS, ColumnMigration};

/// `pgColumnDef` (`store_db.go:640-644`).
///
/// The migration list kept SQLite spellings after the Postgres switch. Landing `INTEGER` on
/// Postgres yields `int4`, which overflows byte counters such as `traffic_used_rx` — hence
/// the translation happens at the point of use rather than in the data, so the list still
/// reads like the upstream source.
pub fn pg_column_def(def: &str) -> String {
    def.replace("INTEGER", "BIGINT").replace("REAL", "DOUBLE PRECISION")
}

/// `ensureColumnOn`'s statement (`store_db.go:625`), same concatenation order.
pub fn add_column_sql(m: &ColumnMigration) -> String {
    format!("ALTER TABLE {} ADD COLUMN {} {}", m.table, m.name, pg_column_def(m.def))
}

/// `columnExistsOn`'s query (`store_db.go:631-633`), placeholders kept as `?` per **A-14**;
/// [`fn@crate::rebind`] turns them into `$1`/`$2` on the way to the driver.
pub const COLUMN_EXISTS_SQL: &str = "SELECT 1 FROM information_schema.columns
\t\tWHERE table_schema = current_schema() AND table_name = ? AND column_name = ?";

/// A one-off `UPDATE` that runs after columns appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backfill {
    pub sql: &'static str,
    /// `(table, column)` pairs whose *addition in this pass* triggers the statement.
    /// Empty means "every boot", which is only allowed for statements carrying their own
    /// `IS NULL` guard — asserted by `backfills_2_always_running_are_guarded`.
    pub triggered_by: &'static [(&'static str, &'static str)],
}

/// The seven statements of `ensureSchemaMigrationsOn`, in upstream order: four keyed on
/// freshly added columns, then three unconditional NULL-fills.
pub const BACKFILLS: &[Backfill] = &[
    // 带宽拆分成上下行后，老库只有 network_bw_mbps / io_speed_mbps 一个值。
    Backfill {
        sql: "UPDATE containers
\t\t\tSET network_down_mbps = COALESCE(NULLIF(network_down_mbps, 0), COALESCE(network_bw_mbps, 0)),
\t\t\t    network_up_mbps = COALESCE(NULLIF(network_up_mbps, 0), COALESCE(network_bw_mbps, 0))
\t\t\tWHERE COALESCE(network_bw_mbps, 0) > 0",
        triggered_by: &[
            ("containers", "network_down_mbps"),
            ("containers", "network_up_mbps"),
        ],
    },
    Backfill {
        sql: "UPDATE containers
\t\t\tSET io_read_mbps = COALESCE(NULLIF(io_read_mbps, 0), COALESCE(io_speed_mbps, 0)),
\t\t\t    io_write_mbps = COALESCE(NULLIF(io_write_mbps, 0), COALESCE(io_speed_mbps, 0))
\t\t\tWHERE COALESCE(io_speed_mbps, 0) > 0",
        triggered_by: &[("containers", "io_read_mbps"), ("containers", "io_write_mbps")],
    },
    Backfill {
        sql: "UPDATE tasks
\t\t\tSET cfg_network_down_mbps = COALESCE(NULLIF(cfg_network_down_mbps, 0), COALESCE(cfg_network_bw_mbps, 0)),
\t\t\t    cfg_network_up_mbps = COALESCE(NULLIF(cfg_network_up_mbps, 0), COALESCE(cfg_network_bw_mbps, 0))
\t\t\tWHERE COALESCE(cfg_network_bw_mbps, 0) > 0",
        triggered_by: &[("tasks", "cfg_network_down_mbps"), ("tasks", "cfg_network_up_mbps")],
    },
    Backfill {
        sql: "UPDATE tasks
\t\t\tSET cfg_io_read_mbps = COALESCE(NULLIF(cfg_io_read_mbps, 0), COALESCE(cfg_io_speed_mbps, 0)),
\t\t\t    cfg_io_write_mbps = COALESCE(NULLIF(cfg_io_write_mbps, 0), COALESCE(cfg_io_speed_mbps, 0))
\t\t\tWHERE COALESCE(cfg_io_speed_mbps, 0) > 0",
        triggered_by: &[("tasks", "cfg_io_read_mbps"), ("tasks", "cfg_io_write_mbps")],
    },
    // 下面是「NULL → 默认值」的一次性回填，必须带 IS NULL 谓词（见模块注释）。
    Backfill {
        sql: "UPDATE containers
\t\tSET lan_ipv4_mode = COALESCE(lan_ipv4_mode, ''),
\t\t    lan_interface = COALESCE(lan_interface, ''),
\t\t    lan_ipv4_address = COALESCE(lan_ipv4_address, ''),
\t\t    lan_ipv4_prefix_len = COALESCE(lan_ipv4_prefix_len, 0),
\t\t    lan_ipv4_gateway = COALESCE(lan_ipv4_gateway, '')
\t\tWHERE lan_ipv4_mode IS NULL OR lan_interface IS NULL OR lan_ipv4_address IS NULL
\t\t   OR lan_ipv4_prefix_len IS NULL OR lan_ipv4_gateway IS NULL",
        triggered_by: &[],
    },
    Backfill {
        sql: "UPDATE containers
\t\tSET storage_pool_id = COALESCE(storage_pool_id, ''),
\t\t    storage_path = COALESCE(storage_path, '')
\t\tWHERE storage_pool_id IS NULL OR storage_path IS NULL",
        triggered_by: &[],
    },
    Backfill {
        sql: "UPDATE tasks
\t\tSET cfg_lan_ipv4_mode = COALESCE(cfg_lan_ipv4_mode, ''),
\t\t    cfg_lan_interface = COALESCE(cfg_lan_interface, ''),
\t\t    cfg_lan_ipv4_address = COALESCE(cfg_lan_ipv4_address, ''),
\t\t    cfg_lan_ipv4_prefix_len = COALESCE(cfg_lan_ipv4_prefix_len, 0),
\t\t    cfg_lan_ipv4_gateway = COALESCE(cfg_lan_ipv4_gateway, '')
\t\tWHERE cfg_lan_ipv4_mode IS NULL OR cfg_lan_interface IS NULL OR cfg_lan_ipv4_address IS NULL
\t\t   OR cfg_lan_ipv4_prefix_len IS NULL OR cfg_lan_ipv4_gateway IS NULL",
        triggered_by: &[],
    },
];

/// The statements `ensureSchemaMigrationsOn` would execute, in order.
///
/// `column_exists(table, column)` is the port's `columnExistsOn`. Returning text instead of
/// running it keeps this crate driver-free (**C-90**) and lets the tests cover a converged
/// database, which needs a real Postgres on the Go side.
pub fn migration_plan(column_exists: &dyn Fn(&str, &str) -> bool) -> Vec<String> {
    let mut added: Vec<(&'static str, &'static str)> = Vec::new();
    let mut plan: Vec<String> = Vec::new();
    for m in COLUMN_MIGRATIONS {
        if column_exists(m.table, m.name) {
            continue;
        }
        added.push((m.table, m.name));
        plan.push(add_column_sql(m));
    }
    for b in BACKFILLS {
        let due = b.triggered_by.is_empty()
            || b.triggered_by.iter().any(|key| added.contains(key));
        if due {
            plan.push(b.sql.to_string());
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{TABLE_NAMES, columns_of, create_table};
    use std::collections::HashSet;

    fn baseline() -> HashSet<(&'static str, &'static str)> {
        let mut set = HashSet::new();
        for table in TABLE_NAMES {
            for column in columns_of(create_table(table).unwrap_or_default()) {
                set.insert((*table, column));
            }
        }
        set
    }

    #[test]
    fn pg_def_translation_is_the_go_replaceall_pair() {
        assert_eq!(pg_column_def("INTEGER"), "BIGINT");
        assert_eq!(pg_column_def("INTEGER NOT NULL DEFAULT 0"), "BIGINT NOT NULL DEFAULT 0");
        assert_eq!(pg_column_def("REAL"), "DOUBLE PRECISION");
        assert_eq!(pg_column_def("TEXT"), "TEXT");
        assert_eq!(pg_column_def("DOUBLE PRECISION NOT NULL DEFAULT 0"), "DOUBLE PRECISION NOT NULL DEFAULT 0");
        // Both, in one definition — the order of the two ReplaceAll calls cannot interfere
        // because neither replacement introduces a token the other looks for.
        assert_eq!(pg_column_def("INTEGER DEFAULT 1 REAL"), "BIGINT DEFAULT 1 DOUBLE PRECISION");
    }

    #[test]
    fn add_column_sql_matches_the_go_concatenation() {
        let m = ColumnMigration { table: "api_keys", name: "scopes", def: "TEXT" };
        assert_eq!(add_column_sql(&m), "ALTER TABLE api_keys ADD COLUMN scopes TEXT");
        let m = ColumnMigration { table: "tasks", name: "cfg_assign_ipv4", def: "INTEGER" };
        assert_eq!(add_column_sql(&m), "ALTER TABLE tasks ADD COLUMN cfg_assign_ipv4 BIGINT");
    }

    #[test]
    fn exists_query_binds_two_placeholders() {
        assert_eq!(COLUMN_EXISTS_SQL.matches('?').count(), 2);
        assert!(COLUMN_EXISTS_SQL.contains("current_schema()"), "不得跨 schema 误判列存在");
        // **A-14**: the port writes `?` and lets rebind produce `$n`.
        assert!(!COLUMN_EXISTS_SQL.contains('$'));
    }

    #[test]
    fn fresh_database_emits_exactly_one_alter() {
        let base = baseline();
        let all_added = migration_plan(&|_, _| false);
        assert_eq!(all_added.len() - BACKFILLS.len(), COLUMN_MIGRATIONS.len());
        // Nothing exists ⇒ every ALTER is emitted, in list order.
        assert_eq!(all_added.first().map(String::as_str), Some("ALTER TABLE api_keys ADD COLUMN scopes TEXT"));
        // Against the real baseline, 172 of the 173 columns are already inlined by the
        // `CREATE TABLE` statements: the historical list was folded into the DDL and only
        // `recycle_claim` was added afterwards. That single ALTER is the whole delta a
        // fresh Postgres needs, and it is a column the port *inherits*, not one it invents
        // (**A-2** forbids adding `containers` columns, not keeping them).
        let missing: Vec<(&str, &str)> = COLUMN_MIGRATIONS
            .iter()
            .filter(|m| !base.contains(&(m.table, m.name)))
            .map(|m| (m.table, m.name))
            .collect();
        assert_eq!(missing, vec![("containers", "recycle_claim")]);
        let converged = migration_plan(&|t, c| base.contains(&(t, c)));
        // A database built from [`crate::schema::SCHEMA_STMTS`] is *not* fully migrated: it
        // still lacks `containers.recycle_claim`, so one ALTER plus the three unconditional
        // UPDATEs remain. Zero ALTERs only happens on a second boot.
        assert_eq!(converged.len(), 1 + 3, "{converged:?}");
        assert_eq!(
            converged.first().map(String::as_str),
            Some("ALTER TABLE containers ADD COLUMN recycle_claim TEXT NOT NULL DEFAULT ''")
        );
        assert!(converged[1..].iter().all(|s| s.starts_with("UPDATE ")), "{converged:?}");
        let second_boot = migration_plan(&|t, c| base.contains(&(t, c)) || (t, c) == ("containers", "recycle_claim"));
        assert_eq!(second_boot.len(), 3, "第二次启动只剩三条自限幅回填");
    }

    #[test]
    fn alters_precede_backfills() {
        let plan = migration_plan(&|_, _| false);
        let last_alter = plan.iter().rposition(|s| s.starts_with("ALTER TABLE")).unwrap_or(usize::MAX);
        let first_update = plan.iter().position(|s| s.starts_with("UPDATE ")).unwrap_or(0);
        assert!(last_alter < first_update, "回填必须在建列之后，否则 UPDATE 引用不存在的列");
    }

    #[test]
    fn conditional_backfills_fire_only_for_their_own_columns() {
        let plan = migration_plan(&|t, c| !(t == "containers" && c == "network_up_mbps"));
        let text = plan.join("\n");
        assert_eq!(plan.len(), 5, "1 个 ALTER + 1 个触发的回填 + 3 个无条件回填: {plan:?}");
        assert!(text.contains("network_down_mbps = COALESCE(NULLIF(network_down_mbps, 0)"), "拆分列回填应触发");
        assert!(!text.contains("io_read_mbps = COALESCE(NULLIF(io_read_mbps, 0)"), "未加 io 列就不该回填 io");
        assert!(!text.contains("cfg_network_down_mbps = COALESCE"), "tasks 的同类回填同理");
    }

    #[test]
    fn backfills_2_always_running_are_guarded() {
        // **A-8 / write amplification**: an unconditional UPDATE must be self-limiting.
        let mut always = 0;
        let mut conditional = 0;
        for b in BACKFILLS {
            if b.triggered_by.is_empty() {
                always += 1;
                assert!(
                    b.sql.contains("IS NULL"),
                    "无条件的回填必须带 IS NULL 谓词: {}",
                    b.sql.lines().next().unwrap_or_default()
                );
            } else {
                conditional += 1;
                assert_eq!(b.triggered_by.len(), 2, "上游是 a OR b 两个触发列");
                for (t, c) in b.triggered_by {
                    assert!(
                        COLUMN_MIGRATIONS.iter().any(|m| m.table == *t && m.name == *c),
                        "触发列 {t}.{c} 不在清单里，永远不会触发"
                    );
                }
            }
        }
        assert_eq!((always, conditional), (3, 4));
    }

    #[test]
    fn no_backfill_is_destructive() {
        for b in BACKFILLS {
            let up = b.sql.to_uppercase();
            assert!(up.starts_with("UPDATE "), "回填只能是 UPDATE: {up}");
            assert!(!up.contains("DELETE"), "{up}");
            assert!(!up.contains("DROP"), "{up}");
            assert!(!up.contains("TRUNCATE"), "{up}");
            assert!(up.contains("WHERE"), "全表 UPDATE 会把 10w 行改写一遍");
        }
    }
}
