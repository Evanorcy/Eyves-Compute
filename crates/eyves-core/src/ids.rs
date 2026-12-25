// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/api/ssh.go:378-398`
// (`randomHex`, `randomVirtualMAC`).

//! Random identifiers and the deliberate divergences from upstream.
//!
//! Upstream call sites of `randomHex(32)` (64 hex chars) are security-relevant:
//! WebVNC tickets (`api/vnc.go:210`), WebSSH tickets (`api/ssh.go:79`), agent
//! terminal tickets (`api/agent_terminal.go:65`), v2 console tickets
//! (`api/apiv2_instances.go:2017`), API keys (`api/apikey.go:122`), node tokens
//! (`api/nodes.go:49`), KMS data keys (`api/kms.go:365`).

use crate::gohex;

/// Entropy failure. Upstream silently degrades; this port does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RandError;

impl core::fmt::Display for RandError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("system CSPRNG unavailable")
    }
}

impl std::error::Error for RandError {}

/// `byte_len` random bytes rendered as lowercase hex (length = `byte_len * 2`).
///
/// The alphabet comes from [`gohex`], the crate's one port of `encoding/hex` (RD-27).
///
/// # Divergence from upstream (tracked as RA-21)
///
/// Go's `randomHex` (`api/ssh.go:378-384`) falls back to
/// `strconv.FormatInt(time.Now().UnixNano(), 10)` when `crypto/rand` fails. That
/// fallback is (a) attacker-predictable and (b) 19 characters instead of 64, so
/// any ticket minted through it is far weaker *and* changes shape.
/// `crypto/rand` does not fail on Linux, so the fallback is dead code that would
/// only fire in a compromised or exotic environment. This port returns `Err` and
/// makes callers surface a 500 instead of minting a weak token.
pub fn random_hex(byte_len: usize) -> Result<String, RandError> {
    let mut buf = [0u8; 64];
    let mut out = String::with_capacity(byte_len * 2);
    let mut left = byte_len;
    while left > 0 {
        let take = left.min(buf.len());
        fill_bytes(&mut buf[..take])?;
        out.push_str(&gohex::encode(&buf[..take]));
        left -= take;
    }
    Ok(out)
}

/// A locally-administered VM MAC: `02:00:00:xx:xx:xx`.
///
/// Port of `randomVirtualMAC` (`api/ssh.go:388-398`), including the audit note
/// H-8 (the pre-audit version used `math/rand`, only 24 bits and predictable).
/// Same divergence as [`random_hex`]: no time-derived fallback.
pub fn random_virtual_mac() -> Result<String, RandError> {
    let mut b = [0u8; 3];
    fill_bytes(&mut b)?;
    Ok(format!("02:00:00:{:02x}:{:02x}:{:02x}", b[0], b[1], b[2]))
}

/// `getrandom(2)` wrapper; keeps the dependency behind one function.
fn fill_bytes(buf: &mut [u8]) -> Result<(), RandError> {
    getrandom::fill(buf).map_err(|_| RandError)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn hex_length_and_alphabet() {
        let s = random_hex(32).unwrap();
        assert_eq!(s.len(), 64);
        assert!(s.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }

    #[test]
    fn hex_handles_buffer_chunking() {
        let s = random_hex(200).unwrap();
        assert_eq!(s.len(), 400);
    }

    #[test]
    fn zero_length_is_empty_not_an_error() {
        assert_eq!(random_hex(0).unwrap(), "");
    }

    #[test]
    fn tokens_are_unique() {
        let mut seen = HashSet::new();
        for _ in 0..2_000 {
            assert!(seen.insert(random_hex(32).unwrap()));
        }
    }

    #[test]
    fn mac_prefix_and_shape() {
        let m = random_virtual_mac().unwrap();
        assert_eq!(&m[..9], "02:00:00:");
        assert_eq!(m.len(), 17);
        assert_eq!(m.matches(':').count(), 5);
    }

    #[test]
    fn macs_are_unique_enough() {
        let mut seen = HashSet::new();
        for _ in 0..5_000 {
            seen.insert(random_virtual_mac().unwrap());
        }
        // 24 bits of entropy over 5k draws ⇒ birthday collisions are possible but
        // must stay rare; this pins the entropy source is not constant.
        assert!(seen.len() > 4_900, "distinct={}", seen.len());
    }
}
