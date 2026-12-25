// SPDX-License-Identifier: Apache-2.0
//
// Port target: EyvesCloud v3.6.37+db49fdb process-launch surface.
//   backend/internal/api/container_stats.go:463-482  (timeouts, lxc-attach wrapper)
//   backend/internal/kvm/kvm.go:5991,6608-6641       (runQuiet, runStdin, execWithTimeout)
//   backend/internal/lxc/lxc.go:5714-5735            (execWithTimeout)
//   backend/internal/api/antispoof.go:226-247        (runAntiSpoof, chainAttached)
//   backend/internal/secgroup/iptables.go:29-33      (Runner contract)
//   backend/internal/netbackend/ovn/ovn.go:30-32
// All upstream sources are Apache-2.0. See NOTICE.

//! # eyves-execx
//!
//! Every external command in the Rust port goes through this crate. Task card
//! **RS-02**, phase **RP-2** (the calibration card: the Go→Rust line ratio is measured
//! here first, RT-4).
//!
//! Upstream counts, non-test, from `20 §2.3`:
//!
//! | pattern | Go sites | Rust port |
//! |---|---:|---:|
//! | `exec.Command(` | 303 | 0 — all funnel into [`CommandSpec`] |
//! | `exec.CommandContext(` | 96 | 0 — the deadline is a field of [`CommandSpec`] |
//! | `"sh", "-c"` | 26 | **0**, enforced by `gates::no_shell_dash_c` |
//! | `_ = …Run()` (discarded exec error) | many | [`run_quiet`] returns and logs |
//!
//! The gates in the `gates` module (test-only, so rustdoc cannot link it) are the executable
//! form of C-85, C-87 and C-88; they scan the
//! whole workspace, so a regression anywhere in `crates/` or `apps/` fails this test
//! target, not just this crate.

pub mod redact;
pub mod runner;
pub mod spec;

#[cfg(test)]
pub mod gates;

pub use redact::{fingerprint8, mask_secret, scrub_output, secret_indices};
pub use runner::{
    ExecError, ExecOutput, ProcessRunner, RunResult, Runner, execute, look_path, run_quiet, run_stdout,
};
pub use spec::{
    CMD_TIMEOUT_LONG, CMD_TIMEOUT_MEDIUM, CMD_TIMEOUT_SHORT, CommandSpec, ShellUse, SpecError,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_surface_is_the_documented_one() {
        // Downstream crates (RS-10…RS-17) are only allowed the spec + runner surface.
        // If this list grows, the dependency-direction gate (RA-4) needs re-review.
        fn assert_runner<T: Runner>(_: &T) {}
        assert_runner(&ProcessRunner);
        let s = CommandSpec::new("ip", ["-br", "link"]).with_timeout(CMD_TIMEOUT_SHORT);
        assert_eq!(s.timeout(), Some(CMD_TIMEOUT_SHORT));
        assert!(s.validate().is_ok());
        assert_eq!(mask_secret("abcdefgh"), "abcd********");
        assert_eq!(secret_indices(&["x".to_string(), "-phunter2".to_string()]), vec![1]);
    }
}
