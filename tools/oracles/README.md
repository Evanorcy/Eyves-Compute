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
| [`servecontent/oracle_test.go`](servecontent/oracle_test.go) | `crates/eyves-core/tests/http_date.csv` (140 rows) and `crates/eyves-http/tests/serve_content.csv` (958 rows) | RS-07h | header comment of the file — it writes both corpora from one run, and one of its tests is the fixture's own timezone guard |

`subpath_oracle_test.go` has to be copied into the snapshot's `internal/api` package because every
function it calls is unexported. `sniff/` and `servecontent/` do not: `http.DetectContentType`,
`http.ServeContent`, `http.ParseTime` and `httptest.NewRecorder` are all exported, so those directories
are self-contained modules needing only the pinned toolchain — which is the shape to prefer when the
surface allows it. `servecontent/` differs in one detail: `EYVES_RS_OUT` names a *directory*, because a
single run of it produces two corpora.

Verified on 2026-12-25: two independent runs of each generator produce byte-identical files (RT-50);
for `sniff/` the run also matches the corpus in `tests/`, and a third run after a `gofmt -w` of the
generator was still identical, so the fixture does not depend on the harness's own formatting.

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
