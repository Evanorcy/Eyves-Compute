// SPDX-License-Identifier: Apache-2.0
//
// Foundational types for the EyvesCloud Rust port.
//
// Provenance: behaviour modelled on EyvesCloud v3.6.37 `backend/internal/config`
// and `backend/internal/api` (Apache-2.0). See NOTICE.

//! Primitives shared by every `eyves-*` crate: clock, identifiers, error envelope, URL grammar.
//!
//! | module | question it answers |
//! |---|---|
//! | [`clock`] | what time is it, in the microsecond integer form **A-6** demands? |
//! | [`error`] | which envelope does this failure leave in, and with which frozen message? |
//! | [`gofilepath`] | what does Go's `path/filepath` make of these two paths, and is one under the other? |
//! | [`gonetip`] | what does Go's `net/netip` make of this address, and does that CIDR cover it? |
//! | [`gob64`] | does Go's `base64.StdEncoding` take this blob, and at which byte offset does it
//! | say it does not? |
//! | [`gohex`] | does Go's `encoding/hex` take this operator-supplied key, and how does it spell it back? |
//! | [`gojson`] | does Go's `encoding/json` accept this document, and what type did each value
//! | end up as — `float64`, raw bytes, or `nil` after a failed conversion? |
//! | [`gostr`] | what does Go's `strconv` make of this stored string, and with which value when it fails? |
//! | [`gostrings`] | does Go see this string as blank, as `true`, or as `ACCEPT`? |
//! | [`gourl`] | what does Go 1.26's `net/url` make of this string, and with which error text? |
//! | [`ids`] | random hex and the virtual MAC form. |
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
//! [`gostrings`] is a move too, in the same direction and for the same reason: `eyves-auth` had grown
//! its own `trim_space` for cookie and JSON attribute parsing, and the config store needs Go's
//! `TrimSpace` for the *same* question — is this stored value blank. The helpers went to
//! [`gostrings`] and `eyves_auth::session::trim_space` is now a re-export.
//!
//! [`gohex`] is new in RS-05b-1 and it is a *rule* rather than a move: RD-27 records that
//! `encoding/hex` — like the other standard libraries above — has exactly one port, in this crate.
//! Three hand-written alphabet tables already exist (`ids`, `eyves_auth::sts`, `eyves_http::serve`) and
//! each is folded into [`gohex`] when the card that touches it next runs, not as a drive-by edit.

pub mod clock;
pub mod error;
pub mod gob64;
pub mod gofilepath;
pub mod gohex;
pub mod gojson;
pub mod gonetip;
pub mod gostr;
pub mod gostrings;
pub mod gourl;
pub mod ids;

pub use clock::{format_rfc3339_us, heartbeat_fresh, now_ms, now_rfc3339, now_us, parse_legacy_ts};
pub use error::{
    FrozenMessage, LEGACY_CODES, LegacyEnvelope, PANIC_BODY, RATE_LIMIT_BODY, V2Envelope,
    request_id, v2_code,
};
pub use ids::{RandError, random_hex, random_virtual_mac};
