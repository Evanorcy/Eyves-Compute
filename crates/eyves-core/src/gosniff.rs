// SPDX-License-Identifier: Apache-2.0
//
// RS-07g: `net/http.DetectContentType`, ported from the Go standard library.
//
// Provenance: EyvesCloud v3.6.37+db49fdb `backend/go.mod:3` pins `go 1.26.11`, and the panel reaches this
// function through `internal/server/server.go:612` (`http.FileServer(webFS)`) →
// `net/http.serveContent` (`fs.go:274`), which asks `mime.TypeByExtension` first (`fs.go:288`) and,
// when that answers nothing, reads the first `sniffLen` bytes of the file and calls
// `DetectContentType` on them (`fs.go:293`). Ported from `src/net/http/sniff.go`: `sniffLen` (:13),
// `DetectContentType` (:21-37), `isWS` (:42), `isTT` (:52), `sniffSignatures` (:66-190),
// `exactSig.match` (:197), `maskedSig.match` (:210), `htmlSig.match` (:235), `mp4Sig.match` (:258),
// `textSig.match` (:288) (BSD-3-Clause / Apache-2.0, The Go Authors; the table itself is
// https://mimesniff.spec.whatwg.org/ section 6). See NOTICE.

//! The one question this answers: given the leading bytes of a response body, what `Content-Type`
//! does Go put on it?
//!
//! [`detect_content_type`] never fails. It returns one of 32 strings, and "I do not know" is one of
//! them: `application/octet-stream` is a written answer, not an absence of one. The corpus
//! (`tests/sniff.csv`, replayed by `tests/stdlib_corpus.rs`) holds 2,768 byte strings and all 32
//! answers, so every rule in the table is exercised by real Go output rather than by a reading of it.
//!
//! # The three things that make this more than a list of magic numbers
//!
//! * **The table is ordered, and the order is load-bearing.** `sniffSignatures` is scanned front to
//!   back and the first match wins (`sniff.go:31-34`). Two entries make that observable. The EOT rule
//!   (`sniff.go:161-168`) has a 34-byte *wildcard* prefix, so it swallows every 36-byte body whose
//!   bytes 34..36 are `LP` — including one that also starts `\x00\x01\x00\x00`, whose own `font/ttf`
//!   rule sits below it — while `video/webm` (:159) and `image/x-icon` (:95) sit above it and keep
//!   their own bodies. And `textSig` is last, commented "should be last" (:189), because it accepts
//!   anything whose bytes avoid twelve control values; moving it earlier turns almost every miss into
//!   `text/plain`. 23 rows are decided by one entry beating a *later* entry that also matches — 20
//!   where EOT wins a body carrying a font or archive signature in its first four bytes, and 3 where
//!   `video/mp4` wins a body whose tail satisfies EOT — so a sorted table goes red rather than
//!   quietly shipping a different type for an .eot file.
//! * **Leading whitespace is handled three different ways by three different entries.** `htmlSig`
//!   always resumes at `firstNonWS` (:236), `maskedSig` only when `skipWS` is set (:211) — the
//!   `<?xml` entry is the only one that sets it (:83) — and `exactSig` ignores `firstNonWS` entirely
//!   (:198), so `" %PDF-"` is *not* a PDF. 756 rows begin with a whitespace byte (170 of them answered
//!   `text/html`, 60 `text/xml`), and 9 of them flip type outright if the third rule is broken. A port
//!   that normalises leading whitespace once, up front, is wrong in both directions at once.
//! * **The window is 512 bytes and nothing more.** `DetectContentType` truncates *before* computing
//!   `firstNonWS` (:22-28), so a body of 600 spaces followed by `<HTML>` has `firstNonWS == 512 ==
//!   len(data)` and answers `text/plain; charset=utf-8`, not `text/html`. 222 rows are longer than the
//!   window so that boundary is measured from both sides.
//!
//! # What is *not* ported
//!
//! Go's `mime` package reads `/etc/mime.types` before its built-in table on some platforms (RS-07f
//! records what that costs this port), and `serveContent` consults the extension before it consults
//! this module. The three-step order — an already-set header, else the extension, else the sniff —
//! lives in the `serveContent` port, not here.

/// `sniffLen` (`sniff.go:13`): the number of leading bytes the algorithm is allowed to look at.
pub const SNIFF_LEN: usize = 512;

/// The fallback answer (`sniff.go:36`), returned when no signature matches.
pub const OCTET_STREAM: &str = "application/octet-stream";

/// One entry of `sniffSignatures` (`sniff.go:66`).
///
/// Go models the table as an interface with five implementations; the five variants below are those
/// implementations, kept distinct because they differ in the three ways the module doc names, and
/// collapsing them is exactly the loss the corpus catches. Go hard-codes the content type inside
/// `htmlSig`, `mp4Sig` and `textSig`; here it is a field on every entry so an entry and its answer
/// have one home rather than two.
#[derive(Debug, Clone, Copy)]
pub enum SniffSig {
    /// `htmlSig` (`sniff.go:233`): ASCII-case-insensitive prefix followed by a tag-terminating byte.
    Html {
        /// The pattern. Its ASCII letters are the bytes folded during the comparison.
        pat: &'static [u8],
        /// Always `text/html; charset=utf-8` upstream.
        ct: &'static str,
    },
    /// `maskedSig` (`sniff.go:205`): `(data[i] & mask[i]) == pat[i]` for every `i`.
    Masked {
        /// `mask` — a zero byte means "don't care".
        mask: &'static [u8],
        /// `pat` — must be the same length as `mask` or the entry never matches (:216).
        pat: &'static [u8],
        /// `skipWS` — resume at `firstNonWS` before matching (:211).
        skip_ws: bool,
        /// `ct`.
        ct: &'static str,
    },
    /// `exactSig` (`sniff.go:192`): a byte-for-byte prefix, ignoring leading whitespace.
    Exact {
        /// `sig`.
        sig: &'static [u8],
        /// `ct`.
        ct: &'static str,
    },
    /// `mp4Sig` (`sniff.go:245`): an ISO-BMFF box whose declared size is honoured, whose brand fields
    /// other than the major brand are scanned for `mp4`.
    Mp4 {
        /// Always `video/mp4` upstream.
        ct: &'static str,
    },
    /// `textSig` (`sniff.go:285`): anything without a rejected control byte. Last in the table.
    Text {
        /// Always `text/plain; charset=utf-8` upstream.
        ct: &'static str,
    },
}

impl SniffSig {
    /// The type this entry reports. Every entry has one; `""` never appears in [`SIGNATURES`], which
    /// `sniff_table_holds_the_invariants_the_scan_relies_on` asserts.
    pub const fn content_type(&self) -> &'static str {
        match self {
            SniffSig::Html { ct, .. }
            | SniffSig::Masked { ct, .. }
            | SniffSig::Exact { ct, .. }
            | SniffSig::Mp4 { ct }
            | SniffSig::Text { ct } => ct,
        }
    }

    /// The entry's answer for `data`, or `None` where Go's `match` returns `""`. `first_non_ws` is the
    /// index Go computes once (`sniff.go:26-28`) and hands to every `match`.
    pub fn matches(&self, data: &[u8], first_non_ws: usize) -> Option<&'static str> {
        match self {
            // htmlSig.match (`sniff.go:235`). The fold is driven by the *pattern* byte, so `<b`
            // matches the `<B` entry while `<!--` is compared byte-exactly.
            SniffSig::Html { pat, ct } => {
                let data = &data[first_non_ws..];
                if data.len() < pat.len() + 1 {
                    return None;
                }
                for (i, &b) in pat.iter().enumerate() {
                    let mut db = data[i];
                    if b.is_ascii_uppercase() {
                        db &= 0xDF;
                    }
                    if b != db {
                        return None;
                    }
                }
                if is_tt(data[pat.len()]) {
                    Some(ct)
                } else {
                    None
                }
            }
            // maskedSig.match (`sniff.go:210`).
            SniffSig::Masked { mask, pat, skip_ws, ct } => {
                let data = if *skip_ws { &data[first_non_ws..] } else { data };
                if pat.len() != mask.len() || data.len() < pat.len() {
                    return None;
                }
                for i in 0..pat.len() {
                    if data[i] & mask[i] != pat[i] {
                        return None;
                    }
                }
                Some(ct)
            }
            // exactSig.match (`sniff.go:197`) — bytes.HasPrefix, which never consults firstNonWS.
            SniffSig::Exact { sig, ct } => {
                if data.starts_with(sig) {
                    Some(ct)
                } else {
                    None
                }
            }
            // mp4Sig.match (`sniff.go:249`).
            SniffSig::Mp4 { ct } => {
                if data.len() < 12 {
                    return None;
                }
                let box_size = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
                if data.len() < box_size || box_size % 4 != 0 {
                    return None;
                }
                if &data[4..8] != b"ftyp" {
                    return None;
                }
                // Go's `data[st:st+3]` is in bounds because `st` and `box_size` are both multiples of
                // four and `box_size <= data.len()`: the largest `st` is `box_size - 4`, so `st + 3`
                // is at most `box_size - 1`.
                let mut st = 8usize;
                while st < box_size {
                    // `st == 12` is the major brand, which the spec says to ignore. Go `continue`s, so
                    // the field is not compared but the stride is kept.
                    if st != 12 && &data[st..st + 3] == b"mp4" {
                        return Some(ct);
                    }
                    st += 4;
                }
                None
            }
            // textSig.match (`sniff.go:288`). Note Go never validates UTF-8 here: `\xff` is text.
            SniffSig::Text { ct } => {
                for &b in &data[first_non_ws..] {
                    if b <= 0x08
                        || b == 0x0B
                        || (0x0E..=0x1A).contains(&b)
                        || (0x1C..=0x1F).contains(&b)
                    {
                        return None;
                    }
                }
                Some(ct)
            }
        }
    }
}

/// The EOT pattern: 34 NULL bytes then `LP` (`sniff.go:163`). A `const fn` rather than a literal
/// because 34 bytes of nothing is the sort of line a reader skips and a reviewer cannot check.
const fn eot_pattern() -> [u8; 36] {
    let mut out = [0u8; 36];
    out[34] = b'L';
    out[35] = b'P';
    out
}

/// The EOT mask (`sniff.go:165`): don't-care for the first 34 bytes, exact for the last two. The
/// comment in Go says "34 NULL bytes followed by \\xF\\xF", which is a typo for `LP`; the bytes here
/// are the ones Go compiles.
const fn eot_mask() -> [u8; 36] {
    let mut out = [0u8; 36];
    out[34] = 0xFF;
    out[35] = 0xFF;
    out
}

static EOT_PAT: [u8; 36] = eot_pattern();
static EOT_MASK: [u8; 36] = eot_mask();

const fn masked(
    mask: &'static [u8],
    pat: &'static [u8],
    skip_ws: bool,
    ct: &'static str,
) -> SniffSig {
    SniffSig::Masked { mask, pat, skip_ws, ct }
}

const fn exact(sig: &'static [u8], ct: &'static str) -> SniffSig {
    SniffSig::Exact { sig, ct }
}

const fn html(pat: &'static [u8]) -> SniffSig {
    SniffSig::Html { pat, ct: "text/html; charset=utf-8" }
}

const TEXT_CT: &str = "text/plain; charset=utf-8";
const XML_CT: &str = "text/xml; charset=utf-8";

/// `sniffSignatures` (`sniff.go:66-190`), in Go's order.
///
/// **Do not sort this, and do not merge the two `image/x-icon` or the two
/// `application/x-rar-compressed` entries.** The scan is first-match-wins, and the EOT wildcard's
/// overlap with the font and archive rules below it is pinned by corpus rows that only a table-order
/// mutation turns red.
pub const SIGNATURES: &[SniffSig] = &[
    html(b"<!DOCTYPE HTML"),
    html(b"<HTML"),
    html(b"<HEAD"),
    html(b"<SCRIPT"),
    html(b"<IFRAME"),
    html(b"<H1"),
    html(b"<DIV"),
    html(b"<FONT"),
    html(b"<TABLE"),
    html(b"<A"),
    html(b"<STYLE"),
    html(b"<TITLE"),
    html(b"<B"),
    html(b"<BODY"),
    html(b"<BR"),
    html(b"<P"),
    html(b"<!--"),
    masked(b"\xFF\xFF\xFF\xFF\xFF", b"<?xml", true, XML_CT),
    exact(b"%PDF-", "application/pdf"),
    exact(b"%!PS-Adobe-", "application/postscript"),
    // UTF BOMs.
    masked(b"\xFF\xFF\x00\x00", b"\xFE\xFF\x00\x00", false, "text/plain; charset=utf-16be"),
    masked(b"\xFF\xFF\x00\x00", b"\xFF\xFE\x00\x00", false, "text/plain; charset=utf-16le"),
    masked(b"\xFF\xFF\xFF\x00", b"\xEF\xBB\xBF\x00", false, TEXT_CT),
    // Image types.
    exact(b"\x00\x00\x01\x00", "image/x-icon"),
    exact(b"\x00\x00\x02\x00", "image/x-icon"),
    exact(b"BM", "image/bmp"),
    exact(b"GIF87a", "image/gif"),
    exact(b"GIF89a", "image/gif"),
    masked(
        b"\xFF\xFF\xFF\xFF\x00\x00\x00\x00\xFF\xFF\xFF\xFF\xFF\xFF",
        b"RIFF\x00\x00\x00\x00WEBPVP",
        false,
        "image/webp",
    ),
    exact(b"\x89PNG\x0D\x0A\x1A\x0A", "image/png"),
    exact(b"\xFF\xD8\xFF", "image/jpeg"),
    // Audio and video, in the order the spec prescribes (`sniff.go:126`).
    masked(
        b"\xFF\xFF\xFF\xFF\x00\x00\x00\x00\xFF\xFF\xFF\xFF",
        b"FORM\x00\x00\x00\x00AIFF",
        false,
        "audio/aiff",
    ),
    masked(b"\xFF\xFF\xFF", b"ID3", false, "audio/mpeg"),
    masked(b"\xFF\xFF\xFF\xFF\xFF", b"OggS\x00", false, "application/ogg"),
    masked(b"\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF", b"MThd\x00\x00\x00\x06", false, "audio/midi"),
    masked(
        b"\xFF\xFF\xFF\xFF\x00\x00\x00\x00\xFF\xFF\xFF\xFF",
        b"RIFF\x00\x00\x00\x00AVI ",
        false,
        "video/avi",
    ),
    masked(
        b"\xFF\xFF\xFF\xFF\x00\x00\x00\x00\xFF\xFF\xFF\xFF",
        b"RIFF\x00\x00\x00\x00WAVE",
        false,
        "audio/wave",
    ),
    SniffSig::Mp4 { ct: "video/mp4" },
    exact(b"\x1A\x45\xDF\xA3", "video/webm"),
    // Font types.
    masked(&EOT_MASK, &EOT_PAT, false, "application/vnd.ms-fontobject"),
    exact(b"\x00\x01\x00\x00", "font/ttf"),
    exact(b"OTTO", "font/otf"),
    exact(b"ttcf", "font/collection"),
    exact(b"wOFF", "font/woff"),
    exact(b"wOF2", "font/woff2"),
    // Archive types. RAR's signature is RAR Labs' and not the spec's (`sniff.go:180-185`).
    exact(b"\x1F\x8B\x08", "application/x-gzip"),
    exact(b"PK\x03\x04", "application/zip"),
    exact(b"Rar!\x1A\x07\x00", "application/x-rar-compressed"),
    exact(b"Rar!\x1A\x07\x01\x00", "application/x-rar-compressed"),
    exact(b"\x00\x61\x73\x6D", "application/wasm"),
    SniffSig::Text { ct: TEXT_CT }, // should be last
];

const _: () = assert!(SIGNATURES.len() == 51, "sniffSignatures has 51 entries in go1.26.11");

/// `isWS` (`sniff.go:42`): the five whitespace bytes of the mimesniff spec. This is *not* ASCII
/// whitespace — `0x0B` is absent from this set and rejected by `textSig`, while `0x0C` is present in
/// both, which is why a leading vertical tab makes a body octet-stream and a leading form feed does
/// not.
const fn is_ws(b: u8) -> bool {
    matches!(b, b'\t' | b'\n' | b'\x0c' | b'\r' | b' ')
}

/// `isTT` (`sniff.go:52`): the two bytes that terminate an HTML tag name.
const fn is_tt(b: u8) -> bool {
    matches!(b, b' ' | b'>')
}

/// `DetectContentType` (`sniff.go:21`): the type Go would put on a body that starts with `data`,
/// looking at no more than [`SNIFF_LEN`] bytes.
///
/// Always returns a non-empty type. The empty-input answer is `text/plain; charset=utf-8`, because
/// `textSig` scans the (empty) tail and finds nothing to reject — a fact worth stating because it is
/// the opposite of what a "detect the type of this buffer" API looks like it should do.
pub fn detect_content_type(data: &[u8]) -> &'static str {
    let data = if data.len() > SNIFF_LEN { &data[..SNIFF_LEN] } else { data };

    // Index of the first non-whitespace byte, over the *truncated* data.
    let mut first_non_ws = 0;
    while first_non_ws < data.len() && is_ws(data[first_non_ws]) {
        first_non_ws += 1;
    }

    for sig in SIGNATURES {
        if let Some(ct) = sig.matches(data, first_non_ws) {
            return ct;
        }
    }

    OCTET_STREAM // fallback
}
