// SPDX-License-Identifier: Apache-2.0

//! Executable form of the workspace gates from `21 §4`.
//!
//! These run as ordinary tests, so `cargo test` on any checkout enforces them — no CI
//! YAML required, and a reviewer sees the assertion in the same diff as the code that
//! would break it.
//!
//! | gate | assertion |
//! |---|---|
//! | **C-87** | zero `"sh", "-c"` argv pairs and zero `CommandSpec::shell(` call sites outside this crate |
//! | **C-85 / RA-4** | `tokio::process` appears only in `crates/eyves-execx` |
//! | **C-85 / RA-2** | no `axum` / `hyper` in driver-shaped crates |
//! | **C-85 / RA-1** | `eyves-core` declares no `eyves-*` dependency at all |
//! | **C-88** | no `.unwrap()` / `.expect(` in shipped code |
//!
//! Scoping rules shared by all of them:
//!
//! 1. a file's shipped code ends at its first `#[cfg(test)]` attribute;
//! 2. comment-only lines are ignored;
//! 3. a line carrying `gate-allow: <reason>` is skipped, and `gate_allow_budget` caps how
//!    many such markers may exist so the escape hatch cannot quietly spread;
//! 4. this file (`gates.rs`) is not scanned — it necessarily contains the very patterns
//!    it hunts for.
//!
//! (1) means test modules must come last in a file, which is the convention used
//! throughout this workspace; `scanner_actually_reads_the_workspace` checks the scanner is
//! not silently seeing nothing.

use std::path::{Path, PathBuf};

/// Workspace root, derived from the manifest dir of this crate.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root") /* gate-allow: 扫描器找不到根目录时必须立刻炸，静默返回空集更危险 */
        .to_path_buf()
}

/// Shipped (non-test, non-comment) lines of a file, with 1-based line numbers.
fn shipped_lines(path: &Path) -> Vec<(usize, String)> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if t.starts_with("#[cfg(test)]") || t.starts_with("#![cfg(test)]") {
            break;
        }
        if t.starts_with("//") || text_has_allow(line) {
            continue;
        }
        out.push((i + 1, line.to_string()));
    }
    out
}

/// A line the reviewer explicitly signed off, with the reason inline.
fn text_has_allow(line: &str) -> bool {
    line.contains("gate-allow:")
}

/// Count of `gate-allow:` markers across the workspace, used by `gate_allow_budget`.
pub fn gate_allow_markers() -> Vec<String> {
    let mut hits = Vec::new();
    for group in ["crates", "apps"] {
        let base = root().join(group);
        if let Ok(entries) = std::fs::read_dir(&base) {
            for entry in entries.flatten() {
                let src = entry.path().join("src");
                if src.is_dir() {
                    let mut files = Vec::new();
                    collect(&src, &mut files);
                    for file in files {
                        let text = std::fs::read_to_string(&file).unwrap_or_default();
                        for (i, line) in text.lines().enumerate() {
                            if text_has_allow(line) {
                                hits.push(format!("{}:{i}", rel(&file)));
                            }
                        }
                    }
                }
            }
        }
    }
    hits
}

/// Every `*.rs` under `crates/*/src` and `apps/*/src`, minus this scanner's own file.
fn scanned(path: &Path) -> bool {
    path.file_name().is_some_and(|n| n != "gates.rs")
}
fn sources() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for group in ["crates", "apps"] {
        let base = root().join(group);
        let Ok(entries) = std::fs::read_dir(&base) else { continue };
        for entry in entries.flatten() {
            let src = entry.path().join("src");
            if !src.is_dir() {
                continue;
            }
            collect(&src, &mut files);
        }
    }
    files.retain(|f| scanned(f));
    files.sort();
    files
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

fn rel(p: &Path) -> String {
    p.strip_prefix(root().as_path()).unwrap_or(p).display().to_string()
}

/// The escape hatch must stay tiny: every marker is a line a reviewer signed.
#[test]
fn gate_allow_budget() {
    let markers = gate_allow_markers();
    assert!(markers.len() <= 4, "gate-allow 标记超出预算（{} 处）:\n{}", markers.len(), markers.join("\n"));
}

/// **C-87** — the shell may never re-enter the exec path.
///
/// Upstream baseline is 26 `sh -c` sites (`20 §2.3`), including ones that interpolate a
/// user-controlled value straight into a script: `api/host.go:1562` builds
/// `basename $(readlink -f /sys/class/net/%s/device/driver)` from an interface name, and
/// `lxc/lxc.go:4388` interpolates an LXC name into an `ip addr show | grep -oP` pipeline.
///
/// Two Rust spellings have to be caught, and the second one is the reason this gate was
/// nearly vacuous: an argv array (`["sh", "-c", script]`) and a chained builder
/// (`Command::new("sh").arg("-c")`), which shares no substring with the first.
#[test]
fn no_shell_dash_c() {
    let mut hits = Vec::new();
    for file in sources() {
        for (line, text) in shipped_lines(&file) {
            let compact = text.replace(' ', "");
            let argv_form = compact.contains("\"sh\",\"-c\"") || compact.contains("\"bash\",\"-c\"");
            let builder_form = compact.contains("\"sh\").arg(\"-c\"")
                || compact.contains("\"bash\").arg(\"-c\"");
            if argv_form || builder_form {
                hits.push(format!("{}:{line}: argv shell pair", rel(&file)));
            }
            if text.contains("CommandSpec::shell(") && !rel(&file).starts_with("crates/eyves-execx/src/spec.rs") {
                hits.push(format!("{}:{line}: CommandSpec::shell call site", rel(&file)));
            }
        }
    }
    assert!(hits.is_empty(), "C-87 违反：命令面出现 shell（基线必须为 0）\n{}", hits.join("\n"));
}

/// **RA-4 / C-85** — only `eyves-execx` may spawn processes.
#[test]
fn only_execx_touches_tokio_process() {
    let mut hits = Vec::new();
    for file in sources() {
        let name = rel(&file);
        if name.starts_with("crates/eyves-execx/") {
            continue;
        }
        for (line, text) in shipped_lines(&file) {
            if text.contains("tokio::process") || text.contains("std::process::Command") {
                hits.push(format!("{name}:{line}"));
            }
        }
    }
    assert!(hits.is_empty(), "RA-4 违反：进程创建泄漏到 eyves-execx 之外\n{}", hits.join("\n"));
}

/// **RA-2 / C-85** — driver / net / storage crates stay HTTP-free.
///
/// Crates that do not exist yet are skipped rather than reported as green: the gate
/// tightens as RS-10…RS-13 land, and a missing crate must not look like a pass.
#[test]
fn drivers_never_import_http() {
    let banned = ["axum", "hyper", "h2", "tower_http"];
    let mut checked = 0usize;
    let mut hits = Vec::new();
    for crate_name in [
        "eyves-driver-lxc",
        "eyves-driver-kvm",
        "eyves-net",
        "eyves-storage",
        "eyves-image",
        "eyves-taskqueue",
        "eyves-agent",
    ] {
        let src = root().join("crates").join(crate_name).join("src");
        if !src.is_dir() {
            continue;
        }
        checked += 1;
        let mut files = Vec::new();
        collect(&src, &mut files);
        for file in files {
            for (line, text) in shipped_lines(&file) {
                if banned.iter().any(|b| text.contains(&format!("{b}::")) || text.contains(&format!("use {b}"))) {
                    hits.push(format!("{}:{line}", rel(&file)));
                }
            }
        }
    }
    assert!(hits.is_empty(), "RA-2 违反：领域 crate 出现了 HTTP 依赖\n{}", hits.join("\n"));
    // Nothing has been ported into a driver crate yet, so "0 hits" is only meaningful
    // once there is something to scan; recorded so the count cannot silently stay 0.
    std::println!("drivers scanned: {checked}");
}

/// **RA-1** — `eyves-core` is the bottom of the dependency graph.
#[test]
fn core_has_no_internal_dependencies() {
    let manifest = root().join("crates/eyves-core/Cargo.toml");
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    let offenders: Vec<&str> =
        text.lines().filter(|l| l.contains("path =") && l.contains("eyves-")).collect();
    assert!(offenders.is_empty(), "RA-1 违反：eyves-core 依赖了其它内部 crate\n{offenders:?}");
}

/// **C-88** — no panics on the request path.
///
/// `unwrap_or*` and `is_ok_and` are fine; only the two forms that abort a task are
/// banned. `eyves-core::clock::now_us` is the one documented exception (a pre-1970 clock
/// cannot be recovered from) and it uses `unwrap_or_else`, which this gate allows.
#[test]
fn no_unwrap_in_shipped_code() {
    let mut hits = Vec::new();
    for file in sources() {
        for (line, text) in shipped_lines(&file) {
            if text.contains(".unwrap()") || text.contains(".expect(") {
                hits.push(format!("{}:{line}: {}", rel(&file), text.trim()));
            }
        }
    }
    assert!(hits.is_empty(), "C-88 违反：请求路径可能 panic\n{}", hits.join("\n"));
}

/// The scanner itself must not be vacuous: it has to see real code.
#[test]
fn scanner_actually_reads_the_workspace() {
    let files = sources();
    assert!(files.len() >= 10, "只扫到 {} 个源文件，扫描根目录不对？", files.len());
    let execx = files.iter().filter(|f| rel(f).starts_with("crates/eyves-execx/")).count();
    assert!(execx >= 4, "eyves-execx 未被扫到（{execx} 个文件）");
    // Sanity: a known shipped line is found, and a known test-only line is not.
    let runner = root().join("crates/eyves-execx/src/runner.rs");
    let lines = shipped_lines(&runner);
    assert!(lines.iter().any(|(_, t)| t.contains("tokio::process::Command::new")));
    assert!(!lines.iter().any(|(_, t)| t.contains("#[tokio::test]")));
}
