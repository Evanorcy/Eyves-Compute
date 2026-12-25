// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config/secret_registry.go`:
//   :111 secretFieldRegistry (the Path / MetaKey / JSONName columns only — see the module note)
//   :315 SecretFieldPaths
//   :323 AtRestJSONSecretFields
//   :337 AtRestSecretMetaKeys
//
// Differential fixture: crates/eyves-configstore/tests/secret_registry.csv (60 rows), recorded and
// replayed by refbackend/internal/config/rustoracle_registry_test.go. See NOTICE.

//! The one list of which configuration fields are credentials — and the two questions `store_meta.rs`
//! asks it before it writes an `app_meta` row.
//!
//! Upstream's comment at `secret_registry.go:9` is the whole reason this file exists: the export/import
//! encryption path and the at-rest path each kept their own field list, and they drifted, so
//! `VNCPassword`, the TOTP seeds, the access-code password, the webhook secret, the backup encryption key
//! and the DDNS/rDNS tokens were ciphertext in the database and **plaintext in the config backup** — a
//! leaked backup handed over logins, callbacks, DNS and backup decryption at once. The registry is the fix
//! (U-37 / U-41): one table, and every consumer derives its answer from it.
//!
//! ```text
//! secret_field_paths()              all 26 registered paths, in declaration order
//! at_rest_secret_meta_keys()        the 6 keys whose *whole value* is one ciphertext (secretKey)
//! at_rest_json_secret_fields(key)   the field names inside key's JSON document (jsonSecretKey)
//! ```
//!
//! **Three shapes, not one.** A row can have `meta_key` and `json_name` empty, which means the credential
//! lives in a per-entity column (`containers[].vnc_password`, `sub_users[].password`) and never reaches
//! `app_meta` at all; `meta_key` set with `json_name` empty means the whole stored value is the secret
//! (`jwt_secret`, `admin_totp_secret`); both set means the secret is a field *inside* a JSON document
//! (`admins` → `totp_secret`). 16 of the 26 rows carry a `meta_key`, 10 of those name a JSON field, so
//! `metaEntries` gets six `secretKey` calls and seven distinct `jsonSecretKey` documents out of one table.
//!
//! **What is *not* ported here, on purpose.** Each Go row also holds a `Values` closure that expands the
//! registry against a live `EyvescloudConfig` into `(Label, *string)` pairs — that is the export-side scan
//! (`PlaintextSecretFields`, `EncryptSecretsForExport`, and the fail-closed error sentence
//! `errPlaintextSecretsForExport`), which needs the whole document model's mutable accessors and belongs to
//! the api-side card, not to this one. Nothing at the persistence edge reads it: `store_meta.go` only ever
//! asks the three questions above. The label prefixes the closures build (`container:`, `node:`,
//! `sub_user:`, `admin:`, `webhook:`, joined to the entity name by `.`) are recorded here so the later card
//! ports them as text rather than re-inventing them.
//!
//! **Order is part of the contract.** `SecretFieldPaths` walks the slice and `AtRestJSONSecretFields`
//! appends in the same walk, so both answers are in *declaration* order, not sorted. A port that reached
//! for a map loses that, and `jsonSecretKey`'s field list is an input to the stored document's encryption
//! pass — `secrets_at_rest.rs` applies the fields in the order given, so a reordered list is a different
//! program, not an equivalent one.

/// One row of `secretFieldRegistry` (`secret_registry.go:111`): where the credential sits in the config
/// document, and how it is stored at rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretField {
    /// The field's position in the configuration JSON (`containers[].ssh_password`), used for test
    /// assertions and for error text. Not a lookup key at runtime — see [`secret_field_for`].
    pub path: &'static str,
    /// The `app_meta` key this credential is stored under, empty when it is not in `app_meta` at all.
    pub meta_key: &'static str,
    /// The field name *inside* [`SecretField::meta_key`]'s JSON document, empty when the whole value is
    /// the credential and therefore goes through `secretKey` instead of `jsonSecretKey`.
    pub json_name: &'static str,
}

/// `secretFieldRegistry`. `task payload` credentials (`SavedTask.Config`'s `ssh_password`) are *not* a row
/// here — upstream handles them inside the JSON document walk (`secrets_at_rest.rs`'s
/// `transform_task_config_secret`), and this table deliberately does not expand them.
///
/// The order below is Go's declaration order, not a grouping. `admins[].totp_secret` sits between
/// `admin_totp_secret` and `jwt_secret` because that is where the upstream file puts it, and the `paths`
/// row of the corpus refuses any other arrangement.
pub const SECRET_FIELD_REGISTRY: [SecretField; 26] = [
    // ---- containers / nodes: per-entity columns, never in app_meta ----
    SecretField { path: "containers[].ssh_password", meta_key: "", json_name: "" },
    SecretField { path: "containers[].access_code", meta_key: "", json_name: "" },
    SecretField { path: "containers[].access_code_password", meta_key: "", json_name: "" },
    SecretField { path: "containers[].vnc_password", meta_key: "", json_name: "" },
    SecretField { path: "nodes[].token", meta_key: "", json_name: "" },
    SecretField { path: "nodes[].install_key", meta_key: "", json_name: "" },
    // ---- admin credentials: one whole value, one JSON-nested field ----
    SecretField { path: "admin_totp_secret", meta_key: "admin_totp_secret", json_name: "" },
    SecretField { path: "admins[].totp_secret", meta_key: "admins", json_name: "totp_secret" },
    SecretField { path: "jwt_secret", meta_key: "jwt_secret", json_name: "" },
    SecretField { path: "backup_encryption_key", meta_key: "backup_encryption_key", json_name: "" },
    SecretField { path: "turnstile.secret_key", meta_key: "turnstile_secret_key", json_name: "" },
    SecretField { path: "agent.pairing_key", meta_key: "agent_pairing_key", json_name: "" },
    SecretField { path: "update_source.token", meta_key: "update_source_token", json_name: "" },
    // ---- JSON-nested settings documents ----
    SecretField { path: "smtp_settings.password", meta_key: "smtp_settings", json_name: "password" },
    SecretField {
        path: "remote_backup_settings.s3_secret_access_key",
        meta_key: "remote_backup_settings",
        json_name: "s3_secret_access_key",
    },
    SecretField {
        path: "remote_backup_settings.s3_session_token",
        meta_key: "remote_backup_settings",
        json_name: "s3_session_token",
    },
    SecretField { path: "webhooks[].secret", meta_key: "webhooks", json_name: "secret" },
    SecretField { path: "notifications.smtp_password", meta_key: "notifications", json_name: "smtp_password" },
    SecretField { path: "notifications.webhook_secret", meta_key: "notifications", json_name: "webhook_secret" },
    SecretField { path: "ddns_settings.api_token", meta_key: "ddns_settings", json_name: "api_token" },
    SecretField { path: "ddns_settings.auth_header", meta_key: "ddns_settings", json_name: "auth_header" },
    SecretField { path: "rdns_settings.api_token", meta_key: "rdns_settings", json_name: "api_token" },
    // ---- sub users: per-entity columns again ----
    SecretField { path: "sub_users[].password", meta_key: "", json_name: "" },
    SecretField { path: "sub_users[].access_code", meta_key: "", json_name: "" },
    SecretField { path: "sub_users[].access_code_password", meta_key: "", json_name: "" },
    SecretField { path: "sub_users[].totp_secret", meta_key: "", json_name: "" },
];

/// `SecretFieldPaths` (`secret_registry.go:315`): every registered path, for tests and audits.
///
/// The order is the table's order. Upstream's comment says the list exists for *assertions*, which is why
/// the corpus compares the joined whole list rather than a set — a sorted or map-derived port passes the
/// per-path questions and fails this one.
pub fn secret_field_paths() -> Vec<String> {
    SECRET_FIELD_REGISTRY.iter().map(|e| e.path.to_string()).collect()
}

/// `AtRestJSONSecretFields` (`secret_registry.go:323`): the field names `jsonSecretKey` must encrypt inside
/// `app_meta[meta_key]`.
///
/// Two guards decide the answer, and both are visible in the corpus: the row must belong to this key, and
/// it must actually name a JSON field — so querying `jwt_secret`, which *is* a registered credential,
/// returns nothing rather than an empty-named field. Go builds the list with `make([]string, 0, 2)`; an
/// empty `Vec` is the same answer, and callers must not read it as "no credentials here".
///
/// The `seen` map upstream keeps cannot be exercised by the shipped table: no meta key names the same JSON
/// field twice (the corpus records that count as `dups = 0`), so the dedup arm is unreachable and therefore
/// **not injectable** — see RT-37 / RT-43 for why that is recorded rather than worked around. It is ported
/// anyway, because it is what makes the function safe against the next row somebody adds.
pub fn at_rest_json_secret_fields(meta_key: &str) -> Vec<String> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for entry in SECRET_FIELD_REGISTRY.iter() {
        if entry.meta_key != meta_key || entry.json_name.is_empty() || seen.contains(&entry.json_name) {
            continue;
        }
        seen.push(entry.json_name);
        out.push(entry.json_name.to_string());
    }
    out
}

/// `AtRestSecretMetaKeys` (`secret_registry.go:337`): the `app_meta` keys whose *entire* stored value is one
/// credential, i.e. the keys that go through `secretKey` rather than `jsonSecretKey`.
///
/// Unlike [`at_rest_json_secret_fields`] there is no dedup: a key repeated here is harmless, because each
/// occurrence names the same whole-value treatment. That asymmetry is upstream's and is preserved rather
/// than tidied — today all six entries are distinct anyway, so the two behaviours cannot be distinguished.
pub fn at_rest_secret_meta_keys() -> Vec<String> {
    SECRET_FIELD_REGISTRY
        .iter()
        .filter(|e| !e.meta_key.is_empty() && e.json_name.is_empty())
        .map(|e| e.meta_key.to_string())
        .collect()
}

/// The registry row a config-document path names, first match winning — the exact shape of Go's
/// `for _, e := range …  { if e.Path == a { …; break } }` loops.
///
/// No trimming, no case folding: these are the literal strings an audit note or a test assertion carries,
/// and normalising them here would make a typo look like a real field.
pub fn secret_field_for(path: &str) -> Option<&'static SecretField> {
    SECRET_FIELD_REGISTRY.iter().find(|e| e.path == path)
}

/// The number of `(meta_key, json_name)` pairs that repeat within one meta key, i.e. how many times
/// [`at_rest_json_secret_fields`]'s dedup would actually fire.
///
/// This is the corpus's `dups` row, kept as a function so the assertion lives in the port rather than only
/// in the oracle: when it stops being zero, the unreachable arm becomes reachable and the injection ledger
/// has to gain an entry for it.
pub fn duplicate_json_field_pairs() -> usize {
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    let mut dups = 0usize;
    for entry in SECRET_FIELD_REGISTRY.iter() {
        if entry.json_name.is_empty() {
            continue;
        }
        if pairs.contains(&(entry.meta_key, entry.json_name)) {
            dups += 1;
        } else {
            pairs.push((entry.meta_key, entry.json_name));
        }
    }
    dups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_the_shipped_table_in_declaration_order() {
        let paths = secret_field_paths();
        assert_eq!(paths.len(), 26);
        // Order is a contract, not an accident: these three rows are the ones a sorted port would move.
        assert_eq!(paths[0], "containers[].ssh_password");
        assert_eq!(paths[6], "admin_totp_secret");
        assert_eq!(paths[25], "sub_users[].totp_secret");
        assert!(paths.iter().any(|p| p == "notifications.webhook_secret"));
        // Task payloads are handled inside the JSON walk, so they are not registry rows.
        assert!(!paths.iter().any(|p| p.contains("task")), "{paths:?}");
    }

    #[test]
    fn whole_value_keys_and_json_keys_are_disjoint() {
        assert_eq!(
            at_rest_secret_meta_keys(),
            vec![
                "admin_totp_secret",
                "jwt_secret",
                "backup_encryption_key",
                "turnstile_secret_key",
                "agent_pairing_key",
                "update_source_token"
            ]
        );
        // A whole-value key is registered but names no JSON field, so the document walk gets nothing.
        for key in at_rest_secret_meta_keys() {
            assert!(at_rest_json_secret_fields(&key).is_empty(), "{key} is not a JSON document");
        }
    }

    #[test]
    fn json_fields_come_back_in_table_order() {
        assert_eq!(at_rest_json_secret_fields("admins"), vec!["totp_secret".to_string()]);
        assert_eq!(
            at_rest_json_secret_fields("remote_backup_settings"),
            vec!["s3_secret_access_key".to_string(), "s3_session_token".to_string()]
        );
        assert_eq!(
            at_rest_json_secret_fields("notifications"),
            vec!["smtp_password".to_string(), "webhook_secret".to_string()]
        );
        assert_eq!(at_rest_json_secret_fields("ddns_settings"), vec!["api_token".to_string(), "auth_header".to_string()]);
        // `api_token` exists under two different keys, and each one answers only for itself.
        assert_eq!(at_rest_json_secret_fields("rdns_settings"), vec!["api_token".to_string()]);
    }

    #[test]
    fn lookups_are_exact_and_the_table_has_no_duplicate_names() {
        assert_eq!(secret_field_for("webhooks[].secret").map(|e| (e.meta_key, e.json_name)), Some(("webhooks", "secret")));
        // Padded, mis-cased and near-miss spellings are misses, because Go compares the literal.
        for miss in ["", " ", " containers[].ssh_password", "CONTAINERS[].ssh_password", "containers[].password", "admins[].password"] {
            assert!(secret_field_for(miss).is_none(), "{miss} is not a registered path");
        }
        assert_eq!(duplicate_json_field_pairs(), 0, "the dedup arm in at_rest_json_secret_fields became reachable");
    }
}
