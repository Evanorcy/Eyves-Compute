package api

// RS-08a oracle, vendored. This is the generator for eyves-http/tests/subpath.csv.
//
// SPDX-License-Identifier: Apache-2.0
//
// It is NOT part of the Rust port and it is NOT compiled by `cargo test`: it is Go, and it only runs
// from inside package api, because all eight helpers it calls
// (ipamSubPath, parseNetworkIDPath, networkIDFromPath, splitNodeSubPath, apiKeyIDFromPath,
// adminPathRest, adminIDFromPath, subUserAPIKeyIDFromPath) are unexported in the upstream snapshot
// (RT-24 - a transcription of the source is a second opinion, not an answer).
//
// Why it lives here rather than only in the snapshot: the RS-07a-f harnesses were kept in
// /tmp/eyves-impl/refbackend and that scratch tree is gone, so those corpora can be replayed but no
// longer regenerated (RT-52). A generator that lives in a temp directory is a generator that does not
// exist. This file is therefore committed, and the copy in the snapshot is a checkout of it.
//
// Run (twice, and compare the two outputs byte for byte - RT-50):
//
//	cp tools/oracles/subpath_oracle_test.go \
//	  $SNAPSHOT/backend/internal/api/zz_rs08_oracle_test.go
//	cd $SNAPSHOT/backend
//	GOTOOLCHAIN=go1.26.11 GOPROXY=off EYVES_RS_OUT=/tmp/subpath.run1.csv \
//	  go test ./internal/api -run TestRealSubPathOracle -count=1
//	# again with /tmp/subpath.run2.csv, then:
//	cmp /tmp/subpath.run1.csv /tmp/subpath.run2.csv
//	cp /tmp/subpath.run1.csv <checkout>/crates/eyves-http/tests/subpath.csv
//
// $SNAPSHOT is EyvesCloud v3.6.37 at commit 70ccdae. Verified on 2026-12-25: two runs byte-identical,
// and equal to the committed corpus (1,725 rows).

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
	"testing"
)

// rsEsc writes a cell the Rust unescape_cell decoder reads back byte-exactly. Backslash, every control
// byte, every byte >= 0x80, and the two CSV-significant characters (comma, double quote) are escaped, so
// no cell ever needs quoting and a probe holding a comma cannot shift the columns.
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

func TestRealSubPathOracle(t *testing.T) {
	out := os.Getenv("EYVES_RS_OUT")
	if out == "" {
		t.Skip("EYVES_RS_OUT unset; this is a fixture generator")
	}

	// Each helper is applied to prefix + p for these p, so one table covers the collection form
	// (p == ""), the bare-resource form (p == "P"), the action form (p == "P/action") and the deep,
	// empty-segment, traversal and non-UTF-8 forms the panel's handlers never build but a client can.
	paths := []string{
		"", "/", "//", "/x", "/x/", "x",
		"P", "P/", "P//", "P/a", "P/a/", "P/a//", "P/a/b", "P/a/b/c", "P///a",
		"/P", "//P/a", "P/x/failover", "x/failover", "/failover", "failover",
		"failover/x", "x/failovers", "x//failover", "x/failover/", "x/Failover",
		// the prefix appearing again inside the remainder, which the double-TrimPrefix helpers strip twice
		"Q/api/v1/admins/x", "Q/api/admins/x", "api-keys/api/v1/api-keys/x",
		"nodes/api/nodes/x", "/api/nodes/x", "/api/nodes/x/disks", "/api/nodes//x",
		"/api/nodes/x/", "/api/nodes/x//disks", "/api/nodes", "/api/nodes/", "/apix/nodes/x",
		"/API/NODES/x", "/api/Nodes/x",
		// one alias prefix directly behind the other, which is the only shape where the order of the two
		// TrimPrefix calls at apikey.go:94-95 and admins.go:112-113 can be observed at all
		"/api/v1/api-keys/x", "/api/v1/api-keys/", "/api/api-keys/x",
		"/api/admins/x", "/api/admins/", "/api/v1/admins/x",
		"/api/sub-user/api-keys/x", "/api/vpcs/x", "/api/ipam/segments/x",
		// shapes ServeMux would normally have redirected, which the helpers still have to answer
		"..", "../etc/passwd", "x/../../etc", "%2e%2e/x", "x/%2f", `x\y`, "x y", "x\ty",
		"x,z", `x"z`, "x'z", "x;z", "x|y", "x?y", "x#y", "x%00", "x\x00y",
		// non-ASCII, including the byte sequences a Rust String cannot hold
		"中文", "x/中文", "x/İ", "x/​", "xÀ", "\xff\xfe", "\xc3",
		"\xed\xa0\x80", "\xf4\x90\x80\x80",
	}

	type row struct {
		helper, arg, prefix, a, b, c string
	}
	var rows []row

	add := func(h, path, prefix, a, b, cc string) {
		rows = append(rows, row{h, rsEsc(path), rsEsc(prefix), a, b, cc})
	}

	for _, prefix := range []string{"/api/vpcs/", "/api/ipam/segments/", "/api/ipam/groups/"} {
		for _, p := range paths {
			path := prefix + p
			id, action := ipamSubPath(path, prefix)
			add("ipamSubPath", path, prefix, rsEsc(id), rsEsc(action), "")
			// The guard arm: the same path against a prefix it does not carry.
			id, action = ipamSubPath(path, "/api/other/")
			add("ipamSubPathMiss", path, "/api/other/", rsEsc(id), rsEsc(action), "")
		}
	}
	for _, p := range paths {
		path := "/api/ip-groups/" + p
		id, failover, ok := parseNetworkIDPath(path, "/api/ip-groups/")
		add("parseNetworkIDPath", path, "/api/ip-groups/", rsEsc(id),
			strconv.FormatBool(failover), strconv.FormatBool(ok))
		add("networkIDFromPath", path, "/api/ip-groups/", rsEsc(networkIDFromPath(path, "/api/ip-groups/")), "", "")
	}
	for _, prefix := range []string{"/api/regions/", "/api/isos/"} {
		for _, p := range paths {
			path := prefix + p
			add("networkIDFromPath", path, prefix, rsEsc(networkIDFromPath(path, prefix)), "", "")
		}
	}
	for _, p := range paths {
		for _, path := range []string{"/api/nodes/" + p, p, "/api/v1/nodes/" + p} {
			id, rest, ok := splitNodeSubPath(path)
			add("splitNodeSubPath", path, "", rsEsc(id), rsEsc(rest), strconv.FormatBool(ok))
		}
	}
	for _, p := range paths {
		for _, path := range []string{
			"/api/api-keys/" + p,
			"/api/v1/api-keys/" + p,
			"/api/api-keys/api/v1/api-keys/" + p,
		} {
			add("apiKeyIDFromPath", path, "", rsEsc(apiKeyIDFromPath(path)), "", "")
		}
	}
	for _, p := range paths {
		for _, path := range []string{
			"/api/v1/admins/" + p,
			"/api/admins/" + p,
			"/api/v1/admins/api/admins/" + p,
		} {
			add("adminPathRest", path, "", rsEsc(adminPathRest(path)), "", "")
			add("adminIDFromPath", path, "", rsEsc(adminIDFromPath(path)), "", "")
		}
	}
	for _, p := range paths {
		path := "/api/sub-user/api-keys/" + p
		add("subUserAPIKeyIDFromPath", path, "", rsEsc(subUserAPIKeyIDFromPath(path)), "", "")
	}

	sort.SliceStable(rows, func(i, j int) bool {
		if rows[i].helper != rows[j].helper {
			return rows[i].helper < rows[j].helper
		}
		if rows[i].arg != rows[j].arg {
			return rows[i].arg < rows[j].arg
		}
		return rows[i].prefix < rows[j].prefix
	})

	f, err := os.Create(out)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if _, err := fmt.Fprintln(f, "helper,enc,prefix,a,b,c"); err != nil {
		t.Fatal(err)
	}
	for _, r := range rows {
		if _, err := fmt.Fprintf(f, "%s,%s,%s,%s,%s,%s\n", r.helper, r.arg, r.prefix, r.a, r.b, r.c); err != nil {
			t.Fatal(err)
		}
	}
	if err := f.Sync(); err != nil {
		t.Fatal(err)
	}
	t.Logf("rows: %d", len(rows))
}
