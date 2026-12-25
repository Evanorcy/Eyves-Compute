# eyves-execx

The only crate in the EyvesCloud v3.6.37+db49fdb Rust port (**Apache-2.0**) that may start a process.
Everything else — the planned `eyves-driver-lxc` (RS-10) / `eyves-driver-kvm` (RS-11) drivers and
the panel — asks for a `CommandSpec` and gets a result or an error. Argv only, never a shell
string, always a deadline, never a discarded failure.

Depends on `eyves-core` + `sha2` + `tokio` (`process`, `time`, `io-util`, `rt`, `macros`) +
`tracing`. Task card **RS-02**, phase **RP-2** — the calibration card where the Go→Rust line
ratio was measured first (**RT-4**).

## What lives here

5 files / 1,305 source lines against a Go backend that spawns processes in **399** places:

| pattern | Go sites (non-test, `20 §2.3`) | this port |
|---|---:|---|
| `exec.Command(` | 303 | 0 — all funnel into `CommandSpec` |
| `exec.CommandContext(` | 96 | 0 — the deadline is a field of `CommandSpec` |
| `"sh", "-c"` | 26 | **0**, enforced by `gates::no_shell_dash_c` |
| `_ = …Run()` (error thrown away) | many | `run_quiet` returns it and logs it |

The `sh -c` sites *are* the injection surface: `internal/api/host.go:1562` interpolates a network
interface name into a shell script, `internal/lxc/lxc.go:4388` interpolates an LXC name. Gate
**C-87** counts them in the port; the baseline is 0 and it may not go up.

| module | lines | upstream Go | question it answers |
|---|---:|---|---|
| `runner.rs` | 449 | `kvm.go:6608-6641`, `lxc.go:5714-5735`, `container_stats.go:463-482`, `antispoof.go:226-234` | how a spec becomes a waited-for child: stdin, combined output, timeout → `ExecError` |
| `spec.rs` | 364 | `kvm.go:6623` timeouts, `secgroup/iptables.go:29-33`, `netbackend/ovn/ovn.go:30-32` | what is even allowed to run: argv validation, `ShellUse` accounting, `CMD_TIMEOUT_{SHORT,MEDIUM,LONG}` = 15/30/60 s |
| `gates.rs` | 261 | — | the workspace gates, as tests (see below). `#[cfg(test)]`, so it is not in the shipped surface |
| `redact.rs` | 168 | `api/turnstile.go:319-337` | what a credential looks like once it has reached a log line or an error string |
| `lib.rs` | 63 | — | module table; the three `pub use` groups are the whole downstream surface |

Upstream's three `Runner` interfaces (`ovn`, `preflight`, `secgroup`) already state the same
contract in a comment at `secgroup/iptables.go:30` — *"参数必须逐个传递，禁止 shell 拼接"*. This
crate makes that structural instead of conventional.

`redact` closes two leaks upstream has: `runStdin` (`kvm.go:6611`) formats the *whole* combined
output into the error and `runAntiSpoof` (`antispoof.go:231`) logs `strings.Join(args, " ")`
verbatim — so a `chpasswd` or `mysql -p…` failure writes the credential into the log, and
`apiError.ts:10-29` then prints the error body on screen.

## Contract surface

No CSV corpus: this crate's evidence is **32 inline tests** (`cargo test -p eyves-execx`), of
which **7** are workspace-wide gates run from `crates/eyves-execx/src/gates.rs`:

| gate | assertion |
|---|---|
| **C-87** | zero `"sh", "-c"` argv pairs and zero `CommandSpec::shell(` call sites outside this crate |
| **C-85 / RA-4** | `tokio::process` (and `std::process::Command`) appear only in `crates/eyves-execx` |
| **C-85 / RA-2** | no `axum` / `hyper` in driver-shaped crates |
| **C-85 / RA-1** | `eyves-core` declares no `eyves-*` dependency at all |
| **C-88** | no `.unwrap()` / `.expect(` in shipped code |
| — | `gate_allow_budget` caps how many `gate-allow: <reason>` markers may exist |
| — | `scanner_actually_reads_the_workspace` fails if the scanner silently stops finding files |

They scan `crates/` and `apps/`, so a regression anywhere in the workspace fails *this* test
target — which is why the acceptance triple always includes
`cargo test -p eyves-execx --offline gates`.

Scoping rules, all four of them intentional:

1. a file's shipped code ends at its first `#[cfg(test)]` attribute — so tests must come last in
   a file, and inline tests may use `unwrap` while shipped code may not;
2. comment-only lines are ignored;
3. a line carrying `gate-allow: <reason>` is skipped, and the marker count is budgeted so the
   escape hatch cannot quietly spread;
4. `gates.rs` is not scanned — it necessarily contains the patterns it hunts for.

## Open items owned here

- **RT-4** (closed as a measurement, open as a ratio) — the Go→Rust line ratio recorded here is
  the one number later cards calibrate against; re-measure it on RS-10/RS-11 rather than reusing it.
- Process *supervision* (restart, cgroup attach, `lxc-attach` wrappers beyond the timeout shape at
  `container_stats.go:463-482`) belongs to RS-10/RS-11, not here.
- No file output capture size limit: upstream `CombinedOutput` is unbounded and so is
  `ExecOutput::combined`. Deciding the cap is an RS-11 question, and it needs a real caller.

## Ground rules for adding to this crate

- If it can only be tested by running a command, it goes in `runner.rs`; if it can be decided
  before the fork, it belongs in `spec.rs`.
- New timeouts are `CMD_TIMEOUT_*` members, not literals at a call site (**RD-20**).
- Anything secret-shaped reaching a string goes through `redact`, which is pure and total — no I/O.
- Do not relax a gate to land a card. `NOTICE` §6 records an unmet constraint; a green gate does
  not have to mean "no risk", it has to mean "no violation".
