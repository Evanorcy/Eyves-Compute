// SPDX-License-Identifier: Apache-2.0
//
// Ports Go 1.26.11 `path/filepath` (unix volume rules only) for the EyvesCloud Rust port.
// See NOTICE for provenance and licensing.

//! `path/filepath`, the handful of functions the config layer actually uses.
//!
//! **Why this is a port and not `std::path`.** `internal/config/ssl_paths.go` makes a security
//! decision out of these functions — `ResolveSSLPath` allows a certificate path only if
//! [`is_path_under`] says it sits inside one of three directories — and Rust's `std::path` differs
//! from Go's `filepath` on exactly the inputs that matter:
//!
//! * `Path::new("/a/../b")` does not resolve `..`; `filepath.Clean` does, and yields `/b`.
//! * `std::path::Component::ParentDir` treats a *literal* `..` component as "go up" during
//!   iteration, while `Components` also keeps `.` out of the way — the two disagree on `/..`,
//!   which `Clean` resolves to `/` and an iteration-based check would report as "outside the root".
//! * Go's `filepath.Rel` returns an error when the two paths disagree about being rooted; there is
//!   no `std` equivalent at all.
//!
//! Because the decision is "may this file be read as a certificate", a divergence is a security
//! bug, not a formatting one. So the algorithm is ported and every row of
//! `tests/filepath.csv` — recorded from the real `path/filepath` by
//! `refbackend/internal/rs04oracle` — is replayed against it.
//!
//! Windows volumes are out of scope: the panel runs on Linux, the port targets `volumeNameLen == 0`,
//! and a `\` is an ordinary filename character (`Clean("a\\b") == "a\\b"`, one fixture row says so).
//!
//! # Facts the corpus pinned
//!
//! * `Clean("") == "."`, `Clean("/") == "/"`, `Clean("/..") == "/"` — a rooted path cannot go above
//!   its root, which is precisely the property `isPathUnder` depends on.
//! * `Clean` collapses duplicate separators and trailing separators (`/a//b/ -> /a/b`), and drops
//!   `.` segments, but never touches a segment that merely *looks* like one (`...`, `..1`, `%2e%2e`).
//! * `Join` is `Clean(parts.join("/"))` **after** dropping empty parts, so `Join("/a/", "/b") == /a/b`
//!   and `Join("", "") == ""` (the empty result is not `.`; `Clean` is not applied to nothing).
//! * `Rel` compares *cleaned* paths, so `Rel("/a", "/a/") == "."`, and it errors — rather than
//!   returning a wrong answer — when one path is rooted and the other is not.
//! * `Ext` stops at the first separator scanning backwards, so `a.b/c` has no extension while
//!   `/a/b/.hidden` reports `.hidden`; `Dir` cuts at the last separator and *then* cleans, so
//!   `Dir("/x/") == "/x"`, `Dir("x") == "."` and `Dir("") == "."`.

/// The separator Go's `filepath.Separator` is on unix.
pub const SEPARATOR: char = '/';

/// `filepath.Clean`: the shortest equivalent path.
///
/// The algorithm is Go's, not a reinterpretation: strip `.` and empty segments, resolve `..` against
/// the segment list, and keep a leading `..` only when the path is relative (a rooted `..` at the top
/// is discarded, because `/..` is `/`).
pub fn clean(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let rooted = path.starts_with(SEPARATOR);
    let mut out: Vec<&str> = Vec::new();
    for part in path.split(SEPARATOR) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            // A rooted path cannot climb past its root; a relative one has to keep the `..`, because
            // dropping it would change what the path points at.
            if let Some(last) = out.last() {
                if *last != ".." {
                    out.pop();
                    continue;
                }
            }
            if !rooted {
                out.push("..");
            }
            continue;
        }
        out.push(part);
    }
    if out.is_empty() {
        return if rooted { "/".to_string() } else { ".".to_string() };
    }
    let joined = out.join("/");
    if rooted { format!("/{joined}") } else { joined }
}

/// `filepath.Base`: the last element of the cleaned path.
///
/// `os.Stat` builds `FileInfo.Name()` the same way (its own `basename` differs only on the input `/`,
/// where `filepath.Base` answers `"/"` and the unexported one answers `""`), so this is what a
/// `ReadableFileStat` answer carries.
pub fn base(path: &str) -> String {
    let cleaned = clean(path);
    let trimmed = if cleaned.ends_with('/') && cleaned.len() > 1 {
        &cleaned[..cleaned.len() - 1]
    } else {
        &cleaned[..]
    };
    match trimmed.rfind('/') {
        Some(i) => trimmed[i + 1..].to_string(),
        None => trimmed.to_string(),
    }
}

/// `filepath.IsAbs`.
pub fn is_abs(path: &str) -> bool {
    path.starts_with(SEPARATOR)
}

/// `filepath.Ext`: the dot and everything after it in the **last segment**, or `""`.
///
/// Two facts make this worth a port instead of `Path::extension`, and both are corpus rows: the scan
/// runs backwards and **stops at the first separator**, so `a.b/c` has no extension while `/a/b/.hidden`
/// has one — `.hidden`. Go's own wording of the second case is "the extension of a dotfile is the
/// dotfile name", and `getDBPath` (`store_db.go:199`) depends on it: `/a/b/.hidden` becomes
/// `/a/b/.db`, which is a different file from the one the operator named.
///
/// The returned slice starts at an ASCII `.`, so it is always a character boundary.
pub fn ext(path: &str) -> &str {
    let bytes = path.as_bytes();
    let mut i = bytes.len();
    while i > 0 {
        match bytes[i - 1] {
            b'/' => return "",
            b'.' => return &path[i - 1..],
            _ => i -= 1,
        }
    }
    ""
}

/// `filepath.Dir`: the path up to and including the last separator, cleaned.
///
/// `loadOrCreateNodeTokenKeyFile` (`nodetoken_crypto.go:109`) calls `os.MkdirAll(filepath.Dir(path),
/// 0700)` on the *key file's* directory, so a wrong `Dir` creates the wrong directory and then writes
/// the key into a tree that was never meant to hold it. Three corpus rows show why the clean happens
/// **after** the cut rather than before: `Dir("/x/") == "/x"`, `Dir("x/../y") == "."` and `Dir("") == "."`
/// — an empty input yields the current directory, not the empty string, which is also why `Join` drops
/// empty elements instead of relying on this.
///
/// `VolumeName` is always empty on unix (see the module documentation), so Go's `len(vol) > 2` UNC
/// special case cannot fire and is not ported.
pub fn dir(path: &str) -> String {
    match path.rfind(SEPARATOR) {
        // `i + 1` sits just past an ASCII separator, so it is a character boundary.
        Some(i) => clean(&path[..i + 1]),
        // No separator at all: Go cuts the whole name off and cleans `""`.
        None => clean(""),
    }
}

/// `filepath.Join`: drop the empty elements, then [`clean`] what is left.
///
/// Returns `""` when every element is empty — Go does, and the difference shows up in
/// `UploadedSSLPaths`, where an empty storage directory must not silently become `"."`.
pub fn join(parts: &[&str]) -> String {
    let kept: Vec<&str> = parts.iter().copied().filter(|p| !p.is_empty()).collect();
    if kept.is_empty() {
        return String::new();
    }
    clean(&kept.join(&SEPARATOR.to_string()))
}

/// `filepath.Abs`, with the working directory passed in instead of read from the process.
///
/// Go's `Abs` calls `os.Getwd`, so the port takes the same value as an argument: the config layer
/// never needs to know what the process's cwd *is*, only that an already-absolute path is returned
/// cleaned and a relative one is resolved against it.
pub fn abs(cwd: &str, path: &str) -> String {
    if is_abs(path) {
        return clean(path);
    }
    join(&[cwd, path])
}

/// `filepath.Rel`: how to get from `base` to `target`, or the error Go's `Rel` returns.
///
/// The rootedness check is the load-bearing part: without it `Rel("a", "/b")` would quietly produce
/// a `..`-prefixed answer that means something else entirely, and `isPathUnder` would read that as a
/// containment proof. The error text is reproduced verbatim because it reaches an API response.
pub fn rel(base: &str, target: &str) -> Result<String, String> {
    let cleaned_base = clean(base);
    let cleaned_target = clean(target);
    if cleaned_base == cleaned_target {
        return Ok(".".to_string());
    }
    // Count the leading separators Go counts, after normalising "." to "".
    let mut b = cleaned_base.as_str();
    if b == "." {
        b = "";
    }
    let mut t = cleaned_target.as_str();
    let base_slashes = leading_separators(b);
    let targ_slashes = leading_separators(t);
    b = &b[base_slashes..];
    t = &t[targ_slashes..];
    if base_slashes != targ_slashes {
        return Err(format!("Rel: can't make {target} relative to {base}"));
    }
    // Strip the longest run of identical leading segments.
    loop {
        let (bhead, btail) = split_first(b);
        let (thead, ttail) = split_first(t);
        if bhead.is_none() || thead.is_none() || bhead != thead {
            break;
        }
        b = btail;
        t = ttail;
    }
    let mut ret = String::new();
    while !b.is_empty() && b != ".." {
        if !ret.is_empty() {
            ret.push('/');
        }
        ret.push_str("..");
        let (_, tail) = split_first(b);
        b = tail;
    }
    if !t.is_empty() {
        if !ret.is_empty() {
            ret.push('/');
        }
        ret.push_str(t);
    }
    Ok(ret)
}

/// The number of leading separators, the way Go's `Rel` counts them before comparing.
fn leading_separators(s: &str) -> usize {
    s.chars().take_while(|c| *c == SEPARATOR).count()
}

/// The first `/`-separated segment and the remainder, mirroring Go's loop in `Rel`.
fn split_first(s: &str) -> (Option<&str>, &str) {
    match s.find(SEPARATOR) {
        Some(i) => (Some(&s[..i]), &s[i + 1..]),
        None => {
            if s.is_empty() {
                (None, s)
            } else {
                (Some(s), "")
            }
        }
    }
}

/// `config.cleanAbsolutePath` (`ssl_paths.go:150-159`): trim-empty check, then `filepath.Abs`.
///
/// Go's `Abs` reads `os.Getwd`; the port takes the working directory as an argument (the same choice
/// `filepath.csv` records, where the fixture stores the pinned cwd in its `b` column) so that the
/// resolver stays testable and a config reload can never race the process's own directory.
///
/// The empty test is `strings.TrimSpace(path) == ""` — `"   "` is empty here, which is what makes
/// `ResolveSSLPath("   ")` fail with `path is empty` rather than resolve to the working directory.
pub fn clean_absolute_path(cwd: &str, path: &str) -> Result<String, String> {
    if path.trim().is_empty() {
        return Err("path is empty".to_string());
    }
    Ok(clean(&abs(cwd, path)))
}

/// `config.isPathUnder` (`ssl_paths.go:161-174`), built on [`clean_absolute_path`] and [`rel`].
///
/// Both arguments go through `cleanAbsolutePath` first, so a **relative** root or path is resolved
/// against `cwd` before the comparison — skipping that step would let `isPathUnder("ssl", ".")`
/// answer with a rootedness error while Go answers `true`. Any failure (empty argument, a `Rel` that
/// cannot compare) is `false`, never a panic: this is the boolean chain whose `false` branch is the
/// refusal to read a certificate.
pub fn is_path_under(cwd: &str, path: &str, root: &str) -> bool {
    let Ok(clean_path) = clean_absolute_path(cwd, path) else {
        return false;
    };
    let Ok(clean_root) = clean_absolute_path(cwd, root) else {
        return false;
    };
    match rel(&clean_root, &clean_path) {
        Ok(rel) => rel == "." || (rel != ".." && !rel.starts_with("../")),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Go doc examples, written as assertions rather than trusted: every one of them is also a
    /// row of `tests/filepath.csv`, and this is the place where a reader can see the rule in words.
    #[test]
    fn clean_rules_are_the_documented_ones() {
        assert_eq!(clean("a"), "a");
        assert_eq!(clean("./a"), "a");
        assert_eq!(clean("a/./b"), "a/b");
        assert_eq!(clean("a/./../b/c"), "b/c");
        assert_eq!(clean("/a/b/c"), "/a/b/c");
        assert_eq!(clean("../../b/c"), "../../b/c");
    }

    #[test]
    fn clean_cannot_escalate_a_rooted_path() {
        // The property ResolveSSLPath's refusal depends on.
        assert_eq!(clean("/.."), "/");
        assert_eq!(clean("/../a"), "/a");
        assert_eq!(clean("/etc/ssl/../../etc/passwd"), "/etc/passwd");
        // ...but only for real `..` segments: a name that looks similar is left alone.
        assert_eq!(clean("/..."), "/...");
        assert_eq!(clean("/%2e%2e"), "/%2e%2e");
        assert_eq!(clean("/..1"), "/..1");
    }

    /// `Ext` and `Dir` are the two cuts `getDBPath` and the node-token key file make, so the rules are
    /// stated here rather than only replayed from the corpus: the extension belongs to the last segment
    /// and the directory keeps its trailing separator run until `clean` removes it.
    #[test]
    fn ext_and_dir_cut_at_the_last_segment() {
        assert_eq!(ext("a.txt"), ".txt");
        assert_eq!(ext(".txt"), ".txt");
        assert_eq!(ext("a."), ".");
        assert_eq!(ext("a.b/c"), "");
        assert_eq!(ext("/a/b/.hidden"), ".hidden");
        assert_eq!(ext("/a/b/c.json.gz"), ".gz");
        assert_eq!(ext(""), "");
        assert_eq!(ext("/"), "");
        // `Dir` cleans after cutting, which is how `/x/` and `x/../y` end up where they do.
        assert_eq!(dir("/a/b/c"), "/a/b");
        assert_eq!(dir("/x/"), "/x");
        assert_eq!(dir("x/../y"), ".");
        assert_eq!(dir("x"), ".");
        assert_eq!(dir(""), ".");
        assert_eq!(dir("/"), "/");
        assert_eq!(dir("//a//b///c"), "/a/b");
    }

    #[test]
    fn join_drops_empty_parts_and_cleans() {
        assert_eq!(join(&["a", "b", "c"]), "a/b/c");
        assert_eq!(join(&["/a/", "/b"]), "/a/b");
        assert_eq!(join(&["", ""]), "");
        assert_eq!(join(&["/", "/"]), "/");
        assert_eq!(join(&["a", "..", "b"]), "b");
    }

    #[test]
    fn rel_errors_like_go() {
        assert_eq!(rel("/a", "/a/b").unwrap_or_else(|e| panic!("{e}")), "b");
        assert_eq!(rel("/a/b", "/a").unwrap_or_else(|e| panic!("{e}")), "..");
        assert_eq!(rel("/a", "/a/").unwrap_or_else(|e| panic!("{e}")), ".");
        assert_eq!(
            rel("a", "/b"),
            Err("Rel: can't make /b relative to a".to_string()),
            "a rootedness mismatch is an error, not a wrong answer"
        );
        assert_eq!(
            rel("/a", ""),
            Err("Rel: can't make  relative to /a".to_string())
        );
    }

    #[test]
    fn path_under_is_the_containment_go_computes() {
        let cwd = "/srv/eyves";
        assert!(is_path_under(cwd, "/data/ssl", "/data"));
        assert!(is_path_under(cwd, "/data/ssl", "/data/ssl"), "a root is under itself");
        assert!(!is_path_under(cwd, "/data/ssl/../etc", "/data/ssl"));
        assert!(!is_path_under(cwd, "/etc/passwd", "/data/ssl"));
        // Relative arguments are resolved against the working directory, like Go's cleanAbsolutePath.
        assert!(is_path_under(cwd, "ssl", cwd), "cwd/ssl is under cwd");
        assert!(!is_path_under(cwd, "../etc/passwd", cwd));
        // An empty or blank argument refuses, and so does a path that Escapes its root.
        assert!(!is_path_under(cwd, "   ", "/data"));
        assert!(!is_path_under(cwd, "/data", ""));
    }
}
