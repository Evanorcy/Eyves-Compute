# eyves-db

The database edge of the EyvesCloud v3.6.37+db49fdb Rust port (Apache-2.0): what the shipped DDL
actually is, which columns a boot has to add to an existing database, which `UPDATE` has to run
afterwards, and what a `?`-placeholder statement looks like on the way to PostgreSQL.

Depends on `eyves-core` + `serde` only. **No driver dependency, on purpose** — the pool and
driver choice is gate **C-90** and the build host's offline registry has no PostgreSQL client
(`store_postgres.go:18` uses `jackc/pgx/v5`). Everything here is pure, which is also what makes
it replayable: nothing in this crate can touch a live connection.

## What lives here

5 files / 1,844 source lines. Upstream keeps this in `internal/config/store_postgres.go`,
`store_db.go` and `store_index.go`; only the decision half is ported — statement *execution*
arrives with the assembly card (**RS-19**).

| module | lines | upstream Go | question it answers |
|---|---:|---|---|
| `schema.rs` | 1,007 | `postgresSchemaStmts` | the base schema verbatim: **68** statements = **42** `CREATE TABLE IF NOT EXISTS` + **26** `CREATE [UNIQUE] INDEX IF NOT EXISTS`, in upstream order, no `DROP`/`ALTER` |
| `column_migrations.rs` | 299 | `schemaColumnMigrations` (`store_db.go:300-538`) | the **173** columns added after that baseline, over **13** tables (`containers` 81, `tasks` 28, `nodes` 25, `sub_users` 11, `api_keys` 10, …) |
| `migrate.rs` | 281 | `store_db.go:538-644` | which statements a boot runs, given a `column_exists` answer: which of the 173 `ALTER`s are actually owed, plus the **7** backfills (4 keyed on freshly added columns, 3 unconditional NULL-fills) |
| `rebind.rs` | 231 | `store_postgres.go:40-77` | `?` → `$n`, quote-aware, with the 65,535-parameter ceiling (`MAX_PLACEHOLDERS`) |
| `lib.rs` | 26 | — | module table and the four `pub use` groups |

Two properties are load-bearing for the whole migration story, and both are asserted rather than
assumed:

- **The DDL is byte-identical to what the shipped Go panel runs.** That is what allows the Rust
  binary to boot against a Go-made schema and the Go panel to come back afterwards (**A-7**, the
  rollback point). `schema.rs` is generated — the bodies are not transcribed by hand.
- **`containers` gains no column in this port.** `CONTAINER_COLUMNS` (105) is the golden shape and
  `schema_4_containers_columns_are_frozen` fails the moment the DDL disagrees (**A-2**).

`migration_plan` returns `Vec<String>` instead of running anything. Upstream needs a live
`*sql.DB` for the same decision, so none of it is unit-tested on the Go side; here the fresh-DB
case (baseline already holds 172 of the 173 columns → exactly one `ALTER`, all 7 backfills still
run once) and the converged case (zero `ALTER`s, only the three `IS NULL`-guarded `UPDATE`s) are
ordinary tests. Without those guards the backfills rewrite the whole table on every boot.

## Contract surface

One corpus: `tests/rebind_corpus.csv`, **143** statements from **16** files (max 106 placeholders,
longest 3.4 KiB, 456 file lines), replayed by `tests/contract.rs` (353 lines, 9 tests) together
with 26 inline tests.

The oracle is `refbackend/internal/config/rustoracle_test.go`, which calls `config.rebind` — the
**unexported original**, inside a verbatim copy of `backend/` — over all 143 literals under
`GOTOOLCHAIN=go1.26.11`, the toolchain `backend/go.mod:3` names: **142 rewritten / 0 mismatches**.
Differential, not a transcription: hand-written cases could only ever prove the port agrees with
my reading of Go.

Two facts found by that corpus and worth remembering before "simplifying" the scanner:

- `internal/config/iam.go:493` embeds a JSONPath predicate — `'$.** ? (@ == $arn)'` — where `?` is
  the *filter operator* inside a single-quoted literal and `$arn` is already a JSONPath variable.
  `replace("?", "$n")` silently corrupts the policy-denial query (`jsonpath_filter_operator_survives`).
- `internal/api/nodes.go:2108` is a bash installer whose comments mention `SELECT`/`WHERE`; the
  extractor drops `#!`-prefixed literals so the corpus stays SQL.

## Open items owned here

- **C-90** — pool/driver undecided (`sqlx` vs `rust-postgres`, both need a fetch). Until it lands
  there is no `query`/`exec` surface here, and RS-19 must not invent one locally.
- **RT-1** — no PostgreSQL on the build host. This crate's answer is architectural: the plan is a
  function over a predicate, so the migration path is tested without a server.
- The `rebindConnector` half of `store_postgres.go:80-127` (the driver wrapper that applies
  `rebind` at `Prepare` time) is not ported — it is meaningless without a driver.
- Statement *execution* and transactions: RS-19.

## Ground rules for adding to this crate

- `schema.rs` and `column_migrations.rs` are generated data. Behaviour belongs in `migrate.rs`;
  regenerating a corpus with `EYVES_RS_GENERATE=1` is never evidence (**RT-24**).
- SQLite type spellings stay in `COLUMN_MIGRATIONS` and are translated at the point of use by
  `pg_column_def` — landing `INTEGER` on Postgres yields `int4` and overflows byte counters such
  as `traffic_used_rx`.
- One standard per rule (**RD-20**): rebinding lives here and nowhere else; a crate that needs
  `$n` calls `rebind`, it does not hand-number.
- No HTTP types, no `eyves-configstore`/`eyves-auth` edges (**RA-2**).
