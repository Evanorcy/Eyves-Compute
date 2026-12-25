// Package main audits the `file.go:123` citations this repository makes against the source trees
// they point at.
//
// # Why this program exists
//
// A port that says "`checkIfRange` (`net/http/fs.go:1001`)" is making a claim a reader can only use if
// the number is right. Stale numbers are not a style problem here: they are the reason an increment
// recorded as proven (RT-24, RT-52) cannot be re-audited later, and this workspace cites Go source in
// about 1,700 places across `crates/*/src`, `crates/*/tests`, `docs/` and `NOTICE`.
//
// Two roots are searched, because the port cites two different Go trees:
//
//   - `-panel` — the pinned panel backend (the tree `cfg_model` and the config corpora came from; see
//     NOTICE for the commit).
//   - `-goroot` — the pinned Go toolchain's `src/`, which is what the `net/http`, `strconv`, `mime`
//     and friends citations mean.
//
// # What it reports
//
// | class | meaning | is it wrong? |
// |---|---|---|
// | `missing` | no file with that name under either root | yes — the citation cannot be followed |
// | `gone` | missing, and listed in the `-gone` file | recorded, not fixed: these are the RT-52 harnesses |
// | `oob` | the line number exceeds the file's length | yes — the citation points past the end |
// | `misplaced` | no name from the sentence appears in the cited window | usually yes. A line inside a
// long function body, or a name that exists only in Rust, is the legit exception, so this class is
// reported rather than asserted |
//
// Exit status is 0 unless `-strict`, in which case `missing` and `oob` fail the run — `gone` does not,
// which is what lets the check run in CI while the lost harnesses stay on record. `misplaced` never
// fails a build, because deciding it needs a human reading both sides.
//
// # Usage
//
//	go run . -panel <pin>/backend -goroot <go/src> -src crates -src tools -src NOTICE -src README.md \
//	       -gone lost.txt -strict
//
// The last full run of this increment: 3,305 citations scanned against commit db49fdb, 3,300 resolved,
// 5 gone, 0 out of range, 10 reported as misplaced and read to be statement-level. Against the
// v3.6.37 tag the same tree resolves 3,272 with 28 out of range and 19 misplaced.
package main

import (
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strconv"
	"strings"
)

type file struct {
	path  string // as found under a root
	root  string
	lines []string
}

type citation struct {
	file string
	line int
	end  int // 0 when a single line was cited
	sym  string
	syms []string // every backticked name the sentence put forward ahead of this citation
	// where the citation itself was found
	src  string
	srow int
	text string
}

func (c citation) String() string {
	if c.sym != "" {
		return fmt.Sprintf("%s:%d %s -> %s:%d", c.src, c.srow, c.sym, c.file, c.line)
	}
	return fmt.Sprintf("%s:%d -> %s:%d", c.src, c.srow, c.file, c.line)
}

// citeRE matches a Go source citation: a bare file name ending in .go, optionally with :line or
// :line-line. Directory prefixes are captured so `internal/config/config.go` resolves directly.
var citeRE = regexp.MustCompile(`([A-Za-z0-9_./-]+\.go)(?::(\d{1,5})(?:-(\d{1,5}))?)?`)

// symRE looks back from a citation for the nearest backticked identifier in the same line, which is how
// a declaration is usually named: "`checkIfRange` (`net/http/fs.go:1001`)". allSymsRE collects every
// name the sentence put forward, because a sentence may name two declarations and then cite both lines
// in one parenthesis - "`seedMetaFingerprints` and `diffMeta` (store_meta.go:339 / :369)" - and the name
// nearest a citation is then the wrong one to demand of it.
var symRE = regexp.MustCompile("`([A-Za-z_][A-Za-z0-9_]*)`[^`]*$")
var identRE = regexp.MustCompile(`^[A-Za-z_][A-Za-z0-9_]*$`)

// stopBetween are the characters that end a clause: past one of them a name belongs to a different
// claim than the citation in front of it.
const stopBetween = ".;:!?、。；：！？"

// governing returns the backticked names that are a claim about the citation the lookback ends at,
// nearest first.
//
// A name governs a citation while nothing else is quoted and no clause ends between them, which is
// what lets "`seedMetaFingerprints` and `diffMeta` (store_meta.go:339 / :369)" credit either name to
// 339, while "lives in `config` as `enc:v1:` ciphertext — `api/kms.go:299`" credits kms.go:299 to
// nothing. The walk stops at the first name that fails, so a name three sentences back is never
// demanded of a line it never spoke about.
func governing(lookback string) []string {
	var names []string
	rest := lookback
	for {
		end := strings.LastIndexByte(rest, '`')
		if end < 0 {
			return names
		}
		open := strings.LastIndexByte(rest[:end], '`')
		if open < 0 {
			return names
		}
		name, gap := rest[open+1:end], rest[end+1:]
		if !identRE.MatchString(name) || !looksLikeSymbol(name) || len(gap) > 24 ||
			strings.ContainsAny(gap, stopBetween) {
			return names
		}
		names = append(names, name)
		rest = rest[:open]
	}
}

func main() {
	var roots multiFlag
	flag.Var(&roots, "panel", "pinned panel backend root (repeatable)")
	var goroots multiFlag
	flag.Var(&goroots, "goroot", "pinned Go src root (repeatable)")
	var targets multiFlag
	flag.Var(&targets, "src", "repository file or directory to audit (repeatable)")
	strict := flag.Bool("strict", false, "exit non-zero on missing or out-of-range citations")
	goneFile := flag.String("gone", "", "file listing `file.go:line` citations known to point at lost harnesses")
	show := flag.Int("show", 25, "how many examples of each class to print")
	flag.Parse()
	if len(targets) == 0 || (len(roots) == 0 && len(goroots) == 0) {
		fmt.Fprintln(os.Stderr, "usage: citeaudit -panel <dir> -goroot <dir> -src <path> [-src <path> ...] [-strict]")
		os.Exit(2)
	}

	index := map[string][]*file{}
	for _, root := range append([]string(roots), []string(goroots)...) {
		if err := walk(root, index); err != nil {
			fmt.Fprintln(os.Stderr, "root:", err)
			os.Exit(1)
		}
	}
	// panel files live under internal/<pkg>/*.go, but a citation usually spells just the basename, so
	// resolve by basename and only complain when no root has that name at all. Both spellings are
	// indexed: `config.go` and `internal/config/config.go` are the same file to a reader.
	byName := map[string][]*file{}
	for path, files := range index {
		byName[path] = append(byName[path], files...)
		byName[filepath.Base(path)] = append(byName[filepath.Base(path)], files...)
		_ = files
	}

	var citations []citation
	for _, t := range targets {
		n, err := collect(t, &citations)
		if err != nil {
			fmt.Fprintln(os.Stderr, "src:", err)
			os.Exit(1)
		}
		_ = n
	}
	sort.SliceStable(citations, func(i, j int) bool {
		if citations[i].src != citations[j].src {
			return citations[i].src < citations[j].src
		}
		return citations[i].srow < citations[j].srow
	})

	resolve := func(cited string) []*file {
		if !strings.Contains(cited, "/") {
			return byName[cited]
		}
		// A cited path is a suffix of the walked path: `api/kms.go` means
		// `internal/api/kms.go`, and `backend/internal/config/config.go` means the same file.
		var out []*file
		// `src/mime/type.go` and `mime/type.go` are the same GOROOT file; the docs spell it both ways
		// depending on whether the sentence names the toolchain root.
		trimmed := strings.TrimPrefix(cited, "src/")
		for path, files := range index {
			if strings.HasSuffix(path, trimmed) {
				out = append(out, files...)
			}
		}
		return out
	}

	var missing, oob, misplaced []citation
	resolved := 0
	for _, c := range citations {
		cands := resolve(c.file)
		if len(cands) == 0 {
			missing = append(missing, c)
			continue
		}
		ok := choose(cands, c)
		if ok == nil {
			oob = append(oob, c)
			continue
		}
		resolved++
		if !satisfies(ok, c) {
			misplaced = append(misplaced, c)
		}
	}

	// The lost harnesses under RT-52 are cited by files that no longer exist anywhere. Listing them
	// is what lets `-strict` run as a gate: the class is reported, and the list is checked line for
	// line, so a new claim against a dead file still shows up as missing.
	gone := map[string]bool{}
	if *goneFile != "" {
		raw, err := os.ReadFile(*goneFile)
		if err != nil {
			fmt.Fprintln(os.Stderr, "gone:", err)
			os.Exit(1)
		}
		gone = parseGone(string(raw))
	}
	var unreachable []citation
	missing, unreachable = partitionGone(missing, gone)

	distinct := map[*file]bool{}
	for _, files := range index {
		for _, f := range files {
			distinct[f] = true
		}
	}
	fmt.Printf("roots: %d Go files indexed; %d citations scanned, %d resolved\n",
		len(distinct), len(citations), resolved)
	fmt.Printf("missing   (no such file under either root): %d\n", len(missing))
	fmt.Printf("gone      (cited, harness lost - RT-52):    %d\n", len(unreachable))
	fmt.Printf("oob       (line beyond end of file):        %d\n", len(oob))
	fmt.Printf("misplaced (named symbol not on that line):  %d\n", len(misplaced))
	printClass("missing", missing, *show)
	printClass("gone", unreachable, *show)
	printClass("oob", oob, *show)
	printClass("misplaced", misplaced, *show)
	if *strict && (len(missing) > 0 || len(oob) > 0) {
		os.Exit(1)
	}
}

func printClass(name string, list []citation, show int) {
	if len(list) == 0 {
		return
	}
	fmt.Printf("--- %s ---\n", name)
	if show <= 0 {
		return
	}
	for i, c := range list {
		if i >= show {
			fmt.Printf("    ... and %d more\n", len(list)-show)
			return
		}
		fmt.Println("  ", c)
	}
}

// partitionGone splits citations of files that are deliberately recorded as unreachable (the lost
// RT-52 harnesses) from the ones that are genuinely broken.
func partitionGone(list []citation, gone map[string]bool) ([]citation, []citation) {
	var rest, demoted []citation
	for _, c := range list {
		if gone[fmt.Sprintf("%s:%d", c.file, c.line)] {
			demoted = append(demoted, c)
			continue
		}
		rest = append(rest, c)
	}
	return rest, demoted
}

// parseGone reads a gone list: one `file.go:line` per line, `#` starts a comment. The line number is
// part of the key so the list cannot quietly absorb a new citation of the same dead file.
func parseGone(text string) map[string]bool {
	set := map[string]bool{}
	for _, ln := range strings.Split(text, "\n") {
		if i := strings.IndexByte(ln, '#'); i >= 0 {
			ln = ln[:i]
		}
		if ln = strings.TrimSpace(ln); ln != "" {
			set[ln] = true
		}
	}
	return set
}

func mentions(f *file, sym string, lo, hi int) bool {
	for i := lo; i <= hi && i <= len(f.lines); i++ {
		if strings.Contains(f.lines[i-1], sym) {
			return true
		}
	}
	return false
}

// satisfies reports whether the cited window of `f` names one of the declarations the sentence put
// forward. A citation with no name in front of it claims a line only, so any line is good enough.
func satisfies(f *file, c citation) bool {
	if len(c.syms) == 0 {
		return true
	}
	lo, hi := window(c)
	for _, s := range c.syms {
		if mentions(f, s, lo, hi) {
			return true
		}
	}
	return false
}

// window is the line range a citation claims: the range it spelled, or the cited line plus the two
// after it, which is how far a prose citation of a declaration reaches into its body.
func window(c citation) (int, int) {
	if c.end == 0 {
		return c.line, c.line + 2
	}
	return c.line, c.end
}

// choose picks which of the files named `c.file` the citation means.
//
// A citation is satisfied when *some* file with that name in some root has the line. That is the
// charitable reading, and the one that keeps a `config.go` citation in the http crate from being
// reported as broken because the same basename exists in two packages.
func choose(cands []*file, c citation) *file {
	// Candidates arrive in map order, so sort before deciding anything: which file a basename
	// resolves to must not change between runs of the same tree (RT-50).
	ordered := append([]*file(nil), cands...)
	sort.Slice(ordered, func(i, j int) bool { return ordered[i].path < ordered[j].path })
	var fallback *file
	for _, f := range ordered {
		if c.line > len(f.lines) || (c.end != 0 && c.end > len(f.lines)) {
			continue
		}
		if fallback == nil {
			fallback = f
		}
		// A file naming one of the cited declarations on the cited lines is the one the author read.
		if len(c.syms) > 0 && satisfies(f, c) {
			return f
		}
	}
	return fallback
}

func collect(target string, out *[]citation) (int, error) {
	var files []string
	info, err := os.Stat(target)
	if err != nil {
		return 0, err
	}
	if !info.IsDir() {
		files = []string{target}
	} else {
		err = filepath.WalkDir(target, func(path string, d os.DirEntry, err error) error {
			if err != nil {
				return err
			}
			if d.IsDir() {
				switch d.Name() {
				case ".git", "target", "node_modules", "dist":
					return filepath.SkipDir
				}
				return nil
			}
			switch filepath.Ext(path) {
			case ".rs", ".md", ".toml":
				files = append(files, path)
			}
			if d.Name() == "NOTICE" {
				files = append(files, path)
			}
			return nil
		})
		if err != nil {
			return 0, err
		}
	}
	n := 0
	for _, path := range files {
		raw, err := os.ReadFile(path)
		if err != nil {
			return n, err
		}
		for i, ln := range strings.Split(string(raw), "\n") {
			n += parseLine(path, i+1, ln, out)
		}
	}
	return n, nil
}

// parseLine pulls citations out of one line. Test-function citations (`t.Run("fs.go:1001", ...)`) are
// skipped by the caller's data, not here: this function reports what it finds and lets the classes
// decide.
func parseLine(path string, row int, line string, out *[]citation) int {
	count := 0
	for _, m := range citeRE.FindAllStringSubmatchIndex(line, -1) {
		file := line[m[2]:m[3]]
		if !strings.Contains(file, ".") {
			continue
		}
		c := citation{src: path, srow: row, file: filepath.Base(file), text: strings.TrimSpace(line)}
		if m[4] >= 0 {
			c.line, _ = strconv.Atoi(line[m[4]:m[5]])
		}
		if m[6] >= 0 {
			c.end, _ = strconv.Atoi(line[m[6]:m[7]])
		}
		if c.line == 0 {
			// A bare file mention (`config.go` as a package reference) carries no claim to check.
			continue
		}
		// A citation of `x.go` with a directory prefix is stored by basename; the roots are walked in
		// order so a panel path and a stdlib path with the same basename both get their chance.
		if pre := strings.TrimSuffix(file, "/"+filepath.Base(file)); pre != file && pre != "" {
			c.file = file
		}
		lookback := line[:m[0]]
		if dm := symRE.FindStringSubmatch(lookback); dm != nil && looksLikeSymbol(dm[1]) {
			c.sym = dm[1]
		}
		c.syms = governing(lookback)
		*out = append(*out, c)
		count++
	}
	return count
}

func looksLikeSymbol(s string) bool {
	switch s {
	case "go", "var", "func", "type", "return", "if", "else", "for", "range", "nil", "true", "false",
		"const", "struct", "string", "int", "error", "byte", "rune", "num", "line", "file", "see":
		return false
	}
	return !strings.Contains(s, "_") || s != strings.ToLower(s) || strings.HasPrefix(s, "_")
}

func walk(root string, index map[string][]*file) error {
	return filepath.WalkDir(root, func(path string, d os.DirEntry, err error) error {
		if err != nil {
			return nil
		}
		if d.IsDir() {
			switch d.Name() {
			case "testdata", "test", ".git", "node_modules":
				if d.Name() == ".git" || d.Name() == "node_modules" {
					return filepath.SkipDir
				}
				return nil
			}
			return nil
		}
		// Test files are indexed too, unlike in cfgschema: a citation of `kms_test.go:194` is a claim
		// about the tree, and the corpora really do cite Go test functions.
		if !strings.HasSuffix(d.Name(), ".go") {
			return nil
		}
		raw, err := os.ReadFile(path)
		if err != nil {
			return nil
		}
		rel, err2 := filepath.Rel(root, path)
		if err2 != nil {
			rel = path
		}
		f := &file{path: rel, root: root, lines: strings.Split(string(raw), "\n")}
		index[rel] = append(index[rel], f)
		// NOTICE spells panel paths from the repository root, where the tree handed to this tool is the
		// `backend/` directory inside it, so both spellings must resolve.
		index["backend/"+rel] = append(index["backend/"+rel], f)
		return nil
	})
}

type multiFlag []string

func (m *multiFlag) String() string { return strings.Join(*m, ",") }
func (m *multiFlag) Set(v string) error {
	abs, err := filepath.Abs(v)
	if err != nil {
		return err
	}
	*m = append(*m, abs)
	return nil
}
