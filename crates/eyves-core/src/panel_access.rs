// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/config/panel_access.go` (Apache-2.0). See NOTICE.

//! `panel_access.go`: who may reach the panel at all.
//!
//! This is the policy behind `panelAccessMiddleware` — the layer that answers 403 `访问受限` before any
//! handler runs — and behind `clientIP()`'s trusted-proxy walk. `eyves-http` carries the *shape* of the
//! decision (the two frozen denial sentences, the header plumbing) as of RS-07d; the arithmetic was
//! Go's until this file.
//!
//! Three properties in here are load-bearing for a control plane that is expected to hold a million
//! containers, and each one is a decision the Go comments make explicitly:
//!
//! * **A blocklist entry works even with the policy switched off.** `BlockedSources` is evaluated
//!   before `Enabled`, so an operator can suppress an abusive source without turning the whole panel
//!   into an allowlist. Reordering those two clauses would look like a cosmetic change and would
//!   silently disarm every ban.
//! * **A direct loopback peer is always allowed**, blocklist included — the emergency-recovery path.
//!   It is allowed only when the address was *not* taken from `X-Forwarded-For`, or a proxy that is
//!   itself on loopback could present `X-Forwarded-For: 127.0.0.1` and walk in.
//! * **`X-Real-IP` and `CF-Connecting-IP` are never trusted.** They carry no chain to verify, so a
//!   proxy that passes them through lets the client pick its own source address — which would defeat
//!   the IP rate limiter, the allowlist and the audit trail at once. The fields exist on
//!   [`ForwardedClientHeaders`] because the request does, and they are deliberately unread here.
//!
//! # Why this is in `eyves-core`
//!
//! The policy is judged on an [`PanelAccessPolicy`], and that type is part of the stored document (RS-04b-2a
//! put it in [`crate::cfg_model`], where RA-1 says every crate may reach it). Keeping the arithmetic in
//! `eyves-configstore` would have meant either a second, `Vec`-based copy of the same Go struct — two answers
//! to one question, which is what RD-20 exists to prevent — or a dependency edge from the document model to
//! the store. So the module moved whole (RD-22②: visibility and naming only) and `eyves_configstore::panel_access`
//! is now the re-export it became, to be retired at RS-19's 收口.
//!
//! # Facts the corpus pinned
//!
//! * Normalisation is idempotent *by construction*: `10.0.0.7/8` and `10.0.0.0/8` collapse to one
//!   entry (`Masked()`), while `127.0.0.1` and `10.0.0.1/32` stay distinct — `panel_normalize.csv` rows
//!   `masked-equal` and `disjoint`.
//! * `::ffff:10.0.0.1` normalises to `10.0.0.1`, so an allowlist written in mapped form still matches a
//!   plain IPv4 peer (`unmapped-equal`).
//! * `fe80::1%eth0` is refused in a *list* with `IPv6 zones are not supported`, but the sentence comes
//!   from `netip.ParseAddr`, not from that string — a zoned CIDR fails earlier with
//!   `IPv6 zones cannot be present in a prefix`, and the two texts are not interchangeable.
//! * `10.0.0.1:80` (a `host:port` pair, which is what `RemoteAddr` looks like) is **not** a valid
//!   source, while `EvaluatePanelAccess` accepts exactly that shape for the peer. The two functions
//!   parse differently on purpose: `parseRemoteIP` splits host and port, `normalizeIPRange` does not.
//! * `panel_access.csv` row 1: with an empty policy, `127.0.0.1:443` is allowed with
//!   `direct = current = 127.0.0.1` and `used_forwarded = 0`, and the forwarded resolver reports
//!   `found = 0` because there is no trusted proxy to consult.

use crate::cfg_model::PanelAccessPolicy;
use crate::gonetip::{self, Addr};
use crate::gourl::{go_quote, net_split_host_port};

/// One of the policy's three source lists, read the way Go reads a `[]string` field: a nil list and an
/// empty one are both "no entries", so every judgement below collapses the [`Option`]. The wrapper exists
/// only because `encoding/json` keeps them apart on the wire (`null` versus `[]`), which is a storage
/// fact, not an access-control one.
fn entries(list: &Option<Vec<String>>) -> &[String] {
    list.as_deref().unwrap_or_default()
}

/// `ForwardedClientHeaders` (panel_access.go:26-30).
#[derive(Debug, Clone, Default)]
pub struct ForwardedClientHeaders {
    /// `X-Forwarded-For`, joined exactly as the client sent it.
    pub forwarded_for: String,
    /// `X-Real-IP`. Read by upstream only to populate the struct; never trusted.
    pub real_ip: String,
    /// `CF-Connecting-IP`. Same status as [`Self::real_ip`].
    pub cf_connecting_ip: String,
}

/// `PanelAccessDecision` (panel_access.go:33-39).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PanelAccessDecision {
    /// Proceed with the request.
    pub allowed: bool,
    /// The peer matched the blocklist — a different 403 sentence from "not on the allowlist".
    pub blocked: bool,
    /// The TCP peer, as netip printed it (`""` when it did not parse).
    pub direct_source: String,
    /// The address the policy was actually judged against, after the forwarded walk.
    pub current_source: String,
    /// Whether [`Self::current_source`] came from `X-Forwarded-For`.
    pub used_forwarded: bool,
}

/// `NormalizePanelAccessPolicy` (panel_access.go:41-68).
///
/// The order is the contract: allowed, trusted, blocked are each normalised (and each failure names
/// its own label), *then* "enabled with no allowed source" is refused, *then* the allowed/blocked
/// overlap is refused. Swapping the last two would turn a misconfiguration into a confusing error.
pub fn normalize_panel_access_policy(
    policy: &PanelAccessPolicy,
) -> Result<PanelAccessPolicy, String> {
    let allowed = normalize_ip_ranges(entries(&policy.allowed_sources), "allowed source")?;
    let trusted = normalize_ip_ranges(entries(&policy.trusted_proxies), "trusted proxy")?;
    let blocked = normalize_ip_ranges(entries(&policy.blocked_sources), "blocked source")?;
    if policy.enabled && allowed.is_empty() {
        return Err("at least one allowed IP address or CIDR is required".to_string());
    }
    if let Some(dup) = first_shared_entry(&allowed, &blocked) {
        return Err(format!(
            "IP address or CIDR {} appears in both allowed and blocked sources",
            go_quote(&dup)
        ));
    }
    // `normalizeIPRanges` starts from `make([]string, 0, len(values))`, so a normalised list is *never*
    // nil — an empty one re-marshals as `[]`, where the zero policy returned beside an error is `null`.
    Ok(PanelAccessPolicy {
        enabled: policy.enabled,
        allowed_sources: Some(allowed),
        trusted_proxies: Some(trusted),
        blocked_sources: Some(blocked),
    })
}

/// `firstSharedEntry` (panel_access.go:71-85): the first element of `b` that also appears in `a`.
///
/// "First" is measured on `b`, because that is the slice Go iterates after building the set from `a`,
/// and the message quotes whichever entry it finds.
fn first_shared_entry(a: &[String], b: &[String]) -> Option<String> {
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let seen: std::collections::HashSet<&str> = a.iter().map(String::as_str).collect();
    b.iter().find(|v| seen.contains(v.as_str())).cloned()
}

/// `normalizeIPRanges` (panel_access.go:87-106): trim, drop blanks, normalise, de-duplicate, keep order.
pub fn normalize_ip_ranges(values: &[String], label: &str) -> Result<Vec<String>, String> {
    let mut result: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in values {
        let value = raw.trim();
        if value.is_empty() {
            continue;
        }
        let normalized = normalize_ip_range(value)
            .map_err(|err| format!("invalid {label} {}: {err}", go_quote(value)))?;
        if seen.insert(normalized.clone()) {
            result.push(normalized);
        }
    }
    Ok(result)
}

/// `normalizeIPRange` (panel_access.go:108-127).
///
/// A CIDR is stored **masked** and a plain address is stored **unmapped**, both through `netip`, so the
/// two spellings of one range become one string. The error text is Go's, byte for byte, because it is
/// what an admin sees in the API response.
pub fn normalize_ip_range(value: &str) -> Result<String, String> {
    if value.contains('/') {
        let prefix = gonetip::parse_prefix(value)?;
        if !prefix.addr().zone().is_empty() {
            // Unreachable through `netip.ParsePrefix`, which refuses a zone first; kept because Go
            // keeps it, and because deleting it would make a future parser change silent.
            return Err("IPv6 zones are not supported".to_string());
        }
        return Ok(prefix.masked().string());
    }
    let addr = gonetip::parse_addr(value).map_err(|e| e.display(value))?;
    if !addr.zone().is_empty() {
        return Err("IPv6 zones are not supported".to_string());
    }
    Ok(addr.unmap().string())
}

/// `EvaluatePanelAccess` (panel_access.go:171-212).
///
/// The six-step order the upstream comment lists is preserved exactly: parse the peer (a peer that
/// does not parse is a refusal with an empty decision), walk the forwarded chain when the peer is
/// trusted, let a **direct** loopback through, then the blocklist, then `Enabled`, then the allowlist.
pub fn evaluate_panel_access(
    policy: &PanelAccessPolicy,
    remote_addr: &str,
    headers: &ForwardedClientHeaders,
) -> PanelAccessDecision {
    let mut decision = PanelAccessDecision::default();
    let Some(direct) = parse_remote_ip(remote_addr) else {
        return decision;
    };
    decision.direct_source = direct.string();
    decision.current_source = direct.string();

    let mut current = direct.clone();
    if ip_in_ranges(&direct, entries(&policy.trusted_proxies))
        && let Some(forwarded) =
            resolve_forwarded_ip(&direct, entries(&policy.trusted_proxies), headers)
    {
        current = forwarded;
        decision.current_source = current.string();
        decision.used_forwarded = true;
    }

    if current.is_loopback() && !decision.used_forwarded {
        decision.allowed = true;
        return decision;
    }
    if ip_in_ranges(&current, entries(&policy.blocked_sources)) {
        decision.blocked = true;
        return decision;
    }
    if !policy.enabled {
        decision.allowed = true;
        return decision;
    }
    decision.allowed = ip_in_ranges(&current, entries(&policy.allowed_sources));
    decision
}

/// `parseRemoteIP` (panel_access.go:214-225): trim, split `host:port`, strip brackets, parse, unmap.
///
/// `net.SplitHostPort` failing is *not* a rejection — `10.0.0.9` has no port and still parses, which is
/// why Go ignores that error and only falls through to bracket trimming.
pub fn parse_remote_ip(value: &str) -> Option<Addr> {
    let mut value = value.trim();
    if let Some((host, _)) = net_split_host_port(value) {
        value = host;
    }
    value = value.strip_suffix(']').unwrap_or(value);
    value = value.strip_prefix('[').unwrap_or(value);
    gonetip::parse_addr(value).ok().map(|addr| addr.unmap())
}

/// `resolveForwardedIP` (panel_access.go:227-249): walk `X-Forwarded-For` right-to-left while the
/// current address is still trusted.
///
/// `None` is Go's `found == false`, and it happens in two distinct ways that the caller must not
/// conflate: no usable entry at all (keep the direct peer), versus an entry that parsed but was not
/// trusted (stop, and use whatever was reached last — Go returns it with `found = true`).
///
/// Note the loop condition: it re-tests `ip_in_ranges(current, trusted)` *after* each hop, and `i` walks
/// from the **right**, so the answer is the first entry that is not trusted, counted from the right.
/// `panel_access.csv` pins both directions of that: from a trusted `10.0.0.9`,
///
/// * `1.2.3.4, 10.0.0.1` → `1.2.3.4` (the rightmost entry is trusted, so the walk continues left), and
/// * `10.0.0.1, 10.0.0.2, 203.0.113.9` → `203.0.113.9` (the rightmost entry is *not* trusted, so the walk
///   stops on the very first hop and the leftmost entry is never examined).
///
/// An entry that does not parse is skipped with `continue` — the walk does not stop, it just does not
/// count as a hop. No row of `panel_access.csv` exercises that branch (`bogus, 1.2.3.4` stops one entry
/// earlier), so it is pinned by the unit tests at the bottom of this file instead.
pub fn resolve_forwarded_ip(
    direct: &Addr,
    trusted: &[String],
    headers: &ForwardedClientHeaders,
) -> Option<Addr> {
    let parts: Vec<&str> = headers.forwarded_for.split(',').collect();
    let mut current = direct.clone();
    let mut found = false;
    let mut i = parts.len();
    while i > 0 && ip_in_ranges(&current, trusted) {
        i -= 1;
        let Some(addr) = parse_remote_ip(parts[i].trim()) else {
            continue;
        };
        current = addr;
        found = true;
    }
    if found { Some(current) } else { None }
}

/// `ResolveForwardedIPWithPolicy` (panel_access.go:262-283), the helper `clientIP()` uses.
///
/// `None` covers Go's `("", false)` in all four of its branches: no trusted proxies configured, an
/// unparseable peer, a peer that is not on the list, and a chain that yielded nothing.
pub fn resolve_forwarded_ip_for_request(
    direct: &str,
    policy: &PanelAccessPolicy,
    headers: &ForwardedClientHeaders,
) -> Option<String> {
    if entries(&policy.trusted_proxies).is_empty() {
        return None;
    }
    let direct_addr = parse_remote_ip(direct)?;
    if !ip_in_ranges(&direct_addr, entries(&policy.trusted_proxies)) {
        return None;
    }
    resolve_forwarded_ip(&direct_addr, entries(&policy.trusted_proxies), headers).map(|a| a.string())
}

/// `ipInRanges` (panel_access.go:285-301): does this address hit any entry, CIDR or literal?
///
/// Entries are read **raw** — a policy that never went through [`normalize_panel_access_policy`] is
/// still judged, and a malformed entry is simply skipped rather than treated as a match. The address is
/// unmapped once up front, which is what makes a `::ffff:`-form peer match an IPv4 allowlist entry.
pub fn ip_in_ranges(addr: &Addr, ranges: &[String]) -> bool {
    let addr = addr.unmap();
    for raw in ranges {
        if raw.contains('/') {
            if let Ok(prefix) = gonetip::parse_prefix(raw)
                && prefix.contains(&addr)
            {
                return true;
            }
            continue;
        }
        if let Ok(candidate) = gonetip::parse_addr(raw)
            && candidate.unmap() == addr
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A policy list as the Go literal writes it: an absent entry is `nil`, not an empty slice, so the
    /// `None` arm of [`entries`] is exercised here too.
    fn list(values: &[&str]) -> Option<Vec<String>> {
        (!values.is_empty()).then(|| values.iter().map(|s| s.to_string()).collect())
    }

    fn policy(enabled: bool, allowed: &[&str], trusted: &[&str], blocked: &[&str]) -> PanelAccessPolicy {
        PanelAccessPolicy {
            enabled,
            allowed_sources: list(allowed),
            trusted_proxies: list(trusted),
            blocked_sources: list(blocked),
        }
    }

    fn xff(value: &str) -> ForwardedClientHeaders {
        ForwardedClientHeaders { forwarded_for: value.to_string(), ..Default::default() }
    }

    /// A ban must not silently depend on the allowlist switch, or turning the panel allowlist off would
    /// disarm every ban an operator had written.
    #[test]
    fn a_blocklist_entry_works_with_the_policy_disabled() {
        let p = policy(false, &[], &[], &["1.2.3.4"]);
        let hit = evaluate_panel_access(&p, "1.2.3.4:80", &xff(""));
        assert!(hit.blocked && !hit.allowed, "命中封禁却放行了：{hit:?}");
        // The same policy still admits an unlisted neighbour, which is what proves the refusal came from
        // the blocklist and not from a hidden "disabled means deny" fallback.
        let miss = evaluate_panel_access(&p, "1.2.3.5:80", &xff(""));
        assert!(miss.allowed && !miss.blocked, "未命中封禁却被拒：{miss:?}");
    }

    /// The emergency-recovery path: a directly connected loopback peer outranks the blocklist.
    #[test]
    fn a_direct_loopback_peer_bypasses_its_own_blocklist() {
        let p = policy(true, &["10.0.0.1"], &[], &["127.0.0.1"]);
        let d = evaluate_panel_access(&p, "127.0.0.1:443", &xff(""));
        assert!(d.allowed && !d.blocked && !d.used_forwarded, "环回应急通道失效：{d:?}");
        assert_eq!(d.direct_source, d.current_source);
    }

    /// …but only when the loopback address was *observed on the socket*. A local reverse proxy that
    /// forwards `X-Forwarded-For: 127.0.0.1` must not be able to hand that escape to a remote client.
    #[test]
    fn a_loopback_reached_through_the_forwarded_chain_loses_the_escape() {
        let p = policy(true, &["10.0.0.1"], &["127.0.0.1"], &[]);
        let d = evaluate_panel_access(&p, "127.0.0.1:443", &xff("127.0.0.1"));
        assert!(d.used_forwarded, "对端受信时应当回溯 XFF：{d:?}");
        assert!(!d.allowed, "转发得到的环回被当作直连环回放行了：{d:?}");

        // With the same policy and no header, the peer really is local.
        let direct = evaluate_panel_access(&p, "127.0.0.1:443", &xff(""));
        assert!(direct.allowed && !direct.used_forwarded, "{direct:?}");
    }

    /// `X-Real-IP` and `CF-Connecting-IP` carry no chain, so believing them lets the client pick its own
    /// source address — which would defeat the allowlist, the IP rate limiter and the audit trail.
    #[test]
    fn headers_without_a_chain_are_never_believed() {
        let forged = ForwardedClientHeaders {
            forwarded_for: String::new(),
            real_ip: "1.2.3.4".to_string(),
            cf_connecting_ip: "1.2.3.4".to_string(),
        };

        // No trusted proxy: nothing is believed at all.
        let p = policy(true, &["1.2.3.4"], &[], &[]);
        let d = evaluate_panel_access(&p, "10.0.0.9:443", &forged);
        assert!(!d.allowed && !d.used_forwarded && d.current_source == "10.0.0.9", "{d:?}");
        assert_eq!(
            None,
            resolve_forwarded_ip_for_request("10.0.0.9:443", &p, &forged),
            "没有可信代理时不应给出转发地址"
        );

        // Trusted proxy, still no X-Forwarded-For: the answer is the proxy itself, not the forged header.
        let p = policy(true, &["1.2.3.4"], &["10.0.0.0/8"], &[]);
        let d = evaluate_panel_access(&p, "10.0.0.9:443", &forged);
        assert!(!d.allowed && !d.used_forwarded && d.current_source == "10.0.0.9", "{d:?}");
        assert_eq!(None, resolve_forwarded_ip_for_request("10.0.0.9:443", &p, &forged));
    }

    /// An entry that does not parse is skipped rather than ending the walk — the branch no fixture row
    /// reaches, so it is held here.
    #[test]
    fn an_unparseable_entry_is_skipped_not_fatal() {
        let p = policy(true, &["10.0.0.1"], &["10.0.0.0/8"], &[]);
        // Rightmost is garbage: the walk moves left, finds the trusted 10.0.0.1, then runs out of entries.
        let d = evaluate_panel_access(&p, "10.0.0.9:443", &xff("10.0.0.1, bogus"));
        assert!(d.used_forwarded && d.allowed && d.current_source == "10.0.0.1", "{d:?}");
        // Garbage everywhere: no hop is taken, so the direct peer stands and `found` stays false.
        let d = evaluate_panel_access(&p, "10.0.0.9:443", &xff(",,bogus"));
        assert!(!d.used_forwarded && d.current_source == "10.0.0.9" && !d.allowed, "{d:?}");
    }

    /// A peer that does not parse is a refusal with an *empty* decision, not a crash and not a default
    /// allow — `panel_access.csv` records `direct = current = ""` for exactly that.
    #[test]
    fn an_unparseable_peer_yields_the_empty_decision() {
        let p = policy(false, &[], &[], &[]);
        for remote in ["not-an-ip:80", "", "10.0.0.1"] {
            let d = evaluate_panel_access(&p, remote, &xff("1.2.3.4"));
            // `10.0.0.1` has no port, which Go's parseRemoteIP still accepts; the two bad ones do not.
            let parsed = remote == "10.0.0.1";
            assert_eq!(parsed, !d.direct_source.is_empty(), "{remote:?} → {d:?}");
            if !parsed {
                assert!(!d.allowed && !d.blocked && !d.used_forwarded, "{remote:?} → {d:?}");
            }
        }
    }

    /// The bracket fallback and the unmap inside `parseRemoteIP` are **not reachable from the corpus**:
    /// `net.SplitHostPort` removes brackets itself when it succeeds, and every peer in
    /// `panel_access.csv` either splits cleanly (so there is nothing left to trim) or fails to split
    /// *without* brackets (`10.0.0.9`, `::ffff:10.0.0.9:1`, `not-an-ip`). A bracketed address with no
    /// port is the only shape that walks those two lines, and upstream keeps them because a
    /// hand-written `RemoteAddr` can look exactly like that.
    #[test]
    fn a_bracketed_peer_without_a_port_still_parses() {
        let plain = parse_remote_ip("[::1]").expect("bracket fallback");
        assert_eq!(plain.string(), "::1");
        // `[fe80::1%eth0]:80` reaches the same code through SplitHostPort, which is why the corpus row
        // for it reads `fe80::1%eth0` — the zone survives here even though a *source list* refuses it.
        let zoned = parse_remote_ip("[fe80::1%eth0]").expect("bracket fallback with a zone");
        assert_eq!(zoned.string(), "fe80::1%eth0");
        // Unmap is the other half: `netip` prints an IPv4-mapped address in `::ffff:` form, and the
        // policy is written in dotted quads, so the peer has to arrive unmapped.
        let mapped = parse_remote_ip("[::ffff:10.0.0.9]").expect("mapped peer");
        assert_eq!(mapped.string(), "10.0.0.9");
        assert_ne!(mapped, plain, "sanity: two different addresses");
    }

    /// Normalisation is what makes `Enabled` usable at all: an allowlist that parses to nothing is a
    /// lockout, so Go refuses it, and the port has to refuse it the same way.
    #[test]
    fn enabling_an_empty_allowlist_is_refused() {
        assert!(
            normalize_panel_access_policy(&policy(true, &[], &[], &[])).is_err(),
            "空白名单不得通过校验"
        );
        // blanks and whitespace do not count as entries
        assert!(normalize_panel_access_policy(&policy(true, &["  ", ""], &[], &[])).is_err());
        // with the switch off, an empty list is a legitimate "allow everything" configuration
        let ok = normalize_panel_access_policy(&policy(false, &["  "], &[], &[]));
        assert!(ok.is_ok(), "{ok:?}");
        // …and one entry that is *only* blank-after-trim still collides with the blocklist
        let clash = normalize_panel_access_policy(&policy(true, &["10.0.0.7/8"], &[], &["10.0.0.0/8"]));
        let err = clash.err().unwrap_or_default();
        assert!(
            err.contains("appears in both allowed and blocked sources") && err.contains("10.0.0.0/8"),
            "重叠检测报错了错误的条目：{err}"
        );
    }
}
