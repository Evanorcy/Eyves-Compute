// SPDX-License-Identifier: Apache-2.0
//
// Ports Go 1.26.11 `net/http.serveContent` — the content decision behind `http.ServeContent` and
// `http.ServeFile` — for the EyvesCloud Rust port. See NOTICE for provenance and licensing.

//! `net/http.serveContent`: given a name, a modtime, a body and a request, what does the response become?
//!
//! This is the last decision function in the panel's static-file path, and the only one whose output is a
//! *whole response* rather than one value. Upstream reaches it from `internal/api`'s asset handlers and from
//! `server.go`'s static file server; both need the same answer, and hand-rolling a "serve a file" helper in
//! the Rust port is how a panel ends up answering a conditional GET with a 200.
//!
//! ```text
//! set Last-Modified ─▶ preconditions ─▶ Content-Type ─▶ size ─▶ Range ─▶ 206 or 200 ─▶ body
//! ```
//!
//! # The parts of it that are not obvious
//!
//! * **The type is chosen in three steps that can each be skipped.** If the caller already set a
//!   Content-Type, nothing else runs — including when it set the *empty* string, because the test is
//!   `_, haveType := w.Header()["Content-Type"]`: presence, not non-empty ([`Header::has`]). Only with no
//!   key at all does the extension get consulted ([`type_by_extension`], via [`ext`] on the *name*, never on
//!   a path), and only when the extension gives nothing does the body get sniffed
//!   ([`detect_content_type`] over the first [`SNIFF_LEN`] bytes). A known extension over a binary body
//!   therefore reports the extension's type: sniffing never happened, and a port that sniffed first would
//!   say so in the `Content-Type` cell.
//! * **A `..` in the name is not a path.** `name` is used for nothing but the extension; it is never opened,
//!   never sent, and never cleaned. The traversal question belongs to the caller (see [`crate::subpath`] and
//!   the `ServeFile` card that follows this one).
//! * **`isZeroTime` and `IsZero` are different predicates** and both are used: `setLastModified` skips
//!   `modtime == 0` (the Unix epoch is "unknown" too), while `checkIfRange` does not. One corpus row —
//!   the epoch modtime under an `If-Range` date — separates them, which is why the port keeps both
//!   ([`is_zero_time`] and [`instant_is_zero`]).
//! * **A Range header can be ignored rather than rejected.** More than [`DEFAULT_MAX_CONTENT_RANGES`]
//!   comma-separated candidates makes `parseRange` return *no error and no ranges*, so the response is a
//!   plain 200 with the whole body: an attacker cannot turn a 100-byte file into a 200-part multipart by
//!   asking for 300 ranges. A real error, by contrast, is a 416 with a body of `invalid range` — and the
//!   special "nothing overlapped" error is a 416 *with* a `Content-Range: bytes */size` header, except when
//!   the body is empty, in which case the Range header is dropped and the answer is a 200.
//! * **`sumRangesSize` is the second of the two refusals**: ranges whose *total* length exceeds the file are
//!   thrown away wholesale, which is what turns `bytes=0-99,0-99` on a 100-byte body into a 200.
//! * **A 412 and a 304 come from different writers.** The 412 is a bare `WriteHeader`, so whatever the caller
//!   had set survives; the error path goes through `serve_error`, which deletes `Cache-Control`,
//!   `Content-Encoding`, `Etag` and `Last-Modified` first, and the 304 through `write_not_modified`, which
//!   deletes three *different* headers and a fourth only when an ETag exists. A port that reused one helper
//!   for both gets the header set wrong, and the corpus reads the whole header map.
//!
//! # What this port does not carry (RD-25)
//!
//! * The two `GODEBUG` arms. `httpservecontentkeepheaders=1` keeps the four headers `serve_error` deletes,
//!   and `httpservecontentmaxranges` moves or removes the [`DEFAULT_MAX_CONTENT_RANGES`] cap. The panel sets
//!   neither, so only the default behaviour is ported; the cap itself *is* ported, because dropping it would
//!   turn a refusal into a 206 with 300 parts.
//! * **The host's MIME database, and therefore the answer for any extension the built-in table lacks.**
//!   Go asks `mime.TypeByExtension`, which consults `/usr/share/mime/globs2` and four `mime.types` paths
//!   before its built-in table; this module asks [`type_by_extension`], which is the built-in table alone by
//!   RS-07f's decision. That is a real divergence — on a host with a populated database Go calls a `.tgz`
//!   `application/x-compressed-tar` and this port sniffs it — and it is deliberately not closed here,
//!   because two tables for one question is what RD-20 forbids. It is also why the corpus below could not be
//!   recorded on this machine as-is: the harness masks those six paths in a private mount namespace and
//!   refuses to write a row if any of them still holds bytes, so every `Content-Type` cell is the built-in
//!   answer. A card that decides to read the host table has to re-record those cells, not just extend
//!   [`type_by_extension`].
//! * The `sizeFunc` errors. Go learns the size by seeking, and a failing `Seek` produces a 500 with
//!   `seeker can't seek` or `negative content size computed`. A `&[u8]` has no such failure, so the three
//!   arms (`sizeFunc`, the rewind after sniffing, and the per-range `Seek`) are unreachable here and are not
//!   ported. A later card that serves an open file has to revisit them.
//! * Streaming. Go writes a multipart body through an `io.Pipe` and computes its length twice — once with
//!   `rangesMIMESize` against a counting writer, once by actually writing — and the corpus shows the two
//!   agreeing. This module is handed the whole body, so it builds the multipart bytes and takes their
//!   length: one framing implementation instead of two, and no way to express a disagreement between them.
//! * Non-UTF-8 header keys, which [`Header`] cannot hold. See its own RD-25 note; nothing observable for
//!   these rows depends on it, because such a key never equals a canonical name.
//!
//! # What pins it
//!
//! `tests/serve_content.csv`, 1,143 rows recorded from a real `http.ServeContent` into a real
//! `httptest.ResponseRecorder` by `tools/oracles/servecontent/oracle_test.go`, replayed by
//! `tests/http_contract.rs::serve_content_rows_match_go`. Three cells per answer — the status, the whole
//! encoded header map, the bytes sent — over six cells of input: 51 file names × 25 bodies, 10 method
//! spellings, 51 `Range` values in the sweep alone, both ETag flavours, the four precondition headers in and
//! out of the safe-method gate, and caller-set response headers in non-canonical case.
//! `tests/http_date.csv` (195 rows) is the same run's
//! other half, and it pins `eyves-core`'s `clock` formatter rather than anything here.
//!
//! Two independent runs of the harness are byte-identical (RT-50), and forty defects were injected into this
//! file to prove the corpus can fail: every one is now killed by a row rather than by a unit test. That was
//! not the first result. The first pass left five survivors, and each was a hole in the *fixture*, so each was
//! closed by new probes in the harness and a re-record rather than by a Rust test:
//!
//! * `set_last_modified` and the `Accept-Ranges` `Set` written as `Add`s. Both survive a corpus whose response
//!   headers always start empty — doubling a value needs a caller-set value to double.
//! * a range candidate that is no longer trimmed. `bytes= 0-1` cannot see it, because the number trim still
//!   runs; only a *whitespace-only* candidate (`bytes=0-1, `) differs, and it differs by status.
//! * `--5` read as a suffix length. `bytes=--` and `bytes=-5` both still fail for other reasons; `bytes=--0`
//!   is the one spelling whose refusal rests on the leading-dash test alone.
//! * `http_error` leaving a stale `Content-Length`. Invisible unless a probe sets one, and only on the three
//!   paths that write an error.
//!
//! The record lives in `tools/oracles/README.md`, including the 40 `Content-Type` cells the MIME mask moves on
//! this host, which is the same sweep's other lesson: a corpus whose answers depend on the machine is not a
//! corpus.

use eyves_core::clock;
use eyves_core::gofilepath::ext;
use eyves_core::gomime::type_by_extension;
use eyves_core::gosniff::{detect_content_type, SNIFF_LEN};
use eyves_core::gotextproto::{Header, trim_string};
use eyves_core::gostr::parse_int;

/// `http.defaultMaxContentRanges`. Above it, `parseRange` ignores the header instead of failing it.
pub const DEFAULT_MAX_CONTENT_RANGES: usize = 200;

/// Go's zero `time.Time` — year 1, not the epoch — in the microsecond form **A-6** uses. The corpus stores
/// it as an ordinary integer, so the two predicates below are the only thing that knows about it.
pub const GO_ZERO_TIME_US: i64 = -62_135_596_800_000_000;

/// `net/http.isZeroTime`: either the zero time or the Unix epoch means "we were not given a modtime".
pub fn is_zero_time(us: i64) -> bool {
    us == GO_ZERO_TIME_US || us == 0
}

/// `time.Time.IsZero`, which the epoch is *not*. `checkIfRange` tests this one.
pub fn instant_is_zero(us: i64) -> bool {
    us == GO_ZERO_TIME_US
}

/// One selected byte range, in Go's `httpRange` form. `length` rather than an inclusive end, because that
/// is what both `contentRange` and the copy loop want.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteRange {
    pub start: i64,
    pub length: i64,
}

impl ByteRange {
    /// `httpRange.contentRange`, the single-range `Content-Range` value and each part's own.
    pub fn content_range(&self, size: i64) -> String {
        format!("bytes {}-{}/{size}", self.start, self.start + self.length - 1)
    }
}

/// What `parseRange` made of a Range header. Go returns `(nil, nil)` in two different situations — no
/// header, and a header it refused to process — and the caller cannot tell them apart because both mean
/// "serve the whole thing", so neither is an error here either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selected {
    /// No header, or one with more candidates than [`DEFAULT_MAX_CONTENT_RANGES`].
    Ignored,
    /// The header is bad but *selects* nothing: a 416 whose body is `text`.
    Invalid(&'static str),
    /// Every candidate started past the end of the body. A 416 preceded by `Content-Range: bytes */size`,
    /// unless the body is empty, in which case Go drops the header and answers 200.
    NoOverlap,
    Selected(Vec<ByteRange>),
}

/// `net/http.parseRange`, RFC 7233's `byte-ranges-specifier`.
///
/// The two `TrimString` passes (around each candidate, then around each of its two numbers) are what make
/// `bytes= 0 - 1 ` legal and `bytes=0 -x` not, and the suffix arm (`bytes=-50`) is the only place where a
/// number is measured *backwards* from `size` and clamped to it.
pub fn parse_range(header: &str, size: i64) -> Selected {
    if header.is_empty() {
        return Selected::Ignored;
    }
    let Some(rest) = header.strip_prefix("bytes=") else {
        return Selected::Invalid("invalid range");
    };
    // Go counts commas in the whole tail before parsing any of it, so a header of 300 empty candidates is
    // refused too.
    if rest.matches(',').count() + 1 > DEFAULT_MAX_CONTENT_RANGES {
        return Selected::Ignored;
    }
    let mut ranges: Vec<ByteRange> = Vec::new();
    let mut no_overlap = false;
    for candidate in rest.split(',') {
        let candidate = trim_string(candidate);
        if candidate.is_empty() {
            continue;
        }
        let Some((first, second)) = candidate.split_once('-') else {
            return Selected::Invalid("invalid range");
        };
        let (start, end) = (trim_string(first), trim_string(second));
        let mut ra = ByteRange { start: 0, length: 0 };
        if start.is_empty() {
            // A suffix range: `end` is a length counted from the back, and RFC 7233 makes it non-negative,
            // which is why `-` and `--5` are errors rather than `-0`.
            if end.is_empty() || end.starts_with('-') {
                return Selected::Invalid("invalid range");
            }
            let (n, err) = parse_int(end);
            if err.is_some() || n < 0 {
                return Selected::Invalid("invalid range");
            }
            let n = n.min(size);
            ra.start = size - n;
            ra.length = size - ra.start;
        } else {
            let (n, err) = parse_int(start);
            if err.is_some() || n < 0 {
                return Selected::Invalid("invalid range");
            }
            if n >= size {
                // Past the end: not an error on its own, but a candidate that contributes nothing.
                no_overlap = true;
                continue;
            }
            ra.start = n;
            if end.is_empty() {
                ra.length = size - ra.start;
            } else {
                let (n, err) = parse_int(end);
                if err.is_some() || ra.start > n {
                    return Selected::Invalid("invalid range");
                }
                let n = if n >= size { size - 1 } else { n };
                ra.length = n - ra.start + 1;
            }
        }
        ranges.push(ra);
    }
    if no_overlap && ranges.is_empty() {
        return Selected::NoOverlap;
    }
    Selected::Selected(ranges)
}

/// `serveContent`'s answer: the status, the header map at the moment `WriteHeader` ran, and the bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Served {
    pub status: u16,
    pub headers: Header,
    pub body: Vec<u8>,
}

/// The `http.ResponseWriter` this port writes into.
///
/// `httptest.ResponseRecorder` semantics, which is what the corpus was recorded against: the first
/// `write_header` wins and the rest are ignored, and the body is a plain buffer. Go's recorder also defaults
/// the status to 200 when a handler writes a body without a status; every path through `serve_content` sets
/// one first, so the default lives here only as the [`Recorder::finish`] fallback.
#[derive(Debug)]
struct Recorder {
    headers: Header,
    status: Option<u16>,
    body: Vec<u8>,
}

impl Recorder {
    fn write_header(&mut self, code: u16) {
        if self.status.is_none() {
            self.status = Some(code);
        }
    }

    /// `fmt.Fprintln(w, error)` from `http.Error`: the text, and one `\n`.
    fn write_line(&mut self, text: &str) {
        self.body.extend_from_slice(text.as_bytes());
        self.body.push(b'\n');
    }

    fn finish(self) -> Served {
        Served { status: self.status.unwrap_or(200), headers: self.headers, body: self.body }
    }
}

/// `net/http.serveError`, the error path `ServeContent`/`ServeFile` share.
///
/// The four headers a caller may have set for a *successful* response are removed first, because they would
/// otherwise describe content that is not coming. `Content-Range` is not among them, which is why a 416 from
/// a non-overlapping range still carries `bytes */size`.
///
/// Both error writers take the recorder by value rather than by `&mut`: a `Recorder` owns the response, and
/// the only thing a caller does with the result of an error is return it, so the borrow checker is made to
/// say so instead of a `&mut` letting a caller keep writing to a response that has already been sent.
fn serve_error(mut w: Recorder, text: &str, code: u16) -> Served {
    for key in ["Cache-Control", "Content-Encoding", "Etag", "Last-Modified"] {
        if w.headers.has(key) {
            w.headers.del(key);
        }
    }
    http_error(w, text, code)
}

/// `net/http.Error`.
fn http_error(mut w: Recorder, text: &str, code: u16) -> Served {
    // Deleted rather than set to "": the Content-Length may describe some other content, and the body here
    // is the error text, whose length the writer will work out itself.
    w.headers.del("Content-Length");
    w.headers.set("Content-Type", "text/plain; charset=utf-8");
    w.headers.set("X-Content-Type-Options", "nosniff");
    w.write_header(code);
    w.write_line(text);
    w.finish()
}

/// `net/http.setLastModified`.
fn set_last_modified(w: &mut Recorder, modtime_us: i64) {
    if !is_zero_time(modtime_us) {
        let value = clock::format_http_date_us(modtime_us);
        w.headers.set("Last-Modified", &value);
    }
}

/// `net/http.writeNotModified`. RFC 7232 §4.1's "no representation metadata unless it guides a cache
/// update", which is why `Last-Modified` is deleted *only* when there is an `Etag` to update from.
fn write_not_modified(w: &mut Recorder) {
    let has_etag = w.headers.get("Etag") != "";
    w.headers.del("Content-Type");
    w.headers.del("Content-Length");
    w.headers.del("Content-Encoding");
    if has_etag {
        w.headers.del("Last-Modified");
    }
    w.write_header(304);
}

/// `net/http.condResult`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cond {
    None,
    True,
    False,
}

/// `net/http.scanETag`: the longest syntactically valid ETag at the front of `s`, and what is left after it.
///
/// The allowed-byte set excludes `"` itself (0x22) and everything below 0x21, so `"a b"` is a valid ETag and
/// `"a\x22b"`-with-a-quote-inside is not; `W/` may lead. Bytes at or above 0x80 are allowed on the strength
/// of the `c >= 0x80` arm, which is why this scans bytes and not `char`s.
fn scan_etag(s: &str) -> (&str, &str) {
    let s = trim_string(s);
    let offset = usize::from(s.starts_with("W/")) * 2;
    let body = &s[offset..];
    if body.len() < 2 || !body.starts_with('"') {
        return ("", "");
    }
    for (i, c) in body.as_bytes()[1..].iter().enumerate() {
        let i = i + 1;
        if *c == 0x21 || (0x23..=0x7e).contains(c) || *c >= 0x80 {
            continue;
        }
        if *c == b'"' {
            // `i` sits on an ASCII quote, so `offset + i + 1` is a character boundary.
            let end = offset + i + 1;
            return (&s[..end], &s[end..]);
        }
        return ("", "");
    }
    ("", "")
}

/// `net/http.etagStrongMatch`. Both arguments come out of [`scan_etag`], so `a[0] == '"'` is a check on the
/// *comparison*, not on the syntax: a weak `W/"x"` never strongly matches anything.
fn etag_strong_match(a: &str, b: &str) -> bool {
    a == b && !a.is_empty() && a.starts_with('"')
}

/// `net/http.etagWeakMatch`.
fn etag_weak_match(a: &str, b: &str) -> bool {
    a.strip_prefix("W/").unwrap_or(a) == b.strip_prefix("W/").unwrap_or(b)
}

fn method_may_use_if_modified(method: &str) -> bool {
    method == "GET" || method == "HEAD"
}

/// `net/http.checkIfMatch`. Note it compares against the *response's* `Etag`, which is why a caller that set
/// one in `pre` can be 412'd by an `If-Match` that does not list it.
fn check_if_match(w: &Recorder, request: &Header) -> Cond {
    let mut rest = request.get("If-Match");
    if rest.is_empty() {
        return Cond::None;
    }
    let stored = w.headers.get("Etag").to_string();
    loop {
        rest = trim_string(rest);
        if rest.is_empty() {
            break;
        }
        if let Some(next) = rest.strip_prefix(',') {
            rest = next;
            continue;
        }
        if rest.starts_with('*') {
            return Cond::True;
        }
        let (etag, remain) = scan_etag(rest);
        if etag.is_empty() {
            break;
        }
        if etag_strong_match(etag, &stored) {
            return Cond::True;
        }
        rest = remain;
    }
    Cond::False
}

/// `net/http.checkIfUnmodifiedSince`.
fn check_if_unmodified_since(request: &Header, modtime_us: i64) -> Cond {
    let value = request.get("If-Unmodified-Since");
    if value.is_empty() || is_zero_time(modtime_us) {
        return Cond::None;
    }
    let Some(parsed) = clock::parse_http_date(value) else {
        return Cond::None;
    };
    if parsed.cmp_truncated_modtime(modtime_us).is_le() {
        Cond::True
    } else {
        Cond::False
    }
}

/// `net/http.checkIfNoneMatch`, the one precondition whose `False` can mean 304.
fn check_if_none_match(w: &Recorder, request: &Header) -> Cond {
    let mut rest = request.get("If-None-Match");
    if rest.is_empty() {
        return Cond::None;
    }
    let stored = w.headers.get("Etag").to_string();
    loop {
        rest = trim_string(rest);
        if rest.is_empty() {
            break;
        }
        if let Some(next) = rest.strip_prefix(',') {
            rest = next;
            continue;
        }
        if rest.starts_with('*') {
            return Cond::False;
        }
        let (etag, remain) = scan_etag(rest);
        if etag.is_empty() {
            break;
        }
        if etag_weak_match(etag, &stored) {
            return Cond::False;
        }
        rest = remain;
    }
    Cond::True
}

/// `net/http.checkIfModifiedSince`.
fn check_if_modified_since(method: &str, request: &Header, modtime_us: i64) -> Cond {
    if !method_may_use_if_modified(method) {
        return Cond::None;
    }
    let value = request.get("If-Modified-Since");
    if value.is_empty() || is_zero_time(modtime_us) {
        return Cond::None;
    }
    let Some(parsed) = clock::parse_http_date(value) else {
        return Cond::None;
    };
    // Inverted against `If-Unmodified-Since`, and deliberately: the truncated modtime being *at or before*
    // the client's date means nothing has changed since, which is a 304.
    if parsed.cmp_truncated_modtime(modtime_us).is_le() {
        Cond::False
    } else {
        Cond::True
    }
}

/// `net/http.checkIfRange`, which decides whether a `Range` header may be honoured at all.
///
/// An `If-Range` value is either an ETag — matched *strongly*, unlike `If-None-Match` — or a date, and the
/// date comparison is a whole-second equality rather than an ordering. A modtime that is merely the epoch
/// still counts as a date here ([`instant_is_zero`]), so `If-Range: <epoch date>` can match.
fn check_if_range(w: &Recorder, method: &str, request: &Header, modtime_us: i64) -> Cond {
    if !method_may_use_if_modified(method) {
        return Cond::None;
    }
    let value = request.get("If-Range");
    if value.is_empty() {
        return Cond::None;
    }
    let (etag, _) = scan_etag(value);
    if !etag.is_empty() {
        let stored = w.headers.get("Etag").to_string();
        return if etag_strong_match(&etag, &stored) { Cond::True } else { Cond::False };
    }
    if instant_is_zero(modtime_us) {
        return Cond::False;
    }
    match clock::parse_http_date(value) {
        Some(t) if t.same_second_as_us(modtime_us) => Cond::True,
        _ => Cond::False,
    }
}

/// `net/http.checkPreconditions`. Returns whether the response is already finished, and the `Range` header
/// to honour if it is not.
fn check_preconditions(
    w: &mut Recorder,
    method: &str,
    request: &Header,
    modtime_us: i64,
) -> (bool, String) {
    let mut ch = check_if_match(w, request);
    if ch == Cond::None {
        ch = check_if_unmodified_since(request, modtime_us);
    }
    if ch == Cond::False {
        w.write_header(412);
        return (true, String::new());
    }
    match check_if_none_match(w, request) {
        Cond::False => {
            if method_may_use_if_modified(method) {
                write_not_modified(w);
            } else {
                w.write_header(412);
            }
            return (true, String::new());
        }
        Cond::None if check_if_modified_since(method, request, modtime_us) == Cond::False => {
            write_not_modified(w);
            return (true, String::new());
        }
        _ => {}
    }
    let mut range_header = request.get("Range").to_string();
    if !range_header.is_empty()
        && check_if_range(w, method, request, modtime_us) == Cond::False
    {
        range_header.clear();
    }
    (false, range_header)
}

/// `multipart.Writer.CreatePart`'s framing for one part: the boundary line, the part's headers with their
/// keys sorted, and the blank line that ends the header block.
fn write_part_prefix(out: &mut Vec<u8>, boundary: &str, first: bool, part: &Header) {
    out.extend_from_slice(if first { b"--" } else { b"\r\n--" });
    out.extend_from_slice(boundary.as_bytes());
    out.extend_from_slice(b"\r\n");
    for (key, values) in part.iter() {
        for value in values {
            out.extend_from_slice(format!("{key}: {value}\r\n").as_bytes());
        }
    }
    out.extend_from_slice(b"\r\n");
}

/// `multipart.Writer.Close`.
fn write_part_suffix(out: &mut Vec<u8>, boundary: &str) {
    out.extend_from_slice(b"\r\n--");
    out.extend_from_slice(boundary.as_bytes());
    out.extend_from_slice(b"--\r\n");
}

/// `httpRange.mimeHeader`: exactly two entries, both already canonical spellings.
fn part_header(ra: &ByteRange, ctype: &str, size: i64) -> Header {
    let mut h = Header::new();
    h.set("Content-Range", &ra.content_range(size));
    h.set("Content-Type", ctype);
    h
}

/// `sumRangesSize`.
fn sum_ranges_size(ranges: &[ByteRange]) -> i64 {
    ranges.iter().map(|ra| ra.length).sum()
}

/// Go's `net/http.ServeContent`, as a function from an input to a response.
///
/// * `name` — only its extension matters ([`ext`]); it is never a path.
/// * `modtime_us` — microseconds since the Unix epoch. [`GO_ZERO_TIME_US`] means "no modtime at all", and
///   plain `0` means the same to everything except `check_if_range`.
/// * `request` — the incoming headers. Only `Range`, `If-Match`, `If-None-Match`, `If-Modified-Since`,
///   `If-Unmodified-Since` and `If-Range` are read, and only the method is read besides.
/// * `headers` — what the caller had already put on the `ResponseWriter`. It is taken over, not merged, so
///   the caller's `Content-Type`, `Etag` and `Content-Encoding` decide the run.
/// * `content` — the body, positioned at the start as Go requires of the `io.ReadSeeker`.
/// * `boundary` — what Go's `multipart.NewWriter` draws from crypto/rand. The caller supplies it because a
///   decision function must be deterministic to be replayable, and its *length* is what the recorded
///   `Content-Length` depends on, so the replay passes the 60-character token the harness normalised the
///   random one to.
pub fn serve_content(
    method: &str,
    name: &str,
    modtime_us: i64,
    request: &Header,
    headers: Header,
    content: &[u8],
    boundary: &str,
) -> Served {
    let mut w = Recorder { headers, status: None, body: Vec::new() };
    set_last_modified(&mut w, modtime_us);
    let (done, range_req) = check_preconditions(&mut w, method, request, modtime_us);
    if done {
        return w.finish();
    }

    let mut code = 200u16;
    // "If Content-Type isn't set, use the file's extension to find it, but if the Content-Type is unset
    // explicitly, do not sniff the type."
    let mut ctype = String::new();
    if !w.headers.has("Content-Type") {
        ctype = type_by_extension(ext(name).as_bytes()).to_string();
        if ctype.is_empty() {
            ctype = detect_content_type(&content[..content.len().min(SNIFF_LEN)]).to_string();
        }
        w.headers.set("Content-Type", &ctype);
    } else if let Some(first) = w.headers.values("Content-Type").first() {
        ctype = first.clone();
    }

    let size = content.len() as i64;
    let mut send_size = size;
    let mut ranges: Vec<ByteRange> = Vec::new();
    match parse_range(&range_req, size) {
        Selected::Ignored => {}
        Selected::Selected(v) => ranges = v,
        Selected::NoOverlap if size != 0 => {
            w.headers.set("Content-Range", &format!("bytes */{size}"));
            return serve_error(w, "invalid range: failed to overlap", 416);
        }
        // An empty body has nothing to overlap, and clients that attach a Range header to every request
        // should not get a 416 for it, so the header is dropped and the answer is a plain 200.
        Selected::NoOverlap => {}
        Selected::Invalid(text) => return serve_error(w, text, 416),
    }

    if sum_ranges_size(&ranges) > size {
        ranges.clear();
    }

    // The bytes `io.CopyN` will write, in the order Go's three cases produce them.
    let mut send_content: Vec<u8> = Vec::new();
    match ranges.len() {
        1 => {
            let ra = ranges[0];
            send_content
                .extend_from_slice(&content[ra.start as usize..(ra.start + ra.length) as usize]);
            send_size = ra.length;
            code = 206;
            let value = ra.content_range(size);
            w.headers.set("Content-Range", &value);
        }
        n if n > 1 => {
            let mut out = Vec::new();
            for (i, ra) in ranges.iter().enumerate() {
                write_part_prefix(&mut out, boundary, i == 0, &part_header(ra, &ctype, size));
                out.extend_from_slice(
                    &content[ra.start as usize..(ra.start + ra.length) as usize],
                );
            }
            write_part_suffix(&mut out, boundary);
            send_size = out.len() as i64;
            code = 206;
            let value = format!("multipart/byteranges; boundary={boundary}");
            w.headers.set("Content-Type", &value);
            send_content = out;
        }
        _ => send_content.extend_from_slice(content),
    }

    w.headers.set("Accept-Ranges", "bytes");
    // Content-Length is skipped when the caller declared a Content-Encoding, because the common (if wrong)
    // middleware pattern is to compress what `serveContent` writes; a range response always carries it.
    if !ranges.is_empty() || w.headers.get("Content-Encoding").is_empty() {
        w.headers.set("Content-Length", &send_size.to_string());
    }
    w.write_header(code);
    if method != "HEAD" {
        w.body.extend_from_slice(&send_content);
    }
    w.finish()
}
