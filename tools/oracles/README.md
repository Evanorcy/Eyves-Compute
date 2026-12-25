# tools/oracles — where corpus generators live

Every corpus under `crates/*/tests/*.csv` is the output of a *real Go run* (gate RT-24): a
`_test.go` placed inside an upstream package so it can call unexported code, or a small program run
against the pinned snapshot. That makes the harness part of the evidence, not scaffolding — a
corpus nobody can regenerate is a claim nobody can re-test, and a mutation sweep cannot be repeated
once its generator is gone.

**The rule:** a generator is committed here before the corpus it writes is committed there. The
snapshot tree keeps a copy for `go test` to find, and that copy is a checkout of this directory,
never the other way round.

## What is versioned here

| file | corpus | card | how to run |
|---|---|---|---|
| [`subpath_oracle_test.go`](subpath_oracle_test.go) | `crates/eyves-http/tests/subpath.csv` (1,725 rows) | RS-08a | header comment of the file |
| [`sniff/oracle_test.go`](sniff/oracle_test.go) | `crates/eyves-core/tests/sniff.csv` (2,768 rows) | RS-07g | `cd tools/oracles/sniff && GOTOOLCHAIN=go1.26.11 GOPROXY=off EYVES_RS_OUT=/tmp/sniff.csv go test . -run TestRealSniffOracle -count=1` |
| [`servecontent/oracle_test.go`](servecontent/oracle_test.go) | `crates/eyves-core/tests/http_date.csv` (195 rows) and `crates/eyves-http/tests/serve_content.csv` (1,143 rows) | RS-07h | header comment of the file — it writes both corpora from one run, **inside a mount namespace that masks the system MIME database**, and one of its tests is the fixture's own timezone guard |
| [`textproto/oracle_test.go`](textproto/oracle_test.go) | `crates/eyves-core/tests/gotextproto.csv` (498 rows) | RS-07h | `cd tools/oracles/textproto && GOTOOLCHAIN=go1.26.11 GOPROXY=off EYVES_RS_OUT=/tmp/gotextproto.csv go test . -run TestRealTextprotoOracle -count=1` |
| [`servefile/oracle_test.go`](servefile/oracle_test.go) | six corpora, 2,107 rows: `filepath_split.csv` (55) and `fs_valid_path.csv` (44) in `crates/eyves-core/tests/`, `dir_open.csv` (150), `fs_open.csv` (235), `serve_file.csv` (1,595: `fs`, `sfs` and `sf` over six trees) and `serve_file_tree.csv` (28) in `crates/eyves-http/tests/` | RS-07i | header comment of the file — same MIME mask as `servecontent/`, because it too records `Content-Type`, and it writes the *inputs* to a sidecar so no layout is hand-copied to the Rust side |

`subpath_oracle_test.go` has to be copied into the snapshot's `internal/api` package because every
function it calls is unexported. `sniff/`, `servecontent/`, `textproto/` and `servefile/` do not: `http.DetectContentType`,
`http.ServeContent`, `http.ParseTime`, `httptest.NewRecorder`, `textproto.CanonicalMIMEHeaderKey` and
`http.Header` are all exported, so those directories are self-contained modules needing only the pinned
toolchain — which is the shape to prefer when the surface allows it. `servecontent/` and `servefile/` differ
in one detail: `EYVES_RS_OUT` names a *directory*, because a single run of either produces more than one corpus.

A corpus is keyed, so `writeCSV` rejects two rows that share their key columns — an audit that folds
duplicate keys together cannot report an answer that moved. One corpus needs a key wider than its obvious
input pair: in `serve_file_tree.csv` a fault path is listed twice, once as a plain file for the on-disk build
and once as an error for the MapFS build, so its key is `(tree, path, kind)` and a replay that collapses the
pair loses both the 403 and the 500 arms.

**`servecontent/` cannot be run plainly on a host that has a MIME database.** `mime.initMimeUnix` reads
`/usr/share/mime/globs2` (or the four `mime.types` candidates) before the built-in table is the whole
answer, and on this host that changes the `Content-Type` cells of 40 of the 958 rows that existed when
this was measured — a `.tgz` becomes `application/x-compressed-tar` instead of the sniffed fallback.
RS-07f ported the built-in table
only, so the harness masks those paths with `mount --bind /dev/null` in a private mount namespace and
`guardBuiltinMimeTable` fails any run that skips the masking step. The same trick is how RS-07f's
`mime_type.csv` was measured (NOTICE §6), so it is precedent here rather than a new dependency.

Verified on 2026-12-25: two independent runs of each generator produce byte-identical files (RT-50);
for `sniff/` the run also matches the corpus in `tests/`, and a third run after a `gofmt -w` of the
generator was still identical, so the fixture does not depend on the harness's own formatting.
The mask's effect was measured rather than trusted. The 958-row corpus committed before this note was
generated *without* it, so re-running the same probes masked is a controlled comparison: `http_date.csv`
came back byte-for-byte the same, the six input columns of all 958 rows are identical, and exactly 40
answer cells moved — 8 of the fixture's 51 names × 5 bodies, in the `headers` and `sent` columns only
(`a.tgz`, `b.tar`, `c.bz2`, `f.woff2`, `markdown.md`, `o.otf`, `s.svgz`, `v.avi`). The other 43 names,
including the uppercase and dotted-trick ones (`x.CSS`, `x..css`, `a.b/c`, `a\\b.css`, `x.unknownext`),
answer the same either way, and the status distribution is unchanged (654 × 200, 157 × 206, 35 × 304,
38 × 412, 74 × 416), which `serve_content_rows_match_go` asserts as its own coverage statement. Nothing
else in the fixture is host-dependent.

The corpus has since been widened to 1,143 rows by this card's mutation sweep, so both numbers above
belong to the record rather than to the file. The sweep's first pass over 40 mutants left five survivors:
a `Set` written as an `Add` for `Last-Modified` and again for `Accept-Ranges`, a range *candidate* whose
whitespace is no longer trimmed, a `--5` suffix read as a length instead of refused, and an error writer
that leaves the caller's `Content-Length` standing. Every one of them is a hole in this harness rather
than in the port — an empty response-header map cannot show a deletion, and no row below `bytes=0-1`
shows a trim it never asks for — so each was closed with new probes here and a re-run:
`bytes=0-1, `, `bytes= ,0-1`, `bytes=--0`, and blocks that set `Last-Modified`, `Accept-Ranges` and the
five headers the error writers remove *before* the call. The 185 new rows are pure additions and no old
row changed; the masked double run was repeated on the widened file and is still byte-identical.
`http_date.csv` did not move at all.

The harness has a second mode worth using: `EYVES_RS_CHECK=<core tests>:<http tests>` compares the committed
files against a fresh run instead of writing new ones, and reports rows the corpus lacks and cells whose
answer moved. Run that way on 2026-12-25 it read *committed 195 rows, 195 probes, 0 lacking, 0 changed* and
*committed 1,143 rows, 1,143 probes, 0 lacking, 0 changed* — which is the statement a reviewer can check
without trusting either the generator or the commit.

## Auditors that read declarations, not answers

The generators above produce *answers*: they run a Go function and record what came back. When the
harness is gone (RT-52) there is no way to re-run that half, so the corpora can only be replayed, not
re-recorded. Two programs here get round it from the other side, and both are worth committing because
they turn prose claims about 51 generated files and roughly a third of the workspace's Go citations into
checks a stranger can run.

| file | checks | card | how to run |
|---|---|---|---|
| [`cfgschema/main.go`](cfgschema/main.go) | the 76-struct, 943-field `cfg_model` declaration, field by field, against the pinned tree | RT-53 | `cd tools/oracles/cfgschema && GOTOOLCHAIN=go1.26.11 GOPROXY=off go run . -pin <pin>/backend/internal/config -pin <pin>/backend/internal/secgroup -port ../../crates/eyves-core/src/cfg_model -root EyvescloudConfig -out cfg_schema.csv` |
| [`citeaudit/main.go`](citeaudit/main.go) | every `file.go:123` citation in `crates/`, `tools/`, `NOTICE` and `README.md` | RT-53 | `cd tools/oracles/citeaudit && GOTOOLCHAIN=go1.26.11 GOPROXY=off go run . -panel <pin>/backend -goroot <go/src> -src ../../crates -src ../../tools -src ../../NOTICE -src ../../README.md -gone lost.txt -strict` |

Neither executes a Go function, so neither is an oracle in RT-24's sense — they are the provenance half.
`cfgschema` works because `encoding/json`'s struct encoder is *fully determined* by three things a
declaration states outright: field order, the `json` tag, and whether `omitempty` is present. Agree on
those, row for row, and the recorded documents describe that tree — given that the replay tests are
green, which `cargo test --workspace` shows. It joins on the **upstream** type name recovered from each
struct's own doc line, so the port's two renames (`Group` → `SecGroup`, `Rule` → `SecGroupRule`) read as
renames rather than as drift.

`cfg_schema.csv` is its output, committed: 943 rows of `struct,field_index,go_field,json_name,go_omitempty,port_json_name,port_omitempty,pin_decl,port_citation`.
Two runs of it on 2026-12-25 were byte-identical, and `pin_decl` equals `port_citation` in all 943.

### Which commit the pin is

`citeaudit -panel` was the reason the anchor moved. Run against the `v3.6.37` tag the workspace claims,
28 citations pointed past the end of their file; run against `db49fdb`, the tag's immediate child, none
did. `cfgschema` said the same thing louder: against the tag, 424 of 943 field citations were off, and
the deltas were not scattered — 388 of them were exactly −35 lines and 7 were −65, which is a whole-tree
shift, not a list of mistakes.

The clincher is a membership difference rather than a number. `InstanceBackup` has four fields the tag
does not declare — `restore_status`, `last_restore_at`, `last_restore_error`, `last_restore_request_id` —
and `db49fdb` is the commit that added them, titled *"feat(backup): include data volumes and track
restore state"*. `upstream/internal/version.Version` still reads `3.6.37` at that commit, which is why
headers spell the baseline **v3.6.37+db49fdb**: the release the code is from, plus the commit it is
actually at. NOTICE carries the same reasoning.

Final state on 2026-12-25, against `/tmp/pin-db49fdb`:

| | tag `70ccdae` | `db49fdb` |
|---|---:|---:|
| `cfgschema` structs / fields compared | 76 / 939 | **76 / 943** |
| class A (wire format) | 0 | **0** |
| class B (membership, order, count) | 5 | **0** |
| class C (citation at wrong declaration) | 424 | **0** |
| `citeaudit` resolved of 3,305 | 3,272 | **3,300** |
| `citeaudit` out of range | 28 | **0** |
| `citeaudit` reported misplaced | 19 | **10** |

Both columns are a fresh run of the two commands above against the tree this increment commits. The
scanned total is not a constant to be quoted from an older run: `citeaudit` reads `NOTICE` and this
README as well as `crates/`, so writing a citation into the record moves the total by one. An earlier
pass over the same two pins said 3,297 and 3,269 of 3,302 resolved; the three new ones are the two
worked examples in the paragraph below and the illustrative placeholder in the table above, and all
three resolve under both pins — the last only because the scanner is textual and GOROOT has a file of
that name longer than the quoted line. That is the cost of auditing prose rather than code, and it is
why `resolved` is reported as a count and never asserted as one.

The 5 `gone` entries are the RT-52 harnesses, listed in [`citeaudit/lost.txt`](citeaudit/lost.txt) so
`-strict` can run as a gate without pretending they resolve. The key is file **and** line, so a new
citation of a dead file at a new line still fails. The 10 remaining `misplaced` were each read against
the pin and are statement-level citations (`recordFail` at the append on `ratelimit.go:84`, inside the
method that starts at 76) or names that only exist in Rust (`loginWindowKey` at `redisgate.go:34`, where
Go says `redisLoginWindowKey`); that class is reported rather than asserted for exactly this reason.

### Re-materialising the pins

`/tmp` is not evidence. Both trees come out of a clone of the upstream repository in a few seconds:

```sh
cd <upstream clone>            # has the v3.6.37 tag and its child commit
git archive db49fdbde55ea00d48c504d2350ad26b77a0d357 | tar -x -C /tmp/pin-db49fdb
git archive 70ccdaeac52f879c502e5ab441f0076bc1fc0425 | tar -x -C /tmp/pin-v3637
```

`-goroot` means the `src/` of the pinned toolchain, `GOTOOLCHAIN=go1.26.11`, i.e.
`$(go env GOROOT)/../toolchain@v0.0.1-go1.26.11.<platform>/src`. It matters: Go 1.26 moved `atoi.go`,
`atof.go` and friends out of `strconv/` into `internal/strconv/`, and five citations in `gostr.rs` were
still naming the pre-1.26 path. Both auditors are ordinary modules with their own
`go.mod` and their own tests — `go test ./...` in each directory runs 8 and 9 cases respectively.

## What is not, and what that costs

The harnesses for the other 76 corpus files lived in `/tmp/eyves-impl/refbackend` — a scratch copy of
the upstream backend with the oracle files added — and that tree has been cleaned off this host. The
`rustoracle_*.go`, `*oracle_test.go` and `rs04oracle`/`rs05oracle` names that appear throughout the
test module docs refer to files that no longer exist here.

Consequences, stated plainly:

* The corpora are **still evidence**: they are committed, their cells came from real Go runs at the
  time, and every `cargo test --workspace` replays them. Nothing about the assertions changed.
* They are **no longer regenerable** on this host. Adding a probe to, say, `cfg_model.csv` or
  `routes.csv` means re-authoring that card's harness first, and the README of each crate names which
  one.
* The RT-50 "generated twice, compared bytes" record for those files is historical: it cannot be
  re-run today. Where a card's docs claim it, the claim is about the run that produced the committed
  file, and `NOTICE` now carries this as gap **RT-52**.

Re-authoring a harness is mechanical but not free: the oracle has to be inside the right package, its
probes have to be the ones the Rust test expects, and the cell escaping has to match
`unescape_cell` in the replaying test. `subpath_oracle_test.go` is the worked example.

## Adding a new oracle

1. Write the harness as a `_test.go` — in the upstream package whose unexported behaviour is being
   pinned, or in its own module here when the surface is exported — gated on an output-path env var so
   it skips in a normal `go test ./...`.
2. Escape every cell the way `rsEsc` in `subpath_oracle_test.go` does — `\\`, `\n`, `\r`, `\t`,
   `\xNN` for bytes `< 0x20` or `>= 0x80`, plus `\x2c` and `\x22`. Then no cell ever needs CSV
   quoting, and a probe holding a comma cannot shift the columns.
3. Commit it here, and record in the replaying Rust test's module docs: the corpus path, the row
   count, the harness name, and the exact command.
4. Run it twice, `cmp` the two outputs, then re-run the mutation sweep for that card. A corpus that
   survives a deliberate defect is a transcription, and the sweep is what tells the two apart.
