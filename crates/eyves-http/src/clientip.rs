// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/server/server.go:52-64` (`clientAddress`) and the
// `net.SplitHostPort`/`strings.TrimSpace` steps it starts from (Apache-2.0). See NOTICE.

//! RS-07c, part 2: the peer address, before anyone asks what it means.
//!
//! `clientAddress` is the key the rate limiter, the abuse tooling and the panel access log all use, so
//! a port that "normalises" it differently silently moves a throttle bucket or lets one address impersonate
//! another. `tests/remote_host.csv` pins 486 rows of it.
//!
//! # What is *not* here
//!
//! The interesting half of Go's `clientAddress` is `config.ResolveForwardedIPForRequest(direct, r)`, and
//! that lives in `internal/config` — it is **RS-04**, together with `EvaluatePanelAccess`, the trusted-proxy
//! CIDR list, and the rule that `X-Real-IP` and `CF-Connecting-IP` are ignored entirely. Rather than
//! reimplement config's policy behind a different door, [`client_address`] takes the forwarded answer as a
//! closure and only owns the two steps that really are `internal/server`'s: trimming the port off
//! `RemoteAddr`, and preferring whatever config returned over that peer.
//!
//! The fixture rows with `trusted_proxies` non-empty are therefore RS-04's acceptance set, kept here so the
//! corpus is complete the day that card lands. The rows with it empty — every one of which ignores the
//! headers and returns the direct peer — are asserted by `tests/http_contract.rs` today.

use eyves_core::gourl::net_split_host_port;

/// `server.go:52-58`: the direct peer, with the port removed the way Go removes it.
///
/// Three steps, in this order, and the order is the whole contract:
///
/// 1. `strings.TrimSpace` — a trailing space is a thing proxies put there, and `10.0.0.1:55555 ` must
///    still split.
/// 2. `net.SplitHostPort`, keeping the host *only on success*. An address with no port (`192.0.2.8`,
///    `::1`, `garbage`) fails the split and is kept **verbatim**, so `::1` does not become `:`.
/// 3. strip one leading `[` and one trailing `]`. This runs *after* the split, which is why `[::1]`
///    (a bracketed address with no port, so the split fails) still ends up as `::1`, while `[::1` loses
///    only its opening bracket.
///
/// Nothing here validates an IP. `garbage` stays `garbage` and reaches the caller's set comparisons.
pub fn direct_peer(remote_addr: &str) -> &str {
    // `strings.TrimSpace` and `str::trim` agree on every byte a socket address can contain: both cut
    // the ASCII control space plus `U+0085`/`U+00A0` and the Unicode `Z` separators.
    let mut peer = remote_addr.trim();
    if let Some((host, _port)) = net_split_host_port(peer) {
        peer = host;
    }
    // Suffix first, then prefix — `strings.TrimPrefix(strings.TrimSuffix(...), "[")`.
    let peer = peer.strip_suffix(']').unwrap_or(peer);
    peer.strip_prefix('[').unwrap_or(peer)
}

/// `clientAddress`'s two-step decision, with the forwarded lookup injected.
///
/// `forwarded` is `config.ResolveForwardedIPForRequest(direct, r)` as seen from here: given the direct
/// peer, return the address to report, or `None` to fall back to the peer itself. Returning `Some("")`
/// is not a thing upstream does; the `Option` is the whole interface.
pub fn client_address<F>(remote_addr: &str, forwarded: F) -> String
where
    F: FnOnce(&str) -> Option<String>,
{
    let peer = direct_peer(remote_addr);
    match forwarded(peer) {
        Some(ip) => ip,
        None => peer.to_owned(),
    }
}
