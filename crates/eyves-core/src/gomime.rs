// SPDX-License-Identifier: Apache-2.0
//
// RS-07f: `mime.TypeByExtension`, ported from the Go standard library.
//
// Provenance: EyvesCloud v3.6.37+db49fdb `backend/go.mod:3` pins `go 1.26.11`, and the panel reaches this
// function through `internal/server/server.go:612` (`http.FileServer(webFS)`) →
// `net/http.serveContent` (`fs.go:289`), which asks `mime.TypeByExtension(filepath.Ext(name))` for
// every file it serves out of the embedded web tree. Ported from `src/mime/type.go:164-195`
// (`TypeByExtension`), `:64-129` (`builtinTypesLower`), `:135-142` (`initMime`) and
// `:241-268` (`setExtensionType`), plus the loaders in `src/mime/type_unix.go:34-116`
// (Apache-2.0, The Go Authors). See NOTICE.

//! The one question this answers: given the extension of a file inside `web/`, what `Content-Type`
//! header does Go put on it?
//!
//! [`type_by_extension`] returns Go's answer for the **built-in table only**, and the corpus
//! (`tests/mime_type.csv`, replayed by `tests/stdlib_corpus.rs`) records three answers per extension
//! so the boundary is measured rather than asserted: the built-in table, the table as
//! `/etc/mime.types` leaves it, and the table as `/usr/share/mime/globs2` leaves it.
//!
//! # Why the two-arm lookup collapses to one
//!
//! Go looks the extension up case-sensitively first, then again with its ASCII bytes lower-cased
//! (`type.go:167-194`). Two facts make that structure invisible for the built-in table, and both are
//! asserted by `gomime_table_holds_the_invariants_the_lookup_relies_on` rather than assumed:
//! `initMime` seeds *both* maps from `builtinTypesLower` (`type.go:139`), so every key is already
//! lowercase, and every key is ASCII. So `.PNG` misses the first arm and hits the second, `.png` hits
//! the first, and one lower-cased lookup answers both the same way. It follows that a byte >= 0x80 can
//! only miss — which is why this port takes `&[u8]` and returns `""` for it instead of simulating
//! `strings.ToLower`'s Unicode folding. Go's slow path folds `.İ` to `i` + U+0307 and still misses; so
//! does this, and two of the 228 corpus rows are not valid UTF-8 at all, which a `&str` argument could
//! not have probed.
//!
//! # What is *not* ported, and what it would cost to pretend otherwise
//!
//! * **The system tables.** `initMime` calls `osInitMime` after seeding the built-ins
//!   (`type.go:140`, `type_unix.go:105-116`), so on a real host the answer is
//!   built-ins + `globs2` (first readable file wins, additions only) or built-ins + `mime.types`
//!   (all four candidate files, **and these override**). The asymmetry is in the two loaders, not in
//!   the merge: `loadMimeGlobsFile` skips an extension it has already seen
//!   (`type_unix.go:66-72`) while `loadMimeFile` calls `setExtensionType` with no such check
//!   (`type_unix.go:96`). Measured here: 31 extensions added by `globs2` and 0 changed, 24 added by
//!   `/etc/mime.types` and **12 rewritten** — `.wav` to `audio/x-wav`, `.xml` to `application/xml`,
//!   `.webm` to `video/webm`. A port that read those files would make a Content-Type depend on which
//!   packages the deployment host happens to have installed; this one does not, and the corpus columns are
//!   the evidence that the difference is real rather than hypothetical.
//! * **The table's dependence on the toolchain.** `builtinTypesLower` is source, not spec:
//!   go1.25.0 ships 16 entries and go1.26.11 ships 64, and 107 of the 228 corpus rows change when the
//!   same masked binary is rebuilt with the older Go. The 64 below are go1.26.11's because
//!   `backend/go.mod:3` names it.
//! * **`AddExtensionType`.** It mutates the same two maps at runtime (`type.go:233-239`), and the
//!   panel never calls it: `grep -rn --include='*.go' -e '"mime"' -e 'mime\.' backend` over v3.6.37+db49fdb
//!   returns nothing at all, tests included, so `net/http` is the package's only caller here.
//!   Porting a mutable global for a call site that does not exist would be inventing state.
//! * **The sniff fallback.** `serveContent` consults the extension *first* and only reads 512 bytes
//!   through `DetectContentType` when the extension answers nothing (`fs.go:288-301`) — so `.woff2`
//!   becomes `application/octet-stream` and a `.txt` whose magic is `%PDF-` stays `text/plain`, and the
//!   `Content-Type` a browser sees is a two-function decision. `DetectContentType` is its own card;
//!   until then no caller may compose the two and call the result upstream's behaviour.

/// `builtinTypesLower`, sorted so [`type_by_extension`] can binary-search it (Go's `sync.Map` lookup
/// is O(1) and unordered, which is not observable through this function).
///
/// Written from `src/mime/type.go:64-129` of the go1.26.11 toolchain and replayed against the
/// `builtin` column of `tests/mime_type.csv`, which `mime_rows_match_go` compares row for row.
pub const BUILTIN_TABLE: &[(&str, &str)] = &[
    (".ai", "application/postscript"),
    (".apk", "application/vnd.android.package-archive"),
    (".apng", "image/apng"),
    (".avif", "image/avif"),
    (".bin", "application/octet-stream"),
    (".bmp", "image/bmp"),
    (".com", "application/octet-stream"),
    (".css", "text/css; charset=utf-8"),
    (".csv", "text/csv; charset=utf-8"),
    (".doc", "application/msword"),
    (".docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    (".ehtml", "text/html; charset=utf-8"),
    (".eml", "message/rfc822"),
    (".eps", "application/postscript"),
    (".exe", "application/octet-stream"),
    (".flac", "audio/flac"),
    (".gif", "image/gif"),
    (".gz", "application/gzip"),
    (".htm", "text/html; charset=utf-8"),
    (".html", "text/html; charset=utf-8"),
    (".ico", "image/vnd.microsoft.icon"),
    (".ics", "text/calendar; charset=utf-8"),
    (".jfif", "image/jpeg"),
    (".jpeg", "image/jpeg"),
    (".jpg", "image/jpeg"),
    (".js", "text/javascript; charset=utf-8"),
    (".json", "application/json"),
    (".m4a", "audio/mp4"),
    (".mjs", "text/javascript; charset=utf-8"),
    (".mp3", "audio/mpeg"),
    (".mp4", "video/mp4"),
    (".oga", "audio/ogg"),
    (".ogg", "audio/ogg"),
    (".ogv", "video/ogg"),
    (".opus", "audio/ogg"),
    (".pdf", "application/pdf"),
    (".pjp", "image/jpeg"),
    (".pjpeg", "image/jpeg"),
    (".png", "image/png"),
    (".ppt", "application/vnd.ms-powerpoint"),
    (".pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation"),
    (".ps", "application/postscript"),
    (".rdf", "application/rdf+xml"),
    (".rtf", "application/rtf"),
    (".shtml", "text/html; charset=utf-8"),
    (".svg", "image/svg+xml"),
    (".text", "text/plain; charset=utf-8"),
    (".tif", "image/tiff"),
    (".tiff", "image/tiff"),
    (".txt", "text/plain; charset=utf-8"),
    (".vtt", "text/vtt; charset=utf-8"),
    (".wasm", "application/wasm"),
    (".wav", "audio/wav"),
    (".webm", "audio/webm"),
    (".webp", "image/webp"),
    (".xbl", "text/xml; charset=utf-8"),
    (".xbm", "image/x-xbitmap"),
    (".xht", "application/xhtml+xml"),
    (".xhtml", "application/xhtml+xml"),
    (".xls", "application/vnd.ms-excel"),
    (".xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    (".xml", "text/xml; charset=utf-8"),
    (".xsl", "text/xml; charset=utf-8"),
    (".zip", "application/zip"),
];

/// `mime.TypeByExtension`: the MIME type Go associates with a file extension, or `""`.
///
/// `ext` is the extension, dot included, as `gofilepath::ext` returns it — Go's argument is a
/// `string`, which is a byte sequence, so this one is too. The empty `&'static str` stands for Go's
/// empty string exactly as [`crate::gofilepath::ext`] does, because the caller's test is `if ctype == ""`
/// (`fs.go:290`) and not "was there an entry".
pub fn type_by_extension(ext: &[u8]) -> &'static str {
    if !ext.is_ascii() {
        // Go folds with `strings.ToLower` and looks again (`type.go:180-185`). Every key is ASCII, so the
        // fold cannot produce one: answering the miss without folding is the same function over the whole
        // domain Go accepts, including the two corpus rows that are not valid UTF-8. That is also why no
        // row can falsify this branch - deleting the guard leaves all 228 rows green, checked deliberately
        // on 2026-12-25. It stays because it is the reason a `&[u8]` argument and an ASCII-only table are
        // enough, not because it changes an answer.
        return "";
    }
    if ext.iter().any(u8::is_ascii_uppercase) {
        // Go keeps a 10-byte stack buffer to avoid this allocation for short extensions
        // (`type.go:173-191`). Skipping that optimisation changes no answer, and this function is
        // called once per static file, not once per byte.
        return lookup(&ext.to_ascii_lowercase());
    }
    lookup(ext)
}

/// The lookup both arms of Go's function reduce to.
fn lookup(key: &[u8]) -> &'static str {
    match BUILTIN_TABLE.binary_search_by(|(ext, _)| ext.as_bytes().cmp(key)) {
        Ok(i) => BUILTIN_TABLE[i].1,
        Err(_) => "",
    }
}
