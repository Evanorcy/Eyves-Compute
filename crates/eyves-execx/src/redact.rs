// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/api/turnstile.go:319-337`
// (`maskSecret`, `turnstileKeyFingerprint`) (Apache-2.0). See NOTICE.

//! Credential masking for anything that leaves the process: log lines,
//! `rust_diff_log.detail`, audit entries, and the exec error text.
//!
//! Upstream leaks in two places this port closes:
//!
//! 1. `runStdin` (`kvm.go:6611`) formats the *whole* combined output into the error,
//!    and `runAntiSpoof` (`antispoof.go:231`) logs `strings.Join(args, " ")` verbatim —
//!    so a `chpasswd`/`mysql -p…` failure writes the credential into the log.
//! 2. `exec.Command(...)` failures surface through `fmt.Errorf("%v")` chains that end
//!    up in the API response body (`apiError.ts:10-29` shows the frontend prints
//!    `error` verbatim), i.e. on screen.
//!
//! Everything in this module is pure and total; no I/O, no allocation surprises.

use crate::spec::REDACTED;
use sha2::{Digest, Sha256};

/// Upstream `maskSecret` (`turnstile.go:320-328`): keep the first four bytes and the
/// length, so an operator can tell "still the same key" from "rotated".
///
/// Byte semantics are preserved deliberately: Go slices `secret[:4]` over bytes, which
/// for a multi-byte UTF-8 secret cuts a codepoint. The port reproduces that and then
/// runs the result through `String::from_utf8_lossy`, because Rust strings cannot hold
/// invalid UTF-8. Same visible prefix, no panics.
pub fn mask_secret(secret: &str) -> String {
    if secret.is_empty() {
        return String::new();
    }
    let bytes = secret.as_bytes();
    if bytes.len() <= 4 {
        return "*".repeat(bytes.len());
    }
    let head = String::from_utf8_lossy(&bytes[..4]).into_owned();
    head + "********"
}

/// Upstream `turnstileKeyFingerprint` (`turnstile.go:331-337`): SHA-256, first 8 hex
/// chars, and a literal `(未配置)` for the empty key. Used in audit rows so a reviewer
/// can correlate without recovering the secret.
pub fn fingerprint8(key: &str) -> String {
    if key.is_empty() {
        return "(未配置)".to_string();
    }
    let digest = Sha256::digest(key.as_bytes());
    let mut out = String::with_capacity(8);
    for byte in digest.iter().take(4) {
        out.push(char::from(b"0123456789abcdef"[usize::from(byte >> 4)]));
        out.push(char::from(b"0123456789abcdef"[usize::from(byte & 0x0f)]));
    }
    out
}

/// Argument prefixes whose *value* is a credential when passed on the command line.
///
/// This is a log-hygiene heuristic, not a parser: matching only affects what a log
/// line shows, never what is executed. The list is the set actually observed at the
/// upstream exec sites (`mysql -p`, `chpasswd`, `rbd --keyfile`-style `--secret`,
/// `smbclient -W/-p`, `virsh --passwd`).
const SECRET_PREFIXES: &[&str] = &["--password=", "--passwd=", "--pass=", "-p", "-W", "--secret="];

/// Flags that take the credential as the *following* argument.
const SECRET_FLAGS_NEXT: &[&str] = &["--password", "--passwd", "--secret", "-W"];

/// Positions in `argv` that should be masked before logging.
///
/// `-p` alone (no attached value) is *not* masked; `-pSECRET` is. A bare flag from
/// `SECRET_FLAGS_NEXT` masks the next position.
pub fn secret_indices(argv: &[String]) -> Vec<usize> {
    let mut hits = Vec::new();
    for (i, arg) in argv.iter().enumerate() {
        if i == 0 {
            continue;
        }
        if SECRET_PREFIXES.iter().any(|p| arg.starts_with(p) && arg.len() > p.len()) {
            hits.push(i);
            continue;
        }
        if SECRET_FLAGS_NEXT.contains(&arg.as_str()) && i + 1 < argv.len() {
            hits.push(i + 1);
        }
    }
    hits.sort_unstable();
    hits.dedup();
    hits
}

/// Replace every occurrence of `needles` in process output with `***`.
///
/// Needed because `qemu-nbd`, `virsh` and `lxc-attach` echo the failing command line
/// back on stderr, so masking argv alone is not enough.
pub fn scrub_output(output: &[u8], needles: &[&str]) -> String {
    let mut text = String::from_utf8_lossy(output).into_owned();
    for needle in needles {
        if needle.is_empty() {
            continue;
        }
        text = text.replace(needle, REDACTED);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_secret_matches_go_semantics() {
        // turnstile.go:320-328
        assert_eq!(mask_secret(""), "");
        assert_eq!(mask_secret("a"), "*");
        assert_eq!(mask_secret("abcd"), "****");
        assert_eq!(mask_secret("abcde"), "abcd********");
        assert_eq!(mask_secret("super-secret-key"), "supe********");
        // Byte-sliced prefix, lossy-decoded: the 4-byte window cuts 钥 in half, so
        // the replacement character is the *expected* result, not a bug.
        let m = mask_secret("密钥密钥");
        assert_eq!(m, "密\u{FFFD}********");
        assert_eq!(m.chars().count(), 10);
    }

    #[test]
    fn fingerprint_is_stable_short_and_blank_aware() {
        assert_eq!(fingerprint8(""), "(未配置)");
        let a = fingerprint8("site-secret");
        assert_eq!(a.len(), 8);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()), "{a}");
        assert_eq!(a, fingerprint8("site-secret"));
        assert_ne!(a, fingerprint8("site-secreu"));
        // Cross-checked against the Go side: sha256("abc") = ba7816bf…
        assert_eq!(fingerprint8("abc"), "ba7816bf");
    }

    #[test]
    fn secret_indices_covers_the_observed_forms() {
        let argv = |v: &[&str]| -> Vec<String> { v.iter().map(|s| s.to_string()).collect() };
        assert_eq!(secret_indices(&argv(&["mysql", "-uroot", "-phunter2"])), vec![2]);
        assert_eq!(secret_indices(&argv(&["mysql", "--password", "hunter2"])), vec![2]);
        assert_eq!(secret_indices(&argv(&["x", "--password=hunter2"])), vec![1]);
        assert_eq!(secret_indices(&argv(&["smbclient", "-W", "DOM", "//s/c"])), vec![2]);
        // A bare -p with nothing attached is a normal flag, not a credential.
        assert_eq!(secret_indices(&argv(&["grep", "-p", "x"])), Vec::<usize>::new());
        // Never the program itself.
        assert_eq!(secret_indices(&argv(&["-passwordx"])), Vec::<usize>::new());
    }

    #[test]
    fn scrub_output_removes_echoed_credentials() {
        let out = b"chpasswd: (user root) pam_chauthtok() failed, error:
chpasswd: (line 1) invalid password 'hunter2'".to_vec();
        let scrubbed = scrub_output(&out, &["hunter2"]);
        assert!(scrubbed.contains("invalid password '***'"), "{scrubbed}");
        assert!(!scrubbed.contains("hunter2"));
        // Empty needles must not turn the whole output into ***.
        assert_eq!(scrub_output(b"plain", &[""]), "plain");
    }

    #[test]
    fn scrub_survives_non_utf8_output() {
        let out = [0xffu8, 0xfe, b'o', b'k'];
        let s = scrub_output(&out, &[]);
        assert!(s.contains("ok"), "{s}");
    }
}
