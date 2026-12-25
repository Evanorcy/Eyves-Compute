// SPDX-License-Identifier: Apache-2.0
//
// HTTP edge of the EyvesCloud Rust port.
//
// Provenance: behaviour modelled on EyvesCloud v3.6.37+db49fdb
// `backend/internal/server/server.go`, `backend/internal/server/access_policy.go`,
// `backend/internal/api/ratelimit.go` and `backend/internal/config/config.go` (Apache-2.0).
// See NOTICE.

//! Request-edge rules, ported as pure decisions rather than as middleware.
//!
//! | module | contract | upstream |
//! |---|---|---|
//! | [`admin_path`] | **F-1** — the configurable admin entry path | `config.go:1281-1342,1400-1409` |
//! | [`spa`] | **F-1** — placeholder + nonce injection into `index.html` | `server.go:645-692`, `spa_root_test.go` |
//! | [`policy`] | **RA-13** — layer order, body limits, timeouts, gzip, static routing | `server.go:693-899,1010-1019` |
//! | [`routes`] | **RR-1 / RT-9** — the 341-route registration table and the `ServeMux` match | `server.go:118-629`, `net/http` |
//! | [`target`] | **RS-07c** — request line to `url.URL` to the key the matcher uses | `net/http.readRequest`, `net/url.ParseRequestURI` |
//! | [`clientip`] | **RS-07c** — the peer half of `clientAddress`; forwarded-IP policy is **RS-04** | `server.go:52-64` |
//! | [`serve`] | **RS-07c** — HTTP→HTTPS 301, the two denial shapes, `sslEnabled` | `server.go:1094-1160`, `access_policy.go`, `net/http.Redirect` |
//! | [`edge`] | **RS-07d** — the assembly: axum router, hyper connection, rustls, the layer chain | `server.go:693-720,879-897,954-1160` |
//! | [`login_limit`] | failed-login throttle — sliding window, identity cap, Redis fixed window | `api/ratelimit.go:17-147`, `api/redisgate.go:22-35` |
//! | [`embedtree`] | **RS-07e** — which files `//go:embed web/**` selects, and the five build errors it can raise | `embed.go:9`, `cmd/go/internal/load/pkg.go:2122-2305`, `cmd/go/internal/fsys/glob.go` |
//! | [`subpath`] | **RS-08a** — how a subtree handler carves a resource id and a remainder out of `r.URL.Path` | `api/ipam.go:736`, `api/network.go:144`, `api/nodes.go:2957`, `api/apikey.go:93`, `api/admins.go:111`, `api/subuser_apikey.go:91` |
//! | [`content`] | **RS-07h** — the whole response `ServeContent` derives from a name, a modtime and a body | `net/http/fs.go:275-432,437-677,999-1146`, `net/http/server.go:2281-2299` |
//!
//! `edge` is the only module here that opens a socket; everything above it is a decision function, so
//! RS-07a…c stay reviewable (and testable) without a web framework in the graph. Envelopes and request
//! ids live in [`eyves_core::error`], not here.
//!
//! `net/url` itself is not duplicated here either: the escaping, splitting and host-parsing rules this
//! crate needs are [`eyves_core::gourl`]'s, and having two copies of a standard is how a port ends up
//! with two answers to one question (RD-20).

pub mod admin_path;
pub mod clientip;
pub mod content;
pub mod edge;
pub mod embedtree;
pub mod login_limit;
pub mod policy;
pub mod routes;
pub mod serve;
pub mod spa;
pub mod subpath;
pub mod target;

pub use admin_path::{
    AdminPathError, DEFAULT_ADMIN_PATH, RESERVED_ADMIN_PATH_PREFIXES, admin_path_for_request,
    normalize_admin_path,
};
pub use clientip::{client_address, direct_peer};
pub use content::{
    ByteRange, DEFAULT_MAX_CONTENT_RANGES, GO_ZERO_TIME_US, Selected, Served, instant_is_zero,
    is_zero_time, parse_range, serve_content,
};
pub use embedtree::{Entry, Kind, Outcome, resolve_embed};
pub use login_limit::{
    DEFAULT_MAX_FAIL, DEFAULT_MAX_KEYS, DEFAULT_WINDOW_US, JSON_CONTENT_TYPE, LOGIN_RATE_LIMITED_BODY,
    LOGIN_RATE_LIMITED_MESSAGE, LOGIN_RATE_LIMITED_STATUS, LOGIN_WINDOW_KEY_PREFIX, LoginDenial,
    LoginLimiter, SharedError, SharedWindow, login_rate_limited, login_window_key,
};
pub use policy::{
    AGENT_GATEWAY_CHAIN, CACHE_CONTROL_IMMUTABLE, Layer, MAX_BODY_BYTES,
    MAX_STREAMING_UPLOAD_BYTES, NEVER_GZIP_PREFIXES, PANEL_CHAIN, RATE_LIMIT_PATH_PREFIX,
    SERVER_TIMEOUTS, STREAMING_UPLOAD_PREFIXES, ServerTimeouts, StaticAction, body_limit_for,
    gzip_adopted, gzip_skipped_for_path, is_hashed_asset, rate_limit_applies,
    should_compress_content_type, should_compress_path, static_action,
};
pub use routes::{
    NOT_FOUND, REGISTRATIONS, TEMPORARY_REDIRECT, clean_path, Frontend, Match, Registration,
};
// `serve::TEMPORARY_REDIRECT` is deliberately not re-exported: it is the same 307 as
// `routes::TEMPORARY_REDIRECT`, and two names for one frozen status code is one too many.
pub use serve::{
    FORBIDDEN, MOVED_PERMANENTLY, PANEL_ACCESS_BLOCKED_MESSAGE, PANEL_ACCESS_DENIED_MESSAGE,
    PANEL_JSON_PATH_PREFIX, REDIRECT_SERVER_TIMEOUTS, Denial, Redirect, SslPaths, denial_response,
    go_json_string, go_json_string_bytes,
    hex_escape_non_ascii, hex_escape_non_ascii_str, html_escape, https_redirect,
    https_redirect_target, redirect, redirect_listen_addr, ssl_enabled, status_text,
};
pub use spa::{
    ADMIN_NONCE_PLACEHOLDER, ADMIN_PATH_PLACEHOLDER, DEFAULT_CSP, SECURITY_HEADERS, SpaIndex,
    must_serve_spa_index, random_nonce, serve_spa_index,
};
pub use subpath::{
    ADMIN_PREFIXES, API_KEY_PREFIXES, FAILOVER_SUFFIX, IPAM_PREFIXES, NODE_PREFIX,
    SUB_USER_API_KEY_PREFIX, admin_id_from_path, admin_path_rest, api_key_id_from_path,
    ipam_sub_path, network_id_from_path, parse_network_id_path, split_node_sub_path,
    sub_user_api_key_id_from_path,
};
pub use target::{
    RequestLine, Target, TargetError, parse_request_line, parse_target, verdict,
};
