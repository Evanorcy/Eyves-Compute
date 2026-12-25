// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/api/auth.go:33-41,261-271`
// (`APIResponse`, `jsonResponse`, `errResponse`) and
// `backend/internal/api/apiv2_core.go:50-111` (`v2Envelope`, `v2Write`, `v2Error`,
// `v2RequestID`) (Apache-2.0). See NOTICE.

//! Wire envelopes.
//!
//! There are **two**, and they are not interchangeable:
//!
//! | | legacy (`/api/*`, 331 routes) | v2 (`/api/v2/*`, 222 routes) |
//! |---|---|---|
//! | struct | `APIResponse` (`auth.go:33`) | `v2Envelope` (`apiv2_core.go:66`) |
//! | `code` | `omitempty` — absent on success | **always present**, no `omitempty` |
//! | `details` | absent | `omitempty`, field-name → reason map |
//! | `request_id` | absent | `omitempty`, but `v2Write` always fills it and echoes `X-Request-Id` |
//! | content type | `application/json` (`auth.go:262`) | `application/json; charset=utf-8` (`apiv2_core.go:86`) |
//!
//! The frontend reads the human text out of `message`, not `error`
//! (`frontend/src/utils/apiError.ts:10-29` → `response.data.message`, then
//! `V2Error.message`, and it appends `details` as `field: reason；field: reason`).
//! 41 domain structs do carry a `json:"error"` field (task history, webhook deliveries,
//! backup-plan runs) — that is a *record* field, never the envelope.
//!
//! Messages are Chinese upstream and the UI prints them verbatim; 154 of the 4,397
//! backend literals are also keys in `frontend/src/utils/i18n.ts` (1,711 keys), so
//! rewording one is a frontend break. [`FrozenMessage`] is the type that makes that
//! explicit at the call site.

use serde::Serialize;

/// The legacy envelope: `{success, code?, message?, data?}`.
#[derive(Debug, Clone, Serialize)]
pub struct LegacyEnvelope<T> {
    pub success: bool,
    /// Machine-readable, e.g. `INVALID_REQUEST`. Omitted when empty, which is the
    /// upstream behaviour for every success response.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub code: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> LegacyEnvelope<T> {
    /// `jsonResponse(w, 200, APIResponse{Success: true, Data: …})`.
    pub fn ok(data: T) -> Self {
        Self { success: true, code: String::new(), message: String::new(), data: Some(data) }
    }

    /// `errResponse(w, status, code, message)` (`auth.go:269-271`).
    pub fn err(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self { success: false, code: code.into(), message: message.into(), data: None }
    }
}

/// Codes actually passed to `errResponse` in `internal/api` (measured counts in
/// `20 §2.2`); the port must not invent new spellings for existing failures.
pub const LEGACY_CODES: &[&str] = &[
    "INVALID_REQUEST",
    "NOT_FOUND",
    "INTERNAL_ERROR",
    "INSUFFICIENT_SCOPE",
    "FORBIDDEN",
    "ALREADY_EXISTS",
    "CONFLICT",
    "DELIVERY_FAILED",
    "DDNS_NOT_CONFIGURED",
];

/// The v2 envelope: `{success, code, message?, data?, details?, request_id?}`.
#[derive(Debug, Clone, Serialize)]
pub struct V2Envelope<T> {
    pub success: bool,
    /// Always serialised, even on success (`v2CodeOK = "OK"`).
    pub code: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    /// Field-name → reason, for validation errors. `apiError.ts:26-31` joins it into the
    /// displayed text, so an empty map must stay absent rather than serialise as `{}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub request_id: String,
}

/// `v2Envelope.Code` values (`apiv2_core.go:51-61`).
pub mod v2_code {
    pub const OK: &str = "OK";
    pub const INVALID_ARGUMENT: &str = "INVALID_ARGUMENT";
    pub const UNAUTHENTICATED: &str = "UNAUTHENTICATED";
    pub const PERMISSION_DENIED: &str = "PERMISSION_DENIED";
    pub const NOT_FOUND: &str = "NOT_FOUND";
    pub const METHOD_NOT_ALLOWED: &str = "METHOD_NOT_ALLOWED";
    pub const CONFLICT: &str = "CONFLICT";
    pub const PRECONDITION_FAILED: &str = "PRECONDITION_FAILED";
    pub const RATE_LIMITED: &str = "RATE_LIMITED";
    pub const INTERNAL: &str = "INTERNAL";
    pub const UPSTREAM_ERROR: &str = "UPSTREAM_ERROR";
}

impl<T> V2Envelope<T> {
    /// `v2OK` / `v2Created` / `v2Accepted` all use `Code: v2CodeOK`.
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            code: v2_code::OK,
            message: String::new(),
            data: Some(data),
            details: None,
            request_id: String::new(),
        }
    }

    /// `v2Error` (`apiv2_core.go:109-111`).
    pub fn err(code: &'static str, message: impl Into<String>, details: Option<serde_json::Value>) -> Self {
        Self {
            success: false,
            code,
            message: message.into(),
            data: None,
            details,
            request_id: String::new(),
        }
    }

    /// `v2Write` (`apiv2_core.go:85-92`) fills `request_id` on the way out and echoes it
    /// in the `X-Request-Id` header. Handlers must not set it themselves.
    pub fn with_request_id(mut self, id: impl Into<String>) -> Self {
        self.request_id = id.into();
        self
    }
}

/// `v2RequestID` (`apiv2_core.go:76-82): honour a caller-supplied `X-Request-Id`, else
/// mint `req_` + 16 hex chars.
///
/// The `Err` arm is the RA-21 divergence from Go's `randomHex`, which falls back to
/// `time.Now().UnixNano()` — a predictable "trace id" that also changes the field's shape
/// from 16 hex chars to 19 decimal ones. A writer that cannot mint an id reports the
/// failure instead; it does not emit a fake one.
pub fn request_id(incoming: Option<&str>) -> Result<String, crate::ids::RandError> {
    match incoming.map(str::trim) {
        Some(id) if !id.is_empty() => Ok(id.to_string()),
        _ => Ok(format!("req_{}", crate::ids::random_hex(8)?)),
    }
}

/// The body `recoverPanicMiddleware` writes (`server.go:698`), kept as a constant because
/// it is *not* built from `APIResponse` — it is a hand-written literal using `message`,
/// and log scrapers match on it.
pub const PANIC_BODY: &str = r#"{"success":false,"message":"internal server error"}"#;

/// The body `apiRateLimitMiddleware` writes on 429 (`server.go:891`), the second
/// hand-written literal. Note `RATE_LIMITED` is **not** one of the nine codes passed to
/// `errResponse`; it exists only here, and the response goes out through `http.Error`, so
/// its `Content-Type` is `text/plain; charset=utf-8`, not `application/json`.
pub const RATE_LIMIT_BODY: &str =
    r#"{"success":false,"code":"RATE_LIMITED","message":"API rate limit exceeded"}"#;

/// A message that is safe to expose because it is byte-identical to an upstream string.
/// Gate **C-93** checks every literal against `contracts/backend-zh-strings.txt`
/// (4,397 entries; 154 of them are frontend dictionary keys).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrozenMessage(pub &'static str);

impl FrozenMessage {
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_success_omits_code_and_message() {
        let j = serde_json::to_string(&LegacyEnvelope::ok(serde_json::json!({"id": 7}))).unwrap();
        assert_eq!(j, r#"{"success":true,"data":{"id":7}}"#, "{j}");
    }

    #[test]
    fn legacy_error_carries_code_and_message() {
        let j = serde_json::to_string(&LegacyEnvelope::<()>::err("NOT_FOUND", "容器不存在")).unwrap();
        assert_eq!(j, r#"{"success":false,"code":"NOT_FOUND","message":"容器不存在"}"#, "{j}");
    }

    #[test]
    fn v2_always_serialises_code_even_on_success() {
        // `Code string \`json:"code"\`` has no omitempty, unlike the legacy envelope.
        let j = serde_json::to_string(&V2Envelope::ok(serde_json::json!(1))).unwrap();
        assert_eq!(j, r#"{"success":true,"code":"OK","data":1}"#, "{j}");
    }

    #[test]
    fn v2_error_keeps_details_and_drops_empty_ones() {
        let with = V2Envelope::<()>::err(
            v2_code::INVALID_ARGUMENT,
            "参数不合法",
            Some(serde_json::json!({"name": "名称已存在"})),
        )
        .with_request_id("req_deadbeef");
        let j = serde_json::to_string(&with).unwrap();
        assert!(j.contains(r#""details":{"name":"名称已存在"}"#), "{j}");
        assert!(j.contains(r#""request_id":"req_deadbeef""#), "{j}");

        let without = V2Envelope::<()>::err(v2_code::NOT_FOUND, "实例不存在", None);
        let j = serde_json::to_string(&without).unwrap();
        assert!(!j.contains("details"), "{j}");
        assert!(!j.contains("request_id"), "{j}");
    }

    #[test]
    fn request_id_prefers_the_incoming_header() {
        assert_eq!(request_id(Some(" trace-1 ")).unwrap(), "trace-1");
        // Whitespace-only and empty headers are treated as absent, exactly like
        // `strings.TrimSpace(...) != ""` in `v2RequestID`.
        for blank in [Some(""), Some("   "), None] {
            let minted = request_id(blank).unwrap();
            assert!(minted.starts_with("req_"), "{minted}");
            assert_eq!(minted.len(), 4 + 16, "{minted}");
            assert!(minted[4..].chars().all(|c| c.is_ascii_hexdigit()), "{minted}");
        }
        assert_ne!(request_id(None).unwrap(), request_id(None).unwrap(), "two mints must differ");
    }

    #[test]
    fn empty_but_non_nil_details_stay_serialised() {
        // Go's `omitempty` on an `interface{}` only drops a *nil* interface, so
        // `v2Error(..., map[string]string{})` really does emit `"details":{}`.
        let j = serde_json::to_string(&V2Envelope::<()>::err(
            v2_code::INVALID_ARGUMENT,
            "参数不合法",
            Some(serde_json::json!({})),
        ))
        .unwrap();
        assert!(j.contains(r#""details":{}"#), "{j}");
    }

    #[test]
    fn code_tables_are_the_upstream_spellings() {
        assert_eq!(LEGACY_CODES.len(), 9);
        assert!(LEGACY_CODES.contains(&"INSUFFICIENT_SCOPE"));
        assert_eq!(
            v2_code::INVALID_ARGUMENT,
            "INVALID_ARGUMENT",
            "v2 uses gRPC-style names, legacy uses HTTP-style ones"
        );
        assert_ne!(v2_code::INTERNAL, "INTERNAL_ERROR");
    }

    #[test]
    fn panic_body_is_the_literal_go_writes() {
        let v: serde_json::Value = serde_json::from_str(PANIC_BODY).unwrap();
        assert_eq!(v["success"], serde_json::Value::Bool(false));
        assert_eq!(v["message"], "internal server error");
        // Not `error`: apiError.ts:16 reads `response.data.message`.
        assert!(v.get("error").is_none(), "{v}");
    }

    #[test]
    fn rate_limit_body_is_the_second_hand_written_literal() {
        let v: serde_json::Value = serde_json::from_str(RATE_LIMIT_BODY).unwrap();
        assert_eq!(v["code"], "RATE_LIMITED");
        assert_eq!(v["message"], "API rate limit exceeded");
        // A code the nine `errResponse` spellings do not include.
        assert!(!LEGACY_CODES.contains(&"RATE_LIMITED"));
    }

    #[test]
    fn frozen_message_is_comparable_by_text() {
        assert_eq!(FrozenMessage("容器不存在"), FrozenMessage("容器不存在"));
        assert_eq!(FrozenMessage("容器不存在").as_str(), "容器不存在");
    }
}
