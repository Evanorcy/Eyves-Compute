# eyves-core

The foundation crate of the EyvesCloud v3.6.37+db49fdb Rust port (upstream snapshot 2026-12-22,
Apache-2.0). Every other `eyves-*` crate may depend on this one; **this one depends on none
of them** — rule **RA-1**, asserted by `eyves-execx`'s `gates::core_has_no_internal_dependencies`.
External dependencies are `serde`, `serde_json` and `getrandom` only.

Provenance for each behaviour, and which of them has a real Go answer on record:
[`NOTICE`](../../NOTICE) §2 and §6.

## What lives here

46 files / 21,495 source lines. Two groups, and the distinction matters more than the layout:

**Standard-library ports.** Go code in this panel calls these, and the panel's behaviour *is*
their behaviour, so they are ported as written rather than re-implemented "equivalently":

| module | lines | Go standard |
|---|---:|---|
| `gojson/` (`mod`, `scan`, `write`, `token`) | 1,478 | `encoding/json` — decode into `Value`, encode, and the shared syntax walk |
| `godecode.rs` | 759 | `json.Unmarshal` **into a struct** — field landing, leftovers on mismatch, Go's error sentences |
| `goenc.rs` | 210 | `json.Marshal` for a **struct** — declaration order, integer exactness, the HTML escaper |
| `gostr.rs` | 692 | `strconv` |
| `gostrings.rs` | 589 | `strings` (incl. `ToLower` limited to the closed-form subset — see **RT-46**) |
| `gourl.rs` | 875 | `net/url` (Go 1.26 host grammar) |
| `gonetip.rs` | 573 | `net/netip` (`ParsePrefix`, `Masked`, `Contains`) and the `net` split helpers |
| `gofilepath.rs` | 368 | `path/filepath` |
| `gomime.rs` | 164 | `mime` — `TypeByExtension` over go1.26.11's 64-entry built-in table, and *only* that table |
| `gosniff.rs` | 374 | `net/http` — `DetectContentType` over the 51-entry **ordered** `sniffSignatures` table, first match wins |
| `gob64.rs` / `gohex.rs` | 321 | `encoding/base64` (`StdEncoding`) / `encoding/hex` |
| `clock.rs` | 461 | the `time` subset the panel depends on, in the microsecond-integer form **A-6** demands |

**Things that are not standard libraries** and are here only because RA-1 forces the crate
that holds a type every driver must reach to be the bottom crate:

| module | lines | upstream | question |
|---|---:|---|---|
| `cfg_model/` (25 files: 8 groups × {`rs`, `_read.rs`, `_fp.rs`} + `mod.rs`) | 13,278 | `internal/config/config.go` — the `EyvescloudConfig` closure, **76 types / 943 fields** | what does one stored document look like, and which bytes does Go write for it |
| `fingerprint.rs` | 366 | `internal/config/store_fingerprint.go` | does a stored value differ from the one on disk, i.e. will a save rewrite it |
| `panel_access.rs` | 469 | `internal/config/panel_access.go` (301 lines) | may this peer reach the panel, and which address *is* this peer |
| `error.rs` | 280 | — | the frozen error envelope (**A-6**) |
| `ids.rs` | 120 | — | random hex, the virtual-MAC form |

`cfg_model/` and the fixture builder under `tests/cfg_fixture/` were **generated** by `gen_cfg_model.py`
from one table that also emitted the Go builder the oracle calls, so neither side hand-typed a field
(**RD-20**'s one-standard-one-implementation rule). That generator lived outside version control and is
gone (**RT-52**), which left the largest model in the workspace described by prose instead of by a check.
Its `--check` half is now two committed programs: `tools/oracles/cfgschema` re-derives the 76-type
closure and its 943 fields from the pinned tree and compares every JSON key, `omitempty` flag and
`file.go:line` citation row for row, and `tools/oracles/citeaudit` audits the range half for every other
Go citation in the workspace (**RT-53**). `sniff.csv` is the tenth corpus and the only one whose generator
is still on this host: it is committed at `tools/oracles/sniff/` (**RT-52**), and it is the only corpus in
this crate that regenerates without the upstream tree.

`panel_access` arrived from `eyves-configstore` in RS-04b-2a and `gourl` arrived from
`eyves-auth` in RS-07c; both old paths still resolve as re-exports. Those shells are deleted
in RS-19, not before — moving a module and rewiring every caller in one commit makes a
behavioural diff unreviewable (**RD-22②**: a move changes visibility and names only).

## Contract surface

10 corpora under `tests/` (13,758 file lines, header included), replayed by
`tests/stdlib_corpus.rs` (the stdlib ports) and `tests/cfg_model_corpus.rs` (the generated
model). Nine of them are written by a real `TestReal*` (or a `main.go`) under
`/tmp/eyves-impl/refbackend` (`internal/rs04oracle`, `internal/rs05oracle`,
`internal/config/rustoracle_model*_test.go`, `rustoracle_fingerprint_test.go`) —
**RT-24**: a corpus produced with `EYVES_RS_GENERATE=1` is not evidence until the same file
also passes in *check* mode, without that variable, against a second run of Go.

`mime_type.csv` (228 rows) is the exception, and deliberately so: `mime.TypeByExtension` is
resolved at *runtime* from files under `/usr/share/mime` and `/etc`, so no `_test.go` can pin
one answer for every host. Its oracle is a 31-line `main.go` — read base64 probes from stdin,
print `probe<TAB>mime.TypeByExtension(probe)` — run three times in three mount namespaces
(built-ins only, `/etc/mime.types`, unmasked), which is what makes the three columns mean
different things rather than the same thing three times. The port replays the masked column
and asserts the other two's counts, because the interesting fact is asymmetric: `globs2` can
only *add* extensions while `/etc/mime.types` also *rewrites* twelve of them (**RT-51**'s
"who escaped and joined this column", applied to a whole file). Mask the globs *directories*
with a tmpfs, not `globs2` itself: an empty-but-openable globs file makes `initMimeUnix`
return before the `mime.types` fallback, and the column silently becomes a second copy of the
built-ins.

`sniff.csv` (2,768 rows, 32 distinct answers) is the second corpus with a committed generator, and
the first that needs nothing from the upstream tree: `http.DetectContentType` is exported, so
`tools/oracles/sniff/oracle_test.go` is its own module and runs against the pinned toolchain alone
(RT-52). The probes are built per rule rather than per file type, because three of them only differ
from each other in where they look: 756 rows begin with a whitespace byte (170 answered `text/html`,
which *does* resume at `firstNonWS`, and 9 that flip type outright if `exactSig` is made to honour it
too), 222 rows are longer than the 512-byte window, and 329 are not valid UTF-8 at all — Go sniffs
bytes and never decodes, so a port over `&str` cannot express the answer. Nineteen injected defects,
nineteen killed: the two that a plausible-looking port survives nowhere else are a swap of the EOT
rule with `font/ttf` (20 rows where a 34-byte wildcard beats a rule below it) and applying
`firstNonWS` inside `exactSig`. One mutant — shortening `htmlSig`'s length guard by one — dies on an
index-out-of-bounds panic rather than on a wrong cell, which is precisely the bug Go's `+1` is there
to prevent.

`gotextproto.csv` (498 rows) is the third committed generator and the smallest surface, so its evidence
is weighted differently: 340 rows sweep *every ASCII byte* through `CanonicalMIMEHeaderKey`, alone and
between two letters, which is what makes the token mask a measured set rather than a transcribed one, and
106 rows run over a real `http.Header` rather than a string, because `Add`/`Set`/`Del`/`Get` are where a
key that fails the grammar survives verbatim. Twenty-three injected defects, twenty-three killed. The one
no cell can kill is `has()` reading *non-empty* instead of *present*, and that is a provable equivalence
rather than a hole: `add`, `set` and `del` cannot leave a zero-length value list behind, so no `Header`
this crate can build distinguishes the two. Go can, by writing the map directly; that input is outside
the port's API, and the unit test stays as the tripwire for the day it is not.

The headline rows: `cfg_fingerprint.csv` 5,095 (76 structs hashed whole + 943 fields
separately), `cfg_model_read.csv` 3,800, `sniff.csv` 2,768, `gostrings.csv` 852,
`strconv.csv` 317. `cfg_model.csv` and `cfg_fingerprint.csv` are **two different standards over
the same structs** — declaration-order JSON bytes versus `reflect.Kind`-grouped hashing — so
both are pinned; RD-20 forbids two implementations of one standard, not one implementation of
two standards.

## What is *not* pinned here

RD-25: Go's Unicode case tables are ported only as far as a closed-form scan of every code
point justified (`RT-46`), so a `version.Repo` containing a cased non-ASCII letter is a known
divergence rather than a supported case. RT-45's `fmt.Sprintf("%v", …)` arm for a decoded
`interface{}` is deliberately not ported at all. `NOTICE` §6 lists this crate's open risks.

`gomime` refuses three things it could have taken for free, and each is measured rather than
assumed: the system MIME databases (31 extensions `globs2` adds, 24 `/etc/mime.types` adds and
**12 it rewrites**, all of them visible as columns in `mime_type.csv`), the fact that
`builtinTypesLower` is a *toolchain* constant (16 entries in go1.25.0 against 64 here — 107 of
228 rows change), and `net/http`'s sniff fallback, which `serveContent` reaches only when the
extension answers nothing and which is not this module's question (RS-07g pins that fallback in
`gosniff`, and `sniff.csv` is where it is settled).

## Ground rules for adding to this crate

- One module per standard library, and no module answering two of them (`RD-20`, and the
  reason `gonetip` was split out of `gourl`).
- No dependency on any `eyves-*` crate, ever (`RA-1`). If a type here needs one, the type
  moves *down*, it does not pull the edge up.
- `tests/*.csv` and the oracle change together; the row counts are asserted in the replay, so
  a corpus that silently shrinks fails rather than lowering a pass rate (`RT-28`).
