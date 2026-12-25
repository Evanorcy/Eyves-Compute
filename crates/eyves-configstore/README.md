# eyves-configstore

The configuration edge of the EyvesCloud v3.6.37+db49fdb Rust port (Apache-2.0): who may reach the
panel, which file may be read as a certificate, which physical database owns a row, and what a
stored scalar *means*. No globals; the only I/O anywhere in this crate is the one key file
`node_token` is allowed to read or create, on explicit call.

Depends on `eyves-core` plus `ring` (AES-256-GCM for the credential seal — reusing
`eyves_auth::kms`'s wrapper would have added a configstore → auth edge, which the alternative
review rejected on record).

## What lives here

11 files / 5,054 source lines. Upstream `internal/config` is 21,214 non-test lines across 95
files; this crate holds the decision half of the files that every other layer has to agree with
before a request can be served.

| module | lines | upstream Go | question it answers |
|---|---:|---|---|
| `store_meta.rs` | 944 | `store_meta.go:1-146` | what may `saveMeta` skip, and what must it rewrite once — the four key constructors and the stored-form guards |
| `meta_entries.rs` | 765 | `store_meta.go:150-332` | which `app_meta` keys exist **at all**: all 124, in Go's declaration order |
| `node_token.rs` | 617 | `nodetoken_crypto.go` | does this stored `Node.Token` decrypt, with which key, and where did that key come from |
| `ssl_paths.rs` | 478 | `ssl_paths.go` (175) | may this file be read as a certificate, and which pair does the current mode name |
| `store_diff.rs` | 466 | `store_meta.go:339-396` | which SQL does one save actually send, and which rows may it skip |
| `secrets_at_rest.rs` | 449 | `secrets_at_rest.go` | which fields *inside* a stored JSON document are credentials |
| `store_batch.rs` | 357 | `store_batch.go:44-163` | how thousands of heartbeats become one transaction |
| `normalize.rs` | 354 | `config.go:2398-2443, :3714` | what a stale stored value means: which language, which update source |
| `store_cells.rs` | 309 | `store_cells.go` | which physical database owns this row, and how that answer is encoded |
| `secret_registry.rs` | 252 | `secret_registry.go:111` | which configuration fields *are* credentials, in one table |
| `lib.rs` | 63 | — | module table; `panel_access` is a re-export of `eyves_core::panel_access` |

The `store_cells` / `store_rows` / `store_batch` / `store_index` group is 1,922 upstream lines;
the SQL half of that lives in `eyves-db`, not here — this crate ports the pure decision, never
the statement execution. `store_diff` is the seam that keeps that split honest: it decides *what
must be sent* and hands the result to a closure, because the build host has no PostgreSQL (RT-1)
and a function holding a connection pool could not be replayed against the 124-key fixture at all.

## Contract surface

19 corpora under `tests/` (4,824 file lines, header included), replayed by
`tests/configstore_contract.rs` — nine Go entry-point families, 24 to 1,080 rows each, with the
largest being `node_token.csv` 1,019, `panel_access.csv` 1,080, `store_meta.csv` 566 and
`meta_entries.csv` 631. Oracles: `refbackend/internal/config/rustoracle_{store,meta,token,secrets,keys,normalize,registry,meta_entries,metadiff,model*}_test.go`
plus `refbackend/internal/rs04oracle/oracle_test.go` for `panel_*`.

Two properties of this corpus set are worth knowing before you add to it:

- **Randomness is pinned as a verdict, never as a byte.** `EncryptNodeToken` draws a fresh nonce
  per call, so sealed values appear as `rand:<7-byte prefix>:<len>` (`meta_entries.csv`) or as a
  length (`meta_diff.csv`), and `meta_diff.csv`'s *input* columns normalise the nonce away by
  replacing each base64 run with `A`s. A second generation is byte-identical or the card is wrong.
- **Ordering is a fact in one direction only.** `metaEntries`' declaration order is upstream
  behaviour (a save that dies halfway leaves that prefix) and is pinned; the delete order inside
  `diffMeta` comes from a Go map and is **not** — see **RT-50**.

## Open items owned here

- **RT-48** — `updated_at` is rendered by Go in the *process's local zone*, and this port has no
  local-time query: `format_second_text_us(us, offset_secs)` takes the offset as an argument, so
  the corpus pins the layout (`2006-01-02 15:04:05`, `same:19`) while the shipped offset is still
  RS-19's decision.
- **RT-45** — the `fmt.Sprintf("%v", …)` fingerprint arm for a decoded `interface{}` is not
  ported. Where a choice was forced, `store_diff` takes the expensive side (rewrite, never skip).
- `Values`' closure surface (used by upstream's export scanner) is not ported yet.
- **RT-9 / RR-1** — the 47 subtree patterns' *handler-internal* sub-path parsing is RS-08 work;
  the routing layer itself is frozen in `eyves-http`.

## Ground rules for adding to this crate

- No HTTP types, no SQL execution, no `eyves-auth` edge (`RA-2`).
- A new `app_meta` key belongs in `meta_entries` **in Go's position**, and gets `src`/`fp`/
  `guard`/`saneplain`/`build` rows plus a `meta_diff` re-run in the same commit.
- Anything that would re-derive a value Go already derives is a second standard (`RD-20`) —
  fix the fixture instead.
