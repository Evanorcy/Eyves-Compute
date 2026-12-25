package main

// RS-07i oracle: the decision layer *around* net/http.ServeContent, called for real.
//
// SPDX-License-Identifier: Apache-2.0
//
// RS-07h ported `serveContent` - the bytes, the ranges, the conditional statuses. This file records
// what `serveFile` does before and instead of reaching it, plus the three pure helpers it calls, and
// it does so through exported stdlib only, so the harness needs no upstream tree (the RS-07 lesson,
// RT-52: a generator that needs a scratch checkout is a generator that will be deleted).
//
// The corpora this writes and the tests that replay them:
//
//	filepath_split.csv    crates/eyves-core/tests/    eyves_core::gofilepath::split
//	fs_valid_path.csv     crates/eyves-core/tests/    eyves_core::gofs::{valid_path, localize}
//	dir_open.csv          crates/eyves-http/tests/    eyves_http::servefile::dir_open
//	fs_open.csv           crates/eyves-http/tests/    eyves_http::servefile::MapTree::open
//	serve_file.csv        crates/eyves-http/tests/    eyves_http::servefile::{serve_file, serve_file_fs, file_server_fs, dir_list}
//	serve_file_tree.csv   crates/eyves-http/tests/    the input side of the four rows above
//
// **`serve_file_tree.csv` is inputs, not answers.** The Go side builds each tree twice - once as a
// `fstest.MapFS` and once as a real directory under `$TMPDIR` - and the Rust replaying test builds the
// same two from the same file. Nobody hand-copied a layout, which is the only reason the `dir_open`
// half (a real filesystem, because `mapOpenError` consults `os.Stat`) is the same experiment as the
// MapFS half. `kind` is one of `file`, `dir`, `errnotexist`, `errperm`, `errother`; the last three
// exist only in the MapFS build, where a wrapper can answer with a chosen error, and are skipped on
// disk. As root a chmod cannot produce `fs.ErrPermission`, which is why the permission arm needs the
// wrapper rather than the mode bits.
//
// **A fault path is listed twice, once as `file` and once as `err*`, so a row is keyed by
// `(tree, path, kind)` and not by `(tree, path)`.** That is the fixture, not a duplication to
// collapse: `t4`'s `perm.txt` is a real file on disk *and* a name the MapFS refuses, which is the
// whole difference between `http.Dir` going to the operating system and `http.FS` going to a
// wrapper. The Rust replay must therefore read `file` and `dir` rows as the on-disk tree, and *all*
// rows as the MapFS - registering an `err*` row as the shadowing fault for a name its `file` row
// already put in the map. A replay that treats the two rows as a conflict, or that lets the `err*`
// row delete the entry, loses both the 403 and the 500 arms it is trying to pin.
//
// **`time.Local = time.UTC` and fixed modtimes are part of the fixture.** Every mtime below is a whole
// number of seconds since the epoch, chosen once, so `Last-Modified` is reproducible from the sidecar
// alone; `fstest.MapFS` hands out zero `time.Time` for directories it synthesises from a prefix, which
// is a probe of `setLastModified`'s skip and not an accident.
//
// **The MIME mask is required, exactly as in tools/oracles/servecontent.** Rows here reach
// `mime.TypeByExtension` through `serveContent`, and RS-07f ported the built-in table on purpose:
//
//	cd tools/oracles/servefile
//	for d in /tmp/rs07i.a /tmp/rs07i.b; do unshare -rm bash -c '
//	  for f in /usr/local/share/mime/globs2 /usr/share/mime/globs2 \
//	           /etc/mime.types /etc/apache2/mime.types /etc/apache/mime.types \
//	           /etc/httpd/conf/mime.types; do
//	    [ -f "$f" ] && mount --bind /dev/null "$f"; done
//	  cd /root/eyves-vm/tools/oracles/servefile
//	  GOTOOLCHAIN=go1.26.11 GOPROXY=off EYVES_RS_OUT=$1 /usr/local/go/bin/go test . -count=1' _ $d; done
//
// Run the same command with `EYVES_RS_CHECK=<checkout>/crates/eyves-core/tests:<checkout>/crates/eyves-http/tests`
// instead of `EYVES_RS_OUT` to audit a committed corpus: it reports probes the file lacks and cells whose
// answer moved.
//
// **`dirList`'s body is recorded, so this card ports it.** Fifteen rows answer a directory whose URL path
// already ends in a slash and which holds no `index.html`, and their `sent` cell is the listing. That is
// deliberate rather than an oversight to carve out: the panel never renders one (`server.go:636-639`
// sends every directory to `serveSPAIndex`), but a corpus with a placeholder in those cells would let the
// Rust port take the *arm* correctly and render anything, which is the kind of hole a card named after the
// dispatch layer should not leave. `t1` carries the names that make the listing worth reading - HTML
// escapes for `"` `&` `<`, a non-ASCII name, a name holding a space, and `z-dir` beside `z-dir.txt` to
// tell "sorted by name, slash appended after" apart from "sorted by the printed string", which differ
// because `.` is 0x2e and `/` is 0x2f.
//
// The three handlers probed are the three the panel can reach: `fs` is `http.FileServerFS`, which is what
// `server.go:613` builds (there as `http.FileServer(http.FS(sub))`, and `FileServerFS` is defined as
// exactly that), `sfs` is `http.ServeFileFS`, and `sf` is `http.ServeFile` - the last being
// `custom_image_upload.go:91`'s image download, and the only one that calls `filepath.Split`.

import (
	"errors"
	"fmt"
	"io"
	"io/fs"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"testing/fstest"

	"path/filepath"
	"sort"
	"strings"
	"testing"
	"time"
)

// trees is the whole input side of the file-system corpora. Seconds since the epoch, never a
// "now", so a re-run years from now records the same Last-Modified.
var trees = map[string][]node{
	"t0": nil,
	"t1": {
		f("a.txt", "hello", 1600000000),
		f("index.html", "TOPLEVEL", 1600000100),
		// `sub` is declared, not merely a prefix: the `sf` mode lists it, and a directory that exists
		// only because a file was written under it carries its creation mtime on disk. Two independent
		// runs of this harness showed that as two `Last-Modified` cells differing by two seconds, which
		// is the whole argument for stamping every directory a row can reach.
		d("sub", 1600000210),
		f("sub/b.html", "<b>x</b>", 1600000200),
		f("sub/keep/index.html", "NESTED", 1600000300),
		// The seven names below exist for `dirList`, whose body these corpora do record (15 rows as
		// delivered). A listing is an escaping and ordering surface, not a filename dump, and the panel
		// never renders one - `server.go` answers every directory with `serveSPAIndex` - so the only
		// thing that makes these rows worth having is that they are the awkward names.
		f(`sub/q"x.txt`, "quote", 1600000201),
		f("sub/a&b.txt", "amp", 1600000202),
		f("sub/x<y.txt", "lt", 1600000203),
		f("sub/日.txt", "cjk", 1600000204),
		f("sub/deep name.txt", "space", 1600000205),
		// `z-dir` and `z-dir.txt` are a directory and a file that sort one way by name and the other
		// way by the string actually printed, because `dirList` appends the `/` *after* sorting:
		// '.' (0x2e) sorts below '/' (0x2f). One row tells the two orders apart.
		d("sub/z-dir", 1600000206),
		f("sub/z-dir.txt", "order", 1600000207),
	},
	"t2": {
		f("d/c.txt", "deep", 1600000000),
		d("e", 1600000400),
	},
	"t3": {
		f("x..y.md", "dots", 1600000000),
		f("one.txt.bin", "\x00\x01\x02bin", 1600000500),
		f("dir/index.css", "body{}", 1600000600),
		f("noext", "PLAIN", 1600000700),
	},
	"t4": {
		f("ok.txt", "fine", 1600000000),
		f("perm.txt", "x", 1600000000),
		e("perm.txt", "errperm"),
		d("sub", 1600000410),
		f("sub/perm2.txt", "x", 1600000000),
		e("sub/perm2.txt", "errperm"),
		f("burn.txt", "x", 1600000000),
		e("burn.txt", "errother"),
		f("sub/burn2.txt", "x", 1600000000),
		e("sub/burn2.txt", "errother"),
	},
}

type node struct {
	p    string
	s    string // file data
	mt   int64  // seconds since the epoch
	kind string
}

func f(p, data string, mt int64) node { return node{p: p, s: data, mt: mt, kind: "file"} }
func d(p string, mt int64) node       { return node{p: p, mt: mt, kind: "dir"} }
func e(p, kind string) node           { return node{p: p, kind: kind} }

func (n node) modtimeUS() int64 { return n.mt * 1_000_000 }

// faultFS answers a chosen error for a chosen name and otherwise defers to the MapFS underneath.
// `http.FS` wraps it and runs failures through mapOpenError, which is the arm being pinned.
type faultFS struct {
	m     fstest.MapFS
	fault map[string]error
}

func (f faultFS) Open(name string) (fs.File, error) {
	if err, ok := f.fault[name]; ok {
		return nil, err
	}
	return f.m.Open(name)
}

func (f faultFS) Stat(name string) (fs.FileInfo, error) {
	if err, ok := f.fault[name]; ok {
		return nil, err
	}
	return fs.Stat(f.m, name)
}

func buildMapFS(nodes []node) fs.FS {
	m := fstest.MapFS{}
	fault := map[string]error{}
	for _, n := range nodes {
		switch n.kind {
		case "errnotexist":
			fault[n.p] = fmt.Errorf("open %s: %w", n.p, fs.ErrNotExist)
		case "errperm":
			fault[n.p] = &fs.PathError{Op: "open", Path: n.p, Err: fs.ErrPermission}
		case "errother":
			fault[n.p] = &fs.PathError{Op: "open", Path: n.p, Err: errors.New("disk is on fire")}
		case "dir":
			m[n.p] = &fstest.MapFile{Mode: fs.ModeDir | 0o555, ModTime: time.Unix(n.mt, 0)}
		default:
			m[n.p] = &fstest.MapFile{Data: []byte(n.s), ModTime: time.Unix(n.mt, 0)}
		}
	}
	if len(fault) == 0 {
		return m
	}
	return faultFS{m: m, fault: fault}
}

// buildDir writes the same tree to a real directory. Only files and directories: the error kinds are a
// MapFS-only trick, and `http.Dir` goes to the operating system, where the closest real stand-in for
// "open failed for a non-obvious reason" is a path element that is a file (`mapOpenError`'s rewrite).
func buildDir(t *testing.T, nodes []node) string {
	t.Helper()
	root, err := os.MkdirTemp("", "rs07i")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(root) })
	for _, n := range nodes {
		if n.kind == "errnotexist" || n.kind == "errperm" || n.kind == "errother" {
			continue
		}
		full := filepath.Join(root, filepath.FromSlash(n.p))
		if n.kind == "dir" {
			if err := os.MkdirAll(full, 0o755); err != nil {
				t.Fatal(err)
			}
			continue
		}
		if err := os.MkdirAll(filepath.Dir(full), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(full, []byte(n.s), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	// mtimes last, so MkdirAll's own stamping cannot win, and the walk order of a directory listing
	// (irrelevant here, but a stable tree is a stable corpus) does not move an answer.
	for _, n := range nodes {
		if n.kind == "errnotexist" || n.kind == "errperm" || n.kind == "errother" {
			continue
		}
		full := filepath.Join(root, filepath.FromSlash(n.p))
		if err := os.Chtimes(full, time.Unix(n.mt, 0), time.Unix(n.mt, 0)); err != nil {
			t.Fatal(err)
		}
	}
	// The root is stamped too, and last: writing a file updates its parent directory's mtime, so a tree
	// whose root is unstamped carries `time.Now` into any row that reaches `setLastModified` on the
	// directory itself. No probe takes that arm today, and an unstamped root is how one would start
	// recording a different answer on every machine.
	if err := os.Chtimes(root, time.Unix(1600000900, 0), time.Unix(1600000900, 0)); err != nil {
		t.Fatal(err)
	}
	return root
}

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

// request builds a *http.Request with URL.Path set to exactly the string under test. A real server
// fills Path from the escaped request-URI without cleaning it, so a path holding ".." or a backslash
// is reachable and must be pinned at this layer; url.Parse would have decoded it first, which is a
// different question with a different answer.
func request(method, urlPath, rawQuery string, hdr http.Header) *http.Request {
	r := &http.Request{
		Method: method,
		URL:    &url.URL{Path: urlPath, RawQuery: rawQuery},
		Header: hdr,
	}
	if r.Header == nil {
		r.Header = http.Header{}
	}
	return r
}

// The three structural delimiters inside a multi-value cell. They are control bytes on purpose:
// writeCSV escapes every cell through rsEsc, so a delimiter can only be a *raw* byte if the data
// cannot contain one, and a header value or a request line may contain almost anything else. The
// replaying Rust test decodes the whole cell first and splits afterwards, which is what makes a
// delimiter survive the round trip at all.
const (
	pairSep = "\x1f" // between header pairs
	keySep  = "\x1e" // between a name and its value
	valSep  = "\x1d" // between the values of one repeated name
)

func encodeHeader(h http.Header) string {
	var keys []string
	for k := range h {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	var parts []string
	for _, k := range keys {
		parts = append(parts, k+keySep+strings.Join(h[k], valSep))
	}
	return strings.Join(parts, pairSep)
}

// encodePairs renders a `K=V|K=V` fixture string in the same internal form, so the request side and
// the answer side of a row are parsed by one decoder on the Rust side.
func encodePairs(s string) string {
	h := http.Header{}
	for _, part := range strings.Split(s, "|") {
		if part == "" {
			continue
		}
		k, v, _ := strings.Cut(part, "=")
		h.Set(k, v)
	}
	return encodeHeader(h)
}

// serve drives one handler call and returns the three answer cells.
func serve(t *testing.T, h http.Handler, r *http.Request) (string, string, string) {
	t.Helper()
	w := httptest.NewRecorder()
	h.ServeHTTP(w, r)
	res := w.Result()
	defer res.Body.Close()
	body, err := io.ReadAll(res.Body)
	if err != nil {
		t.Fatal(err)
	}
	return fmt.Sprint(res.StatusCode), encodeHeader(res.Header), string(body)
}

// sfsProbes drives http.ServeFileFS, where `name` is what gets opened and `r.URL.Path` is what
// serveFile inspects for the "/index.html" suffix and the trailing-slash redirect. Pairing them
// independently is the point: upstream reaches ServeFile from `custom_image_upload.go:91` with a
// computed name and whatever path the browser asked for, so a row where the two disagree is the
// reachable case, not a synthetic one.
var sfsProbes = []probe{
	{"a.txt", "/a.txt"},
	{"a.txt", "/index.html"},
	{"a.txt", "/"},
	{"a.txt", "/../a.txt"},
	{"a.txt", "/a\\..\\b"},
	{"a.txt", "/a..b"},
	{"a.txt", "/a\\b"},
	{"a.txt", "/a.txt/"},
	{"", "/"},
	{".", "/"},
	{"/a.txt", "/a.txt"},
	{"index.html", "/index.html"},
	{"index.html", "/"},
	{"sub", "/sub"},
	{"sub", "/sub/"},
	{"sub/", "/sub"},
	{"sub/b.html", "/sub/b.html"},
	{"sub/b.html", "/sub"},
	{"sub/keep", "/sub/keep"},
	{"sub/keep/", "/sub/keep/"},
	{"d", "/d"},
	{"d/", "/d/"},
	{"e", "/e"},
	{"missing.txt", "/missing.txt"},
	{"missing.txt", "/index.html"},
	{"d/c.txt", "/d/c.txt"},
	{"d/c.txt", "/sub/keep/index.html"},
	{"x..y.md", "/x..y.md"},
	{"one.txt.bin", "/one.txt.bin"},
	{"noext", "/noext"},
	{"dir/index.css", "/dir/index.css"},
	{"burn.txt", "/burn.txt"},
	{"perm.txt", "/perm.txt"},
	{"sub/perm2.txt", "/sub/perm2.txt"},
	{"ok.txt", "/ok.txt"},
	{"a.txt/b", "/a.txt/b"},
	{"sub/b.html", "sub/b.html"},
	{"sub/b.html", "/./sub/b.html"},
	{"sub/b.html", "/sub//b.html"},
	{"sub/b.html", "/sub/keep"},
	{"../secret", "/../secret"},
	{"a/../../b", "/a/../../b"},
	{"%2e%2e/x", "/%2e%2e/x"},
	{"./ok.txt", "/ok.txt"},
	{"ok.txt/", "/ok.txt/"},
}

// sfProbes drives `http.ServeFile`, the one static entry point the panel reaches with a *filesystem
// path* rather than a name (`custom_image_upload.go:91` hands it `img.LocalPath`). It is also the only
// probe that exercises `filepath.Split`, because ServeFile is the only one of the three that splits its
// argument into `http.Dir(dir)` plus a file half before opening anything.
//
// Every name is relative and the harness `os.Chdir`s into the tree for the block, so no cell can carry a
// `$TMPDIR` path: the answers depend on the working directory, and the Rust port takes that as a `cwd`
// argument exactly as `gofilepath::abs` already does. The names deliberately include the shapes a
// hand-written version gets wrong - `sub/` (file half empty, so the *directory* is opened), `.` (both
// halves degenerate), and `sub/../a.txt`, which ServeFile serves because it never sandboxes; the
// `..` guard it does apply is on `r.URL.Path`, which is why `{"../secret", "/../secret"}` answers 400.
//
// Exactly one probe lists a directory on disk (`{"sub/", "/sub/"}`, whose degenerate index lookup is the
// interesting part), and the trees that answer it declare `sub` explicitly so its `Last-Modified` comes
// from the sidecar rather than from the moment `MkdirTemp` ran.
var sfProbes = []probe{
	{"a.txt", "/a.txt"},
	{"sub/b.html", "/sub/b.html"},
	{"sub", "/sub"},
	{"sub/", "/sub"},
	{"sub/", "/sub/"},
	{"index.html", "/index.html"},
	{".", "/root"},
	{"./a.txt", "/a.txt"},
	{"sub/../a.txt", "/a.txt"},
	{"../secret", "/../secret"},
	{"sub/../a.txt", "/sub/../a.txt"},
	{"sub//b.html", "/sub//b.html"},
	{"no-such.txt", "/no-such.txt"},
	{"no-such/deep.txt", "/no-such/deep.txt"},
	{"a.txt/b", "/a.txt/b"},
	{"x..y.md", "/x..y.md"},
	{"noext", "/noext"},
	{"one.txt.bin", "/one.txt.bin"},
	{"perm.txt", "/perm.txt"},
	{"e", "/e"},
	{"d/c.txt", "/d/c.txt"},
	{`sub/q"x.txt`, `/sub/q"x.txt`},
	{"sub/deep name.txt", "/sub/deep name.txt"},
	{"missing.txt", "/missing.txt"},
}

// fsProbes drives http.FileServerFS, where the path is both the lookup key and the inspected string.
var fsProbes = []string{
	"/",
	"/index.html",
	"/sub/keep/index.html",
	"/a.txt",
	"/a.txt/",
	"/sub",
	"/sub/",
	"/sub/b.html",
	"/sub/keep",
	"/sub/keep/",
	"/d",
	"/d/",
	"/e",
	"/e/",
	"/missing.txt",
	"/missing/deep.txt",
	"/x..y.md",
	"/one.txt.bin",
	"/noext",
	"/dir/index.css",
	"/a.txt/b",
	"/..",
	"/a/../b",
	"/a\\..\\b",
	"/a..b",
	"/./a.txt",
	"/sub//b.html",
	"/burn.txt",
	"/perm.txt",
	"/sub/perm2.txt",
	"a.txt",
	"sub/b.html",
	"/%2e%2e/",
	"/index.html?x=1",
}

// variants are the request-side shapes worth crossing with the trees. The two If-Modified-Since values
// straddle every modtime in `trees`, which is what makes 304-vs-200 a measured answer here.
var variants = []struct{ method, rawquery, req string }{
	{"GET", "", ""},
	{"GET", "x=1", ""},
	{"GET", "a=1&b=2", "If-Modified-Since=Sat, 09 Sep 2286 12:00:00 GMT"},
	{"GET", "", "If-Modified-Since=Mon, 02 Jan 1990 00:00:00 GMT"},
	{"HEAD", "", ""},
	{"POST", "q=a b", ""},
	{"GET", "", "Range=bytes=0-2"},
}

type probe struct{ name, urlpath string }

var splitInputs = []string{
	"", "/", "a", "a/", "/a", "/a/", "/a/b", "a/b", "a//b", "./a", "../a", "a/.", "a/..",
	"/tmp/file.txt", "file.txt", ".hidden", "a/.hidden", "a//", "a\\b", "a\\", "/a\\b/c",
	"/.", "/..", "//", "///", "//a//b", "dir/", "dir", "/dir/sub/", "x/y/z/", "  ", " /a ",
	"\t", "\n", "a\nb", " ", "\x00", "a\x00b", "/\x00/", "é/ü", "/é/ü/", "ü", "a/é",
	"/very/long/path/that/keeps/going/file name with spaces.tar.gz",
	".tar.gz", "a..b", "a.", ".a", "../", "../../", "/../a", "a/../", "C:", "C:/a", `C:\a`,
}

var validPathInputs = []string{
	"", ".", "..", "./", "/.", "/", "//", "///", "a", "a/", "/a", "a//b", "a/./b", "a/../b",
	"../a", "../", "a/..", "...", "a/...", "%2e%2e", "a\\b", "a/./", "./..", "dir/sub",
	"dir/sub/", "dir//sub", "\x00", "a\x00b", "é", "é/ü", "\xff\xfe", "a/\xff", " ", "a ", " a",
	"-", "a-b/c_d", "a./b", "./a", ".//", "..//", "a/./b/./c", "x/y/../../z", "x/y/../z",
}

func parseReq(s string) http.Header {
	h := http.Header{}
	for _, part := range strings.Split(s, "|") {
		if part == "" {
			continue
		}
		k, v, _ := strings.Cut(part, "=")
		h.Set(k, v)
	}
	return h
}

func writeCSV(t *testing.T, outDir, checkDirs, file string, header []string, keyCells int, raw [][]string) {
	t.Helper()
	rows := make([][]string, len(raw))
	for i, r := range raw {
		if len(r) != len(header) {
			t.Fatalf("%s row %d: %d cells for %d columns", file, i, len(r), len(header))
		}
		cells := make([]string, len(r))
		for j, c := range r {
			cells[j] = rsEsc(c)
		}
		rows[i] = cells
	}
	// The guard runs on the escaped cells, which is the whole point of rsEsc: a body holding a newline
	// or a comma is legal input, and hitting this means a column was added without escaping it - which
	// would shift every field after it in that row and quietly corrupt the corpus.
	for i, r := range rows {
		for j, c := range r {
			if strings.ContainsAny(c, ",\n\r") {
				t.Fatalf("%s row %d column %s: unescaped cell %q", file, i, header[j], c)
			}
		}
	}
	seen := map[string]int{}
	for i, r := range rows {
		key := strings.Join(r[:keyCells], "\x00")
		if prev, ok := seen[key]; ok {
			t.Fatalf("%s: rows %d and %d share the key %q. A corpus is keyed so the replay can look a probe "+
				"up once; two rows under one key means either a probe was appended twice or the key omits the "+
				"column that distinguishes them (serve_file_tree.csv keys on kind for exactly that reason).",
				file, prev, i, key)
		}
		seen[key] = i
	}
	var b strings.Builder
	b.WriteString(strings.Join(header, ","))
	b.WriteByte('\n')
	for _, r := range rows {
		b.WriteString(strings.Join(r, ","))
		b.WriteByte('\n')
	}
	if outDir != "" {
		if err := os.MkdirAll(outDir, 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(outDir, file), []byte(b.String()), 0o644); err != nil {
			t.Fatal(err)
		}
		t.Logf("wrote %s (%d rows)", filepath.Join(outDir, file), len(rows))
		return
	}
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
		switch prev, ok := have[key]; {
		case !ok:
			missing++
			if missing <= 5 {
				t.Errorf("%s: committed corpus lacks the probe %q", file, key)
			}
		case prev != answer:
			changed++
			if changed <= 5 {
				t.Errorf("%s: answer moved for %q\n committed: %s\n      fresh: %s", file, key, prev, answer)
			}
		}
	}
	t.Logf("committed %d rows, %d probes, %d lacking, %d changed", len(lines)-1, len(rows), missing, changed)
	if missing != 0 || changed != 0 {
		t.FailNow()
	}
}

func first(xs []string) string {
	if len(xs) == 0 {
		return ""
	}
	return xs[0]
}

func TestSplitOracle(t *testing.T) {
	out, check := mode(t)
	var rows [][]string
	for _, in := range splitInputs {
		dir, file := filepath.Split(in)
		rows = append(rows, []string{in, dir, file})
	}
	writeCSV(t, out, check, "filepath_split.csv", []string{"path", "dir", "file"}, 1, rows)
}

func TestValidPathOracle(t *testing.T) {
	out, check := mode(t)
	var rows [][]string
	for _, in := range validPathInputs {
		valid := "0"
		if fs.ValidPath(in) {
			valid = "1"
		}
		loc, err := filepath.Localize(in)
		errKind := ""
		if err != nil {
			errKind = "invalid"
		}
		rows = append(rows, []string{in, valid, loc, errKind})
	}
	writeCSV(t, out, check, "fs_valid_path.csv", []string{"name", "valid", "localize", "err"}, 1, rows)
}

func TestDirOpenOracle(t *testing.T) {
	out, check := mode(t)
	var rows [][]string
	names := []string{
		"", ".", "/", "a.txt", "sub", "sub/", "sub/b.html", "d", "e", "missing.txt",
		"d/c.txt", "x..y.md", "one.txt.bin", "noext", "dir", "dir/index.css", "a.txt/b",
		"a.txt/b/c", "../secret", "a/../../b", "./a.txt", "/a.txt", "//a.txt", "..",
		"\x00", "a\x00b", "sub//b.html", "sub/./b.html", "sub/../a.txt", "%2e%2e",
	}
	for _, tree := range sortedTrees() {
		root := buildDir(t, trees[tree])
		for _, name := range names {
			f, err := http.Dir(root).Open(name)
			if err != nil {
				rows = append(rows, []string{tree, name, classify(t, err)})
				continue
			}
			info, serr := f.Stat()
			f.Close()
			if serr != nil {
				t.Fatalf("%s/%s: Stat failed: %v", tree, name, serr)
			}
			kind := "file"
			if info.IsDir() {
				kind = "dir"
			}
			rows = append(rows, []string{tree, name, kind})
		}
	}
	writeCSV(t, out, check, "dir_open.csv", []string{"tree", "name", "outcome"}, 2, rows)
}

func classify(t *testing.T, err error) string {
	t.Helper()
	// http.Dir's unsafe-path sentinel is unexported and is not wrapped in a *fs.PathError, so the only
	// way to tell it apart from a plain open failure from outside net/http is its message. The Rust
	// port has a named error for it (servefile::OpenFailure::UnsafePath), which is the thing being
	// pinned here.
	if err.Error() == "http: invalid or unsafe file path" {
		return "unsafe"
	}
	switch {
	case errors.Is(err, fs.ErrNotExist):
		return "notexist"
	case errors.Is(err, fs.ErrPermission):
		return "permission"
	default:
		return "other"
	}
}

// guardBuiltinMimeTable refuses to record on a host whose system MIME database Go would read.
//
// Rows here reach `mime.TypeByExtension` through serveContent, and RS-07f ported the built-in table
// only (`crates/eyves-core/src/gomime.rs`), so a Content-Type taken from the host database would be
// evidence about a function this port does not have. Same check, same six paths, as
// tools/oracles/servecontent.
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

func TestServeFileOracle(t *testing.T) {
	out, check := mode(t)
	var rows [][]string
	// http.ServeFile resolves a relative name against the process working directory, so the harness
	// moves there and back rather than baking a temporary path into a cell. Tests in a Go package run
	// one at a time, and every corpus reader in this file reaches its fixture through an absolute path,
	// so the change of directory cannot leak into another test's answer.
	prev, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if err := os.Chdir(prev); err != nil {
			t.Errorf("restore cwd: %v", err)
		}
	})
	for _, tree := range sortedTrees() {
		sys := buildMapFS(trees[tree])
		root := buildDir(t, trees[tree])
		if err := os.Chdir(root); err != nil {
			t.Fatal(err)
		}
		for _, variant := range variants {
			for _, p := range sfProbes {
				if variant != variants[0] && !worthCrossing(p.urlpath) {
					continue
				}
				r := request(variant.method, p.urlpath, variant.rawquery, parseReq(variant.req))
				h := http.HandlerFunc(func(w http.ResponseWriter, req *http.Request) {
					http.ServeFile(w, req, p.name)
				})
				code, hdr, body := serve(t, h, r)
				rows = append(rows, []string{"sf", tree, p.name, p.urlpath, variant.rawquery, variant.method, encodePairs(variant.req), code, hdr, body})
			}
			for _, p := range sfsProbes {
				if variant != variants[0] && !worthCrossing(p.urlpath) {
					continue
				}
				r := request(variant.method, p.urlpath, variant.rawquery, parseReq(variant.req))
				r.URL.RawQuery = variant.rawquery
				h := http.HandlerFunc(func(w http.ResponseWriter, req *http.Request) {
					http.ServeFileFS(w, req, sys, p.name)
				})
				code, hdr, body := serve(t, h, r)
				rows = append(rows, []string{"sfs", tree, p.name, p.urlpath, variant.rawquery, variant.method, encodePairs(variant.req), code, hdr, body})
			}
			for _, up := range fsProbes {
				if variant != variants[0] && !worthCrossing(up) {
					continue
				}
				r := request(variant.method, up, variant.rawquery, parseReq(variant.req))
				code, hdr, body := serve(t, http.FileServerFS(sys), r)
				rows = append(rows, []string{"fs", tree, "-", up, variant.rawquery, variant.method, encodePairs(variant.req), code, hdr, body})
			}
		}
	}
	writeCSV(t, out, check, "serve_file.csv",
		[]string{"mode", "tree", "name", "urlpath", "rawquery", "method", "req", "status", "headers", "sent"},
		7, rows)
}

// worthCrossing keeps the request-side crossing honest: a row whose answer is a 400 or a 301 cannot
// show an If-Modified-Since or a Range decision, so only paths that can actually reach serveContent
// are multiplied out over the variants.
func worthCrossing(urlpath string) bool {
	switch urlpath {
	case "/a.txt", "/sub/b.html", "/index.html", "/sub/keep/index.html", "/noext", "/one.txt.bin",
		"/d", "/e", "/sub", "/missing.txt":
		return true
	}
	return false
}

func sortedTrees() []string {
	var names []string
	for n := range trees {
		names = append(names, n)
	}
	sort.Strings(names)
	return names
}

func mode(t *testing.T) (string, string) {
	t.Helper()
	out := os.Getenv("EYVES_RS_OUT")
	check := os.Getenv("EYVES_RS_CHECK")
	if out == "" && check == "" {
		t.Skip("RS-07i: set EYVES_RS_OUT=<dir> to generate, or EYVES_RS_CHECK=<dir>[:<dir>] to audit")
	}
	guardBuiltinMimeTable(t)
	time.Local = time.UTC
	return out, check
}

func TestTreeOracle(t *testing.T) {
	out, check := mode(t)
	var rows [][]string
	for _, tree := range sortedTrees() {
		for _, n := range trees[tree] {
			rows = append(rows, []string{tree, n.p, n.kind, n.s, fmt.Sprint(n.modtimeUS())})
		}
	}
	writeCSV(t, out, check, "serve_file_tree.csv", []string{"tree", "path", "kind", "data", "modtime"}, 3, rows)
}

// TestFixtureShape is the harness's own guard: it fails if the tree stops meaning what the replaying
// Rust test reads, rather than trusting that a layout was typed the same way on both sides.
func TestFixtureShape(t *testing.T) {
	sys := buildMapFS(trees["t1"])
	if _, err := fs.Stat(sys, "sub/b.html"); err != nil {
		t.Fatalf("t1 lost sub/b.html: %v", err)
	}
	// Both kinds of directory have to stay in the fixture, because they answer differently: a declared
	// one carries the sidecar's modtime, which `setLastModified` writes, and a synthesised one reports the
	// zero time, which it skips. If either ever stops existing the corpus quietly loses an arm.
	sub, err := fs.Stat(sys, "sub")
	if err != nil {
		t.Fatalf("t1 lost its declared directory: %v", err)
	}
	if sub.ModTime().IsZero() {
		t.Errorf("t1/sub is declared in the fixture but reports a zero modtime, so the tree stopped meaning what serve_file_tree.csv says")
	}
	two := buildMapFS(trees["t2"])
	d, err := fs.Stat(two, "d")
	if err != nil {
		t.Fatalf("t2 lost the synthesised directory: %v", err)
	}
	if !d.ModTime().IsZero() {
		t.Errorf("t2/d is synthesised from a prefix yet reports %s, so setLastModified would not skip it", d.ModTime())
	}
	burn := buildMapFS(trees["t4"])
	if _, err := burn.Open("burn.txt"); !errors.Is(err, fs.ErrPermission) && err == nil {
		t.Fatalf("t4's errother name opened: %v", err)
	}
	root := buildDir(t, trees["t2"])
	if _, err := os.Stat(filepath.Join(root, "e")); err != nil {
		t.Fatalf("the on-disk build lost the explicit empty directory: %v", err)
	}
}

// TestFileSystemOracle pins the layer *under* the dispatch: what `http.FS(mapfs).Open(name)` answers,
// which is the call serveFile actually makes. It is recorded separately on purpose, because three
// things that look like one are not: `http.FS` rewrites "/" to "." and strips a leading slash from
// everything else (ioFS.Open), `fstest.MapFS` synthesises a directory for every prefix of a stored file
// and so answers for names no one wrote down, and `mapOpenError` then rewrites an error that came from
// a path element which is not a directory into fs.ErrNotExist. A Rust replay that guessed at any of the
// three would fail a dispatch row for a reason that is not the dispatch, so the rows below are the
// contract: outcome, the `FileInfo.Name()` the dispatch hands to serveContent, the size, and the
// modtime in microseconds (empty for a synthesised directory, which is a probe of setLastModified).
func TestFileSystemOracle(t *testing.T) {
	out, check := mode(t)
	names := []string{
		"", "/", ".", "..", "./", "a.txt", "/a.txt", "sub", "sub/", "sub/b.html", "sub/keep",
		"sub/keep/index.html", "/sub/keep/index.html", "d", "d/", "d/c.txt", "e", "e/",
		"missing.txt", "x..y.md", "one.txt.bin", "noext", "dir", "dir/index.css", "a.txt/b",
		"a.txt/b/c", "../secret", "a/../../b", "./a.txt", "//a.txt", "sub//b.html", "sub/../a.txt",
		"sub/./b.html", "%2e%2e", "s", "su", "sub/b.htm", "index.html", "/index.html", "ok.txt",
		"perm.txt", "burn.txt", "sub/perm2.txt", "\x00", "a\x00b", "./index.html", "./sub",
	}
	var rows [][]string
	for _, tree := range sortedTrees() {
		sys := buildMapFS(trees[tree])
		for _, name := range names {
			fl, err := http.FS(sys).Open(name)
			if err != nil {
				rows = append(rows, []string{tree, name, "err:" + classify2(err), "", "", ""})
				continue
			}
			info, serr := fl.Stat()
			fl.Close()
			if serr != nil {
				t.Fatalf("%s/%s: Stat: %v", tree, name, serr)
			}
			kind := "file"
			if info.IsDir() {
				kind = "dir"
			}
			mt := ""
			if !info.ModTime().IsZero() {
				mt = fmt.Sprint(info.ModTime().UnixMicro())
			}
			rows = append(rows, []string{tree, name, kind, info.Name(), fmt.Sprint(info.Size()), mt})
		}
	}
	writeCSV(t, out, check, "fs_open.csv", []string{"tree", "name", "outcome", "base", "size", "modtime"}, 2, rows)
}

func classify2(err error) string {
	switch {
	case errors.Is(err, fs.ErrNotExist):
		return "notexist"
	case errors.Is(err, fs.ErrInvalid):
		return "invalid"
	case errors.Is(err, fs.ErrPermission):
		return "permission"
	default:
		return "other"
	}
}
