// Package main extracts the JSON document model that a Go source tree declares and compares it
// against the model the Rust port claims.
//
// # Why this program exists
//
// The port's `cfg_model` (76 structs, 943 fields) and the corpora behind it
// (`cfg_model.csv`, `cfg_model_read.csv`, `cfg_fingerprint.csv`) were recorded by a harness that
// lived outside version control and is gone (NOTICE records it as RT-52). That leaves the biggest
// model in the workspace pinned to *bytes someone else recorded*, with no way to say which
// revision of `internal/config` produced them.
//
// This closes that gap from the declaration side. `encoding/json`'s struct encoder is fully
// determined by three things a declaration states outright — the field order, the `json` tag, and
// the presence of `omitempty` — so if the pinned tree and the port agree on those three per field,
// row for row, then the corpora's documents describe that tree, given the replay tests are green.
// It also checks every `config.go:155`-style citation in the port's field docs against the line the
// pinned tree actually declares that field on, which is the audit the earlier symbol-level grep
// could only do approximately.
//
// It reads declarations, not answers, so it is not an oracle in RT-24's sense: no Go function is
// executed. It is the other half of the proof — the provenance of the *input model*.
//
// # Usage
//
//	go run . -pin <backend/internal/config> -pin <backend/internal/secgroup> \
//	       -port <crates/eyves-core/src/cfg_model> -root EyvescloudConfig
//
// `-pin` may repeat. Exit status is 0 only when the two schemas agree on every compared field.
package main

import (
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"sort"
	"strconv"
	"strings"
)

type pinField struct {
	goName     string
	jsonName   string
	omitEmpty  bool
	dash       bool // `json:"-"`: encoding/json never writes it, but the declaration is real
	unexported bool // lowercase: encoding/json cannot write it, and the port has no field for it
	embedded   bool
	file       string
	line       int
	typeText   string
}

type pinStruct struct {
	name   string
	file   string
	line   int
	fields []pinField
}

type portStruct struct {
	rust   string // the name in Rust, which renames two secgroup types
	goName string // the name upstream declares, from the struct's own doc line
	cited  string
	line   int
}

type portField struct {
	struct_ string
	idx     int
	goName  string
	rustKey string
	jsonTag string
	name    string
	omit    bool
	cited   string // "config.go:155" as the port's doc comment says
	line    int    // rust doc line, for the report
}

// ---- pin side: go/ast over the pinned tree --------------------------------

// declRE matches `type X struct {`.
var declRE = regexp.MustCompile(`^type ([A-Z]\w*) struct \{`)

func loadPin(dirs []string) (map[string]*pinStruct, []string, error) {
	structs := map[string]*pinStruct{}
	var order []string
	for _, dir := range dirs {
		entries, err := os.ReadDir(dir)
		if err != nil {
			return nil, nil, err
		}
		var names []string
		for _, e := range entries {
			if e.IsDir() || !strings.HasSuffix(e.Name(), ".go") || strings.HasSuffix(e.Name(), "_test.go") {
				continue
			}
			names = append(names, e.Name())
		}
		sort.Strings(names)
		fset := token.NewFileSet()
		for _, n := range names {
			path := filepath.Join(dir, n)
			file, err := parser.ParseFile(fset, path, nil, 0)
			if err != nil {
				return nil, nil, fmt.Errorf("parse %s: %w", path, err)
			}
			for _, decl := range file.Decls {
				gd, ok := decl.(*ast.GenDecl)
				if !ok || gd.Tok != token.TYPE {
					continue
				}
				for _, spec := range gd.Specs {
					ts, ok := spec.(*ast.TypeSpec)
					if !ok {
						continue
					}
					st, ok := ts.Type.(*ast.StructType)
					if !ok || !unicode_upper_first(ts.Name.Name) {
						continue
					}
					ps := &pinStruct{
						name:   ts.Name.Name,
						file:   n,
						line:   fset.Position(ts.Pos()).Line,
						fields: fieldsOf(fset, st),
					}
					if _, dup := structs[ps.name]; dup {
						return nil, nil, fmt.Errorf("%s: type %s declared twice", dir, ps.name)
					}
					structs[ps.name] = ps
					order = append(order, ps.name)
				}
			}
		}
	}
	return structs, order, nil
}

func unicode_upper_first(s string) bool {
	return s != "" && s[0] >= 'A' && s[0] <= 'Z'
}

func fieldsOf(fset *token.FileSet, st *ast.StructType) []pinField {
	var out []pinField
	for _, f := range st.Fields.List {
		tag := ""
		if f.Tag != nil {
			tag, _ = strconv.Unquote(f.Tag.Value)
		}
		typeText := exprText(fset, f.Type)
		for _, ident := range fieldNames(f) {
			pf := pinField{file: fset.Position(f.Pos()).Filename, line: fset.Position(f.Pos()).Line, typeText: typeText}
			pf.goName = ident
			pf.embedded = ident == ""
			if pf.embedded {
				pf.goName = lastSegment(typeText)
			}
			pf.unexported = !ast.IsExported(pf.goName) && !pf.embedded
			if jt, ok := reflect.StructTag(tag).Lookup("json"); ok {
				parts := strings.Split(jt, ",")
				pf.jsonName = parts[0]
				for _, opt := range parts[1:] {
					if opt == "omitempty" {
						pf.omitEmpty = true
					}
				}
				if pf.jsonName == "-" {
					pf.dash = true
				}
			}
			if pf.jsonName == "" && !pf.dash {
				pf.jsonName = pf.goName
			}
			if pf.file != "" {
				pf.file = filepath.Base(pf.file)
			}
			out = append(out, pf)
		}
	}
	return out
}

func fieldNames(f *ast.Field) []string {
	if len(f.Names) == 0 {
		return []string{""}
	}
	var out []string
	for _, n := range f.Names {
		out = append(out, n.Name)
	}
	return out
}

func lastSegment(typeText string) string {
	t := typeText
	for {
		if strings.HasPrefix(t, "*") {
			t = t[1:]
			continue
		}
		break
	}
	if i := strings.LastIndex(t, "."); i >= 0 {
		t = t[i+1:]
	}
	return t
}

func exprText(fset *token.FileSet, e ast.Expr) string {
	var b strings.Builder
	writeExpr(&b, e)
	_ = fset
	return b.String()
}

func writeExpr(b *strings.Builder, e ast.Expr) {
	switch v := e.(type) {
	case *ast.Ident:
		b.WriteString(v.Name)
	case *ast.StarExpr:
		b.WriteString("*")
		writeExpr(b, v.X)
	case *ast.SelectorExpr:
		writeExpr(b, v.X)
		b.WriteString(".")
		b.WriteString(v.Sel.Name)
	case *ast.ArrayType:
		b.WriteString("[]")
		writeExpr(b, v.Elt)
	case *ast.MapType:
		b.WriteString("map[")
		writeExpr(b, v.Key)
		b.WriteString("]")
		writeExpr(b, v.Value)
	default:
		b.WriteString("?")
	}
}

// closure walks the reachable structs from root, in the order a breadth-first walk visits them.
func closure(structs map[string]*pinStruct, root string) []string {
	var seen []string
	at := map[string]bool{}
	queue := []string{root}
	for len(queue) > 0 {
		name := queue[0]
		queue = queue[1:]
		if at[name] {
			continue
		}
		ps, ok := structs[name]
		if !ok {
			continue
		}
		at[name] = true
		seen = append(seen, name)
		for _, f := range ps.fields {
			for _, ref := range namedRefs(f.typeText) {
				if !at[ref] {
					queue = append(queue, ref)
				}
			}
		}
	}
	return seen
}

var identRE = regexp.MustCompile(`[A-Za-z_]\w*`)

func namedRefs(typeText string) []string {
	var out []string
	for _, m := range identRE.FindAllString(typeText, -1) {
		if m[0] >= 'A' && m[0] <= 'Z' {
			out = append(out, m)
		}
	}
	return out
}

// ---- port side: the Rust field docs --------------------------------------

// docRE matches the generator's per-field doc line, e.g.
//
//	/// `NodeLocalID` — `json:"node_local_id",omitempty` (`config.go:161`).
var docRE = regexp.MustCompile("^/// `([A-Z]\\w*)` — `json:\"([^\"]*)\"((?:,[^`]*)?)` \\(`([^`]+)`\\)\\.$")

var structRE = regexp.MustCompile(`^pub struct (\w+) \{`)
var fieldRE = regexp.MustCompile(`^    pub ([a-z0-9_]+): .+,$`)

// structDocRE matches the doc line above a generated struct, e.g.
//
//	/// `Group` as upstream declares it at `secgroup.go:55`.
var structDocRE = regexp.MustCompile("^/// `(\\w+)` as upstream declares it at `([^`]+):(\\d+)`\\.$")

func loadPort(dir string) ([]portField, []portStruct, error) {
	entries, err := os.ReadDir(dir)
	if err != nil {
		return nil, nil, err
	}
	var names []string
	for _, e := range entries {
		if !e.IsDir() && strings.HasSuffix(e.Name(), ".rs") && !strings.Contains(e.Name(), "_fp") &&
			!strings.Contains(e.Name(), "_read") {
			names = append(names, e.Name())
		}
	}
	sort.Strings(names)
	var out []portField
	var structsSeen []portStruct
	for _, n := range names {
		raw, err := os.ReadFile(filepath.Join(dir, n))
		if err != nil {
			return nil, nil, err
		}
		lines := strings.Split(string(raw), "\n")
		cur := ""
		idx := 0
		var pendingDoc, firstDoc string
		inDoc := false
		for i, ln := range lines {
			trimmed := strings.TrimLeft(ln, " \t")
			if m := structRE.FindStringSubmatch(ln); m != nil {
				cur = m[1]
				idx = 0
				if dm := structDocRE.FindStringSubmatch(firstDoc); dm != nil {
					structsSeen = append(structsSeen, portStruct{
						rust: cur, goName: dm[1], cited: fmt.Sprintf("%s:%s", dm[2], dm[3]), line: i + 1,
					})
				} else {
					structsSeen = append(structsSeen, portStruct{rust: cur, goName: cur, line: i + 1})
				}
				pendingDoc, firstDoc, inDoc = "", "", false
				continue
			}
			if strings.HasPrefix(trimmed, "/// ") {
				if !inDoc {
					firstDoc = trimmed
				}
				pendingDoc = trimmed
				inDoc = true
				continue
			}
			if m := fieldRE.FindStringSubmatch(ln); m != nil {
				if cur == "" {
					return nil, nil, fmt.Errorf("%s:%d: field outside a struct", n, i+1)
				}
				if pendingDoc == "" {
					return nil, nil, fmt.Errorf("%s:%d: field %s has no doc line", n, i+1, m[1])
				}
				dm := docRE.FindStringSubmatch(pendingDoc)
				if dm == nil {
					return nil, nil, fmt.Errorf("%s:%d: field %s doc line does not parse: %s", n, i+1, m[1], pendingDoc)
				}
				tag := dm[2]
				name := tag
				omit := strings.Contains(dm[3], "omitempty")
				if name == "" {
					// `json:",omitempty"` means the Go field name, same as no tag at all.
					name = dm[1]
				}
				out = append(out, portField{
					struct_: cur, idx: idx, goName: dm[1], rustKey: m[1], jsonTag: tag,
					name: name, omit: omit, cited: dm[4], line: i + 1,
				})
				idx++
				pendingDoc, firstDoc, inDoc = "", "", false
				continue
			}
			if ln == "}" {
				cur = ""
			}
			if !strings.HasPrefix(trimmed, "///") && !strings.HasPrefix(trimmed, "//!") &&
				!strings.HasPrefix(trimmed, "//") && !strings.HasPrefix(trimmed, "#") {
				pendingDoc, firstDoc, inDoc = "", "", false
			}
		}
	}
	return out, structsSeen, nil
}

// ---- compare -------------------------------------------------------------

type report struct {
	structsCompared int
	fieldsCompared  int
	classA          int         // order/name/omitempty disagreement — a wire-format difference
	classB          int         // count or membership disagreement
	classC          int         // citation points at the wrong declaration
	embedded        int         // pin structs with an embedded field, which the join cannot line up
	unexported      int         // pin fields lowercase, so neither side writes them
	shift           map[int]int // citation line deltas: delta -> how many fields carry it
	notes           []string
}

func (r *report) note(format string, args ...any) {
	if len(r.notes) < 60 {
		r.notes = append(r.notes, fmt.Sprintf(format, args...))
	}
}

// compare joins the two schemas on the *upstream* type name, which the port records in each
// struct's own doc line, and compares the fields of each struct position by position.
//
// Three classes of disagreement mean three different things, which is why they are counted
// separately rather than summed:
//
//   - class A: the JSON key or its `omitempty` differs. That changes the bytes on the wire, so a
//     row of `cfg_model.csv` cannot describe both trees. This is the class that matters.
//   - class B: membership differs — a field or a whole struct is present on one side only, or the
//     Go name differs. Also wire-visible, but reported apart because it usually means the model
//     closed over a different set of types.
//   - class C: the schema agrees and only the cited *line number* is stale. Documentation damage,
//     not correctness damage — but it is what makes a port unauditable, so it is counted, and the
//     deltas are histogrammed: a single repeated offset says "the harness read a different
//     revision", several offsets say something worse.
func compare(structs map[string]*pinStruct, port []portField, portStructs []portStruct) report {
	byStruct := map[string][]portField{}
	for _, pf := range port {
		byStruct[pf.struct_] = append(byStruct[pf.struct_], pf)
	}
	up := map[string]string{}
	upCited := map[string]string{}
	for _, ps := range portStructs {
		up[ps.rust] = ps.goName
		upCited[ps.rust] = ps.cited
	}
	rep := report{shift: map[int]int{}}
	names := make([]string, 0, len(byStruct))
	for n := range byStruct {
		names = append(names, n)
	}
	sort.Strings(names)
	for _, n := range names {
		pf := byStruct[n]
		goName := up[n]
		if goName == "" {
			goName = n
		}
		ps, ok := structs[goName]
		if !ok {
			rep.classB++
			rep.note("struct %s (upstream %s): the port has %d fields, the pin declares no such type", n, goName, len(pf))
			continue
		}
		rep.structsCompared++
		if c := upCited[n]; c != "" && c != fmt.Sprintf("%s:%d", ps.file, ps.line) {
			rep.classC++
			rep.note("struct citation %s says %q, the pin says %q", n, c, fmt.Sprintf("%s:%d", ps.file, ps.line))
		}
		var pin []pinField
		for _, f := range ps.fields {
			if f.unexported {
				rep.unexported++
				continue
			}
			if f.embedded {
				rep.embedded++
				rep.note("%s: the pin promotes an embedded field, which the join cannot line up: %s %s",
					n, f.goName, f.typeText)
				continue
			}
			pin = append(pin, f)
		}
		if len(pin) != len(pf) {
			rep.classB++
			rep.note("struct %s: the pin marshals %d fields, the port models %d", n, len(pin), len(pf))
		}
		for i, p := range pf {
			if i >= len(pin) {
				rep.classB++
				rep.note("%s[%d]: the port has an extra field %s (%s) the pin does not declare", n, i, p.goName, p.rustKey)
				continue
			}
			g := pin[i]
			rep.fieldsCompared++
			if g.goName != p.goName {
				rep.classB++
				rep.note("%s[%d]: the port names the field %s, the pin declares %s", n, i, p.goName, g.goName)
			}
			wantName, wantOmit := g.jsonName, g.omitEmpty
			if g.dash {
				// The port keeps such a field in the struct so the read path sees the same order,
				// and spells its tag `json:"-"`.
				wantName, wantOmit = "-", false
			}
			if wantName != p.name || wantOmit != p.omit {
				rep.classA++
				rep.note("%s[%d] %s: the pin has {json:%q omitempty:%v}, the port {json:%q omitempty:%v}",
					n, i, g.goName, g.jsonName, g.omitEmpty, p.name, p.omit)
			}
			file, lineText, _ := strings.Cut(p.cited, ":")
			line, err := strconv.Atoi(lineText)
			if file != g.file || err != nil || line != g.line {
				rep.classC++
				if err == nil && file == g.file {
					rep.shift[g.line-line]++
				}
			}
		}
	}
	// A struct the port models that no field belongs to would be invisible above.
	for _, ps := range portStructs {
		if _, ok := byStruct[ps.rust]; !ok {
			rep.classB++
			rep.note("struct %s: declared in the port with no fields", ps.rust)
		}
	}
	return rep
}

func main() {
	var pinDirs multiFlag
	flag.Var(&pinDirs, "pin", "directory of pinned Go source (repeatable)")
	portDir := flag.String("port", "", "directory of the port's cfg_model")
	root := flag.String("root", "EyvescloudConfig", "closure root type")
	out := flag.String("out", "", "write the joined schema as CSV here (optional)")
	flag.Parse()
	if *portDir == "" || len(pinDirs) == 0 {
		fmt.Fprintln(os.Stderr, "usage: cfgschema -pin <dir> [-pin <dir> ...] -port <dir> [-root T] [-out file]")
		os.Exit(2)
	}
	structs, _, err := loadPin(pinDirs)
	if err != nil {
		fmt.Fprintln(os.Stderr, "pin:", err)
		os.Exit(1)
	}
	port, portStructs, err := loadPort(*portDir)
	if err != nil {
		fmt.Fprintln(os.Stderr, "port:", err)
		os.Exit(1)
	}
	order := closure(structs, *root)
	fmt.Printf("pin: %d struct declarations under %s; closure from %s = %d types\n",
		len(structs), strings.Join(pinDirs, " + "), *root, len(order))
	fmt.Printf("port: %d fields across %d structs\n", len(port), len(portStructs))

	// Membership, joined on the upstream name so a Rust rename is not mistaken for drift.
	up := map[string]string{}
	for _, ps := range portStructs {
		up[ps.rust] = ps.goName
	}
	inPort := map[string]bool{}
	for _, ps := range portStructs {
		inPort[up[ps.rust]] = true
	}
	var onlyPin, onlyPort []string
	for _, n := range order {
		if !inPort[n] {
			onlyPin = append(onlyPin, n)
		}
	}
	at := map[string]bool{}
	for _, n := range order {
		at[n] = true
	}
	for _, ps := range portStructs {
		if !at[up[ps.rust]] {
			onlyPort = append(onlyPort, fmt.Sprintf("%s(%s)", ps.rust, up[ps.rust]))
		}
	}
	if len(onlyPin) > 0 {
		fmt.Printf("in the pin's closure, absent from the port (%d): %s\n", len(onlyPin), strings.Join(onlyPin, " "))
	}
	if len(onlyPort) > 0 {
		fmt.Printf("in the port, outside the pin's closure (%d): %s\n", len(onlyPort), strings.Join(onlyPort, " "))
	}

	rep := compare(structs, port, portStructs)
	fmt.Printf("compared %d structs, %d fields\n", rep.structsCompared, rep.fieldsCompared)
	fmt.Printf("class A (wire format disagrees): %d\n", rep.classA)
	fmt.Printf("class B (membership, order or count differs): %d\n", rep.classB)
	fmt.Printf("class C (citation points at the wrong declaration): %d\n", rep.classC)
	if len(rep.shift) > 0 {
		var deltas []int
		for d := range rep.shift {
			deltas = append(deltas, d)
		}
		sort.Ints(deltas)
		var parts []string
		for _, d := range deltas {
			parts = append(parts, fmt.Sprintf("%+d:%d", d, rep.shift[d]))
		}
		fmt.Printf("citation deltas (pin minus port): %s\n", strings.Join(parts, " "))
	}
	for _, n := range rep.notes {
		fmt.Println("  ", n)
	}

	if *out != "" {
		if err := writeSchema(*out, structs, port, up); err != nil {
			fmt.Fprintln(os.Stderr, "out:", err)
			os.Exit(1)
		}
		fmt.Printf("wrote %s\n", *out)
	}
	if rep.classA != 0 || rep.classB != 0 {
		os.Exit(1)
	}
}

// writeSchema records the joined schema, one row per modelled field, with the pin's declaration and
// the port's citation side by side. Committed, so a later reader can re-derive the answer without
// re-running the comparison and can see exactly which revision each side claims.
func writeSchema(path string, structs map[string]*pinStruct, port []portField, up map[string]string) error {
	var b strings.Builder
	b.WriteString("struct,field_index,go_field,json_name,go_omitempty,port_json_name,port_omitempty,pin_decl,port_citation\n")
	for _, p := range port {
		goName := up[p.struct_]
		if goName == "" {
			goName = p.struct_
		}
		fields := map[int]pinField{}
		if ps, ok := structs[goName]; ok {
			i := 0
			for _, f := range ps.fields {
				if f.unexported || f.embedded {
					continue
				}
				fields[i] = f
				i++
			}
		}
		g := fields[p.idx]
		name := g.jsonName
		if g.dash {
			name = "-"
		}
		fmt.Fprintf(&b, "%s,%d,%s,%s,%t,%s,%t,%s:%d,%s\n", p.struct_, p.idx, g.goName, name,
			g.omitEmpty, p.name, p.omit, g.file, g.line, p.cited)
	}
	return os.WriteFile(path, []byte(b.String()), 0o644)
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
