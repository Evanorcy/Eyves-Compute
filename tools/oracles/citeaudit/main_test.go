package main

import "testing"

// fileOf builds a fake pinned file of `lines` lines, with `sym` on line `at` (1-based).
func fileOf(path string, lines int, sym string, at int) *file {
	body := make([]string, lines)
	for i := range body {
		body[i] = "// filler"
	}
	if at >= 1 && at <= lines {
		body[at-1] = "func " + sym + "() {"
	}
	return &file{path: path, lines: body}
}

// A bare basename collides across packages - the toolchain alone has nine files named encode.go - so
// "some file has this line number" is not enough to say which one a citation means.
func TestChoosePrefersTheFileNamingTheSymbol(t *testing.T) {
	cands := []*file{
		fileOf("internal/profile/encode.go", 900, "", 0),
		fileOf("encoding/json/encode.go", 1345, "uintEncoder", 561),
	}
	got := choose(cands, citation{file: "encode.go", line: 561, sym: "uintEncoder"})
	if got == nil {
		t.Fatal("citation reported out of range")
	}
	if got.path != "encoding/json/encode.go" {
		t.Errorf("resolved to %s, which does not name uintEncoder at 561", got.path)
	}
}

// With no symbol to go on, the tie breaks by path, so two runs of the same tree agree (RT-50).
func TestChooseIsDeterministicWithoutASymbol(t *testing.T) {
	a := []*file{fileOf("b/encode.go", 10, "", 0), fileOf("a/encode.go", 10, "", 0)}
	b := []*file{fileOf("a/encode.go", 10, "", 0), fileOf("b/encode.go", 10, "", 0)}
	if x := choose(a, citation{line: 5}); x.path != "a/encode.go" {
		t.Errorf("first-order input resolved to %s", x.path)
	}
	if y := choose(b, citation{line: 5}); y.path != "a/encode.go" {
		t.Errorf("reversed-order input resolved to %s", y.path)
	}
}

// No candidate reaches the cited line, so the citation is out of range wherever it points.
func TestChooseRejectsWhenNoFileIsLongEnough(t *testing.T) {
	cands := []*file{fileOf("a/x.go", 3, "", 0), fileOf("b/x.go", 4, "sym", 2)}
	if got := choose(cands, citation{file: "x.go", line: 9, sym: "sym"}); got != nil {
		t.Errorf("resolved to %s at a line no candidate has", got.path)
	}
}

// A range citation must fit whole, not just its start.
func TestChooseChecksTheEndOfARange(t *testing.T) {
	cands := []*file{fileOf("a/y.go", 20, "", 0)}
	if got := choose(cands, citation{line: 10, end: 30}); got != nil {
		t.Errorf("range 10-30 accepted against a 20-line file")
	}
}

func TestWindowSpelledRangeWins(t *testing.T) {
	if lo, hi := window(citation{line: 7, end: 12}); lo != 7 || hi != 12 {
		t.Errorf("got %d-%d", lo, hi)
	}
	if lo, hi := window(citation{line: 7}); lo != 7 || hi != 9 {
		t.Errorf("bare line gave %d-%d, want the two following lines included", lo, hi)
	}
}

// parseOne reads a single doc line the way a repository line would be read.
func parseOne(t *testing.T, line string) []citation {
	t.Helper()
	var out []citation
	if n := parseLine("x.rs", 1, line, &out); n != len(out) {
		t.Fatalf("parseLine counted %d, produced %d", n, len(out))
	}
	return out
}

// A sentence may name two declarations and then give both their lines: "`a` and `b` (f.go:10 / :40)".
// The name nearest in front of a citation is not always the one that citation describes, so any name
// the sentence put forward counts as satisfying it.
func TestSatisfiedByAnyNameTheSentencePutForward(t *testing.T) {
	cits := parseOne(t, "// `seedMetaFingerprints` and `diffMeta` (store_meta.go:339 / :369) consume this list")
	if len(cits) != 1 {
		t.Fatalf("got %d citations, want the one Go citation", len(cits))
	}
	c := cits[0]
	// 339 is where seedMetaFingerprints is declared; diffMeta lives further down and is cited by the
	// bare ":369", which carries no file name of its own.
	on339 := fileOf("internal/config/store_meta.go", 400, "seedMetaFingerprints", 339)
	if !satisfies(on339, c) {
		t.Errorf("339 rejected although it declares one of the two names in the sentence")
	}
	unrelated := fileOf("internal/config/other.go", 400, "", 0)
	if satisfies(unrelated, c) {
		t.Errorf("a line naming neither seedMetaFingerprints nor diffMeta was accepted")
	}
}

// A name governs a citation only while nothing else is quoted between them. "lives in `config` as
// `enc:v1:` ciphertext — `api/kms.go:299`" is about the ciphertext format, and `config` is not a claim
// about what sits on kms.go:299; demanding it there invents a defect.
func TestGoverningNamesStopAtAnotherQuotedSpan(t *testing.T) {
	cits := parseOne(t, "// material lives in `config` as `enc:v1:` — `api/kms.go:299` calls it")
	if len(cits) != 1 {
		t.Fatalf("got %d citations, want 1", len(cits))
	}
	if len(cits[0].syms) != 0 {
		t.Errorf("governing names %v reach across a quoted span", cits[0].syms)
	}
}

// A name from the previous sentence does not govern this one either.
func TestGoverningNamesStopAtASentenceEnd(t *testing.T) {
	cits := parseOne(t, "// `nodeRowKey` is store_cells.go:170. `containerRowKey` sits at store_cells.go:392")
	if len(cits) != 2 {
		t.Fatalf("got %d citations, want 2", len(cits))
	}
	if len(cits[1].syms) != 1 || cits[1].syms[0] != "containerRowKey" {
		t.Errorf("second citation governed by %v, want only containerRowKey", cits[1].syms)
	}
}

// The whole name list decides which colliding file a citation means, not just the name closest to it.
func TestChooseAcceptsTheNonNearestName(t *testing.T) {
	cits := parseOne(t, "// `jsonKey` and `jsonSecretKey` (store_meta.go:131) hash their key first")
	if len(cits) != 1 {
		t.Fatalf("got %d citations, want 1", len(cits))
	}
	c := cits[0]
	cands := []*file{
		fileOf("a/store_meta.go", 400, "", 0),          // in range, names neither
		fileOf("b/store_meta.go", 400, "jsonKey", 131), // names the farther of the two
	}
	got := choose(cands, c)
	if got == nil {
		t.Fatal("resolved to nothing, want the file declaring jsonKey on the cited line")
	}
	if got.path != "b/store_meta.go" {
		t.Errorf("resolved to %s, want the file declaring jsonKey on the cited line", got.path)
	}
}

// A lost harness is a citation that can never resolve. Listing it is the honest way to keep `-strict`
// usable as a gate: the entry records which claim is unverifiable, and a *different* line in the same
// dead file must not be absorbed by it.
func TestPartitionGoneMatchesFileAndLine(t *testing.T) {
	list := []citation{
		{file: "internal/api/rustoracle_test.go", line: 119},
		{file: "internal/api/rustoracle_test.go", line: 120},
		{file: "internal/config/config.go", line: 10},
	}
	rest, gone := partitionGone(list, map[string]bool{"internal/api/rustoracle_test.go:119": true})
	if len(gone) != 1 || gone[0].line != 119 {
		t.Errorf("demoted %d entries, want only the 119 one", len(gone))
	}
	if len(rest) != 2 {
		t.Errorf("kept %d citations, want the two not on the list", len(rest))
	}
}

func TestGoneSetParsesCommentsAndBlankLines(t *testing.T) {
	set := parseGone("# a note\n\ninternal/api/rustoracle_test.go:119\n")
	if len(set) != 1 || !set["internal/api/rustoracle_test.go:119"] {
		t.Errorf("parsed %v", set)
	}
}
