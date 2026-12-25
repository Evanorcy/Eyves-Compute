// SPDX-License-Identifier: Apache-2.0
//
// Foundational types for the EyvesCloud Rust port.
//
// Provenance: behaviour modelled on EyvesCloud v3.6.37+db49fdb `backend/internal/config` —
// `panel_access.go`, `ssl_paths.go`, `store_cells.go`, `store_batch.go`, `store_meta.go`,
// `nodetoken_crypto.go`, `secrets_at_rest.go`, `secret_registry.go`, plus the update-source /
// language normalisers in `config.go` (Apache-2.0). See NOTICE.

//! The configuration edge that decides *who*, *where*, and what a stored scalar *means* — no globals,
//! and no I/O except the one key file [`node_token`] is allowed to read or create, on explicit call.
//!
//! | module | question it answers |
//! |---|---|
//! | [`panel_access`] | may this peer reach the panel, and which address is "this peer"? (re-exported from |
//! | `eyves-core` since RS-04b-2a; the corpus below still replays it through this path) |
//! | [`ssl_paths`] | may this file be read as a certificate, and which pair does the current mode name? |
//! | [`store_cells`] | which physical database owns this row, and how is that answer encoded? |
//! | [`store_batch`] | how do thousands of heartbeats become one transaction? |
//! | [`store_meta`] | what may `saveMeta` skip, and what must it rewrite once? |
//! | [`meta_entries`] | which `app_meta` keys exist at all, what each one reads, and what it writes? |
//! | [`store_diff`] | given those two, which SQL does one save actually have to send — and which rows may it skip? |
//! | [`node_token`] | does this stored `Node.Token` decrypt, with which key, and where did that key come from? |
//! | [`secrets_at_rest`] | which fields *inside* a stored JSON value are credentials, and when must the row be rewritten because one is still plaintext? |
//! | [`normalize`] | what does a stale stored value *mean* to this binary — which language, and which update source? |
//! | [`secret_registry`] | which configuration fields *are* credentials, and does one live inside a stored JSON document? |
//!
//! **Why a crate of its own.** `internal/config` is 21,214 non-test lines, and the files ported here are
//! the only ones every other layer has to agree with before a request can be served: `eyves-http`'s edge
//! refuses traffic through [`panel_access`]'s decision and starts TLS through [`ssl_paths`]'s three calls,
//! while the persistence half (`store_cells.go`, `store_rows.go`, `store_batch.go`, `store_meta.go`,
//! `store_index.go`) sits behind `eyves-db`, which owns the SQL — what is ported here is only the pure
//! decision half of those files. Keeping both in a crate whose only *internal* dependency is
//! `eyves-core` — plus `ring`, which [`node_token`] needs for AES-256-GCM and which is already the
//! workspace's one crypto backend — is what makes the security edge
//! reviewable as one artefact — and keeps **RA-1**'s rule that the foundation crate knows nothing
//! about any of its users.
//!
//! **`eyves-core` was not enough for [`node_token`], and the alternative was rejected on purpose.**
//! Reusing `eyves_auth::kms`'s GCM wrapper would have added a configstore → auth edge and imported that
//! module's AAD (`enc:v1|keyID|version`), which the node-token blob does not use; RD-22 forbids an
//! invented dependency edge to save a few lines, so [`node_token`] carries its own `Gcm`.
//!
//! **Nothing here reads global state.** `AppConfig`, the process working directory and the environment
//! are arguments or an explicit [`ssl_paths::SslPathEnv`], so a policy snapshot taken during a config
//! reload cannot observe a half-written `AppConfig` — the reason upstream wraps every read of it in
//! `AppConfigMu.RLock`.

pub mod meta_entries;
pub mod node_token;
pub mod normalize;
pub mod secret_registry;
pub mod secrets_at_rest;
pub mod ssl_paths;
pub mod store_batch;
pub mod store_cells;
pub mod store_diff;
pub mod store_meta;

// RS-04b-2a moved the whole module to `eyves-core`, because it judges a `PanelAccessPolicy` and that type
// lives in the document model, which RA-1 puts in the crate every driver can reach. RD-22②: the move
// changed visibility and path only, and this re-export is a transition state that RS-19 retires.
pub use eyves_core::panel_access;
