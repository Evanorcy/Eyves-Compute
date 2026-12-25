// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The `app_meta` document model, ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config`.
//
// Each struct here is what one `app_meta` key holds once decoded, and `write_json` is the way
// back: `store_meta.go:99 jsonKey` marshals exactly these values before a save, so a
// different byte order or a `null` where Go wrote `[]` is a different stored row — which
// `seedMetaFingerprints` (store_meta.go:339) then reads as a rewrite of everything.
//
// Differential fixture: crates/eyves-core/tests/cfg_model.csv, recorded by
// refbackend/internal/config/rustoracle_model_test.go. See NOTICE.

//! The document model as one flat namespace: `cfg_model::Container`, not
//! `cfg_model::container::Container`. The files below exist only because `config.go` is 4,000
//! lines and 943 fields do not fit in one reviewable file (RD-6, RD-18).
//!
//! | file | upstream | what it holds |
//! |---|---|---|
//! | `document` | config.go | the `app_meta` document itself and the settings that hang directly off it |
//! | `container` | config.go vpc.go | one record per instance, and the rows nested inside it |
//! | `network` | config.go secgroup.go vpc.go | VPCs, IP pools, SSL material, the OVN bridge and the security groups |
//! | `compute` | config.go flavor.go placement.go | nodes and the placement topology: groups, clusters, cells, regions, flavors, images |
//! | `backup` | backup_plan.go config.go kms.go | backup settings, records and plans, with the KMS keys they reference |
//! | `auth` | config.go panel_access.go | who may sign in and what they may do: accounts, keys, tenants, quotas |
//! | `audit` | config.go policy.go | what happened, and what the policy engine decided about it |
//! | `observe` | alerts.go config.go loadbalancer.go migration_policy.go | alerts, load balancers, notification channels and live migration records |

// The four Go named types the closure reaches. `FeatureFlags` is a map, so nil and empty
// differ in the stored JSON exactly as they do for any other map. The three secgroup enums
// are open strings: a value that is not `accept`/`drop`/`reject` still round-trips, which is
// what Go does today, since marshalling a named string type writes the string.
use std::collections::BTreeMap;

/// `config.FeatureFlags` (`config.go:2863`): `map[string]bool`.
pub type FeatureFlags = Option<BTreeMap<String, bool>>;
/// `secgroup.Action` (`secgroup.go:46`): `accept` / `drop` / `reject`.
pub type Action = String;
/// `secgroup.Direction` (`secgroup.go:28`): `ingress` / `egress`.
pub type Direction = String;
/// `secgroup.Protocol` (`secgroup.go:36`): `any` / `tcp` / `udp` / `icmp`.
pub type Protocol = String;

mod document;
mod container;
mod network;
mod compute;
mod backup;
mod auth;
mod audit;
mod observe;
mod document_read;
mod container_read;
mod network_read;
mod compute_read;
mod backup_read;
mod auth_read;
mod audit_read;
mod observe_read;
mod document_fp;
mod container_fp;
mod network_fp;
mod compute_fp;
mod backup_fp;
mod auth_fp;
mod audit_fp;
mod observe_fp;

pub use self::document::*;
pub use self::container::*;
pub use self::network::*;
pub use self::compute::*;
pub use self::backup::*;
pub use self::auth::*;
pub use self::audit::*;
pub use self::observe::*;
