package main

// RS-07g oracle: the real `net/http.DetectContentType`, called for real.
//
// SPDX-License-Identifier: Apache-2.0
//
// This is the generator for crates/eyves-core/tests/sniff.csv, the corpus replayed by
// tests/stdlib_corpus.rs::detect_content_type_matches_go. Unlike the RS-08a oracle this one needs no
// upstream tree at all: `DetectContentType` is exported, and it is the *standard library* whose behaviour
// is being pinned (sniff.go, identical in go1.25.0 and go1.26.11 - checked with diff, because RS-07f
// learned the hard way that a stdlib table can move between toolchains).
//
// Run (twice, and compare the two outputs byte for byte - RT-50):
//
//	cd tools/oracles/sniff && GOTOOLCHAIN=go1.26.11 GOPROXY=off \
//	  EYVES_RS_OUT=/tmp/sniff.run1.csv /usr/local/go/bin/go test . -run TestRealSniffOracle -count=1
//	# again with /tmp/sniff.run2.csv, then cmp, then copy to the corpus path.
//
// To check a committed corpus against the probes this file actually runs (it must not shrink):
//
//	EYVES_RS_CHECK=<checkout>/crates/eyves-core/tests/sniff.csv go test . -run TestRealSniffOracle

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"net/http"
	"os"
	"sort"
	"strings"
	"testing"
)

// rsEsc writes a cell the Rust unescape_cell decoder reads back byte-exactly: backslash, every control
// byte, every byte >= 0x80, and the two CSV-significant characters are escaped, so no cell ever needs
// quoting. Same convention as tools/oracles/subpath_oracle_test.go.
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

// mixed flips the case of every second letter, so a port that folds the whole pattern (rather than only
// the pattern's A..Z bytes, which is what sniff.go:246 does) cannot pass.
func mixed(s string) string {
	out := []byte(s)
	up := false
	for i, c := range out {
		if 'a' <= c && c <= 'z' && up {
			out[i] = c - 32
		} else if 'A' <= c && c <= 'Z' && !up {
			out[i] = c + 32
		}
		up = !up
	}
	return string(out)
}

func buildProbes() [][]byte {
	var out [][]byte
	add := func(s string) { out = append(out, []byte(s)) }
	addb := func(b []byte) { out = append(out, b) }

	// ---- htmlSig: pattern x leading whitespace x next byte x case -------------------------------
	//
	// Three rules meet here and each is observable only against the others: the scan starts at
	// firstNonWS (so leading whitespace is allowed), the comparison folds *data* bytes only where the
	// pattern byte is A..Z, and the byte after the pattern must be 0xTT (' ' or '>').
	htmlPats := []string{
		"<!DOCTYPE HTML", "<HTML", "<HEAD", "<SCRIPT", "<IFRAME", "<H1", "<DIV", "<FONT", "<TABLE",
		"<A", "<STYLE", "<TITLE", "<B", "<BODY", "<BR", "<P", "<!--",
	}
	leadWS := []string{"", " ", "\t", "\n", "\x0c", "\r"}
	for _, p := range htmlPats {
		for _, w := range leadWS {
			// A tag-terminating byte after the pattern, then content.
			for _, tt := range []string{">", " ", "\n", "x", "\x00", "\t"} {
				add(w + p + tt + "<body>")
			}
			// No byte at all after the pattern: len(data[firstNonWS:]) < len(h)+1 refuses it.
			add(w + p)
			// Only the pattern, case-folded two ways.
			add(strings.ToLower(p) + ">")
			add(mixed(p) + ">")
			// The pattern as a prefix of a longer token, which is the shape that separates 0xTT from
			// "any byte": "<PARAM" and "<BODYBUILDERTAG" must not be HTML.
			add(p + "MM")
			// A non-whitespace byte ahead of the pattern, which moves firstNonWS off zero and so off
			// the pattern's own offset.
			add("z" + p + ">")
		}
	}

	// ---- the xml maskedSig, the only one with skipWS -------------------------------------------
	for _, w := range leadWS {
		for _, s := range []string{"<?xml", "<?xml ", "<?xml>", "<?xmlx", "<?xm", "<?XML ", "<?xml\n",
			"<? xml", "<?xmlversion", "\xef\xbb\xbf<?xml"} {
			add(w + s)
			add(w + s + "<a/>")
		}
	}

	// ---- exactSig members, each whole / truncated / preceded by whitespace / extended ---------
	exacts := []string{
		"%PDF-", "%!PS-Adobe-", "\x00\x00\x01\x00", "\x00\x00\x02\x00", "BM", "GIF87a", "GIF89a",
		"\x89PNG\x0d\x0a\x1a\x0a", "\xff\xd8\xff", "\x1a\x45\xdf\xa3", "\x00\x01\x00\x00", "OTTO",
		"ttcf", "wOFF", "wOF2", "\x1f\x8b\x08", "PK\x03\x04", "Rar!\x1a\x07\x00",
		"Rar!\x1a\x07\x01\x00", "\x00\x61\x73\x6d",
	}
	for _, e := range exacts {
		add(e)
		add(e + "rest")
		if len(e) > 1 {
			add(e[:len(e)-1])
		}
		add(" " + e)
		add("\x00" + e)
		add(strings.ToLower(e))
		add(strings.ToUpper(e))
	}
	// The pairs whose order in sniffSignatures is the whole answer.
	add("\x00\x00\x01\x00") // image/x-icon
	add("\x00\x01\x00\x00") // font/ttf
	add("\x00\x00\x02\x00") // image/x-icon
	add("\x00\x00\x00\x00") // neither: 0x00 fails textSig, so octet-stream
	add("PK\x03\x04")
	add("PK\x05\x06") // not the zip signature
	add("PK\x03")
	add("Rar!\x1a\x07\x01")
	add("Rar!\x1a\x07\x02")
	add("wOF2\x00\x01")
	add("wOF3")

	// ---- UTF BOMs, and the near misses that a length-4 maskedSig turns into text --------------
	for _, s := range []string{
		"\xfe\xff\x00\x00", "\xfe\xff", "\xfe\xff\x01\x00", "\xfe\xff\x00\x01",
		"\xff\xfe\x00\x00", "\xff\xfe", "\xff\xfe\x00\x01", "\xff\xfe\x41\x00",
		"\xef\xbb\xbf\x00", "\xef\xbb\xbf", "\xef\xbb\xbf\x41", "\xef\xbb",
		"\xef\xbb\xbf" + "hello", " \xef\xbb\xbf\x00", "\xfe\xff\x00",
	} {
		add(s)
		add(s + strings.Repeat("A", 40))
	}

	// ---- RIFF / FORM / ID3 / OggS / MThd masked signatures -----------------------------------
	for _, body := range []string{
		"RIFF\x00\x00\x00\x00WEBPVP", "RIFF\xff\xff\xff\xffWEBPVP", "RIFF\x00\x00\x00\x00WEBPxX",
		"RIFF\x00\x00\x00\x00WEBP", "RIFF\x00\x00\x00\x00AVI ", "RIFF\x00\x00\x00\x00AVI\x00",
		"RIFF\x00\x00\x00\x00WAVE", "RIFF\x00\x00\x00\x00wave", "RIFF\x00\x00\x00WAVE",
		"FORM\x00\x00\x00\x00AIFF", "FORM\x00\x00\x00\x00aiff", "FORM\x00\x00\x00AIFF",
		"ID3\x04\x00", "ID3\x00", "ID4\x00", "ID3",
		"OggS\x00\x02", "OggS\x01\x02", "OggS", "MThd\x00\x00\x00\x06\x00\x01",
		"MThd\x00\x00\x00\x07", "MThd\x00\x00\x06", "RIFF\x00\x00\x00\x00",
	} {
		add(body)
		add(body + "tail")
		if len(body) > 2 {
			add(body[:len(body)-1])
		}
		add(" " + body)
	}

	// ---- the EOT pattern: 34 NULs and then LP, which is 36 bytes long ------------------------
	zeros := func(n int) string { return strings.Repeat("\x00", n) }
	for _, s := range []string{
		zeros(34) + "LP", zeros(34) + "Lp", zeros(34) + "lp", zeros(34) + "L",
		zeros(33) + "LP", zeros(35) + "LP", zeros(34) + "LP\x00\x00", "A" + zeros(34) + "LP",
		zeros(36), zeros(34) + "LP" + strings.Repeat("B", 30),
	} {
		addb([]byte(s))
	}

	// ---- mp4Sig: the one rule that reads an integer out of the data --------------------------
	//
	// boxSize drives three guards (length, %4, and the loop bound) and st == 12 is skipped, so the
	// major-brand bytes must never be read as a brand.
	for _, boxSize := range []int{0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 14, 18, 512, 513, 600} {
		for _, ftyp := range []string{"ftyp", "FTYP", "ftypx", "ftyp\x00"} {
			for _, total := range []int{boxSize, boxSize + 8, 12, 11} {
				if total < 12 {
					if total < 0 {
						continue
					}
					b := make([]byte, total)
					if total >= 8 {
						binary.BigEndian.PutUint32(b[:4], uint32(boxSize))
						copy(b[4:], ftyp)
					} else if total >= 4 {
						binary.BigEndian.PutUint32(b[:4], uint32(boxSize))
					}
					addb(b)
					continue
				}
				b := make([]byte, total)
				binary.BigEndian.PutUint32(b[:4], uint32(boxSize))
				copy(b[4:], ftyp)
				addb(b)
				// mp4 at each candidate st, including st == 12 (skipped) and past the box.
				for _, st := range []int{8, 12, 16, 20, 24, 28} {
					if st+3 <= total {
						c := make([]byte, total)
						copy(c, b)
						copy(c[st:], "mp4")
						addb(c)
						c2 := make([]byte, total)
						copy(c2, b)
						copy(c2[st:], "Mp4")
						addb(c2)
					}
				}
			}
		}
	}

	// ---- textSig: one probe per byte value, which is what pins the reject set ----------------
	for i := 0; i < 256; i++ {
		addb([]byte("AB" + string(rune(0)) + string([]byte{byte(i)}) + "rest of the document"))
		addb(append([]byte{byte(i)}, []byte("plain text follows")...))
	}
	// The boundaries of the four rejected ranges, and the bytes just outside them.
	for _, b := range []byte{0x00, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x19, 0x1a, 0x1b,
		0x1c, 0x1f, 0x20, 0x7f, 0x80, 0xff} {
		addb([]byte{'A', b, 'B'})
		addb([]byte{b})
	}
	// Invalid UTF-8 is still text to Go: it never validates, it only rejects control bytes.
	for _, s := range []string{"\xff\xfe", "\xc3", "\xed\xa0\x80", "\xf4\x90\x80\x80",
		"中文", "x\x80y", "\x80", "\xc2\x80", "a\xff"} {
		addb([]byte(s))
		addb([]byte(s + " text"))
	}

	// ---- the 512-byte window -----------------------------------------------------------------
	//
	// Everything past sniffLen is invisible, so a control byte at 512 must not change the answer while
	// one at 511 must.
	for _, at := range []int{0, 1, 34, 100, 510, 511, 512, 513, 600, 1023} {
		for _, bad := range []byte{0x00, 0x0b, 0x1c} {
			b := []byte(strings.Repeat("A", at) + string([]byte{bad}) + strings.Repeat("A", 200))
			addb(b)
		}
		addb([]byte(strings.Repeat("A", at) + "\x00" + strings.Repeat("\xff", 40)))
	}
	addb([]byte(strings.Repeat(" ", 600) + "<HTML>")) // firstNonWS past the window
	addb([]byte(strings.Repeat(" ", 511) + "<HTML>")) // firstNonWS inside it
	// The deciding byte at a known offset: `<HTML`'s tag-terminator lands at index at+5, so at == 506 is
	// the last offset the window can still see and at == 507 the first it cannot. A port that sniffs 511
	// bytes, or 513, gets one of these two wrong.
	for _, at := range []int{504, 505, 506, 507, 508, 511, 512} {
		addb([]byte(strings.Repeat("A", at) + "<HTML>" + strings.Repeat("A", 20)))
	}
	addb([]byte("<HTML>" + strings.Repeat("\x00", 600))) // html wins before text is consulted
	addb([]byte(strings.Repeat("\x00", 512) + "AB"))     // all NULs inside the window
	addb([]byte(strings.Repeat("A", 512)))               // exactly the window
	addb([]byte(strings.Repeat("A", 513)))               // one over
	addb(append([]byte("\xff\xd8\xff"), bytes.Repeat([]byte("A"), 1000)...))

	// ---- the table order, made observable ----------------------------------------------------
	//
	// `sniffSignatures` is an ordered list, and the EOT entry's mask is 34 don't-care bytes before
	// "LP" - which means it overlaps most of what comes after it and almost nothing before it. A port
	// that sorted this list, or moved the EOT rule, would still answer every other probe correctly.
	// These rows are what makes that a test failure rather than a silent change.
	for _, head := range []string{
		"\x00\x01\x00\x00", // font/ttf: after EOT in the list, so EOT must win
		"OTTO", "ttcf", "wOFF", "wOF2",
		"\x1f\x8b\x08", "PK\x03\x04", "Rar!\x1a\x07\x00", "Rar!\x1a\x07\x01\x00",
		"\x00\x61\x73\x6d", // application/wasm
		"\x1a\x45\xdf\xa3", // video/webm: immediately before EOT
		"\x00\x00\x01\x00", // image/x-icon: before EOT, so it must win
		"\x00\x00\x02\x00", "BM", "GIF87a", "%PDF-", "%!PS-Adobe-",
		"\x89PNG\x0d\x0a\x1a\x0a", "\xff\xd8\xff",
	} {
		// Pad so that bytes 34..36 are "LP", which is what the EOT pattern looks at, and keep the
		// whole thing free of the bytes textSig rejects so a miss would land on text, not octet.
		pad := 34 - len(head)
		if pad < 0 {
			pad = 0
		}
		probe := head + strings.Repeat("A", pad) + "LP"
		addb([]byte(probe[:36]))
		addb([]byte(probe))
		addb([]byte(probe + " more text"))
	}
	// The same overlap from the other side: an mp4 box big enough to carry an EOT-shaped tail. mp4Sig is
	// entry 38 and the EOT rule is 40, so mp4 must win here; a port that put the font rules first would
	// answer application/vnd.ms-fontobject. Bytes 34 and 35 of the probe are the EOT pattern's only
	// non-wildcard pair.
	for _, size := range []int{12, 16, 20, 24, 28, 32, 36, 40, 52} {
		body := []byte("ftypmp42")
		for len(body) < size-4 {
			body = append(body, 'A')
		}
		if size >= 36 {
			body[30], body[31] = 'L', 'P'
		}
		addb(append([]byte{byte(size >> 24), byte(size >> 16), byte(size >> 8), byte(size)}, body...))
		// Declared larger than what is there, which is the `len(data) < boxSize` arm.
		if size >= 36 {
			addb(append([]byte{0, 0, byte((size + 4) >> 8), byte(size + 4)}, body...))
		}
	}
	// "<A" is ninth in the list and "<BODY" thirteenth: a body tag must not be reported as an <A>.
	add("<BODY>")
	add("<BR>")
	add("<B>")
	add("<H1>")
	add("<HEAD>")

	// ---- degenerate lengths ------------------------------------------------------------------
	add("")
	for n := 1; n <= 5; n++ {
		add("<HT")
		add(strings.Repeat("\x00", n))
		add(strings.Repeat(" ", n))
		add(strings.Repeat("A", n))
		add("\x00\x01\x00")
		add("wOF")
		add("BM")
	}

	// Deduplicate: several of the loops above meet at the degenerate lengths, and a corpus with the
	// same probe twice buys nothing but a bigger file.
	sort.SliceStable(out, func(i, j int) bool {
		return strings.Compare(string(out[i]), string(out[j])) < 0
	})
	var uniq [][]byte
	for i, p := range out {
		if i > 0 && bytes.Equal(p, uniq[len(uniq)-1]) {
			continue
		}
		uniq = append(uniq, p)
	}
	return uniq
}

func TestRealSniffOracle(t *testing.T) {
	out := os.Getenv("EYVES_RS_OUT")
	check := os.Getenv("EYVES_RS_CHECK")
	if out == "" && check == "" {
		t.Skip("EYVES_RS_OUT / EYVES_RS_CHECK unset; this is a fixture generator")
	}

	probes := buildProbes()
	rows := make([][2]string, 0, len(probes))
	seen := map[string]bool{}
	for _, p := range probes {
		if seen[string(p)] {
			t.Fatalf("probe list holds %q twice", rsEsc(string(p)))
		}
		seen[string(p)] = true
		ct := http.DetectContentType(p)
		if !strings.Contains(ct, "/") {
			t.Fatalf("DetectContentType returned a value that is not a media type: %q", ct)
		}
		rows = append(rows, [2]string{rsEsc(string(p)), ct})
	}

	if check != "" {
		old, err := os.ReadFile(check)
		if err != nil {
			t.Fatalf("read committed corpus: %v", err)
		}
		have := map[string]bool{}
		lines := strings.Split(string(old), "\n")
		if len(lines) == 0 || !strings.HasPrefix(lines[0], "probe,ct") {
			t.Fatalf("committed corpus has an unexpected header: %q", lines[0])
		}
		for _, ln := range lines[1:] {
			if ln == "" {
				continue
			}
			i := strings.LastIndex(ln, ",")
			if i < 0 {
				t.Fatalf("committed row has no comma: %q", ln)
			}
			have[ln[:i]] = true
		}
		missing := 0
		for _, r := range rows {
			if !have[r[0]] {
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
	if _, err := fmt.Fprintln(f, "probe,ct"); err != nil {
		t.Fatal(err)
	}
	for _, r := range rows {
		if _, err := fmt.Fprintf(f, "%s,%s\n", r[0], r[1]); err != nil {
			t.Fatal(err)
		}
	}
	if err := f.Sync(); err != nil {
		t.Fatal(err)
	}
	t.Logf("rows: %d", len(rows))
}
