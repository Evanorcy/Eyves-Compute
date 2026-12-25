# eyves-http

The HTTP edge of the EyvesCloud v3.6.37+db49fdb Rust port (Apache-2.0): what a request line becomes,
which registration answers it, what a refusal looks like on the wire, and when TLS is on.
Ported as **decision functions**, not as middleware — only `edge.rs` opens a socket, which is
what keeps the other eleven modules reviewable and testable without a web framework in the graph.

Depends on `eyves-core`, and it is the one crate in the workspace allowed the HTTP stack:
`axum`, `tokio`, `tower`, `tower-http`, `hyper`, `hyper-util`, `http`, `http-body-util`,
`bytes`, `rustls`, `tokio-rustls`, `futures-util`, `tracing`.

## What lives here

13 files / 5,923 source lines. Upstream `internal/server` is 1,231 non-test lines across 11
files; `edge.rs` is bigger than that package because it is where axum's layer chain, rustls and
the hyper accept loop get assembled to reproduce behaviour Go spread over `server.go` plus
`net/http` internals.

| module | lines | contract | upstream Go |
|---|---:|---|---|
| `edge.rs` | 1,924 | **RS-07d** — the assembly: router, hyper connection, rustls, layer chain | `server.go:693-720, 879-897, 954-1160` |
| `routes.rs` | 689 | **RR-1 / RT-9** — the 341-registration table and what `ServeMux` decides | `server.go:118-629`, `net/http` |
| `content.rs` | 675 | **RS-07h** — what a name, a modtime, a body and a request become as a response | `net/http/fs.go:275-432,437-677,999-1146`, `server.go:2281-2299` |
| `policy.rs` | 357 | **RA-13** — layer order, body limits, timeouts, gzip, static routing | `server.go:693-899, 1010-1019` |
| `login_limit.rs` | 325 | failed-login throttle: sliding window, identity cap, Redis fixed window | `api/ratelimit.go:17-147`, `api/redisgate.go:22-35` |
| `serve.rs` | 321 | **RS-07c** — HTTP→HTTPS 301, the two denial shapes, `sslEnabled` | `server.go:1094-1160`, `access_policy.go`, `net/http.Redirect` |
| `spa.rs` | 283 | **F-1** — placeholder and nonce injection into `index.html` | `server.go:645-692` |
| `target.rs` | 186 | **RS-07c** — request line → `url.URL` → the key the matcher uses | `net/http.readRequest`, `net/url.ParseRequestURI` |
| `admin_path.rs` | 152 | **F-1** — the configurable admin entry path | `config.go:1281-1342, 1400-1409` |
| `clientip.rs` | 66 | **RS-07c** — the peer half of `clientAddress` | `server.go:52-64` |
| `embedtree.rs` | 598 | **RS-07e** — which files `//go:embed web/**` selects, and the five build errors | `cmd/go/internal/load/pkg.go:2122-2305`, `cmd/go/internal/fsys/glob.go`, `path/match.go` |
| `subpath.rs` | 253 | **RS-08a** — how a subtree handler carves an id and a remainder out of `r.URL.Path` | `api/ipam.go:736`, `api/network.go:144`, `api/nodes.go:2957`, `api/apikey.go:93`, `api/admins.go:111`, `api/subuser_apikey.go:91` |
| `lib.rs` | 88 | — | module table |

## Contract surface

14 corpora under `tests/` (6,851 file lines, header included), replayed by
`tests/http_contract.rs`, `tests/edge_assembly.rs` and `tests/embed_replay.rs`. Oracles:
`refbackend/internal/server/routeoracle_test.go` (both route files) and
`refbackend/internal/server/adapteroracle_test.go` (the adapter five), plus
`refbackend/internal/api/loginlimit_oracle_test.go` for the three `login_*.csv`.
Three corpora here have a committed generator under [`../../tools/oracles/`](../../tools/oracles/) rather
than a lost `refbackend` file: `subpath.csv`, whose eight helpers are unexported so its oracle is a
`_test.go` run from inside package `api`, and the RS-07h pair — `serve_content.csv` and the
`http_date.csv` it shares a run with — whose surface is entirely exported and so needs no upstream tree at
all.

**RT-52**: the `refbackend` tree above is gone from the build host, so the four harnesses named there
produce their corpora no longer. The corpora are committed and replayed; regenerating them means
re-authoring the harness. `subpath_oracle_test.go` is the worked example of what that takes, and the
rule now is that a generator is committed before the corpus it writes.

The three that carry the weight:

- `route_table.csv` — **341 rows**, produced by a `go/ast` walk of `server.go`, not by a
  transcription: a route added upstream fails a test here instead of 404-ing in production.
  Each row carries source line, CORS flag, guard list and handler symbol.
- `embed_select.csv` — **118 rows** of `//go:embed` selections and build errors, and the one corpus
  here whose oracle is not a `_test.go`: `//go:embed` is resolved by the compiler, so each pattern was
  compiled as its own throwaway module under `GOTOOLCHAIN=go1.26.11` and the row records what the
  resulting `embed.FS` held. `tree` and `out` are length-prefixed (RT-51) because paths carry spaces
  and CSS bodies carry colons. The rules it pins that a reading of the Go docs gets wrong are in
  `NOTICE` §6; `embedtree.rs` replays all 118 byte for byte, so the file is no longer an oracle with no
  port. 41 of those rows came from a second, deliberately-unseen batch written *after* the port existed
  — the anti-overfitting check — and two candidate rows were thrown away rather than committed, the
  ones only `isBadEmbedName` would have caught (`web/.git` named directly, `web/a*b` reached through
  `web/a\*b`), because keeping a corpus green by porting a rule the card records as unported is not
  evidence, it is laundering.
- `subpath.csv` — **1,725 rows** = 75 paths × 23 (helper, prefix) families, each row one call to one
  of the eight remainder helpers. The replay asserts ten counters alongside the row diff, and each is a
  claim about upstream: 48 rows where `splitNodeSubPath` accepts a path it was never given a guard for,
  534 where an "id" still contains a `/`, 12 where `networkIDFromPath` throws away the failover flag it
  just computed (8 of them for regions and ISOs, which have no failover), 81 where an `ipamSubPath`
  "action" is really a whole remainder, 4 where one path carries both alias prefixes and so both
  `TrimPrefix` calls fire, and 0 where an answer is not a contiguous run of the input bytes. 92 paths and
  72 answers are not valid UTF-8, which is why the module is byte-typed.
- `routes.csv` — **639 request probes × 2 build shapes** (frontend embedded / not), i.e. the
  mux's actual answer: match, 404, or 307 and to what. That is where the subtleties live — the
  bare-subtree redirect applies to CONNECT while the uncleaned-path one does not, and a
  redirect target is escaped *twice* (`/api/%2e%2e/./login` leaves as
  `Location: /api/%252e%252e/login`) before `http.Redirect`'s lower-case `hexEscapeNonASCII`
  pass runs over the whole header, query included.
- `serve_content.csv` — **1,143 rows**, one per `http.ServeContent` call, each recording the status, the
  *whole* response header map and the exact bytes written. `content.rs` is the port. The interesting part is
  what it took to get there: forty defects injected into `content.rs`, five that the corpus could not see —
  two `Set`s written as `Add`s, a range candidate whose whitespace was never trimmed, a `--5` suffix, and a
  stale `Content-Length` on the error paths — each closed by new probes in the generator and a re-record, not
  by a Rust test. And a precondition no earlier corpus needed: Go asks the *host's* MIME database for an
  extension, so the harness runs inside a mount namespace that masks six paths and refuses to record if any
  of them still has bytes, because RS-07f ported the built-in table on purpose. The same run wrote
  `eyves-core`'s `http_date.csv` (195 rows). Both are in [`tools/oracles/servecontent/`](../../tools/oracles/servecontent/).

Three properties of the *table* let the port skip Go's whole pattern grammar, and the oracle
asserts all three so they fail loudly if upstream ever changes them: no pattern carries a
method (so **405 is unreachable**, and the guards column is the only authorisation boundary),
no pattern carries a host, no pattern contains a wildcard or `?`.

## Open items owned here

- **RT-23** — `edge.rs` still runs on placeholder seams for the `panel_access` / `ssl_paths`
  decisions that `eyves-configstore` has had real implementations for since RS-04b. Wiring them
  is assembly (RS-09), not porting; until then 403 and TLS-path judgements have shape evidence
  only, and `NOTICE` §6 says so.
- **RD-10** — the *selection* half is ported and replayed (`embedtree.rs`, RS-07e), but the emit
  half is not: no `build.rs` turns a selected list into `include_bytes!` yet, so `spa.rs` is still
  pinned for the placeholder logic rather than for where the bytes come from. The open question is
  deliberately narrow — which directory a Rust build embeds (upstream embeds `web/**`, produced by
  the frontend's `npm build`), and what a build with no `web/` present should do. A `build.rs` that
  fails the workspace whenever `dist/` is missing is not an acceptable answer, so this needs the
  decision recorded before the code.
- **RT-12** — `docs/API-V2.md` covers 20 of 222 v2 endpoints; C-98 requires it to be generated
  from `contracts/openapi-v2.json` once RD-17 lands.
- **RS-07h / open** — `content.rs` is `serveContent`, not `serveFile`. What upstream wraps around it is
  still unported and un-pinned: the `index.html` fallthrough, the `/x/index.html` → `/x/` cleanup, the three
  `localRedirect` shapes a directory request gets (`fs.go:687`, `:712`, `:723`, `:732` — one of which is a
  `..` walk), the `invalid URL path` 400s, and the `text/html; charset=utf-8` error body `serveError` writes
  through `Error`. Two divergences are recorded rather than fixed: the `sizeFunc`/`Seek` failure arms (a
  `&[u8]` cannot fail to seek, so a 500 there is unreachable here) and the host MIME database, which RS-07f
  excluded on purpose and which therefore decides what "the same `Content-Type` as Go" means — see
  `content.rs`'s RD-25 note and the mask in the oracle.
- **RT-9 / RS-08b** — *how* the remainder is parsed is pinned (RS-08a, `subpath.rs`); what the 47
  inline dispatch shapes then **do** with `(id, action)` is not. That is where the reachable-bug question
  actually lives — an id like `api/v1/api-keys/x` only becomes a wrong lookup once a handler compares it
  against a key — and it needs a handler-level oracle (`httptest` against the real `api` package), not a
  string-level one.

## Ground rules for adding to this crate

- A new module must be a decision function taking its inputs as arguments. If it can only be
  tested by starting a server, it belongs in `edge.rs` — or the test belongs in
  `tests/edge_assembly.rs`.
- Do not import `url`/`percent_encoding` for Go semantics: `eyves_core::gourl` is the one
  answer (`RD-20`).
- Routing changes go through the oracle. Hand-editing `route_table.csv` is not evidence
  (`RT-24`).
