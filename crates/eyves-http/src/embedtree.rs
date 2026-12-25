// SPDX-License-Identifier: Apache-2.0
//
// RS-07e: `//go:embed` pattern resolution, ported from the Go toolchain.
//
// Provenance: EyvesCloud v3.6.37+db49fdb `backend/internal/server/embed.go:9` (`//go:embed web/**`), resolved
// at build time by `cmd/go/internal/load/pkg.go:2122-2283` (`resolveEmbed`) over
// `cmd/go/internal/fsys/glob.go` (`Glob`, `glob`, `cleanGlobPath`, `hasMeta` - a copy of
// `path/filepath`'s, *not* `io/fs/glob.go`, and the two differ in the way this file can see),
// `io/fs.ValidPath` and `path/match.go` (`Match`, `matchChunk`, `scanChunk`, `getEsc`)
// (Apache-2.0, The Go Authors). See NOTICE.
//
// Two arms of the resolver are not ported, and `embed_select.csv` carries no row that needs them:
//   * the `go.mod` arm of the ancestor walk (`pkg.go:2173-2175`, "in different module") - a Rust build
//     has no module boundary to stop at;
//   * `isBadEmbedName` (`pkg.go:2292-2305`), which is `module.CheckFilePath` plus the four VCS
//     directory names. Inside a recursion the `.`/`_` rule below already hides `.git`, so only a
//     *direct* hit differs: Go refuses `web/.git` and `web/a*b` with "invalid name", this port embeds
//     them. Both were measured on 2026-12-25 and dropped from the corpus rather than worked around -
//     a gap stated is a gap, a green row is not.
//
// Single-pattern only, like both real directives (`embed.go:9`, `whmcs.go:18`). A multi-pattern
// directive would concatenate per-pattern lists with the `have`/`pid` cross-pattern dedup
// (`pkg.go:2134,2196`), which nothing pins. Neither does anything pin Go's directive *lexer*, which
// splits an unquoted pattern on spaces: `//go:embed web/a b*.txt` is two patterns, not one.

use std::collections::BTreeMap;

/// What the build-time resolver needs to know about each path: regular file, directory, or something
/// irregular (a symlink, which the corpus stores with its target as the payload).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Dir,
    Symlink,
}

/// One path in the package directory, as `go build` would see it on disk. `payload` is the file body
/// for [`Kind::File`] (only its length matters here) and the link target for [`Kind::Symlink`].
#[derive(Clone, Debug)]
pub struct Entry {
    pub kind: Kind,
    pub path: String,
    pub payload: String,
}

/// Either the sorted list of embedded `(path, size in bytes)`, or the text of the build error *after*
/// the `pattern <p>: ` prefix that [`resolve_embed`] adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Files(Vec<(String, usize)>),
    Error(String),
}

/// `cmd/go`'s `resolveEmbed` for one pattern, with the `//go:embed` error text already wrapped.
pub fn resolve_embed(entries: &[Entry], pattern: &str) -> Outcome {
    match resolve_pattern(&Tree::new(entries), pattern) {
        Ok(files) => Outcome::Files(files),
        Err(message) => Outcome::Error(format!("pattern {pattern}: {message}")),
    }
}

fn resolve_pattern(tree: &Tree, pattern: &str) -> Result<Vec<(String, usize)>, String> {
    // pkg.go:2140-2144. `all:` only changes what the recursion below skips; the pattern that is
    // globbed and validated is the remainder.
    let (glob, all) = pattern.strip_prefix("all:").map_or((pattern, false), |g| (g, true));
    if path_match(glob.as_bytes(), b"").is_err() || !valid_embed_pattern(glob) {
        return Err("invalid pattern syntax".to_string());
    }

    // pkg.go:2147-2150. `Match` has already validated the whole pattern, so `fs.Glob`'s
    // `ErrBadPattern` arm is unreachable in practice; it is propagated rather than assumed away,
    // because C-88 bans a panic on this path and Go's own text is cheap to carry.
    let matches = glob_paths(tree, glob)?;

    let mut list: Vec<String> = Vec::new();
    for rel in matches {
        // pkg.go:2162-2165 turns an lstat failure into the OS error; nothing reachable through `Glob`
        // above can produce one, so this skips rather than inventing an errno Go never returns here.
        let Some(info) = tree.lstat(&rel) else { continue };
        // pkg.go:2170-2185, the ancestor walk that runs before the switch below. Go's other arm there,
        // "in different module", is a `go.mod` question and is not ported (see the header).
        if let Some(problem) = tree.check_parent_dirs(&rel) {
            let what = if matches!(info, Node::Dir) { "directory" } else { "file" };
            return Err(format!("cannot embed {what} {rel}: {problem}"));
        }
        // pkg.go:2191-2268. The order of these arms is the order of Go's `switch`, and it is what
        // makes `bad_dir_vs_file_order` report the link rather than the empty directory beside it.
        match info {
            Node::File { .. } => list.push(rel),
            Node::Symlink { .. } => return Err(format!("cannot embed irregular file {rel}")),
            Node::Dir => {
                let mut count = 0usize;
                let mut walked: Vec<String> = Vec::new();
                walk_into(tree, &rel, all, &mut count, &mut walked);
                if count == 0 {
                    return Err(format!(
                        "cannot embed directory {rel}: contains no embeddable files"
                    ));
                }
                list.extend(walked);
            }
        }
    }

    // pkg.go:2271-2274. An embed of `web/**` over a `web/` holding nothing at all lands here, while
    // `web` alone (the pattern hits the directory itself) lands on the empty-directory error above.
    if list.is_empty() {
        return Err("no matching files found".to_string());
    }
    list.sort();
    Ok(list
        .into_iter()
        .map(|rel| {
            let size = match tree.lstat(&rel) {
                Some(Node::File { payload }) => payload.len(),
                _ => 0,
            };
            (rel, size)
        })
        .collect())
}

/// `pkg.go:2223-2261`, the `fs.WalkDir` callback unrolled into the recursion it describes. `count`
/// only advances for regular files, which is why a directory full of dotfiles is "contains no
/// embeddable files" while a dotfile matched directly by a wildcard is embedded.
///
/// Every entry visited is a child, so Go's `path != file` guard is always true here: the dot rule
/// never applies to the matched directory's own name, only to what is inside it.
fn walk_into(tree: &Tree, dir: &str, all: bool, count: &mut usize, out: &mut Vec<String>) {
    let Some(children) = tree.read_dir(dir) else {
        return;
    };
    for name in children {
        if !all && (name.starts_with('.') || name.starts_with('_')) {
            // `fs.SkipDir` for a directory, `return nil` for a file: both drop the whole entry, and
            // only this branch keeps `bare_dir_skips_dotdir` from embedding `web/.cfg/rc`.
            continue;
        }
        let path = join(dir, &name);
        match tree.lstat(&path) {
            Some(Node::Dir) => walk_into(tree, &path, all, count, out),
            Some(Node::File { .. }) => {
                *count += 1;
                out.push(path);
            }
            // Symlinks inside a matched directory are dropped silently (pkg.go:2252-2254), which is
            // what lets `link_inside_recursion` succeed where `symlink_matched` fails.
            _ => {}
        }
    }
}

/// `fsys/glob.go:18-60`, the copy of `filepath.Glob` that `cmd/go` actually calls. It is *not*
/// `io/fs.Glob`, and the difference is load-bearing: `fsys` tests the non-meta arm with `Lstat`
/// (line 25) where `io/fs` uses `Stat` (line 51), so a symlink named directly is a match that then
/// fails as irregular rather than a pattern that matched nothing.
fn glob_paths(tree: &Tree, pattern: &str) -> Result<Vec<String>, String> {
    if !has_meta(pattern) {
        return if tree.lstat(pattern).is_some() {
            Ok(vec![pattern.to_string()])
        } else {
            Ok(Vec::new())
        };
    }
    let (dir, file) = split(pattern);
    let dir = clean_glob_path(&dir);
    if !has_meta(&dir) {
        return glob_one(tree, &dir, &file);
    }
    let dir = dir + "*";
    if dir == pattern {
        return Err("syntax error in pattern".to_string());
    }
    let mut matches = Vec::new();
    for d in glob_paths(tree, &dir)? {
        matches = glob_append(tree, &d, &file, matches)?;
    }
    Ok(matches)
}

/// `fsys/glob.go:28-52`: every entry of `dir` whose *name* matches `pattern`, joined in `ReadDir`
/// order (lexicographic), and I/O errors on a missing directory swallowed rather than reported.
fn glob_append(
    tree: &Tree,
    dir: &str,
    pattern: &str,
    mut matches: Vec<String>,
) -> Result<Vec<String>, String> {
    let Some(children) = tree.read_dir(dir) else {
        return Ok(matches);
    };
    for name in children {
        if path_match(pattern.as_bytes(), name.as_bytes()).map_err(|_| "syntax error in pattern")? {
            matches.push(join(dir, &name));
        }
    }
    Ok(matches)
}

fn glob_one(tree: &Tree, dir: &str, pattern: &str) -> Result<Vec<String>, String> {
    glob_append(tree, dir, pattern, Vec::new())
}

/// `fsys/glob.go:63-73`. Only ever called with `""` or a directory ending in a separator, which is
/// why dropping the suffix cannot split a rune.
fn clean_glob_path(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    path.strip_suffix('/').unwrap_or(path).to_string()
}

/// `fsys/glob.go:172-178`. Backslash counts as meta here (`filepath`, not `io/fs`), which is what
/// sends `web/a\\b.txt` down the glob route instead of the literal-existence route.
fn has_meta(path: &str) -> bool {
    path.bytes().any(|c| matches!(c, b'*' | b'?' | b'[' | b'\\'))
}

/// `pkg.go:2285-2287`. `io/fs.ValidPath` has no backslash rule (that is `filepath.ValidPath`), which
/// is why `web/a\\b.txt` is a glob rather than a syntax error.
fn valid_embed_pattern(pattern: &str) -> bool {
    pattern != "." && valid_path(pattern)
}

/// `io/fs/path.go:ValidPath`.
fn valid_path(name: &str) -> bool {
    if name == "." {
        return true;
    }
    let mut rest = name;
    loop {
        let i = rest.find('/').unwrap_or(rest.len());
        let elem = &rest[..i];
        if elem.is_empty() || elem == "." || elem == ".." {
            return false;
        }
        if i == rest.len() {
            return true;
        }
        rest = &rest[i + 1..];
    }
}

// --- path.Match, byte for byte ---------------------------------------------------------------

/// `path.Match`. `Err` is `path.ErrBadPattern`, and the port keeps Go's property that the pattern is
/// validated in full even when the name has already run out.
fn path_match(pattern: &[u8], name: &[u8]) -> Result<bool, ()> {
    let mut pattern = pattern;
    let mut name = name;
    'outer: while !pattern.is_empty() {
        let (star, chunk, rest) = scan_chunk(pattern);
        if star && chunk.is_empty() {
            // A trailing `*` matches the rest of the name unless it crosses a separator.
            return Ok(!name.contains(&b'/'));
        }
        let matched = match_chunk(chunk, name);
        if let Ok((consumed, true)) = matched {
            if consumed == name.len() || !rest.is_empty() {
                name = &name[consumed..];
                pattern = rest;
                continue;
            }
        }
        matched?;
        if star {
            let mut i = 0;
            while i < name.len() && name[i] != b'/' {
                let sub = &name[i + 1..];
                match match_chunk(chunk, sub) {
                    Ok((consumed, true)) => {
                        if rest.is_empty() && consumed != sub.len() {
                            i += 1;
                            continue;
                        }
                        name = &sub[consumed..];
                        pattern = rest;
                        continue 'outer;
                    }
                    Ok(_) => i += 1,
                    Err(bad) => return Err(bad),
                }
            }
        }
        let mut tail = rest;
        while !tail.is_empty() {
            let (_, chunk, next) = scan_chunk(tail);
            match_chunk(chunk, b"")?;
            tail = next;
        }
        return Ok(false);
    }
    Ok(name.is_empty())
}

/// `path.scanChunk`.
fn scan_chunk(pattern: &[u8]) -> (bool, &[u8], &[u8]) {
    let mut star = false;
    let mut pattern = pattern;
    while !pattern.is_empty() && pattern[0] == b'*' {
        pattern = &pattern[1..];
        star = true;
    }
    let mut inrange = false;
    let mut i = 0;
    while i < pattern.len() {
        match pattern[i] {
            b'\\' => {
                if i + 1 < pattern.len() {
                    i += 1;
                }
            }
            b'[' => inrange = true,
            b']' => inrange = false,
            b'*' => {
                if !inrange {
                    break;
                }
            }
            _ => {}
        }
        i += 1;
    }
    (star, &pattern[..i], &pattern[i..])
}

/// `path.matchChunk`. Returns the offset into `s` that matching reached, and whether it matched.
fn match_chunk(chunk: &[u8], s: &[u8]) -> Result<(usize, bool), ()> {
    let mut chunk = chunk;
    let mut i = 0usize;
    let mut failed = false;
    while !chunk.is_empty() {
        if !failed && i >= s.len() {
            failed = true;
        }
        match chunk[0] {
            b'[' => {
                let mut r = 0u32;
                if !failed {
                    let (ch, n) = decode_rune(&s[i..]);
                    r = ch;
                    i += n;
                }
                chunk = &chunk[1..];
                let mut negated = false;
                if !chunk.is_empty() && chunk[0] == b'^' {
                    negated = true;
                    chunk = &chunk[1..];
                }
                let mut hit = false;
                let mut nrange = 0usize;
                loop {
                    if !chunk.is_empty() && chunk[0] == b']' && nrange > 0 {
                        chunk = &chunk[1..];
                        break;
                    }
                    let (lo, next) = get_esc(chunk)?;
                    let mut hi = lo;
                    chunk = next;
                    if chunk[0] == b'-' {
                        let (h, next) = get_esc(&chunk[1..])?;
                        hi = h;
                        chunk = next;
                    }
                    if lo <= r && r <= hi {
                        hit = true;
                    }
                    nrange += 1;
                }
                if hit == negated {
                    failed = true;
                }
            }
            b'?' => {
                if !failed {
                    if s[i] == b'/' {
                        failed = true;
                    }
                    i += decode_rune(&s[i..]).1;
                }
                chunk = &chunk[1..];
            }
            b'\\' => {
                chunk = &chunk[1..];
                if chunk.is_empty() {
                    return Err(());
                }
                if !failed {
                    if chunk[0] != s[i] {
                        failed = true;
                    }
                    i += 1;
                }
                chunk = &chunk[1..];
            }
            _ => {
                if !failed {
                    if chunk[0] != s[i] {
                        failed = true;
                    }
                    i += 1;
                }
                chunk = &chunk[1..];
            }
        }
    }
    if failed {
        return Ok((0, false));
    }
    Ok((i, true))
}

/// `path.getEsc`.
fn get_esc(chunk: &[u8]) -> Result<(u32, &[u8]), ()> {
    if chunk.is_empty() || chunk[0] == b'-' || chunk[0] == b']' {
        return Err(());
    }
    let mut chunk = chunk;
    if chunk[0] == b'\\' {
        chunk = &chunk[1..];
        if chunk.is_empty() {
            return Err(());
        }
    }
    let (r, n) = decode_rune(chunk);
    if r == 0xFFFD && n == 1 {
        return Err(());
    }
    let next = &chunk[n..];
    if next.is_empty() {
        return Err(());
    }
    Ok((r, next))
}

/// `utf8.DecodeRuneInString`, including the `(RuneError, 1)` a slice cut mid-rune produces.
fn decode_rune(s: &[u8]) -> (u32, usize) {
    match std::str::from_utf8(s) {
        Ok(text) => match text.chars().next() {
            Some(c) => (c as u32, c.len_utf8()),
            None => (0xFFFD, 0),
        },
        Err(_) => (0xFFFD, 1),
    }
}

// --- the fixture filesystem --------------------------------------------------------------------

enum Node {
    File { payload: String },
    Dir,
    Symlink { target: String },
}

struct Tree {
    nodes: BTreeMap<String, Node>,
    children: BTreeMap<String, Vec<String>>,
}

impl Tree {
    fn new(entries: &[Entry]) -> Self {
        let mut nodes: BTreeMap<String, Node> = BTreeMap::new();
        nodes.insert(".".to_string(), Node::Dir);
        for entry in entries {
            let node = match entry.kind {
                Kind::File => Node::File { payload: entry.payload.clone() },
                Kind::Dir => Node::Dir,
                Kind::Symlink => Node::Symlink { target: entry.payload.clone() },
            };
            nodes.insert(entry.path.clone(), node);
            // A tree cell lists files, not the directories holding them, so every ancestor has to
            // become a directory or `web/sub` would not be readable.
            let mut parent = parent_of(&entry.path);
            while parent != "." {
                nodes.entry(parent.clone()).or_insert(Node::Dir);
                parent = parent_of(&parent);
            }
        }
        let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for path in nodes.keys() {
            if path != "." {
                children.entry(parent_of(path)).or_default().push(path.clone());
            }
        }
        for list in children.values_mut() {
            list.sort_by_key(|path| base_name(path).to_string());
        }
        Self { nodes, children }
    }

    fn lstat(&self, path: &str) -> Option<&Node> {
        self.nodes.get(&self.resolve(path, false)?)
    }

    /// The path `path` lands on once the links along it are resolved: every ancestor always, the final
    /// element only when `follow_last`. POSIX resolves ancestors, and `pkg.go:2162`/`fsys/glob.go:25`
    /// both call `Lstat`, so `web/lnk/x` is a regular file when `web/lnk` is a link to a directory
    /// even though `web/lnk` itself is irregular.
    fn resolve(&self, path: &str, follow_last: bool) -> Option<String> {
        let parts: Vec<&str> = path.split('/').collect();
        let last = parts.len() - 1;
        let mut here = ".".to_string();
        for (depth, part) in parts.iter().enumerate() {
            here = join(&here, part);
            if depth == last && !follow_last {
                return Some(here);
            }
            here = self.follow_link(&here)?;
        }
        Some(here)
    }

    /// The far end of the link chain starting at `path`: `None` if it dangles, leaves the tree, or
    /// cycles. A real `Lstat` would report `ELOOP`, and nothing in the corpus reaches that.
    fn follow_link(&self, path: &str) -> Option<String> {
        let mut here = path.to_string();
        for _ in 0..64 {
            match self.nodes.get(here.as_str())? {
                Node::Symlink { target } => {
                    here = if target.starts_with('/') {
                        target.clone()
                    } else {
                        join(&parent_of(&here), target)
                    };
                }
                _ => return Some(here),
            }
        }
        None
    }

    /// `fs.ReadDir` for `dir`, as base names in lexicographic order. `None` is the I/O error Glob
    /// swallows, and is returned for a file used as a directory. The link-following `Stat` of
    /// `fsys/glob.go:139-145` is what makes a symlinked directory listable at all.
    fn read_dir(&self, dir: &str) -> Option<Vec<String>> {
        let real = self.resolve(dir, true)?;
        match self.nodes.get(&real)? {
            Node::Dir => Some(
                self.children
                    .get(&real)
                    .map(|kids| kids.iter().map(|p| base_name(p).to_string()).collect())
                    .unwrap_or_default(),
            ),
            _ => None,
        }
    }

    /// `pkg.go:2176-2181` for the arm that is not about Go modules: a path component that exists but
    /// is not a directory. Only a symlink can put one there in a fixture tree, which is why
    /// `web/lnk/*` fails to embed rather than reading through the link.
    fn check_parent_dirs(&self, rel: &str) -> Option<String> {
        let mut dir = parent_of(rel);
        while dir != "." {
            if matches!(self.lstat(&dir), Some(Node::File { .. } | Node::Symlink { .. })) {
                return Some(format!("in non-directory {dir}"));
            }
            dir = parent_of(&dir);
        }
        None
    }
}

fn base_name(path: &str) -> &str {
    match path.rfind('/') {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// `path.Split`: the directory part keeps its trailing separator, which is what `cleanGlobPath` then
/// chops off.
fn split(path: &str) -> (String, String) {
    match path.rfind('/') {
        Some(i) => (path[..=i].to_string(), path[i + 1..].to_string()),
        None => (String::new(), path.to_string()),
    }
}

/// `path.Dir`.
fn parent_of(path: &str) -> String {
    match path.rfind('/') {
        None => ".".to_string(),
        Some(0) => "/".to_string(),
        Some(i) => path[..i].to_string(),
    }
}

/// `path.Join` for a directory and one base name; `Clean` is a no-op on the paths this builds, except
/// that joining onto `"."` drops the dot.
fn join(dir: &str, name: &str) -> String {
    if dir == "." {
        name.to_string()
    } else if dir.ends_with('/') {
        format!("{dir}{name}")
    } else {
        format!("{dir}/{name}")
    }
}
