# eyves-http

The HTTP edge of the EyvesCloud v3.6.37 Rust port (Apache-2.0): what a request line becomes,
which registration answers it, what a refusal looks like on the wire, and when TLS is on.
Ported as **decision functions**, not as middleware — only `edge.rs` opens a socket, which is
what keeps the other nine modules reviewable and testable without a web framework in the graph.

Depends on `eyves-core`, and it is the one crate in the workspace allowed the HTTP stack:
`axum`, `tokio`, `tower`, `tower-http`, `hyper`, `hyper-util`, `http`, `http-body-util`,
`bytes`, `rustls`, `tokio-rustls`, `futures-util`, `tracing`.

## What lives here

10 files / 4,380 source lines. Upstream `internal/server` is 1,231 non-test lines across 11
files; `edge.rs` is bigger than that package because it is where axum's layer chain, rustls and
the hyper accept loop get assembled to reproduce behaviour Go spread over `server.go` plus
`net/http` internals.

| module | lines | contract | upstream Go |
|---|---:|---|---|
| `edge.rs` | 1,924 | **RS-07d** — the assembly: router, hyper connection, rustls, layer chain | `server.go:693-720, 879-897, 954-1160` |
| `routes.rs` | 689 | **RR-1 / RT-9** — the 341-registration table and what `ServeMux` decides | `server.go:118-629`, `net/http` |
| `policy.rs` | 357 | **RA-13** — layer order, body limits, timeouts, gzip, static routing | `server.go:693-899, 1010-1019` |
| `login_limit.rs` | 325 | failed-login throttle: sliding window, identity cap, Redis fixed window | `api/ratelimit.go:17-147`, `api/redisgate.go:22-35` |
| `serve.rs` | 321 | **RS-07c** — HTTP→HTTPS 301, the two denial shapes, `sslEnabled` | `server.go:1094-1160`, `access_policy.go`, `net/http.Redirect` |
| `spa.rs` | 283 | **F-1** — placeholder and nonce injection into `index.html` | `server.go:645-692` |
| `target.rs` | 186 | **RS-07c** — request line → `url.URL` → the key the matcher uses | `net/http.readRequest`, `net/url.ParseRequestURI` |
| `admin_path.rs` | 152 | **F-1** — the configurable admin entry path | `config.go:1281-1342, 1400-1409` |
| `clientip.rs` | 66 | **RS-07c** — the peer half of `clientAddress` | `server.go:52-64` |
| `lib.rs` | 77 | — | module table |

## Contract surface

11 corpora under `tests/` (3,862 file lines, header included), replayed by
`tests/http_contract.rs` and `tests/edge_assembly.rs`. Oracles:
`refbackend/internal/server/routeoracle_test.go` (both route files) and
`refbackend/internal/server/adapteroracle_test.go` (the adapter five), plus
`refbackend/internal/api/loginlimit_oracle_test.go` for the three `login_*.csv`.

The two that carry the weight:

- `route_table.csv` — **341 rows**, produced by a `go/ast` walk of `server.go`, not by a
  transcription: a route added upstream fails a test here instead of 404-ing in production.
  Each row carries source line, CORS flag, guard list and handler symbol.
- `routes.csv` — **639 request probes × 2 build shapes** (frontend embedded / not), i.e. the
  mux's actual answer: match, 404, or 307 and to what. That is where the subtleties live — the
  bare-subtree redirect applies to CONNECT while the uncleaned-path one does not, and a
  redirect target is escaped *twice* (`/api/%2e%2e/./login` leaves as
  `Location: /api/%252e%252e/login`) before `http.Redirect`'s lower-case `hexEscapeNonASCII`
  pass runs over the whole header, query included.

Three properties of the *table* let the port skip Go's whole pattern grammar, and the oracle
asserts all three so they fail loudly if upstream ever changes them: no pattern carries a
method (so **405 is unreachable**, and the guards column is the only authorisation boundary),
no pattern carries a host, no pattern contains a wildcard or `?`.

## Open items owned here

- **RT-23** — `edge.rs` still runs on placeholder seams for the `panel_access` / `ssl_paths`
  decisions that `eyves-configstore` has had real implementations for since RS-04b. Wiring them
  is assembly (RS-09), not porting; until then 403 and TLS-path judgements have shape evidence
  only, and `NOTICE` §6 says so.
- **RD-10** — static asset embedding (`include_dir`-equivalent) is not decided; `spa.rs` is
  pinned for the placeholder logic, not for where the bytes come from.
- **RT-12** — `docs/API-V2.md` covers 20 of 222 v2 endpoints; C-98 requires it to be generated
  from `contracts/openapi-v2.json` once RD-17 lands.
- **RT-9 (the half that is not here)** — the 47 subtree patterns mean a handler receives whole
  sub-trees; how each one parses the remainder of `r.URL.Path` is RS-08's subject.

## Ground rules for adding to this crate

- A new module must be a decision function taking its inputs as arguments. If it can only be
  tested by starting a server, it belongs in `edge.rs` — or the test belongs in
  `tests/edge_assembly.rs`.
- Do not import `url`/`percent_encoding` for Go semantics: `eyves_core::gourl` is the one
  answer (`RD-20`).
- Routing changes go through the oracle. Hand-editing `route_table.csv` is not evidence
  (`RT-24`).
