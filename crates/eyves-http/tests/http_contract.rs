// SPDX-License-Identifier: Apache-2.0
//
// RS-07 differential contract tests for eyves-http. See NOTICE for provenance.

//! Replays the RS-07 corpora, every column of which is the output of the *real* Go code —
//! `backend/internal/api/ratelimit.go` driven from inside package `api` plus a live RESP stub for the
//! Redis path, and `backend/internal/server/server.go`'s `setupRoutes` driven through a real
//! `*http.ServeMux`. Nothing here encodes what the port author believed the code does.
//!
//! | fixture | records | upstream call | columns |
//! |---|---:|---|---|
//! | `login_limit.csv` | 36 | `loginRateLimiter.allow/recordFail/reset/enforceCapLocked` | verdict trace and bucket-size multiset |
//! | `login_shared.csv` | 24 | the same, with `sharedRedis()` pointed at a real RESP server | trace, memory-map size, and the commands Go sent |
//! | `login_denial.csv` | 6 | `loginRateLimited` through `httptest.ResponseRecorder` | denied, status, Content-Type, body bytes |
//! | `routes.csv` | 1278 | `(*http.ServeMux).Handler` on a mux built by the real `setupRoutes` | matched pattern, route/307/404, Location |
//! | `route_table.csv` | 341 | `go/ast` walk of `server.go`'s `mux.HandleFunc` calls | path, line, cors, guard chain, handler |
//! | `adapter_target.csv` | 112 | `http.ReadRequest` on 93 GET and 19 CONNECT request lines | every `url.URL` field, the error text, `req.Host`, and what the real mux then picked |
//! | `https_redirect.csv` | 1,440 | `httpToHTTPSRedirectHandler` through `httptest.NewRequest` | status, Location, Content-Type, body |
//! | `denial_shape.csv` | 85 | `panelAccessMiddleware` over 5 policies × 17 requests | status, Content-Type, Cache-Control, `X-Content-Type-Options`, body |
//! | `json_string.csv` | 26 | `json.Marshal` on 26 probe strings, 5 of them not valid UTF-8 | input, encoded |
//! | `ssl_state.csv` | 17 | `sslEnabled()` over 17 config states | ready flag, the Chinese error text |
//! | `remote_host.csv` | 486 | `clientAddress()` over 18 addresses × 9 header chains × 3 trust groups | the address the limiter keys on |
//! | `subpath.csv` | 1,725 | the eight unexported `r.URL.Path` remainder helpers, called from inside package `api` | id, sub-action/flag, ok |
//!
//! The Go harnesses were `/tmp/eyves-impl/refbackend/internal/api/loginlimit_oracle_test.go` and
//! `/tmp/eyves-impl/refbackend/internal/server/routeoracle_test.go` (RS-07a/b) plus
//! `adapteroracle_test.go` (RS-07c). That scratch tree is no longer on this host (**RT-52**), so the
//! commands below are the recipe that produced the committed files rather than something that runs
//! today; restoring them means re-authoring the harness inside a fresh copy of the snapshot. Regenerate
//! from a tree at that path with
//!
//! ```text
//! cd /tmp/eyves-impl/refbackend && GOTOOLCHAIN=go1.26.11 GOFLAGS=-mod=mod \
//!   EYVES_RS_GENERATE=1 EYVES_RS_TESTS=/tmp/eyves-rs/crates \
//!   /usr/local/go/bin/go test -count=1 -run TestRealLogin ./internal/api/
//!
//! cd /tmp/eyves-impl/refbackend && GOTOOLCHAIN=go1.26.11 GOFLAGS=-mod=mod \
//!   EYVES_RS_GENERATE=1 EYVES_RS_TESTS=/tmp/eyves-rs/crates \
//!   /usr/local/go/bin/go test -count=1 -run 'TestRealServeMuxRoutes|TestRealRouteTable' ./internal/server/
//!
//! cd /tmp/eyves-impl/refbackend && GOTOOLCHAIN=go1.26.11 GOFLAGS=-mod=mod \
//!   EYVES_RS_GENERATE=1 EYVES_RS_TESTS=/tmp/eyves-rs/crates \
//!   /usr/local/go/bin/go test -count=1 -run \
//!     'TestRealRequestTargetAdapter|TestRealHTTPToHTTPSRedirect|TestRealPanelAccessShape|TestRealSSLEnabledStates|TestRealClientAddress|TestRealJSONStringEncoding' \
//!     ./internal/server/
//! ```
//!
//! RS-08a's oracle is the one generator under version control: `tools/oracles/subpath_oracle_test.go`,
//! which runs against the pinned upstream tree itself because these helpers are unexported and only
//! package `api` can call them.
//!
//! ```text
//! cp tools/oracles/subpath_oracle_test.go /tmp/eyves-3.6.37/backend/internal/api/zz_rs08_oracle_test.go
//! cd /tmp/eyves-3.6.37/backend && GOTOOLCHAIN=go1.26.11 GOPROXY=off \
//!   EYVES_RS_OUT=/tmp/rs08/subpath.csv go test ./internal/api -run TestRealSubPathOracle -count=1
//! ```
//!
//! `routes.csv` is the only fixture here whose *inputs* are also data: the probe list comes from the
//! registered patterns, and the Go harness refuses to verify a fixture that is missing probes it now
//! runs, so coverage cannot shrink by accident.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use csv::ReaderBuilder;
use eyves_core::gotextproto::Header;
use eyves_http::clientip::{client_address, direct_peer};
use eyves_http::content::serve_content;
use eyves_http::login_limit::{
    DEFAULT_MAX_FAIL, DEFAULT_MAX_KEYS, DEFAULT_WINDOW_US, JSON_CONTENT_TYPE, LOGIN_RATE_LIMITED_BODY,
    LOGIN_RATE_LIMITED_MESSAGE, LOGIN_RATE_LIMITED_STATUS, LOGIN_WINDOW_KEY_PREFIX, LoginLimiter,
    SharedError, SharedWindow, login_rate_limited, login_window_key,
};
use eyves_http::routes::{Match, Frontend, REGISTRATIONS};
use eyves_http::subpath;
use eyves_http::serve;
use eyves_http::serve::{
    FORBIDDEN, MOVED_PERMANENTLY, PANEL_ACCESS_BLOCKED_MESSAGE, PANEL_ACCESS_DENIED_MESSAGE,
    REDIRECT_SERVER_TIMEOUTS, SslPaths, denial_response, hex_escape_non_ascii,
    hex_escape_non_ascii_str, html_escape,
    https_redirect, redirect_listen_addr, ssl_enabled, status_text,
};
use eyves_http::target::{parse_request_line, parse_target, verdict};

fn records(name: &str) -> Vec<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(name);
    let file =
        std::fs::File::open(&path).unwrap_or_else(|e| panic!("missing fixture {}: {e}", path.display()));
    let mut rdr = ReaderBuilder::new().has_headers(true).from_reader(file);
    let headers =
        rdr.headers().unwrap_or_else(|e| panic!("{} headers: {e}", path.display())).clone();
    let mut out = Vec::new();
    for (i, result) in rdr.records().enumerate() {
        let rec = result.unwrap_or_else(|e| panic!("{name} row {i}: {e}"));
        out.push(
            (0..headers.len())
                .map(|c| rec.get(c).unwrap_or_else(|| panic!("{name} row {i} column {c}")).to_string())
                .collect(),
        );
    }
    out
}

fn flag(b: bool) -> String {
    b.to_string()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    assert!(s.len() % 2 == 0, "hex string has an odd length: {s:?}");
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or_else(|e| panic!("bad hex at {i}: {e}")))
        .collect()
}

/// `fixtureBool` — the Go harness writes Go's own `strconv.FormatBool`, i.e. `"true"`/`"false"`.
fn got(want: &str, name: &str, column: &str, value: &str, failures: &mut Vec<String>) {
    if value != want {
        failures.push(format!("{name}: {column} = {value:?}, Go said {want:?}"));
    }
}

// ---- the op grammar, mirrored from the Go harness -------------------------------------------

#[derive(Debug, Clone)]
struct Op {
    kind: char,
    key: String,
    offsets_us: Vec<i64>,
}

fn parse_ops(spec: &str) -> Vec<Op> {
    let mut out = Vec::new();
    if spec.is_empty() {
        return out;
    }
    for field in spec.split(';') {
        let parts: Vec<&str> = field.split('|').collect();
        if parts.len() == 1 {
            // `c` is the one keyless op; the Go parser rejects every other single-token field.
            assert_eq!(parts[0], "c", "op {field:?}: want kind|key[|offsets]");
            out.push(Op { kind: 'c', key: String::new(), offsets_us: Vec::new() });
            continue;
        }
        assert!(parts.len() == 2 || parts.len() == 3, "op {field:?}: want kind|key[|offsets]");
        let offsets_us = if parts.len() == 3 && !parts[2].is_empty() {
            parts[2]
                .split(',')
                .map(|o| {
                    o.parse::<i64>()
                        .unwrap_or_else(|e| panic!("op {field:?} offset {o}: {e}"))
                        * 1_000
                })
                .collect()
        } else {
            Vec::new()
        };
        out.push(Op {
            kind: parts[0].chars().next().unwrap_or_else(|| panic!("op {field:?}: empty kind")),
            key: parts[1].to_string(),
            offsets_us,
        });
    }
    out
}

/// Runs one op against a limiter, appending the verdict for the ops that produce one.
///
/// The `a`/`s` offsets are relative to the *call instant*, exactly as the Go harness seeds them
/// relative to the `time.Now()` it reads microseconds before calling. The port is handed that instant
/// explicitly, which is the asymmetry recorded in `login_limit.rs`.
fn run_op(
    l: &mut LoginLimiter,
    op: &Op,
    now_us: i64,
    shared: Option<&dyn SharedWindow>,
    trace: &mut Vec<String>,
) {
    match op.kind {
        's' => l.seed_bucket(&op.key, seeded(op, now_us)),
        'a' => {
            l.seed_bucket(&op.key, seeded(op, now_us));
            trace.push(flag(l.allow(&op.key, now_us, shared)));
        }
        'p' => trace.push(flag(l.allow(&op.key, now_us, shared))),
        'f' => l.record_fail(&op.key, now_us, shared),
        'r' => l.reset(&op.key, shared),
        'c' => l.clear(),
        other => panic!("unknown op kind {other:?}"),
    }
}

/// `seedBucket`: the instants the `a`/`s` op describes, or an empty bucket (which deletes the key).
fn seeded(op: &Op, now_us: i64) -> Vec<i64> {
    op.offsets_us.iter().map(|&off| now_us + off).collect()
}

/// Runs a whole script on a fresh limiter — the in-process sliding window, Redis disabled, which is
/// what the Go harness forces with `redisShared = nil`.
fn run_script(window_us: i64, max_fail: i64, max_keys: i64, ops: &[Op], now_us: i64) -> (Vec<String>, LoginLimiter) {
    let mut l = LoginLimiter::with_limits(window_us, max_fail, max_keys);
    let mut trace = Vec::new();
    for op in ops {
        run_op(&mut l, op, now_us, None, &mut trace);
    }
    (trace, l)
}

// ---- login_limit.csv ------------------------------------------------------------------------

#[test]
fn login_sliding_window_matches_upstream() {
    let rows = records("login_limit.csv");
    let mut failures = Vec::new();
    for row in &rows {
        let (name, window_ms, max_fail, max_keys, ops, want_trace, want_sizes) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5], &row[6]);
        let window_us = window_ms
            .parse::<i64>()
            .unwrap_or_else(|e| panic!("{name}: window_ms {window_ms}: {e}"))
            * 1_000;
        let max_fail = max_fail.parse::<i64>().unwrap_or_else(|e| panic!("{name}: {e}"));
        let max_keys = max_keys.parse::<i64>().unwrap_or_else(|e| panic!("{name}: {e}"));
        let (trace, l) = run_script(window_us, max_fail, max_keys, &parse_ops(ops), 0);
        let got_trace = trace.join(",");
        let got_sizes =
            l.bucket_sizes().iter().map(usize::to_string).collect::<Vec<_>>().join(",");
        got(want_trace, name, "trace", &got_trace, &mut failures);
        got(want_sizes, name, "sizes", &got_sizes, &mut failures);
    }
    assert!(failures.is_empty(), "login window diverged:\n{}", failures.join("\n"));
}

#[test]
fn login_window_never_creates_a_bucket_for_an_untracked_identity() {
    // The memory-DoS guard, restated as an invariant rather than a replay: no sequence of pure reads
    // may grow the map, however many identities ask.
    let mut l = LoginLimiter::new();
    for n in 0..5_000 {
        assert!(l.allow(&format!("10.0.0.{n}:victim"), 1_700_000_000_000_000, None));
    }
    assert_eq!(l.identities(), 0, "allow() must never insert a bucket");
    l.record_fail("10.0.0.1:victim", 1_700_000_000_000_000, None);
    assert_eq!(l.identities(), 1);
}

// ---- login_shared.csv -----------------------------------------------------------------------

/// A reply the stub can put on the wire, as `respFor` spells it.
#[derive(Debug, Clone)]
enum Reply {
    Nil,
    Bulk(String),
    Simple(String),
    Int(i64),
    Array,
}

/// A plan entry: a reply, an `-ERR` reply, or a hang-up. The latter two are indistinguishable to
/// `redisclient.exec` — both are a Go `error` — and only that fact matters to the limiter.
#[derive(Debug, Clone)]
enum Rule {
    Ok(Reply),
    Error(String),
    Close,
}

fn parse_rule(rule: &str) -> Rule {
    if let Some(v) = rule.strip_prefix("bulk:") {
        return Rule::Ok(Reply::Bulk(v.to_string()));
    }
    if let Some(v) = rule.strip_prefix("int:") {
        return Rule::Ok(Reply::Int(v.parse::<i64>().unwrap_or_else(|e| panic!("int rule {rule}: {e}"))));
    }
    if let Some(v) = rule.strip_prefix("err:") {
        return Rule::Error(v.to_string());
    }
    match rule {
        "nil" => Rule::Ok(Reply::Nil),
        "ok" => Rule::Ok(Reply::Simple("OK".to_string())),
        "arr" => Rule::Ok(Reply::Array),
        "close" => Rule::Close,
        other => panic!("unknown reply rule {other:?}"),
    }
}

/// The port-side stand-in for `stubRedis`.
///
/// The real stub is a TCP server and the real `redisclient` dials it, which is how the `commands`
/// column became an *observation* rather than an assumption; here the same plan drives the
/// `SharedWindow` seam, so the port is checked against the same reply rules and the same command
/// log. Commands are recorded in a [`RefCell`] because the trait is `&self` — a live client is
/// shared across goroutines, and a port that needed `&mut self` to log would not be portable to the
/// `Arc<dyn SharedWindow>` the handler will hold.
#[derive(Default)]
struct StubWindow {
    plan: BTreeMap<String, Rule>,
    log: RefCell<Vec<String>>,
}

impl StubWindow {
    /// `parsePlan`.
    fn from_plan(spec: &str) -> Self {
        let mut out = Self::default();
        for pair in spec.split(';').filter(|p| !p.is_empty()) {
            let (key, rule) =
                pair.split_once('=').unwrap_or_else(|| panic!("plan entry {pair:?}: want key=reply"));
            out.plan.insert(key.to_string(), parse_rule(rule));
        }
        out
    }

    /// `stubRedis.decide`'s lookup: a `"<CMD> <key>"` rule wins over a bare key, which wins over
    /// `*`, so one row can give EVAL and GET different answers for the same identity.
    fn rule_for(&self, cmd: &str, key: &str) -> Option<&Rule> {
        self.plan
            .get(&format!("{cmd} {key}"))
            .or_else(|| self.plan.get(key))
            .or_else(|| self.plan.get("*"))
    }

    fn decide(&self, cmd: &str, key: &str, described: &str) -> Result<Reply, SharedError> {
        self.log.borrow_mut().push(described.to_string());
        match self.rule_for(cmd, key) {
            Some(Rule::Ok(reply)) => Ok(reply.clone()),
            Some(Rule::Error(msg)) => Err(SharedError(msg.clone())),
            Some(Rule::Close) => Err(SharedError(format!("stub: connection closed on {cmd} {key}"))),
            // The stub's own fallback: `-ERR stub has no rule for <key>`.
            None => Err(SharedError(format!("stub has no rule for {key}"))),
        }
    }

    /// `stubRedis.commands` — the flattened log the `commands` column stores.
    fn commands(&self) -> String {
        self.log.borrow().join(" ")
    }
}

impl SharedWindow for StubWindow {
    fn get(&self, key: &str) -> Result<Option<String>, SharedError> {
        // `(*Client).Get` hands back `(reply.(string), nil)`: a nil bulk, an integer and an array all
        // read as "the key is not there", and only an `-ERR` or a hang-up is an error.
        match self.decide("GET", key, &format!("GET {key}"))? {
            Reply::Bulk(v) | Reply::Simple(v) => Ok(Some(v)),
            Reply::Nil | Reply::Int(_) | Reply::Array => Ok(None),
        }
    }

    fn incr_window(&self, key: &str, ttl_secs: i64) -> Result<i64, SharedError> {
        // `describeCommand` collapses the EVAL to what identifies it: numkeys, key, TTL.
        let described = format!("EVAL keys=1 {key} ttl={ttl_secs}");
        match self.decide("EVAL", key, &described)? {
            Reply::Int(n) => Ok(n),
            // Go: `reply.(int64)` fails → `redisclient: EVAL 意外回复 %T`, which the limiter treats as
            // a Redis failure and falls back on.
            other => Err(SharedError(format!("redisclient: EVAL 意外回复 {other:?}"))),
        }
    }

    fn del(&self, key: &str) -> Result<(), SharedError> {
        // `(*Client).Del` discards the reply and keeps only the error.
        self.decide("DEL", key, &format!("DEL {key}")).map(|_| ())
    }
}

/// Runs a shared-path script exactly as `TestRealLoginLimiterSharedMatchesFixture` does: a fresh
/// limiter on the production defaults, one stub for the whole script.
fn replay_shared(ops: &[Op], plan: &str) -> (Vec<String>, LoginLimiter, String) {
    let mut l = LoginLimiter::with_limits(DEFAULT_WINDOW_US, DEFAULT_MAX_FAIL, DEFAULT_MAX_KEYS);
    let stub = StubWindow::from_plan(plan);
    let mut trace = Vec::new();
    for op in ops {
        run_op(&mut l, op, 0, Some(&stub), &mut trace);
    }
    (trace, l, stub.commands())
}

#[test]
fn login_shared_window_matches_upstream() {
    let rows = records("login_shared.csv");
    let mut failures = Vec::new();
    for row in &rows {
        let (name, plan, ops, want_trace, want_mem, want_commands) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5]);
        let (trace, l, commands) = replay_shared(&parse_ops(ops), plan);
        got(want_trace, name, "trace", &trace.join(","), &mut failures);
        got(want_mem, name, "mem", &l.identities().to_string(), &mut failures);
        got(want_commands, name, "commands", &commands, &mut failures);
    }
    assert!(failures.is_empty(), "login shared window diverged:\n{}", failures.join("\n"));
}

#[test]
fn login_window_key_is_the_cross_process_contract() {
    // A restarted panel or a second replica must count into the same Redis key. The prefix comes
    // straight from redisgate.go:34, so it is pinned from the corpus rather than from the source.
    let rows = records("login_shared.csv");
    for row in &rows {
        for cmd in row[5].split(" GET ").skip(1) {
            let key = cmd.split_whitespace().next().unwrap_or_default();
            assert!(
                key.starts_with(LOGIN_WINDOW_KEY_PREFIX),
                "{}: Go read {key}, outside the {} prefix",
                row[0],
                LOGIN_WINDOW_KEY_PREFIX
            );
        }
    }
    assert_eq!(login_window_key("u"), "eyves:rl:login:u");
    // The fixed window handed to EVAL is `int64(l.window/time.Second)` — the whole window, 600s.
    let wanted = format!("EVAL keys=1 {} ttl=600", login_window_key("u"));
    assert!(
        rows.iter().any(|r| r[5].contains(&wanted)),
        "no row pins the 600-second EVAL window"
    );
    assert_eq!(DEFAULT_WINDOW_US / 1_000_000, 600);
    assert_eq!(DEFAULT_MAX_FAIL, 5);
    assert_eq!(DEFAULT_MAX_KEYS, 10_000);
}

// ---- login_denial.csv -----------------------------------------------------------------------

#[test]
fn login_denial_response_matches_upstream() {
    let rows = records("login_denial.csv");
    let identity = "frozen-body-key";
    let mut failures = Vec::new();
    for row in &rows {
        let (name, ops, want_denied, want_status, want_ct, want_hex) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5]);
        let parsed = parse_ops(ops);
        assert_eq!(
            parsed.last().map(|o| (o.kind, o.key.as_str())),
            Some(('p', identity)),
            "{name}: the harness probes {identity} with a trailing p|op"
        );
        let mut l = LoginLimiter::with_limits(DEFAULT_WINDOW_US, DEFAULT_MAX_FAIL, DEFAULT_MAX_KEYS);
        let mut trace = Vec::new();
        for op in &parsed[..parsed.len() - 1] {
            run_op(&mut l, op, 0, None, &mut trace);
        }
        let denial = login_rate_limited(&mut l, identity, 0, None);
        // Go's recorder reports 200 with an empty body when the wrapper lets the request through; the
        // port's `None` is the same fact, so only the denial carries status/headers/body.
        let (got_status, got_ct, got_body) = match &denial {
            Some(d) => (d.status.to_string(), d.content_type.to_string(), d.body.as_bytes().to_vec()),
            None => (String::from("200"), String::new(), Vec::new()),
        };
        got(want_denied, name, "denied", &flag(denial.is_some()), &mut failures);
        got(want_status, name, "status", &got_status, &mut failures);
        got(want_ct, name, "content_type", &got_ct, &mut failures);
        got(want_hex, name, "body_hex", &hex(&got_body), &mut failures);
    }
    assert!(failures.is_empty(), "login denial response diverged:\n{}", failures.join("\n"));
}

#[test]
fn login_denial_literals_are_the_upstream_bytes() {
    // The three constants the handler writes, checked against what the corpus recorded rather than
    // against each other.
    let rows = records("login_denial.csv");
    let denied = rows.iter().find(|r| r[2] == "true").expect("the corpus contains at least one denial");
    let body = unhex(&denied[5]);
    assert_eq!(hex(&body), denied[5], "the recorded body_hex is not whole bytes");
    let text = String::from_utf8(body).expect("the 429 body is UTF-8");
    assert_eq!(text, LOGIN_RATE_LIMITED_BODY, "the 429 body bytes drifted");
    assert_eq!(denied[4], JSON_CONTENT_TYPE);
    assert_eq!(denied[3], LOGIN_RATE_LIMITED_STATUS.to_string());
    assert!(LOGIN_RATE_LIMITED_BODY.starts_with("{\"success\":false,\"message\":"));
    assert!(LOGIN_RATE_LIMITED_BODY.ends_with('\n'), "json.Encoder always appends a newline");
    assert!(LOGIN_RATE_LIMITED_BODY.contains(LOGIN_RATE_LIMITED_MESSAGE));
}

// ---- routes.csv ------------------------------------------------------------------------------

/// A subtree pattern without its trailing slash — the form the browser asks for and the mux redirects.
fn bare_of(subtree: &str) -> &str {
    subtree.trim_end_matches('/')
}

/// The `pattern`/`status`/`extra` triple that `observe` writes for one probe. The status comes from
/// [`Match::status`] rather than from a literal, so the corpus checks the port's own status mapping
/// and not just its match tree. `Route` has no status: the mux reached an application handler, and
/// running it would read config and the database.
fn mux_verdict(m: &Match) -> (String, String, String) {
    let status = match m.status() {
        Some(code) => code.to_string(),
        None => "route".to_string(),
    };
    match m {
        Match::Route { registration } => (registration.path.to_string(), status, String::new()),
        Match::Redirect { pattern, location } => {
            (pattern.unwrap_or_default().to_string(), status, location.clone())
        }
        Match::NotFound => (String::new(), status, String::new()),
    }
}

/// Splits a recorded probe into the inputs [`Frontend::find`] takes: the escaped path and the raw
/// query. Every probe in the corpus is already in escaped form, because `url.Parse` keeps a
/// `RawPath` whenever the written path differs from the re-encoded one — so `%2F` and `%2e%2e` must
/// pass through untouched. Only the five non-ASCII probes need encoding, and that is all this does,
/// byte-wise and upper-case hex like `net/url`. A raw space, a `|`, or a malformed `%` would need
/// `url.Parse` semantics (and in places a 400 from `http.ReadRequest`) rather than a helper here;
/// those belong to the server adapter, not to RS-07b.
fn split_target(target: &str) -> (String, Option<String>) {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let mut escaped = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte < 0x80 {
            escaped.push(byte as char);
        } else {
            escaped.push_str(&format!("%{byte:02X}"));
        }
    }
    (escaped, (!query.is_empty()).then(|| query.to_string()))
}

#[test]
fn serve_mux_route_verdicts_match_upstream() {
    let rows = records("routes.csv");
    let mut failures = Vec::new();
    for row in &rows {
        let (target, method, static_col, want_pattern, want_status, want_extra) =
            (&row[0], &row[1], &row[2], &row[3], &row[4], &row[5]);
        let frontend = match static_col.as_str() {
            "web" => Frontend::Embedded,
            "nil" => Frontend::Absent,
            other => panic!("{method} {target}: static column {other:?} is neither web nor nil"),
        };
        let (path, query) = split_target(target);
        let verdict = frontend.find(method, &path, query.as_deref());
        let (got_pattern, got_status, got_extra) = mux_verdict(&verdict);
        let name = format!("{method} {target} static={static_col}");
        // status first: a wrong verdict *kind* makes the other two columns meaningless, and listing
        // both still shows whether the redirect target drifted or only the matched pattern.
        got(want_status, &name, "status", &got_status, &mut failures);
        got(want_pattern, &name, "pattern", &got_pattern, &mut failures);
        got(want_extra, &name, "extra", &got_extra, &mut failures);
    }
    assert!(failures.is_empty(), "ServeMux routing diverged:\n{}", failures.join("\n"));
}

#[test]
fn mux_never_answers_method_not_allowed() {
    // The corpus says so: 1278 rows over nine methods, and not one of them a 405.
    for row in records("routes.csv") {
        assert_ne!(
            row[4], "405",
            "{} {} produced a 405 upstream, so a pattern now carries a method and routes.rs must \
             model methods instead of asserting they are absent",
            row[1], row[0]
        );
    }
    // And the model says why, across the whole table rather than the 13 probed paths: no pattern has
    // a method, so the verdict cannot depend on it. CONNECT is included because it is the one method
    // findHandler treats differently, and the difference is canonicalisation, not matching.
    let methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "TRACE", "CONNECT"];
    for registration in REGISTRATIONS {
        for frontend in [Frontend::Embedded, Frontend::Absent] {
            let want = frontend.find("GET", registration.path, None);
            for method in methods {
                assert_eq!(
                    frontend.find(method, registration.path, None),
                    want,
                    "{frontend:?} {} changed with the method",
                    registration.path
                );
            }
        }
    }
}

/// `find` documents that it takes the *escaped* path. Feeding it a raw one is a caller error, but the
/// port still has to say what happens, because it is the difference between `escape_path` being a
/// faithful `net/url` port and a subset of it. The corpus cannot show this: `observe` hands Go a
/// parsed URL, so the path it matches on is always already escaped.
#[test]
fn find_expects_an_escaped_path() {
    // Same request, two spellings, one verdict each. Both match `/`, and only the escaped one carries
    // the bytes a browser would actually send.
    assert_eq!(
        Frontend::Embedded.find("GET", "/api/登录/./x", None),
        Match::Redirect {
            pattern: Some("/"),
            location: "/api/%E7%99%BB%E5%BD%95/x".to_string(),
        },
        "a raw path is escaped upper-case-hex, byte-wise, exactly as net/url does it"
    );
    assert_eq!(
        Frontend::Embedded.find("GET", "/api/%E7%99%BB%E5%BD%95/./x", None),
        Match::Redirect {
            pattern: Some("/"),
            location: "/api/%25E7%2599%25BB%25E5%25BD%2595/x".to_string(),
        },
        "an escaped path is escaped again on the way out, which is the upstream answer in routes.csv"
    );
}

// ---- route_table.csv -------------------------------------------------------------------------

#[test]
fn route_table_matches_the_ast_walk_of_server_go() {
    let rows = records("route_table.csv");
    assert_eq!(
        rows.len(),
        REGISTRATIONS.len(),
        "route_table.csv has {} records and REGISTRATIONS has {}; setupRoutes grew or lost a route",
        rows.len(),
        REGISTRATIONS.len()
    );
    let mut failures = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let registration = REGISTRATIONS[i];
        let name = format!("route {}", row[0]);
        got(&row[0], &name, "path", registration.path, &mut failures);
        got(&row[1], &name, "line", &registration.line.to_string(), &mut failures);
        got(&row[2], &name, "cors", &flag(registration.cors), &mut failures);
        got(&row[3], &name, "guards", registration.guards, &mut failures);
        got(&row[4], &name, "handler", registration.handler, &mut failures);
    }
    assert!(failures.is_empty(), "route table diverged:\n{}", failures.join("\n"));
}

#[test]
fn route_table_has_the_shape_the_matcher_assumes() {
    // Each of these is an assumption inside `routes.rs`, stated as data. If one stops being true the
    // simplification it licenses is wrong, and the Go oracle refuses to regenerate the corpus
    // anyway — this test is the second, cheaper trip wire, and it names the consequence.
    assert_eq!(REGISTRATIONS.len(), 341, "mux.HandleFunc calls in server.go");
    assert_eq!(
        REGISTRATIONS.iter().filter(|r| r.path != "/").count(),
        340,
        "everything except the static catch-all is under /api"
    );
    assert!(
        REGISTRATIONS[1..].iter().all(|r| r.path.starts_with("/api/")),
        "a non-/api route would change what the SPA fallback means"
    );

    let catch_all = REGISTRATIONS[0];
    assert_eq!(catch_all.path, "/", "Frontend::Absent drops REGISTRATIONS[0] by position");
    assert_eq!(catch_all.line, 614, "server.go:612-614, inside `if webFS != nil`");
    assert!(!catch_all.cors, "the static handler calls setSecurityHeaders itself");
    assert_eq!(catch_all.guards, "");
    assert_eq!(catch_all.handler, "closure");

    let mut previous = "";
    for registration in REGISTRATIONS {
        assert!(
            registration.path > previous,
            "{} follows {}: find_registration takes the longest match by scanning a sorted table \
             from the end",
            registration.path,
            if previous.is_empty() { "the start" } else { previous }
        );
        previous = registration.path;
        assert!(registration.path.starts_with('/'), "{} is not a rooted path", registration.path);
        for forbidden in ['{', '}', '?', '%', ' ', ':'] {
            assert!(
                !registration.path.contains(forbidden),
                "{} contains {forbidden:?}: no method, no wildcard, no query, and a percent-free \
                 path (the bare-subtree target is built from the *decoded* path) all stop holding",
                registration.path
            );
        }
    }

    assert_eq!(
        REGISTRATIONS.iter().filter(|r| r.is_subtree()).count(),
        48,
        "47 subtree patterns plus the catch-all"
    );
    assert_eq!(
        REGISTRATIONS.iter().filter(|r| !r.cors).map(|r| r.path).collect::<Vec<_>>(),
        ["/", "/api/console", "/api/custom-image-blob/", "/api/ssh", "/api/vnc"],
        "the routes that skip corsMiddleware are a CORS and security-header contract"
    );
    assert_eq!(
        REGISTRATIONS.iter().filter(|r| r.handler == "closure").count(),
        7,
        "inline-closure registrations, one of which is the catch-all"
    );
    assert_eq!(
        REGISTRATIONS.iter().filter(|r| r.guards.contains("ScopeMiddleware")).count(),
        7,
        "the ScopeMiddleware routes are the only guards that take an argument"
    );

    // The whole of the bare-subtree redirect: two patterns upstream registered with a trailing slash
    // and not without. Every other subtree pattern has its exact form as well, and because that form
    // is shorter it sorts *before* the subtree pattern, so an end-to-end scan finds the subtree first
    // and the exact-match short-circuit in `bare_subtree` is what stops the redirect.
    let missing_bare: Vec<&str> = REGISTRATIONS
        .iter()
        .filter(|r| {
            r.is_subtree()
                && r.path != "/"
                && !REGISTRATIONS.iter().any(|e| e.path == bare_of(r.path))
        })
        .map(|r| r.path)
        .collect();
    assert_eq!(missing_bare, ["/api/agent/tasks/", "/api/custom-image-blob/"]);
    for subtree in &missing_bare {
        let bare = bare_of(subtree);
        for frontend in [Frontend::Embedded, Frontend::Absent] {
            assert_eq!(
                frontend.find("GET", bare, None),
                Match::Redirect { pattern: Some(*subtree), location: (*subtree).to_string() },
                "{bare} should 307 to {subtree}"
            );
        }
    }
    for registration in REGISTRATIONS {
        if registration.is_subtree()
            && registration.path != "/"
            && !missing_bare.contains(&registration.path)
        {
            let bare = bare_of(registration.path);
            assert_eq!(
                Frontend::Embedded.find("GET", bare, None).status(),
                None,
                "{bare} is registered in its own right, so it must route rather than redirect"
            );
        }
    }
}

// ---- RS-07c: the layer around the router ------------------------------------------------------

/// Inverse of the Go harness's `escCell`, which is what keeps every fixture row on one physical line.
///
/// The harness rewrites `\`, `\n`, `\r`, `\t` and — for cells that are *not* valid UTF-8, such as the
/// decoded path of `/api/%C0%80` — every high byte as `\xHH`. Valid UTF-8 cells go through verbatim, so
/// the frozen Chinese strings stay readable. That last part is why this returns bytes rather than text:
/// a cell can legitimately hold a byte sequence `String` cannot, and the port has to compare it.
fn unescape_cell(cell: &str) -> Vec<u8> {
    let b = cell.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        assert!(i + 1 < b.len(), "cell {cell:?} ends with a lone backslash");
        match b[i + 1] {
            b'\\' => {
                out.push(b'\\');
                i += 2;
            }
            b'n' => {
                out.push(b'\n');
                i += 2;
            }
            b'r' => {
                out.push(b'\r');
                i += 2;
            }
            b't' => {
                out.push(b'\t');
                i += 2;
            }
            b'x' => {
                assert!(i + 4 <= b.len(), "cell {cell:?} has a truncated \\x escape");
                let text = std::str::from_utf8(&b[i + 2..i + 4])
                    .unwrap_or_else(|e| panic!("cell {cell:?} \\x escape: {e}"));
                out.push(
                    u8::from_str_radix(text, 16)
                        .unwrap_or_else(|e| panic!("cell {cell:?} \\x{text}: {e}")),
                );
                i += 4;
            }
            other => panic!("cell {cell:?}: unknown escape \\{}", other as char),
        }
    }
    out
}

/// [`unescape_cell`] for the columns Go stores as text, which is all of them except the decoded-path
/// and query ones.
fn cell_str(cell: &str) -> String {
    String::from_utf8_lossy(&unescape_cell(cell)).into_owned()
}

/// A cell that is not text is reported as hex, so a failure line says which bytes moved.
fn shown(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => format!("{text:?}"),
        Err(_) => format!("hex({})", hex(bytes)),
    }
}

fn got_bytes(want: &[u8], name: &str, column: &str, value: &[u8], failures: &mut Vec<String>) {
    if want != value {
        failures.push(format!("{name}: {column} = {}, Go said {}", shown(value), shown(want)));
    }
}

#[test]
fn request_line_to_matcher_input_matches_upstream() {
    let rows = records("adapter_target.csv");
    let mut failures = Vec::new();
    let mut byte_only_targets = 0usize;
    for row in &rows {
        let raw_target = unescape_cell(&row[0]);
        let want_err = unescape_cell(&row[1]);
        // Two rows carry a raw 0xFF in the query. Go's `url.parse` is byte-oriented and accepts them;
        // the request line RS-07d will actually see cannot, because `http::Uri` — the type `hyper` and
        // `axum` hand over — stores the target as text. Such a request is refused at the HTTP layer,
        // before this code runs, which is a *narrower* input space than Go's and is recorded here as
        // one rather than papered over. Counted, not skipped: if the set grows, so does the gap.
        let Ok(target) = std::str::from_utf8(&raw_target) else {
            assert!(
                want_err.is_empty(),
                "{}: a non-UTF-8 target Go rejected ({})",
                row[0],
                shown(&want_err)
            );
            byte_only_targets += 1;
            continue;
        };
        let name = format!("{} {}", row[14], row[0]);
        let method = row[14].as_str();
        // The Go harness built its wire line out of exactly these two fields, so re-splitting the same
        // line must give them back. `parseRequestLine` cuts at the first two spaces, and no target in
        // the corpus contains one — asserted rather than assumed, because a spaced target would need a
        // different reconstruction (and a different answer from Go).
        assert!(!target.contains(' '), "{name}: a target with a space never reaches the URL parser");
        match parse_request_line(&format!("{method} {target} HTTP/1.1")) {
            Some(parts) => {
                got(method, &name, "line.method", parts.method, &mut failures);
                got(target, &name, "line.target", parts.target, &mut failures);
                got("HTTP/1.1", &name, "line.proto", parts.proto, &mut failures);
            }
            None => failures.push(format!("{name}: the port could not re-parse the line Go built")),
        }
        let target = match parse_target(method, target) {
            Err(err) => {
                got(&cell_str(&row[1]), &name, "read_err", &err.as_parse_error(), &mut failures);
                got("unparsed", &name, "verdict", &row[12], &mut failures);
                for (col, column) in (2..=11).zip([
                    "scheme", "opaque", "u_host", "path", "raw_path", "escaped_path", "raw_query",
                    "request_uri", "req_host", "pattern",
                ]) {
                    got("", &name, column, &row[col], &mut failures);
                }
                got("", &name, "location", &row[13], &mut failures);
                continue;
            }
            Ok(target) => target,
        };
        got("", &name, "read_err", &cell_str(&row[1]), &mut failures);
        got_bytes(row[2].as_bytes(), &name, "scheme", target.url.scheme.as_bytes(), &mut failures);
        got_bytes(&unescape_cell(&row[3]), &name, "opaque", &target.url.opaque, &mut failures);
        got_bytes(&unescape_cell(&row[4]), &name, "u_host", &target.url.host, &mut failures);
        got_bytes(&unescape_cell(&row[5]), &name, "path", &target.url.path, &mut failures);
        got_bytes(&unescape_cell(&row[6]), &name, "raw_path", &target.url.raw_path, &mut failures);
        got_bytes(
            &unescape_cell(&row[7]),
            &name,
            "escaped_path",
            &target.escaped_path(),
            &mut failures,
        );
        got_bytes(&unescape_cell(&row[8]), &name, "raw_query", &target.url.raw_query, &mut failures);
        got_bytes(&unescape_cell(&row[9]), &name, "request_uri", &target.request_uri(), &mut failures);
        // RFC 7230 §5.3, and the reason the redirect listener's `r.Host` is not simply the header: an
        // absolute-form target *replaces* it, so `Host: panel.test` is ignored for `http://evil.test/x`.
        got(&cell_str(&row[10]), &name, "req_host", &target.request_host("panel.test"), &mut failures);
        let matched = target.route(Frontend::Embedded, method);
        let (pattern, status, location) = mux_verdict(&matched);
        // The verdict column twice over: `mux_verdict` derives it from `Match::status` (the same path
        // RS-07b's routes.csv takes) and `verdict` is the adapter's own word for it. They must agree
        // with each other and with Go.
        got(&row[12], &name, "verdict", verdict(&matched), &mut failures);
        got(&row[11], &name, "pattern", &pattern, &mut failures);
        got(&row[12], &name, "verdict", &status, &mut failures);
        got(&row[13], &name, "location", &location, &mut failures);
    }
    assert_eq!(
        byte_only_targets, 2,
        "adapter_target.csv no longer has the two byte-only targets the port cannot receive"
    );
    assert!(failures.is_empty(), "request-line adapter diverged:\n{}", failures.join("\n"));
}

#[test]
fn https_redirect_response_matches_upstream() {
    let rows = records("https_redirect.csv");
    let mut failures = Vec::new();
    let mut rejected = 0usize;
    for row in &rows {
        let host = cell_str(&row[0]);
        let method = cell_str(&row[1]);
        let port: u16 = row[2]
            .parse()
            .unwrap_or_else(|e| panic!("{}: panel_port {:?}: {e}", row[0], row[2]));
        let target = cell_str(&row[3]);
        let name = format!("{method} {target} host={} port={port}", row[0]);
        let parsed = parse_target(&method, &target);
        if row[4] == "rejected" {
            // `httptest.NewRequest` is `http.ReadRequest(method + " " + target + " HTTP/1.0")` and
            // panics with `"invalid NewRequest arguments; " + err` — so the recorded panic text *is* the
            // parse error, and comparing it checks this port's error text against Go's twice over.
            rejected += 1;
            match parsed {
                Ok(_) => failures.push(format!("{name}: Go rejected this target, the port parsed it")),
                Err(err) => got(
                    &cell_str(&row[7]),
                    &name,
                    "panic",
                    &format!("panic:invalid NewRequest arguments; {}", err.as_parse_error()),
                    &mut failures,
                ),
            }
            continue;
        }
        let Ok(target) = parsed else {
            failures.push(format!("{name}: the port rejected a target Go served"));
            continue;
        };
        let response = https_redirect(&host, port, &target.request_uri(), &method);
        got(&row[4], &name, "status", &response.status.to_string(), &mut failures);
        got_bytes(&unescape_cell(&row[5]), &name, "location", &response.location, &mut failures);
        got(&row[6], &name, "content_type", response.content_type.unwrap_or_default(), &mut failures);
        got_bytes(&unescape_cell(&row[7]), &name, "body", &response.body, &mut failures);
    }
    assert!(rejected > 0, "no row pins a target the redirect listener cannot be handed");
    assert!(failures.is_empty(), "HTTP→HTTPS redirect diverged:\n{}", failures.join("\n"));
}

#[test]
fn redirect_listener_shape_is_the_one_server_go_builds() {
    // `serveHTTPToHTTPSRedirect` cannot appear in a fixture: it is an `http.Server` literal inside a
    // function that then blocks on `ListenAndServe`. Its four values are pinned here instead — each one
    // is a limit an operator's reverse proxy or a bandwidth test depends on, and the listener address is
    // a deliberate IPv4-only choice, not an oversight.
    assert_eq!(redirect_listen_addr(8998), "0.0.0.0:8998");
    assert_eq!(redirect_listen_addr(80), "0.0.0.0:80");
    assert_eq!(REDIRECT_SERVER_TIMEOUTS.read_header, Duration::from_secs(15));
    assert_eq!(REDIRECT_SERVER_TIMEOUTS.read, Duration::from_secs(30));
    assert_eq!(REDIRECT_SERVER_TIMEOUTS.idle, Duration::from_secs(120));
    assert_eq!(
        REDIRECT_SERVER_TIMEOUTS.max_header_bytes,
        1 << 20,
        "the redirect server leaves MaxHeaderBytes at zero, which http.Server fills in with \
         DefaultMaxHeaderBytes — the same 1 MiB the panel server sets explicitly"
    );
    // The three statuses this edge writes, and the status text rule: an unmapped code writes no body at
    // all rather than one this port invented.
    assert_eq!(MOVED_PERMANENTLY, 301);
    assert_eq!(serve::TEMPORARY_REDIRECT, 307);
    assert_eq!(FORBIDDEN, 403);
    assert_eq!(status_text(MOVED_PERMANENTLY), Some("Moved Permanently"));
    assert_eq!(status_text(418), None);
    // `htmlEscape`'s five entities, which is what makes an attacker-supplied `"` inert in the body.
    assert_eq!(
        html_escape(b"<a href=\"x\">'&</a>"),
        b"&lt;a href=&#34;x&#34;&gt;&#39;&amp;&lt;/a&gt;".to_vec()
    );
    // `hexEscapeNonASCII` leaves ASCII alone, including an already-escaped `%FF`, and lower-cases the rest.
    assert_eq!(hex_escape_non_ascii(b"%FFa\xff"), b"%FFa%ff".to_vec());
    assert_eq!(
        hex_escape_non_ascii_str("日本"),
        "%e6%97%a5%e6%9c%ac",
        "the query is not escaped by url.URL.String, so this pass is the only one that sees it"
    );
    // The two refusal sentences are different on purpose; one of them is asserted against the corpus
    // above, and this pins the other one's text next to it.
    assert_eq!(
        PANEL_ACCESS_DENIED_MESSAGE,
        "Access denied by panel source policy"
    );
    assert_ne!(PANEL_ACCESS_DENIED_MESSAGE, PANEL_ACCESS_BLOCKED_MESSAGE);
    assert_eq!(
        String::from_utf8(denial_response("/login", false).body),
        Ok("Access denied by panel source policy\n".to_string())
    );
    assert!(!denial_response("/api/version", true).nosniff, "the JSON branch is written by hand, not by http.Error");
    assert!(denial_response("/api", true).nosniff, "/api without the slash is not an API path to Go");
}

#[test]
fn panel_access_denial_shape_matches_upstream() {
    let rows = records("denial_shape.csv");
    let mut failures = Vec::new();
    let mut denied = 0usize;
    let mut skipped = 0usize;
    for row in &rows {
        let (policy, path) = (&row[0], &row[1]);
        // With a forwarded header present the *decision* can depend on `ResolveForwardedIPForRequest`,
        // which is config's (RS-04). Without one there is nothing to resolve and the peer alone decides,
        // so the refusal shape below is attributable to `internal/server`.
        if !(row[3].is_empty() && row[4].is_empty() && row[5].is_empty()) {
            skipped += 1;
            continue;
        }
        let name = format!("{policy} {}", row[2]);
        if row[6] == "204" {
            // The allow path writes nothing at all. Pinned as data: a port that sets Cache-Control on
            // every response, or that 403s where Go let the request through, shows up here.
            for (col, column) in (7..=10).zip(["content_type", "cache_control", "nosniff", "body"]) {
                got("", &name, column, &row[col], &mut failures);
            }
            got("true", &name, "reached_next", &row[11], &mut failures);
            continue;
        }
        denied += 1;
        let want_body = unescape_cell(&row[10]);
        // Which of the two messages upstream chose is the *output*; reading it back is the only way this
        // card can supply `blocked`, whose meaning belongs to RS-04. Everything else — the `/api/`
        // branch, the JSON bytes, the two headers — is then the port's own answer to compare.
        let blocked = want_body
            .windows(PANEL_ACCESS_BLOCKED_MESSAGE.len())
            .any(|w| w == PANEL_ACCESS_BLOCKED_MESSAGE.as_bytes());
        let denial = denial_response(path, blocked);
        got(&row[6], &name, "status", &denial.status.to_string(), &mut failures);
        got(&row[7], &name, "content_type", denial.content_type, &mut failures);
        got(&row[8], &name, "cache_control", denial.cache_control, &mut failures);
        got(&row[9], &name, "nosniff", if denial.nosniff { "nosniff" } else { "" }, &mut failures);
        got_bytes(&want_body, &name, "body", &denial.body, &mut failures);
        got("false", &name, "reached_next", &row[11], &mut failures);
    }
    assert!(denied > 0, "no denial rows left to assert — did the harness change?");
    assert!(skipped > 0, "the forwarded-header rows are RS-04's corpus and should still be present");
    assert!(failures.is_empty(), "panel access refusal diverged:\n{}", failures.join("\n"));
}

/// `SslPaths` over a recorded answer, with the call order visible afterwards.
///
/// The three methods are config's, so this stub deliberately does not *implement* them — it hands back
/// one fixed answer and records that it was asked, which is all `sslEnabled`'s contract needs: order,
/// short-circuiting, and the Chinese wrapper each error gets.
struct StubPaths {
    resolve: Result<(String, String), String>,
    log: RefCell<Vec<String>>,
}

impl StubPaths {
    fn new(resolve: Result<(String, String), String>) -> Self {
        Self { resolve, log: RefCell::new(Vec::new()) }
    }
}

impl SslPaths for StubPaths {
    fn resolve_paths(&self) -> Result<(String, String), String> {
        self.log.borrow_mut().push("resolve".to_string());
        self.resolve.clone()
    }

    fn allow_path(&self, path: &str) -> Result<String, String> {
        self.log.borrow_mut().push(format!("allow:{path}"));
        Err("RS-04 territory: the port must not reach this step in the asserted rows".to_string())
    }

    fn readable(&self, path: &str) -> Result<(), String> {
        self.log.borrow_mut().push(format!("stat:{path}"));
        Err("RS-04 territory: the port must not reach this step in the asserted rows".to_string())
    }
}

/// `encoding/json.appendString`, replayed against the 26 probes upstream ran through `json.Marshal`.
///
/// The inputs are raw **bytes**, five of which are not valid UTF-8 — a Go `string` is a byte string, and
/// a percent-decoded path segment reaches this encoder with whatever bytes the client sent. So `encoded`
/// is compared byte-for-byte, and the rows that *are* text additionally prove the `&str` wrapper agrees.
#[test]
fn json_string_encoding_matches_upstream() {
    let rows = records("json_string.csv");
    let mut failures = Vec::new();
    let mut byte_only = 0usize;
    for row in &rows {
        let input = unescape_cell(&row[0]);
        let want = unescape_cell(&row[1]);
        let name = shown(&input);
        got_bytes(&want, &name, "encoded", serve::go_json_string_bytes(&input).as_bytes(), &mut failures);
        match std::str::from_utf8(&input) {
            Ok(text) => got_bytes(
                &want,
                &name,
                "str wrapper",
                serve::go_json_string(text).as_bytes(),
                &mut failures,
            ),
            Err(_) => byte_only += 1,
        }
    }
    // The non-text rows are exactly the ones the `&str` wrapper cannot express. If this count moves, the
    // corpus moved with it, and the table above, the size assertion below, and NOTICE have to follow.
    assert_eq!(byte_only, 5, "json_string.csv non-UTF-8 row count changed");
    assert!(failures.is_empty(), "json string encoding diverged:\n{}", failures.join("\n"));
}

#[test]
fn ssl_enabled_states_match_upstream() {
    let rows = records("ssl_state.csv");
    let mut failures = Vec::new();
    let mut asserted = 0usize;
    for row in &rows {
        let (case, want_ready, want_err) = (&row[0], &row[1], &row[2]);
        // The other 13 rows are config's: which pair `ResolveSSLConfigPaths` picks for a mode, whether
        // `ResolveSSLPath` admits it, and whether the file is there. They stay in the fixture as RS-04's
        // acceptance set; asserting them here would mean re-implementing config behind a different door.
        let enabled = match case.as_str() {
            "disabled-flag-off" | "disabled-flag-off-selfsigned" => false,
            "mode-disabled-but-enabled" | "unknown-mode" => true,
            _ => continue,
        };
        asserted += 1;
        // `config.ErrSSLDisabled`'s text, verbatim from upstream `config.go`, and the reason these two
        // rows are the ones to keep: both fail at step 1, so no config path resolution is involved.
        let stub = StubPaths::new(Err("SSL is disabled".to_string()));
        let ready = ssl_enabled(enabled, &stub);
        got(want_ready, case, "ready", &flag(ready.as_ref() == Ok(&true)), &mut failures);
        got(
            want_err,
            case,
            "err",
            match &ready {
                Ok(_) => "",
                Err(text) => text,
            },
            &mut failures,
        );
        let log = stub.log.borrow();
        if enabled {
            got("resolve", case, "calls", log.first().map(String::as_str).unwrap_or_default(), &mut failures);
            assert_eq!(log.len(), 1, "{case}: a resolve_paths failure must stop the chain, not continue into path checks");
        } else {
            assert!(
                log.is_empty(),
                "{case}: ssl.enabled=false short-circuits everything; the port consulted config anyway"
            );
        }
    }
    assert_eq!(asserted, 4, "ssl_state.csv row set changed — re-check which rows are RS-07c's");
    assert!(failures.is_empty(), "sslEnabled diverged:\n{}", failures.join("\n"));
}

#[test]
fn client_address_direct_peer_matches_upstream() {
    let rows = records("remote_host.csv");
    let mut failures = Vec::new();
    let mut deferred = 0usize;
    for row in &rows {
        let (trusted, remote, want) = (&row[0], cell_str(&row[1]), cell_str(&row[5]));
        // A peer inside `trusted_proxies` is exactly the case where config starts consulting XFF,
        // X-Real-IP and CF-Connecting-IP — `ResolveForwardedIPForRequest`, i.e. **RS-04**.
        if !trusted.is_empty() {
            deferred += 1;
            continue;
        }
        let name = format!("remote_addr {remote} xff={}", row[2]);
        got(&want, &name, "direct_peer", direct_peer(&remote), &mut failures);
        got(&want, &name, "client_address", &client_address(&remote, |_| None), &mut failures);
        // And the seam itself: whatever config answers wins, unanswered or not.
        got(
            "203.0.113.7",
            &name,
            "client_address(forwarded)",
            &client_address(&remote, |_| Some("203.0.113.7".to_string())),
            &mut failures,
        );
    }
    assert_eq!(deferred, 324, "two of the three trusted_proxies groups are RS-04's corpus");
    assert!(failures.is_empty(), "clientAddress diverged:\n{}", failures.join("\n"));
}

// ---- RS-08a: how a subtree handler carves an id out of `r.URL.Path` ----------------------------

/// `subpath.csv`: what each of the eight unexported remainder helpers answers for one path.
///
/// The oracle is `go test` **inside package `api`**, committed as
/// `tools/oracles/subpath_oracle_test.go`, because none of these functions is exported and RT-24 forbids
/// substituting a transcription of the source for a real answer. Run it twice and compare bytes (RT-50);
/// the file is stable, 1,725 rows of 75 paths × 23 (helper, prefix) families — re-verified 2026-12-25,
/// two runs identical to each other and to the committed corpus.
///
/// Every cell is an escaped byte string and 92 of the paths are not valid UTF-8 at all, which is why
/// [`subpath`] takes `&[u8]`: 72 of Go's *answers* are themselves non-UTF-8 bytes that a handler goes on
/// to use as a lookup key, and a `&str` API could not replay those rows rather than merely being
/// inconvenient.
///
/// The ten counters below the replay are the findings, and each is a claim about upstream rather
/// than about this port:
///
/// * `node_ok_without_prefix` — `splitNodeSubPath` (`nodes.go:2957`) has **no `HasPrefix` guard**, unlike
///   `ipamSubPath` and `parseNetworkIDPath`. A path that does not carry `/api/nodes/` still parses, so
///   `x/heartbeat` yields `("x", "heartbeat", true)`. Unreachable through the mux (`r.URL.Path` always
///   begins with `/`, and all 48 of those rows lack a leading slash) but not through `agent_gateway.go:32`,
///   which builds its own mux. The counterpart, `node_ok_with_empty_id`, is **zero** — which is the proof
///   that the `nodeID == ""` half of the check at `nodes.go:100` cannot fire.
/// * `failover_lost` — `networkIDFromPath` (`network.go:159`) throws away the `failover` flag that
///   `parseNetworkIDPath` just computed, so a path ending in `/failover` yields its **parent's** id. Eight
///   of the twelve are regions and ISOs, which have no failover concept at all: `GET /api/isos/x/failover`
///   is answered as ISO `x`, not as a miss.
/// * `id_holds_a_slash` — no helper checks that what it extracted is one path segment. 534 answers contain
///   a `/`, including `apiKeyIDFromPath("/api/api-keys/api/v1/api-keys/x")` = `api/v1/api-keys/x`, because
///   `apikey.go:94-95` strips two prefixes *in sequence* and the second can only fire on what the first
///   left behind.
/// * `both_alias_prefixes` — 4 rows are the converse, where **one path carries both aliases** and so both
///   `TrimPrefix` calls fire: `/api/api-keys//api/v1/api-keys/x` answers `x`, and the same shape under
///   `/api/v1/admins/` answers `x` for the admin id. These four rows are the only evidence in the corpus
///   that the two trims happen in a particular *order* — before they were added, swapping that order was a
///   defect the 1,518-row file could not see.
/// * `ipam_action_deep` — `ipamSubPath` splits with `SplitN(rest, "/", 2)` (`ipam.go:744`), so the second
///   value is *not* an action token but an unbounded remainder: 81 rows put a slash inside it. A handler
///   that `switch`es on it exactly is safe; one that uses `strings.HasPrefix` on it is a routing oracle.
/// * `not_a_subslice` — every byte answer Go returned is a contiguous run of bytes from the input path, so
///   this layer percent-decodes, lower-cases and normalises nothing. `/api/nodes/x%2fheartbeat` keeps its
///   literal `%2f` *as text* — the decoding happened earlier, in `net/url`, and is pinned by RS-07c. That
///   is the property RS-08b's dispatch trees may rely on.
#[test]
fn subpath_helpers_match_go() {
    let rows = records("subpath.csv");
    let mut failures: Vec<String> = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut non_utf8_path = 0usize;
    let mut non_utf8_id = 0usize;
    let mut node_ok_without_prefix = 0usize;
    let mut node_ok_with_empty_id = 0usize;
    let mut id_holds_a_slash = 0usize;
    let mut failover_lost = 0usize;
    let mut failover_lost_foreign = 0usize;
    let mut ipam_action_deep = 0usize;
    let mut not_a_subslice = 0usize;
    let mut both_alias_prefixes = 0usize;
    const IP_GROUPS: &[u8] = b"/api/ip-groups/";
    const NODE_PREFIX: &[u8] = b"/api/nodes/";
    const FAILOVER: &[u8] = b"/failover";
    // Spelled out rather than read from [`subpath`], so a port holding the wrong prefix constant moves this
    // counter instead of staying consistent with itself.
    const ALIAS_PAIRS: [(&[u8], &[u8]); 2] =
        [(b"/api/api-keys/", b"/api/v1/api-keys/"), (b"/api/v1/admins/", b"/api/admins/")];

    let tf = |v: bool| -> Vec<u8> { if v { b"true".to_vec() } else { b"false".to_vec() } };
    let substring = |hay: &[u8], needle: &[u8]| -> bool {
        needle.is_empty() || hay.windows(needle.len()).any(|w| w == needle)
    };

    for (i, row) in rows.iter().enumerate() {
        let helper = row[0].as_str();
        *counts.entry(helper.to_string()).or_insert(0) += 1;
        let path = unescape_cell(&row[1]);
        let prefix = unescape_cell(&row[2]);
        let want = (unescape_cell(&row[3]), unescape_cell(&row[4]), unescape_cell(&row[5]));
        if std::str::from_utf8(&path).is_err() {
            non_utf8_path += 1;
        }
        let got: (Vec<u8>, Vec<u8>, Vec<u8>) = match helper {
            "ipamSubPath" | "ipamSubPathMiss" => {
                let (id, action) = subpath::ipam_sub_path(&path, &prefix);
                (id.to_vec(), action.to_vec(), Vec::new())
            }
            "parseNetworkIDPath" => match subpath::parse_network_id_path(&path, &prefix) {
                Some((id, failover)) => (id.to_vec(), tf(failover), tf(true)),
                None => (Vec::new(), tf(false), tf(false)),
            },
            "networkIDFromPath" => (subpath::network_id_from_path(&path, &prefix).to_vec(), Vec::new(), Vec::new()),
            "splitNodeSubPath" => match subpath::split_node_sub_path(&path) {
                Some((id, rest)) => (id.to_vec(), rest.to_vec(), tf(true)),
                None => (Vec::new(), Vec::new(), tf(false)),
            },
            "apiKeyIDFromPath" => (subpath::api_key_id_from_path(&path).to_vec(), Vec::new(), Vec::new()),
            "adminPathRest" => (subpath::admin_path_rest(&path).to_vec(), Vec::new(), Vec::new()),
            "adminIDFromPath" => (subpath::admin_id_from_path(&path).to_vec(), Vec::new(), Vec::new()),
            "subUserAPIKeyIDFromPath" => {
                (subpath::sub_user_api_key_id_from_path(&path).to_vec(), Vec::new(), Vec::new())
            }
            other => panic!("row {i} names {other}, which this corpus does not know"),
        };
        if got != want {
            failures.push(format!(
                "row {i} {helper}(path={}, prefix={}): port returns ({}, {}, {}), Go said ({}, {}, {})",
                shown(&path),
                shown(&prefix),
                shown(&got.0),
                shown(&got.1),
                shown(&got.2),
                shown(&want.0),
                shown(&want.1),
                shown(&want.2),
            ));
        }
        let answers: Vec<&[u8]> = match helper {
            "ipamSubPath" | "ipamSubPathMiss" => vec![&got.0, &got.1],
            _ => vec![&got.0],
        };
        for cell in answers {
            if !cell.is_empty() && !substring(&path, cell) {
                not_a_subslice += 1;
            }
        }
        if !want.0.is_empty() {
            if std::str::from_utf8(&want.0).is_err() {
                non_utf8_id += 1;
            }
            if want.0.contains(&b'/') {
                id_holds_a_slash += 1;
            }
        }
        match helper {
            "splitNodeSubPath" => {
                if want.2 == b"true" {
                    if !path.starts_with(NODE_PREFIX) {
                        node_ok_without_prefix += 1;
                    }
                    if want.0.is_empty() {
                        node_ok_with_empty_id += 1;
                    }
                }
            }
            "ipamSubPath" if want.1.contains(&b'/') => ipam_action_deep += 1,
            "apiKeyIDFromPath" | "adminPathRest" => {
                let (first, second) =
                    if helper == "apiKeyIDFromPath" { ALIAS_PAIRS[0] } else { ALIAS_PAIRS[1] };
                if path.starts_with(first) && path[first.len()..].starts_with(second) {
                    both_alias_prefixes += 1;
                }
            }
            "networkIDFromPath" => {
                let stripped: &[u8] =
                    if path.starts_with(&prefix) { &path[prefix.len()..] } else { &path };
                // strings.Trim(stripped, "/") for bytes: `[u8]::trim_matches` is unstable, and this is
                // the same primitive the port needs, so it is spelled out here rather than imported.
                let first = stripped.iter().position(|c| *c != b'/').unwrap_or(stripped.len());
                let last = stripped
                    .iter()
                    .rposition(|c| *c != b'/')
                    .map_or(first, |x| x + 1);
                let trimmed = &stripped[first..last];
                if trimmed.ends_with(FAILOVER) && trimmed != want.0.as_slice() {
                    failover_lost += 1;
                    if prefix != IP_GROUPS {
                        failover_lost_foreign += 1;
                    }
                }
            }
            _ => {}
        }
    }

    assert_eq!(
        counts,
        [
            ("adminIDFromPath".to_string(), 225usize),
            ("adminPathRest".to_string(), 225),
            ("apiKeyIDFromPath".to_string(), 225),
            ("ipamSubPath".to_string(), 225),
            ("ipamSubPathMiss".to_string(), 225),
            ("networkIDFromPath".to_string(), 225),
            ("parseNetworkIDPath".to_string(), 75),
            ("splitNodeSubPath".to_string(), 225),
            ("subUserAPIKeyIDFromPath".to_string(), 75),
        ]
        .into_iter()
        .collect::<BTreeMap<String, usize>>(),
        "subpath.csv helper coverage moved"
    );
    // The guard arm: ipamSubPath is called against a prefix the path does not carry in 225 of its rows.
    assert_eq!(
        rows.iter()
            .filter(|r| r[0] == "ipamSubPathMiss")
            .filter(|r| r[3].is_empty() && r[4].is_empty())
            .count(),
        225,
        "every non-matching prefix must answer the empty pair (`ipam.go:737-739`)"
    );
    assert_eq!(non_utf8_path, 92, "paths no Rust String can hold");
    assert_eq!(non_utf8_id, 72, "answers no Rust String can hold");
    assert_eq!(node_ok_without_prefix, 48, "`splitNodeSubPath` parses paths it was not meant to see");
    assert_eq!(node_ok_with_empty_id, 0, "so `nodes.go:100`'s `nodeID == \"\"` arm is dead code");
    assert_eq!(id_holds_a_slash, 534, "no helper validates that an id is one segment");
    assert_eq!(failover_lost, 12, "`networkIDFromPath` discards the failover flag it just computed");
    assert_eq!(failover_lost_foreign, 8, "and does so for regions and ISOs, which have no failover");
    assert_eq!(ipam_action_deep, 81, "`ipamSubPath`'s second value is a remainder, not a token");
    assert_eq!(both_alias_prefixes, 4, "one path can carry both aliases, and then both trims fire");
    assert_eq!(not_a_subslice, 0, "an answer that is not a run of the input bytes means hidden decoding");
    assert!(failures.is_empty(), "sub-path helpers diverged:\n{}", failures.join("\n"));
}

// ---- corpus bookkeeping ---------------------------------------------------------------------

#[test]
fn fixture_corpus_sizes_are_the_ones_the_docs_quote() {
    // RS-07a: the login throttle.
    let login = [("login_limit.csv", 36usize), ("login_shared.csv", 24), ("login_denial.csv", 6)];
    // RS-07b: the route table and the ServeMux verdicts.
    let routing = [("routes.csv", 1278usize), ("route_table.csv", 341)];
    // RS-07c: the layer around the router.
    let edge = [
        ("adapter_target.csv", 112usize),
        ("https_redirect.csv", 1440),
        ("denial_shape.csv", 85),
        ("json_string.csv", 26),
        ("ssl_state.csv", 17),
        ("remote_host.csv", 486),
    ];
    let mut login_total = 0usize;
    for (name, rows) in login {
        let got = records(name).len();
        assert_eq!(
            got, rows,
            "{name} now has {got} records, not {rows}: regenerate the corpus deliberately, then \
             update this test, the table above, and NOTICE"
        );
        login_total += got;
    }
    assert_eq!(login_total, 66, "total RS-07a differential records");
    let mut routing_total = 0usize;
    for (name, rows) in routing {
        let got = records(name).len();
        assert_eq!(
            got, rows,
            "{name} now has {got} records, not {rows}: regenerate the corpus deliberately, then \
             update this test, the table above, and NOTICE"
        );
        routing_total += got;
    }
    // 341 registrations and 639 probes × 2 build shapes. Both halves of that arithmetic are asserted
    // elsewhere; this is here so a regeneration that changes the probe list is noticed as a change of
    // scope rather than as a passing test.
    assert_eq!(routing_total, 1619, "total RS-07b differential records");
    assert_eq!(routing[0].1, 2 * 639);
    assert_eq!(routing[1].1, REGISTRATIONS.len());
    let mut edge_total = 0usize;
    for (name, rows) in edge {
        let got = records(name).len();
        assert_eq!(
            got, rows,
            "{name} now has {got} records, not {rows}: regenerate the corpus deliberately, then \
             update this test, the table above, and NOTICE"
        );
        edge_total += got;
    }
    // 93 GET targets + 19 CONNECT ones, 2 ports × 20 hosts × 12 targets × 3 methods, 5 policies × 17
    // requests, 26 json.Marshal probes, 17 sslEnabled cases, 3 trusted-proxy groups × 18 addresses × 9
    // header chains. The arithmetic is upstream's harness, not a judgement call, so a change here means
    // the *inputs* moved.
    assert_eq!(edge_total, 2166, "total RS-07c differential records");
    assert_eq!(edge[0].1, 93 + 19);
    assert_eq!(edge[1].1, 2 * 20 * 12 * 3);
    assert_eq!(edge[2].1, 5 * 17);
    assert_eq!(edge[3].1, 20 + 6);
    assert_eq!(edge[5].1, 3 * 18 * 9);
    // RS-07e: what `//go:embed web/**` selects. One row per pattern, oracle = `go build` itself.
    let embedding = [("embed_select.csv", 118usize)];
    // RS-08a: the path-remainder helpers. 75 paths over 23 (helper, prefix) families.
    let subpath = [("subpath.csv", 1725usize)];
    let mut embedding_total = 0usize;
    for (name, rows) in embedding {
        let got = records(name).len();
        assert_eq!(
            got, rows,
            "{name} now has {got} records, not {rows}: regenerate the corpus deliberately, then \
             update this test, the table above, and NOTICE"
        );
        embedding_total += got;
    }
    assert_eq!(embedding_total, 118, "total RS-07e differential records");
    let mut subpath_total = 0usize;
    for (name, rows) in subpath {
        let got = records(name).len();
        assert_eq!(
            got, rows,
            "{name} now has {got} records, not {rows}: regenerate the corpus deliberately, then \
             update this test, the table above, and NOTICE"
        );
        subpath_total += got;
    }
    // 75 paths, 23 (helper, prefix) families: 3 for ipamSubPath and 3 each for its miss arm, the two
    // network helpers, the node split and both api-key/admin pairs, one each for parseNetworkIDPath and
    // subUserAPIKeyIDFromPath. 75 × 23 = 1,725, and `subpath_helpers_match_go` asserts the per-helper
    // breakdown as well, so the total cannot stay right by trading one helper's rows for another's.
    assert_eq!(subpath_total, 75 * 23, "total RS-08a differential records");
    // RS-07h: one `http.ServeContent` call per row, so there are no arms to count — the status
    // distribution below is the coverage statement instead.
    let content = [("serve_content.csv", 1143usize)];
    let mut content_total = 0usize;
    for (name, rows) in content {
        let got = records(name).len();
        assert_eq!(
            got, rows,
            "{name} now has {got} records, not {rows}: regenerate the corpus deliberately, then \
             update this test, the table above, and NOTICE"
        );
        content_total += got;
    }
    assert_eq!(content_total, 1143, "total RS-07h differential records");
}

// ---- RS-07h: the content decision -------------------------------------------------------------

/// The Go harness's `rsEsc`, so a response can be compared as text against the cell that stores it.
///
/// The set is the union of "what [`unescape_cell`] understands" and "what a reader would take for a
/// delimiter": the CSV comma, the `|` between header pairs, and the backslash and quote that would make a
/// cell ambiguous about itself. Everything below 0x20 and at or above 0x80 goes out as `\xNN`, which is
/// why a cell never needs CSV quoting and a body holding a comma cannot shift the columns after it.
fn rs_esc(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &c in bytes {
        match c {
            b'\\' => out.push_str(r"\\"),
            b',' => out.push_str(r"\x2c"),
            b'"' => out.push_str(r"\x22"),
            b'|' => out.push_str(r"\x7c"),
            b'\n' => out.push_str(r"\n"),
            b'\r' => out.push_str(r"\r"),
            b'\t' => out.push_str(r"\t"),
            0x00..=0x1f | 0x80..=0xff => out.push_str(&format!(r"\x{c:02x}")),
            _ => out.push(c as char),
        }
    }
    out
}

/// The harness's `encPairs` / `encReq`, read back: `|` between pairs and the *first* `=` between a key and
/// its value.
///
/// Ordered rather than a map, because the same name can appear twice and `Header.Add` keeps both values in
/// the order it was handed them — and `Header.Get` answers the first, so which order they went in is part
/// of the input. The `=` assertion is the encoding's one ambiguity stated as a guard: `rsEsc` does not
/// escape `=`, so a *name* holding one could not survive the round trip. Header names in the fixture never
/// do (an `=` is not a token byte, so Go would have stored such a key verbatim anyway); this makes the
/// fixture say so loudly if a probe is ever added that does.
fn parse_pairs(cell: &str) -> Vec<(String, String)> {
    if cell.is_empty() {
        return Vec::new();
    }
    cell.split('|')
        .map(|pair| {
            let (key, value) =
                pair.split_once('=').unwrap_or_else(|| panic!("pair {pair:?} has no '=' separator"));
            let decode = |s: &str, which: &str| {
                String::from_utf8(unescape_cell(s))
                    .unwrap_or_else(|e| panic!("pair {pair:?} {which}: {e}"))
            };
            let key = decode(key, "key");
            assert!(!key.contains('='), "header name {key:?} holds a '=', which the cell encoding lost");
            (key, decode(value, "value"))
        })
        .collect()
}

/// The encoder side, so a whole header map is one string comparison: keys in byte order, one cell per
/// value, values in insertion order. `Header` is a BTreeMap, so no second sort is needed.
fn enc_pairs(headers: &Header) -> String {
    headers
        .iter()
        .flat_map(|(k, vs)| {
            vs.iter().map(move |v| format!("{}={}", rs_esc(k.as_bytes()), rs_esc(v.as_bytes())))
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// Replays `crates/eyves-http/tests/serve_content.csv` against [`serve_content`].
///
/// Every row is one real `http.ServeContent` into a real `httptest.ResponseRecorder`, recorded by
/// `tools/oracles/servecontent/oracle_test.go`. Six input cells — method, name, modtime in
/// microseconds, request headers, caller-set response headers, body — against three answers: the status,
/// the *whole* header map as Go's `Result()` snapshot left it, and the bytes actually written.
///
/// The harness cannot be run plainly on a host with a MIME database: Go asks `mime.TypeByExtension`, which
/// reads the host before its built-in table, and RS-07f ported the built-in table on purpose. The run masks
/// the six paths Go consults inside a private mount namespace and `guardBuiltinMimeTable` refuses to record
/// if any of them still has bytes, so every `Content-Type` cell here is the answer this port is built to
/// give. See `tools/oracles/README.md` for the command and for what the mask moves.
///
/// The boundary is not an input, because Go draws it from crypto/rand. The harness replaces it with sixty
/// `*` in both the `Content-Type` and the body, and asserts the random one was sixty hex characters, so
/// the recorded `Content-Length` still describes the bytes in the `sent` cell; the replay passes the same
/// token in.
#[test]
fn serve_content_rows_match_go() {
    let rows = records("serve_content.csv");
    assert_eq!(
        rows.len(),
        1143,
        "the recorded corpus moved; regenerate rather than adjust this count"
    );
    let boundary = "*".repeat(60);
    let mut failures: Vec<String> = Vec::new();
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for row in &rows {
        let id = format!("{} name={:?} mod={}", row[0], row[1], row[2]);
        let modtime: i64 =
            row[2].parse().unwrap_or_else(|e| panic!("{id}: modtime cell {:?}: {e}", row[2]));
        let request = build_header(&parse_pairs(&row[3]));
        let headers = build_header(&parse_pairs(&row[4]));
        let content = unescape_cell(&row[5]);
        let served = serve_content(&row[0], &row[1], modtime, &request, headers, &content, &boundary);
        *seen.entry(row[6].as_str()).or_default() += 1;
        got(&row[6], &id, "status", &served.status.to_string(), &mut failures);
        got(&row[7], &id, "headers", &enc_pairs(&served.headers), &mut failures);
        got_bytes(&unescape_cell(&row[8]), &id, "sent", &served.body, &mut failures);
    }
    assert!(failures.is_empty(), "serveContent diverged:\n{}", failures.join("\n"));
    // The coverage statement RT-28 wants: 1,143 rows are only worth what they cover, and a regeneration that
    // quietly drops an arm changes this table rather than the row count.
    assert_eq!(
        seen,
        [
            ("200", 740),
            ("206", 178),
            ("304", 57),
            ("412", 50),
            ("416", 118),
        ]
        .into_iter()
        .collect::<BTreeMap<_, _>>(),
        "the status split moved, so the corpus no longer covers what its docs say it does"
    );
}

/// `Header.Add` over an ordered pair list, which is exactly how the harness built both maps.
fn build_header(pairs: &[(String, String)]) -> Header {
    let mut h = Header::new();
    for (k, v) in pairs {
        h.add(k, v);
    }
    h
}
