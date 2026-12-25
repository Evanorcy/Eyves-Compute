// SPDX-License-Identifier: Apache-2.0
//
// Ports EyvesCloud v3.6.37+db49fdb `backend/internal/config/ssl_paths.go` (Apache-2.0). See NOTICE.

//! `ssl_paths.go`: which files are allowed to be read as a certificate.
//!
//! Three directories may hold panel TLS material — the data directory's `ssl/`, and Let's Encrypt's
//! `live/` and `archive/` — and this module decides whether a configured path lands inside one of them.
//! It is a *security* boundary, not a path-pretty-printer: `api.HandleSSLPublicKey`, `sslEnabled` and the
//! certificate writer all route through it before touching a file.
//!
//! **The context is passed in.** Go reads `AppConfig.DataDir`, the process working directory (through
//! `filepath.Abs`) and the environment; a port that did the same would make the security answer depend
//! on mutable global state during a config reload. [`SslPathEnv`] carries the two values the logic
//! actually needs, which is also what lets `tests/ssl_path.csv` be replayed against a fixture tree
//! instead of against `/etc`.
//!
//! # Facts the corpus pinned
//!
//! * `ResolveSSLPath` refuses **before** it looks at the filesystem: `/etc/passwd` and `/dev/null` fail
//!   with `SSL path is outside allowed certificate directories`, and the existing-file question is only
//!   ever asked afterwards, by [`readable_file_stat`].
//! * Traversal is closed by `filepath.Clean` inside [`gofilepath::is_path_under`], not by string
//!   prefixes: `…/ssl/../ssl/secret.pem` is **allowed** (it cleans back inside) while
//!   `/etc/letsencrypt/live/../../etc/passwd` is refused (it cleans out). A prefix test would have
//!   allowed the second one.
//! * `/etc/letsencrypt` itself is *not* allowed — only its `live/` and `archive/` children — but
//!   `/etc/letsencrypt/archive` is, because containment is inclusive of the root.
//! * `"//tmp/…"` (a doubled leading slash) is refused: `Clean` reduces it to `/tmp/…`, which is outside
//!   every allowed directory, so the answer comes from the clean step rather than from a slash count.
//! * A **blank** path fails as `path is empty` — `"   "` included, because the emptiness test trims
//!   while the rest of the function does not.
//! * `safeSSLStorageDir` has a side effect: `os.MkdirAll(dir, 0700)`. [`uploaded_ssl_paths`] and
//!   [`self_signed_ssl_paths`] therefore create the directory as a question about paths, which is why
//!   they are separate from [`resolve_ssl_config_paths`]'s pure branches in the docs and in the tests.
//! * `NormalizeSSLMode` recognises exactly three spellings after `ToLower(TrimSpace(...))` and maps
//!   everything else — `""`, `bogus`, `disabled` — to `disabled`, whose resolver answer is the literal
//!   error `SSL is disabled`.
//! * `127.1` and `010.0.0.1` are *DNS names* here, not IPs: `net.ParseIP` refuses both (see
//!   [`gonetip::parse_ip`]) and the DNS pattern happily accepts digits and dots, so the certificate
//!   target keeps the operator's text verbatim instead of normalising it.

use eyves_core::{gofilepath, gonetip};
use std::io::ErrorKind;

/// `letsEncryptLiveDir` (ssl_paths.go:12).
pub const LETS_ENCRYPT_LIVE_DIR: &str = "/etc/letsencrypt/live";

/// The third allowed root (`ssl_paths.go:92`), where the live directory's symlinks actually point.
pub const LETS_ENCRYPT_ARCHIVE_DIR: &str = "/etc/letsencrypt/archive";

/// The four `SSLMode*` constants (config.go:1663-1666).
pub const SSL_MODE_DISABLED: &str = "disabled";
/// `SSLModeLetsEncrypt`.
pub const SSL_MODE_LETS_ENCRYPT: &str = "letsencrypt";
/// `SSLModeSelfSigned`.
pub const SSL_MODE_SELF_SIGNED: &str = "self_signed";
/// `SSLModeUploaded`.
pub const SSL_MODE_UPLOADED: &str = "uploaded";

/// The two `AppConfig`/process values this module reads, made explicit.
#[derive(Debug, Clone, Default)]
pub struct SslPathEnv {
    /// `AppConfig.DataDir`; the empty string means "fall back to [`get_data_dir`]".
    pub data_dir: String,
    /// The working directory `filepath.Abs` resolves relative paths against.
    pub cwd: String,
}

impl SslPathEnv {
    /// The effective data directory: `AppConfig.DataDir` when set, else `getDataDir()`.
    ///
    /// Go compares against `""` *without* trimming, so a single space is a real directory name here too
    /// (`filepath.Join(" ", "ssl") == "/ssl"` — wait: it is `" ssl"`, cleaned to `"ssl"`), and matching
    /// that exactly is what makes the corpus rows reproducible.
    pub fn effective_data_dir(&self) -> String {
        if self.data_dir.is_empty() { get_data_dir() } else { self.data_dir.clone() }
    }
}

/// `getDataDir` (config.go:3017-3029): `$EYVESCLOUD_DATA_DIR`, else `$HOME/.eyvescloud`, else
/// `/root/.eyvescloud`.
///
/// The env value is returned **trimmed** (Go tests `strings.TrimSpace(...) != ""` and then uses the
/// trimmed value), and an unset or empty `HOME` is the error case that produces the `/root` fallback.
pub fn get_data_dir() -> String {
    if let Ok(dir) = std::env::var("EYVESCLOUD_DATA_DIR") {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    let home = std::env::var("HOME").ok().filter(|h| !h.is_empty()).unwrap_or_else(|| "/root".to_string());
    gofilepath::join(&[&home, ".eyvescloud"])
}

/// `SSLStorageDir` (ssl_paths.go:16-25).
pub fn ssl_storage_dir(env: &SslPathEnv) -> String {
    gofilepath::join(&[&env.effective_data_dir(), "ssl"])
}

/// `UploadedSSLPaths` (ssl_paths.go:27-33).
pub fn uploaded_ssl_paths(env: &SslPathEnv) -> Result<(String, String), String> {
    let dir = safe_ssl_storage_dir(env)?;
    Ok((
        gofilepath::join(&[&dir, "uploaded-fullchain.pem"]),
        gofilepath::join(&[&dir, "uploaded-privkey.pem"]),
    ))
}

/// `SelfSignedSSLPaths` (ssl_paths.go:35-41).
pub fn self_signed_ssl_paths(env: &SslPathEnv) -> Result<(String, String), String> {
    let dir = safe_ssl_storage_dir(env)?;
    Ok((
        gofilepath::join(&[&dir, "self-signed-fullchain.pem"]),
        gofilepath::join(&[&dir, "self-signed-privkey.pem"]),
    ))
}

/// `LetsEncryptSSLPaths` (ssl_paths.go:43-50).
///
/// Note there is no `safe_ssl_storage_dir` call here: a Let's Encrypt target never touches the data
/// directory, so it neither creates it nor has to be inside it.
pub fn lets_encrypt_ssl_paths(target: &str) -> Result<(String, String), String> {
    let name = normalize_ssl_certificate_target(target)?;
    let base = gofilepath::join(&[LETS_ENCRYPT_LIVE_DIR, &name]);
    Ok((
        gofilepath::join(&[&base, "fullchain.pem"]),
        gofilepath::join(&[&base, "privkey.pem"]),
    ))
}

/// `ResolveSSLConfigPaths` (ssl_paths.go:52-73).
///
/// The three mode branches share one escape hatch — an explicit `cert`/`key` pair wins over the
/// mode-derived names — but `letsencrypt` opens it only when the target is **blank after trimming**
/// while the other two test the paths alone. That asymmetry is the whole reason `ssl_paths.csv` runs
/// every mode against every path/target combination.
pub fn resolve_ssl_config_paths(
    env: &SslPathEnv,
    mode: &str,
    cert_path: &str,
    key_path: &str,
    target: &str,
) -> Result<(String, String), String> {
    match normalize_ssl_mode(mode).as_str() {
        SSL_MODE_UPLOADED => {
            if !cert_path.is_empty() && !key_path.is_empty() {
                return resolve_ssl_path_pair(env, cert_path, key_path);
            }
            uploaded_ssl_paths(env)
        }
        SSL_MODE_SELF_SIGNED => {
            if !cert_path.is_empty() && !key_path.is_empty() {
                return resolve_ssl_path_pair(env, cert_path, key_path);
            }
            self_signed_ssl_paths(env)
        }
        SSL_MODE_LETS_ENCRYPT => {
            if target.trim().is_empty() && !cert_path.is_empty() && !key_path.is_empty() {
                return resolve_ssl_path_pair(env, cert_path, key_path);
            }
            lets_encrypt_ssl_paths(target)
        }
        _ => Err("SSL is disabled".to_string()),
    }
}

/// `ResolveSSLPathPair` (ssl_paths.go:75-85). The certificate is checked first, so a pair with both
/// paths bad reports the certificate's error.
pub fn resolve_ssl_path_pair(env: &SslPathEnv, cert: &str, key: &str) -> Result<(String, String), String> {
    let safe_cert = resolve_ssl_path(env, cert)?;
    let safe_key = resolve_ssl_path(env, key)?;
    Ok((safe_cert, safe_key))
}

/// `ResolveSSLPath` (ssl_paths.go:87-96): clean-absolute, then containment in one of three roots.
pub fn resolve_ssl_path(env: &SslPathEnv, path: &str) -> Result<String, String> {
    let cleaned = gofilepath::clean_absolute_path(&env.cwd, path)?;
    if gofilepath::is_path_under(&env.cwd, &cleaned, &ssl_storage_dir(env))
        || gofilepath::is_path_under(&env.cwd, &cleaned, LETS_ENCRYPT_LIVE_DIR)
        || gofilepath::is_path_under(&env.cwd, &cleaned, LETS_ENCRYPT_ARCHIVE_DIR)
    {
        return Ok(cleaned);
    }
    Err("SSL path is outside allowed certificate directories".to_string())
}

/// What `os.Stat` answered: the three fields `sslEnabled` and the certificate endpoints read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStat {
    /// `FileInfo.Name` — the base name of the path that was stated.
    pub name: String,
    /// `FileInfo.Size`, in bytes. A directory reports its own size, not its contents'.
    pub size: u64,
    /// `FileInfo.IsDir`. Upstream treats a directory as "readable", which is a real upstream quirk:
    /// pointing `cert_path` at a directory passes this check and fails later at the PEM reader.
    pub is_dir: bool,
}

/// `ReadableFileStat` (ssl_paths.go:98-104): the allowlist check, then `os.Stat`.
pub fn readable_file_stat(env: &SslPathEnv, path: &str) -> Result<FileStat, String> {
    let safe = resolve_ssl_path(env, path)?;
    match std::fs::metadata(&safe) {
        Ok(md) => Ok(FileStat {
            name: gofilepath::base(&safe),
            size: md.len(),
            is_dir: md.is_dir(),
        }),
        Err(e) => Err(path_error("stat", &safe, &e)),
    }
}

/// `safeSSLStorageDir` (ssl_paths.go:129-148).
///
/// Two things happen here beyond path arithmetic: the storage directory must stay **inside** the data
/// directory (a `DataDir` of `/nonexistent/../tmp` is refused), and it is created with mode `0700`.
/// The creation is not a side effect to be proud of, it is upstream's behaviour, and the certificate
/// writer depends on the directory existing by the time it opens a file in it.
pub fn safe_ssl_storage_dir(env: &SslPathEnv) -> Result<String, String> {
    let dir = gofilepath::clean_absolute_path(&env.cwd, &ssl_storage_dir(env))?;
    if !gofilepath::is_path_under(&env.cwd, &dir, &env.effective_data_dir()) {
        return Err("SSL storage directory is outside the data directory".to_string());
    }
    if let Err(e) = create_dir_mode(&dir, 0o700) {
        return Err(path_error("mkdir", &dir, &e));
    }
    Ok(dir)
}

/// `os.MkdirAll(dir, 0700)`. Intermediate directories get the process umask default, as in Go.
fn create_dir_mode(dir: &str, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir)?;
    // Go's MkdirAll only applies the mode to directories it created itself; the panel re-applies it,
    // which is the stricter and therefore the safe reading of "private key material lives here".
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode))
}

/// `config.cleanAbsolutePath` + `NormalizeSSLMode`'s companion.
///
/// `filepath.Abs` can only fail when `os.Getwd` fails, which the port cannot produce (the working
/// directory is an argument), so the only error is Go's own `path is empty`.
pub fn clean_absolute_path(env: &SslPathEnv, path: &str) -> Result<String, String> {
    gofilepath::clean_absolute_path(&env.cwd, path)
}

/// `NormalizeSSLMode` (config.go:3795-3806).
pub fn normalize_ssl_mode(value: &str) -> String {
    match value.trim().to_lowercase().as_str() {
        SSL_MODE_LETS_ENCRYPT => SSL_MODE_LETS_ENCRYPT.to_string(),
        SSL_MODE_SELF_SIGNED => SSL_MODE_SELF_SIGNED.to_string(),
        SSL_MODE_UPLOADED => SSL_MODE_UPLOADED.to_string(),
        _ => SSL_MODE_DISABLED.to_string(),
    }
}

/// `NormalizeSSLCertificateTarget` (ssl_paths.go:106-127).
///
/// Four rules, in Go's order, each with its own frozen sentence:
///
/// 1. `strings.Trim(target, "[]")` — **all** leading and trailing bracket characters, then trim space;
///    blank is `SSL target is required`.
/// 2. any `/`, `\` or `..` left in it is `SSL target contains invalid path characters`. This runs
///    before the IP test, which is why `1.2.3.4/24` reports the path sentence rather than "not an IP".
/// 3. `net.ParseIP` first: if it *is* an IP, the answer is `net.IP.String()` — the canonical form, with
///    `net`'s rule that a v4-mapped address prints as a bare dotted quad (`::ffff:1.2.3.4` → `1.2.3.4`)
///    and no zone (`net.ParseIP` rejects `%eth0`, so `2001:db8::%eth0` falls through to rule 4).
/// 4. otherwise it must be a DNS name: `^[A-Za-z0-9.-]+$`, at most 253 bytes, and every label non-empty,
///    at most 63 bytes, not starting or ending with `-`.
///
/// Only the DNS branch lower-cases; the IP branch returns netip's own rendering.
pub fn normalize_ssl_certificate_target(target: &str) -> Result<String, String> {
    let target = target.trim_matches(|c| c == '[' || c == ']').trim();
    if target.is_empty() {
        return Err("SSL target is required".to_string());
    }
    if target.contains('/') || target.contains('\\') || target.contains("..") {
        return Err("SSL target contains invalid path characters".to_string());
    }
    if let Some(ip) = gonetip::parse_ip(target) {
        return Ok(gonetip::ip_string(&ip));
    }
    if target.len() > 253 || !dns_name_pattern(target) {
        return Err("SSL target must be a valid IP address or DNS name".to_string());
    }
    for label in target.split('.') {
        if label.is_empty() || label.len() > 63 || label.starts_with('-') || label.ends_with('-') {
            return Err("SSL target must be a valid IP address or DNS name".to_string());
        }
    }
    Ok(target.to_lowercase())
}

/// `regexp.MustCompile("^[A-Za-z0-9.-]+$")` without a regex dependency: one character class, anchored,
/// and at least one character.
fn dns_name_pattern(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-')
}

/// Go's `*os.PathError` text: `"<op> <path>: <errno string>"`.
///
/// The errno string is the one in Go's `syscall` table, which is *not* libc's `strerror` — Go lower-cases
/// the first letter, so `ENOENT` reads `no such file or directory` and `ELOOP` reads `too many levels of
/// symbolic links`. Both sentences reach an API response, so the difference from
/// `std::io::Error`'s `"No such file or directory (os error 2)"` is not cosmetic.
fn path_error(op: &str, path: &str, err: &std::io::Error) -> String {
    format!("{op} {path}: {}", errno_text(err))
}

/// `syscall.Errno.Error`, for the errno values a path operation can return on Linux.
fn errno_text(err: &std::io::Error) -> String {
    let known = |code: i32| -> Option<&'static str> {
        Some(match code {
            1 => "operation not permitted",
            2 => "no such file or directory",
            5 => "input/output error",
            13 => "permission denied",
            14 => "bad address",
            17 => "file exists",
            20 => "not a directory",
            21 => "is a directory",
            22 => "invalid argument",
            23 => "too many open files in system",
            24 => "file descriptor allocation failure",
            28 => "no space left on device",
            36 => "file name too long",
            40 => "too many levels of symbolic links",
            63 => "file too large",
            75 => "value too large for defined data type",
            _ => return None,
        })
    };
    match err.raw_os_error() {
        Some(code) => known(code)
            .map(str::to_string)
            .unwrap_or_else(|| format!("errno {code}")),
        // An error with no errno is one Rust synthesised (Interrupted, Unsupported, …). Go has no
        // equivalent, so the closest honest rendering is its own message.
        None => match err.kind() {
            ErrorKind::NotFound => "no such file or directory".to_string(),
            ErrorKind::PermissionDenied => "permission denied".to_string(),
            _ => err.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn env(data_dir: &str, cwd: &str) -> SslPathEnv {
        SslPathEnv { data_dir: data_dir.to_string(), cwd: cwd.to_string() }
    }

    /// Containment is decided by `filepath.Clean`, not by string prefixes: a path that walks out and back
    /// in is *inside*, and a path that looks inside but cleans out is *outside*. A prefix test would get
    /// both of these backwards — and the second one is the traversal.
    #[test]
    fn traversal_is_closed_by_cleaning_not_by_prefix_matching() {
        let e = env(FIXTURE, FIXTURE);
        let back_inside = format!("{FIXTURE}/ssl/../ssl/secret.pem");
        assert_eq!(
            Ok(format!("{FIXTURE}/ssl/secret.pem")),
            resolve_ssl_path(&e, &back_inside),
            "清理后仍在目录内的路径应当被允许"
        );
        let escaped = format!("{FIXTURE}/ssl/../../etc/passwd");
        assert_eq!(
            "SSL path is outside allowed certificate directories",
            resolve_ssl_path(&e, &escaped).err().unwrap_or_default(),
            "清理后越界的 {escaped:?} 被放行了"
        );
        // The Let's Encrypt root is the same trap, spelled differently.
        assert!(
            resolve_ssl_path(&e, "/etc/letsencrypt/live/../../etc/passwd").is_err(),
            "live 目录的 .. 逃逸没有被拦住"
        );
    }

    /// The check is a gate on *which files may be opened*, so it has to fire even for a file that exists
    /// and is readable — the panel runs as root, where `stat /etc/passwd` would otherwise succeed.
    #[test]
    fn the_allowlist_is_applied_before_any_filesystem_access() {
        let e = env(FIXTURE, FIXTURE);
        assert!(Path::new("/etc/passwd").exists(), "the fixture host lost /etc/passwd");
        assert_eq!(
            "SSL path is outside allowed certificate directories",
            readable_file_stat(&e, "/etc/passwd").err().unwrap_or_default(),
            "越界路径拿到了 stat 结果，说明允许清单形同虚设"
        );
        // Only the roots themselves are trusted; their parents are not.
        assert!(resolve_ssl_path(&e, LETS_ENCRYPT_LIVE_DIR).is_ok());
        assert!(resolve_ssl_path(&e, LETS_ENCRYPT_ARCHIVE_DIR).is_ok());
        assert!(resolve_ssl_path(&e, "/etc/letsencrypt").is_err());
    }

    /// A blank path never reaches `filepath.Abs`' empty-string case silently: `strings.TrimSpace` decides,
    /// so `"   "` is the same bug as `""` and must be refused the same way.
    #[test]
    fn a_blank_path_is_not_a_path() {
        let e = env(FIXTURE, FIXTURE);
        for blank in ["", "   ", "\t"] {
            assert_eq!("path is empty", resolve_ssl_path(&e, blank).err().unwrap_or_default(), "{blank:?}");
        }
    }

    /// The certificate target ends up inside a path, so it is the second place traversal has to be shut.
    #[test]
    fn a_target_carrying_path_characters_cannot_escape_the_live_dir() {
        for bad in ["../../etc/passwd", "../x", "a/b", "a\\b", "..", "x/.."] {
            let err = normalize_ssl_certificate_target(bad).err().unwrap_or_default();
            assert_eq!("SSL target contains invalid path characters", err, "{bad:?}");
        }
        // bracket-wrapped traversal is the same attack, and `strings.Trim(target, "[]")` runs first
        assert!(normalize_ssl_certificate_target("[../../etc/passwd]").is_err());
        assert_eq!(
            "SSL target contains invalid path characters",
            lets_encrypt_ssl_paths("../../etc/passwd").err().unwrap_or_default()
        );
    }

    /// A Let's Encrypt target must not depend on the data directory — it never creates it, never reads it,
    /// and a misconfigured `DataDir` must not be able to redirect the certificate path.
    #[test]
    fn lets_encrypt_paths_ignore_the_data_directory() {
        for data_dir in ["", "/nonexistent", "/etc"] {
            let e = env(data_dir, FIXTURE);
            let (cert, key) = resolve_ssl_config_paths(&e, SSL_MODE_LETS_ENCRYPT, "", "", "api.example.test")
                .unwrap_or_else(|err| panic!("data_dir {data_dir:?} broke letsencrypt: {err}"));
            assert_eq!("/etc/letsencrypt/live/api.example.test/fullchain.pem", cert);
            assert_eq!("/etc/letsencrypt/live/api.example.test/privkey.pem", key);
        }
    }

    /// `safeSSLStorageDir` creates the directory with mode `0700`; the certificate writer assumes it
    /// exists, and private key material must not land in a world-readable directory.
    #[test]
    fn the_storage_directory_is_created_private() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("eyves-ssl-{}", std::process::id()));
        let data_dir = root.join("data");
        let e = env(&data_dir.to_string_lossy(), FIXTURE);
        let (cert, key) = uploaded_ssl_paths(&e).unwrap_or_else(|err| panic!("uploaded paths: {err}"));
        let dir = Path::new(&cert).parent().unwrap_or(Path::new("."));
        assert_eq!(data_dir.join("ssl"), dir, "存储目录不在数据目录下：{dir:?}");
        assert!(dir.is_dir(), "上传模式没有创建 {dir:?}");
        let mode = std::fs::metadata(dir).map(|m| m.permissions().mode()).unwrap_or_default();
        assert_eq!(0o700, mode & 0o777, "证书目录权限过宽：{mode:#o}");
        assert!(key.ends_with("uploaded-privkey.pem"), "{key}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The mode switch: everything unrecognised is `disabled`, and disabled means "refuse", not "fall
    /// through to the uploaded defaults".
    #[test]
    fn an_unknown_mode_disables_rather_than_defaulting() {
        let e = env(FIXTURE, FIXTURE);
        for mode in ["", "bogus", "disabled", "Uploaded!", " lets-encrypt "] {
            assert_eq!(
                "SSL is disabled",
                resolve_ssl_config_paths(&e, mode, "", "", "api.example.test")
                    .err()
                    .unwrap_or_else(|| panic!("{mode:?} 没有被关闭")),
                "未知模式 {mode:?} 的行为不对"
            );
        }
        // the three real spellings survive trimming and case, and only those
        assert_eq!(SSL_MODE_UPLOADED, normalize_ssl_mode("  UpLoAdEd "));
        assert_eq!(SSL_MODE_SELF_SIGNED, normalize_ssl_mode("self_signed"));
        assert_eq!(SSL_MODE_LETS_ENCRYPT, normalize_ssl_mode("letsencrypt"));
    }

    /// Fixtures used by the tests above: the same directory the RS-04 corpus is recorded against, so no
    /// test here has to create anything outside `/tmp`.
    const FIXTURE: &str = "/tmp/eyves-rs-fixture-data";
}
