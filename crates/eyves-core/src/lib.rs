// SPDX-License-Identifier: Apache-2.0
//
// Foundational types for the EyvesCloud Rust port.
//
// Provenance: behaviour modelled on EyvesCloud v3.6.37+db49fdb `backend/internal/config`
// and `backend/internal/api` (Apache-2.0). See NOTICE.

//! Primitives shared by every `eyves-*` crate: clock, identifiers, error envelope, URL grammar.
//!
//! | module | question it answers |
//! |---|---|
//! | [`cfg_model`] | what does one stored document look like, field for field, and which bytes does
//! | `json.Marshal` write for it? |
//! | [`clock`] | what time is it, in the microsecond integer form **A-6** demands? |
//! | [`error`] | which envelope does this failure leave in, and with which frozen message? |
//! | [`gofilepath`] | what does Go's `path/filepath` make of these two paths, and is one under the other? |
//! | [`gomime`] | what `Content-Type` does Go's `mime.TypeByExtension` give this extension, on a host that
//! | has no system MIME database at all? |
//! | [`gonetip`] | what does Go's `net/netip` make of this address, and does that CIDR cover it? |
//! | [`goenc`] | what does `json.Marshal` write for a **struct** — field-declaration order, exact
//! | integers, and the same HTML escaper for keys as for values? |
//! | [`gob64`] | does Go's `base64.StdEncoding` take this blob, and at which byte offset does it
//! | say it does not? |
//! | [`gohex`] | does Go's `encoding/hex` take this operator-supplied key, and how does it spell it back? |
//! | [`gojson`] | does Go's `encoding/json` accept this document, and what type did each value
//! | end up as — `float64`, raw bytes, or `nil` after a failed conversion? |
//! | [`godecode`] | when the same document is read into a **struct** instead of a `Value`, which field does
//! | each key land in, what does a mismatched one leave behind, and how does Go word the error? |
//! | [`gostr`] | what does Go's `strconv` make of this stored string, and with which value when it fails? |
//! | [`gostrings`] | does Go see this string as blank, as `true`, or as `ACCEPT`? |
//! | [`gosniff`] | which media type does Go's `http.DetectContentType` sniff from these leading bytes? |
//! | [`gotextproto`] | under which key does `http.Header` store this name, and what does Go trim off a value? |
//! | [`gourl`] | what does Go 1.26's `net/url` make of this string, and with which error text? |
//! | [`ids`] | random hex and the virtual MAC form. |
//! | [`panel_access`] | may this peer reach the panel at all, and which address *is* "this peer"? |
//! | [`fingerprint`] | does this stored value differ from the one on disk — and would a save therefore rewrite
//! | a row whose bytes are identical? |
//!
//! [`cfg_model`], [`panel_access`] and [`fingerprint`] are the three modules here that are not standard
//! library ports, and they are in this crate because RA-1 says `eyves-core` may depend on nothing — so the
//! crate that holds the document type is the crate every *driver* crate can still reach. `EyvescloudConfig` is what `app_meta`
//! decodes into, the handlers take it as an argument, and `eyves-configstore` would have to own it otherwise;
//! RA-2 then forbids a driver crate from owning a type an HTTP handler needs. The cost is that things
//! invented in `eyves-configstore` have to move here and leave a re-export behind (RD-20 for the copy, RD-22②
//! for the move being visibility only).
//!
//! [`panel_access`] is the first of those moves: it judges a `PanelAccessPolicy`, and a `Vec`-based second
//! copy of the same Go struct would have been two answers to one question. The rule for this crate is not
//! "core holds standard libraries" but "core holds what every crate must agree on", and which peers may reach
//! the control plane is that kind of fact. `eyves_configstore::panel_access` resolves as a re-export until
//! RS-19 retires it.
//!
//! [`gourl`] moved here from `eyves-auth` in RS-07c: the request-line adapter in `eyves-http` needs
//! the same `net/url` grammar (`parse`, `escape`, `SplitHostPort`) that the origin allowlist does, and
//! two copies of a standard library would be two answers to one question. `eyves_auth::gourl` still
//! resolves as the re-export it became.
//!
//! [`gofilepath`] and [`gonetip`] are new in RS-04, and [`gonetip`] is partly a *move*: the
//! `netip`/`net` address grammar that `gourl` had to carry for `parse_host` became a module of its own
//! once RS-04 needed `ParsePrefix`, `Masked` and `Contains` too, and `gourl.rs` was one file answering
//! two standard libraries' questions.
//!
//! [`gojson`] is RS-05b-0's move (RD-26), and the reason is the same one RD-20 and RD-22 gave:
//! `encoding/json` is a standard library, not an authentication rule. It was written inside
//! `eyves-auth` because RS-02 was the task that needed it, and RS-05b is the task that needs it
//! *again* — `marshalEncryptingFields` re-marshals a decoded document at the `app_meta` write
//! boundary, and `eyves-configstore` may depend on nothing but this crate. Letting the second
//! consumer reach across to `eyves-auth` would have made the dependency graph say that the config
//! store needs JWT parsing; writing a second encoder would have made it say that one document has
//! two byte sequences. Both halves now live here, and `eyves_auth::gojson` resolves as a re-export.
//!
//! [`godecode`] is RS-04b-2b-2's half of the same standard library. [`gojson`] answers "what *was* this
//! document" — it produces a `Value`, so it has no opinion about struct fields; `app_meta` is read through
//! `json.Unmarshal` into `EyvescloudConfig`, which needs Go's key folding, its per-kind merge rules, and the
//! exact text of the `UnmarshalTypeError` the panel logs. Those are different questions with different code,
//! so [`godecode`] sits beside [`gojson`] rather than inside it, and shares its tokenizer.
//!
//! [`gostrings`] is a move too, in the same direction and for the same reason: `eyves-auth` had grown
//! its own `trim_space` for cookie and JSON attribute parsing, and the config store needs Go's
//! `TrimSpace` for the *same* question — is this stored value blank. The helpers went to
//! [`gostrings`] and `eyves_auth::session::trim_space` is now a re-export.
//!
//! [`gohex`] is new in RS-05b-1 and it is a *rule* rather than a move: RD-27 records that
//! `encoding/hex` — like the other standard libraries above — has exactly one port, in this crate.
//! Three hand-written alphabet tables already exist (`ids`, `eyves_auth::sts`, `eyves_http::serve`) and
//! each is folded into [`gohex`] when the card that touches it next runs, not as a drive-by edit.
//!
//! [`fingerprint`] is not a standard library at all: it is `internal/config`'s own change detector, and it is
//! here because the type it hashes — `EyvescloudConfig` — is here. RA-2 keeps a driver crate from importing
//! another driver crate, so a port living in `eyves-configstore` could not be fed by the code that builds the
//! document; and RA-1 forbids this crate from reaching back, so the answer is not "move the type out" but
//! "put the second standard over it next to the first". It is the one module here that pins a *different*
//! field order than [`goenc`] on purpose: JSON writes declaration order, the fingerprint writes Go's
//! `reflect.Kind` groups, and both are demanded by upstream.

pub mod cfg_model;
pub mod clock;
pub mod error;
pub mod fingerprint;
pub mod goenc;
pub mod gob64;
pub mod godecode;
pub mod gofilepath;
pub mod gomime;
pub mod gohex;
pub mod gojson;
pub mod gonetip;
pub mod gosniff;
pub mod gostr;
pub mod gostrings;
pub mod gotextproto;
pub mod gourl;
pub mod ids;
pub mod panel_access;

pub use clock::{
    HttpTime, format_http_date_us, format_rfc3339_us, heartbeat_fresh, now_ms, now_rfc3339, now_us,
    parse_http_date, parse_legacy_ts,
};
pub use error::{
    FrozenMessage, LEGACY_CODES, LegacyEnvelope, PANIC_BODY, RATE_LIMIT_BODY, V2Envelope,
    request_id, v2_code,
};
pub use ids::{RandError, random_hex, random_virtual_mac};
