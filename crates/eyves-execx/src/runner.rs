// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/kvm/kvm.go:6608-6641`,
// `backend/internal/lxc/lxc.go:5714-5735`,
// `backend/internal/api/container_stats.go:463-482`,
// `backend/internal/api/antispoof.go:226-234` (Apache-2.0). See NOTICE.

//! The one place in the port that touches `tokio::process` (gate RA-4 / C-85).
//!
//! Semantics reproduced from upstream:
//!
//! | upstream | here |
//! |---|---|
//! | `execWithTimeout(timeout<=0 → no deadline)` (`kvm.go:6637`) | [`CommandSpec::with_timeout`] / [`CommandSpec::unlimited`] |
//! | `runStdin` error text `"%s failed: %v, output: %s"` (`kvm.go:6611`) | [`ExecError::Failed`] `Display` |
//! | `CombinedOutput()` (`kvm.go:6610`, `antispoof.go:229`) | [`ExecOutput::combined`] |
//! | `exec.LookPath` before touching a tool (`antispoof.go:240`) | [`look_path`] |
//! | `runQuiet` = `_ = ...Run()` (`kvm.go:5991`) | [`run_quiet`] — logs instead of discarding |

use std::fmt;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::redact;
use crate::spec::{CommandSpec, SpecError};

/// Captured result of a finished process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutput {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// `None` when the process was killed by a signal.
    pub code: Option<i32>,
    /// Set only when terminated by a signal (unix).
    pub signal: Option<i32>,
}

impl ExecOutput {
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }

    /// Upstream `CombinedOutput()`.
    ///
    /// # Divergence (RA-21)
    /// Go interleaves the two pipes in arrival order; here stdout is always followed by
    /// stderr. Order only ever mattered to humans reading the log, and every upstream
    /// consumer either discards it or `strings.TrimSpace`-es it.
    pub fn combined(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.stdout.len() + self.stderr.len());
        out.extend_from_slice(&self.stdout);
        out.extend_from_slice(&self.stderr);
        out
    }

    pub fn stdout_trimmed(&self) -> String {
        String::from_utf8_lossy(&self.stdout).trim().to_string()
    }
}

/// Why a command did not succeed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecError {
    /// The spec was rejected before `fork` — nothing ran.
    Invalid(SpecError),
    /// `execve` failed (missing binary, not executable, …).
    Spawn { program: String, reason: String },
    /// The child ran but a pipe could not be served (not a broken-pipe, which is
    /// normal when the child exits before reading its stdin).
    Io { program: String, reason: String },
    /// The deadline elapsed; the child was killed.
    TimedOut { program: String, command: String, after: Duration },
    /// The child ran and reported a non-zero status.
    Failed { program: String, command: String, code: Option<i32>, signal: Option<i32>, output: String },
}

impl ExecError {
    /// Stable machine code for the wire envelope (RA-3).
    pub fn code(&self) -> &'static str {
        match self {
            ExecError::Invalid(_) => "exec_invalid_spec",
            ExecError::Spawn { .. } => "exec_not_available",
            ExecError::Io { .. } => "exec_io_error",
            ExecError::TimedOut { .. } => "exec_timeout",
            ExecError::Failed { .. } => "exec_failed",
        }
    }

    /// The redacted command line, for logs and `rust_diff_log.detail`.
    pub fn command(&self) -> Option<&str> {
        match self {
            ExecError::Invalid(_) | ExecError::Spawn { .. } | ExecError::Io { .. } => None,
            ExecError::TimedOut { command, .. } | ExecError::Failed { command, .. } => Some(command),
        }
    }

    /// Go renders `*exec.ExitError` as `exit status N`, and a signalled child as
    /// `signal: <name>`. Reproduced so existing log scrapers keep working.
    fn status_text(code: Option<i32>, signal: Option<i32>) -> String {
        match (code, signal) {
            (Some(c), _) => format!("exit status {c}"),
            (None, Some(s)) => format!("signal: {}", signal_name(s)),
            (None, None) => "terminated".to_string(),
        }
    }
}

impl fmt::Display for ExecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExecError::Invalid(e) => e.fmt(f),
            // Go: `exec: "foo": executable file not found in $PATH`
            ExecError::Spawn { program, reason } => write!(f, "exec: {program:?}: {reason}"),
            ExecError::Io { program, reason } => write!(f, "{program} failed: {reason}"),
            ExecError::TimedOut { program, after, .. } => {
                write!(f, "{program} failed: 超时 ({}ms)", after.as_millis())
            }
            ExecError::Failed { program, output, code, signal, .. } => {
                write!(f, "{program} failed: {}, output: {output}", ExecError::status_text(*code, *signal))
            }
        }
    }
}

impl std::error::Error for ExecError {}

fn signal_name(sig: i32) -> &'static str {
    match sig {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        6 => "SIGABRT",
        9 => "SIGKILL",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        _ => "SIG?",
    }
}

/// Result of a command that only had to succeed or fail (iptables-style calls).
pub type RunResult = Result<ExecOutput, ExecError>;

/// Execute `spec`. Only reachable from this crate: RA-4 makes `tokio::process` a
/// private implementation detail of `eyves-execx`.
pub async fn execute(spec: CommandSpec) -> RunResult {
    spec.validate().map_err(ExecError::Invalid)?;
    let program = spec.program().to_string();
    let command = spec.display();
    if let Some(use_) = spec.shell_use() {
        // Gate C-87: a shell launch is always announced, with its written justification.
        tracing::warn!(command = %command, why = use_.why, tracked = use_.tracked, "execx: 通过 shell 执行命令");
    }

    let stdin_data = spec.stdin().map(<[u8]>::to_vec);
    let mut cmd = tokio::process::Command::new(&program);
    cmd.args(&spec.argv()[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Upstream leaves stdin on /dev/null unless runStdin sets it (kvm.go:6609).
        .stdin(if stdin_data.is_some() { Stdio::piped() } else { Stdio::null() })
        // Without this, a timed-out child survives as a zombie and keeps holding the
        // device or file it was told to operate on.
        .kill_on_drop(true);

    let mut child = cmd.spawn().map_err(|e| ExecError::Spawn { program: program.clone(), reason: spawn_reason(&e) })?;
    let mut stdin = child.stdin.take();
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();

    let prog = program.clone();
    let reap = async move {
        // stdin, stdout and stderr are drained concurrently: a child that writes a full
        // pipe before reading its input would otherwise deadlock until the deadline.
        let (out, err, fed) = tokio::join!(
            drain(&mut stdout),
            drain(&mut stderr),
            feed_stdin(&mut stdin, stdin_data.as_deref())
        );
        fed.map_err(|e| ExecError::Io { program: prog.clone(), reason: e.to_string() })?;
        let status = child
            .wait()
            .await
            .map_err(|e| ExecError::Spawn { program: prog.clone(), reason: spawn_reason(&e) })?;
        let io_err = |e: std::io::Error| ExecError::Io { program: prog.clone(), reason: e.to_string() };
        Ok::<_, ExecError>((out.map_err(io_err)?, err.map_err(io_err)?, status))
    };

    let (stdout, stderr, status) = match spec.timeout() {
        Some(after) => match tokio::time::timeout(after, reap).await {
            Ok(done) => done?,
            // Dropping `reap` drops the Child, which kills it (kill_on_drop).
            Err(_) => return Err(ExecError::TimedOut { program, command, after }),
        },
        None => reap.await?,
    };

    #[cfg(unix)]
    let signal = {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    };
    #[cfg(not(unix))]
    let signal: Option<i32> = None;

    let out = ExecOutput { stdout, stderr, code: status.code(), signal };
    if out.success() {
        return Ok(out);
    }
    let output = redact::scrub_output(&out.combined(), &secret_values(&spec));
    Err(ExecError::Failed { program, command, code: out.code, signal: out.signal, output })
}

/// The credential *values* in argv, so `scrub_output` can strip them from anything the
/// child echoes back (`chpasswd`, `virsh`, `mysql` all reprint their own command line).
fn secret_values(spec: &CommandSpec) -> Vec<&str> {
    let argv = spec.argv();
    let mut marks = redact::secret_indices(argv);
    marks.extend(spec.secret_positions());
    marks.sort_unstable();
    marks.dedup();
    marks.into_iter().filter_map(|i| argv.get(i).map(String::as_str)).collect()
}

/// Upstream `runQuiet` (`kvm.go:5991`, `lxc/ipv6.go:2599`) is `_ = exec…Run()`: the
/// failure is discarded, which is exactly the bug `antispoof.go:226-231` documents
/// ("界面显示「已开启」而实际一条规则没生效"). This variant returns the error *and*
/// records it, so a caller can still choose to continue.
pub async fn run_quiet(spec: CommandSpec, site: &'static str) -> RunResult {
    match execute(spec).await {
        Ok(out) => Ok(out),
        Err(e @ ExecError::Invalid(_)) => {
            tracing::error!(site, error = %e, "execx: 命令构造非法");
            Err(e)
        }
        Err(e) => {
            tracing::debug!(site, error = %e, "execx: 幂等命令失败，按调用方语义忽略");
            Err(e)
        }
    }
}

async fn drain<R: AsyncReadExt + Unpin>(reader: &mut Option<R>) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    if let Some(r) = reader.as_mut() {
        r.read_to_end(&mut buf).await?;
    }
    Ok(buf)
}

/// Write stdin and close it. A child that exits without consuming its input makes the
/// write or the shutdown fail with `BrokenPipe`; that is *not* an error here — the exit
/// status is the real answer, and Go's `runStdin` likewise lets the status win.
async fn feed_stdin<W: AsyncWriteExt + Unpin>(stdin: &mut Option<W>, data: Option<&[u8]>) -> std::io::Result<()> {
    let Some(w) = stdin.as_mut() else { return Ok(()) };
    if let Some(data) = data {
        if let Err(e) = w.write_all(data).await { break_if_pipe(e)?; }
    }
    if let Err(e) = w.shutdown().await { break_if_pipe(e)?; }
    Ok(())
}

fn break_if_pipe(e: std::io::Error) -> std::io::Result<()> {
    if e.kind() == std::io::ErrorKind::BrokenPipe { Ok(()) } else { Err(e) }
}

fn spawn_reason(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "executable file not found in $PATH".to_string(),
        std::io::ErrorKind::PermissionDenied => "permission denied".to_string(),
        _ => e.to_string(),
    }
}

/// Upstream `exec.LookPath` (`antispoof.go:240`, `chainAttached`): probe a tool before
/// deciding whether a feature is available, instead of running it and parsing stderr.
pub fn look_path(program: &str) -> Option<PathBuf> {
    if program.is_empty() {
        return None;
    }
    if program.contains('/') {
        return is_executable(program).then(|| PathBuf::from(program));
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(program);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

#[cfg(unix)]
fn is_executable(p: impl AsRef<std::path::Path>) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p.as_ref()).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(p: impl AsRef<std::path::Path>) -> bool {
    std::fs::metadata(p.as_ref()).is_ok_and(|m| m.is_file())
}

/// The `Runner` contract shared by upstream `ovn`, `preflight` and `secgroup` — three
/// identical Go interfaces whose comment (`secgroup/iptables.go:31`) spells out the rule
/// this type enforces: *"参数必须逐个传递，禁止 shell 拼接"*.
pub trait Runner: Send + Sync {
    fn run(&self, spec: CommandSpec) -> impl std::future::Future<Output = RunResult> + Send;
}

/// Real process launcher.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessRunner;

impl Runner for ProcessRunner {
    async fn run(&self, spec: CommandSpec) -> RunResult {
        execute(spec).await
    }
}

/// Upstream `Runner.Run(...) (string, error)`: stdout as text, failure folded into the
/// error.
pub async fn run_stdout<R: Runner + ?Sized>(runner: &R, spec: CommandSpec) -> Result<String, ExecError> {
    let out = runner.run(spec).await?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_text_matches_go_formatting() {
        let e = ExecError::Failed {
            program: "tar".into(),
            command: "tar -xzf /tmp/a.tgz".into(),
            code: Some(2),
            signal: None,
            output: "tar: Cowardly refusing to create an empty archive".into(),
        };
        assert_eq!(e.to_string(), "tar failed: exit status 2, output: tar: Cowardly refusing to create an empty archive");
        assert_eq!(e.code(), "exec_failed");

        let s = ExecError::Spawn { program: "qemu-img".into(), reason: "executable file not found in $PATH".into() };
        assert_eq!(s.to_string(), "exec: \"qemu-img\": executable file not found in $PATH");
        assert_eq!(s.code(), "exec_not_available");

        let k = ExecError::Failed { program: "dd".into(), command: "dd".into(), code: None, signal: Some(9), output: String::new() };
        assert!(k.to_string().contains("signal: SIGKILL"), "{k}");

        let t = ExecError::TimedOut { program: "lxc-attach".into(), command: "lxc-attach".into(), after: Duration::from_millis(1500) };
        assert_eq!(t.to_string(), "lxc-attach failed: 超时 (1500ms)");
        assert_eq!(t.code(), "exec_timeout");
    }

    #[test]
    fn look_path_finds_a_real_binary_and_rejects_nonsense() {
        assert!(look_path("sh").is_some());
        assert!(look_path("/bin/sh").is_some());
        assert!(look_path("definitely-not-a-binary-xyzzy").is_none());
        assert!(look_path("").is_none());
        // A directory on PATH is not "executable".
        assert!(look_path("/tmp").is_none());
    }

    #[test]
    fn spec_error_reuses_core_codes() {
        let e = ExecError::Invalid(SpecError::EmptyProgram);
        assert_eq!(e.code(), "exec_invalid_spec");
        assert_eq!(e.to_string(), "命令缺少可执行程序");
        assert!(e.command().is_none());
    }

    #[tokio::test]
    async fn execute_captures_stdout_and_reports_failure_status() {
        let out = execute(CommandSpec::new("/bin/echo", ["hello execx"])).await.unwrap();
        assert_eq!(out.stdout_trimmed(), "hello execx");
        assert!(out.success());
        assert_eq!(out.combined(), b"hello execx\n");

        let e = execute(CommandSpec::just("/bin/false")).await.unwrap_err();
        let ExecError::Failed { program, code, .. } = &e else { panic!("expected Failed, got {e:?}") };
        assert_eq!(program, "/bin/false");
        assert_eq!(*code, Some(1));
        assert_eq!(e.to_string(), "/bin/false failed: exit status 1, output: ");
    }

    #[tokio::test]
    async fn timeout_kills_a_hung_child() {
        let started = std::time::Instant::now();
        let r = execute(CommandSpec::new("/bin/sleep", ["30"]).with_timeout(Duration::from_millis(200))).await;
        let e = r.expect_err("sleep 30 must not finish");
        assert!(matches!(e, ExecError::TimedOut { .. }), "{e:?}");
        assert!(started.elapsed() < Duration::from_secs(5), "child was not killed: {:?}", started.elapsed());
    }

    #[tokio::test]
    async fn stdin_is_written_then_closed() {
        // `cat` exits 0 only when its input ends, which proves shutdown() ran.
        let out = execute(CommandSpec::just("/bin/cat").with_stdin(b"root:hunter2\n")).await.unwrap();
        assert_eq!(out.stdout, b"root:hunter2\n");
        assert!(out.success());
    }

    #[test]
    fn credentials_are_stripped_from_child_output() {
        // chpasswd / virsh / mysql reprint their own argv on stderr, so masking the
        // command line alone is not enough — the output has to be scrubbed too.
        let spec = CommandSpec::new("mysql", ["-u", "root", "-phunter2", "-e", "select 1"]);
        let needles = secret_values(&spec);
        assert_eq!(needles, vec!["-phunter2"]);
        let echoed = "mysql  -u root -phunter2 -e select 1: access denied";
        let scrubbed = redact::scrub_output(echoed.as_bytes(), &needles);
        assert_eq!(scrubbed, "mysql  -u root *** -e select 1: access denied");
    }

    #[tokio::test]
    async fn child_that_ignores_stdin_still_reports_its_status() {
        // /bin/false never reads stdin: the write must not turn into an Io error.
        let e = execute(CommandSpec::just("/bin/false").with_stdin(b"root:hunter2\n"))
            .await
            .unwrap_err();
        assert!(matches!(e, ExecError::Failed { code: Some(1), .. }), "{e:?}");
    }

    #[tokio::test]
    async fn invalid_spec_never_reaches_fork() {
        let e = execute(CommandSpec::just("./evil")).await.unwrap_err();
        assert!(matches!(e, ExecError::Invalid(SpecError::RelativeProgram(_))));
        assert_eq!(e.code(), "exec_invalid_spec");
    }

    #[tokio::test]
    async fn runner_trait_round_trips() {
        struct Echo;
        impl Runner for Echo {
            async fn run(&self, spec: CommandSpec) -> RunResult {
                execute(spec).await
            }
        }
        let txt = run_stdout(&Echo, CommandSpec::new("/bin/echo", ["hi"])).await.unwrap();
        assert_eq!(txt, "hi");
    }
}
