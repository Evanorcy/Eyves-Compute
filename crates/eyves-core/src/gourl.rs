// SPDX-License-Identifier: Apache-2.0

//! A deliberately small subset of the Go standard library, reimplemented so the ported
//! origin/cookie logic keeps its exact behaviour.
//!
//! **Why this file exists.** `internal/config/origins.go` is written against
//! `net/url.Parse`, `net.SplitHostPort`, `net.JoinHostPort` and `net.ParseIP`, and its
//! verdicts depend on the fine print of all four: which characters a host may contain, how a
//! bracketed IPv6 literal with a `%25eth0` zone is unescaped, that `net.SplitHostPort` errors
//! on `a.com::80` while `url.URL.Hostname()` is happy to split at the *last* colon, that
//! `net.ParseIP` refuses `010.0.0.1` (leading zero) and `127.1` (not four octets) so they
//! stay hostnames and never become "loopback", and that `net.IP.String()` prints a
//! v4-mapped `::ffff:127.0.0.1` as `127.0.0.1` while leaving `::102:304` in hex.
//!
//! Reusing Rust's `Url`, `IpAddr` and `Ipv6Addr` parsers would change security decisions:
//! `url` is WHATWG-compliant (it normalizes, and parses scheme-less input differently), and
//! `Ipv6Addr::to_string()` keeps the `::ffff:` prefix that Go drops. So the pieces actually
//! used are reimplemented here, and `tests/auth_contract.rs` replays 156 origin literals and
//! 60 host rows (57 distinct inputs) through the upstream Go code to prove they agree.
//!
//! The pinned stdlib revision is **Go 1.26.11** — the version `backend/go.mod:3` names, which is
//! also the toolchain the fixtures were regenerated with (see `EYVES_RS_GENERATE` in the
//! `refbackend` harness). That matters, because `net/url` tightened host parsing in 1.25/1.26:
//!
//! * `parseHost` now takes the scheme and refuses an authority with more than one colon for
//!   `http`/`https` (`https://a.com:80:90` is a parse error, while `ws://a.com:80:90` still
//!   parses, for the benefit of PostgreSQL/MongoDB-style host lists — go.dev/issue/75223).
//!   `GODEBUG=urlstrictcolons=0` relaxes `http`/`https` back to last-colon splitting; the port
//!   pins the default (`1`) that a `go 1.26` module gets, and has no way to read GODEBUG.
//! * a bracketed literal must *parse* as an IPv6 address (`netip.ParseAddr`) and must not be a
//!   plain IPv4 one, so `http://[1.2.3.4]` and `http://[010.0.0.1]` are errors while
//!   `http://[::ffff:1.2.3.4]` is not; a `[` anywhere but position 0 is an `invalid IP-literal`.
//!
//! `net/url.shouldEscape` also became a generated table in 1.26; `should_escape_host` was
//! checked against that table byte-for-byte rather than against the old switch.
//!
//! The `netip` grammar this module leans on lives in [`crate::gonetip`], where RS-04 added the CIDR
//! half of it; `parse_host` calls [`gonetip::parse_addr`] rather than keeping a second copy.
//!
//! Only the reachable branches are implemented. Where that means a knowingly different
//! answer for an input the callers cannot produce, it is said so in the function's doc.

use crate::gonetip;
use std::borrow::Cow;

/// Which URL component is being unescaped. Go has six modes; four matter here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Host,
    Zone,
    /// `encodePath`. Also stands in for `encodePathSegment` and `encodeUserPassword`: in
    /// `net/url.unescape` those three differ only through `shouldEscape`, which is consulted in the
    /// `encodeHost`/`encodeZone` branches alone, so the accepted byte set is identical.
    Path,
    Fragment,
}

/// The text of the error Go's `net/url` returned, *before* the `url.Error` wrapper.
///
/// Carrying the text rather than a verdict enum is the point: `http.ReadRequest` hands this string
/// (wrapped as `parse "…": …`) straight into the server's failure path, and `tests/adapter_target.csv`
/// pins it byte for byte for every request target the panel has ever been sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlError(pub String);

impl UrlError {
    /// `(*url.Error).Error()` for `Op: "parse"` — what `url.Parse`, `url.ParseRequestURI` and
    /// therefore `http.ReadRequest` put on the wire-side error.
    ///
    /// Go builds it as `fmt.Sprintf("%s %q: %s", Op, URL, Err)`, so the URL is `strconv.Quote`d.
    pub fn as_parse_error(&self, raw: &str) -> String {
        format!("parse {}: {}", go_quote(raw), self.0)
    }
}

impl std::fmt::Display for UrlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UrlError {}

/// `strconv.Quote`, i.e. what `fmt.Errorf("... %q ...")` writes.
///
/// Shared with [`crate::gonetip`] and by the RS-04 config port, whose `invalid allowed source "…"`
/// message quotes operator text — text that can contain a quote, a tab or a U+2028, none of which a
/// `%q` is allowed to pass through unchanged.
///
/// `appendEscapedRune` (`strconv/quote.go:68-120`), in its order:
///
/// * `"` and `\` are always backslashed. A **single quote is not**: `strconv.Quote("a'b") == "\"a'b\""`,
///   because only the surrounding quote character gets escaped. (An earlier draft of this function
///   backslashed `\'`, which the real `go run` check disproved.)
/// * `unicode.IsPrint` runes are emitted verbatim — including every non-ASCII letter the panel can be
///   handed, so the frozen Chinese strings stay readable.
/// * then the seven named controls (`\a \b \f \n \r \t \v`), then `\xNN` for the remaining
///   `r < 0x20 || r == 0x7f`, then `\uXXXX` / `\UXXXXXXXX` — **lower-case** hex in all three.
///
/// The one approximation is `IsPrint` above U+00FF: this port calls a rune printable unless Unicode
/// marks it white space, which is how Go excludes every `Zs`/`Zl`/`Zp` other than U+0020 but does not
/// know that U+200B (`Cf`) is not printable. `eyves-auth`'s RBAC reason port says the same thing and
/// for the same reason: the forgery-relevant characters — every ASCII control, `"` and `\` — are all
/// inside the exact range.
pub fn go_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
            out.push(ch);
            continue;
        }
        if go_is_print(ch) {
            out.push(ch);
            continue;
        }
        match ch {
            '\u{07}' => out.push_str("\\a"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0b}' => out.push_str("\\v"),
            _ => {
                let r = ch as u32;
                out.push_str("\\");
                if r < 0x20 || r == 0x7f {
                    out.push('x');
                    push_hex(&mut out, r, 2);
                } else if r < 0x10000 {
                    out.push('u');
                    push_hex(&mut out, r, 4);
                } else {
                    out.push('U');
                    push_hex(&mut out, r, 8);
                }
            }
        }
    }
    out.push('"');
    out
}

const LOWER_HEX: &[u8; 16] = b"0123456789abcdef";

/// The `lowerhex[...]` loop of `appendEscapedRune`, written out to avoid a `fmt` dependency here.
fn push_hex(out: &mut String, value: u32, digits: usize) {
    for shift in (0..digits).rev() {
        let nibble = ((value >> (4 * shift)) & 0xf) as usize;
        out.push(LOWER_HEX[nibble] as char);
    }
}

/// `unicode.IsPrint`, exact for U+0000–U+00FF (the ASCII printable range, then C1 and NBSP excluded,
/// then `0xA1–0xAC` and `0xAE–` printable with U+00AD soft hyphen excluded) and approximated above it
/// as described on [`go_quote`].
fn go_is_print(c: char) -> bool {
    let r = c as u32;
    if r < 0x20 || (0x7f..=0xa0).contains(&r) || r == 0xad {
        return false;
    }
    if r <= 0xff {
        return true;
    }
    !c.is_whitespace()
}

/// `net/url.URL`, byte-faithful.
///
/// **Why bytes.** Go's `string` is a byte slice, so `Path` really can hold what `/api/%C0%80` decodes
/// to, and `escape`/`RequestURI` then operate on those bytes. A `String`-only port would have to
/// invent an answer for exactly the inputs an attacker sends; here the answer is Go's. `scheme` is the
/// one field Go lower-cases from an ASCII-only grammar, so it stays a `String`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RawUrl {
    /// Lower-cased scheme; empty when the input had none.
    pub scheme: String,
    /// `u.Opaque` — a scheme with a non-`/` remainder, kept verbatim and never escaped.
    pub opaque: Vec<u8>,
    /// `u.Host` — parsed authority, brackets and port included.
    pub host: Vec<u8>,
    /// `u.Path` — percent-decoded.
    pub path: Vec<u8>,
    /// `u.RawPath` — the original spelling, empty when the default escaping already reproduces it.
    pub raw_path: Vec<u8>,
    /// `u.RawQuery`, without the `?`.
    pub raw_query: Vec<u8>,
    /// `u.ForceQuery`: a lone trailing `?` means "empty query, but send the `?`".
    pub force_query: bool,
    /// `u.OmitHost`: scheme present, path present, no authority in the input.
    pub omit_host: bool,
}

impl RawUrl {
    /// `(*url.URL).isAbs()`.
    pub fn is_abs(&self) -> bool {
        !self.scheme.is_empty()
    }

    /// `url.setPath`: decode `p`, then record it in `raw_path` only when the default escaping of the
    /// decoded form would not reproduce it. That "only when it differs" rule is why
    /// `/api/a%20b` leaves `RawPath` empty (`escape` puts the space back as `%20`) while `/api/a%2Fb`
    /// fills it in (`escape` writes a decoded `/` as a bare `/`, so the spelling is lost otherwise).
    fn set_path(&mut self, p: &str) -> Result<(), UrlError> {
        let path = unescape_bytes(p.as_bytes(), Mode::Path)?;
        self.path = path.into_owned();
        if escape_path(&self.path).as_slice() == p.as_bytes() {
            self.raw_path = Vec::new();
        } else {
            self.raw_path = p.as_bytes().to_vec();
        }
        Ok(())
    }

    /// `(*url.URL).EscapedPath()`.
    ///
    /// `RawPath` is honoured only when it is a *valid* escaping (see [`valid_encoded`]) that decodes
    /// back to `Path` — otherwise it is ignored and `Path` is escaped from scratch. The `*` exception
    /// (issue 11202) exists because `OPTIONS *` must not leave as `%2A`; note that it is keyed on
    /// `Path`, not on the request target, so a literal `/*` path escapes normally.
    pub fn escaped_path(&self) -> Vec<u8> {
        if !self.raw_path.is_empty()
            && valid_encoded(&self.raw_path)
            && unescape_bytes(&self.raw_path, Mode::Path).is_ok_and(|p| p[..] == self.path[..])
        {
            return self.raw_path.clone();
        }
        if self.path == b"*" {
            return b"*".to_vec();
        }
        escape_path(&self.path)
    }

    /// [`Self::escaped_path`] as text. Always ASCII: every byte at or above 0x80 is percent-encoded.
    pub fn escaped_path_string(&self) -> String {
        self.escaped_path().into_iter().map(char::from).collect()
    }

    /// `(*url.URL).RequestURI()` — the string a client would put in the request line, which is also
    /// what `http.Request.RequestURI` keeps for `r.URL` reconstructed from it.
    pub fn request_uri(&self) -> Vec<u8> {
        let mut out: Vec<u8> = if self.opaque.is_empty() {
            let escaped = self.escaped_path();
            if escaped.is_empty() { b"/".to_vec() } else { escaped }
        } else if self.opaque.starts_with(b"//") {
            [self.scheme.as_bytes(), b":", &self.opaque].concat()
        } else {
            self.opaque.clone()
        };
        if self.force_query || !self.raw_query.is_empty() {
            out.push(b'?');
            out.extend_from_slice(&self.raw_query);
        }
        out
    }
}

/// The fields of `url.URL` that `origins.go` and `session_cookie.go` read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoUrl {
    /// Lower-cased scheme, empty when the input had none.
    pub scheme: String,
    /// Parsed authority (`u.Host`), *including* any port and brackets. Empty for
    /// scheme-less path-only inputs and for opaque URLs.
    pub host: String,
    /// `u.Path` (percent-decoded).
    pub path: String,
    /// `u.RawQuery`, without the leading `?`.
    pub raw_query: String,
    /// `u.Fragment`, percent-decoded.
    pub fragment: String,
    /// `u.Opaque != ""`: the input had a scheme but no `//`, so no host is possible.
    pub opaque: bool,
    /// `u.OmitHost`: scheme present, path present, empty authority.
    pub omit_host: bool,
}

impl GoUrl {
    /// `(*url.URL).Hostname()`: RFC 3986 split, so the port must be numeric, then brackets.
    pub fn hostname(&self) -> String {
        url_split_host_port(&self.host).0
    }

    /// `(*url.URL).Port()`.
    pub fn port(&self) -> String {
        url_split_host_port(&self.host).1
    }
}

/// `net/url.Parse`, restricted to the inputs the port passes it.
///
/// `None` stands for "Go returned an error". The callers never inspect the error text:
/// `NormalizeAllowedOrigin` collapses every parse failure into one message, and
/// `isSameRequestOrigin` treats a failure as "not the same origin". Where a caller does need the text
/// — the request-line adapter — it goes to [`parse_request_uri`] instead, which is the same parse in
/// the other mode.
pub fn parse(raw: &str) -> Option<GoUrl> {
    // Exported Parse cuts the fragment before doing anything else, so `#` inside an
    // authority truncates the host instead of becoming part of it.
    let (before, fragment) = cut(raw, '#');
    let parsed = parse_inner(before, false).ok()?;
    let fragment = unescape_text(fragment, Mode::Fragment).ok()?;
    GoUrl::from_raw(parsed, fragment).ok()
}

/// `net/url.ParseRequestURI` — the mode `http.ReadRequest` puts a request target through.
///
/// Three differences from [`parse`], all of them load-bearing for the panel:
///
/// * `#` is **not** a fragment separator, because a request line has no fragment to cut:
///   `/api/a#frag` keeps `#frag` inside the path, which escapes onward as `/api/a%23frag`.
/// * an empty target and a scheme-less relative target are errors (`empty url`,
///   `invalid URI for request`) rather than a root-relative URL.
/// * `*` — the `OPTIONS *` target — is special-cased before anything else runs, so it becomes
///   `Path = "*"` with no scheme, and `EscapedPath` then refuses to escape it.
///
/// The returned [`RawUrl`] also carries `RawPath`/`Opaque`/`ForceQuery`, which is precisely the state
/// `http.Redirect` and `ServeMux` need; [`GoUrl`] drops them.
pub fn parse_request_uri(raw: &str) -> Result<RawUrl, UrlError> {
    parse_inner(raw, true)
}

/// `net/url.parse(rawURL, viaRequest)`.
fn parse_inner(s: &str, via_request: bool) -> Result<RawUrl, UrlError> {
    if contains_ctl_byte(s) {
        return Err(UrlError("net/url: invalid control character in URL".to_string()));
    }
    if s.is_empty() && via_request {
        return Err(UrlError("empty url".to_string()));
    }
    let mut out = RawUrl::default();
    if s == "*" {
        out.path = b"*".to_vec();
        return Ok(out);
    }
    let (scheme, rest) = get_scheme(s)?;
    out.scheme = scheme.to_ascii_lowercase();

    // `?` handling, including the ForceQuery quirk: a single trailing `?` is *not* an empty
    // query, so `https://a.com?` normalises fine while `https://a.com?x` does not.
    let mut rest = rest;
    if rest.ends_with('?') && rest.matches('?').count() == 1 {
        out.force_query = true;
        rest = &rest[..rest.len() - 1];
    } else {
        let (head, query) = cut(rest, '?');
        rest = head;
        out.raw_query = query.as_bytes().to_vec();
    }

    if !rest.starts_with('/') {
        if !out.scheme.is_empty() {
            // Rootless path per RFC 3986: opaque, and never escaped again.
            out.opaque = rest.as_bytes().to_vec();
            return Ok(out);
        }
        if via_request {
            return Err(UrlError("invalid URI for request".to_string()));
        }
        // Relative reference: the first path segment may not contain a colon.
        if cut(rest, '/').0.contains(':') {
            return Err(UrlError("first path segment in URL cannot contain colon".to_string()));
        }
    }

    // The `///` guard is why a protocol-relative target keeps its slashes: through
    // `ParseRequestURI`, `//evil.test/api` must not be read as an authority.
    let take_authority =
        (!out.scheme.is_empty() || (!via_request && !rest.starts_with("///"))) && rest.starts_with("//");
    if take_authority {
        // Go does `authority, rest = rest[2:], ""` first, so an authority that runs to the end
        // of the input leaves an empty path rather than re-parsing the whole URL.
        let mut authority = &rest[2..];
        rest = "";
        if let Some(i) = authority.find('/') {
            rest = &authority[i..];
            authority = &authority[..i];
        }
        out.host = parse_authority(&out.scheme, authority)?;
    } else if !out.scheme.is_empty() && rest.starts_with('/') {
        out.omit_host = true;
    }

    out.set_path(rest)?;
    Ok(out)
}

impl GoUrl {
    /// Collapse the byte-faithful parse into the `String`-shaped view this crate's callers read.
    ///
    /// A field that is not valid UTF-8 is a failure, which is what this module did before the
    /// request-line port landed: `origins.go` compares hosts and paths as text, so a byte sequence it
    /// cannot hold is not an origin it can allow. `tests/auth_contract.rs` pins that no verdict moved.
    fn from_raw(raw: RawUrl, fragment: String) -> Result<GoUrl, UrlError> {
        Ok(GoUrl {
            scheme: raw.scheme,
            host: utf8_text(&raw.host)?,
            path: utf8_text(&raw.path)?,
            raw_query: utf8_text(&raw.raw_query)?,
            fragment,
            opaque: !raw.opaque.is_empty(),
            omit_host: raw.omit_host,
        })
    }
}

/// `string(bytes)`. Go needs no such conversion; Rust reports it as a parse failure, matching the
/// `Option`-shaped API this module had before RS-07c.
fn utf8_text(bytes: &[u8]) -> Result<String, UrlError> {
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| UrlError("net/url: parsed value is not valid UTF-8".to_string()))
}

/// `getScheme`: returns the scheme text and the remainder, or `Err(missing protocol scheme)` for a
/// leading `:`.
fn get_scheme(s: &str) -> Result<(&str, &str), UrlError> {
    for (i, c) in s.bytes().enumerate() {
        match c {
            b'a'..=b'z' | b'A'..=b'Z' => {}
            b'0'..=b'9' | b'+' | b'-' | b'.' => {
                if i == 0 {
                    return Ok(("", s));
                }
            }
            b':' => {
                if i == 0 {
                    return Err(UrlError("missing protocol scheme".to_string()));
                }
                return Ok((&s[..i], &s[i + 1..]));
            }
            _ => return Ok(("", s)),
        }
    }
    Ok(("", s))
}

/// `parseAuthority`, keeping only the host: nothing on the port path inspects `u.User`.
///
/// The *userinfo* still has to be validated, because an invalid one fails the whole parse — and Go
/// 1.26 runs `parseHost` **first**, so when both are broken the host error is the one a client would
/// see. That order used to be invisible here (the function returned `Option`); with error texts pinned
/// by `tests/adapter_target.csv` it is not, which is why the two checks are in Go's order below.
fn parse_authority(scheme: &str, authority: &str) -> Result<Vec<u8>, UrlError> {
    let at = authority.rfind('@');
    let host_part = match at {
        Some(i) => &authority[i + 1..],
        None => authority,
    };
    let host = parse_host(scheme, host_part)?;
    let Some(i) = at else { return Ok(host) };

    let userinfo = &authority[..i];
    if !valid_userinfo(userinfo) {
        return Err(UrlError("net/url: invalid userinfo".to_string()));
    }
    // The decoded userinfo is discarded, but its escape errors are not.
    match userinfo.split_once(':') {
        Some((name, password)) => {
            unescape_text(name, Mode::Path)?;
            unescape_text(password, Mode::Path)?;
        }
        None => {
            unescape_text(userinfo, Mode::Path)?;
        }
    }
    Ok(host)
}

/// `net/url.validUserinfo` — a *whitelist*, RFC 3986 `userinfo = *( unreserved / pct-encoded /
/// sub-delims / ":" )`, and note that `@` and `%` are members: `u@s:e@a.com` splits at the
/// **last** `@` and the userinfo `u@s:e` is accepted.
fn valid_userinfo(s: &str) -> bool {
    s.chars().all(|c| {
        c.is_ascii_alphanumeric()
            || matches!(
                c,
                '-' | '.'
                    | '_'
                    | ':'
                    | '~'
                    | '!'
                    | '$'
                    | '&'
                    | '\''
                    | '('
                    | ')'
                    | '*'
                    | '+'
                    | ','
                    | ';'
                    | '='
                    | '%'
                    | '@'
            )
    })
}

/// `parseHost`, Go 1.26 revision — note the `scheme` argument.
fn parse_host(scheme: &str, host: &str) -> Result<Vec<u8>, UrlError> {
    match host.rfind('[') {
        // A `[` that is not the first byte is a hard error: Go no longer treats brackets as
        // ordinary host punctuation.
        Some(i) if i > 0 => return Err(UrlError("invalid IP-literal".to_string())),
        Some(0) => {
            // RFC 3986 IP-literal, with the RFC 6874 zone spelled `%25`.
            let close = match host.rfind(']') {
                Some(i) => i,
                None => return Err(UrlError("missing ']' in host".to_string())),
            };
            let colon_port = &host[close + 1..];
            if !valid_optional_port(colon_port) {
                return Err(UrlError(format!("invalid port {} after host", go_quote(colon_port))));
            }
            let colon_port = unescape_bytes(colon_port.as_bytes(), Mode::Host)?;
            let hostname = &host[1..close];
            // `%25` introduces the zone, which may escape almost anything (Windows puts a space
            // there); the address part keeps the stricter host rules.
            let hostname = match hostname.find("%25") {
                Some(zone) => {
                    let head = unescape_bytes(&hostname.as_bytes()[..zone], Mode::Host)?;
                    let tail = unescape_bytes(&hostname.as_bytes()[zone..], Mode::Zone)?;
                    [&head[..], &tail[..]].concat()
                }
                None => unescape_bytes(hostname.as_bytes(), Mode::Host)?.into_owned(),
            };
            // Only a *valid IPv6* may be bracketed. `netip.ParseAddr` also rejects the IPv4
            // shapes Go refuses elsewhere (`010.0.0.1`, `127.1`), and `Is4()` — true only for a
            // plain dotted quad — additionally rejects `[1.2.3.4]` while accepting the
            // v4-mapped `[::ffff:1.2.3.4]`, which netip classifies as IPv6.
            let addr = match std::str::from_utf8(&hostname) {
                Ok(text) => gonetip::parse_addr(text)
                    .map_err(|e| UrlError(format!("invalid host: {}", e.display(text))))?,
                // A `%FF`-escaped host name holds bytes no IP grammar accepts, so the only thing
                // unsettled is *which* netip sentence Go would have quoted — it depends on where the
                // invalid byte fell inside `parseIPv6`. The verdict is the contract (the request is
                // refused), so the shortest message is reported; no fixture row reaches this.
                Err(_) => {
                    let shown = String::from_utf8_lossy(&hostname).into_owned();
                    return Err(UrlError(format!(
                        "invalid host: ParseAddr({}): unable to parse IP",
                        go_quote(&shown)
                    )));
                }
            };
            if addr.is4 {
                return Err(UrlError("invalid IP-literal".to_string()));
            }
            return Ok([b"[", &hostname[..], b"]", &colon_port[..]].concat());
        }
        _ => {}
    }
    if let Some(mut i) = host.find(':') {
        let last = host.rfind(':').unwrap_or(i);
        if last != i && !(scheme == "http" || scheme == "https") {
            // Non-HTTP schemes split at the *last* colon, so a comma-separated host list keeps
            // working. For http/https the first colon wins, which makes the extra colon a port
            // error below (urlstrictcolons default).
            i = last;
        }
        if !valid_optional_port(&host[i..]) {
            return Err(UrlError(format!("invalid port {} after host", go_quote(&host[i..]))));
        }
    }
    unescape_bytes(host.as_bytes(), Mode::Host).map(Cow::into_owned)
}

/// `net/url.validOptionalPort`: `""`, or `:` followed by digits only.
fn valid_optional_port(port: &str) -> bool {
    match port.strip_prefix(':') {
        Some(rest) => rest.bytes().all(|c| c.is_ascii_digit()),
        None => port.is_empty(),
    }
}

/// `(*url.URL).Hostname`/`Port` helper: unlike `net.SplitHostPort` it requires a numeric port
/// and never errors, and it strips brackets from the host.
fn url_split_host_port(host_port: &str) -> (String, String) {
    let mut host = host_port.to_owned();
    let mut port = String::new();
    if let Some(colon) = host_port.rfind(':')
        && valid_optional_port(&host_port[colon..])
    {
        host = host_port[..colon].to_owned();
        port = host_port[colon + 1..].to_owned();
    }
    if host.starts_with('[') && host.ends_with(']') && host.len() >= 2 {
        host = host[1..host.len() - 1].to_owned();
    }
    (host, port)
}

/// `net.SplitHostPort`. `None` is Go's error return, which happens for a missing colon, more
/// than one colon outside brackets, a missing `]`, or a stray bracket.
///
/// Note that an *empty* port is accepted: `a.com:` splits to `("a.com", "")`.
pub fn net_split_host_port(host_port: &str) -> Option<(&str, &str)> {
    let s = host_port;
    let i = s.rfind(':')?;
    let (host, j, k);
    if s.starts_with('[') {
        let end = s.find(']')?;
        match end + 1 {
            // There can't be a ':' behind the ']' now.
            x if x == s.len() => return None,
            // The expected result: ']' immediately followed by the last ':'.
            x if x == i => {}
            _ => {
                if s.as_bytes()[end + 1] == b':' {
                    return None; // too many colons
                }
                return None; // missing port
            }
        }
        host = &s[1..end];
        j = 1;
        k = end + 1;
    } else {
        host = &s[..i];
        if host.contains(':') {
            return None; // too many colons
        }
        j = 0;
        k = 0;
    }
    if s[j..].contains('[') || s[k..].contains(']') {
        return None;
    }
    Some((host, &s[i + 1..]))
}

/// `net.JoinHostPort`.
pub fn net_join_host_port(host: &str, port: &str) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// `strings.ContainsAny` over `net.url`'s control test: bytes below 0x20 or 0x7f.
fn contains_ctl_byte(s: &str) -> bool {
    s.bytes().any(|c| c < 0x20 || c == 0x7f)
}

/// `strings.Cut`.
fn cut(s: &str, sep: char) -> (&str, &str) {
    match s.find(sep) {
        Some(i) => (&s[..i], &s[i + sep.len_utf8()..]),
        None => (s, ""),
    }
}

fn is_hex(c: u8) -> bool {
    c.is_ascii_digit() || (b'a'..=b'f').contains(&c) || (b'A'..=b'F').contains(&c)
}

fn un_hex(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

/// `net/url.unescape` for the four modes in play, keeping Go's byte semantics.
///
/// `Mode::Host` is the strict one: `%` is only allowed to encode a non-ASCII byte (`%25`
/// aside), so `a%30.com`, `a%2e.com` and `a%2fx` are all rejected, and any ASCII byte that
/// `shouldEscape` would escape is a hard error — that is what makes `a b.com` fail while
/// `a.com;b` and `а.com` pass. The other modes only reject malformed escapes.
///
/// The two error *texts* are part of the contract, because `http.ReadRequest` returns them to the
/// server verbatim: `EscapeError` quotes at most three bytes starting at the offending `%` (`%z`,
/// `%2`, `%zz` all survive; `%zzzz` truncates), and `InvalidHostError` quotes the single byte.
fn unescape_bytes(s: &[u8], mode: Mode) -> Result<Cow<'_, [u8]>, UrlError> {
    let b = s;
    let mut escapes = 0usize;
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'%' => {
                escapes += 1;
                if i + 2 >= b.len() || !is_hex(b[i + 1]) || !is_hex(b[i + 2]) {
                    let end = (b.len() - i).min(3);
                    return Err(escape_error(&b[i..i + end]));
                }
                let trio = &b[i..i + 3];
                if mode == Mode::Host && un_hex(b[i + 1]) < 8 && trio != b"%25" {
                    return Err(escape_error(trio));
                }
                if mode == Mode::Zone {
                    let v = un_hex(b[i + 1]) << 4 | un_hex(b[i + 2]);
                    if trio != b"%25" && v != b' ' && should_escape_host(v) {
                        return Err(escape_error(trio));
                    }
                }
                i += 3;
            }
            b'+' => i += 1,
            c => {
                if (mode == Mode::Host || mode == Mode::Zone) && c < 0x80 && should_escape_host(c) {
                    return Err(UrlError(format!(
                        "invalid character {} in host name",
                        quote_bytes(&b[i..i + 1])
                    )));
                }
                i += 1;
            }
        }
    }
    if escapes == 0 {
        return Ok(Cow::Borrowed(b));
    }
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'%' {
            out.push(un_hex(b[i + 1]) << 4 | un_hex(b[i + 2]));
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    Ok(Cow::Owned(out))
}

/// `net/url.EscapeError`. The bad slice is ASCII in every reachable case (`%` plus two bytes), so the
/// lossy conversion only ever shows up on input Go itself would have refused.
fn escape_error(s: &[u8]) -> UrlError {
    UrlError(format!("invalid URL escape {}", quote_bytes(s)))
}

/// [`go_quote`] over a byte slice, for errors that point into a field already decoded from `%XX`.
fn quote_bytes(s: &[u8]) -> String {
    go_quote(&String::from_utf8_lossy(s))
}

/// [`unescape_bytes`] for the callers that keep Go's `string` as Rust text — the same rule the rest
/// of this module applies, namely that a byte sequence `String` cannot hold is a parse failure.
fn unescape_text(s: &str, mode: Mode) -> Result<String, UrlError> {
    utf8_text(&unescape_bytes(s.as_bytes(), mode)?)
}

/// `net/url.shouldEscape(c, encodeHost|encodeZone)`.
fn should_escape_host(c: u8) -> bool {
    if c.is_ascii_alphanumeric() {
        return false;
    }
    // The two lists net/url allows verbatim in a host, minus `/ ? @`, which fall through to
    // the trailing `return true`.
    !matches!(
        c,
        b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'=' | b':' | b'!'
            | b'[' | b']' | b'<' | b'>' | b'"' | b'-' | b'_' | b'.' | b'~'
    )
}

/// `net/url.escape(s, encodePath)` — the escaping `URL.String`, `EscapedPath` and `Redirect` put on
/// the wire. Byte-oriented, because the decoded path can hold bytes `String` cannot.
///
/// The table is not hand-transcribed: it is the complement of Go 1.26's generated `shouldEscape`
/// bitmap for `encodePath`, checked byte for byte over the whole 0x20..=0x7e range by the oracle that
/// writes `tests/adapter_target.csv`, and pinned a second time by `tests/routes.csv` (every redirect
/// `Location` in it went through this function). It is deliberately *not* `percent-encoding`'s
/// `PATH` set: RFC 3986's pchar keeps `!*'()`, Go leaves them alone in a *decoded* path only when
/// `RawPath` says so, and Rust's crate would escape them.
pub fn escape_path(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(p.len());
    for byte in p {
        if PATH_UNESCAPED.contains(byte) {
            out.push(*byte);
        } else {
            out.push(b'%');
            out.push(UPPER_HEX[usize::from(byte >> 4)]);
            out.push(UPPER_HEX[usize::from(byte & 0x0f)]);
        }
    }
    out
}

/// The bytes `shouldEscape(c, encodePath)` leaves alone.
///
/// Wider than RFC 3986's path charset and narrower than `PathEscape`'s: `, : ; @ & = + $` survive,
/// while `%`, `?`, `#`, `!`, `'`, `(`, `)`, `*`, space and every byte at or above 0x80 are
/// percent-encoded with upper-case hex. The `%` rule is the whole reason
/// `/api/%2e%2e/./login` redirects to `/api/%252e%252e/login`.
const PATH_UNESCAPED: &[u8] = b"$&+,-./0123456789:;=@ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz~";

const UPPER_HEX: &[u8; 16] = b"0123456789ABCDEF";

/// `net/url.validEncoded(s, encodePath)`: could `s` be the escaping of some path?
///
/// Go checks the RFC 3986 sub-delims and the bracket pair by hand first, because `shouldEscape` is
/// "not quite compliant with the RFC" and would reject them; everything else goes through the table.
/// Without the whitelist, `RawPath` would be dropped for the very inputs that need it most
/// (`/api/!*'()x`, `/api/a[b]`) and `EscapedPath` would re-escape them into a different route.
pub fn valid_encoded(s: &[u8]) -> bool {
    for i in 0..s.len() {
        match s[i] {
            // sub-delims + ":" + "@": ok per RFC 3986.
            b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'=' | b':' | b'@' => {}
            // not in RFC 3986, but left alone by modern browsers.
            b'[' | b']' => {}
            // already percent-encoded, will decode.
            b'%' => {}
            other if !PATH_UNESCAPED.contains(&other) => return false,
            _ => {}
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{Mode, PATH_UNESCAPED, escape_path, go_quote, unescape_bytes};

    /// `strconv.Quote`, pinned against the real `go run` output rather than against this function.
    ///
    /// This is a correction: the first draft backslashed the single quote (Go does not), wrote the hex
    /// escapes in upper case (Go writes `\x1b`, `\u0085`), and had no `\a`/`\b`/`\v`/`\f` at all. No
    /// RS-03 or RS-07 corpus row happened to contain one of those, so only a direct check keeps the
    /// divergence out of the `%q` messages RS-04's config errors now produce.
    #[test]
    fn go_quote_is_strconv_quote() {
        assert_eq!(go_quote("a'b"), "\"a'b\"", "Go quotes only the surrounding quote character");
        assert_eq!(go_quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(go_quote("\t\n\r\u{0b}\u{0c}\u{07}\u{08}"), "\"\\t\\n\\r\\v\\f\\a\\b\"");
        assert_eq!(go_quote("\u{1b}"), "\"\\x1b\"", "hex escapes are lower-case");
        assert_eq!(go_quote("\u{7f}"), "\"\\x7f\"");
        assert_eq!(go_quote("a\u{85}b\u{a0}c\u{ad}d"), "\"a\\u0085b\\u00a0c\\u00add\"");
        assert_eq!(go_quote("a\u{2028}b"), "\"a\\u2028b\"", "line separators are not printable");
        assert_eq!(go_quote("密钥"), "\"密钥\"", "printable non-ASCII stays readable");
        assert_eq!(go_quote(""), "\"\"");
        assert_eq!(go_quote("\u{1f600}"), "\"\u{1f600}\"", "emoji is printable, so verbatim");
    }


    /// The hex alphabet is checked against `format!`, not against another transcription of itself.
    ///
    /// Both tables in this module are hand-written constants, and a transposed pair of digits is
    /// invisible to a reader — it changed `%80` into `%70` once during **RS-07c**, in a copy that no
    /// corpus row happened to exercise. Deriving the expected text from the compiler's own formatter
    /// means the table has to be right for the test to pass, whatever the reviewer's eyes say.
    #[test]
    fn escape_path_escapes_every_byte_with_upper_hex() {
        for byte in 0u8..=255 {
            let escaped = escape_path(&[byte]);
            if PATH_UNESCAPED.contains(&byte) {
                assert_eq!(escaped, vec![byte], "byte {byte:#04x} must survive unescaped");
            } else {
                assert_eq!(
                    escaped,
                    format!("%{byte:02X}").into_bytes(),
                    "byte {byte:#04x} must escape as upper-case hex"
                );
            }
        }
    }

    /// Every escaped byte decodes back to itself, which is the property a wrong digit breaks first.
    #[test]
    fn escape_path_round_trips_through_unescape() {
        for byte in 0u8..=255 {
            let escaped = escape_path(&[byte]);
            let back = unescape_bytes(&escaped, Mode::Path)
                .unwrap_or_else(|e| panic!("byte {byte:#04x} escaped to {escaped:?}: {e:?}"));
            assert_eq!(&back[..], &[byte], "round trip changed byte {byte:#04x}");
        }
    }
}
