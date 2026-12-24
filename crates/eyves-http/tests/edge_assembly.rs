// SPDX-License-Identifier: Apache-2.0
//
// RS-07d assembly contract for eyves-http. See NOTICE for provenance.

//! `edge.rs` behind a **real socket**.
//!
//! [`eyves_http::edge`] is the only module in the crate that opens a listener, and unit tests can only
//! check what it *computes* — not what a client actually receives. The gap that hides is a framing gap,
//! and framing is exactly what `adapter_target.csv` was recorded to expose: every row is the output of
//! the real Go `http.ReadRequest` + `*http.ServeMux`, so replaying each request line over TCP and
//! comparing the wire answer is a differential test of the whole stack — hyper's parser, axum's router,
//! `wire_target`, the frozen matcher, the body-limit extension, the peer stamp — as one unit.
//!
//! Four things are asserted here and nowhere else:
//!
//! 1. every `GET` row of `adapter_target.csv` that hyper can accept produces Go's verdict;
//! 2. an absolute-form target beats the `Host` header on the redirect listener (`req.Host =
//!    req.URL.Host`, the rule that makes `https://evil.test/x` redirect to `evil.test`);
//! 3. a TLS listener refuses plaintext outright — it never answers HTTP in the clear (#230);
//! 4. `Content-Encoding` is **absent** from every response, hashed asset or not ([`GZIP_CAPABILITY`]).
//!
//! The rows that cannot be replayed are counted and named rather than skipped: a corpus that shrinks
//! silently is a corpus that stopped testing. C-88 covers gaps in a port as well as errors in a request.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use csv::ReaderBuilder;
use eyves_http::edge::{
    AppliedBodyLimit, BytesKeyPairSource, Edge, GZIP_CAPABILITY, HTTP_VERSIONS, Handler, RemoteAddr,
    StaticFile, StaticSite, build_tls_acceptor, plaintext_warning, serve, serve_redirect, wire_target,
};
use eyves_http::policy::MAX_BODY_BYTES;
use eyves_http::routes::Frontend;
use eyves_http::serve::SslPaths;
use http::{Method, Uri};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const READ_TIMEOUT: Duration = Duration::from_secs(5);

// ---------------------------------------------------------------------------
// harness
// ---------------------------------------------------------------------------

/// One response read off the socket: status line, headers, body. No client library, so nothing stands
/// between the assertion and hyper's bytes.
struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

impl std::fmt::Debug for Reply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "status={} body={:?} headers={:?}",
            self.status,
            String::from_utf8_lossy(&self.body),
            self.headers
        )
    }
}

/// Drive `serve` on an ephemeral port until the process exits.
async fn spawn_panel(edge: Arc<Edge>) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind panel");
    let port = listener.local_addr().expect("addr").port();
    tokio::spawn(async move {
        let _ = serve(listener, edge, None, std::future::pending::<()>()).await;
    });
    port
}

/// The HTTP→HTTPS listener, on its own port, as upstream runs it.
async fn spawn_redirect(panel_port: u16) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind redirect");
    let port = listener.local_addr().expect("addr").port();
    tokio::spawn(async move {
        let _ = serve_redirect(listener, panel_port, std::future::pending::<()>()).await;
    });
    port
}

fn parse_reply(bytes: &[u8]) -> Result<Reply, String> {
    let head_end = bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| format!("no header terminator in {} bytes", bytes.len()))?;
    let head = std::str::from_utf8(&bytes[..head_end]).map_err(|e| e.to_string())?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or("empty response")?;
    let status: u16 = status_line
        .splitn(3, ' ')
        .nth(1)
        .ok_or("no status")?
        .parse()
        .map_err(|e| format!("status: {e}"))?;
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    Ok(Reply { status, headers, body: bytes[head_end + 4..].to_vec() })
}

/// Send raw bytes, read until the peer closes. `Connection: close` makes the close the end of the
/// response rather than a timeout.
async fn talk(port: u16, request: &[u8]) -> Result<Reply, String> {
    let mut stream = tokio::time::timeout(READ_TIMEOUT, TcpStream::connect(("127.0.0.1", port)))
        .await
        .map_err(|_| "connect timed out".to_string())?
        .map_err(|e| format!("connect: {e}"))?;
    stream.write_all(request).await.map_err(|e| format!("write: {e}"))?;
    stream.flush().await.map_err(|e| format!("flush: {e}"))?;
    let mut buf = Vec::new();
    tokio::time::timeout(READ_TIMEOUT, stream.read_to_end(&mut buf))
        .await
        .map_err(|_| "read timed out".to_string())?
        .map_err(|e| format!("read: {e}"))?;
    parse_reply(&buf)
}

/// A request line as Go's `http.ReadRequest` would have seen it.
fn request_line(method: &str, target: &[u8], host: &str) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(method.as_bytes());
    out.push(b' ');
    out.extend_from_slice(target);
    out.extend_from_slice(format!(" HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n").as_bytes());
    out
}

/// The Go harness escaped non-printable bytes as `\xNN` (plus `\n`, `\r`, `\t`, `\\`) so the fixture
/// stays line-oriented. Same decoder as `http_contract.rs`.
fn unescape(cell: &str) -> Vec<u8> {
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
                let text = std::str::from_utf8(&b[i + 2..i + 4]).expect("hex digits are ascii");
                out.push(u8::from_str_radix(text, 16).unwrap_or_else(|e| panic!("{cell:?}: {e}")));
                i += 4;
            }
            other => panic!("cell {cell:?}: unknown escape \\{}", other as char),
        }
    }
    out
}

fn records(file: &str) -> Vec<Vec<String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file);
    ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_path(&path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
        .deserialize::<Vec<String>>()
        .map(|row| row.expect("csv row"))
        .collect()
}

/// An `index.html` nobody can mistake for an empty body, so the SPA branch is provably the one that ran.
fn site() -> StaticSite {
    StaticSite {
        index: Arc::new("<html>RS-07d-INDEX __EYVES_ADMIN_PATH_VALUE__</html>".to_string()),
        admin_path: "/secret-entry".to_string(),
        csp: None,
        nonce: Arc::new(|| "socket-nonce".to_string()),
        lookup: Arc::new(|path| match path {
            "/assets/index-3f9a1c2d.js" => Some(StaticFile {
                body: bytes::Bytes::from_static(b"hashed-asset"),
                content_type: "text/javascript".to_string(),
            }),
            _ => None,
        }),
    }
}

// ---------------------------------------------------------------------------
// 1. the corpus, over TCP
// ---------------------------------------------------------------------------

/// Which targets `hyper` cannot carry to Go's parser **verbatim**, decided by a rule rather than a list:
/// `wire_target` must hand the matcher the same bytes the client sent, and if it cannot, the row is not
/// this port's to judge. Counted exactly, so a new gap shows up as a failing assertion instead of a
/// smaller replay.
fn hyper_rewrites(text: &str) -> bool {
    match text.parse::<Uri>() {
        Ok(uri) => wire_target(&uri, &Method::GET) != text,
        Err(_) => true,
    }
}

#[tokio::test]
async fn every_get_target_reaches_the_frozen_verdict_over_tcp() {
    assert!(!GZIP_CAPABILITY, "this build must not claim a compressor it does not have");
    let edge = Arc::new(Edge::with_static(Frontend::Embedded, 8443, site()));
    let port = spawn_panel(edge).await;

    let rows = records("adapter_target.csv");
    let mut replayed = 0usize;
    let mut rewritten: Vec<String> = Vec::new();
    let mut failures: Vec<String> = Vec::new();

    for row in &rows {
        // 15 columns: target, read_err, scheme, opaque, u_host, path, raw_path, escaped_path,
        // raw_query, request_uri, req_host, pattern, verdict, location, method.
        if row[14] != "GET" {
            continue;
        }
        let target = unescape(&row[0]);
        // Two rows carry a raw 0xFF that `http::Uri` cannot hold at all (`http_contract.rs` pins the
        // count at 2); the rest are the ones `http::Uri` re-resolves — a `#` truncated (**RT-20**), a
        // relative target read as authority-form (**RT-21**).
        let Ok(text) = std::str::from_utf8(&target) else {
            rewritten.push(format!("{} <not utf-8>", row[0]));
            continue;
        };
        if hyper_rewrites(text) {
            rewritten.push(row[0].clone());
            continue;
        }
        let name = format!("GET {text}");
        let reply = match talk(port, &request_line("GET", &target, "panel.test")).await {
            Ok(reply) => reply,
            Err(error) => {
                failures.push(format!("{name}: socket failed: {error}"));
                continue;
            }
        };

        // Nothing in this build compresses, so nothing may claim to have.
        if let Some(encoding) = reply.header("content-encoding") {
            failures.push(format!("{name}: unexpected Content-Encoding {encoding:?}"));
        }
        match row[12].as_str() {
            "307" => {
                if reply.status != 307 {
                    failures.push(format!("{name}: Go said 307, wire said {reply:?}"));
                }
                if reply.header("location").unwrap_or_default() != row[13] {
                    failures.push(format!(
                        "{name}: Location = {:?}, Go said {:?}",
                        reply.header("location"),
                        row[13]
                    ));
                }
            }
            "route" => {
                if reply.status == 307 || reply.status == 400 {
                    failures.push(format!("{name}: Go routed it, wire said {reply:?}"));
                }
                if row[11] == "/" {
                    // The catch-all: hashed asset → file, `/api/*` → text 404, everything else → SPA.
                    let body = reply.text();
                    if reply.status == 200 && !body.contains("RS-07d-INDEX") && body != "hashed-asset" {
                        failures.push(format!("{name}: 200 that is neither the SPA nor a file: {reply:?}"));
                    }
                } else if reply.status != 501 || !reply.text().contains(&format!("not implemented: {}", row[11])) {
                    failures.push(format!(
                        "{name}: pattern {} has no handler here, so a 501 naming it: {reply:?}",
                        row[11]
                    ));
                }
            }
            "unparsed" => {
                if reply.status != 400 {
                    failures.push(format!("{name}: Go could not parse the target, wire said {reply:?}"));
                }
            }
            other => failures.push(format!("{name}: verdict column {other:?} is unknown to this test")),
        }
        replayed += 1;
    }

    assert!(failures.is_empty(), "socket replay diverged:\n{}", failures.join("\n"));
    rewritten.sort();
    // The exact set `hyper` cannot carry verbatim, one line each with the reason. A new entry means a new
    // framing gap and must be written down here before the replay is allowed to shrink.
    const REWRITTEN: &[&str] = &[
        // An empty target: Go's `ParseRequestURI("")` says `empty url` and hyper never builds a request
        // at all, so the row cannot be replayed even though both sides refuse it.
        "",
        // **RT-22** — `http::Uri` rejects these outright, so hyper answers 400 (empty body) before this
        // port's code runs. Go refused seven of them too, and routed the rest.
        "#frag",
        "?x=1",
        "relative/path",
        "http://%zz/",
        "http://[::1/x",
        // **RT-21** — a target with no leading `/` is *authority*-form to `http::Uri`, so it arrives
        // prefixed with `//`; Go's `ParseRequestURI` rejects all three outright, which means this port
        // routes requests Go turns away (never the reverse, which is the direction that would matter).
        "*extra",
        "foo",
        "mailto:x@evil",
        // **RT-20** — `http::Uri` truncates at `#` and exposes no fragment accessor, so the target this
        // module rebuilds is Go's `Path` with the `#…` gone.
        "/api/a#frag",
        "/api/a?b=c#d",
        "/api/agent/tasks?a=1#2",
        // Two rows carry a raw 0xFF in the query. Go parses bytes, `http::Uri` holds text.
        "/api/agent/tasks?a=\\xFF <not utf-8>",
        "/api/agent/tasks?a=b\\xFFc <not utf-8>",
        // **RT-21** — `Scheme` is case-folded, so `HTTP://X.TEST/P` reaches the matcher lower-cased. Go
        // lower-cases the scheme too (`url.parse` does `strings.ToLower`); the *host* keeps its case on
        // both sides, which is why these two still land on the same route.
        "HTTP://X.TEST/P",
        "HTTPS://H/P",
        // **RT-22** — absolute form whose authority `http::Uri` will not take: empty, or with a scheme
        // but no `//`. Go parsed `http://` and `mailto:/x` as path-only URLs.
        "http://",
        "http:///x",
        "mailto:/x",
        // **RT-21** — no path after the authority: Go leaves `Path` empty (which is itself the mux's 307),
        // hyper normalises it to `/`, so only that 307 goes missing.
        "http://evil.test",
    ];
    let mut want: Vec<String> = REWRITTEN.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(
        rewritten,
        want,
        "the set of targets hyper re-resolves changed; each one is a documented gap, not a silent one"
    );
    // 93 GET rows minus those 20.
    assert_eq!(replayed, 73, "unexpected replay count");
}

// ---------------------------------------------------------------------------
// 2. what hyper, not this port, refuses
// ---------------------------------------------------------------------------

#[tokio::test]
async fn hyper_refuses_or_reresolves_the_targets_go_accepts() {
    let edge = Arc::new(Edge::with_static(Frontend::Embedded, 8443, site()));
    let port = spawn_panel(edge).await;

    // **RT-21**: a target with no leading `/` is authority-form to `http::Uri`, so `foo` reaches the
    // matcher as `//foo` and `mailto:x@evil` as `//mailto:x@evil`. Go's `ParseRequestURI` rejects both,
    // so the drift is a request that Go turns away being routed here — never the other way round, which is
    // the direction that would matter.
    for (sent, rebuilt) in [
        ("foo", "//foo"),
        ("mailto:x@evil", "//mailto:x@evil"),
        ("*extra", "//*extra"),
    ] {
        let parsed: Uri = sent.parse().expect("hyper accepts it");
        assert_eq!(wire_target(&parsed, &Method::GET), rebuilt, "{sent}");
        let reply = talk(port, &request_line("GET", sent.as_bytes(), "panel.test")).await.expect("sent");
        assert_ne!(reply.status, 404, "{sent} must not be answered as an unknown route: {reply:?}");
    }

    // **RT-21**: `http://evil.test` — Go's `Path` is empty (which is the mux's own 307), hyper's is `/`.
    // The catch-all serves it either way, so nothing is refused; only the 307 Go would write is missing.
    let bare = talk(port, &request_line("GET", b"http://evil.test", "panel.test")).await.expect("bare");
    assert_eq!(bare.status, 200, "the catch-all still serves it: {bare:?}");

    // **RT-22**: `http:///x` — an empty authority in absolute form. `http::Uri` rejects it, so hyper
    // answers 400 with no body before this port's code runs at all. Go routes `/x`. Failing closed is the
    // safe direction, and the response is hyper's, so it carries no `X-Content-Type-Options`.
    let empty = talk(port, &request_line("GET", b"http:///x", "panel.test")).await.expect("empty auth");
    assert_eq!(empty.status, 400, "{empty:?}");
    assert_eq!(empty.body, b"", "hyper refused it, not this port");

    // **RT-20**: a `#` on the request line. Go keeps it inside `Path` (`/api/a#frag` → EscapedPath
    // `/api/a%23frag`); `http::Uri` truncates at the `#` and exposes nothing past it.
    let frag: Uri = "/api/a#frag".parse().expect("parse");
    assert_eq!(wire_target(&frag, &Method::GET), "/api/a");
    // Over the socket that means `/api/login#frag` matches `/api/login` — a *more* specific route than
    // Go's, i.e. one that still runs the guard chain rather than skipping it.
    let hashed = talk(port, &request_line("GET", b"/api/login#frag", "panel.test")).await.expect("frag");
    assert_eq!(hashed.status, 501, "the fragment was invisible, /api/login matched: {hashed:?}");

    // A raw 0xFF byte in the target: Go accepts and 307s, `http::Uri` holds text and cannot.
    match talk(port, &request_line("GET", b"/api/agent/tasks?a=\xff", "panel.test")).await {
        Ok(reply) => assert_eq!(reply.status, 400, "a byte-only target must not route: {reply:?}"),
        // Closed with no response at all is the other acceptable refusal.
        Err(_) => {}
    }
}

// ---------------------------------------------------------------------------
// 3. the extensions the accept loop installs
// ---------------------------------------------------------------------------

#[tokio::test]
async fn peer_and_body_limit_reach_the_handler() {
    let mut edge = Edge::with_static(Frontend::Embedded, 8443, site());
    edge.handlers.insert(
        "/api/agent/tasks/",
        Handler::new(|req| {
            Box::pin(async move {
                let peer = req.extensions().get::<RemoteAddr>().map(|r| r.0.clone()).unwrap_or_default();
                let limit = req.extensions().get::<AppliedBodyLimit>().map(|l| l.0.limit).unwrap_or(0);
                axum::response::Response::builder()
                    .status(200)
                    .body(axum::body::Body::from(format!("peer={peer} limit={limit}")))
                    .expect("test response")
            })
        }),
    );
    let port = spawn_panel(Arc::new(edge)).await;

    let reply = talk(port, &request_line("GET", b"/api/agent/tasks/", "panel.test")).await.expect("echo");
    assert_eq!(reply.status, 200, "{reply:?}");
    let text = reply.text();
    let mut fields = text.split(' ');
    let peer = fields.next().and_then(|f| f.strip_prefix("peer=")).expect("peer field");
    let limit: u64 = fields
        .next()
        .and_then(|f| f.strip_prefix("limit="))
        .and_then(|v| v.trim().parse().ok())
        .expect("limit field");

    // The peer is `ip:port` exactly as Go writes `r.RemoteAddr`, and the port is the real ephemeral one
    // the kernel assigned — proof the accept loop stamped it rather than a harness.
    let (ip, peer_port) = peer.rsplit_once(':').unwrap_or((peer, ""));
    assert!(ip.parse::<IpAddr>().is_ok(), "peer ip {ip:?}");
    assert!(peer_port.parse::<u16>().is_ok_and(|p| p != 0), "peer port {peer_port:?}");
    // `/api/agent/tasks/` is not a streaming-upload route, so the ordinary body cap applies.
    assert_eq!(limit, MAX_BODY_BYTES, "{text}");
}

// ---------------------------------------------------------------------------
// 4. absolute form on the redirect listener
// ---------------------------------------------------------------------------

#[tokio::test]
async fn absolute_form_host_beats_the_host_header_on_the_redirect_listener() {
    let port = spawn_redirect(8443).await;

    // `server.go`'s `req.Host = req.URL.Host`: the target's authority decides *which host* the redirect
    // names. The port never comes from the request line — Go strips it (`net.SplitHostPort`) and always
    // writes the panel port, which is the difference between landing on the panel and landing on whatever
    // port the attacker's target mentioned.
    let reply = talk(port, &request_line("GET", b"https://evil.test:9443/x?a=1", "panel.test"))
        .await
        .expect("absolute form");
    assert_eq!(reply.status, 301, "{reply:?}");
    assert_eq!(reply.header("location"), Some("https://evil.test:8443/x?a=1"), "{reply:?}");
    assert_eq!(reply.header("content-encoding"), None);

    // Origin form falls back to the header.
    let plain = talk(port, &request_line("GET", b"/x?a=1", "panel.test")).await.expect("origin form");
    assert_eq!(plain.header("location"), Some("https://panel.test:8443/x?a=1"), "{plain:?}");

    // A `Host` header already carrying a port is used verbatim — the commonest row of the 1,440-line
    // `https_redirect.csv`.
    let ported = talk(port, &request_line("GET", b"/", "154.16.173.136:8998")).await.expect("host port");
    // …and a port already in the header is *discarded*, because the panel port is the only place the
    // redirect may point. This is the row the corpus repeats most often.
    assert_eq!(ported.header("location"), Some("https://154.16.173.136:8443/"), "{ported:?}");
}

// ---------------------------------------------------------------------------
// 5. TLS
// ---------------------------------------------------------------------------

/// The `internal/config` seam: two fixed paths, everything allowed. `ResolveSSLConfigPaths` itself is
/// **RS-04**; all this has to be is a [`SslPaths`].
struct Fixed {
    cert: String,
    key: String,
}

impl SslPaths for Fixed {
    fn resolve_paths(&self) -> Result<(String, String), String> {
        Ok((self.cert.clone(), self.key.clone()))
    }

    fn allow_path(&self, path: &str) -> Result<String, String> {
        Ok(path.to_string())
    }

    fn readable(&self, path: &str) -> Result<(), String> {
        std::fs::metadata(path).map(|_| ()).map_err(|e| e.to_string())
    }
}

fn fixture_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tls")
}

fn fixture_pem(name: &str) -> Vec<u8> {
    let path = fixture_dir().join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A client that trusts only the fixture's self-signed leaf, and asks for the same ALPN the server
/// advertises — which is HTTP/1.1 and nothing else, because `h2` is not in the offline registry.
fn client_config() -> Arc<rustls::ClientConfig> {
    use rustls::pki_types::pem::PemObject;
    let pem = fixture_pem("a.crt");
    let der = rustls::pki_types::CertificateDer::pem_slice_iter(&pem)
        .next()
        .expect("one certificate")
        .expect("der");
    let mut roots = rustls::RootCertStore::empty();
    roots.add(der).expect("root");
    // Deprecated in favour of `aws_lc_rs`, which is not available offline; `ring` is the only provider
    // this build can use, so the same allowance edge.rs needs applies here.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = HTTP_VERSIONS.iter().map(|p| p.as_bytes().to_vec()).collect();
    Arc::new(config)
}

#[tokio::test]
async fn tls_listener_refuses_plaintext_and_serves_a_real_handshake() {
    let dir = fixture_dir();
    let cert = dir.join("a.crt").display().to_string();
    let key = dir.join("a.key").display().to_string();
    let ssl: Arc<dyn SslPaths + Send + Sync> = Arc::new(Fixed { cert: cert.clone(), key: key.clone() });
    let source: Arc<dyn eyves_http::edge::KeyPairSource> = Arc::new(BytesKeyPairSource {
        cert_pem: fixture_pem("a.crt"),
        key_pem: fixture_pem("a.key"),
    });
    let (acceptor, (got_cert, got_key)) = build_tls_acceptor(&ssl, source).expect("acceptor");
    assert_eq!((got_cert.as_str(), got_key.as_str()), (cert.as_str(), key.as_str()));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind tls");
    let port = listener.local_addr().expect("addr").port();
    let edge = Arc::new(Edge::with_static(Frontend::Embedded, port, site()));
    tokio::spawn(async move {
        let _ = serve(listener, edge, Some(acceptor), std::future::pending::<()>()).await;
    });

    // ① plaintext on a TLS port is refused, never served. This is #230's failure mode: a panel that
    // quietly answered HTTP here would take the login form in the clear.
    if let Ok(reply) = talk(port, &request_line("GET", b"/api/login", "panel.test")).await {
        panic!("TLS port answered in plaintext: {reply:?}");
    }
    // The warning that is supposed to have told the operator otherwise is printed for a plaintext
    // *start*, and its first line is frozen text.
    assert!(plaintext_warning("0.0.0.0:8080").starts_with("WARNING: TLS 未启用"));

    // ② a real handshake, then a real request through the same dispatch path.
    let connector = tokio_rustls::TlsConnector::from(client_config());
    let server_name = rustls::pki_types::ServerName::try_from("localhost").expect("sni");
    let tcp = TcpStream::connect(("127.0.0.1", port)).await.expect("connect tls");
    let mut tls = tokio::time::timeout(READ_TIMEOUT, connector.connect(server_name, tcp))
        .await
        .expect("handshake timeout")
        .expect("handshake");
    tls.write_all(&request_line("GET", b"/api/login", "panel.test")).await.expect("tls write");
    tls.flush().await.expect("tls flush");
    let mut buf = Vec::new();
    tokio::time::timeout(READ_TIMEOUT, tls.read_to_end(&mut buf))
        .await
        .expect("tls read timeout")
        .expect("tls read");
    let reply = parse_reply(&buf).expect("tls reply");
    // `/api/login` has no handler in this build, so the edge answers 501 — over TLS, with the frozen
    // JSON shape. Arriving here at all is the assertion: resolver, certificate and router all ran.
    assert_eq!(reply.status, 501, "{reply:?}");
    assert!(reply.text().contains("route not implemented: /api/login"), "{reply:?}");
    assert_eq!(reply.header("content-encoding"), None);
    assert_eq!(reply.header("cache-control"), Some("no-store"));
    // ALPN negotiated HTTP/1.1 and nothing else, which is the whole of RD-21 ④.
    assert_eq!(tls.get_ref().1.alpn_protocol(), Some(b"http/1.1".as_slice()));
    assert_eq!(HTTP_VERSIONS, &["http/1.1"]);
}
