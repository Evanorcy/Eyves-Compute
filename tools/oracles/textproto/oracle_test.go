package main

// RS-07h oracle: the real `net/textproto` header-key grammar, called for real.
//
// SPDX-License-Identifier: Apache-2.0
//
// This is the generator for crates/eyves-core/tests/gotextproto.csv, the corpus replayed by
// tests/stdlib_corpus.rs::gotextproto_rows_match_go. Like tools/oracles/sniff it needs no upstream tree:
// `CanonicalMIMEHeaderKey`, `TrimString` and `http.Header` are all exported, and the surface is the
// standard library itself (net/textproto/reader.go, byte-identical between go1.25.0 and go1.26.11 - checked
// with diff, because RS-07f learned that a stdlib table can move between toolchains).
//
// Run (twice, and compare the two outputs byte for byte - RT-50):
//
//	cd tools/oracles/textproto && GOTOOLCHAIN=go1.26.11 GOPROXY=off \
//	  EYVES_RS_OUT=/tmp/gotextproto.run1.csv /usr/local/go/bin/go test . -run TestRealTextprotoOracle -count=1
//	# again with /tmp/gotextproto.run2.csv, then cmp, then copy to the corpus path.
//
// To check a committed corpus against the probes this file actually runs (it must not shrink):
//
//	EYVES_RS_CHECK=<checkout>/crates/eyves-core/tests/gotextproto.csv go test . -run TestRealTextprotoOracle

import (
	"fmt"
	"net/http"
	"net/textproto"
	"os"
	"sort"
	"strings"
	"testing"
)

// rsEsc writes a cell the Rust unescape_cell decoder reads back byte-exactly: backslash, every control
// byte, every byte >= 0x80, and the two CSV-significant characters are escaped, so no cell ever needs
// quoting. Same convention as tools/oracles/sniff/oracle_test.go.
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

// sep is the delimiter *inside* a cell, for the probes that carry more than one argument. 0x1f is not a
// valid header field byte and not an ASCII space, so rsEsc always writes it as the eight-character text
// `\x1f`, and unescape_cell gives the byte back.
const sep = "\x1f"

type probe struct {
	kind string
	in   string
}

// keys is the curated name list: the headers serveContent actually reads and writes, plus the spellings
// that separate title-case from upper-case.
var keys = []string{
	"", "a", "A", "0", "123", "1a", "a1", "a-1b", "A-1B", "0-0", "-", "--", "---", "x-", "-x", "-x-",
	"x--y", "X--Y", "a--b---c-", "a-b-c", "a-B-c", "-A", "A-",

	"accept-encoding", "Accept-Encoding", "ACCEPT-ENCODING", "acCePt-EnCoDiNg",
	"content-type", "Content-Type", "CONTENT-TYPE", "Content-type", "cONTENT-tYPE",
	"If-Modified-Since", "if-modified-since", "IF-MODIFIED-SINCE", "if-Modified-since",
	"Last-Modified", "last-modified", "Cache-Control", "Connection", "Date", "date",
	"Content-Length", "content-LENGTH", "Accept-ranges", "accept-ranges",
	"Content-Range", "contentRange", "Content-Encoding", "X-Content-Type-Options",
	"x-content-type-options", "X-Frame-Options", "MIME-Version", "mime-version",
	// The one that catches an implementation that upper-cases instead of title-casing, or that trusts the
	// caller's spelling of a multi-acronym name: Go folds these to "Sec-Ch-Ua" and "Etag".
	"Sec-CH-UA", "sec-ch-ua", "SEC-CH-UA", "Sec-CH-UA-Mobile", "ETag", "etag", "Etag", "ETAG", "eTAG",
	"X-Forwarded-For", "x-forwarded-for", "User-Agent", "user-agent",

	// Every token byte RFC 9110 allows in a field name, mid-string, so the positive half of
	// validHeaderFieldByte is pinned byte by byte rather than by comment.
	"a!b", "a#b", "a$b", "a%b", "a&b", "a'b", "a*b", "a+b", "a-b", "a.b", "a^b", "a_b", "a`b", "a|b", "a~b",
	"a~B", "A~b", "a|B-c",

	// Bytes outside the token set, each of which must abandon the fold for the *whole* string - including
	// the bytes that would otherwise have been folded.
	"Content Type", "content type", " Content-Type", "Content-Type ", "Content-Type:x", "Content:Type",
	"a b", "a\tb", "a,b", "a;b", "a@b", "a[b]", "a]b", "a(b)", "a<b", "a>b", "a=b", "a{b", "a\"b", "a\\b",
	"a/b", "a?b", "a:b", "a" + string(rune(0)) + "b", "a" + string(rune(1)) + "b",
	"a" + string(rune(127)) + "b", "a" + string(rune(9)) + "B",

	// Well-formed UTF-8 above U+007F: each byte of the encoding is >= 0x80, which the mask rejects, so the
	// answer is the input.
	"café", "xé", "日本", "Ω", "\u00a0x", "x\u00a0",

	strings.Repeat("a", 64), "a" + strings.Repeat("B", 40), strings.Repeat("ab-", 20),
}

// trims is the curated value list for TrimString: the cutset on each side, the bytes that look like
// whitespace and are not, and the shapes Go's ETag and Range scanners feed it.
var trims = []string{
	"", " ", "\t", "\n", "\r", "\r\n", "\n\r", " \t\r\n ", "\t\t", strings.Repeat(" ", 8),
	"\n \t \r", "x", " x", "x ", "  x  ", "\tx\t", "\nx\n", "\rx\r",
	"x y", "x  y", " x y ",
	"\x0b", "x\x0b", "\x0bx", "\x0c", "x\x0c", "\x0cx", "\x00", "x\x00", "\u0080",
	"\u00a0", "\u00a0x", "x\u00a0", "\u2028", "\u2028x", "\u3000",
	`"bytes=0-1"`, "\tbytes=0-1 ", "bytes = 0-1", "  bytes=0-;1\t",
	`W/"x"`, ` W/"x" `, "W/\"x\"\t",
	"1234", " 1234 ", "-", " - ", "=", " * ",
	"caf\u00e9 ", " \u65e5\u672c",
	strings.Repeat("\t", 4) + "mid" + strings.Repeat("\r", 3),
}

// headerPairs are (set key, get key, value) triples for the `http.Header` round trip: what one of
// serveContent's reads sees when the caller wrote a key the canonicaliser refused to touch.
var headerPairs = [][3]string{
	{"content-type", "Content-Type", "text/html"},
	{"Content-Type", "content-type", "text/html"},
	{"CONTENT-TYPE", "Content-Type", "text/html"},
	{"Content Type", "Content Type", "text/html"},
	{"Content Type", "Content-Type", "text/html"},
	{"content type", "Content Type", "text/html"},
	{"Content-Type ", "Content-Type", "text/html"},
	{" Content-Type", "Content-Type", "text/html"},
	{"ETag", "ETag", `W/"x"`},
	{"ETag", "Etag", `W/"x"`},
	{"etag", "ETag", `W/"x"`},
	{"x--y", "X--Y", "1"},
	{"x--y", "x--y", "1"},
	{"", "", "empty-key"},
	{"", "Content-Type", "1"},
	{"Content-Type", "", "1"},
	{"Content-Type", "Content-Type", ""},
	{"Cache-Control", "Cache-Control", ""},
	{"a\x01b", "a\x01b", "ctl"},
	{"a\x01b", "ab", "ctl"},
	{"Sec-CH-UA", "Sec-Ch-Ua", "1"},
	{"Sec-CH-UA", "Sec-CH-UA", "1"},
	{"if-modified-since", "If-Modified-Since", "Mon, 02 Jan 2006 15:04:05 GMT"},
	{"content-range", "Content-Range", "bytes 0-1/2"},
	{"Content-Type", "Content-tYPE", "text/html"},
	{"a\tb", "a\tb", "tab"},
	{"a\tb", "ab", "tab"},
}

// getProbes reuse the same triples as headerPairs but answer with `Header.Get` — the plain string, which
// cannot tell a stored empty value from a missing key. That is what `serveContent` calls, and it is the arm
// that fails if a port looks the map up under the caller's spelling instead of the canonical one.
var getProbes = headerPairs

// firstProbes reuse the Add triples and answer with `Get`, so the "first value wins" rule of a two-value
// key is recorded next to the list order that produced it.
var firstProbes = addProbes

// mapProbes are (key, value, key, value) pairs whose answer is the whole map rendered encPairs-style. That
// is what makes the *storage* observable rather than only the read: two spellings that canonicalise alike
// collapse to one entry, `Set` replaces a value list instead of appending to it, and a key the canonicaliser
// refused keeps the caller's own spelling in the map.
var mapProbes = [][4]string{
	{"content-type", "1", "Content-Type", "2"},
	{"Content Type", "keep", "Content-Type", "canon"},
	{"Content Type", "keep", "content type", "other"},
	{"ETag", `"x"`, "etag", `"y"`},
	{"ETag", `"x"`, "x-odd", "1"},
	{"", "empty-key", "Content-Type", "text/html"},
	{"x--y", "1", "X--Y", "2"},
	{"Sec-CH-UA", "1", "sec-ch-ua", "2"},
	{"a\x01b", "ctl", "a b", "space"},
	{"Range", "bytes=0-1", "If-Range", "x"},
	{"Date", "now", "date", "then"},
	{"Content-Type", "", "Content-Type", "re-set"},
}

// delProbes are (key1, value1, key2, value2, deleteKey): what survives a `Del` shows that Del runs the same
// canonicaliser as Set, including on a key it cannot fold.
var delProbes = [][5]string{
	{"Content-Type", "text/html", "Etag", `"x"`, "content-type"},
	{"Content-Type", "text/html", "Etag", `"x"`, "CONTENT-TYPE"},
	{"Content Type", "keep", "Content-Type", "canon", "Content-Type"},
	{"Content Type", "keep", "Content-Type", "canon", "content type"},
	{"Content Type", "keep", "Content-Type", "canon", "Content Type"},
	{"ETag", `"x"`, "x-odd", "1", "etag"},
	{"x--y", "1", "X--Y", "2", "x--y"},
	{"", "empty-key", "Date", "now", ""},
	{"a\x01b", "ctl", "ab", "clean", "a\x01b"},
	{"Range", "bytes=0-1", "If-Range", "x", "if-range"},
}

// presenceProbes are (set key, value, probe key): does the map hold the canonical form of the third
// string? `serveContent` asks exactly this to decide whether the caller already chose a Content-Type, and
// Go's answer is `_, ok := h[k]`, which is true for a key mapped to an empty slice too.
var presenceProbes = [][3]string{
	{"Content-Type", "text/html", "content-type"},
	{"Content-Type", "text/html", "Content-Type "},
	{"content-type", "text/html", "CONTENT-TYPE"},
	{"Content-Type", "", "Content-Type"},
	{"Content Type", "kept", "Content Type"},
	{"Content Type", "kept", "Content-Type"},
	{"Content Type", "", "content type"},
	{"", "empty-key", ""},
	{"Etag", `"x"`, "ETag"},
	{"a\x01b", "ctl", "a\x01b"},
	{"a\x01b", "ctl", "ab"},
	{"x--y", "1", "X--Y"},
}

// addProbes are (key1, value1, key2, value2, getKey): two `Add` calls then the read, so the append order,
// the "Get answers the first" rule and the case-folding of the *query* key are all in one cell.
var addProbes = [][5]string{
	{"Content-Type", "first", "content-type", "second", "Content-Type"},
	{"Content-Type", "first", "Content Type", "other", "Content-Type"},
	{"Content Type", "first", "content type", "second", "Content Type"},
	{"Content Type", "first", "content type", "second", "Content-Type"},
	{"ETag", `"a"`, "ETAG", `"b"`, "etag"},
	{"", "one", "", "two", ""},
	{"x--y", "1", "X--y", "2", "x--Y"},
	{"Content-Type", "first", "Content-Type", "", "content-type"},
	{"Content Type", "spaced", "Content-Type", "canon", "Content Type"},
}

func probes() ([]probe, int) {
	var out []probe
	seen := map[string]bool{}
	dupes := 0
	// The exhaustive byte loops below meet the curated lists at the degenerate names (`a\tb` is both "the
	// byte 0x09 between two letters" and a plausible wire spelling), so a repeat is dropped rather than
	// failed on: the second copy would replay the identical cell.
	add := func(kind, in string) {
		id := kind + sep + in
		if seen[id] {
			dupes++
			return
		}
		seen[id] = true
		out = append(out, probe{kind, in})
	}

	// Every single ASCII byte, alone and between two lower-case letters. Together these are the mask and
	// both case rules: `x` shows the byte's own validity, and `a`+x+`b` shows whether the fold survived a
	// rejection and whether a non-dash byte clears the "next letter is word-initial" flag.
	for b := 0; b < 128; b++ {
		add("c", string(rune(b)))
		add("c", "a"+string(rune(b))+"b")
	}
	for _, k := range keys {
		add("c", k)
	}
	for _, v := range trims {
		add("t", v)
	}
	for _, p := range headerPairs {
		add("h", strings.Join([]string{p[0], p[1], p[2]}, sep))
	}
	for _, p := range mapProbes {
		add("k", strings.Join(p[:], sep))
	}
	for _, p := range delProbes {
		add("d", strings.Join(p[:], sep))
	}
	for _, p := range addProbes {
		add("a", strings.Join(p[:], sep))
	}
	for _, p := range presenceProbes {
		add("p", strings.Join(p[:], sep))
	}
	for _, p := range getProbes {
		add("g", strings.Join(p[:], sep))
	}
	for _, p := range firstProbes {
		add("f", strings.Join(p[:], sep))
	}
	return out, dupes
}

// canonical reports what Go's `http.Header` answers for a Set then a Get, distinguishing an absent key
// from a stored empty value (MIMEHeader.Get tests `len(vv) == 0`, not the string).
func canonical(setKey, getKey, value string) string {
	h := http.Header{}
	h.Set(setKey, value)
	got, ok := h[textproto.CanonicalMIMEHeaderKey(getKey)]
	if !ok || len(got) == 0 {
		return "absent"
	}
	return "v:" + got[0]
}

// pairs renders a Header the way the ServeContent half's encPairs does: keys sorted (Go's map iteration
// order is random), one cell per value, and the values in insertion order.
func pairs(h http.Header) string {
	ks := make([]string, 0, len(h))
	for k := range h {
		ks = append(ks, k)
	}
	sort.Strings(ks)
	var out []string
	for _, k := range ks {
		for _, v := range h[k] {
			out = append(out, k+eq+v)
		}
	}
	return strings.Join(out, sep)
}

// eq separates a key from its value *inside* a cell. 0x1d is not a header field byte and not an ASCII
// space, so rsEsc always escapes it and the Rust side splits on it the same way.
const eq = "\x1d"

func answer(p probe) string {
	switch p.kind {
	case "c":
		return textproto.CanonicalMIMEHeaderKey(p.in)
	case "t":
		return textproto.TrimString(p.in)
	case "h":
		f := strings.SplitN(p.in, sep, 3)
		return canonical(f[0], f[1], f[2])
	case "k":
		f := strings.SplitN(p.in, sep, 4)
		h := http.Header{}
		h.Set(f[0], f[1])
		h.Set(f[2], f[3])
		return pairs(h)
	case "d":
		f := strings.SplitN(p.in, sep, 5)
		h := http.Header{}
		h.Set(f[0], f[1])
		h.Set(f[2], f[3])
		h.Del(f[4])
		return pairs(h)
	case "p":
		f := strings.SplitN(p.in, sep, 3)
		h := http.Header{}
		h.Set(f[0], f[1])
		_, ok := h[textproto.CanonicalMIMEHeaderKey(f[2])]
		if ok {
			return "1"
		}
		return "0"
	case "g":
		f := strings.SplitN(p.in, sep, 3)
		h := http.Header{}
		h.Set(f[0], f[2])
		return h.Get(f[1])
	case "f":
		f := strings.SplitN(p.in, sep, 5)
		h := http.Header{}
		h.Add(f[0], f[1])
		h.Add(f[2], f[3])
		return h.Get(f[4])
	case "a":
		f := strings.SplitN(p.in, sep, 5)
		h := http.Header{}
		h.Add(f[0], f[1])
		h.Add(f[2], f[3])
		vv := h[textproto.CanonicalMIMEHeaderKey(f[4])]
		if len(vv) == 0 {
			return "absent"
		}
		return strings.Join(vv, sep)
	}
	panic("unknown kind " + p.kind)
}

func TestRealTextprotoOracle(t *testing.T) {
	out := os.Getenv("EYVES_RS_OUT")
	check := os.Getenv("EYVES_RS_CHECK")
	if out == "" && check == "" {
		t.Skip("EYVES_RS_OUT / EYVES_RS_CHECK unset; this is a fixture generator")
	}

	// Guard the one thing the whole corpus rests on: the exported wrapper must agree with Go's own doc
	// comment, or a row records a stdlib bug rather than a rule.
	if got := textproto.CanonicalMIMEHeaderKey("accept-encoding"); got != "Accept-Encoding" {
		t.Fatalf("CanonicalMIMEHeaderKey(\"accept-encoding\") = %q", got)
	}

	ps, dupes := probes()
	rows := make([][3]string, 0, len(ps))
	for _, p := range ps {
		rows = append(rows, [3]string{p.kind, rsEsc(p.in), rsEsc(answer(p))})
	}

	if check != "" {
		old, err := os.ReadFile(check)
		if err != nil {
			t.Fatalf("read committed corpus: %v", err)
		}
		have := map[string]bool{}
		lines := strings.Split(string(old), "\n")
		if len(lines) == 0 || !strings.HasPrefix(lines[0], "kind,input,answer") {
			t.Fatalf("committed corpus has an unexpected header: %q", lines[0])
		}
		for _, ln := range lines[1:] {
			if ln == "" {
				continue
			}
			// kind and input are both comma-free after rsEsc, so the first comma ends the kind.
			i := strings.Index(ln, ",")
			if i < 0 {
				t.Fatalf("committed row has no comma: %q", ln)
			}
			have[ln[:i]] = true
		}
		missing := 0
		for _, r := range rows {
			if !have[r[0]+","+r[1]] {
				missing++
			}
		}
		t.Logf("committed rows: %d, this run's probes: %d, probes the corpus is missing: %d",
			len(have), len(rows), missing)
		if len(have) > len(rows) {
			t.Errorf("RT-52: the harness now runs %d probes but the committed corpus holds %d rows; "+
				"coverage shrank, which the fixture must not be allowed to do silently",
				len(rows), len(have))
		}
		if out == "" {
			return
		}
	}

	f, err := os.Create(out)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if _, err := fmt.Fprintln(f, "kind,input,answer"); err != nil {
		t.Fatal(err)
	}
	for _, r := range rows {
		if _, err := fmt.Fprintf(f, "%s,%s,%s\n", r[0], r[1], r[2]); err != nil {
			t.Fatal(err)
		}
	}
	if err := f.Sync(); err != nil {
		t.Fatal(err)
	}
	t.Logf("rows: %d (dropped %d duplicate probes)", len(rows), dupes)
}
