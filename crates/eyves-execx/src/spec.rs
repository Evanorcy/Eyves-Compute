// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb exec helpers:
//   backend/internal/kvm/kvm.go:6608-6641   (runStdin, cmdTimeout*, execWithTimeout)
//   backend/internal/lxc/lxc.go:5714-5735   (execWithTimeout)
//   backend/internal/api/container_stats.go:463-482 (execCommandTimeoutSec, execLXCAttachWithTimeout)
//   backend/internal/secgroup/iptables.go:29-33     (Runner contract)
//   backend/internal/netbackend/ovn/ovn.go:30-32
// (Apache-2.0). See NOTICE.

//! Declarative command specifications: argv only, never a shell string.
//!
//! Upstream has **303** `exec.Command(` sites, **96** `exec.CommandContext(` sites and
//! **26** `sh -c` sites (non-test, `20 §2.3`). The `sh -c` sites are the injection
//! surface: `internal/api/host.go:1562` interpolates a network-interface name into a
//! shell script, `internal/lxc/lxc.go:4388` interpolates an LXC name. The Rust port
//! collapses all 399 sites onto this type, and gate **C-87** counts `sh -c` in the
//! port: the baseline is **0**, and it may never go up.
//!
//! The three Go `Runner` interfaces (`ovn`, `preflight`, `secgroup`) all carry the same
//! contract — `secgroup/iptables.go:30` states it in a comment: *"参数必须逐个传递，禁止
//! shell 拼接"*. That contract is what `CommandSpec` enforces structurally.

use std::fmt;

/// Upstream `cmdTimeoutShort` (`kvm.go:6623`).
pub const CMD_TIMEOUT_SHORT: std::time::Duration = std::time::Duration::from_secs(15);
/// Upstream `cmdTimeoutMedium` (`kvm.go:6624`) and `execCommandTimeoutSec`
/// (`container_stats.go:465`) — the two agree on 30s, so one constant serves both.
pub const CMD_TIMEOUT_MEDIUM: std::time::Duration = std::time::Duration::from_secs(30);
/// Upstream `cmdTimeoutLong` (`kvm.go:6625`).
pub const CMD_TIMEOUT_LONG: std::time::Duration = std::time::Duration::from_secs(60);

/// Placeholder substituted for argv entries marked secret before anything is logged.
pub const REDACTED: &str = "***";

/// A rejected command specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    /// `argv` was empty, or the program name was.
    EmptyProgram,
    /// The program contains a `/` that is not a leading one, i.e. a relative path
    /// such as `./sh` or `../../bin/sh`. Only bare `$PATH` names and absolute paths
    /// are executable, so a caller cannot smuggle a binary chosen from an attacker
    /// -controlled working directory.
    RelativeProgram(String),
    /// An argument contains a NUL byte, which `execve` cannot carry.
    ArgContainsNul(usize),
    /// An LXC / namespace target name is not in the safe character set.
    UnsafeTargetName { field: &'static str, value: String },
    /// A shell was requested without an issue tracker reference and a written reason.
    UnjustifiedShell,
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpecError::EmptyProgram => f.write_str("命令缺少可执行程序"),
            SpecError::RelativeProgram(p) => write!(f, "可执行程序必须是绝对路径或 $PATH 中的名字: {p}"),
            SpecError::ArgContainsNul(i) => write!(f, "参数 #{i} 含 NUL 字节"),
            SpecError::UnsafeTargetName { field, value } => {
                write!(f, "{field} 名称不合法: {value}")
            }
            SpecError::UnjustifiedShell => f.write_str("使用 shell 必须同时给出 why 与 tracked 编号"),
        }
    }
}

impl SpecError {
    /// Stable machine code, per RA-3 (domain crates never emit HTTP status codes).
    pub fn code(&self) -> &'static str {
        match self {
            SpecError::EmptyProgram
            | SpecError::RelativeProgram(_)
            | SpecError::ArgContainsNul(_)
            | SpecError::UnsafeTargetName { .. }
            | SpecError::UnjustifiedShell => "exec_invalid_spec",
        }
    }
}

/// Why a command is allowed to go through a shell at all.
///
/// There is no such constructor reachable from production code in this port — the
/// type exists so the *audit* is explicit if a card ever needs it (RT-9 prefix routes
/// aside, nothing upstream genuinely requires a shell; every `sh -c` site is a
/// pipeline that can be expressed as argv plus in-process piping).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellUse {
    /// What the shell is needed for, in one sentence.
    pub why: &'static str,
    /// Issue / task-card id that authorised it, e.g. `"RS-13"`.
    pub tracked: &'static str,
}

/// One process launch: program, arguments, deadline, stdin, and which arguments are
/// credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    argv: Vec<String>,
    timeout: Option<std::time::Duration>,
    stdin: Option<Vec<u8>>,
    /// Indices into `argv` (>= 1) whose value must never reach a log line.
    secret_at: Vec<usize>,
    shell: Option<ShellUse>,
}

impl CommandSpec {
    /// `program` is resolved through `$PATH` exactly like Go's `exec.Command(name)`.
    ///
    /// # Divergence (RA-21)
    /// Go's bare `exec.Command` has **no** deadline; only the `execWithTimeout` helpers
    /// add one, and 303 of the 399 call sites use the bare form. Here a deadline is the
    /// default (`CMD_TIMEOUT_MEDIUM`, 30s — the value upstream itself picked in
    /// `container_stats.go:465`), because the upstream comment at `kvm.go:6618-6621`
    /// states the reason: a hung `lxc-attach` / unresponsive guest-agent leaks the
    /// goroutine *and* blocks the HTTP handler forever. Callers that already hold a
    /// cancellation scope opt out with [`CommandSpec::unlimited`].
    pub fn new<I, S>(program: impl Into<String>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut argv = Vec::new();
        argv.push(program.into());
        argv.extend(args.into_iter().map(Into::into));
        Self { argv, timeout: Some(CMD_TIMEOUT_MEDIUM), stdin: None, secret_at: Vec::new(), shell: None }
    }

    /// A command with no arguments. Separate constructor because `new(program, [])`
    /// cannot infer the element type of the empty iterator.
    pub fn just(program: impl Into<String>) -> Self {
        Self::new(program, Vec::<String>::new())
    }

    /// `lxc-attach -n <name> -- <argv…>` — upstream `execLXCAttachWithTimeout`
    /// (`container_stats.go:466-470`).
    ///
    /// # Divergence (RA-21)
    /// Go passes the container name through unvalidated. A name starting with `-`
    /// would be parsed by `lxc-attach` as an option, so this port rejects it. Valid
    /// LXC names (`lxc-create` requires `[a-zA-Z0-9._-]+` with no leading `-`) are
    /// unaffected.
    pub fn lxc_attach(lxc_name: &str, argv: &[&str]) -> Result<Self, SpecError> {
        check_target_name("lxc", lxc_name)?;
        let mut args = vec!["-n".to_string(), lxc_name.to_string(), "--".to_string()];
        args.extend(argv.iter().map(|s| (*s).to_string()));
        Ok(Self::new("lxc-attach", args))
    }

    /// `nsenter -t <pid> -n -- <argv…>` — upstream `security_sockets.go:107`, which
    /// wraps the payload in `sh -c`; the port keeps it as argv.
    pub fn nsenter_net(pid: u32, argv: &[&str]) -> Self {
        let mut args = vec![format!("-t{pid}"), "-n".to_string(), "--".to_string()];
        args.extend(argv.iter().map(|s| (*s).to_string()));
        Self::new("nsenter", args)
    }

    /// Upstream `execWithTimeout(timeout, …)`: a non-positive timeout means *no
    /// deadline* (`kvm.go:6637-6641`, `lxc.go:5726-5730`).
    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = if timeout.is_zero() { None } else { Some(timeout) };
        self
    }

    /// Drop the deadline. Mirrors the `timeout <= 0` branch of upstream helpers, used
    /// when the caller already holds a context (task queue workers).
    pub fn unlimited(mut self) -> Self {
        self.timeout = None;
        self
    }

    /// Data written to the child's stdin, then closed. Upstream `runStdin`
    /// (`kvm.go:6608-6615`).
    pub fn with_stdin(mut self, data: impl Into<Vec<u8>>) -> Self {
        self.stdin = Some(data.into());
        self
    }

    /// Mark argv positions as credentials. Position 0 (the program) is ignored.
    pub fn with_secret_at(mut self, indices: &[usize]) -> Self {
        self.secret_at.extend(indices.iter().copied().filter(|i| *i > 0));
        self.secret_at.sort_unstable();
        self.secret_at.dedup();
        self
    }

    /// The only way to build a shell command. Both fields are mandatory and appear in
    /// the log line, so a future `sh -c` cannot be added silently.
    pub fn shell(program: &str, script: &str, use_: ShellUse) -> Self {
        let mut spec = Self::new(program, ["-c", script]);
        spec.shell = Some(use_);
        spec
    }

    pub fn argv(&self) -> &[String] {
        &self.argv
    }

    pub fn program(&self) -> &str {
        // `validate()` rejects an empty argv; the fallback keeps this infallible.
        self.argv.first().map(String::as_str).unwrap_or("")
    }

    pub fn timeout(&self) -> Option<std::time::Duration> {
        self.timeout
    }

    pub fn stdin(&self) -> Option<&[u8]> {
        self.stdin.as_deref()
    }

    pub fn shell_use(&self) -> Option<ShellUse> {
        self.shell
    }

    /// argv positions the caller explicitly marked as credentials.
    pub fn secret_positions(&self) -> &[usize] {
        &self.secret_at
    }

    /// The program name, used in error text so messages stay byte-compatible with
    /// upstream's `fmt.Errorf("%s failed: %v, output: %s", command, …)`.
    pub fn program_basename(&self) -> String {
        self.program().rsplit('/').next().unwrap_or("").to_string()
    }

    /// Redacted single-line form, safe for logs and for `rust_diff_log.detail`.
    pub fn display(&self) -> String {
        self.argv
            .iter()
            .enumerate()
            .map(|(i, a)| {
                if self.secret_at.contains(&i) { REDACTED.to_string() } else { a.clone() }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Everything the executor needs to check before touching `fork`.
    pub fn validate(&self) -> Result<(), SpecError> {
        let program = self.argv.first().ok_or(SpecError::EmptyProgram)?;
        if program.is_empty() {
            return Err(SpecError::EmptyProgram);
        }
        if program.contains('/') && !program.starts_with('/') {
            return Err(SpecError::RelativeProgram(program.clone()));
        }
        for (i, a) in self.argv.iter().enumerate() {
            if a.as_bytes().contains(&0) {
                return Err(SpecError::ArgContainsNul(i));
            }
        }
        if let Some(use_) = self.shell
            && (use_.why.trim().is_empty() || use_.tracked.trim().is_empty())
        {
            return Err(SpecError::UnjustifiedShell);
        }
        Ok(())
    }
}

/// Instance / namespace names that end up as a separate argv entry still must not be
/// able to look like an option.
fn check_target_name(field: &'static str, value: &str) -> Result<(), SpecError> {
    let bad = value.is_empty()
        || value.starts_with('-')
        || value.chars().any(|c| c == '\0' || c == '\n' || c == '\r' || c == ' ' || c == '/');
    if bad {
        return Err(SpecError::UnsafeTargetName { field, value: value.to_string() });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lxc_attach_matches_upstream_shape() {
        let s = CommandSpec::lxc_attach("web-cn-01", &["ip", "-4", "addr", "show", "eth0"]).unwrap();
        assert_eq!(
            s.argv(),
            ["lxc-attach", "-n", "web-cn-01", "--", "ip", "-4", "addr", "show", "eth0"]
        );
        assert_eq!(s.program_basename(), "lxc-attach");
        assert_eq!(s.timeout(), Some(CMD_TIMEOUT_MEDIUM));
    }

    #[test]
    fn lxc_attach_rejects_option_looking_names() {
        for bad in ["", "-n", "--help", "a b", "a/b", "a\nb"] {
            let e = CommandSpec::lxc_attach(bad, &["true"]).unwrap_err();
            assert!(matches!(e, SpecError::UnsafeTargetName { .. }), "{bad} -> {e:?}");
        }
        assert!(CommandSpec::lxc_attach("web-cn-01", &[]).is_ok());
    }

    #[test]
    fn non_positive_timeout_means_unlimited() {
        let s = CommandSpec::new("ip", ["link"]).with_timeout(std::time::Duration::ZERO);
        assert_eq!(s.timeout(), None);
        let s = CommandSpec::new("ip", ["link"]).with_timeout(std::time::Duration::from_secs(5));
        assert_eq!(s.timeout(), Some(std::time::Duration::from_secs(5)));
        assert!(s.unlimited().timeout().is_none());
    }

    #[test]
    fn relative_program_is_rejected() {
        assert_eq!(
            CommandSpec::new("./sh", ["-c", "id"]).validate(),
            Err(SpecError::RelativeProgram("./sh".into()))
        );
        assert_eq!(CommandSpec::just("bin/sh").validate(), Err(SpecError::RelativeProgram("bin/sh".into())));
        assert!(CommandSpec::just("/bin/sh").validate().is_ok());
        assert!(CommandSpec::just("sh").validate().is_ok());
        assert_eq!(CommandSpec::just("").validate(), Err(SpecError::EmptyProgram));
    }

    #[test]
    fn nul_argument_is_rejected() {
        let s = CommandSpec::new("echo", ["ok", "a\0b"]);
        assert_eq!(s.validate(), Err(SpecError::ArgContainsNul(2)));
    }

    #[test]
    fn secrets_are_redacted_in_display_only() {
        let s = CommandSpec::new("chpasswd", ["-u", "root"]).with_secret_at(&[2]).with_secret_at(&[2]);
        assert_eq!(s.display(), "chpasswd -u ***");
        assert_eq!(s.argv()[2], "root", "the real argv is untouched");
    }

    #[test]
    fn shell_requires_a_written_justification() {
        let ok = ShellUse { why: "portmap 需要 iptables-save 管道", tracked: "RS-13" };
        let s = CommandSpec::shell("sh", "-c", ok).with_stdin(b"x");
        assert!(s.shell_use().is_some());
        let weak = ShellUse { why: "  ", tracked: "RS-13" };
        assert_eq!(CommandSpec::shell("sh", "id", weak).validate(), Err(SpecError::UnjustifiedShell));
    }

    #[test]
    fn nsenter_net_keeps_argv_separate() {
        let s = CommandSpec::nsenter_net(4242, &["ss", "-tlnp"]);
        assert_eq!(s.argv(), ["nsenter", "-t4242", "-n", "--", "ss", "-tlnp"]);
        assert!(s.validate().is_ok());
    }

    #[test]
    fn display_never_leaks_a_marked_position() {
        // `lxc-attach -n c1 -- chpasswd` with the credential pushed through stdin:
        // neither the argv line nor the spec's display form may carry it.
        let s = CommandSpec::lxc_attach("c1", &["chpasswd"]).unwrap().with_stdin(b"root:hunter2\n");
        assert_eq!(s.display(), "lxc-attach -n c1 -- chpasswd");
        assert!(!s.display().contains("hunter2"));
        assert_eq!(s.stdin(), Some(&b"root:hunter2\n"[..]));

        // A credential passed as an argument is masked only where it was marked.
        let p = CommandSpec::new("mysql", ["-u", "root", "-phunter2", "-e", "select 1"])
            .with_secret_at(&[3]);
        assert_eq!(p.display(), "mysql -u root *** -e select 1");
        assert_eq!(p.argv()[3], "-phunter2");
    }
}
