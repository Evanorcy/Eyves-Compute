// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/config`:
//   nodetoken_crypto.go:36-212  nodeTokenEncPrefix, nodeTokenKeyEnv, nodeTokenPrevKeyEnv,
//                               parseHexAES256Key, nodeTokenKeys, nodeTokenKey,
//                               loadOrCreateNodeTokenKeyFile, EncryptNodeToken, DecryptNodeToken,
//                               newAESGCM
//   store_db.go:199             getDBPath
//   config.go:3002              getConfigPath (the `/root` fallback)
// Go stdlib reached through eyves-core: encoding/base64 (`gob64`), encoding/hex (`gohex`, RD-27),
//   path/filepath (`gofilepath`), strings.TrimSpace (`gostrings`).
//
// Differential fixture: crates/eyves-configstore/tests/node_token.csv (1,019 rows), recorded and
// replayed by refbackend/internal/config/rustoracle_token_test.go. See NOTICE.

//! The node-token at-rest codec — AES-256-GCM over `Node.Token`, plus the key sourcing that decides
//! whether a restart reads back every token on the panel or none of them.
//!
//! `Node.Token` is the bearer credential the master uses to call an agent, so unlike an API key it has
//! to be reversible, and it is therefore encrypted at rest rather than hashed. Three rules make this
//! module worth reviewing on its own, and the corpus pins each one:
//!
//! 1. **The blob is `enc:v1:` + `base64(nonce ‖ ciphertext ‖ tag)`.** The nonce is 12 bytes from the
//!    CSPRNG and is *prefixed to the body* rather than stored alongside it — a port that wrote
//!    `base64(ciphertext)` alone would still decrypt its own rows while reading every upstream row as
//!    garbage, which is the kind of bug only a differential fixture catches.
//! 2. **Four arms run before any key is loaded.** Empty plaintext stays empty, and a value already
//!    carrying the prefix is returned verbatim (re-saving is idempotent); on the way out, empty stays
//!    empty and anything *without* the prefix is legacy plaintext handed back untouched. Those arms are
//!    what makes the migration to encryption stoppable at any moment, and they are exactly what an
//!    "always encrypt, always decrypt" port breaks — so `encrypt_short` and `open` rows feed them a
//!    **broken** key: the answer must still be the input, because upstream never reaches the key.
//! 3. **Rotation is read-only.** `EYVESCLOUD_NODE_TOKEN_PREV_KEYS` is parsed *before* the primary key
//!    and one invalid entry fails the whole codec (`… 包含无效密钥: …`) even when the primary key is
//!    perfect, while the list itself is only ever used for decryption. The corpus pins that precedence
//!    in both directions, because a port that skipped past a bad previous key would keep serving while
//!    the operator believed the rotation had been rejected.
//!
//! # Deliberate differences from upstream
//!
//! * **No `sync.Once`.** Upstream caches `(primary, previous, err)` for the life of the process
//!   (`nodeTokenKeyOnce`, reset only by `resetNodeTokenKeyCacheForTest`). Caching is wiring, not policy,
//!   so the port takes the environment values and the key file as arguments and RS-19 decides where the
//!   one-shot lives. One consequence is observable and worth stating: upstream reads the key file and the
//!   environment exactly once, so editing either requires a restart, while this port picks a change up on
//!   the next call.
//! * **`Vec<u8>` out of [`decrypt_node_token`].** Go's `string` is a byte slice, so the plaintext it
//!   returns is whatever the tag authenticated — not guaranteed UTF-8. A `String` here would mean a
//!   lossy conversion inside a security boundary, so the decrypt side hands back bytes. The *encrypt*
//!   side takes `&str`, because what reaches it is a token that arrived over JSON and lives in a
//!   Postgres `text` column, and RT-29 ③ recorded that the column refuses anything not valid UTF-8.
//! * **`crypto/aes: invalid key size N` is kept but unreachable through the public path.** Both
//!   upstream key sources validate the length first (`parseHexAES256Key` and the key-file read arm), so
//!   only a hand-built [`NodeTokenKeys`] can carry a short key. The branch stays because that is where
//!   Go puts it, and RS-19's rotation list is built by hand.
//! * **A wrong-length nonce is an error, not a panic.** Go's `gcm.Seal`/`gcm.Open` panic on it; only the
//!   nonce-supplying seam can reach that state, and a panel crate may not panic over a fixture. Same
//!   sentence, different control flow — the same choice `eyves_auth::kms` records.
//! * **Hex lives in [`eyves_core::gohex`]**, not in this file: `encoding/hex` is a standard library and
//!   RD-27 gives it exactly one port, which the tests under `tests/` also need.

use eyves_core::gob64;
use eyves_core::gofilepath;
use eyves_core::gohex;
use eyves_core::gostrings::trim_space;
use ring::aead;
use ring::rand::{SecureRandom, SystemRandom};
// RT-28: the extension traits are imported so the call sites read as `DirBuilder::mode` / `Permissions::from_mode`.
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

/// `nodeTokenEncPrefix` (`nodetoken_crypto.go:36`) — the prefix that means "this is ciphertext".
///
/// It lives here rather than in [`crate::store_meta`], which only *tests* for it, because this file is
/// the one that both writes and interprets it; [`crate::store_meta::secret_stored_sane`] refers to this
/// value so the crate still has exactly one literal.
pub const NODE_TOKEN_ENC_PREFIX: &str = "enc:v1:";

/// `nodeTokenKeyEnv` (`nodetoken_crypto.go:37`): the primary key, 64 hex characters.
pub const NODE_TOKEN_KEY_ENV: &str = "EYVESCLOUD_NODE_TOKEN_KEY";

/// `nodeTokenPrevKeyEnv` (`nodetoken_crypto.go:38`): comma-separated old keys, decryption only.
pub const NODE_TOKEN_PREV_KEY_ENV: &str = "EYVESCLOUD_NODE_TOKEN_PREV_KEYS";

/// The `len(key) != 32` test inside `parseHexAES256Key:58`, i.e. an AES-256 key.
const KEY_LEN: usize = 32;

/// `parseHexAES256Key`'s only error sentence, reproduced with the full-width parentheses because the
/// text reaches an operator-facing log line and the corpus compares it verbatim.
const INVALID_KEY_MESSAGE: &str = "必须是 64 位 hex 字符（32 字节）";

/// Go's `crypto/cipher` panic sentence for a nonce that is not `gcm.NonceSize()` bytes.
const NONCE_LENGTH_MESSAGE: &str = "crypto/cipher: incorrect nonce length given to GCM";

/// Go's `crypto/cipher` panic sentence for an input past GCM's limit. `ring`'s limit is lower than Go's
/// (~2^31 against ~2^39), so a plaintext between the two would seal upstream and fail here — the same
/// gap `eyves_auth::kms` records, and an error is still the only sound answer.
const MESSAGE_TOO_LARGE_MESSAGE: &str = "crypto/cipher: message too large for GCM";

/// Go's `cipher.AEAD.Open` failure text. Both a truncated body and a single flipped bit reach it: GCM
/// authenticates, it does not localise.
const AUTH_FAILED_MESSAGE: &str = "cipher: message authentication failed";

/// `DecryptNodeToken:189`, for a blob shorter than a nonce (`节点 Token 密文长度无效`).
const INVALID_BLOB_MESSAGE: &str = "节点 Token 密文长度无效";

/// `gcm.NonceSize()`, read from the algorithm rather than written as a literal: a wrong nonce length
/// changes the blob layout without changing any error message, which is the worst kind of drift.
fn nonce_len() -> usize {
    aead::AES_256_GCM.nonce_len() as usize
}

/// `gcm.Overhead()` for this algorithm, same reasoning as [`nonce_len`].
fn tag_len() -> usize {
    aead::AES_256_GCM.tag_len()
}

/// What `nodeTokenKeys` settled on: one key to encrypt with, and the keys to try after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeTokenKeys {
    /// `nodeTokenKeyVal` — the only key [`encrypt_node_token`] uses.
    pub primary: Vec<u8>,
    /// `nodeTokenPrevVal` — decryption candidates, in list order, duplicates kept.
    pub previous: Vec<Vec<u8>>,
}

impl NodeTokenKeys {
    /// Go's candidate list: the primary key, then the previous ones as given.
    fn candidates(&self) -> Vec<&[u8]> {
        let mut out = Vec::with_capacity(1 + self.previous.len());
        out.push(self.primary.as_slice());
        out.extend(self.previous.iter().map(Vec::as_slice));
        out
    }
}

// ---------------------------------------------------------------------------------------------
// Key material
// ---------------------------------------------------------------------------------------------

/// `parseHexAES256Key` (`nodetoken_crypto.go:58`): `TrimSpace`, then hex, then exactly 32 bytes.
///
/// `encoding/hex` is case-insensitive on the way in and lower-case on the way out, so an operator may
/// paste upper-case hex and the key that gets used is still the lower-case spelling every `ok:` cell of
/// the corpus records. The argument is bytes rather than `&str` because an environment value *is* bytes
/// and one corpus row is a lone `0xFF`, which no Rust string can hold.
pub fn parse_hex_aes256_key(raw: &[u8]) -> Result<Vec<u8>, String> {
    match gohex::decode(trim_space(raw)) {
        Some(key) if key.len() == KEY_LEN => Ok(key),
        _ => Err(INVALID_KEY_MESSAGE.to_string()),
    }
}

// ---------------------------------------------------------------------------------------------
// Where the key file lives
// ---------------------------------------------------------------------------------------------

/// `getConfigPath` (`config.go:3002`).
///
/// Upstream reads `os.UserHomeDir()` and falls back to the literal `/root` when that fails; both are
/// arguments here (`home: None` *is* that failure) so this crate stays free of process state, as its own
/// module documentation promises. `filepath.Join` cleans the result, which is what makes a `HOME` with a
/// trailing separator still produce one separator.
pub fn config_path(global: &str, home: Option<&str>) -> String {
    if !global.is_empty() {
        return global.to_string();
    }
    gofilepath::join(&[home.unwrap_or("/root"), ".eyvescloud", "config.json"])
}

/// `getDBPath` (`store_db.go:199`): swap the config file's extension for `.db`.
///
/// The rule is `filepath.Ext`'s, not `Path::extension`'s, and the difference lands on real deployments:
/// for `/a/b/.hidden` Go reports `.hidden` and writes `/a/b/.db`, while a naive port reports *no*
/// extension and writes `/a/b/.hidden.db` — a different file, i.e. an install that silently starts with
/// a brand-new key. A path with no dot keeps its name and gains `.db`, and a trailing separator is part
/// of the last segment, so `/tmp/x/` becomes `/tmp/x/.db` (hidden, as upstream).
pub fn db_path(path: &str) -> String {
    let ext = gofilepath::ext(path);
    let stem = if ext.is_empty() { path } else { path.strip_suffix(ext).unwrap_or(path) };
    format!("{stem}.db")
}

/// `loadOrCreateNodeTokenKeyFile:110`'s `getDBPath() + ".tokenkey"`, with `getConfigPath` folded in.
pub fn key_file_path(global: &str, home: Option<&str>) -> String {
    format!("{}.tokenkey", db_path(&config_path(global, home)))
}

// ---------------------------------------------------------------------------------------------
// Sourcing
// ---------------------------------------------------------------------------------------------

/// `nodeTokenKeys` (`nodetoken_crypto.go:67`), with the three cached globals supplied as arguments.
///
/// The order is the contract, and it is the part a reader most often gets wrong:
///
/// 1. `EYVESCLOUD_NODE_TOKEN_PREV_KEYS` first, and one invalid entry aborts the whole call — even when
///    the primary key is present and valid.
/// 2. Then `EYVESCLOUD_NODE_TOKEN_KEY`; a value blank after `TrimSpace` counts as unset, which is why
///    "set to empty" and "not set" are the same arm.
/// 3. Otherwise [`load_or_create_key_file`], reached through `key_file` so the caller can cache it.
///
/// Elements are `TrimSpace`d and empties skipped, so `"keyB,,keyC"` and `" keyB ,keyC"` give the same two
/// previous keys while `","` gives *none*. Duplicates survive: `keyB,keyB` is two candidates, wasteful
/// and honest.
pub fn resolve_keys<F>(primary_env: &[u8], prev_env: &[u8], mut key_file: F) -> Result<NodeTokenKeys, String>
where
    F: FnMut() -> Result<Vec<u8>, String>,
{
    let mut previous = Vec::new();
    let prev_raw = trim_space(prev_env);
    if !prev_raw.is_empty() {
        for part in prev_raw.split(|c| *c == b',') {
            let part = trim_space(part);
            if part.is_empty() {
                continue;
            }
            let key = parse_hex_aes256_key(part)
                .map_err(|e| format!("{NODE_TOKEN_PREV_KEY_ENV} 包含无效密钥: {e}"))?;
            previous.push(key);
        }
    }
    let primary_raw = trim_space(primary_env);
    if !primary_raw.is_empty() {
        let primary = parse_hex_aes256_key(primary_raw)
            .map_err(|e| format!("{NODE_TOKEN_KEY_ENV} {e}"))?;
        return Ok(NodeTokenKeys { primary, previous });
    }
    Ok(NodeTokenKeys { primary: key_file()?, previous })
}

/// `loadOrCreateNodeTokenKeyFile` (`nodetoken_crypto.go:109`).
///
/// The read arm is a **hard error** when the file exists and does not parse
/// (`节点 Token 密钥文件 <path> 内容无效（需要 64 位 hex）`): regenerating a key file that is merely corrupt
/// would orphan every token already in the database, so upstream refuses to start encrypting instead.
/// A file that cannot be *read* is not that error — Go only enters the branch when `os.ReadFile`
/// succeeds, so an unreadable path falls through and the key file is overwritten. That is upstream
/// behaviour and is kept here, and it is also why the create arm is atomic.
///
/// Create arm: 32 CSPRNG bytes, `MkdirAll(Dir(path), 0700)`, write `<path>.tmp` at `0600`, `rename`,
/// then a best-effort `Chmod`. Contents are hex text with no trailing newline.
pub fn load_or_create_key_file(path: &str) -> Result<Vec<u8>, String> {
    if let Ok(raw) = std::fs::read(path) {
        return gohex::decode(trim_space(&raw))
            .filter(|key| key.len() == KEY_LEN)
            .ok_or_else(|| format!("节点 Token 密钥文件 {path} 内容无效（需要 64 位 hex）"));
    }
    let mut key = vec![0u8; KEY_LEN];
    fill_random(&mut key).map_err(|e| format!("生成节点 Token 密钥失败: {e}"))?;
    create_dir_mode(&gofilepath::dir(path), 0o700)
        .map_err(|e| format!("创建密钥目录失败: {e}"))?;
    let tmp = format!("{path}.tmp");
    write_file_mode(&tmp, gohex::encode(&key).as_bytes(), 0o600)
        .map_err(|e| format!("写入节点 Token 密钥失败: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("落盘节点 Token 密钥失败: {e}"))?;
    // `_ = os.Chmod(path, 0600)` upstream: the create mode already asked for 0600, and a filesystem that
    // swallowed it through `umask` is fixed here on a best-effort basis. A failure is ignored, as in Go.
    //
    // Worth knowing when you read the two 0600s as redundant: the injection sweep says they are *not*
    // symmetric. Changing the `write_file_mode` argument to 0644 leaves the whole 1,019-row corpus green,
    // because this chmod overrides it; changing **this** argument to 0644 turns it RED. The create mode is
    // therefore the crash-window guarantee (a `.tmp` left behind by a failed rename must not be readable
    // either) and this line is the published-file guarantee. Both stay, in upstream's order.
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    Ok(key)
}

/// `os.MkdirAll(dir, mode)`: the mode applies to every directory created and to none that already exist,
/// which is exactly `DirBuilder::recursive`, so no follow-up `Chmod` is needed.
///
/// [`crate::ssl_paths`] carries a helper with the same name that *does* re-apply the mode, because there
/// the stricter reading was chosen deliberately for private key material; this one stays faithful to Go,
/// whose key-directory permissions are part of the corpus (`dirmode=0700`).
fn create_dir_mode(dir: &str, mode: u32) -> std::io::Result<()> {
    std::fs::DirBuilder::new().recursive(true).mode(mode).create(dir)
}

/// `os.WriteFile(path, data, mode)`: `O_WRONLY|O_CREATE|O_TRUNC`, mode on creation only.
fn write_file_mode(path: &str, data: &[u8], mode: u32) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(mode)
        .open(path)?;
    file.write_all(data)
}

/// `io.ReadFull(rand.Reader, …)`.
fn fill_random(bytes: &mut [u8]) -> Result<(), String> {
    SystemRandom::new().fill(bytes).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------------------------
// The codec
// ---------------------------------------------------------------------------------------------

/// `EncryptNodeToken` (`nodetoken_crypto.go:141`), with the key sourcing left to the caller.
///
/// The two short-circuit arms run **before** `keys` is called, so saving a node with no token — or
/// re-saving one whose token is already a blob — works on an install whose
/// `EYVESCLOUD_NODE_TOKEN_KEY` is broken; those are the `encrypt_short` rows with a `junk` key. A fresh
/// nonce is drawn per call, so two saves of the same token produce different bytes, which is precisely
/// why [`crate::store_meta`]'s incremental save fingerprints the *source* rather than the build output.
///
/// `str` and `[u8]` is a Rust distinction, not a Go one — Go's parameter is a `string`, which is a byte
/// sequence that happens to be printable. This is the `&str` view of [`encrypt_node_token_bytes`], and the
/// conversion back cannot fail: every arm of the byte version returns either ASCII (a fresh blob) or a
/// copy of its input, and the input here is valid UTF-8 by the signature.
pub fn encrypt_node_token<F>(plain: &str, keys: F) -> Result<String, String>
where
    F: FnOnce() -> Result<NodeTokenKeys, String>,
{
    Ok(String::from_utf8_lossy(&encrypt_node_token_bytes(plain.as_bytes(), keys)?).into_owned())
}

/// The same function for a value that arrives as bytes, which is what the at-rest field walker holds:
/// [`crate::secrets_at_rest`] rewrites `gojson::Value::Str` payloads, and those are byte vectors that need
/// not be UTF-8 (`key_constructors.csv` seals `a\xFFb`). A `&str`-only port would have to corrupt or
/// reject a secret before encrypting it, and Go corrupts nothing — its strings are bytes.
pub fn encrypt_node_token_bytes<F>(plain: &[u8], keys: F) -> Result<Vec<u8>, String>
where
    F: FnOnce() -> Result<NodeTokenKeys, String>,
{
    if plain.is_empty() {
        return Ok(Vec::new());
    }
    if plain.starts_with(NODE_TOKEN_ENC_PREFIX.as_bytes()) {
        return Ok(plain.to_vec());
    }
    let keys = keys()?;
    let mut nonce = vec![0u8; nonce_len()];
    fill_random(&mut nonce).map_err(|e| format!("生成 nonce 失败: {e}"))?;
    Ok(seal(&keys.primary, &nonce, plain)?.into_bytes())
}

/// `EncryptNodeToken` with the nonce supplied, i.e. the same bytes minus the CSPRNG draw.
///
/// This seam is what makes the blob format pinnable at all: upstream's nonce comes from `crypto/rand`, so
/// a corpus of `EncryptNodeToken` would be a corpus of randomness. The harness recovers Go's nonce from
/// the produced blob, re-seals with it and requires byte equality before recording anything (the
/// `kms.csv` precedent, RD-15), so the pinned path is the real path rather than an approximation.
///
/// Unlike [`encrypt_node_token_bytes`] this is *only* the cipher: the two short-circuit arms belong to
/// `EncryptNodeToken`, and the fixture drives them separately (the `entry_secret` rows with an empty cell
/// and with an `enc:v1:` cell).
pub fn encrypt_node_token_with(key: &[u8], nonce: &[u8], plain: &[u8]) -> Result<String, String> {
    seal(key, nonce, plain)
}

/// `aes.NewCipher` + `cipher.NewGCM` + `Seal(nonce, nonce, plain, nil)` + `base64.StdEncoding`.
fn seal(key: &[u8], nonce: &[u8], plain: &[u8]) -> Result<String, String> {
    let gcm = Gcm::new(key)?;
    let mut body = plain.to_vec();
    let tag = gcm
        .0
        .seal_in_place_separate_tag(nonce_of(nonce)?, aead::Aad::empty(), &mut body)
        .map_err(|_| MESSAGE_TOO_LARGE_MESSAGE.to_string())?;
    let mut sealed = Vec::with_capacity(nonce.len() + body.len() + tag_len());
    sealed.extend_from_slice(nonce);
    sealed.extend_from_slice(&body);
    sealed.extend_from_slice(tag.as_ref());
    Ok(format!("{NODE_TOKEN_ENC_PREFIX}{}", gob64::std_encode(&sealed)))
}

/// `DecryptNodeToken` (`nodetoken_crypto.go:168`).
///
/// An unprefixed value is legacy plaintext and comes back **verbatim** — no trim, no re-encoding — and
/// the empty value stays empty; both happen before the key is sourced, so a node whose token was written
/// before the encryption rollout is readable even when the key environment is broken. Everything else
/// is base64-decoded and tried against each candidate in order, first success wins. Only when all
/// candidates fail does the operator-facing sentence appear, carrying the *last* cipher error
/// (`节点 Token 解密失败（密钥是否变更？）: cipher: message authentication failed`), because which key was
/// wrong is not something GCM can answer.
pub fn decrypt_node_token<F>(stored: &str, keys: F) -> Result<Vec<u8>, String>
where
    F: FnOnce() -> Result<NodeTokenKeys, String>,
{
    if stored.is_empty() {
        return Ok(Vec::new());
    }
    if !stored.starts_with(NODE_TOKEN_ENC_PREFIX) {
        return Ok(stored.as_bytes().to_vec());
    }
    let keys = keys()?;
    // The prefix is seven ASCII bytes and was just matched, so this is a character boundary.
    let raw = gob64::std_decode(stored[NODE_TOKEN_ENC_PREFIX.len()..].as_bytes())
        .map_err(|e| format!("节点 Token 密文 base64 解码失败: {e}"))?;
    let mut last_err = String::new();
    for key in keys.candidates() {
        let gcm = match Gcm::new(key) {
            Ok(gcm) => gcm,
            Err(e) => {
                last_err = e;
                continue;
            }
        };
        // Inside the loop, as upstream — and it *returns* rather than continuing, because every
        // candidate has the same nonce size, so a second key cannot do better than the first.
        if raw.len() < nonce_len() {
            return Err(INVALID_BLOB_MESSAGE.to_string());
        }
        let (nonce, ciphertext) = raw.split_at(nonce_len());
        match open(&gcm, nonce, ciphertext) {
            Ok(plain) => return Ok(plain),
            Err(e) => last_err = e,
        }
    }
    // Go would print `%!w(<nil>)` if the candidate list were ever empty; it cannot be, because the
    // primary key is always appended. Reproducing that literal rather than inventing a sentence means
    // reaching it stays visibly a bug instead of becoming a plausible-looking pass.
    let tail = if last_err.is_empty() { "%!w(<nil>)" } else { last_err.as_str() };
    Err(format!("节点 Token 解密失败（密钥是否变更？）: {tail}"))
}

/// `gcm.Open(nil, nonce, ciphertext, nil)`.
fn open(gcm: &Gcm, nonce: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, String> {
    let mut buf = ciphertext.to_vec();
    let opened = gcm
        .0
        .open_in_place(nonce_of(nonce)?, aead::Aad::empty(), &mut buf)
        .map_err(|_| AUTH_FAILED_MESSAGE.to_string())?;
    Ok(opened.to_vec())
}

/// `aes.NewCipher` then `cipher.NewGCM` (`newAESGCM:206`).
struct Gcm(aead::LessSafeKey);

impl Gcm {
    fn new(key: &[u8]) -> Result<Self, String> {
        let unbound = aead::UnboundKey::new(&aead::AES_256_GCM, key)
            // `crypto/aes.KeySizeError`, returned unwrapped by `newAESGCM` and then carried as `lastErr`.
            .map_err(|_| format!("crypto/aes: invalid key size {}", key.len()))?;
        Ok(Self(aead::LessSafeKey::new(unbound)))
    }
}

/// `aead::Nonce::try_assume_unique_for_key`, i.e. Go's nonce-length precondition, stated not assumed.
fn nonce_of(nonce: &[u8]) -> Result<aead::Nonce, String> {
    aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| NONCE_LENGTH_MESSAGE.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two of the three key literals the corpus seals with. They are hex text *with letters in it* —
    /// see the note above `tokenKeyA` in the Go oracle, which explains why a key made of digits alone
    /// would make every upper-case row here meaningless.
    const KEY_A: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    const KEY_B: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

    fn key(hex: &str) -> Vec<u8> {
        parse_hex_aes256_key(hex.as_bytes()).unwrap()
    }

    #[test]
    fn hex_key_rules() {
        assert_eq!(key(KEY_A).len(), KEY_LEN);
        // Case-insensitive in, lower case out: the arm a digit-only fixture could never show.
        assert_eq!(gohex::encode(&key(&KEY_A.to_uppercase())), KEY_A);
        // TrimSpace's set: NBSP, ideographic space, NEL and VT are spaces; U+200B is not.
        assert!(parse_hex_aes256_key(format!("\u{a0}{KEY_A}\u{a0}").as_bytes()).is_ok());
        assert!(parse_hex_aes256_key(format!(" {KEY_A}\n").as_bytes()).is_ok());
        assert!(parse_hex_aes256_key(format!("\u{200b}{KEY_A}").as_bytes()).is_err());
        // A space in the middle is not trimmed away, and an odd count is not a key either.
        assert!(parse_hex_aes256_key(format!("{} 02", &KEY_A[..60]).as_bytes()).is_err());
        assert!(parse_hex_aes256_key(&KEY_A.as_bytes()[..63]).is_err());
        assert_eq!(parse_hex_aes256_key(b"zz").unwrap_err(), INVALID_KEY_MESSAGE);
    }

    #[test]
    fn previous_keys_are_parsed_before_the_primary_one() {
        let err = resolve_keys(KEY_A.as_bytes(), b"junk", || Ok(vec![0u8; KEY_LEN])).unwrap_err();
        assert_eq!(err, format!("{NODE_TOKEN_PREV_KEY_ENV} 包含无效密钥: {INVALID_KEY_MESSAGE}"));
        // A valid primary does not rescue it. The other wrapper has a space and no colon.
        let err = resolve_keys(b"junk", KEY_B.as_bytes(), || Ok(vec![0u8; KEY_LEN])).unwrap_err();
        assert_eq!(err, format!("{NODE_TOKEN_KEY_ENV} {INVALID_KEY_MESSAGE}"));
        // Order and duplicates are kept exactly as written.
        let keys = resolve_keys(
            KEY_A.as_bytes(),
            format!("{KEY_B},{KEY_B},,").as_bytes(),
            || panic!("the primary key was set"),
        )
        .unwrap();
        assert_eq!(keys.previous, vec![key(KEY_B), key(KEY_B)]);
    }

    #[test]
    fn blank_primary_and_unset_primary_are_the_same_arm() {
        let mut calls = 0;
        let mut file = || -> Result<Vec<u8>, String> {
            calls += 1;
            Ok(vec![7u8; KEY_LEN])
        };
        let blank = resolve_keys(b"  ", b"", &mut file).unwrap();
        let unset = resolve_keys(b"", b",,, ", &mut file).unwrap();
        assert_eq!(blank, unset, "empty after TrimSpace means unset");
        assert_eq!(blank.primary, vec![7u8; KEY_LEN], "the file arm is the caller's closure");
        assert!(blank.previous.is_empty(), "\",,, \" is zero previous keys, not four empty ones");
        assert_eq!(calls, 2);
    }

    #[test]
    fn the_key_file_path_follows_getdbpath() {
        // `Ext`'s dotfile rule is the one worth reading twice.
        assert_eq!(key_file_path("/a/b/.hidden", None), "/a/b/.db.tokenkey");
        assert_eq!(key_file_path("/tmp/x/", None), "/tmp/x/.db.tokenkey");
        assert_eq!(key_file_path("/a/b/c.json.gz", None), "/a/b/c.json.db.tokenkey");
        assert_eq!(key_file_path("/var/lib/eyves.db", None), "/var/lib/eyves.db.tokenkey");
        assert_eq!(key_file_path("ré/配置.json", None), "ré/配置.db.tokenkey");
        // `""` is HOME's fallback; `home: None` is Go's `os.UserHomeDir` error.
        assert_eq!(key_file_path("", None), "/root/.eyvescloud/config.db.tokenkey");
        assert_eq!(
            key_file_path("", Some("/srv/home/")),
            "/srv/home/.eyvescloud/config.db.tokenkey",
            "filepath.Join cleans the trailing separator away"
        );
    }

    #[test]
    fn the_short_circuit_arms_do_not_need_a_key() {
        let boom = || panic!("the key must not be sourced for these arms");
        assert_eq!(encrypt_node_token("", boom).unwrap(), "");
        assert_eq!(encrypt_node_token("enc:v1:abc", boom).unwrap(), "enc:v1:abc");
        assert_eq!(decrypt_node_token("", boom).unwrap(), Vec::<u8>::new());
        assert_eq!(decrypt_node_token("plaintext", boom).unwrap(), b"plaintext");
        // Case-sensitive, and a value that merely *contains* the prefix is legacy plaintext.
        for not_a_blob in ["ENC:V1:x", "enc:v2:x", "xenc:v1:", "enc:", "enc:v1"] {
            assert!(encrypt_node_token(not_a_blob, || Err("no".to_string())).is_err());
            assert_eq!(decrypt_node_token(not_a_blob, boom).unwrap(), not_a_blob.as_bytes());
        }
    }

    #[test]
    fn a_sealed_blob_carries_the_nonce_it_was_given() {
        let nonce = vec![0u8; nonce_len()];
        let sealed = encrypt_node_token_with(&key(KEY_A), &nonce, b"a").unwrap();
        assert!(sealed.starts_with(NODE_TOKEN_ENC_PREFIX));
        let raw = gob64::std_decode(sealed[NODE_TOKEN_ENC_PREFIX.len()..].as_bytes()).unwrap();
        assert_eq!(&raw[..nonce_len()], nonce.as_slice());
        assert_eq!(raw.len(), nonce_len() + 1 + tag_len(), "nonce ‖ ciphertext ‖ tag");
        let keys = Ok(NodeTokenKeys { primary: key(KEY_A), previous: Vec::new() });
        assert_eq!(decrypt_node_token(&sealed, || keys.clone()).unwrap(), b"a");
        // One flipped bit in the tag is the same refusal as a truncated body.
        let mut tampered = raw.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        let tampered = format!("{NODE_TOKEN_ENC_PREFIX}{}", gob64::std_encode(&tampered));
        assert_eq!(
            decrypt_node_token(&tampered, || keys).unwrap_err(),
            format!("节点 Token 解密失败（密钥是否变更？）: {AUTH_FAILED_MESSAGE}")
        );
    }

    #[test]
    fn a_rotated_key_is_found_in_the_previous_list() {
        let sealed = encrypt_node_token_with(&key(KEY_A), &[0x5a; 12], b"node-secret-token").unwrap();
        let wrong = Ok(NodeTokenKeys { primary: key(KEY_B), previous: Vec::new() });
        assert!(decrypt_node_token(&sealed, || wrong.clone()).is_err());
        // The old key rescues it, in first position or last.
        let rotated = Ok(NodeTokenKeys {
            primary: key(KEY_B),
            previous: vec![vec![0u8; KEY_LEN], key(KEY_A)],
        });
        assert_eq!(decrypt_node_token(&sealed, || rotated).unwrap(), b"node-secret-token");
    }

    #[test]
    fn blob_shapes_are_refused_with_their_own_sentence() {
        let keys = Ok(NodeTokenKeys { primary: key(KEY_A), previous: Vec::new() });
        // `AAAA` decodes to three bytes, i.e. shorter than a nonce, and that is checked before any
        // cipher call — so it beats the "which key" sentence rather than the base64 one.
        assert_eq!(decrypt_node_token("enc:v1:AAAA", || keys.clone()).unwrap_err(), INVALID_BLOB_MESSAGE);
        assert_eq!(
            decrypt_node_token("enc:v1:!!", || keys.clone()).unwrap_err(),
            "节点 Token 密文 base64 解码失败: illegal base64 data at input byte 0"
        );
        // The kept-but-unreachable key-size arm, reachable only through a hand-built list.
        let short = Ok(NodeTokenKeys { primary: vec![1, 2, 3], previous: Vec::new() });
        assert_eq!(
            decrypt_node_token("enc:v1:AAAA", || short).unwrap_err(),
            "节点 Token 解密失败（密钥是否变更？）: crypto/aes: invalid key size 3"
        );
        // And the seam that makes it so: a nonce of the wrong length is an error, never a panic.
        assert_eq!(
            encrypt_node_token_with(&key(KEY_A), b"short", b"a").unwrap_err(),
            NONCE_LENGTH_MESSAGE
        );
    }

    #[test]
    fn a_created_key_file_is_private_and_self_consistent() {
        let dir = std::env::temp_dir().join(format!("eyves-node-token-{}", std::process::id()));
        let path = dir.join("nested").join("config.db.tokenkey");
        let _ = std::fs::remove_dir_all(&dir);
        let key = load_or_create_key_file(path.to_str().unwrap()).unwrap();
        assert_eq!(key.len(), KEY_LEN);
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "the key must not be world-readable");
        let dirmode = std::fs::metadata(path.parent().unwrap()).unwrap().permissions().mode();
        assert_eq!(dirmode & 0o777, 0o700);
        // The file holds the hex of the key the call returned, and a second call re-reads it.
        let on_disk = std::fs::read_to_string(&path).unwrap();
        assert_eq!(on_disk, gohex::encode(&key));
        assert_eq!(load_or_create_key_file(path.to_str().unwrap()).unwrap(), key);
        // Corrupt content is the path-naming hard error, never a silent regeneration.
        std::fs::write(&path, b"not-hex").unwrap();
        assert_eq!(
            load_or_create_key_file(path.to_str().unwrap()).unwrap_err(),
            format!("节点 Token 密钥文件 {} 内容无效（需要 64 位 hex）", path.display())
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
