// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/server/server.go:52-64,693-720,879-897,954-1160`
// (`Run`, `recoverPanicMiddleware`, `limitRequestBody`, `apiRateLimitMiddleware`,
// `serveHTTPToHTTPSRedirect`, `httpToHTTPSRedirectHandler`, `warnIfPlaintextExposed`, `sslEnabled`)
// onto axum 0.8.9 / hyper 1.13.1 / tokio 1.55.0 / rustls 0.23.49 (Apache-2.0). See NOTICE.

//! RS-07d: the assembly — where the decision modules meet a real socket.
//!
//! [`crate::routes`] decides, [`crate::target`] parses, [`crate::serve`] writes the frozen response
//! shapes, [`crate::policy`] states the layer order. None of them needed a socket in RS-07a…c and none
//! of them needs one now: this module is the only place in the crate that opens a listener, and it is
//! deliberately thin — every rule it applies is a call into a module that already has a corpus behind
//! it (**RD-19 ①**: one catch-all on the axum side, the frozen `ServeMux` matcher underneath it).
//!
//! # What wiring it taught us (all three change behaviour, so they are written down)
//!
//! * **The request-target has to be rebuilt.** Go's `readRequest` hands `url.ParseRequestURI` the
//!   literal bytes between the method and the version. `hyper::Uri` does not keep those bytes: a
//!   `CONNECT host:port` arrives split into an authority with an empty path, and axum's `Router`
//!   rewrites absolute-form URIs into origin-form before routing (which is why the `original-uri`
//!   feature exists at all). [`wire_target`] is the reconstruction, and `tests/edge_assembly.rs`
//!   replays the `GET` rows of `tests/adapter_target.csv` through a real listener to prove it agrees
//!   with Go for every target hyper accepts.
//! * **`axum::serve` cannot express the H-7 timeouts.** `Serve` exposes `with_graceful_shutdown` and
//!   nothing else, so connections are built from `hyper` directly (`header_read_timeout`,
//!   `max_headers`, `TokioTimer`) — and `ReadTimeout`/`IdleTimeout`, plus hyper's count-vs-Go's-bytes
//!   difference on the header budget, are recorded as **RT-19** instead of being silently dropped.
//!   C-88's "do not swallow" rule applies to gaps in a port, not only to errors in a request.
//! * **Two of Go's knobs have no offline equivalent.** `h2` and every DEFLATE crate are absent from
//!   the registry, so this edge is HTTP/1.1-only (Go negotiates h2 over TLS via ALPN) and
//!   `Layer::Gzip` can set `Cache-Control` but cannot compress. Both are constants — [`GZIP_CAPABILITY`]
//!   and [`HTTP_VERSIONS`] — asserted by tests rather than promised by prose.
//!
//! # What is *not* here
//!
//! Handlers. The registration lines are `tests/route_table.csv`; the closures behind them are
//! RS-08…RS-17. An unregistered pattern answers **501 with the pattern in the body** and logs at error
//! level — never 404, because a 404 tells an operator the panel is working when the port is only half
//! done ([`Dispatch::Unregistered`], and [`Handlers::missing_for`] for the startup check that should
//! make it unreachable).

use std::collections::HashMap;
use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use axum::body::Body;
use axum::extract::OriginalUri;
use axum::response::Response;
use axum::routing::any;
use axum::Router;
use http::header::{CACHE_CONTROL, CONTENT_TYPE, HOST, LOCATION, RETRY_AFTER, X_CONTENT_TYPE_OPTIONS};
use http::{HeaderMap, HeaderValue, Method, Request, Uri};
use hyper_util::rt::{TokioIo, TokioTimer};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use crate::clientip::client_address;
use crate::policy::{
    CACHE_CONTROL_IMMUTABLE, SERVER_TIMEOUTS, body_limit_for, is_hashed_asset, rate_limit_applies,
};
use crate::routes::{Frontend, Match, NOT_FOUND, Registration, TEMPORARY_REDIRECT};
use crate::serve::{
    Denial, Redirect, REDIRECT_SERVER_TIMEOUTS, SslPaths, denial_response, https_redirect, redirect,
    ssl_enabled,
};
use crate::spa::{SpaIndex, random_nonce, serve_spa_index};
use crate::target::{Target, TargetError, parse_target};
use eyves_core::error::{PANIC_BODY, RATE_LIMIT_BODY};

/// Whether this build can gzip a response.
///
/// Not a switch to flip at runtime: it is a statement about the dependency graph. Go's
/// `gzipMiddleware` compresses whenever `Accept-Encoding` says `gzip`; `flate2` and
/// `async-compression` are both absent from the offline registry, so the decision functions in
/// [`crate::policy`] are ported and tested while the encoder is **RT-18**. The edge therefore never
/// emits `Content-Encoding`, which the socket test asserts — a response that *claims* to be gzipped
/// and is not would be worse than an uncompressed one.
pub const GZIP_CAPABILITY: bool = false;

/// What this edge negotiates over ALPN.
///
/// Go's `http.Server` appends `h2` to `NextProtos` whenever TLS is configured, so a browser talking to
/// the Rust panel gets HTTP/1.1 with `Connection: keep-alive` instead — same requests, no multiplexing
/// (**RT-17**). Recorded here so RS-19's systemd unit and the install docs can say it out loud.
pub const HTTP_VERSIONS: &[&str] = &["http/1.1"];

/// The path prefix `http.NotFound` answers for an unknown `/api/...` request (`server.go:616-619`).
pub const NOT_FOUND_MESSAGE: &str = "404 page not found";

// ---------------------------------------------------------------------------
// 1. From `http::Uri` back to the bytes Go parsed
// ---------------------------------------------------------------------------

/// Rebuild the request-target text `http.ReadRequest` passed to `url.ParseRequestURI`.
///
/// Three forms, and the third is the one that bites:
///
/// * origin-form (`/api/login?a=1`) — path and query verbatim. hyper neither decodes nor re-escapes,
///   so `/api/a%2Fb` stays `%2F` here and only *later* becomes Go's `EscapedPath`.
/// * absolute-form (`http://evil.test/x`) — scheme, `://`, authority, then the path. This is what makes
///   [`Target::request_host`] load-bearing: the authority in the target beats the `Host` header.
/// * authority-form (`CONNECT host:port`) — hyper puts it in the authority and leaves the path empty,
///   so re-joining as `//host:port` would not be the text the client sent.
///
/// `*` (asterisk-form, `OPTIONS * HTTP/1.1`) is `uri.path() == "*"` and is returned as-is, which is
/// also what Go parses into `url.URL{}` (empty path ⇒ the SPA catch-all).
///
/// One thing this *cannot* reproduce: a `#` on the request line. Go keeps it in `Path`; `http::Uri`
/// truncates there and has no fragment accessor. See **RT-20** and `edge_1`.
pub fn wire_target(uri: &Uri, method: &Method) -> String {
    let rest = match uri.query() {
        Some(query) => format!("{}?{}", uri.path(), query),
        None => uri.path().to_string(),
    };
    match (uri.scheme(), uri.authority()) {
        (Some(scheme), Some(authority)) => format!("{scheme}://{authority}{rest}"),
        (None, Some(authority)) if method == Method::CONNECT => authority.to_string(),
        (None, Some(authority)) => format!("//{authority}{rest}"),
        _ => rest,
    }
}

/// `r.Host` before the URL's authority is considered: the `Host` header, byte-verbatim.
///
/// Go does not fall back to the connection's local address and does not lower-case anything; an absent
/// header is the empty string, which is what makes the redirect handler fall back to `localhost`
/// (`tests/https_redirect.csv`). Pair it with [`Target::request_host`], which is the rule that
/// actually decides (`server.go`'s `req.Host = req.URL.Host`).
pub fn host_from_headers(headers: &HeaderMap) -> String {
    headers
        .get(HOST)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

/// The `r.RemoteAddr` text Go would see for a socket peer: `ip:port`, IPv6 bracketed.
///
/// `std::net::SocketAddr`'s `Display` and Go's `net.TCPAddr.String` agree byte for byte (`[::1]:443`
/// both), so the string goes straight to [`crate::clientip::direct_peer`].
pub fn remote_addr_text(addr: std::net::SocketAddr) -> String {
    addr.to_string()
}

/// The peer address, carried as a request extension.
///
/// Needed because this edge does not use `axum::serve`, and therefore not `ConnectInfo`'s
/// make-service machinery either: the accept loop inserts this before the router runs.
#[derive(Debug, Clone)]
pub struct RemoteAddr(pub String);

/// The body limit for this request, carried as a request extension (`Layer::LimitRequestBody`).
#[derive(Debug, Clone, Copy)]
pub struct AppliedBodyLimit(pub BodyLimit);

// ---------------------------------------------------------------------------
// 2. The handler table
// ---------------------------------------------------------------------------

/// A boxed handler future: the Rust shape of "call it, get a response".
pub type BoxFuture = Pin<Box<dyn Future<Output = Response<Body>> + Send + 'static>>;

/// One legacy route's handler (Go's `http.HandlerFunc`).
///
/// Object-safe on purpose: the table grows to 47 entries written by ten different cards, and a generic
/// `F: Handler` would push that collection into the type system.
#[derive(Clone)]
pub struct Handler(Arc<dyn Fn(Request<Body>) -> BoxFuture + Send + Sync>);

impl Handler {
    /// Wrap an async function or closure.
    pub fn new<F, Fut>(f: F) -> Self
    where
        F: Fn(Request<Body>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response<Body>> + Send + 'static,
    {
        Self(Arc::new(move |req| Box::pin(f(req))))
    }

    /// Run it.
    pub fn call(&self, req: Request<Body>) -> BoxFuture {
        (self.0)(req)
    }
}

impl std::fmt::Debug for Handler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Handler(<boxed>)")
    }
}

/// Pattern → handler, keyed by the registered pattern so a reviewer can grep any key straight out of
/// `server.go`.
#[derive(Clone, Default)]
pub struct Handlers {
    map: HashMap<&'static str, Handler>,
}

impl Handlers {
    /// An empty table: every route answers 501 until something is registered.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register `handler` under `pattern`, returning what it replaced.
    pub fn insert(&mut self, pattern: &'static str, handler: Handler) -> Option<Handler> {
        self.map.insert(pattern, handler)
    }

    /// The handler registered for a pattern.
    pub fn get(&self, pattern: &str) -> Option<&Handler> {
        self.map.get(pattern)
    }

    /// How many patterns are covered.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Every pattern `frontend` would route to that has no handler.
    ///
    /// A startup check, not a request-path one: RS-19 should refuse to bind with a non-empty answer so
    /// a half-ported edge never serves a 501 to a customer.
    pub fn missing_for(&self, frontend: Frontend) -> Vec<&'static str> {
        frontend
            .table()
            .iter()
            .map(|registration| registration.path)
            .filter(|pattern| !self.map.contains_key(*pattern))
            .collect()
    }
}

// ---------------------------------------------------------------------------
// 3. The seams RS-04 / RS-06 have not filled yet
// ---------------------------------------------------------------------------

/// What `panelAccessMiddleware` decides about a peer (`config.EvaluatePanelAccess`, **RS-04**).
pub enum PanelDecision {
    /// Proceed.
    Allow,
    /// Refuse with 403. `blocked` selects between the two frozen sentences.
    Deny {
        /// The peer matched `blocked_sources` rather than merely missing the allowlist.
        blocked: bool,
    },
}

/// The panel-access policy as the edge sees it.
#[derive(Clone)]
pub struct PanelAccessPolicy(Arc<dyn Fn(&str) -> PanelDecision + Send + Sync>);

impl PanelAccessPolicy {
    /// A policy over a closure.
    pub fn new<F>(f: F) -> Self
    where
        F: Fn(&str) -> PanelDecision + Send + Sync + 'static,
    {
        Self(Arc::new(f))
    }

    /// Allow everything: what an unconfigured panel does (empty allowlist and blocklist), and the only
    /// honest default while `EvaluatePanelAccess` is still Go's (**RS-04**).
    pub fn allow_all() -> Self {
        Self::new(|_| PanelDecision::Allow)
    }

    /// Ask.
    pub fn decide(&self, client: &str) -> PanelDecision {
        (self.0)(client)
    }
}

/// `config.ResolveForwardedIPForRequest`'s answer (**RS-04**). `None` = "use the direct peer".
#[derive(Clone)]
pub struct ForwardedIp(Arc<dyn Fn(&str) -> Option<String> + Send + Sync>);

impl ForwardedIp {
    /// A policy over a closure.
    pub fn new<F>(f: F) -> Self
    where
        F: Fn(&str) -> Option<String> + Send + Sync + 'static,
    {
        Self(Arc::new(f))
    }

    /// Ignore every forwarded header — what upstream does when no proxy is trusted. The 324 untrusted
    /// rows of `tests/remote_host.csv` are exactly this, which is why the default is not a placeholder.
    pub fn none() -> Self {
        Self::new(|_| None)
    }

    /// Ask.
    pub fn resolve(&self, peer: &str) -> Option<String> {
        (self.0)(peer)
    }
}

/// The two fields of `config.GetAPIRateLimit()` the edge reads (`server.go:881-882`).
#[derive(Debug, Clone, Copy, Default)]
pub struct RateLimitConfig {
    /// `cfg.Enabled`.
    pub enabled: bool,
    /// `cfg.PerMinute`; zero disables the limiter even when `enabled` is set.
    pub per_minute: u32,
}

/// `api.AllowVersionedRequestWithQuota`'s answer (**RS-06**'s quota store, not this card).
#[derive(Debug, Clone, Copy)]
pub struct Quota {
    /// Whether this request passes.
    pub allowed: bool,
    /// `X-RateLimit-Limit`.
    pub limit: u32,
    /// `X-RateLimit-Remaining`.
    pub remaining: u32,
    /// `Retry-After` in seconds; the middleware floors it at 1.
    pub retry_after: u32,
}

/// The quota gate.
pub trait QuotaGate: Send + Sync {
    /// Judge one client.
    fn allow(&self, client: &str, per_minute: u32) -> Quota;
}

/// Whether `apiRateLimitMiddleware` inspects this request at all.
///
/// [`rate_limit_applies`] is Go's first three clauses; the fourth — `clientAddress(r) != ""` — needs the
/// peer, so it lives here rather than in `policy.rs`. Dropping it would let a request with no usable
/// address (a unix-socket gateway, an unfilled `RemoteAddr`) consume a bucket nobody can inspect.
pub fn rate_limit_engages(path: &str, cfg: RateLimitConfig, client: &str) -> bool {
    rate_limit_applies(path, cfg.enabled, cfg.per_minute) && !client.is_empty()
}

// ---------------------------------------------------------------------------
// 4. The body limit
// ---------------------------------------------------------------------------

/// `http.MaxBytesReader`'s counter, as a state machine.
///
/// Go's reader is created with `n + 1` so a body of exactly `n` bytes still succeeds — a port that
/// failed at `n` would break every upload whose length equals the limit. The failure surfaces to
/// whoever reads past the end (the handler), not to the router, which is why this is a counter and not
/// a status code.
#[derive(Debug, Clone, Copy)]
pub struct BodyLimit {
    /// `maxBodyBytes` or `maxStreamingUpload`, by path.
    pub limit: u64,
    read: u64,
    exceeded: bool,
}

impl BodyLimit {
    /// Start a limit for `path`; [`body_limit_for`] picks the number.
    pub fn for_path(path: &str) -> Self {
        Self { limit: body_limit_for(path), read: 0, exceeded: false }
    }

    /// The running total.
    pub fn read(&self) -> u64 {
        self.read
    }

    /// Whether the limit has been crossed (every later read then fails too).
    pub fn exceeded(&self) -> bool {
        self.exceeded
    }

    /// Account for `n` bytes. `Err` is Go's `http: request body too large`, once and sticky.
    pub fn take(&mut self, n: u64) -> Result<(), BodyTooLarge> {
        if self.exceeded {
            return Err(BodyTooLarge);
        }
        self.read = self.read.saturating_add(n);
        // `>` and not `>=`: the last admissible byte is number `limit`.
        if self.read > self.limit {
            self.exceeded = true;
            return Err(BodyTooLarge);
        }
        Ok(())
    }
}

/// The error `MaxBytesReader` hands its reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyTooLarge;

impl BodyTooLarge {
    /// Go's error string, frozen because handlers surface it in an error body.
    pub const MESSAGE: &'static str = "http: request body too large";
}

impl std::fmt::Display for BodyTooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(Self::MESSAGE)
    }
}

impl std::error::Error for BodyTooLarge {}

// ---------------------------------------------------------------------------
// 5. Panic recovery
// ---------------------------------------------------------------------------

/// `recoverPanicMiddleware` (`server.go:693-703`).
///
/// `catch_unwind` around the first poll alone would miss a panic raised while the future is being
/// driven, so every poll is wrapped and a panic becomes Go's frozen 500 ([`PANIC_BODY`] through
/// `http.Error`). This is why the workspace release profile moved from `panic = "abort"` to `unwind`
/// (RD-21 ③): with abort there is no such layer to write, and one panicking handler would take down a
/// process supervising a million containers. C-88 (`eyves-execx::gates::no_unwrap_in_shipped_code`, no
/// `unwrap`/`expect` on the request path) stays the first line of defence; this is the second.
///
/// It wraps the **dispatch**, not the connection: upstream's `defer recover()` sits around
/// `next.ServeHTTP`, i.e. it covers handlers and the layers below them, not `net/http`'s own framing.
/// Wrapping the hyper connection instead would swallow hyper bugs as 500s and hide them in the access
/// log, which is the opposite of A-12.
pub fn recover_panic<F>(future: F) -> RecoverPanic<F>
where
    F: Future<Output = Response<Body>>,
{
    RecoverPanic { future: Box::pin(future), state: RecoverState::Pending }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecoverState {
    Pending,
    Panicked,
    Done,
}

/// The wrapper returned by [`recover_panic`].
///
/// The inner future is boxed rather than stored inline so the wrapper itself is `Unpin`: reaching a
/// pinned inner future from `&mut self` would otherwise need `unsafe` (`get_unchecked_mut` +
/// `Pin::new_unchecked`), and one heap allocation per *connection* — not per request — is not a price
/// worth that much risk in a port whose whole review model is "a reviewer can read this".
#[derive(Debug)]
pub struct RecoverPanic<F> {
    future: Pin<Box<F>>,
    state: RecoverState,
}

impl<F: Future<Output = Response<Body>>> Future for RecoverPanic<F> {
    type Output = Response<Body>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.state == RecoverState::Done {
            // Contract violation by a caller, not a request-path panic: say so and stop.
            tracing::error!("polled after completion");
            return Poll::Ready(http_error(500, PANIC_BODY).into_response());
        }
        if this.state == RecoverState::Panicked {
            return Poll::Ready(http_error(500, PANIC_BODY).into_response());
        }
        let polled = catch_unwind(AssertUnwindSafe(|| this.future.as_mut().poll(cx)));
        match polled {
            Ok(Poll::Pending) => Poll::Pending,
            Ok(Poll::Ready(response)) => {
                this.state = RecoverState::Done;
                Poll::Ready(response)
            }
            Err(_) => {
                // Upstream logs `PANIC recovered on %s %s: %v`; the payload text is not reproducible
                // across panic implementations, so only the fact is logged.
                tracing::error!("panic recovered on the request path; answering 500");
                this.state = RecoverState::Panicked;
                Poll::Ready(http_error(500, PANIC_BODY).into_response())
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 6. The responses the edge writes without a handler
// ---------------------------------------------------------------------------

/// A response the edge writes itself: status, headers, body — nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeResponse {
    /// The status to send.
    pub status: u16,
    /// Header name/value pairs. Order as emitted by Go's `Header.WriteSubset` is *not* modelled;
    /// presence and value are the contract.
    pub headers: Vec<(&'static str, String)>,
    /// The body bytes.
    pub body: Vec<u8>,
}

impl EdgeResponse {
    /// Turn it into an axum response.
    pub fn into_response(self) -> Response<Body> {
        let mut builder = Response::builder().status(self.status);
        for (name, value) in &self.headers {
            builder = builder.header(*name, value.clone());
        }
        match builder.body(Body::from(self.body)) {
            Ok(response) => response,
            // Only reachable if a status or header value is unrepresentable, i.e. a bug in this file.
            Err(_) => http_error(500, PANIC_BODY).into_response(),
        }
    }

    /// The value of one header, for tests and for the socket-level assertions.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| *key == name).map(|(_, value)| value.as_str())
    }
}

/// `http.Error(w, message, status)` (`net/http/server.go`).
///
/// `Content-Type: text/plain; charset=utf-8`, `X-Content-Type-Options: nosniff`, body + `\n`. That
/// `nosniff` line is what distinguishes this shape from the hand-written JSON refusals elsewhere in
/// the port ([`crate::serve::denial_response`]'s `/api/` branch, the frozen 429 body), which do *not*
/// set it — `tests/denial_shape.csv` pins both shapes, and `edge_7` below asserts they still agree here.
pub fn http_error(status: u16, message: &str) -> EdgeResponse {
    EdgeResponse {
        status,
        headers: vec![
            (CONTENT_TYPE.as_str(), "text/plain; charset=utf-8".to_string()),
            (X_CONTENT_TYPE_OPTIONS.as_str(), "nosniff".to_string()),
        ],
        body: [message.as_bytes(), b"\n"].concat(),
    }
}

/// The 501 an unregistered pattern answers with. Not a Go shape — Go cannot produce one, because every
/// pattern it registers has a handler.
pub fn unregistered(registration: &'static Registration) -> EdgeResponse {
    tracing::error!(
        pattern = registration.path,
        line = registration.line,
        "route is registered upstream but not yet ported"
    );
    EdgeResponse {
        status: 501,
        headers: vec![
            (CONTENT_TYPE.as_str(), "application/json".to_string()),
            (CACHE_CONTROL.as_str(), "no-store".to_string()),
        ],
        body: format!(
            "{{\"success\":false,\"message\":\"route not implemented: {}\"}}\n",
            registration.path
        )
        .into_bytes(),
    }
}

/// The 400 for a target `hyper` let through that `net/url` rejects.
///
/// Go writes this at the connection level (`HTTP/1.0 400 Bad Request`, `Content-Type: text/plain;
/// charset=utf-8`, `Connection: close`, no body) and usually `hyper` gets there first with its own
/// framing. The parse error text is logged, never echoed: a 400 that quotes the client's bytes back is
/// a reflection primitive.
pub fn bad_target(error: &TargetError) -> EdgeResponse {
    tracing::warn!(detail = %error.as_parse_error(), "request target rejected");
    EdgeResponse {
        status: 400,
        headers: vec![
            (CONTENT_TYPE.as_str(), "text/plain; charset=utf-8".to_string()),
            (X_CONTENT_TYPE_OPTIONS.as_str(), "nosniff".to_string()),
        ],
        body: b"Bad Request\n".to_vec(),
    }
}

// ---------------------------------------------------------------------------
// 7. The dispatcher
// ---------------------------------------------------------------------------

/// What one request resolves to, before any handler runs.
#[derive(Debug)]
pub enum Dispatch {
    /// The target was not parseable by Go's rules.
    BadTarget(TargetError),
    /// `Match::Redirect`: the mux's own 307, with the frozen body shape.
    Redirect(Redirect),
    /// `Match::NotFound`: only reachable in a [`Frontend::Absent`] build.
    NotFound,
    /// `Match::Route` with a handler attached.
    Run {
        /// The registration that matched.
        registration: &'static Registration,
        /// What to call.
        handler: Handler,
    },
    /// `Match::Route` whose handler has not been ported yet.
    Unregistered(&'static Registration),
}

/// A request as the edge sees it: the four things Go reads off `*http.Request` before dispatch.
pub struct Incoming<'a> {
    /// `r.Method`.
    pub method: &'a Method,
    /// The request-target, rebuilt by [`wire_target`].
    pub target_text: &'a str,
    /// The `Host` header (see [`Target::request_host`] for the rule that beats it).
    pub host: &'a str,
    /// `r.RemoteAddr`.
    pub remote_addr: &'a str,
}

impl Edge {
    /// The pure core of one request: parse, then decide.
    ///
    /// Split out from the async chain so a bug in the matcher key or the redirect shape shows up as a
    /// failing unit assertion before it shows up as a failing socket test. The parsed [`Target`] is
    /// returned alongside because the chain needs its decoded path for three more decisions.
    pub fn dispatch(&self, request: &Incoming<'_>) -> (Result<Target, TargetError>, Option<Dispatch>) {
        let parsed = match parse_target(request.method.as_str(), request.target_text) {
            Ok(parsed) => parsed,
            Err(error) => return (Err(error), None),
        };
        let dispatch = match parsed.route(self.frontend, request.method.as_str()) {
            Match::Redirect { location, .. } => Dispatch::Redirect(redirect(
                TEMPORARY_REDIRECT,
                request.method.as_str(),
                location.as_bytes(),
            )),
            Match::NotFound => Dispatch::NotFound,
            Match::Route { registration } => match self.handlers.get(registration.path) {
                Some(handler) => Dispatch::Run { registration, handler: handler.clone() },
                None => Dispatch::Unregistered(registration),
            },
        };
        (Ok(parsed), Some(dispatch))
    }
}

// ---------------------------------------------------------------------------
// 8. The edge
// ---------------------------------------------------------------------------

/// What a file in the embedded FS looks like to the edge.
#[derive(Debug, Clone)]
pub struct StaticFile {
    /// The bytes. `Bytes` rather than `Arc<[u8]>` because it is what `axum::body::Body` takes without a
    /// copy, which is the difference between one and two allocations per static response.
    pub body: bytes::Bytes,
    /// `mime.TypeByExtension`, which is how Go's `http.ServeFile` picks it too. Empty means "this is a
    /// directory", the way `webFS.Open` + `Stat` would have said so.
    pub content_type: String,
}

impl StaticFile {
    /// A directory entry: `is_dir` is what `static_action` keys on.
    pub fn dir() -> Self {
        Self { body: bytes::Bytes::new(), content_type: String::new() }
    }
}

/// The `"/"` handler's inputs: what `setupRoutes` closes over at `server.go:613-641`.
#[derive(Clone)]
pub struct StaticSite {
    /// The embedded `index.html` (`GetEmbeddedFS`, **RD-10**).
    pub index: Arc<String>,
    /// `config.AppConfig.AdminPath`, already normalised.
    pub admin_path: String,
    /// The CSP header value, if the deployment sets one.
    pub csp: Option<String>,
    /// A nonce source: [`crate::spa::random_nonce`] in production, a fixed value in tests.
    pub nonce: Arc<dyn Fn() -> String + Send + Sync>,
    /// Resolving a path in the embedded FS: `None` = `webFS.Open` failed, `Some(dir)` = a directory.
    pub lookup: Arc<dyn Fn(&str) -> Option<StaticFile> + Send + Sync>,
}

impl std::fmt::Debug for StaticSite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StaticSite")
            .field("index_len", &self.index.len())
            .field("admin_path", &self.admin_path)
            .field("csp", &self.csp)
            .finish_non_exhaustive()
    }
}

impl Default for StaticSite {
    fn default() -> Self {
        Self {
            index: Arc::new(String::new()),
            admin_path: crate::admin_path::DEFAULT_ADMIN_PATH.to_string(),
            csp: None,
            nonce: Arc::new(random_nonce),
            lookup: Arc::new(|_| None),
        }
    }
}

/// Assembled edge state: shared by every connection, immutable after startup.
#[derive(Clone)]
pub struct Edge {
    /// Whether the embedded frontend is part of this build (`webFS != nil`).
    pub frontend: Frontend,
    /// Pattern → handler.
    pub handlers: Handlers,
    /// The panel port, needed by the redirect handler's `Location`.
    pub panel_port: u16,
    /// The static catch-all's inputs.
    pub site: StaticSite,
    /// Panel access policy (**RS-04**).
    pub panel_access: PanelAccessPolicy,
    /// Forwarded-IP policy (**RS-04**).
    pub forwarded: ForwardedIp,
    /// `/api/v1/` quota config (**RS-06**).
    pub rate_limit: RateLimitConfig,
    /// The quota gate; `None` = no gate available, so the layer is inert whatever the config says.
    pub quota: Option<Arc<dyn QuotaGate>>,
}

impl std::fmt::Debug for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Edge")
            .field("frontend", &self.frontend)
            .field("handlers", &self.handlers.len())
            .field("panel_port", &self.panel_port)
            .field("rate_limit", &self.rate_limit)
            .finish_non_exhaustive()
    }
}

impl Edge {
    /// An edge with only the static face wired: what RS-07d can honestly build before RS-08.
    pub fn with_static(frontend: Frontend, panel_port: u16, site: StaticSite) -> Self {
        let mut handlers = Handlers::new();
        handlers.insert("/", spa_handler(site.clone()));
        Self {
            frontend,
            handlers,
            panel_port,
            site,
            panel_access: PanelAccessPolicy::allow_all(),
            forwarded: ForwardedIp::none(),
            rate_limit: RateLimitConfig::default(),
            quota: None,
        }
    }

    /// The address `Run` binds: `fmt.Sprintf("0.0.0.0:%d", port)` (`server.go:1004`).
    pub fn listen_addr(&self) -> String {
        format!("0.0.0.0:{}", self.panel_port)
    }
}

// ---------------------------------------------------------------------------
// 9. Response helpers
// ---------------------------------------------------------------------------

fn redirect_to_response(out: &Redirect) -> Response<Body> {
    let mut builder = Response::builder()
        .status(out.status)
        .header(LOCATION, out.location.clone());
    if let Some(content_type) = out.content_type {
        builder = builder.header(CONTENT_TYPE, content_type);
    }
    match builder.body(Body::from(out.body.clone())) {
        Ok(response) => response,
        Err(_) => http_error(500, PANIC_BODY).into_response(),
    }
}

fn denial_to_response(denial: &Denial) -> Response<Body> {
    let mut builder = Response::builder()
        .status(denial.status)
        .header(CONTENT_TYPE, denial.content_type)
        .header(CACHE_CONTROL, denial.cache_control);
    if denial.nosniff {
        builder = builder.header(X_CONTENT_TYPE_OPTIONS, "nosniff");
    }
    match builder.body(Body::from(denial.body.clone())) {
        Ok(response) => response,
        Err(_) => http_error(500, PANIC_BODY).into_response(),
    }
}

/// `gzipMiddleware`'s non-compressing half: the immutable cache header on hashed assets.
///
/// Go sets it *before* `ServeHTTP`, so a handler that writes its own `Cache-Control` wins (the header
/// map is read at `WriteHeader` time); applying it only when absent reproduces that without a response
/// writer to interpose on. Compression itself is [`GZIP_CAPABILITY`].
pub fn stamp_headers(mut response: Response<Body>, path: &str) -> Response<Body> {
    if is_hashed_asset(path) && !response.headers().contains_key(CACHE_CONTROL) {
        response.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static(CACHE_CONTROL_IMMUTABLE));
    }
    response
}

/// The `X-RateLimit-*` pair. Go sets both unconditionally once the layer engages, including on a 429.
fn stamp_quota(response: &mut Response<Body>, quota: &Quota) {
    response.headers_mut().insert("x-ratelimit-limit", HeaderValue::from(quota.limit as u64));
    response.headers_mut().insert("x-ratelimit-remaining", HeaderValue::from(quota.remaining as u64));
}

// ---------------------------------------------------------------------------
// 10. The static catch-all
// ---------------------------------------------------------------------------

/// `serveSPAIndex` with this deployment's template, admin path, nonce and CSP.
pub fn spa_index_for(site: &StaticSite, request_path: &str) -> SpaIndex {
    let nonce = (site.nonce)();
    serve_spa_index(&site.index, request_path, &site.admin_path, &nonce, site.csp.as_deref())
}

/// The `"/"` registration's handler (`server.go:613-641` + `serveSPAIndex`).
///
/// `policy::static_action`'s three branches, keyed on the **decoded** path: upstream tests
/// `r.URL.Path`, not the escaped key the matcher used, which is exactly why `/a%2Fb` and `/a/b` can
/// disagree about whether something is an API path (`tests/adapter_target.csv` has both spellings).
pub fn spa_handler(site: StaticSite) -> Handler {
    Handler::new(move |req: Request<Body>| {
        let site = site.clone();
        Box::pin(async move {
            let uri = req
                .extensions()
                .get::<OriginalUri>()
                .map(|original| original.0.clone())
                .unwrap_or_else(|| req.uri().clone());
            let path = path_of(&uri);
            let found = (site.lookup)(&path);
            let action = crate::policy::static_action(&path, found.is_some(), found.as_ref().is_some_and(|file| file.content_type.is_empty()));
            match action {
                crate::policy::StaticAction::ApiNotFound => {
                    http_error(NOT_FOUND, NOT_FOUND_MESSAGE).into_response()
                }
                crate::policy::StaticAction::ServeFile => match found {
                    Some(file) => match Response::builder()
                        .status(200)
                        .header(CONTENT_TYPE, file.content_type.clone())
                        .body(Body::from(file.body.clone()))
                    {
                        Ok(response) => response,
                        Err(_) => http_error(500, PANIC_BODY).into_response(),
                    },
                    None => http_error(NOT_FOUND, NOT_FOUND_MESSAGE).into_response(),
                },
                crate::policy::StaticAction::SpaIndex => {
                    let injected = spa_index_for(&site, &path);
                    let mut builder = Response::builder()
                        .status(200)
                        .header(CONTENT_TYPE, injected.content_type)
                        .header(CACHE_CONTROL, injected.cache_control);
                    if let Some(csp) = &injected.csp {
                        builder = builder.header("content-security-policy", csp.clone());
                    }
                    match builder.body(Body::from(injected.body)) {
                        Ok(response) => response,
                        Err(_) => http_error(500, PANIC_BODY).into_response(),
                    }
                }
            }
        })
    })
}

/// `r.URL.Path` for a URI this edge can see: the decoded path, lossy where bytes are not UTF-8.
///
/// Falls back to the raw path when Go's own rules reject the target, which is only reachable from a
/// handler that has already been dispatched to — so the fallback is a no-op in practice.
pub fn path_of(uri: &Uri) -> String {
    let target_text = wire_target(uri, &Method::GET);
    match parse_target(Method::GET.as_str(), &target_text) {
        Ok(target) => String::from_utf8_lossy(&target.url.path).into_owned(),
        Err(_) => uri.path().to_string(),
    }
}

// ---------------------------------------------------------------------------
// 11. Startup plan
// ---------------------------------------------------------------------------

/// What `Run()` decides between binding and serving.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartPlan {
    /// TLS on the panel port, plus the redirect listener when configured.
    Tls {
        /// The redirect port, when `> 0` and different from the panel port (`server.go:1073`).
        redirect_port: Option<u16>,
    },
    /// Plain HTTP. `warn_plaintext` is `warnIfPlaintextExposed`'s four-line WARNING.
    Plain {
        /// Whether to log the plaintext warning.
        warn_plaintext: bool,
        /// Redirect listener. Upstream starts it only under TLS, so this is `None` in the plain
        /// branch on purpose: the port exists in config but nothing listens on it.
        redirect_port: Option<u16>,
    },
    /// TLS was declared and cannot be had: fail the start, do not downgrade (#230 family).
    Refused(String),
}

/// `server.go:1036-1083`, as a decision.
///
/// `ssl` is [`crate::serve::ssl_enabled`]'s result, so this stays pure. A `Refused` plan must abort:
/// the whole reason `sslEnabled` returns an error is that the alternative was a panel silently serving
/// admin credentials over plaintext.
pub fn plan_startup(ssl: Result<bool, String>, redirect_port: u16, panel_port: u16) -> StartPlan {
    let redirect = if redirect_port > 0 && redirect_port != panel_port { Some(redirect_port) } else { None };
    match ssl {
        Err(reason) => StartPlan::Refused(reason),
        Ok(true) => StartPlan::Tls { redirect_port: redirect },
        Ok(false) => StartPlan::Plain { warn_plaintext: true, redirect_port: None },
    }
}

/// The plaintext warning's first line (`server.go:1133`), i.e. the one carrying the address.
pub fn plaintext_warning(addr: &str) -> String {
    format!("WARNING: TLS 未启用，面板正以明文 HTTP 监听 {addr}。")
}

// ---------------------------------------------------------------------------
// 12. TLS
// ---------------------------------------------------------------------------

/// Reading a key pair: the seam Go's `tls.LoadX509KeyPair` occupies.
///
/// Production reads files, tests hand back bytes. The `Err` text reaches the handshake log, so it is a
/// `String` rather than an opaque error type.
pub trait KeyPairSource: Send + Sync {
    /// Load `(chain, key)` from two already-resolved paths.
    fn load(
        &self,
        cert_path: &str,
        key_path: &str,
    ) -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>), String>;
}

/// The real source: two `std::fs::read` calls and `rustls-pki-types`' PEM decoder.
///
/// `rustls-pemfile` is not in the offline registry, but `rustls-pki-types` carries the same decoder
/// (`pem::PemObject`), so no hand-rolled base64 is needed: `PrivateKeyDer::from_pem_slice` accepts
/// PKCS#8, PKCS#1 and SEC1 exactly as Go's `LoadX509KeyPair` does, and a chain is every `CERTIFICATE`
/// section in file order.
pub struct FsKeyPairSource;

impl KeyPairSource for FsKeyPairSource {
    fn load(
        &self,
        cert_path: &str,
        key_path: &str,
    ) -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>), String> {
        let cert_pem = std::fs::read(cert_path).map_err(|e| format!("{cert_path}: {e}"))?;
        let chain: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(&cert_pem)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("{cert_path}: {e}"))?;
        if chain.is_empty() {
            return Err(format!("{cert_path}: no certificate found"));
        }
        let key_pem = std::fs::read(key_path).map_err(|e| format!("{key_path}: {e}"))?;
        let key = PrivateKeyDer::from_pem_slice(&key_pem).map_err(|e| format!("{key_path}: {e}"))?;
        Ok((chain, key))
    }
}

/// An in-memory key pair, for tests and for `mode=self_signed` material held in config.
pub struct BytesKeyPairSource {
    /// The PEM bytes of the certificate chain.
    pub cert_pem: Vec<u8>,
    /// The PEM bytes of the private key.
    pub key_pem: Vec<u8>,
}

impl KeyPairSource for BytesKeyPairSource {
    fn load(
        &self,
        _cert_path: &str,
        _key_path: &str,
    ) -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>), String> {
        let chain = CertificateDer::pem_slice_iter(&self.cert_pem)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if chain.is_empty() {
            return Err("no certificate found".to_string());
        }
        let key = PrivateKeyDer::from_pem_slice(&self.key_pem).map_err(|e| e.to_string())?;
        Ok((chain, key))
    }
}

/// The on-demand certificate loader, i.e. Go's `GetCertificate` closure (`server.go:1052-1066`).
///
/// Three carried-over facts, all of them behaviour: the paths are re-allowed **per handshake**
/// (`ResolveSSLPath` again, so a changed allowlist takes effect without a restart), the material is
/// re-read **per handshake** (so a renewed certificate takes effect without a restart), and every
/// failure is a handshake failure rather than a fall back to something else.
pub struct ReloadOnHandshake {
    store: Arc<dyn SslPaths + Send + Sync>,
    cert_path: String,
    key_path: String,
    source: Arc<dyn KeyPairSource>,
}

impl ReloadOnHandshake {
    /// A resolver for one already-resolved `(cert, key)` pair.
    pub fn new(
        store: Arc<dyn SslPaths + Send + Sync>,
        cert_path: String,
        key_path: String,
        source: Arc<dyn KeyPairSource>,
    ) -> Self {
        Self { store, cert_path, key_path, source }
    }
}

impl std::fmt::Debug for ReloadOnHandshake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReloadOnHandshake")
            .field("cert_path", &self.cert_path)
            .field("key_path", &"<redacted>")
            .finish_non_exhaustive()
    }
}

impl rustls::server::ResolvesServerCert for ReloadOnHandshake {
    fn resolve(
        &self,
        _client_hello: rustls::server::ClientHello<'_>,
    ) -> Option<Arc<rustls::sign::CertifiedKey>> {
        let safe_cert = self.store.allow_path(&self.cert_path).ok()?;
        let safe_key = self.store.allow_path(&self.key_path).ok()?;
        let (chain, key) = self.source.load(&safe_cert, &safe_key).ok()?;
        let signing_key = rustls::crypto::ring::sign::any_supported_type(&key).ok()?;
        Some(Arc::new(rustls::sign::CertifiedKey::new(chain, signing_key)))
    }
}

/// The `tls.Config` `Run` builds: TLS 1.2 minimum, nothing else.
///
/// Go sets `MinVersion` and no `MaxVersion`, so rustls' default (TLS 1.3) stays. Cipher suites are
/// rustls' defaults: enumerating them would freeze a list Go does not freeze.
pub fn server_config(resolver: ReloadOnHandshake) -> Result<rustls::ServerConfig, String> {
    // Deprecated in favour of the `aws-lc-rs` provider (post-quantum key agreement), which is not in the
    // offline registry — so `ring` is the provider this port can actually build, and the note is worth
    // keeping visible at the call site rather than being silently allowed away.
    #[allow(deprecated)]
    let mut config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|e| e.to_string())?
    .with_no_client_auth()
    .with_cert_resolver(Arc::new(resolver));
    config.alpn_protocols = HTTP_VERSIONS.iter().map(|p| p.as_bytes().to_vec()).collect();
    Ok(config)
}

/// `server.go:1045-1079`'s TLS branch, as far as this card goes: the acceptor and the resolved pair.
pub fn build_tls_acceptor(
    ssl: &Arc<dyn SslPaths + Send + Sync>,
    source: Arc<dyn KeyPairSource>,
) -> Result<(TlsAcceptor, (String, String)), String> {
    let (cert_path, key_path) = ssl.resolve_paths()?;
    let resolver =
        ReloadOnHandshake::new(Arc::clone(ssl), cert_path.clone(), key_path.clone(), source);
    let config = server_config(resolver)?;
    Ok((TlsAcceptor::from(Arc::new(config)), (cert_path, key_path)))
}

// ---------------------------------------------------------------------------
// 13. Serving
// ---------------------------------------------------------------------------

/// The connection knobs this build applies, resolved from the frozen policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnConfig {
    /// `ReadHeaderTimeout` (15s).
    pub read_header: std::time::Duration,
    /// `MaxHeaderBytes`, applied as hyper's `max_headers`, which counts **headers, not bytes**.
    /// Recorded rather than hidden: 1 MiB of budget is not the same rule as a per-header count
    /// (**RT-19**).
    pub max_headers: usize,
}

impl ConnConfig {
    /// From the frozen `SERVER_TIMEOUTS`.
    pub fn from_policy() -> Self {
        Self::from(SERVER_TIMEOUTS)
    }

    /// From any frozen timeout set (the panel's, or the redirect listener's).
    pub fn from(timeouts: crate::policy::ServerTimeouts) -> Self {
        Self {
            read_header: timeouts.read_header,
            // Go's byte budget over a typical header line; a floor of 1 keeps hyper from disabling it.
            max_headers: (timeouts.max_header_bytes / 64).max(1) as usize,
        }
    }
}

/// Build the hyper http1 connection knobs.
pub fn http1_builder(conn: ConnConfig) -> hyper::server::conn::http1::Builder {
    let mut builder = hyper::server::conn::http1::Builder::new();
    // `header_read_timeout` requires a timer; without this line hyper panics on the first connection.
    builder.timer(TokioTimer::new());
    builder.header_read_timeout(conn.read_header);
    builder.max_headers(conn.max_headers);
    builder
}

/// The axum `Router`: **one** handler, for every path and every method — the whole point of RD-19 ①.
///
/// `fallback` rather than `route("/{*rest}", …)`, so no pattern exists on the axum side at all and
/// nothing can drift between axum's path syntax and the frozen `ServeMux` table. The peer arrives as an
/// extension because this edge does not use `axum::serve`'s `ConnectInfo`.
///
/// The chain order is [`crate::policy::PANEL_CHAIN`]: panic recovery wraps the whole thing at
/// [`serve_connection`], then body limit (recorded for the handler to enforce), panel access, `/api/v1/`
/// quota, the router decision, and `gzipMiddleware`'s header half on the way out.
pub fn router(edge: Arc<Edge>) -> Router {
    Router::new().fallback(any(move |req: Request<Body>| async move {
        let peer = req
            .extensions()
            .get::<RemoteAddr>()
            .map(|remote| remote.0.clone())
            .unwrap_or_default();
        // The absolute-form authority survives only in `OriginalUri`: axum strips it from `uri` before
        // routing, and `req.Host = req.URL.Host` is the rule the redirect handler depends on.
        let uri = req
            .extensions()
            .get::<OriginalUri>()
            .map(|original| original.0.clone())
            .unwrap_or_else(|| req.uri().clone());
        let host = host_from_headers(req.headers());
        let method = req.method().clone();
        let target_text = wire_target(&uri, &method);
        let incoming = Incoming {
            method: &method,
            target_text: &target_text,
            host: &host,
            remote_addr: &peer,
        };
        let (parsed, dispatch) = edge.dispatch(&incoming);
        let target = match parsed {
            Ok(target) => target,
            Err(error) => return bad_target(&error).into_response(),
        };
        let path = String::from_utf8_lossy(&target.url.path).into_owned();

        // Layer::LimitRequestBody: Go wraps `r.Body`, so the failure lands on the handler's first read.
        let (mut parts, body) = req.into_parts();
        parts.extensions.insert(AppliedBodyLimit(BodyLimit::for_path(&path)));
        let req = Request::from_parts(parts, body);

        // Layer::PanelAccess. Note the *decoded* path in the shape test — that is upstream's.
        let client = client_address(&peer, |direct| edge.forwarded.resolve(direct));
        if let PanelDecision::Deny { blocked } = edge.panel_access.decide(&client) {
            return denial_to_response(&denial_response(&path, blocked));
        }

        // Layer::ApiRateLimit.
        let response = if rate_limit_engages(&path, edge.rate_limit, &client)
            && let Some(gate) = edge.quota.clone()
        {
            let quota = gate.allow(&client, edge.rate_limit.per_minute);
            let mut response = if quota.allowed {
                recover_panic(run_dispatch(dispatch, req)).await
            } else {
                let retry = quota.retry_after.max(1);
                let mut response = http_error(429, RATE_LIMIT_BODY).into_response();
                response.headers_mut().insert(RETRY_AFTER, HeaderValue::from(retry));
                response
            };
            stamp_quota(&mut response, &quota);
            response
        } else {
            recover_panic(run_dispatch(dispatch, req)).await
        };

        // Layer::Gzip — header half only, see GZIP_CAPABILITY.
        stamp_headers(response, &path)
    }))
}

/// The router layer, given that the decision is already made.
async fn run_dispatch(dispatch: Option<Dispatch>, req: Request<Body>) -> Response<Body> {
    match dispatch {
        Some(Dispatch::BadTarget(error)) => bad_target(&error).into_response(),
        Some(Dispatch::Redirect(out)) => redirect_to_response(&out),
        Some(Dispatch::NotFound) => http_error(NOT_FOUND, NOT_FOUND_MESSAGE).into_response(),
        Some(Dispatch::Unregistered(registration)) => unregistered(registration).into_response(),
        Some(Dispatch::Run { handler, .. }) => handler.call(req).await,
        // Only reachable when `edge.dispatch` returned a parse error, which the caller has already
        // answered; `None` here is therefore an internal inconsistency, reported as a 500.
        None => {
            tracing::error!("edge: dispatch produced neither a target nor a decision");
            http_error(500, PANIC_BODY).into_response()
        }
    }
}

/// A tower service that stamps the peer address into every request and converts the body.
///
/// A named type rather than `impl Service`, because the connection future has to be `Send` for
/// `tokio::spawn`, and an opaque return type hides the associated `Future` that decides it. One box per
/// *connection* (the service is built once per accepted socket), not per request.
#[derive(Clone)]
pub struct PeerStamped<S> {
    /// The routed service.
    inner: S,
    peer: Arc<str>,
}

impl<S> tower::Service<Request<hyper::body::Incoming>> for PeerStamped<S>
where
    S: tower::Service<
            Request<Body>,
            Response = Response<Body>,
            Error = std::convert::Infallible,
        > + Clone
        + Send
        + 'static,
    S::Future: Send + 'static,
{
    type Response = Response<Body>;
    type Error = std::convert::Infallible;
    type Future =
        Pin<Box<dyn Future<Output = Result<Response<Body>, std::convert::Infallible>> + Send + 'static>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<hyper::body::Incoming>) -> Self::Future {
        let (mut parts, body) = req.map(Body::new).into_parts();
        parts.extensions.insert(RemoteAddr(self.peer.to_string()));
        let mut inner = self.inner.clone();
        Box::pin(inner.call(Request::from_parts(parts, body)))
    }
}

/// Serve one connection, panic-wrapped.
pub async fn serve_connection<I>(
    io: I,
    edge: Arc<Edge>,
    peer: String,
    conn: ConnConfig,
) -> Result<(), hyper::Error>
where
    I: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let service = PeerStamped { inner: router(edge).into_service(), peer: Arc::from(peer) };
    // `with_upgrades` is what keeps WebSSH / VNC / the log streams possible: without it hyper refuses a
    // `101 Switching Protocols` response, and those are the routes `NEVER_GZIP_PREFIXES` exists for.
    http1_builder(conn)
        .serve_connection(
            TokioIo::new(io),
            hyper_util::service::TowerToHyperService::new(service),
        )
        .with_upgrades()
        .await
}

/// Accept loop: TLS or plaintext depending on `acceptor`.
///
/// Returns when `cancel` resolves. A failed accept is logged and skipped, as Go's `Serve` loop does;
/// an accept *error* type that means the listener is dead propagates, because spinning on it would burn
/// a core.
pub async fn serve(
    listener: TcpListener,
    edge: Arc<Edge>,
    acceptor: Option<TlsAcceptor>,
    cancel: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let conn = ConnConfig::from_policy();
    let mut cancel = std::pin::pin!(cancel);
    loop {
        tokio::select! {
            _ = cancel.as_mut() => {
                tracing::info!("edge: shutdown signalled, stopping accept loop");
                return Ok(());
            }
            accepted = listener.accept() => {
                let (stream, addr) = accepted?;
                let edge = Arc::clone(&edge);
                let peer = remote_addr_text(addr);
                let acceptor = acceptor.clone();
                tokio::spawn(async move {
                    let result = match acceptor {
                        Some(acceptor) => match acceptor.accept(stream).await {
                            Ok(tls) => serve_connection(tls, edge, peer, conn).await,
                            Err(e) => {
                                // A client that cannot negotiate is not an error worth a log line each.
                                tracing::debug!(%e, "tls handshake failed");
                                Ok(())
                            }
                        },
                        None => serve_connection(stream, edge, peer, conn).await,
                    };
                    if let Err(e) = result {
                        tracing::debug!(%e, "connection ended with an error");
                    }
                });
            }
        }
    }
}

/// The HTTP→HTTPS listener (`serveHTTPToHTTPSRedirect`), as its own `Router`.
///
/// Separate rather than one more route on the panel's, because upstream runs a separate `http.Server`
/// with its own timeouts and **no** panel-access or rate-limit layer — an unauthenticated redirect
/// service must not be reachable through the policy that governs the panel.
///
/// `Target::request_host` is the reason this takes the parsed target at all: `GET https://evil.test/x`
/// with `Host: panel.test` must redirect to `evil.test`, because Go sets `req.Host` from the URL.
pub fn redirect_router(panel_port: u16) -> Router {
    Router::new().fallback(any(move |req: Request<Body>| async move {
        let uri = req
            .extensions()
            .get::<OriginalUri>()
            .map(|original| original.0.clone())
            .unwrap_or_else(|| req.uri().clone());
        let header_host = host_from_headers(req.headers());
        let target_text = wire_target(&uri, req.method());
        let parsed = match parse_target(req.method().as_str(), &target_text) {
            Ok(parsed) => parsed,
            Err(error) => return bad_target(&error).into_response(),
        };
        let host = parsed.request_host(&header_host);
        let out: Redirect = https_redirect(
            &host,
            panel_port,
            &parsed.request_uri(),
            req.method().as_str(),
        );
        redirect_to_response(&out)
    }))
}

/// Serve the redirect listener: same accept loop, different router, no TLS, its own timeouts.
pub async fn serve_redirect(
    listener: TcpListener,
    panel_port: u16,
    cancel: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let conn = ConnConfig::from(REDIRECT_SERVER_TIMEOUTS);
    let mut cancel = std::pin::pin!(cancel);
    loop {
        tokio::select! {
            _ = cancel.as_mut() => return Ok(()),
            accepted = listener.accept() => {
                let (stream, addr) = accepted?;
                let peer = remote_addr_text(addr);
                let service = PeerStamped {
                    inner: redirect_router(panel_port).into_service(),
                    peer: Arc::from(peer),
                };
                tokio::spawn(async move {
                    // A handler panic is already answered with the frozen 500 inside the router; a panic
                    // escaping hyper's own framing unwinds this task and costs one connection, not the
                    // process — which is the reason for `panic = "unwind"` (RD-21 ③).
                    let _ = http1_builder(conn)
                        .serve_connection(
                            TokioIo::new(stream),
                            hyper_util::service::TowerToHyperService::new(service),
                        )
                        .with_upgrades()
                        .await;
                });
            }
        }
    }
}

/// Everything `Run` needs that is not `internal/config` yet.
pub struct Boot {
    /// Panel port (`config.AppConfig.Port`).
    pub port: u16,
    /// `config.AppConfig.SSL.HTTPRedirectPort`.
    pub redirect_port: u16,
    /// `config.AppConfig.SSL.Enabled`.
    pub ssl_enabled: bool,
    /// The `internal/config` seam behind `sslEnabled` (**RS-04**).
    pub ssl: Arc<dyn SslPaths + Send + Sync>,
    /// The certificate reader; `Arc<FsKeyPairSource>` in production.
    pub key_pair: Arc<dyn KeyPairSource>,
    /// The assembled edge.
    pub edge: Arc<Edge>,
}

/// `Run()`'s first half, up to the point where it would block: bind, then decide TLS.
///
/// The order is upstream's and load-bearing: bind **first**, so a port clash produces the actionable
/// Chinese message instead of a second instance clobbering the running panel's management socket
/// (`server.go:1022-1034`); TLS is looked at only afterwards, so a broken certificate cannot leave a
/// half-started listener behind. Every `Err` here is fatal, including `ssl_enabled`'s — which is the
/// entire point of #230.
pub async fn boot(boot: Boot) -> Result<(TcpListener, Option<TlsAcceptor>, StartPlan), String> {
    let addr = format!("0.0.0.0:{}", boot.port);
    let listener = TcpListener::bind(&addr)
        .await
        .map_err(|e| format!("无法监听 {addr}：{e}"))?;
    let plan = plan_startup(
        ssl_enabled(boot.ssl_enabled, boot.ssl.as_ref()),
        boot.redirect_port,
        boot.port,
    );
    match plan {
        StartPlan::Refused(reason) => Err(reason),
        StartPlan::Tls { .. } => {
            let (acceptor, _) = build_tls_acceptor(&boot.ssl, boot.key_pair)?;
            Ok((listener, Some(acceptor), plan))
        }
        StartPlan::Plain { warn_plaintext: true, .. } => {
            tracing::warn!("{}", plaintext_warning(&addr));
            Ok((listener, None, plan))
        }
        StartPlan::Plain { .. } => Ok((listener, None, plan)),
    }
}

// ---------------------------------------------------------------------------
// 14. Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{MAX_BODY_BYTES, MAX_STREAMING_UPLOAD_BYTES, PANEL_CHAIN};
    use crate::routes::REGISTRATIONS;
    use crate::serve::{PANEL_ACCESS_BLOCKED_MESSAGE, PANEL_ACCESS_DENIED_MESSAGE, redirect_listen_addr};

    fn uri(text: &str) -> Uri {
        text.parse::<Uri>().unwrap_or_else(|_| Uri::from_static("/"))
    }

    /// A `Handler` request with only a URI — `spa_handler` falls back to `req.uri()` when no
    /// `OriginalUri` extension was injected, which is the case for every non-absolute-form request.
    fn request_uri(text: &str) -> Request<Body> {
        Request::builder()
            .method(Method::GET)
            .uri(uri(text))
            .body(Body::empty())
            .unwrap_or_else(|_| Request::new(Body::empty()))
    }

    #[test]
    fn edge_1_wire_target_origin_form_is_verbatim() {
        assert_eq!(wire_target(&uri("/api/login?a=1"), &Method::GET), "/api/login?a=1");
        // hyper keeps percent-escapes untouched; nothing here decodes.
        assert_eq!(wire_target(&uri("/api/a%2Fb"), &Method::GET), "/api/a%2Fb");
        assert_eq!(wire_target(&uri("/api/agent%2Ftasks"), &Method::GET), "/api/agent%2Ftasks");
        // **RT-20**: Go's `url.ParseRequestURI` keeps `#` inside `Path` (`/api/a#frag` → Path
        // `/api/a#frag`, EscapedPath `/api/a%23frag`), but `http::Uri` truncates `PathAndQuery` at the
        // first `#` and exposes no fragment accessor, so the bytes after a `#` on the request line are
        // unrecoverable here. Documented, not hidden: no client sends a fragment in a request target
        // (RFC 9110 §7.1 forbids it) and the only effect is that a hand-crafted `/api/x#y` reaches
        // `/api/x`'s handler instead of the catch-all — a *stricter* route match, never a weaker one.
        assert_eq!(wire_target(&uri("/api/x#f"), &Method::GET), "/api/x");
        assert_eq!(wire_target(&uri("/api/l?a=1#f"), &Method::GET), "/api/l?a=1");
        assert_eq!(wire_target(&uri("/"), &Method::GET), "/");
        assert_eq!(wire_target(&uri("/?"), &Method::GET), "/?");
        assert_eq!(wire_target(&uri("*"), &Method::OPTIONS), "*");
    }

    #[test]
    fn edge_2_wire_target_absolute_and_authority_forms() {
        let absolute = uri("http://evil.test/x");
        assert_eq!(
            wire_target(&absolute, &Method::GET),
            "http://evil.test/x",
            "the authority must survive, or request_host cannot override the Host header"
        );
        assert_eq!(wire_target(&uri("agent.test:8443"), &Method::CONNECT), "agent.test:8443");
    }

    #[test]
    fn edge_3_host_and_peer_text() {
        let mut headers = HeaderMap::new();
        assert_eq!(host_from_headers(&headers), "", "an absent Host is empty, not localhost");
        headers.insert(HOST, HeaderValue::from_static("Panel.Example.COM:8443"));
        assert_eq!(host_from_headers(&headers), "Panel.Example.COM:8443", "no case folding");
        let peer: std::net::SocketAddr = "[::1]:443".parse().unwrap_or("[::1]:0".parse().unwrap_or_else(|_| panic!()));
        assert_eq!(remote_addr_text(peer), "[::1]:443");
    }

    #[test]
    fn edge_4_body_limit_is_maxbytesreader() {
        let mut limit = BodyLimit::for_path("/api/instances");
        assert_eq!(limit.limit, MAX_BODY_BYTES);
        assert!(limit.take(MAX_BODY_BYTES - 1).is_ok());
        assert!(limit.take(1).is_ok(), "exactly at the limit must still pass");
        assert!(limit.take(1).is_err(), "the byte past it must fail");
        assert!(limit.take(1).is_err(), "and the failure is sticky, as Go's is");
        assert_eq!(BodyLimit::for_path("/api/isos/upload-2").limit, MAX_STREAMING_UPLOAD_BYTES);
        assert_eq!(BodyLimit::for_path("/api/isos/upload-2").limit, (20 << 30) + (1024 << 20));
        assert_eq!(BodyTooLarge.to_string(), BodyTooLarge::MESSAGE);
    }

    #[test]
    fn edge_5_rate_limit_engage_conditions() {
        let on = RateLimitConfig { enabled: true, per_minute: 60 };
        assert!(rate_limit_engages("/api/v1/instances", on, "10.0.0.1"));
        assert!(!rate_limit_engages("/api/instances", on, "10.0.0.1"), "legacy spelling");
        assert!(!rate_limit_engages("/api/v1/instances", on, ""), "no client address, no bucket");
        assert!(!rate_limit_engages(
            "/api/v1/instances",
            RateLimitConfig { enabled: true, per_minute: 0 },
            "10.0.0.1"
        ));
    }

    #[test]
    fn edge_6_panic_becomes_the_frozen_500() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap_or_else(|_| panic!("runtime"));
        let panicking = recover_panic(async { panic!("handler blew up") });
        let response = runtime.block_on(panicking);
        assert_eq!(response.status(), 500);
        assert_eq!(
            response.headers().get(X_CONTENT_TYPE_OPTIONS).and_then(|v| v.to_str().ok()),
            Some("nosniff"),
            "http.Error sets it; a hand-written JSON body must not be substituted here"
        );
        let body = runtime
            .block_on(axum::body::to_bytes(response.into_body(), usize::MAX))
            .unwrap_or_else(|_| bytes::Bytes::new());
        assert_eq!(body.as_ref(), [PANIC_BODY.as_bytes(), b"\n"].concat().as_slice());

        // A panic raised after a yield is caught too, which the first-poll-only version would miss.
        let late = recover_panic(async {
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            panic!("late");
        });
        assert_eq!(runtime.block_on(late).status(), 500);
    }

    #[test]
    fn edge_7_http_error_and_denial_agree_on_the_nosniff_rule() {
        let error = http_error(404, NOT_FOUND_MESSAGE);
        assert_eq!(error.status, 404);
        assert_eq!(error.body, b"404 page not found\n");
        assert_eq!(error.header(X_CONTENT_TYPE_OPTIONS.as_str()), Some("nosniff"));
        assert_eq!(error.header(CONTENT_TYPE.as_str()), Some("text/plain; charset=utf-8"));

        // `denial_response`'s JSON branch stays the one shape without nosniff.
        let json = denial_response("/api/x", false);
        assert!(!json.nosniff);
        assert_eq!(json.content_type, "application/json");
        let plain = denial_response("/login", false);
        assert!(plain.nosniff);
        assert_eq!(plain.body, [PANEL_ACCESS_DENIED_MESSAGE.as_bytes(), b"\n"].concat());
        assert_eq!(
            denial_response("/login", true).body,
            [PANEL_ACCESS_BLOCKED_MESSAGE.as_bytes(), b"\n"].concat()
        );
    }

    #[test]
    fn edge_8_start_plan_refuses_to_downgrade() {
        assert_eq!(
            plan_startup(Err("SSL 证书不可读".into()), 0, 8080),
            StartPlan::Refused("SSL 证书不可读".into())
        );
        assert_eq!(plan_startup(Ok(true), 80, 8080), StartPlan::Tls { redirect_port: Some(80) });
        // Same port on both sides would loop; upstream checks it, so the plan must too.
        assert_eq!(plan_startup(Ok(true), 8080, 8080), StartPlan::Tls { redirect_port: None });
        assert_eq!(plan_startup(Ok(true), 0, 8080), StartPlan::Tls { redirect_port: None });
        assert_eq!(
            plan_startup(Ok(false), 80, 8080),
            StartPlan::Plain { warn_plaintext: true, redirect_port: None }
        );
        assert_eq!(
            plaintext_warning("0.0.0.0:8080"),
            "WARNING: TLS 未启用，面板正以明文 HTTP 监听 0.0.0.0:8080。"
        );
        assert_eq!(redirect_listen_addr(80), "0.0.0.0:80");
    }

    #[test]
    fn edge_9_handlers_table_is_the_startup_check() {
        let edge = Edge::with_static(Frontend::Embedded, 8080, StaticSite::default());
        // Only `/` is registered today, so every other pattern is reported — that is the point.
        let missing = edge.handlers.missing_for(Frontend::Embedded);
        assert_eq!(missing.len(), REGISTRATIONS.len() - 1);
        assert!(!missing.contains(&&"/"));
        assert!(missing.contains(&&"/api/login"));
        // An `Absent` build drops the catch-all from the *table*, so the same 340 patterns are still
        // missing and the one registered handler is never consulted. The sets are equal, not the
        // tables: `REGISTRATIONS[0]` is `/` and `Frontend::table` slices it off.
        assert_eq!(Frontend::Embedded.table().len(), REGISTRATIONS.len());
        assert_eq!(Frontend::Absent.table().len(), REGISTRATIONS.len() - 1);
        assert_eq!(Frontend::Embedded.table()[0].path, "/");
        assert_ne!(Frontend::Absent.table()[0].path, "/");
        let absent = edge.handlers.missing_for(Frontend::Absent);
        assert_eq!(absent.len(), missing.len());
        assert!(!absent.contains(&&"/"), "`/` is not an Absent route at all");
        assert_eq!(edge.handlers.len(), 1);
        assert!(!edge.handlers.is_empty());
        assert_eq!(edge.listen_addr(), "0.0.0.0:8080");
    }

    #[test]
    fn edge_10_dispatch_reproduces_the_three_mux_outcomes() {
        let edge = Edge::with_static(Frontend::Embedded, 8080, StaticSite::default());
        let request = Incoming {
            method: &Method::GET,
            target_text: "/api/agent/tasks",
            host: "panel.test",
            remote_addr: "10.0.0.1:5555",
        };
        // `/api/agent/tasks` is registered only as the subtree `/api/agent/tasks/`, so the mux's own
        // 307 fires — the one row in the corpus where the bare form exists (`adapter_target.csv`).
        let (parsed, dispatch) = edge.dispatch(&request);
        assert!(parsed.is_ok());
        match dispatch {
            Some(Dispatch::Redirect(out)) => {
                assert_eq!(out.status, TEMPORARY_REDIRECT);
                assert_eq!(out.location, b"/api/agent/tasks/".to_vec());
            }
            other => panic!(
                "expected a 307, got {:?}",
                std::mem::discriminant(&other.unwrap_or_else(|| panic!("no dispatch")))
            ),
        }
        // `/api/login/` is *not* a redirect: the exact pattern `/api/login` simply does not match and
        // the `/` catch-all takes it, which is `spa_root_test.go`'s premise.
        let (_, dispatch) = edge.dispatch(&Incoming { target_text: "/api/login/", ..request });
        assert!(matches!(dispatch, Some(Dispatch::Run { .. })), "`/api/login/` must reach the catch-all");
        // `/api/login` matches its exact pattern, but this build has no handler for it → the 501 shape,
        // not the 404 the mux itself would have produced.
        let (_, dispatch) = edge.dispatch(&Incoming {
            method: &Method::POST,
            target_text: "/api/login",
            ..request
        });
        match dispatch {
            Some(Dispatch::Unregistered(registration)) => {
                assert_eq!(registration.path, "/api/login");
                assert_eq!(registration.line, 118, "the registration line in server.go, frozen in route_table.csv");
            }
            other => panic!("POST /api/login must be Unregistered, got {other:?}"),
        }
        // `/` is registered, so an unmatched path still runs the catch-all.
        let (_, dispatch) = edge.dispatch(&Incoming { target_text: "/anything", ..request });
        assert!(matches!(dispatch, Some(Dispatch::Run { .. })));
        // With no frontend the same path is a 404 instead.
        let bare = Edge::with_static(Frontend::Absent, 8080, StaticSite::default());
        let (_, dispatch) = bare.dispatch(&Incoming { target_text: "/api/nope", ..request });
        assert!(matches!(dispatch, Some(Dispatch::NotFound)));
    }

    #[test]
    fn edge_11_unregistered_routes_are_loud_not_404() {
        let edge = Edge::with_static(Frontend::Embedded, 8080, StaticSite::default());
        let (_, dispatch) = edge.dispatch(&Incoming {
            method: &Method::GET,
            target_text: "/api/login",
            host: "panel.test",
            remote_addr: "10.0.0.1",
        });
        match dispatch {
            Some(Dispatch::Unregistered(registration)) => {
                let response = unregistered(registration);
                assert_eq!(response.status, 501, "a half-ported edge must not look like a working 404");
                assert_eq!(response.header(CONTENT_TYPE.as_str()), Some("application/json"));
                assert!(response.body.starts_with(b"{\"success\":false,\"message\":\"route not implemented: /api/login\"}"));
            }
            _ => panic!("/api/login has no handler in this build"),
        }
    }

    #[test]
    fn edge_12_immutable_header_only_when_the_handler_stayed_silent() {
        let mut occupied = Response::new(Body::empty());
        occupied.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        let kept = stamp_headers(occupied, "/assets/index-3f9a.js");
        assert_eq!(kept.headers().get(CACHE_CONTROL), Some(&HeaderValue::from_static("no-store")));

        let fresh = stamp_headers(Response::new(Body::empty()), "/assets/index-3f9a.js");
        assert_eq!(
            fresh.headers().get(CACHE_CONTROL),
            Some(&HeaderValue::from_static(CACHE_CONTROL_IMMUTABLE))
        );
        // An unhashed path is never touched, which is the other half of `isHashedAsset`.
        let other = stamp_headers(Response::new(Body::empty()), "/index.html");
        assert!(!other.headers().contains_key(CACHE_CONTROL));
    }

    #[test]
    fn edge_13_spa_handler_injects_and_never_leaves_a_placeholder() {
        let site = StaticSite {
            index: Arc::new(format!(
                "<script nonce=\"{}\" src=\"/app.js\"></script><script>window.__EYVES_ADMIN_PATH__=\"{}\";</script>",
                crate::spa::ADMIN_NONCE_PLACEHOLDER,
                crate::spa::ADMIN_PATH_PLACEHOLDER
            )),
            admin_path: "/secret-entry".to_string(),
            csp: Some(crate::spa::DEFAULT_CSP.to_string()),
            nonce: Arc::new(|| "fixed-nonce".to_string()),
            lookup: Arc::new(|_| None),
        };
        let injected = spa_index_for(&site, "/whatever");
        assert!(!injected.body.contains(crate::spa::ADMIN_NONCE_PLACEHOLDER));
        assert!(injected.body.contains("nonce=\"fixed-nonce\""));
        assert!(injected.csp.as_deref().unwrap_or_default().contains("'nonce-fixed-nonce'"));
        assert_eq!(injected.cache_control, "no-store");
        assert_eq!(injected.content_type, "text/html; charset=utf-8");

        // And through the handler, over the same code path the socket test drives.
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap_or_else(|_| panic!());
        let response = runtime.block_on(spa_handler(site.clone()).call(Request::new(Body::empty())));
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers().get(CACHE_CONTROL), Some(&HeaderValue::from_static("no-store")));
        assert!(
            response.headers().get("content-security-policy").and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains("'nonce-fixed-nonce'"))
        );
        // `/whatever` is outside the configured admin path, so the value is the empty string —
        // `panelPath.ts` then mounts at the root instead of breaking on a literal placeholder.
        assert!(!injected.body.contains(crate::spa::ADMIN_PATH_PLACEHOLDER));
        assert!(injected.body.contains("window.__EYVES_ADMIN_PATH__=\"\";"));
        let on_entry = spa_index_for(&site, "/secret-entry/dashboard");
        assert!(on_entry.body.contains("window.__EYVES_ADMIN_PATH__=\"/secret-entry\";"));
    }

    #[test]
    fn edge_14_static_file_branch_serves_bytes_not_the_spa() {
        let site = StaticSite {
            index: Arc::new("<html>index</html>".to_string()),
            admin_path: "/secret-entry".to_string(),
            csp: None,
            nonce: Arc::new(|| "n".to_string()),
            lookup: Arc::new(|path| match path {
                "/assets/app-1.js" => Some(StaticFile {
                    body: bytes::Bytes::from_static(b"console.log(1)"),
                    content_type: "text/javascript".to_string(),
                }),
                "/" => Some(StaticFile::dir()),
                _ => None,
            }),
        };
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap_or_else(|_| panic!());
        let handler = spa_handler(site);

        let file = runtime.block_on(handler.call(request_uri("/assets/app-1.js")));
        assert_eq!(file.status(), 200);
        assert_eq!(file.headers().get(CONTENT_TYPE), Some(&HeaderValue::from_static("text/javascript")));
        let bytes = runtime
            .block_on(axum::body::to_bytes(file.into_body(), usize::MAX))
            .unwrap_or_else(|_| bytes::Bytes::new());
        assert_eq!(bytes.as_ref(), b"console.log(1)");

        // A directory falls through to the SPA, which is the bug `spa_root_test.go` pins.
        let dir = runtime.block_on(handler.call(request_uri("/")));
        let text = String::from_utf8_lossy(
            &runtime.block_on(axum::body::to_bytes(dir.into_body(), usize::MAX)).unwrap_or_else(|_| bytes::Bytes::new()),
        )
        .into_owned();
        assert_eq!(text, "<html>index</html>");
    }

    #[test]
    fn edge_15_api_paths_under_the_catch_all_are_text_404s() {
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap_or_else(|_| panic!());
        let site = StaticSite {
            lookup: Arc::new(|_| None),
            ..StaticSite::default()
        };
        let response = runtime
            .block_on(spa_handler(site).call(request_uri("/api/does-not-exist")));
        assert_eq!(response.status(), 404);
        assert_eq!(response.headers().get(CONTENT_TYPE), Some(&HeaderValue::from_static("text/plain; charset=utf-8")));
        // Not the JSON envelope: `http.NotFound`, so `nosniff` is present.
        assert_eq!(response.headers().get(X_CONTENT_TYPE_OPTIONS), Some(&HeaderValue::from_static("nosniff")));
    }

    #[test]
    fn edge_16_the_chain_this_module_implements_is_the_frozen_one() {
        // RA-13: the order is a fact about upstream, and this module must not drift from it silently.
        assert_eq!(
            PANEL_CHAIN,
            &[
                crate::policy::Layer::RecoverPanic,
                crate::policy::Layer::LimitRequestBody,
                crate::policy::Layer::PanelAccess,
                crate::policy::Layer::ApiRateLimit,
                crate::policy::Layer::Gzip,
                crate::policy::Layer::Router,
            ]
        );
        assert_eq!(SERVER_TIMEOUTS.max_header_bytes, 1 << 20);
        let conn = ConnConfig::from_policy();
        assert_eq!(conn.read_header, std::time::Duration::from_secs(15));
        assert_eq!(conn.max_headers, (1 << 20) / 64);
        assert_eq!(ConnConfig::from(REDIRECT_SERVER_TIMEOUTS), conn);
    }

    #[test]
    fn edge_17_tls_reader_handles_a_chain_and_all_three_key_types() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tls");
        let cert = dir.join("a.crt").display().to_string();
        let key = dir.join("a.key").display().to_string();
        let (chain, private) = FsKeyPairSource
            .load(&cert, &key)
            .unwrap_or_else(|e| panic!("fixture must load: {e}"));
        assert_eq!(chain.len(), 1);
        assert!(matches!(private, PrivateKeyDer::Pkcs8(_)));
        // The signing path the resolver uses must accept the fixture's ECDSA key.
        assert!(rustls::crypto::ring::sign::any_supported_type(&private).is_ok());
        // A missing file is an error, not a panic, and not a silent fall back.
        assert!(FsKeyPairSource.load(&dir.join("nope.crt").display().to_string(), &key).is_err());
    }

    #[test]
    fn edge_18_config_and_versions_are_the_pinned_ones() {
        // Two capabilities the offline registry cannot provide, asserted rather than promised.
        assert!(!GZIP_CAPABILITY);
        assert_eq!(HTTP_VERSIONS, &["http/1.1"]);

        // The ring provider is the only one vendored here, so the server config has to build from it —
        // a default-features slip would show up as this line failing, not as a confusing runtime error.
        let config = server_config(ReloadOnHandshake::new(
            Arc::new(StubSsl),
            "/cert".into(),
            "/key".into(),
            Arc::new(FsKeyPairSource),
        ));
        assert!(config.is_ok(), "a rustls server config must build from the ring provider");
        assert_eq!(config.ok().map(|built| built.alpn_protocols), Some(vec![b"http/1.1".to_vec()]));
    }

    /// A quota gate with one fixed answer. RS-06 owns the real store; this card only has to show that
    /// the layer around it writes what `apiRateLimitMiddleware` writes.
    struct FixedQuota(Quota);

    impl QuotaGate for FixedQuota {
        fn allow(&self, _client: &str, _per_minute: u32) -> Quota {
            self.0
        }
    }

    /// `server.go:879-902`, at the assembly level: which headers the layer owns, and which branch is
    /// the layer's answer rather than the handler's.
    #[tokio::test]
    async fn edge_19_the_rate_limit_layer_writes_the_frozen_three() {
        use tower::ServiceExt;
        let request = || {
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/access-policy")
                .extension(RemoteAddr("10.0.0.1:5555".to_string()))
                .body(Body::empty())
                .unwrap_or_else(|_| Request::new(Body::empty()))
        };
        let base = Edge {
            rate_limit: RateLimitConfig { enabled: true, per_minute: 60 },
            ..Edge::with_static(Frontend::Embedded, 8080, StaticSite::default())
        };

        // Denied. `retry_after: 0` is the case that matters: Go floors it at 1 rather than promising a
        // client it may retry immediately.
        let denied = Edge {
            quota: Some(Arc::new(FixedQuota(Quota { allowed: false, limit: 60, remaining: 0, retry_after: 0 }))),
            ..base.clone()
        };
        let response = router(Arc::new(denied))
            .oneshot(request())
            .await
            .unwrap_or_else(|_| panic!("the service is infallible"));
        assert_eq!(response.status(), 429, "the refusal is the layer's, not a handler's");
        let headers = response.headers().clone();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap_or_else(|_| bytes::Bytes::new());
        assert_eq!(
            body.as_ref(),
            [RATE_LIMIT_BODY.as_bytes(), b"\n"].concat().as_slice(),
            "the frozen 429 body, http.Error-shaped (so nosniff comes with it)"
        );
        assert_eq!(headers.get(RETRY_AFTER).and_then(|v| v.to_str().ok()), Some("1"));
        assert_eq!(headers.get("x-ratelimit-limit").and_then(|v| v.to_str().ok()), Some("60"));
        assert_eq!(headers.get("x-ratelimit-remaining").and_then(|v| v.to_str().ok()), Some("0"));

        // Allowed: the two counters are still written, `Retry-After` still is not, and the request
        // reaches the router — which here answers 501, because `/api/v1/access-policy` has no handler yet.
        let allowed = Edge {
            quota: Some(Arc::new(FixedQuota(Quota {
                allowed: true,
                limit: 60,
                remaining: 59,
                retry_after: 0,
            }))),
            ..base
        };
        let response = router(Arc::new(allowed))
            .oneshot(request())
            .await
            .unwrap_or_else(|_| panic!("the service is infallible"));
        let headers = response.headers().clone();
        assert_eq!(response.status(), 501, "an unregistered pattern must not be dressed up as a 429 or a 404");
        assert_eq!(headers.get("x-ratelimit-limit").and_then(|v| v.to_str().ok()), Some("60"));
        assert_eq!(headers.get("x-ratelimit-remaining").and_then(|v| v.to_str().ok()), Some("59"));
        assert!(!headers.contains_key(RETRY_AFTER), "Go sets Retry-After only on the denial branch");
    }

    /// The minimum `SslPaths` a test needs: the config builder never calls it.
    struct StubSsl;

    impl SslPaths for StubSsl {
        fn resolve_paths(&self) -> Result<(String, String), String> {
            Err("unused in this test".to_string())
        }

        fn allow_path(&self, path: &str) -> Result<String, String> {
            Err(format!("unused in this test: {path}"))
        }

        fn readable(&self, path: &str) -> Result<(), String> {
            Err(format!("unused in this test: {path}"))
        }
    }
}
