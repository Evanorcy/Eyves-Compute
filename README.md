# Eyves-Compute

A Rust implementation of the EyvesCloud control panel: backend crates, and the panel front end
that talks to them. It is a **port**, not a rewrite from a description — every rule here is
traced to a specific file and line of the Go original at commit `db49fdb` of the `v3.6.37` line
(Apache-2.0), and every trace is recorded in [`NOTICE`](NOTICE) and in the header comment of the
source file that carries it. Two committed programs re-check those traces rather than trusting
them: `tools/oracles/cfgschema` and `tools/oracles/citeaudit`.

Status: the foundation is in place and green; no request handler executes business logic yet.
What exists is the layer a panel is impossible to build *without* — path and routing semantics,
config normalisation, auth primitives, the exec boundary — each one proven against the original
rather than against a reading of it.

## The rule that shapes every file

Four habits, and they are the reason the tree is bigger than a normal port:

1. **Port decisions, not infrastructure.** A module answers a question given an argument — does
   this path hit the rate limiter, which registration owns this URL, what does this refusal look
   like on the wire — instead of being middleware that needs a socket, a database and a config
   singleton to be tested. Only `eyves-http`'s `edge.rs` opens a socket, and only `eyves-execx`
   starts a process.
2. **Evidence is a Go run, not an opinion.** Each behaviour is accompanied by a CSV corpus in the
   crate's `tests/` whose cells were *emitted by the real upstream code* — `go test` against the
   pinned tree, a `go run` oracle in `refbackend`, or `go build` for `//go:embed` — and replayed
   by a Rust test. A hand-written expectation is not a test of a port, it is a second opinion
   (gate RT-24). Corpora are generated twice and byte-compared, so a nondeterminism is caught in
   the generator rather than as a flaky test (RT-50).
3. **Every corpus is mutation-swept.** A defect is injected into the port, and the replay must go
   red. A mutant that survives is a hole in the corpus, and the fix is more probes — not a
   smaller claim. RS-08a's first probe set of 1,518 rows *kept green* under a swapped trim order;
   nine paths later it did not.
4. **What is not pinned is written down.** `NOTICE` keeps an explicit list of unpinned surfaces
   and of gaps no corpus can close on this machine (no PostgreSQL on the host, no `h2` in the
   offline registry, no DEFLATE crate). Silence about a gap is how a port acquires a confident
   wrong answer.

`RS-`, `RT-`, `RD-`, `RA-` and `C-` identifiers are card and gate labels defined in
[`NOTICE`](NOTICE); they are how a change cites the decision that authorised it.

## Workspace

Measured on this commit (`find <member>/src -name '*.rs'`, and `tests/*.csv` for corpora):

| member | what it owns | src | corpora |
|---|---|---:|---:|
| [`crates/eyves-core`](crates/eyves-core/README.md) | shared vocabulary, the envelope/error shape, the `EyvescloudConfig` document type with Go's JSON encode/decode paths, panel access policy, and the Go standard-library ports (`gofilepath`, `gourl`, `gomime`, `gosniff`, `gostrings`, `gohex`, `gostr`) | 46 files / 21,495 | 10 / 13,758 |
| [`crates/eyves-configstore`](crates/eyves-configstore/README.md) | the configuration edge: stored-key normalisation, `app_meta` cells and diffs, the secret registry and secrets at rest, which file may be read as a certificate, the node token | 11 / 5,054 | 19 / 4,824 |
| [`crates/eyves-http`](crates/eyves-http/README.md) | the HTTP edge: 341 registrations and the `ServeMux` match, request-line adapter, redirects and denials, embed tree, login throttle, path remainders | 12 / 5,242 | 13 / 5,707 |
| [`crates/eyves-auth`](crates/eyves-auth/README.md) | who may call: cookies, CSRF, JWT/session claims, origin checks, RBAC, KMS/license primitives | 12 / 4,303 | 35 / 9,696 |
| [`crates/eyves-db`](crates/eyves-db/README.md) | the database edge: shipped DDL, boot-time migrations, placeholder-to-`$n` translation | 5 / 1,844 | 1 / 456 |
| [`crates/eyves-execx`](crates/eyves-execx/README.md) | the only crate allowed to start a process: argv-only `CommandSpec`, deadline, never-discarded failure | 5 / 1,305 | — |
| [`apps/panel-web`](apps/panel-web/README.md) | the panel front end (Dioxus), outside the backend dependency graph | 12 / 2,774 | — |

Workspace totals: 103 source files / 42,017 lines, and 78 corpora / 34,441 lines.

Dependency direction and capability isolation are gates, not conventions. `cargo test -p
eyves-execx gates` runs seven of them, and the three that hold the shape of this workspace are
`core_has_no_internal_dependencies` (**RA-1**: `eyves-core` declares no `eyves-*` dependency, so it
is the bottom of the graph), `only_execx_touches_tokio_process` (**RA-4 / C-85**: no other crate may
spawn a process) and `drivers_never_import_http` (**RA-2 / C-85**: driver, network and storage crates
stay free of `axum`/`hyper`). `apps/panel-web` sits outside the backend graph — crates may not depend
on it — which is a documented rule rather than a gate, and `no_unwrap_in_shipped_code` is the one
that keeps **C-88** honest.

## Running it

Rust 1.85+ / edition 2024.

```sh
cargo test --workspace          # the differential corpora and every unit test
cargo test -p eyves-execx gates # the dependency-direction and capability gates
cargo doc --no-deps             # must stay warning-free; the doc tables are the review surface
```

Current state: 406 tests pass across 16 test binaries and 7 doc-test targets, 0 failures.

The tree is deliberately not rustfmt-normalised — prose in the module docs is hand-wrapped to the
width of the reasoning, and formatting churn in a diff is noise in a port whose diffs are supposed
to read as evidence. Do not add a `cargo fmt` step to the acceptance run.

Regenerating a corpus needs the pinned Go toolchain, and for anything that reaches an unexported
upstream symbol the pinned tree as well. The command for each
fixture is written in the module docs of the test file that replays it (see
`crates/eyves-http/tests/http_contract.rs` for the fullest set), next to the name of the oracle
file inside the Go tree that produced it. The offline case is the normal one here: `GOPROXY=off`
and `cargo build --offline` both succeed on the build host, which is why the pinned versions in
`Cargo.toml` are written with `=`.

One caveat, recorded rather than tidied away (**RT-52**): the harnesses for 76 of the 81 corpus
files lived in a scratch copy of the backend under `/tmp`, and that tree is gone — so those fixtures
still replay, but they cannot be regenerated on this host without re-authoring their oracle. What is
committed under [`tools/oracles/`](tools/oracles/README.md) is four generators covering the other
five corpora — `subpath_oracle_test.go`, which has to be copied into the upstream tree because the
helpers it calls are unexported, and `sniff/`, `servecontent/` and `textproto/`, which are separate
modules needing nothing but the pinned toolchain because the surface they probe is exported — plus two
auditors that read *declarations* rather than answers (**RT-53**): `cfgschema`, which re-derives the
whole `EyvescloudConfig` closure from the pinned source, and `citeaudit`, which resolves every Go
citation in this workspace against it. The rule going forward is that a generator is committed before
the corpus it writes.

## What is deliberately not here yet

* **Handler bodies.** The routing table, the path parsing, and the denial shapes are pinned;
  what a handler does once routed is the next set of cards (RS-08b onward).
* **Virtualisation drivers.** `eyves-driver-lxc` (RS-10) and `eyves-driver-kvm` (RS-11) are
  planned against `eyves-execx`; nothing in this workspace shells out today.
* **Statement execution.** `eyves-db` models the DDL and translates placeholders, but carries no
  PostgreSQL driver on purpose — the driver and pool choice is gate `C-90`, and the schema has
  never been run against a real server on this host (RT-1), which is recorded rather than hidden.
* **HTTP/2 and compression.** `h2` and any DEFLATE crate are absent from the offline registry, so
  ALPN offers HTTP/1.1 only (RT-17) and the gzip middleware decides correctly and then emits no
  body transform (RT-18). Both are gaps in the *host*, and a port that pretended otherwise would
  be shipping a difference nobody could see.

## License

Apache-2.0 — see [`LICENSE`](LICENSE). Each source file carries its `SPDX-License-Identifier`, and
[`NOTICE`](NOTICE) records which upstream file each behaviour was ported from, so that a reader can
check a claim against the original instead of trusting this one.
