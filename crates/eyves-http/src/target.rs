// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/server/server.go` (the request handling that happens
// before `setupRoutes`) plus Go 1.26.11 `net/http.readRequest`/`parseRequestLine` and
// `net/url.ParseRequestURI` (Apache-2.0). See NOTICE.

//! RS-07c, part 1: the request line, and what the router is actually handed.
//!
//! RS-07b froze the `ServeMux` matcher — but it took `escaped_path` and `raw_query` as *arguments*,
//! because turning a request line into those two strings is `net/url` work, not routing work. This
//! module is that step, and `tests/adapter_target.csv` is its proof: 112 request targets — 93 GET and
//! 19 CONNECT — fed through the real `http.ReadRequest`, with every field of the resulting `url.URL`,
//! the error text when there is one, and the pattern the real mux then selected.
//!
//! # Why this is not `hyper`'s URI
//!
//! RS-07d will parse sockets with `hyper`, which has its own URI grammar and its own opinions
//! (`*` is rejected, an authority-form target arrives as a different type, percent-escapes are kept
//! verbatim rather than re-derived). The panel's behaviour, though, is defined by what Go put in
//! `r.URL` — including the parts a browser never sends and a fuzzer does. So the adapter reproduces
//! Go's mapping, and the corpus is what tells us where the two parsers disagree.

use eyves_core::gourl::{self, RawUrl, UrlError};

use crate::routes::{Frontend, Match};

/// The three fields `parseRequestLine` extracts, with the spaces still in their Go positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestLine<'a> {
    /// `req.Method`, verbatim: `validMethod` runs on it afterwards and is not modelled here.
    pub method: &'a str,
    /// `req.RequestURI`: the raw target, exactly as it arrived.
    pub target: &'a str,
    /// `req.Proto`, which `ParseHTTPVersion` then has to accept.
    pub proto: &'a str,
}

/// `net/http.parseRequestLine`: two `strings.Cut` calls on single spaces, no trimming, no collapsing.
///
/// A double space therefore yields an empty target, which is a *parseable* request line whose target
/// then fails in [`parse_target`] with `parse "": empty url` — not a malformed-line error. The empty
/// `target` row of `tests/adapter_target.csv` is that case.
pub fn parse_request_line(line: &str) -> Option<RequestLine<'_>> {
    let (method, rest) = line.split_once(' ')?;
    let (target, proto) = rest.split_once(' ')?;
    Some(RequestLine { method, target, proto })
}

/// `url.URL` as `http.ReadRequest` leaves it, plus the one flag the request line carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The parsed URL. `Scheme` is empty again after a CONNECT authority rewrite, as in Go.
    pub url: RawUrl,
    /// True for `CONNECT host:port` — the form where the target is an authority, not a path.
    pub connect_authority: bool,
}

impl Target {
    /// `r.URL.EscapedPath()`: the key the matcher matches on.
    pub fn escaped_path(&self) -> Vec<u8> {
        self.url.escaped_path()
    }

    /// [`Self::escaped_path`] as text. Always ASCII — `escape` percent-encodes every byte at 0x80.
    pub fn escaped_path_text(&self) -> String {
        self.url.escaped_path_string()
    }

    /// `r.URL.RawQuery`, in the `Option` shape [`Frontend::find`] wants.
    pub fn query(&self) -> Option<&str> {
        // `RawQuery` is a slice of the request target, so it is valid UTF-8 by construction.
        std::str::from_utf8(&self.url.raw_query).ok().filter(|q| !q.is_empty())
    }

    /// `r.URL.RequestURI()`: what the HTTP→HTTPS redirect appends to its own origin.
    pub fn request_uri(&self) -> Vec<u8> {
        self.url.request_uri()
    }

    /// `req.Host`, as `readRequest` computes it: the **URL's** host when the target is absolute-form,
    /// the `Host` header only otherwise.
    ///
    /// RFC 7230 §5.3 says a `Host` line is ignored when the request-target carries an authority, and Go
    /// implements exactly that (`req.Host = req.URL.Host; if req.Host == "" { req.Host = header }`). It
    /// is load-bearing here because `httpToHTTPSRedirectHandler` builds its `Location` from `r.Host`:
    /// `GET https://evil.test/x HTTP/1.1` with `Host: panel.test` redirects to `evil.test`, not to the
    /// panel. `tests/adapter_target.csv`'s `req_host` column is that fact; RS-07d must resolve the host
    /// the same way rather than reaching for the header.
    ///
    /// The lossy conversion is for an authority that is not UTF-8 — Go keeps those bytes, `http::Uri`
    /// cannot deliver them, and no corpus row has one.
    pub fn request_host<'a>(&'a self, header: &'a str) -> std::borrow::Cow<'a, str> {
        if self.url.host.is_empty() {
            return std::borrow::Cow::Borrowed(header);
        }
        String::from_utf8_lossy(&self.url.host)
    }

    /// The routing decision for this target — RS-07b's matcher, fed by this module's parser.
    ///
    /// `method` is the request line's method, which the mux needs for two separate reasons: the
    /// canonicalisation rules differ (`findHandler`, Go 1.26.11 `server.go:2642-2646`), and the redirect
    /// body depends on the method (**RS-07c**, [`crate::serve::redirect`]).
    ///
    /// The matching key is `r.URL.EscapedPath()` for **every** method, `CONNECT` included: upstream sets
    /// `path := escapedPath` before the branch and only ever diverges by *cleaning* it in the non-CONNECT
    /// branch. So `CONNECT /api/agent%2Ftasks` looks up `/api/agent%2Ftasks` and lands on the SPA catch-all
    /// `/`, while a `GET` of the same bytes is matched on the cleaned `/api/agent/tasks`. Both rows are in
    /// `tests/adapter_target.csv`, and only the escaped key reproduces them; an earlier revision of this
    /// function used the decoded path for `CONNECT`, and those rows are what caught it.
    ///
    /// What `CONNECT` does skip is canonicalisation, and its second `matchOrRedirect` pass runs with a nil
    /// URL — [`Frontend::find`] takes the method for exactly that reason.
    ///
    /// It is passed in rather than stored because one parsed target is matched under several methods
    /// when the corpus sweeps them.
    ///
    /// This is the seam RS-07d will call: `hyper` gives a URI, [`parse_target`] gives a [`Target`],
    /// and the answer here decides whether a handler runs or a 307 goes out.
    pub fn route(&self, frontend: Frontend, method: &str) -> Match<'static> {
        frontend.find(method, &self.escaped_path_text(), self.query())
    }
}

/// The error `http.ReadRequest` returns for one request line: `net/url`'s message plus the string
/// `url.Error` quotes.
///
/// Both halves are needed because they can differ. For `CONNECT [::1 HTTP/1.1` Go parses the *rewritten*
/// target, so the text a client's proxy log shows is `parse "http://[::1": missing ']' in host` — the
/// `http://` the server added, not what anyone sent. A port that quotes the caller's argument gets that
/// wrong silently, which is why it is a field here rather than something the caller re-derives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetError {
    /// The unwrapped `net/url` message.
    pub url: UrlError,
    /// What Go put in `url.Error.URL`, i.e. the target as parsed.
    pub quoted: String,
}

impl TargetError {
    /// `(*url.Error).Error()` — the whole line, as `tests/adapter_target.csv` records it.
    pub fn as_parse_error(&self) -> String {
        self.url.as_parse_error(&self.quoted)
    }
}

/// `http.ReadRequest`'s URL step for one request target.
///
/// `Err` carries the exact text Go returns (`parse "…": invalid URL escape "%"` and friends), because
/// that text is what a reviewer compares against `tests/adapter_target.csv`, not an implementation
/// detail. Two rewrites happen around `url.ParseRequestURI`, both inherited from Go:
///
/// * `CONNECT` with a target that does not start with `/` is an authority, so Go parses it as
///   `http://<target>` and then clears the scheme again. The error text of such a request therefore
///   quotes the *rewritten* target — `parse "http://no:": missing port...` — and this function keeps
///   that behaviour rather than tidying it away; see [`TargetError::quoted`].
/// * everything else is parsed as-is, with **no fragment cut**: `#` belongs to the path here, which is
///   why `/api/a#frag` reaches the mux as `/api/a%23frag`.
pub fn parse_target(method: &str, target: &str) -> Result<Target, TargetError> {
    let connect_authority = method == "CONNECT" && !target.starts_with('/');
    // Go builds the string it hands to `ParseRequestURI` *before* calling it, and `url.Error` quotes
    // that string — hence [`TargetError::quoted`] rather than the caller's `target`.
    let rewritten;
    let to_parse = if connect_authority {
        rewritten = format!("http://{target}");
        rewritten.as_str()
    } else {
        target
    };
    let mut url = gourl::parse_request_uri(to_parse)
        .map_err(|url| TargetError { url, quoted: to_parse.to_string() })?;
    if connect_authority {
        // "Strip the bogus http:// back off" — `readRequest`'s own comment.
        url.scheme.clear();
    }
    Ok(Target { url, connect_authority })
}

/// The corpus vocabulary for a [`Match`], so a fixture row and a Rust decision can be compared as text.
pub fn verdict(m: &Match<'_>) -> &'static str {
    match m {
        Match::Route { .. } => "route",
        Match::Redirect { .. } => "307",
        Match::NotFound => "404",
    }
}
