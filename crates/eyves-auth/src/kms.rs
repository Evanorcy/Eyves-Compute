// SPDX-License-Identifier: Apache-2.0
//
// Ported from EyvesCloud v3.6.37+db49fdb `backend/internal/kms/kms.go` (the whole file: 20-148) plus the
// AES-256-GCM behaviour it reaches through `crypto/aes`, `crypto/cipher` and `crypto/rand`, and Go's
// `encoding/base64` / `strconv.Atoi` / `strings` semantics on the way in. Apache-2.0. See NOTICE.

//! The panel KMS's envelope format: `enc:v1:<version>:<keyID>:<base64(nonce ‖ ciphertext ‖ tag)`.
//!
//! `internal/kms` is 148 lines and entirely pure apart from two CSPRNG draws, so this module is the
//! whole package. Key material lives in `config` as `enc:v1:` ciphertext — `api/kms.go:299`,
//! `:375` call [`encrypt`], `api/kms.go:329` calls [`decrypt_with`] with a `kmsMaterialFor(key)`
//! callback — and the format is *self-describing on purpose*: the version inside the ciphertext
//! selects the key, so a rotation does not invalidate existing blobs. That means a Rust port that
//! "improves" the layout breaks every stored secret, not just new ones.
//!
//! # Three decisions that are load-bearing, not style
//!
//! - **`keyID` and `version` go into the AAD** (`kms.go:54`: `enc:v1|<keyID>|<version>`), not into
//!   the plaintext. Re-encrypting a blob under a different key ID or version fails authentication, so
//!   a ciphertext cannot be moved between keys — the comment at `kms.go:52-53` calls this out as the
//!   defence against exactly that confusion attack. Both the seal and the open side rebuild the AAD
//!   the same way, and the version in the open side's AAD is the one *parsed from the ciphertext*,
//!   while the key ID is the caller's argument: they are checked independently, so passing the
//!   ciphertext to `decrypt_with` under another key ID is a tag failure, not a parse failure.
//! - **`SplitN(…, ":", 5)`**, not `Split(…, ":")`: a `keyID` containing a colon is *not* a parse
//!   error at the split — the colon-bearing remainder then fails the base64 decode. The error text
//!   the caller sees is therefore `密文 base64 解码失败: illegal base64 data at input byte N`, not
//!   `密文格式无效`. `TrimSpace` runs on the whole ciphertext first (`kms.go:120`).
//! - **`version <= 0` is rejected after `Atoi`**, so `enc:v1:0:...` and `enc:v1:-1:...` are
//!   "密钥版本无效", while a non-numeric version and an overflowing one share the same message with
//!   the raw text echoed — `strconv.Atoi`'s own error is discarded upstream.
//!
//! # Why the Chinese error text is part of the port
//!
//! `api/kms.go` writes these errors into API responses, so `密文格式无效（期望
//! enc:v1:<版本>:<密钥ID>:<密文>）` and
//! `解密失败（密钥不匹配或密文被篡改）: cipher: message authentication failed` are output the
//! operator reads, including which wrapped stdlib sentence follows the colon.

use std::fmt;

use ring::aead;
use ring::rand::{SecureRandom, SystemRandom};

use crate::gob64;
use crate::session::{atoi, trim_space};

/// `cipherPrefix` (`kms.go:21`).
pub const CIPHER_PREFIX: &str = "enc:v1";

/// `crypto/cipher`'s `standardNonceSize`, i.e. `gcm.NonceSize()` for AES-GCM (`kms.go:87`).
pub const NONCE_SIZE: usize = 12;

/// `decodeMaterial`'s only acceptable key length (`kms.go:132`).
pub const KEY_SIZE: usize = 32;

/// Go's `crypto/cipher` panic sentence for a nonce that is not `gcm.NonceSize()` bytes.
///
/// Neither public entry point can reach it: `Encrypt` draws the nonce from `gcm.NonceSize()` and
/// `DecryptWith` slices a body already checked against it. Only the nonce-supplying test seam can,
/// which is why it is an error here rather than a panic — Go panics at this point, a panel crate
/// may not, and emitting a blob that was never authenticated would be far worse than failing.
const NONCE_LENGTH_MESSAGE: &str = "crypto/cipher: incorrect nonce length given to GCM";

/// The other `crypto/cipher` panic sentence reachable from `gcm.Seal`: an input past GCM's limit.
///
/// `ring` bounds a single seal at 2^31 bytes where Go bounds it at ~2^39, so a plaintext between the
/// two would succeed upstream and error here. Key material and `app_config` secrets are kilobytes,
/// not gigabytes, and an error is still the only sound response — the alternative is unauthenticated
/// ciphertext stored as if it were secret.
const MESSAGE_TOO_LARGE_MESSAGE: &str = "crypto/cipher: message too large for GCM";

/// A `kms` failure, carrying exactly the text `err.Error()` produces upstream.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KmsError {
    message: String,
}

impl KmsError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The text `api/kms.go` puts in the response `message` field.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for KmsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for KmsError {}

/// `kms.NewMaterial` (`kms.go:23-30`): 32 random bytes, `base64.StdEncoding`.
///
/// Not reproducible by construction — which is why the corpus pins the *decoding* side
/// ([`decode_material`]) and the wire format ([`encrypt_with`]) rather than these bytes.
pub fn new_material() -> Result<String, KmsError> {
    let mut material = [0u8; KEY_SIZE];
    fill_random(&mut material).map_err(|e| KmsError::new(format!("生成密钥材料失败: {e}")))?;
    Ok(gob64::std_encode(&material))
}

/// `kms.Encrypt` (`kms.go:37-62`) with a fresh nonce.
///
/// The order of the three failure sources is upstream's: material first, AEAD second, RNG third.
pub fn encrypt(
    material: &str,
    key_id: &str,
    version: i64,
    plaintext: &[u8],
) -> Result<String, KmsError> {
    let key = decode_material(material)?;
    let aead_key = Gcm::new(&key)?;
    let mut nonce = [0u8; NONCE_SIZE];
    fill_random(&mut nonce)
        .map_err(|e| KmsError::new(format!("生成 nonce 失败: {e}")))?;
    aead_key.seal(&nonce, key_id, version, plaintext)
}

/// `kms.Encrypt` with the nonce supplied, i.e. the same bytes minus the CSPRNG draw.
///
/// This exists so the wire format can be pinned against real Go output: `kms.Encrypt` takes its
/// nonce from `crypto/rand`, so a corpus of it would be a corpus of randomness. The harness
/// recovers Go's nonce from the produced ciphertext, re-seals with it and asserts the result is
/// byte-identical before recording anything, which is what makes the two functions interchangeable
/// as a fixture source.
pub fn encrypt_with(
    material: &str,
    key_id: &str,
    version: i64,
    plaintext: &[u8],
    nonce: &[u8],
) -> Result<String, KmsError> {
    let key = decode_material(material)?;
    let aead_key = Gcm::new(&key)?;
    aead_key.seal(nonce, key_id, version, plaintext)
}

/// `kms.DecryptWith` (`kms.go:64-100`).
///
/// `material_of` is `kmsMaterialFor(key)`: version → base64 material, `None` meaning "this version
/// has been deleted". The returned plaintext is bytes, because Go's `string` is a byte slice and
/// `kms.go:99` converts without checking UTF-8.
pub fn decrypt_with<F>(
    material_of: F,
    key_id: &str,
    ciphertext: &str,
) -> Result<(Vec<u8>, i64), KmsError>
where
    F: Fn(i64) -> Option<String>,
{
    let (version, sealed) = parse_ciphertext(ciphertext)?;
    let material = material_of(version).ok_or_else(|| {
        KmsError::new(format!(
            "密钥版本 {version} 的材料不可用（可能已被删除）"
        ))
    })?;
    let key = decode_material(&material)?;
    let aead_key = Gcm::new(&key)?;
    if sealed.len() < NONCE_SIZE {
        return Err(KmsError::new(format!(
            "密文长度不足（{} 字节 < nonce {NONCE_SIZE} 字节）",
            sealed.len()
        )));
    }
    aead_key.open(&sealed[..NONCE_SIZE], &sealed[NONCE_SIZE..], key_id, version)
}

/// `kms.parseCiphertext` (`kms.go:102-125`): version and the decoded binary body.
pub fn parse_ciphertext(ciphertext: &str) -> Result<(i64, Vec<u8>), KmsError> {
    let text = String::from_utf8_lossy(trim_space(ciphertext.as_bytes())).into_owned();
    let parts: Vec<&str> = splitn(&text, ':', 5);
    if parts.len() != 5 {
        return Err(KmsError::new(
            "密文格式无效（期望 enc:v1:<版本>:<密钥ID>:<密文>）",
        ));
    }
    if parts[0] != "enc" || parts[1] != "v1" {
        return Err(KmsError::new(format!(
            "不支持的密文版本：{}:{}",
            parts[0], parts[1]
        )));
    }
    let version = match atoi(parts[2].as_bytes()) {
        Some(v) if v > 0 => v,
        _ => {
            return Err(KmsError::new(format!(
                "密文中的密钥版本无效：{}",
                parts[2]
            )));
        }
    };
    let sealed = gob64::std_decode(parts[4].as_bytes())
        .map_err(|e| KmsError::new(format!("密文 base64 解码失败: {e}")))?;
    Ok((version, sealed))
}

/// `kms.decodeMaterial` (`kms.go:127-137`).
pub fn decode_material(material: &str) -> Result<Vec<u8>, KmsError> {
    let key = gob64::std_decode(trim_space(material.as_bytes()))
        .map_err(|e| KmsError::new(format!("密钥材料 base64 解码失败: {e}")))?;
    if key.len() != KEY_SIZE {
        return Err(KmsError::new(format!(
            "密钥材料长度必须是 32 字节（AES-256），实际 {} 字节",
            key.len()
        )));
    }
    Ok(key)
}

/// `kms.newGCM` (`kms.go:139-149`): `aes.NewCipher` then `cipher.NewGCM`.
struct Gcm(aead::LessSafeKey);

impl Gcm {
    /// Both of Go's failure branches are `key size` branches, and `decode_material` has already
    /// pinned the length at 32, so the only way to reach them is to call this directly with a
    /// different length — hence the message is Go's own (`crypto/aes.KeySizeError`) rather than a
    /// new one.
    fn new(key: &[u8]) -> Result<Self, KmsError> {
        let unbound = aead::UnboundKey::new(&aead::AES_256_GCM, key).map_err(|_| {
            KmsError::new(format!(
                "构造 AES 失败: crypto/aes: invalid key size {}",
                key.len()
            ))
        })?;
        Ok(Self(aead::LessSafeKey::new(unbound)))
    }

    /// `gcm.Seal(nonce, nonce, plaintext, aad)` (`kms.go:56-57`), i.e. `enc:v1:<version>:<keyID>:
    /// base64(nonce ‖ ciphertext ‖ tag)`.
    ///
    /// The nonce is a slice rather than an array because the test seam has to be able to hand over a
    /// wrong one and see Go's own refusal, not a silent truncation.
    fn seal(
        &self,
        input: &[u8],
        key_id: &str,
        version: i64,
        plaintext: &[u8],
    ) -> Result<String, KmsError> {
        let nonce = aead::Nonce::try_assume_unique_for_key(input)
            .map_err(|_| KmsError::new(NONCE_LENGTH_MESSAGE))?;
        let aad = associated_data(key_id, version);
        let mut body = plaintext.to_vec();
        let tag = self
            .0
            .seal_in_place_separate_tag(nonce, aead::Aad::from(&aad), &mut body)
            .map_err(|_| KmsError::new(MESSAGE_TOO_LARGE_MESSAGE))?;

        let mut sealed = Vec::with_capacity(input.len() + body.len() + tag_len());
        sealed.extend_from_slice(input);
        sealed.extend_from_slice(&body);
        sealed.extend_from_slice(tag.as_ref());
        Ok(format!(
            "{CIPHER_PREFIX}:{version}:{key_id}:{}",
            gob64::std_encode(&sealed)
        ))
    }

    /// `gcm.Open(nil, nonce, body, aad)` (`kms.go:92-96`), including the wrapped stdlib sentence.
    fn open(
        &self,
        nonce: &[u8],
        body: &[u8],
        key_id: &str,
        version: i64,
    ) -> Result<(Vec<u8>, i64), KmsError> {
        let nonce = aead::Nonce::try_assume_unique_for_key(nonce)
            .map_err(|_| KmsError::new(NONCE_LENGTH_MESSAGE))?;
        let aad = associated_data(key_id, version);
        let mut buf = body.to_vec();
        let opened = self
            .0
            .open_in_place(nonce, aead::Aad::from(&aad), &mut buf)
            .map_err(|_| {
                KmsError::new(
                    "解密失败（密钥不匹配或密文被篡改）: cipher: message authentication failed",
                )
            })?;
        Ok((opened.to_vec(), version))
    }
}

/// `gcm.Overhead()`, taken from ring's algorithm rather than a literal because a wrong tag length
/// changes the wire format without changing any error message.
fn tag_len() -> usize {
    aead::AES_256_GCM.tag_len()
}

/// `[]byte(fmt.Sprintf("%s|%s|%d", cipherPrefix, keyID, version))` (`kms.go:54`, `:91`).
fn associated_data(key_id: &str, version: i64) -> Vec<u8> {
    format!("{CIPHER_PREFIX}|{key_id}|{version}").into_bytes()
}

/// `strings.SplitN(s, sep, 5)`: at most `n` fields, the last one holding the remainder verbatim.
fn splitn(s: &str, sep: char, n: usize) -> Vec<&str> {
    let mut out = Vec::with_capacity(n);
    let mut rest = s;
    while out.len() + 1 < n {
        match rest.find(sep) {
            Some(i) => {
                out.push(&rest[..i]);
                rest = &rest[i + sep.len_utf8()..];
            }
            None => break,
        }
    }
    out.push(rest);
    out
}

/// `io.ReadFull(rand.Reader, b)`.
fn fill_random(bytes: &mut [u8]) -> Result<(), String> {
    SystemRandom::new()
        .fill(bytes)
        .map_err(|e| e.to_string())
}
