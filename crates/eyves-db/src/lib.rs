// SPDX-License-Identifier: Apache-2.0
//
// PostgreSQL access layer for the EyvesCloud Rust port.
//
// Provenance: EyvesCloud v3.6.37+db49fdb `backend/internal/config/store_postgres.go`,
// `store_db.go`, `store_index.go` (Apache-2.0). See NOTICE.

//! Database plumbing.
//!
//! Deliberately **no** driver dependency yet: the pool/driver choice is gate C-90, and no
//! PostgreSQL client crate is present in the offline registry (`store_postgres.go:18` uses
//! `jackc/pgx/v5`, whose Rust counterparts — `sqlx` or `rust-postgres` — both need a fetch).
//! What lands here first is everything pure: placeholder rebinding and the lifted schema.

pub mod column_migrations;
pub mod migrate;
pub mod rebind;
pub mod schema;

pub use column_migrations::{COLUMN_MIGRATIONS, ColumnMigration, column_migrations};
pub use migrate::{BACKFILLS, Backfill, COLUMN_EXISTS_SQL, add_column_sql, migration_plan, pg_column_def};
pub use rebind::{MAX_PLACEHOLDERS, RebindError, rebind, try_rebind};
pub use schema::{
    CONTAINER_COLUMNS, INDEX_NAMES, SCHEMA_STMTS, TABLE_NAMES, columns_of, create_table,
    is_table_level, schema_stmts,
};
