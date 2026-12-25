// SPDX-License-Identifier: Apache-2.0
//
// RS-08a: the path-remainder helpers of EyvesCloud v3.6.37+db49fdb `backend/internal/api`, ported from
// `ipam.go:736-749` (`ipamSubPath`), `network.go:144-157` (`parseNetworkIDPath`) and `:159-165`
// (`networkIDFromPath`), `nodes.go:2957-2968` (`splitNodeSubPath`), `apikey.go:93-97`
// (`apiKeyIDFromPath`), `admins.go:111-115` (`adminPathRest`) and `:117-119` (`adminIDFromPath`),
// `subuser_apikey.go:91-94` (`subUserAPIKeyIDFromPath`) (Apache-2.0, The Eyves Authors). See NOTICE.

//! The question every subtree handler asks first: `r.URL.Path` matched a prefix pattern, so which bytes
//! are the resource id and which are the sub-action?
//!
//! Eight functions, because `admins.go` needs two of them and `network.go` needs both a three-valued and a
//! one-valued form. Each is replayed row-for-row by `tests/subpath.csv` against the real unexported Go
//! (`tests/http_contract.rs::subpath_helpers_match_go`). None of them validates anything: they are string
//! surgery, and what they hand back is exactly what a handler then looks up.
//!
//! # Why the arguments are bytes
//!
//! Go's helpers take `string`, which in Go is a byte sequence with no encoding guarantee. 92 of the 1,725
//! corpus paths are not valid UTF-8, and **72 of the answers are not either** — the id extracted from
//! `/api/admins/\xff\xfe` *is* `\xff\xfe`, and the handler carries it on into a map lookup. A `&str` API
//! could not represent those rows at all, so every function here takes `&[u8]` and returns slices borrowed
//! from it. Borrowing is not a convenience: it is the assertion, checkable by the compiler, that these
//! helpers never synthesise a byte. The replay measures the same property from the other side, as the
//! `not_a_subslice` counter that must stay 0.
//!
//! # What these helpers see, and what they must not do again
//!
//! The input is Go's `r.URL.Path`, which [`eyves_core::gourl`] has already percent-decoded —
//! `RawUrl::path` is that field, and `RawUrl::raw_path` the sibling that records whether it differs from the
//! escaped spelling. So a client sending `/api/nodes/x%2fheartbeat` reaches [`split_node_sub_path`] as
//! `/api/nodes/x/heartbeat` and yields `("x", "heartbeat")`. Two consequences, both measured rather than
//! assumed:
//!
//! * Decoding **again** here would be a double-decode. Nothing in this module touches `%`: the corpus
//!   answers `/api/ip-groups/x%zz` with `x%zz`, not with an error, and the replay would notice a port that
//!   said otherwise.
//! * `net/http`'s `ServeMux` selects its pattern from `EscapedPath()`, not `Path` — pinned by RS-07b
//!   ([`crate::routes`]) and by [`eyves_core::gourl::RawUrl::escaped_path`]. A path can therefore be
//!   *routed* under one spelling and *parsed* under another. `tests/adapter_target.csv` records that split
//!   (RS-07c); this module only ever receives the decoded side.
//!
//! # What is *not* ported, and what it would cost to pretend otherwise
//!
//! * **The dispatch trees.** What a handler does with `(id, action)` — 47 inline `switch`/`HasPrefix`
//!   shapes across `nodes.go`, `ipam.go`, `network.go` — is RS-08b. Pinning the parser without the dispatch
//!   is deliberate: the parser is total, the dispatch is not.
//! * **Any id validation.** [`api_key_id_from_path`]("/api/api-keys/api/v1/api-keys/x") answers
//!   `api/v1/api-keys/x` — `apikey.go:94-95` trims `/api/api-keys/` and *then* `/api/v1/api-keys/`, so the
//!   second call can only fire on what the first left behind, and here it leaves the whole nested prefix
//!   intact. 534 corpus answers contain a `/`, and 4 rows are the converse, where **both** aliases fit in
//!   one path and both trims fire: `/api/api-keys//api/v1/api-keys/x` answers the id `x`. A port that
//!   "fixed" any of this by taking the first segment would change which key a request looks up, which is a
//!   behaviour change wearing a security costume.
//! * **The failover flag's travel.** [`parse_network_id_path`] computes it and [`network_id_from_path`]
//!   discards it (`network.go:160` binds it to `_`), so `GET /api/isos/x/failover` answers `x` — the
//!   parent's id, for a resource kind that has no failover concept at all. 12 corpus rows show the strip, 8
//!   of them under `/api/regions/` and `/api/isos/`. Being faithful means reproducing the collapse, not
//!   preventing it; whether a handler then finds an ISO called `x` is RS-08b's question.
//!
//! Two guards in the upstream source are **unreachable**, and the corpus rather than a reading of the code
//! is what proves it: `nodes.go:2960`'s `len(parts) == 0` cannot fire because `strings.SplitN` always
//! returns at least one element, and `nodes.go:100`'s `nodeID == ""` cannot fire because
//! [`split_node_sub_path`] answers `Some` only for a non-empty first segment (`node_ok_with_empty_id == 0`).
//! They are left out of the port for that reason, which is the one place this module is not a transcription.

/// The prefix [`split_node_sub_path`] removes (`nodes.go:2958`).
///
/// `/api/v1/nodes/` is **not** among them: unlike [`api_key_id_from_path`] and [`admin_path_rest`], this
/// helper takes a single prefix and has no versioned alias, which is what the route table says too —
/// `tests/route_table.csv` registers `/api/nodes/` (`server.go:335`) and no `/api/v1/nodes` anything.
pub const NODE_PREFIX: &[u8] = b"/api/nodes/";

/// The two prefixes [`api_key_id_from_path`] strips, in the order it strips them (`apikey.go:94-95`).
/// Both are registered: `tests/route_table.csv` carries `/api/api-keys/` and `/api/v1/api-keys/`.
pub const API_KEY_PREFIXES: &[&[u8]] = &[b"/api/api-keys/", b"/api/v1/api-keys/"];

/// The two prefixes [`admin_path_rest`] strips, in order (`admins.go:112-113`); both are registered too.
pub const ADMIN_PREFIXES: &[&[u8]] = &[b"/api/v1/admins/", b"/api/admins/"];

/// The single prefix [`sub_user_api_key_id_from_path`] strips (`subuser_apikey.go:92`). The sub-user
/// surface has no `/api/v1/` alias, which is why this helper is one line long where its two siblings are two.
pub const SUB_USER_API_KEY_PREFIX: &[u8] = b"/api/sub-user/api-keys/";

/// The sub-action [`parse_network_id_path`] recognises (`network.go:153`).
pub const FAILOVER_SUFFIX: &[u8] = b"/failover";

/// The three prefixes `ipamSubPath` is called with upstream — `vpcs.go:1590`, `ipam.go:802`,
/// `ipam.go:1227`. The function takes its prefix as an argument, so this list records the call sites rather
/// than feeding [`ipam_sub_path`].
pub const IPAM_PREFIXES: &[&[u8]] = &[b"/api/vpcs/", b"/api/ipam/segments/", b"/api/ipam/groups/"];

/// The prefix [`parse_network_id_path`] and [`network_id_from_path`] are called with at `network.go:132`
/// and `network.go:98`/`:598` respectively; the latter two are `/api/regions/` and `/api/isos/`.
pub const IP_GROUPS_PREFIX: &[u8] = b"/api/ip-groups/";

/// `ipamSubPath` (`ipam.go:736-749`).
///
/// Returns the empty pair when `path` does not carry `prefix` (`:737-739`) and again when nothing is left
/// after the prefix and the slashes (`:741-743`). Otherwise the remainder is split **once** (`:744`), so the
/// second value is a sub-path rather than an action token — 81 corpus rows have a `/` inside it.
pub fn ipam_sub_path<'a>(path: &'a [u8], prefix: &[u8]) -> (&'a [u8], &'a [u8]) {
    if !path.starts_with(prefix) {
        return (&[], &[]);
    }
    let rest = trim_slashes(&path[prefix.len()..]);
    if rest.is_empty() {
        return (&[], &[]);
    }
    match rest.iter().position(|byte| *byte == b'/') {
        None => (rest, &[]),
        Some(at) => (&rest[..at], &rest[at + 1..]),
    }
}

/// `parseNetworkIDPath` (`network.go:144-157`).
///
/// `None` is Go's `ok == false`: the prefix is missing, or the remainder is empty after trimming. The
/// trailing `/failover` is stripped from the *id* (`:153-155`), so `x/failover` yields `("x", true)` while
/// `x//failover` yields `("x/", true)` and a bare `failover` yields `("failover", false)` — the suffix test
/// runs after the trim, and so needs a slash of its own.
pub fn parse_network_id_path<'a>(path: &'a [u8], prefix: &[u8]) -> Option<(&'a [u8], bool)> {
    if !path.starts_with(prefix) {
        return None;
    }
    let rest = trim_slashes(&path[prefix.len()..]);
    if rest.is_empty() {
        return None;
    }
    if rest.ends_with(FAILOVER_SUFFIX) {
        return Some((&rest[..rest.len() - FAILOVER_SUFFIX.len()], true));
    }
    Some((rest, false))
}

/// `networkIDFromPath` (`network.go:159-165`): [`parse_network_id_path`] with the failover flag dropped.
pub fn network_id_from_path<'a>(path: &'a [u8], prefix: &[u8]) -> &'a [u8] {
    match parse_network_id_path(path, prefix) {
        Some((id, _failover)) => id,
        None => &[],
    }
}

/// `splitNodeSubPath` (`nodes.go:2957-2968`).
///
/// `TrimPrefix` then `SplitN(trimmed, "/", 2)`, with **no `HasPrefix` guard** — the only one of these
/// helpers without one. A path outside the sub-tree parses anyway: `x/heartbeat` yields
/// `("x", "heartbeat")`, and 48 corpus rows are exactly that. Through `HandleNodeSubRoutes` (`nodes.go:99`)
/// it is unreachable, because `r.URL.Path` always begins with `/` and a leading slash that is not the prefix
/// leaves an empty first segment; through `agent_gateway.go:32`, which builds its own mux on a second
/// listener, it is not.
pub fn split_node_sub_path<'a>(path: &'a [u8]) -> Option<(&'a [u8], &'a [u8])> {
    let trimmed = after_prefix(path, NODE_PREFIX);
    let (id, rest) = match trimmed.iter().position(|byte| *byte == b'/') {
        Some(at) => (&trimmed[..at], &trimmed[at + 1..]),
        None => (trimmed, &[] as &[u8]),
    };
    (!id.is_empty()).then_some((id, rest))
}

/// `apiKeyIDFromPath` (`apikey.go:93-97`): two `TrimPrefix` calls in sequence, then `strings.Trim("/").`
///
/// Only one of the two trims can ever fire, and what the first leaves the second sees as an ordinary
/// character run — see the module docs for the nested-prefix row that makes this load-bearing.
pub fn api_key_id_from_path<'a>(path: &'a [u8]) -> &'a [u8] {
    let once = after_prefix(path, API_KEY_PREFIXES[0]);
    trim_slashes(&after_prefix(once, API_KEY_PREFIXES[1]))
}

/// `adminPathRest` (`admins.go:111-115`): the same double-`TrimPrefix`-then-Trim shape as
/// [`api_key_id_from_path`], over [`ADMIN_PREFIXES`].
pub fn admin_path_rest<'a>(path: &'a [u8]) -> &'a [u8] {
    let once = after_prefix(path, ADMIN_PREFIXES[0]);
    trim_slashes(&after_prefix(once, ADMIN_PREFIXES[1]))
}

/// `adminIDFromPath` (`admins.go:117-119`): `strings.Split(adminPathRest(path), "/")[0]`.
///
/// Everything after the first slash is dropped without being reported anywhere, so an action can exist in
/// the path and then not. Unlike [`split_node_sub_path`] there is no `ok` here: an empty id is a legal
/// answer, and the dispatcher decides what it means.
pub fn admin_id_from_path<'a>(path: &'a [u8]) -> &'a [u8] {
    let rest = admin_path_rest(path);
    match rest.iter().position(|byte| *byte == b'/') {
        Some(at) => &rest[..at],
        None => rest,
    }
}

/// `subUserAPIKeyIDFromPath` (`subuser_apikey.go:91-94`): one `TrimPrefix`, then `strings.Trim("/")`.
pub fn sub_user_api_key_id_from_path<'a>(path: &'a [u8]) -> &'a [u8] {
    trim_slashes(&after_prefix(path, SUB_USER_API_KEY_PREFIX))
}

/// `strings.Trim(s, "/")` for bytes: strip leading and trailing `/`, keep everything between them intact.
fn trim_slashes(bytes: &[u8]) -> &[u8] {
    let start = bytes.iter().position(|byte| *byte != b'/').unwrap_or(bytes.len());
    let end = bytes.iter().rposition(|byte| *byte != b'/').map_or(start, |last| last + 1);
    &bytes[start..end]
}

/// `strings.TrimPrefix` for bytes: drop `prefix` when `path` starts with it, and change nothing otherwise.
fn after_prefix<'a>(path: &'a [u8], prefix: &[u8]) -> &'a [u8] {
    if path.starts_with(prefix) {
        &path[prefix.len()..]
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Corpus rows behind each literal, so the shape is visible without opening `tests/subpath.csv`.
    #[test]
    fn a_prefix_that_is_not_there_is_a_miss_rather_than_a_partial_match() {
        // The guard arm: all 198 `ipamSubPathMiss` rows answer the empty pair.
        assert_eq!(ipam_sub_path(b"/api/vpcs/x/bind", b"/api/ipam/groups/"), (&b""[..], &b""[..]));
        // `/api/v1/` is a *different* prefix, so the single-prefix helpers do not accept it.
        assert_eq!(split_node_sub_path(b"/api/v1/nodes/x"), None);
        assert_eq!(network_id_from_path(b"/api/vpcs/x", b"/api/regions/"), b"");
    }

    #[test]
    fn slashes_are_trimmed_after_the_prefix_and_the_split_happens_only_once() {
        assert_eq!(ipam_sub_path(b"/api/vpcs//x/y", b"/api/vpcs/"), (&b"x"[..], &b"y"[..]));
        assert_eq!(ipam_sub_path(b"/api/vpcs/P///a", b"/api/vpcs/"), (&b"P"[..], &b"//a"[..]));
        assert_eq!(api_key_id_from_path(b"/api/api-keys/x//"), b"x");
        assert_eq!(admin_path_rest(b"/api/admins///"), b"");
    }

    #[test]
    fn failover_needs_its_own_slash_and_a_bare_token_stays_an_id() {
        assert_eq!(parse_network_id_path(b"/api/ip-groups/x/failover", IP_GROUPS_PREFIX),
            Some((&b"x"[..], true)));
        assert_eq!(parse_network_id_path(b"/api/ip-groups/failover", IP_GROUPS_PREFIX),
            Some((&b"failover"[..], false)));
        assert_eq!(parse_network_id_path(b"/api/ip-groups/x/Failover", IP_GROUPS_PREFIX),
            Some((&b"x/Failover"[..], false)));
        // The one-valued sibling keeps the id and loses the flag, which is the RS-08b hazard.
        assert_eq!(network_id_from_path(b"/api/isos/x/failover", b"/api/isos/"), b"x");
    }

    #[test]
    fn an_empty_first_segment_is_the_only_way_for_the_node_split_to_fail() {
        assert_eq!(split_node_sub_path(b"/x/y"), None);
        assert_eq!(split_node_sub_path(b"/"), None);
        assert_eq!(split_node_sub_path(b""), None);
        assert_eq!(split_node_sub_path(b"x/heartbeat"), Some((&b"x"[..], &b"heartbeat"[..])));
        assert_eq!(split_node_sub_path(b"P//"), Some((&b"P"[..], &b"/"[..])));
    }
}
