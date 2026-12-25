package main

// RS-07h oracle: `net/http.ServeContent`, `http.ParseTime` and `http.TimeFormat`, called for real.
//
// SPDX-License-Identifier: Apache-2.0
//
// This is the generator for the two corpora replayed by
// crates/eyves-core/tests/stdlib_corpus.rs (`http_date_rows_match_go`) and
// crates/eyves-http/tests/http_contract.rs (`serve_content_rows_match_go`):
//
//	http_date.csv      crates/eyves-core/tests/   (the `time` half: format + the three HTTP layouts)
//	serve_content.csv  crates/eyves-http/tests/   (the `net/http` half: one ServeContent call per row)
//
// Like tools/oracles/sniff this needs no upstream tree — every symbol it touches is exported stdlib
// (`http.ServeContent`, `http.ParseTime`, `http.TimeFormat`, `httptest.NewRecorder`) — so it is one of
// the two generators on this host that survives the loss of `/tmp/eyves-impl` (RT-52).
//
// **`time.Local = time.UTC` is set below, and it is part of the fixture.** Go's `time.Parse` resolves an
// unknown zone abbreviation ("EST", "+05") by consulting `Local`, and falls back to offset 0 when the
// name is not in effect there. On a host whose zone is America/New_York the same header would therefore
// mean a different instant. The Rust port has no local zone, so UTC is the only reading it can be
// written against, and the harness forces it rather than trusting the machine. `TestForcedUTC` below
// re-asserts the consequence from the corpus's own probes, so a harness that silently picked up a real
// zone cannot pass.
//
// Run it twice into two directories and compare byte for byte (RT-50), then install one of the pairs.
// **The `unshare` is not decoration**: `serveContent` asks `mime.TypeByExtension`, which on unix consults
// the system MIME database before the built-in table answers (see `guardBuiltinMimeTable`), so a plain run
// on this host records `application/x-compressed-tar` for a `.tgz` where RS-07f's port — deliberately —
// records the sniffed fallback. The masking binds an empty file over each path Go would read:
//
//	cd tools/oracles/servecontent
//	for d in /tmp/rs07h.a /tmp/rs07h.b; do unshare -rm bash -c '
//	  for f in /usr/local/share/mime/globs2 /usr/share/mime/globs2 \
//	           /etc/mime.types /etc/apache2/mime.types /etc/apache/mime.types \
//	           /etc/httpd/conf/mime.types; do
//	    [ -f "$f" ] && mount --bind /dev/null "$f"; done
//	  cd /root/eyves-vm/tools/oracles/servecontent
//	  GOTOOLCHAIN=go1.26.11 GOPROXY=off EYVES_RS_OUT=$1 /usr/local/go/bin/go test . -count=1' _ $d; done
//	cmp /tmp/rs07h.a/http_date.csv      <checkout>/crates/eyves-core/tests/http_date.csv
//	cmp /tmp/rs07h.a/serve_content.csv  <checkout>/crates/eyves-http/tests/serve_content.csv
//
// To check that a committed corpus still holds every probe this file runs (it must not shrink) and
// that the toolchain still gives the same answers for the inputs it does hold, run the same masked
// command with `EYVES_RS_CHECK=<checkout>/crates/eyves-core/tests:<checkout>/crates/eyves-http/tests`
// instead of `EYVES_RS_OUT`.

import (
	"bytes"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"testing"
	"time"
)

// goZeroMicros is Go's zero `time.Time` (year 1, 00:00:00 UTC) in the microsecond integer form A-6
// uses. The corpus stores it as a plain integer rather than a sentinel so that the replaying test
// cannot quietly reinterpret it: `setLastModified` skips it via `isZeroTime`, and `checkIfRange`
// skips it via `IsZero`, and those two predicates differ by exactly one row (`modtime=0`).
const goZeroMicros = -62135596800_000_000

// rsEsc writes a cell the Rust unescape_cell decoder reads back byte-exactly: backslash, every control
// byte, every byte >= 0x80, and the CSV- and field-significant characters are escaped, so no cell ever
// needs quoting and no cell can be split by the `,` of a row or the `|` between header pairs.
func rsEsc(cell string) string {
	var b strings.Builder
	for i := 0; i < len(cell); i++ {
		c := cell[i]
		switch {
		case c == '\\':
			b.WriteString(`\\`)
		case c == ',':
			b.WriteString(`\x2c`)
		case c == '"':
			b.WriteString(`\x22`)
		case c == '|':
			b.WriteString(`\x7c`)
		case c == '\n':
			b.WriteString(`\n`)
		case c == '\r':
			b.WriteString(`\r`)
		case c == '\t':
			b.WriteString(`\t`)
		case c < 0x20 || c >= 0x80:
			fmt.Fprintf(&b, `\x%02x`, c)
		default:
			b.WriteByte(c)
		}
	}
	return b.String()
}

// encPairs renders request or caller-set response headers. Keys appear in the case the caller wrote
// (so the corpus also pins `textproto.CanonicalMIMEHeaderKey`, which `Header.Set` applies and which
// drops a key it cannot canonicalise), sorted so the row does not depend on map order.
func encPairs(h http.Header) string {
	keys := make([]string, 0, len(h))
	for k := range h {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	var out []string
	for _, raw := range keys {
		for _, v := range h[raw] {
			out = append(out, rsEsc(raw)+"="+rsEsc(v))
		}
	}
	return strings.Join(out, "|")
}

// ---- the date half -----------------------------------------------------------------------------

func dateRows() [][3]string {
	var rows [][3]string
	// Two hand-written lists this long will overlap somewhere, and a duplicated row is a row that
	// proves nothing new while inflating the count assertion.
	seen := map[string]bool{}
	add := func(row [3]string) {
		if key := row[0] + "\x00" + row[1]; !seen[key] {
			seen[key] = true
			rows = append(rows, row)
		}
	}
	addF := func(us int64) {
		add([3]string{"f", fmt.Sprint(us),
			rsEsc(time.UnixMicro(us).UTC().Format(http.TimeFormat))})
	}
	addP := func(s string) {
		t, err := http.ParseTime(s)
		answer := "err"
		if err == nil {
			answer = fmt.Sprintf("ok:%d:%d", t.Unix(), t.Nanosecond())
		}
		add([3]string{"p", rsEsc(s), answer})
	}

	// The formatting arm. Every one of these cells is what `setLastModified` writes, so the weekday
	// table, the zero padding and the appendInt overflow rule are all in scope. Sub-second values prove
	// the fraction is dropped rather than rounded; the negatives prove the pre-epoch civil arithmetic;
	// the extremes past year 9999 and before year 1 prove appendInt's sign-and-width rule, and
	// goZeroMicros is the row on which `IsZero` and `isZeroTime` disagree.
	for _, us := range []int64{
		0, 1, 999_999, 1_000_000, -1, -999_999, -1_000_000, -1_500_000, -2_000_000,
		1_735_689_600_000_000,          // 2025-01-01T00:00:00Z, a Wednesday
		1_234_567_890_000_000,          // 2009-02-13T23:31:30Z
		1_234_567_890_500_000,          // same second, half a second later
		1_234_567_889_999_999,          // same second, one microsecond earlier
		1_234_567_890_000_001,          // ... and one later
		951_783_845_000_000,            // 2000-02-28
		951_870_245_000_000,            // 2000-02-29 (leap year, divisible by 400)
		1_425_465_599_000_000,          // 2015-03-04T23:59:59Z, the leap-day boundary
		-62_135_596_800_000_000,        // Go's zero time, year 1
		-62_135_596_801_000_000,        // one second before it (Truncate flips direction)
		-63_113_904_000_000_000,        // year 0
		253_402_300_799_000_000,        // 9999-12-31T23:59:59Z
		253_402_300_800_000_000,        // 10000-01-01: five-digit year, no '+' sign
		253_402_300_800_000_001,        // ... and the second after
		9_223_372_036_854_775_807,      // i64 max: year 294247
		-9_223_372_036_854_775_807 - 1, // i64 min: year -290308, and UnixMicro's truncating divide
	} {
		addF(us)
	}

	// `Format` writes the year with `appendInt(b, year, 4)`, which pads the *digits* to four and puts
	// the sign outside them: year -1 is `-0001`, not the `-001` a Rust `{:-04}`-style pad produces, and
	// year -290308 keeps all six digits. Nothing else in the fixture reaches a negative four-digit year,
	// so these rows are the only thing that pins that rule, along with the weekday table's arithmetic
	// on day numbers below zero.
	for _, y := range []int{-100_000, -1_000, -999, -100, -1, 0, 1, 2, 9999, 10_000, 100_000} {
		addF(time.Date(y, time.June, 15, 12, 30, 45, 0, time.UTC).UnixMicro())
	}

	// The parsing arm. `http.ParseTime` tries TimeFormat, RFC850 and ANSIC in that order and reports
	// only the *last* failure, so an error cell here means all three rejected the value.
	canonical := "Mon, 02 Jan 2006 15:04:05 GMT"
	for _, s := range []string{
		canonical,
		// The weekday is checked for syntax and ignored otherwise, so a wrong one still parses.
		"Tue, 02 Jan 2006 15:04:05 GMT", "Sun, 02 Jan 2006 15:04:05 GMT",
		"Xxx, 02 Jan 2006 15:04:05 GMT", "Mo, 02 Jan 2006 15:04:05 GMT",
		"Monday, 02 Jan 2006 15:04:05 GMT", // a short-name slot matched by a long name
		// `match` folds ASCII case, and the "GMT" of TimeFormat is a *literal*, not a zone token.
		"mon, 02 jan 2006 15:04:05 gmt", "MON, 02 JAN 2006 15:04:05 GMT",
		"Mon, 02 Jan 2006 15:04:05 UTC", "Mon, 02 Jan 2006 15:04:05",
		"Mon, 02 Jan 2006 15:04:05 EST", "Mon, 02 Jan 2006 15:04:05 GMT ",
		" Mon, 02 Jan 2006 15:04:05 GMT", "Mon, 02 Jan 2006  15:04:05 GMT",
		// getnum accepts a one-digit number when the layout does not pin the width.
		"Mon, 2 Jan 2006 15:04:05 GMT", "Mon, 02 Jan 2006 1:04:05 GMT",
		"Mon, 02 Jan 2006 15:4:05 GMT", "Mon, 02 Jan 2006 15:04:5 GMT",
		// The stdSecond arm reaches the "fractional second but no fractional second in the format"
		// special case, so a fraction is accepted and keeps full nanosecond precision.
		"Mon, 02 Jan 2006 15:04:05.5 GMT", "Mon, 02 Jan 2006 15:04:05.250 GMT",
		"Mon, 02 Jan 2006 15:04:05.123456789 GMT", "Mon, 02 Jan 2006 15:04:05.123456789123 GMT",
		"Mon, 02 Jan 2006 15:04:05.0000000009 GMT", "Mon, 02 Jan 2006 15:04:05. GMT",
		"Mon, 02 Jan 2006 15:04:05,5 GMT", "Mon, 02 Jan 2006 15:04:05,500:00 GMT",
		// Range and calendar validation happen after the whole layout is consumed.
		"Mon, 02 Jan 2006 24:04:05 GMT", "Mon, 02 Jan 2006 15:60:05 GMT",
		"Mon, 02 Jan 2006 15:04:60 GMT", "Mon, 02 Jan 2006 15:04:61 GMT",
		"Mon, 32 Jan 2006 15:04:05 GMT", "Mon, 30 Feb 2006 15:04:05 GMT",
		"Fri, 29 Feb 2006 15:04:05 GMT", "Thu, 29 Feb 2004 15:04:05 GMT",
		"Wed, 29 Feb 2000 15:04:05 GMT", "Mon, 00 Jan 2006 15:04:05 GMT",
		"Mon, 31 Nov 2006 15:04:05 GMT", "Mon, 01 Jan 0000 15:04:05 GMT",
		"Mon, 31 Dec 9999 23:59:59 GMT", "Mon, 31 Dec 10000 23:59:59 GMT",
		"Mon, 02 Jan 06 15:04:05 GMT", "Mon, 02 Jan 200 15:04:05 GMT",
		"Mon, 02 Jan +206 15:04:05 GMT", "Mon, 02 Xan 2006 15:04:05 GMT",
		"Mon, 02 January 2006 15:04:05 GMT", "Mon, 02 Jan 2006 15:04:05XGMT",
		"Mon,02 Jan 2006 15:04:05 GMT", "Mon, 02 Jan 2006 15:04:05GMT",
		"Mon, 02  2006 15:04:05 GMT", "", " ", "0", "garbage",
		"Mon, 02 Jan 2006 15:04:05 GMT\t", "Mon, 02 Jan 2006 15:04:05 GMT; pragma=no-cache",
		// RFC850: full weekday, dash separators, a two-digit year with the 69 pivot, and `MST` - the
		// one arm where the *value*'s zone text is a token rather than a literal.
		"Monday, 02-Jan-06 15:04:05 GMT", "Monday, 02-Jan-06 15:04:05 MST",
		"Monday, 02-Jan-06 15:04:05 UTC", "Monday, 02-Jan-06 15:04:05 EST",
		"Monday, 02-Jan-06 15:04:05 JST", "Monday, 02-Jan-06 15:04:05 +0500",
		"Monday, 02-Jan-06 15:04:05 -0500", "Monday, 02-Jan-06 15:04:05 +05",
		"Monday, 02-Jan-06 15:04:05 +050000", "Monday, 02-Jan-06 15:04:05 Z",
		"Monday, 02-Jan-06 15:04:05 ChST", "Monday, 02-Jan-06 15:04:05 WITA",
		"Monday, 02-Jan-06 15:04:05 EDTX", "Monday, 02-Jan-06 15:04:05 GMT+7",
		"Monday, 02-Jan-06 15:04:05 GMT-7", "Monday, 02-Jan-06 15:04:05 GMT7",
		"Monday, 02-Jan-69 15:04:05 GMT", "Monday, 02-Jan-70 15:04:05 GMT",
		"Monday, 02-Jan-00 15:04:05 GMT", "Monday, 02-Jan-68 15:04:05 GMT",
		"Monday, 02-Jan-99 15:04:05 GMT", "Monday, 02-Jan-100 15:04:05 GMT",
		"Sunday, 02-Jan-06 15:04:05 GMT", "Mon, 02-Jan-06 15:04:05 GMT",
		"Monday, 2-Jan-06 15:04:05 GMT", "Monday, 02-jan-06 15:04:05 GMT",
		"Monday, 02-JAN-06 15:04:05 GMT", "Monday, 02/JAN/06 15:04:05 GMT",
		"Monday, 02-Jan-06 15:04:05.250 GMT", "Monday, 02-Jan-06 25:04:05 GMT",
		"Monday, 13-Jan-06 15:04:05 GMT", "Monday, 02-Dec-06 15:04:05 GMT",
		// ANSIC: no zone token at all, so the wall time is read in Local - which is UTC here, and the
		// one place the harness's forced zone shows up in an answer.
		"Mon Jan  2 15:04:05 2006", "Mon Jan 2 15:04:05 2006", "Mon Jan 02 15:04:05 2006",
		"Mon Jan _2 15:04:05 2006", "Mon Jan  32 15:04:05 2006", "Mon Jun  2 15:04:05 2006",
		"Monday Jun  2 15:04:05 2006", "Mon Jun  2 15:04:05 06", "Mon Jun  2 15:04:05 2006 UTC",
		"Mon Jun  2 15:04:05 2006 ", "Sun Jun  2 15:04:05 2006", "Mon Jun  2 24:04:05 2006",
		// A value that TimeFormat rejects and ANSIC accepts, to pin the *order* of the three attempts.
		"Mon Jan  2 15:04:05 2006", "Wed Aug 24 15:04:05 2016",
	} {
		addP(s)
	}

	// The zone-token arm, driven from one RFC850 prefix so the *only* variable is how much of the tail
	// `parseTimeZone` eats. Nothing here is inferable from the shape of a date: `-23..+23` is why
	// `+05` parses and `+0500` does not, `"GMT"+x` is parsed even though the offset never moves the
	// instant, both `ChST`/`MeST` and the literal `UTC` are matched case-*sensitively* while the name
	// tables are folded, six upper-case letters are refused by count rather than by rule, and an offset
	// of exactly zero is accepted although `parseGMT`'s comment says "excluding zero".
	//
	// Each row's answer is `err` or `ok` for the whole value, so a token that is *rejected* and one that
	// is accepted but leaves a tail look the same from here. That is fine for `checkPreconditions`,
	// which is the only caller: it reads `err`, never a length.
	zonePrefix := "Monday, 02-Jan-06 15:04:05 "
	for _, z := range []string{
		"GMT", "gmt", "UTC", "utc", "Utc", "UTCX", "UTC+0",
		"ChST", "chst", "CHST", "Chst", "MeST", "mEST", "MEst",
		"AB", "ABC", "ABCD", "ABCDE", "ABCDEF", "ABCDEFG",
		"ABCDT", "ABCDET", "ABCDEX", "WITA", "WITAX", "EST5EDT", "1234",
		"GMT+", "GMT-", "GMT+0", "GMT-0", "GMT+07", "GMT+23", "GMT+24", "GMT+25",
		"GMT-23", "GMT-24", "GMT+-3", "GMT-+3", "GMT+99999999999999999999999",
		"+0", "+23", "+24", "-23", "-24", "+024", "+7x", "+12:34",
	} {
		addP(zonePrefix + z)
	}

	// Every RFC1123 second that a Last-Modified value could round-trip through, at the edges of the
	// two predicates that read it: `modtime.Truncate(time.Second)` (which floors relative to the zero
	// time, so it changes direction one second before year 1) and `modtime.Compare(t)`. The bases are
	// all whole seconds and the step is a whole second, because `Format` floors the fraction: three
	// neighbouring strings is all a round trip can produce. Each answer is what ParseTime gives back
	// for a string Format just wrote, so a non-zero nanosecond in one of these cells would mean the
	// round trip is lossy, and an `err` cell means it does not survive the layout's year width.
	for _, base := range []int64{0, 1_000_000_000, -1_000_000_000, goZeroMicros, goZeroMicros * -1} {
		for _, d := range []int64{-1_000_000, 0, 1_000_000} {
			addP(time.UnixMicro(base + d).UTC().Format(http.TimeFormat))
		}
	}
	return rows
}

// ---- the ServeContent half ---------------------------------------------------------------------

type probe struct {
	method  string
	name    string
	mod     *int64 // micros since epoch; goZeroMicros is Go's zero time, nil means the default
	req     [][2]string
	pre     [][2]string
	content []byte
}

// digits is the 100-byte body most rows serve: printable, so the escaped cell is readable, and
// position-dependent, so a range that starts or ends one byte off cannot pass.
var digits = []byte(strings.Repeat("0123456789", 10))

// long600 is used only where the 512-byte sniff window itself is the question.
var long600 = append(bytes.Repeat([]byte("A"), 512), "\x00binary\x00"...)

// cell order: method,name,modtime,req,pre | content,status,headers,sent. The first five plus the
// content are the input; everything after is what Go wrote, and nothing else is compared.
const inputCells = 6

func serveRows() [][]string {
	var rows [][]string
	for _, p := range probes() {
		rows = append(rows, runServe(p))
	}
	// Deduplicate on the input columns, then sort, so two runs of this file are byte-identical without
	// depending on the order the sections above happen to append in.
	seen := map[string]bool{}
	var kept [][]string
	for _, r := range rows {
		key := strings.Join(r[:inputCells], "\x00")
		if seen[key] {
			continue
		}
		seen[key] = true
		kept = append(kept, r)
	}
	sort.SliceStable(kept, func(i, j int) bool {
		return strings.Join(kept[i][:inputCells], "\x00") <
			strings.Join(kept[j][:inputCells], "\x00")
	})
	return kept
}

func runServe(p probe) []string {
	rec := httptest.NewRecorder()
	for _, kv := range p.pre {
		rec.Header().Add(kv[0], kv[1])
	}
	req := &http.Request{Method: p.method, Header: http.Header{}}
	for _, kv := range p.req {
		req.Header.Add(kv[0], kv[1])
	}
	http.ServeContent(rec, req, p.name, time.UnixMicro(*p.mod), bytes.NewReader(p.content))
	res := rec.Result()
	body, err := io.ReadAll(res.Body)
	if err != nil {
		panic(err)
	}
	// The byteranges boundary is random, so it is replaced by a token of the same length: `*` cannot
	// occur in a hex boundary, the Content-Length Go computed stays comparable, and the part framing
	// around it is fully pinned. boundaryLen asserts the length the fixture relies on.
	ctype := res.Header.Get("Content-Type")
	if strings.HasPrefix(ctype, "multipart/byteranges; boundary=") {
		b := strings.TrimPrefix(ctype, "multipart/byteranges; boundary=")
		if len(b) != 60 || strings.Trim(b, "0123456789abcdef") != "" {
			panic(fmt.Sprintf("unexpected multipart boundary %q (len %d)", b, len(b)))
		}
		token := strings.Repeat("*", len(b))
		body = bytes.ReplaceAll(body, []byte(b), []byte(token))
		res.Header.Set("Content-Type", strings.Replace(ctype, b, token, 1))
	}
	hdr := encPairs(res.Header)
	return []string{
		rsEsc(p.method), rsEsc(p.name), fmt.Sprint(*p.mod),
		encReq(p.req), encReq(p.pre), rsEsc(string(p.content)),
		fmt.Sprint(res.StatusCode), hdr, rsEsc(string(body)),
	}
}

// encReq mirrors encPairs but over the ordered probe list, so a repeated key keeps the order the
// harness wrote it in (`Header.Get` returns the first, and the corpus must show which one that was).
func encReq(p [][2]string) string {
	var out []string
	for _, kv := range p {
		out = append(out, rsEsc(kv[0])+"="+rsEsc(kv[1]))
	}
	return strings.Join(out, "|")
}

// at lifts a microsecond instant into the optional probe field.
func at(us int64) *int64 { return &us }

func probes() []probe {
	var out []probe
	// A nil mod means the fixture's ordinary 2009 modtime, because `mod: at(0)` - the Unix epoch,
	// which isZeroTime treats as unknown and IsZero does not - has to stay expressible.
	add := func(p probe) {
		if p.method == "" {
			p.method = "GET"
		}
		if p.mod == nil {
			v := int64(1_234_567_890_000_000)
			p.mod = &v
		}
		out = append(out, p)
	}
	h := func(kv ...string) [][2]string {
		var p [][2]string
		for i := 0; i+1 < len(kv); i += 2 {
			p = append(p, [2]string{kv[i], kv[i+1]})
		}
		return p
	}

	// ---- A: the three-step Content-Type composition --------------------------------------------
	//
	// serveContent only sniffs when `mime.TypeByExtension(filepath.Ext(name))` came back empty, and
	// only reaches the extension when the caller has not already written a Content-Type. Each of those
	// three steps can be skipped by the wrong one, so a name and a body must vary *together*: a binary
	// body under a known extension proves no sniffing happened, and an unknown extension under a
	// sniffable body proves the extension really was consulted first.
	names := []string{
		"", "index.html", "a.htm", "s.css", "app.js", "m.mjs", "d.json", "w.wasm", "i.svg",
		"p.png", "f.woff2", "t.tar.gz", "g.gz", "x.CSS", "UP.JS", "a.b.c.css", "dir/file.html",
		"a.b/c", "no/ext", ".html", "x.HTML", "x.unknownext", "x.", "x..css", "caf\u00e9.html",
		"weird name.html", "a.css?x=1", "e.eot", "z.zip", "o.otf", "v.avi", "p.pdf", "y.xml",
		"n.txt", "b.bin", "x.TIFF", "a.tgz", "s.svgz", "index.Index", "a.gz", "b.tar", "c.bz2",
		"markdown.md", "x.svg", "127.0.0.1", "x.", "a/b/", "a\\b.css", "sp ace. html",
	}
	bodies := [][]byte{
		{}, digits, []byte("<!DOCTYPE html>\n<title>t"), []byte("  \t<html lang=x>"),
		[]byte("<b>x"), []byte("\x89PNG\r\n\x1a\nzz"), []byte("GIF89a...."),
		[]byte("\xff\xd8\xff\xe0\x00\x10JFIF"), []byte("%PDF-1.4\n"), []byte("\x1f\x8b\x08\x00gz"),
		[]byte("PK\x03\x04zip"), []byte("RIFF\x04\x00\x00\x00WEBPVP8 "),
		[]byte("\x00\x00\x00\x18ftypmp42"), []byte("\xef\xbb\xbfhtml"),
		[]byte("plain text, no marks"), []byte("\x00\x01\x02binary"), []byte("\xff\xfen\x00s"),
		[]byte("ID3\x03\x00\x00\x00\x00"), []byte("\x00\x00\x01\x00\x00\x00"), long600,
	}
	short := [][]byte{{}, digits, []byte("<b>x"), []byte("\x89PNG\r\n\x1a\nzz"), long600}
	for _, n := range names {
		for _, c := range short {
			add(probe{name: n, content: c})
		}
	}
	for _, c := range bodies {
		for _, n := range []string{"", "x.unknownext", "no/ext", "x.", "a.b/c"} {
			add(probe{name: n, content: c})
		}
	}
	// The caller-set arms. `haveType` is a **direct map read** of the canonical key, so a Set("") still
	// suppresses both the extension and the sniff, and a key that `CanonicalMIMEHeaderKey` will not
	// canonicalise (a space, a control byte) is stored *verbatim* under its own spelling and therefore
	// misses that read: the row falls back onto the extension. `ctypes[0]` is why two Add calls pick the
	// first value. Content-Encoding is read again much later, for the Content-Length gate.
	for _, pre := range [][][2]string{
		nil,
		h("Content-Type", "text/x-setext"),
		h("Content-Type", ""),
		h("content-type", "application/x-custom"),
		h("CONTENT-TYPE", "application/x-custom"),
		h("Content-Type", "text/html", "Content-Type", "text/plain"),
		h("Content Type", "application/x-custom"),
		h("content type", "application/x-custom"),
		h("Content\x01Type", "application/x-custom"),
		h("", "application/x-custom"),
		h("x-odd", "1", "X-Odd", "2"),
		h("a|b", "1"),
		h("x--y", "1"),
		h("Content-Encoding", "gzip"),
		h("Cache-Control", "max-age=31536000, public"),
	} {
		for _, n := range []string{"a.html", "x.unknownext", "a.gz"} {
			for _, c := range [][]byte{[]byte("<b>x"), digits} {
				add(probe{name: n, content: c, pre: pre})
			}
		}
	}
	// The same canonicalisation on the request side: `Header.Get` folds, so a space-spelled If-Match is a
	// different map slot and the precondition never fires.
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("if match", `"x"`)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("if-match", `"x"`)})
	add(probe{name: "a.bin", content: digits, pre: h("etag", `"x"`),
		req: h("If-Match", `"x"`)})
	add(probe{name: "a.bin", content: digits, req: h("range", "bytes=0-1")})
	add(probe{name: "a.bin", content: digits, req: h("r a n g e", "bytes=0-1")})

	// ---- B: the precondition ladder -------------------------------------------------------------
	//
	// checkIfMatch, then checkIfUnmodifiedSince *only if If-Match was absent*, then If-None-Match, then
	// If-Modified-Since *only if If-None-Match was absent*, and finally If-Range, which does not stop
	// the response but silently drops the Range header. Each rung needs a probe the rung below it would
	// also satisfy, or a port that reorders them still passes.
	const imsNow = "Fri, 13 Feb 2009 23:31:30 GMT"
	const imsAfter = "Sat, 14 Feb 2009 23:31:30 GMT"
	const imsBefore = "Thu, 12 Feb 2009 23:31:30 GMT"
	for _, m := range []string{"GET", "HEAD", "POST", "PUT", "DELETE", "get", "Range"} {
		for _, ims := range []string{"", imsNow, imsAfter, imsBefore, "garbage", "0",
			"Monday, 13-Feb-09 23:31:30 GMT", "Fri Feb 13 23:31:30 2009",
			"Fri, 13 Feb 2009 23:31:30.500 GMT", "Fri, 13 Feb 2009 23:31:29.999999999 GMT",
			"Mon, 02 Jan 2006 15:04:05 GMT"} {
			add(probe{method: m, name: "a.bin", content: digits, req: h("If-Modified-Since", ims)})
		}
		for _, ius := range []string{"", imsNow, imsAfter, imsBefore, "garbage"} {
			add(probe{method: m, name: "a.bin", content: digits, req: h("If-Unmodified-Since", ius)})
		}
	}
	// An unknown modtime is the arm that makes If-Modified-Since inert rather than comparing against
	// the epoch, and it is the one `isZeroTime` owns. goZeroMicros is Go's zero Time; 0 is the Unix
	// epoch, which `isZeroTime` also treats as unknown but `checkIfRange`'s `IsZero` does not.
	for _, mt := range []int64{goZeroMicros, 0, 1, 1_234_567_890_000_000, -1} {
		for _, ims := range []string{imsNow, imsBefore, "Thu, 01 Jan 1970 00:00:00 GMT"} {
			add(probe{name: "a.bin", mod: at(mt), content: digits, req: h("If-Modified-Since", ims)})
			add(probe{name: "a.bin", mod: at(mt), content: digits, req: h("If-Unmodified-Since", ims)})
			add(probe{name: "a.bin", mod: at(mt), content: digits,
				req: h("If-Range", ims, "Range", "bytes=0-3")})
		}
	}
	// Etags: strong comparison for If-Match and If-Range, weak for If-None-Match, and `*` handled
	// before the scan rather than as an etag. Note the response Etag is read from the *writer*, which
	// is the caller's `Set` - so the harness sets it in `pre`.
	for _, pair := range [][2]string{
		{`"x"`, `"x"`}, {`"x"`, `W/"x"`}, {`W/"x"`, `"x"`}, {`W/"x"`, `W/"x"`}, {`"x"`, `"y"`},
		{`"x"`, `*`}, {`"x"`, ``}, {`"x"`, `"x", "y"`}, {`"x"`, `  "x"  `}, {`"x"`, `"x"  ,`},
		{`"x"`, `"x`}, {`"x"`, `x"`}, {`"x"`, `"x` + "\x22" + `"`}, {`"x"`, `""`},
		{`"x"`, `"`}, {`"x"`, "W/x"}, {`"x"`, `"x`}, {`"x"`, `"X"`}, {`"x"`, `"x,`},
		{`"a"`, `"b","a"`}, {`"a"`, `"b",`}, {`"a"`, `,"a"`}, {`"a"`, `"a","a"`},
		{`"a"`, `W/"a"`}, {`"a"`, `"a" "b"`}, {`"a"`, `*`},
	} {
		add(probe{name: "a.bin", content: digits, pre: h("Etag", pair[0]),
			req: h("If-Match", pair[1])})
		add(probe{name: "a.bin", content: digits, pre: h("Etag", pair[0]),
			req: h("If-None-Match", pair[1])})
		add(probe{name: "a.bin", content: digits, pre: h("Etag", pair[0]),
			req: h("If-Range", pair[1], "Range", "bytes=0-3")})
		add(probe{method: "POST", name: "a.bin", content: digits, pre: h("Etag", pair[0]),
			req: h("If-None-Match", pair[1])})
	}
	// The ladder itself: two rungs that disagree, in both orders of severity.
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("If-Match", `"y"`, "If-Unmodified-Since", imsBefore)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("If-Match", `*`, "If-Unmodified-Since", imsBefore)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("If-Match", `"x"`, "If-Unmodified-Since", imsBefore)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("If-None-Match", `"x"`, "If-Modified-Since", imsBefore)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("If-None-Match", `"nope"`, "If-Modified-Since", imsNow)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`),
		req: h("If-None-Match", "", "If-Modified-Since", imsNow)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`, "Content-Type", "text/css"),
		req: h("If-None-Match", `"x"`)})
	add(probe{name: "a.bin", content: digits, pre: h("Etag", `"x"`, "Content-Encoding", "gzip"),
		req: h("If-None-Match", `"x"`)})
	add(probe{name: "a.bin", content: digits, pre: h("Cache-Control", "max-age=5", "Etag", `"x"`),
		req: h("If-Match", `"y"`)})
	// A 412 and a 304 come from different writers: the 412 is `w.WriteHeader` directly (so the headers
	// serveContent already put there survive) and the 304 goes through writeNotModified, which deletes
	// Content-Type, Content-Length and Content-Encoding, and Last-Modified only when an Etag is set.
	//
	// `setLastModified` is a `Set`, so a caller's own date is *replaced* and one value is left. A port
	// that appends looks correct on every row where the caller set nothing, which is all of section A
	// above, so this block is the only place the two differ: with a known modtime Go leaves exactly the
	// date it computed, and with an unknown one it leaves exactly the caller's. The empty-value row is
	// the sharpest of them, because an append there is a visible `=|=` in the headers cell.
	for _, mt := range []int64{goZeroMicros, 0, 1_234_567_890_000_000, -1} {
		for _, lm := range []string{"", imsNow, imsBefore, "Wed, 01 Jan 1800 00:00:00 GMT", "garbage"} {
			add(probe{name: "a.bin", mod: at(mt), content: digits, pre: h("Last-Modified", lm)})
		}
		// A caller-set date is also the only way `writeNotModified`'s conditional delete shows up: the 304
		// drops Last-Modified *only* when an Etag is present, so with a caller date and no Etag it survives.
		for _, ims := range []string{imsNow, imsBefore} {
			add(probe{name: "a.bin", mod: at(mt), content: digits, pre: h("Last-Modified", ims),
				req: h("If-Modified-Since", ims)})
			add(probe{name: "a.bin", mod: at(mt), content: digits,
				pre: h("Last-Modified", ims, "Etag", `"x"`), req: h("If-None-Match", `"x"`)})
		}
	}
	// `Accept-Ranges` is a plain `Set` at fs.go:397 with no "did the caller already answer this" guard, so
	// a caller who said `none` is overruled and left with one value. A port that appends instead leaves
	// two, and only these rows can see it — every other row in this file has no caller-set Accept-Ranges
	// to double. The 412 and 416 rows pin the other half: `Set` happens after checkPreconditions returns,
	// so on an aborted response the caller's own value is all that is there.
	for _, ar := range []string{"", "bytes", "none", "none, bytes"} {
		for _, pre := range [][][2]string{h("Accept-Ranges", ar), h("accept-ranges", ar), h("Accept-Ranges", ar, "Accept-Ranges", ar)} {
			add(probe{name: "a.bin", content: digits, pre: pre})
			add(probe{name: "a.bin", content: digits, pre: pre, method: "HEAD"})
			add(probe{name: "a.bin", content: digits, pre: pre, req: h("Range", "bytes=0-1,2-3")})
			add(probe{name: "a.bin", content: digits, pre: pre, req: h("Range", "bytes=100-200")})
			add(probe{name: "a.bin", content: digits, pre: pre, req: h("If-Unmodified-Since", imsAfter)})
			add(probe{
				name: "a.bin", mod: at(goZeroMicros), content: digits, pre: pre,
			})
		}
	}
	// The three writers that *remove* headers, seen from the side of a caller who put them there.
	// `serveError` deletes Cache-Control, Content-Encoding, Etag and Last-Modified and then `Error` deletes
	// Content-Length and overwrites Content-Type and X-Content-Type-Options; `writeNotModified` deletes a
	// different three; and the plain 200 deletes nothing. None of that is visible from an empty map, which is
	// what every other row here starts from, so a port that forgets a delete passes the rest of this file.
	// `Content-Range` is in the list because the 416-from-no-overlap sets it *before* calling serveError, and
	// two of the values are there to pin the shape of the deletion rather than its fact: an empty
	// Content-Length is still a key, and a repeated Etag is two values.
	for _, kv := range [][2]string{
		{"Content-Length", "1234"}, {"Content-Length", "0"}, {"Content-Length", ""},
		{"Cache-Control", "no-store"}, {"Content-Encoding", "gzip"},
		{"Etag", `"stale"`}, {"Last-Modified", imsNow}, {"Accept-Ranges", "none"},
		{"Content-Range", "bytes 0-1/2"}, {"Content-Type", "text/plain"},
		{"X-Content-Type-Options", "nosniff"}, {"Etag", "W/\"x\""},
	} {
		add(probe{name: "a.bin", content: digits,
			pre: h("Etag", `"x"`, kv[0], kv[1]), req: h("If-Match", `"y"`)})
		add(probe{name: "a.bin", content: digits, pre: h(kv[0], kv[1]),
			req: h("Range", "bytes=0-1;garbage")})
		add(probe{name: "a.bin", content: digits, pre: h(kv[0], kv[1]),
			req: h("Range", "bytes=200-300")})
		add(probe{name: "a.bin", content: digits,
			pre: h("Etag", `"x"`, kv[0], kv[1]), req: h("If-None-Match", `"x"`)})
		add(probe{name: "a.bin", content: digits, pre: h(kv[0], kv[1])})
	}

	// ---- C: Range, and the two guards on it ----------------------------------------------------
	rangeHeaders := []string{
		"", "bytes=", "bytes=0-1", "bytes=0-0", "bytes=0-", "bytes=-1", "bytes=-", "bytes=-0",
		"bytes=5-3", "bytes=99-100", "bytes=99-99", "bytes=100-200", "bytes=0-99", "bytes=0-999",
		"bytes=0-1,2-3", "bytes=0-1,2-3,4-5", "bytes=0-1,0-1", "bytes=0-1,x-2", "bytes=0-1,",
		"bytes=,0-1", "bytes= 0-1", "bytes=0 -1", "bytes=0- 1", "bytes =0-1", "bytes 0-1",
		"bytes=0--1", "bytes=01-02", "bytes=+1-2", "bytes=0x1-0x2", "BYTES=0-1", "Bytes=0-1",
		"bytes=-1-", "bytes=1-2-3", "bytes=--", "bytes=9223372036854775807-",
		"bytes=0-9223372036854775807", "bytes=-9223372036854775807",
		"bytes=9223372036854775808-", "bytes=-9223372036854775808", "bytes=0-1,3-", "bytes=0-1,99-",
		"bytes=50-49", "bytes=0-1\t", "bytes=\t0-1", "bytes=0-1;q=2", "bytes=0-1 , 2-3",
		// Three spellings that only the *candidate* trim can see. `bytes=0-1, ` and `bytes= ,0-1` have a
		// whitespace-only candidate, which `TrimString` empties and the loop skips; untrimmed it holds no
		// `-`, so a port that skips the trim answers 416 where Go answers 206. The numbers keep their own
		// trim, which is why `bytes= 0-1` cannot tell the two apart.
		"bytes=0-1, ", "bytes= ,0-1", "bytes=0-1,\t",
		// `--0` is the only suffix spelling whose rejection rests on the `end[0] == '-'` test alone: the
		// length check that follows it accepts `-0`, because `ParseInt` gives 0 and 0 is not negative. So
		// Go's answer here is the 416, and a port that drops the dash test serves a zero-length range
		// pinned past the end of the body instead.
		"bytes=--0", "bytes=--0,0-1",
	}
	for _, size := range []int{0, 1, 4, 100} {
		body := digits[:size]
		for _, r := range rangeHeaders {
			add(probe{name: "a.bin", content: body, req: h("Range", r)})
		}
		add(probe{name: "index.html", content: body, req: h("Range", "bytes=0-1")})
		add(probe{name: "a.bin", content: body, req: h("Range", "bytes=0-1"), method: "HEAD"})
		add(probe{name: "a.bin", content: body, req: h("Range", "bytes=0-1"), method: "POST"})
		add(probe{name: "a.bin", content: body, req: h("Range", "bytes=0-1"),
			pre: h("Content-Encoding", "gzip")})
		add(probe{name: "a.bin", content: body,
			req: h("Range", "bytes=0-1", "If-Range", "nope")})
		add(probe{name: "a.bin", content: body,
			req: h("Range", "bytes=0-1", "If-Range", imsNow)})
		add(probe{name: "a.bin", content: body,
			req: h("Range", "bytes=0-1", "If-Range", imsBefore)})
	}
	// The sumRangesSize guard: two ranges that together exceed the file are a dumb client, not a
	// request, and Go answers with the whole body. Only visible because "bytes=0-1" alone would be a
	// 206, so a port that drops the guard survives every other row in this file and dies here.
	add(probe{name: "a.bin", content: digits, req: h("Range", "bytes=0-99,0-99")})
	add(probe{name: "a.bin", content: digits, req: h("Range", "bytes=0-50,50-99")})
	add(probe{name: "a.bin", content: digits, req: h("Range", "bytes=0-49,50-99")})
	add(probe{name: "a.bin", content: digits, req: h("Range", "bytes=0-99,0-0")})
	// The maxContentRanges gate (default 200). Both of these rows ask for 1-byte ranges that would fit
	// inside a 300-byte body, so a port with no cap answers 206 with a 200-part body where Go answers
	// 200 with the file; the 200-row is the off-by-one for `>` versus `>=`. They are the two largest
	// cells in this corpus by an order of magnitude, and they are the only way to see the gate at all.
	fat := []byte(strings.Repeat("abcdefghij", 30))
	one := strings.Repeat("0-0,", 199) + "0-0"
	add(probe{name: "a.bin", content: fat, req: h("Range", "bytes="+one)})
	add(probe{name: "a.bin", content: fat, req: h("Range", "bytes="+one+",1-1")})
	add(probe{name: "a.bin", content: fat, req: h("Range", "bytes="+strings.Repeat("0-0,", 300)+"0-0")})

	// ---- D: multiple ranges as multipart/byteranges ---------------------------------------------
	for _, r := range []string{
		"bytes=0-3,10-13", "bytes=0-0,1-1", "bytes=0-1,2-3,4-5", "bytes=0-1,98-99",
		"bytes=10-13,0-3", "bytes=0-1,0-1", "bytes=0-1,2-3", "bytes=5-8,1-2",
		"bytes=0-3,10-13,20-21", "bytes=99-99,99-99,99-99", "bytes=0-1,50-60",
		"bytes=0-1, 2-3", "bytes=0-1,,2-3", "bytes=0-1,x-y", "bytes=0-1,99-99",
	} {
		for _, n := range []string{"a.css", "x.unknownext", "a.bin"} {
			add(probe{name: n, content: digits, req: h("Range", r)})
		}
	}
	add(probe{name: "a.css", content: digits, req: h("Range", "bytes=0-1,2-3"), method: "HEAD"})
	add(probe{name: "a.css", content: digits, req: h("Range", "bytes=0-1,2-3"),
		pre: h("Content-Encoding", "gzip")})
	// The multipart framing carries the resolved Content-Type into every part, including the two
	// degenerate resolutions: an empty caller-set type, and a type the extension never produced.
	add(probe{name: "a.css", content: digits, req: h("Range", "bytes=0-1,2-3"),
		pre: h("Content-Type", "")})
	add(probe{name: "a.css", content: digits, req: h("Range", "bytes=0-1,2-3"),
		pre: h("Content-Type", "text/html", "Content-Type", "text/plain")})
	add(probe{name: "a.css", content: []byte{}, req: h("Range", "bytes=0-1,2-3")})

	// ---- E: methods, empty bodies, and the Content-Encoding gate --------------------------------
	for _, m := range []string{"GET", "HEAD", "POST", "PUT", "DELETE", "CONNECT", "OPTIONS", "TRACE"} {
		add(probe{method: m, name: "a.html", content: []byte("<b>x")})
		add(probe{method: m, name: "a.bin", content: digits, req: h("Range", "bytes=0-1")})
	}
	for _, ce := range []string{"gzip", "", "br", "gzip, deflate"} {
		add(probe{name: "a.html", content: []byte("<b>x"), pre: h("Content-Encoding", ce)})
		add(probe{name: "a.html", content: []byte("<b>x"), req: h("Range", "bytes=0-1"),
			pre: h("Content-Encoding", ce)})
	}
	// A zero-length file still gets Content-Type, Content-Length: 0 and Accept-Ranges. The next two rows
	// are the difference between an absent Content-Type and an empty one: only the second suppresses
	// both the extension and the sniff, because `haveType` is a map presence test.
	add(probe{name: "a.html", content: []byte{}})
	add(probe{name: "", content: []byte{}})
	add(probe{name: "a.html", content: []byte("<b>x"), pre: h("Content-Type", "")})
	// The 512-byte window: the sniff buffer is the first 512 bytes of the file, not the file, and this
	// body is text for 512 bytes and binary after. A port that sniffs the whole body answers
	// octet-stream here and dies on the row.
	add(probe{name: "x.unknownext", content: long600})
	add(probe{name: "x.unknownext", content: long600[:512]})
	add(probe{name: "x.unknownext", content: long600[:513]})
	add(probe{name: "x.unknownext", content: long600, req: h("Range", "bytes=512-520")})
	add(probe{name: "x.unknownext", content: long600, req: h("Range", "bytes=500-520")})
	return out
}

// ---- the test --------------------------------------------------------------------------------

// guardBuiltinMimeTable refuses to record on a host whose system MIME database Go would read.
//
// `net/http.serveContent` falls back to `mime.TypeByExtension(filepath.Ext(name))`, and
// `mime.initMimeUnix` (`src/mime/type_unix.go:105-116`) consults the six paths below before the built-in
// table is the whole answer: the first `globs2` that opens wins outright and returns, and otherwise every
// `mime.types` that opens is merged, with later files overriding earlier ones. RS-07f ported the
// built-in table *only* — deliberately, so that a Content-Type cannot depend on which packages the
// deployment host has installed (`crates/eyves-core/src/gomime.rs`) — so a corpus recorded against a
// populated system table would be evidence about a different function than the one the port has.
//
// The check is "would the loader have seen any bytes", which is exactly the condition the loader acts
// on: a file that does not open is skipped, and `/dev/null` opened and read gives zero bytes. So masking
// the paths satisfies it, a host with no MIME database satisfies it on its own, and neither has to be
// detected by name.
func guardBuiltinMimeTable(t *testing.T) {
	t.Helper()
	for _, f := range []string{
		"/usr/local/share/mime/globs2",
		"/usr/share/mime/globs2",
		"/etc/mime.types",
		"/etc/apache2/mime.types",
		"/etc/apache/mime.types",
		"/etc/httpd/conf/mime.types",
	} {
		h, err := os.Open(f)
		if err != nil {
			continue
		}
		one := make([]byte, 1)
		n, _ := h.Read(one)
		h.Close()
		if n != 0 {
			t.Fatalf("%s holds bytes, so Go's mime.TypeByExtension would consult it and the recorded "+
				"Content-Type cells would describe the host, not the port. Run the masked command in this "+
				"file's header comment.", f)
		}
	}
}

func TestRealServeContentOracle(t *testing.T) {
	out := os.Getenv("EYVES_RS_OUT")
	check := os.Getenv("EYVES_RS_CHECK")
	if out == "" && check == "" {
		t.Skip("RS-07h: set EYVES_RS_OUT=<dir> to generate, or EYVES_RS_CHECK=<dir>[:<dir>] to audit")
	}
	guardBuiltinMimeTable(t)
	time.Local = time.UTC
	if _, offset := time.Unix(0, 0).In(time.Local).Zone(); offset != 0 {
		t.Fatalf("the fixture's zone resolution is not UTC (offset %d)", offset)
	}
	name, _ := time.Unix(0, 0).In(time.Local).Zone()
	if name != "UTC" {
		t.Fatalf("the fixture's zone abbreviation is %q, not UTC", name)
	}

	var dates [][]string
	for _, r := range dateRows() {
		dates = append(dates, r[:])
	}
	writeCSV(t, out, check, "http_date.csv", []string{"kind", "input", "answer"}, 2, dates)
	writeCSV(t, out, check, "serve_content.csv",
		[]string{"method", "name", "modtime", "req", "pre", "content", "status", "headers", "sent"},
		inputCells, serveRows())
}

// TestForcedUTC is the guard against a host zone leaking into the fixture. It re-parses, through real
// Go, the three cells whose answer is the zone: an abbreviation that is not UTC's, a numeric offset in
// the MST slot, and a zone-less ANSIC value. If the harness ever runs with a real Local zone, at least
// one of these moves and this test goes red before a corpus is written.
func TestForcedUTC(t *testing.T) {
	time.Local = time.UTC
	for _, s := range []string{
		"Monday, 02-Jan-06 15:04:05 EST",
		"Monday, 02-Jan-06 15:04:05 +05",
		"Mon Jan  2 15:04:05 2006",
	} {
		tt, err := http.ParseTime(s)
		if err != nil {
			t.Fatalf("%q: %v", s, err)
		}
		if got := tt.Unix(); got != 1136214245 {
			t.Errorf("%q resolved to %d, want 1136214245: time.Local is not UTC", s, got)
		}
	}
}

func writeCSV(t *testing.T, outDir, checkDirs, file string, header []string, keyCells int, rows [][]string) {
	t.Helper()
	// Every cell is written with strings.Join, so the files are only parseable while no cell holds a
	// raw delimiter. rsEsc turns a comma into \x2c, so hitting this means a new column was added
	// without escaping it - which would silently shift every field after it in that row.
	for i, r := range rows {
		if len(r) != len(header) {
			t.Fatalf("%s row %d: %d cells for %d columns", file, i, len(r), len(header))
		}
		for j, c := range r {
			if strings.ContainsAny(c, ",\n\r") {
				t.Fatalf("%s row %d column %s: unescaped cell %q", file, i, header[j], c)
			}
		}
	}
	if checkDirs != "" {
		var dir string
		for _, d := range strings.Split(checkDirs, ":") {
			if _, err := os.Stat(filepath.Join(d, file)); err == nil {
				dir = d
			}
		}
		if dir == "" {
			t.Fatalf("EYVES_RS_CHECK: no directory holds %s", file)
		}
		old, err := os.ReadFile(filepath.Join(dir, file))
		if err != nil {
			t.Fatalf("read committed corpus: %v", err)
		}
		lines := strings.Split(strings.TrimRight(string(old), "\n"), "\n")
		if len(lines) == 0 || lines[0] != strings.Join(header, ",") {
			t.Fatalf("%s has an unexpected header: %q", file, first(lines))
		}
		have := map[string]string{}
		for _, ln := range lines[1:] {
			if ln == "" {
				continue
			}
			cells := strings.Split(ln, ",")
			if len(cells) != len(header) {
				t.Fatalf("%s: committed row %q has %d cells for %d columns", file, first(cells), len(cells), len(header))
			}
			have[strings.Join(cells[:keyCells], "\x00")] = strings.Join(cells[keyCells:], ",")
		}
		missing, changed := 0, 0
		for _, r := range rows {
			key := strings.Join(r[:keyCells], "\x00")
			answer := strings.Join(r[keyCells:], ",")
			switch old, ok := have[key]; {
			case !ok:
				missing++
			case old != answer:
				changed++
				if changed <= 5 {
					t.Errorf("%s: the harness now answers %q for %q, the corpus holds %q",
						file, answer, key, old)
				}
			}
		}
		t.Logf("%s: committed %d rows, this run %d probes, probes the corpus lacks: %d, answers changed: %d",
			file, len(have), len(rows), missing, changed)
		if changed > 0 {
			t.Errorf("RT-24: the committed corpus is not what this toolchain produces; regenerate it rather than trusting the file")
		}
		if len(have) > len(rows) {
			t.Errorf("RT-52: the harness now runs %d probes but the committed %s holds %d rows; "+
				"coverage shrank, which a fixture must not be allowed to do silently",
				len(rows), file, len(have))
		}
		if outDir == "" {
			return
		}
	}
	if err := os.MkdirAll(outDir, 0o755); err != nil {
		t.Fatal(err)
	}
	f, err := os.Create(filepath.Join(outDir, file))
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if _, err := fmt.Fprintln(f, strings.Join(header, ",")); err != nil {
		t.Fatal(err)
	}
	for _, r := range rows {
		if _, err := fmt.Fprintln(f, strings.Join(r, ",")); err != nil {
			t.Fatal(err)
		}
	}
	if err := f.Sync(); err != nil {
		t.Fatal(err)
	}
	t.Logf("%s: %d rows", file, len(rows))
}

func first(lines []string) string {
	if len(lines) == 0 {
		return ""
	}
	return lines[0]
}
