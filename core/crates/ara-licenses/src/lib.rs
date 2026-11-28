//! Device-bound license codes for paid add-ons (docs/ADDON_STORE_DESIGN.md).
//!
//! Flow: the customer pays manually (wallet transfer / Binance Pay), sends
//! the device id the app shows, and the owner issues a code with the
//! offline signing tool. The app verifies the code against the embedded
//! public key and the *local* device id — fully offline, no server.
//!
//! A code is `base64url(payload).base64url(Ed25519 signature)` where the
//! payload is `ara-license-v1 | device_id | addon_id | issued_unix | nonce`
//! plus an optional 6th field, `expires_unix` ("-" = lifetime). Duration is
//! per add-on from the store manifest, not fixed in code.
//! The pack-decryption key is derived from the code itself
//! (`derive_pack_key`), so an encrypted add-on pack is useless without a
//! valid code even though verification is offline.
//!
//! This crate contains the *owner-side* `issue` only so the signing tool
//! and tests can share it; the app never calls it.

use ara_core_api::{AraError, AraResult};
use base64::Engine;
use serde::{Deserialize, Serialize};

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::URL_SAFE_NO_PAD;
const FORMAT: &str = "ara-license-v1";

/// A verified license, as stored on the device (`licenses.json`). The code
/// itself is the secret: it is both the proof and the pack key material,
/// so the FFI layer keeps it out of this struct and the app stores it in
/// the Keystore-backed vault, like every other credential.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct License {
    pub device_id: String,
    pub addon_id: String,
    pub issued_unix: u64,
    /// None = lifetime (one-time purchase). The duration is the owner's
    /// decision per add-on, taken from the store manifest — not fixed here.
    #[serde(default)]
    pub expires_unix: Option<u64>,
}

impl License {
    pub fn expired(&self, now_unix: u64) -> bool {
        self.expires_unix.is_some_and(|e| now_unix >= e)
    }
}

fn payload(device_id: &str, addon_id: &str, issued_unix: u64, nonce: &str, expires_unix: Option<u64>) -> String {
    let exp = expires_unix.map(|e| e.to_string()).unwrap_or_else(|| "-".into());
    format!("{FORMAT}|{device_id}|{addon_id}|{issued_unix}|{nonce}|{exp}")
}

/// Owner-side: issues a code for (device, add-on) with the private key
/// (PKCS#8, from `ara_crypto::generate_keypair`).
pub fn issue(
    pkcs8_private: &[u8],
    device_id: &str,
    addon_id: &str,
    issued_unix: u64,
    nonce: &str,
    expires_unix: Option<u64>,
) -> AraResult<String> {
    let p = payload(device_id, addon_id, issued_unix, nonce, expires_unix);
    let sig = ara_crypto::sign(pkcs8_private, p.as_bytes())?;
    Ok(format!("{}.{}", B64.encode(p.as_bytes()), B64.encode(&sig)))
}

/// App-side: verifies a code for this device and add-on. Errors are
/// deliberately unspecific about *which* check failed beyond a static
/// string — a code carries no information worth echoing back.
pub fn verify(
    public_key: &[u8],
    code: &str,
    device_id: &str,
    addon_id: &str,
) -> AraResult<License> {
    let bad = || AraError::InvalidInput("invalid license code".into());
    let (p64, s64) = code.trim().split_once('.').ok_or_else(bad)?;
    let p = B64.decode(p64).map_err(|_| bad())?;
    let sig = B64.decode(s64).map_err(|_| bad())?;
    let p = String::from_utf8(p).map_err(|_| bad())?;
    if !ara_crypto::verify_signature(public_key, p.as_bytes(), &sig) {
        return Err(bad());
    }
    let parts: Vec<&str> = p.split('|').collect();
    if parts.len() != 6 || parts[0] != FORMAT {
        return Err(bad());
    }
    if parts[1] != device_id || parts[2] != addon_id {
        return Err(AraError::InvalidInput(
            "this code belongs to a different device or add-on".into(),
        ));
    }
    let issued_unix: u64 = parts[3].parse().map_err(|_| bad())?;
    let expires_unix = if parts[5] == "-" {
        None
    } else {
        Some(parts[5].parse().map_err(|_| bad())?)
    };
    Ok(License {
        device_id: device_id.into(),
        addon_id: addon_id.into(),
        issued_unix,
        expires_unix,
    })
}

/// Derives the AES-256-GCM key that seals an add-on pack from the license
/// code. The salt ships inside the (signed) pack header; it is not secret —
/// the code is. A buyer who shares a pack shares nothing usable, because
/// the key only exists for someone holding the code.
pub fn derive_pack_key(code: &str, salt: &[u8; ara_crypto::SALT_LEN]) -> ara_crypto::Key {
    ara_crypto::derive_key_from_passphrase(code.trim(), salt)
}

/// Owner-side: seals a pack's bytes with the key derived from `code`
/// (random salt prepended). Layout: `[salt(16) | ara_crypto::seal(...)]`.
pub fn seal_pack(code: &str, plaintext: &[u8]) -> AraResult<Vec<u8>> {
    let salt = ara_crypto::random_salt()?;
    let key = derive_pack_key(code, &salt);
    let mut out = salt.to_vec();
    out.extend(ara_crypto::seal(&key, plaintext)?);
    Ok(out)
}

/// App-side: opens a sealed pack with the verified code.
pub fn open_pack(code: &str, blob: &[u8]) -> AraResult<Vec<u8>> {
    if blob.len() < ara_crypto::SALT_LEN {
        return Err(AraError::InvalidInput("truncated pack".into()));
    }
    let (s, rest) = blob.split_at(ara_crypto::SALT_LEN);
    let mut salt = [0u8; ara_crypto::SALT_LEN];
    salt.copy_from_slice(s);
    ara_crypto::open(&derive_pack_key(code, &salt), rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keypair() -> (Vec<u8>, Vec<u8>) {
        ara_crypto::generate_keypair().unwrap()
    }

    #[test]
    fn roundtrip_and_binding() {
        let (sk, pk) = keypair();
        let code = issue(&sk, "device-1", "roles-pro", 1_700_000_000, "n1", None).unwrap();
        let lic = verify(&pk, &code, "device-1", "roles-pro").unwrap();
        assert_eq!(lic.addon_id, "roles-pro");
        assert_eq!(lic.issued_unix, 1_700_000_000);
        assert!(!lic.expired(u64::MAX));
        // Bound to the device and the add-on.
        assert!(verify(&pk, &code, "device-2", "roles-pro").is_err());
        assert!(verify(&pk, &code, "device-1", "knowledge-law").is_err());
        // Wrong key, tampering, junk.
        let (_sk2, pk2) = keypair();
        assert!(verify(&pk2, &code, "device-1", "roles-pro").is_err());
        assert!(verify(&pk, &code.replacen('a', "b", 1), "device-1", "roles-pro").is_err());
        assert!(verify(&pk, "not-a-code", "device-1", "roles-pro").is_err());
        assert!(verify(&pk, "", "device-1", "roles-pro").is_err());
    }

    #[test]
    fn expiry_field() {
        let (sk, pk) = keypair();
        let code = issue(&sk, "d", "a", 100, "n", Some(200)).unwrap();
        let lic = verify(&pk, &code, "d", "a").unwrap();
        assert!(!lic.expired(199));
        assert!(lic.expired(200));
        // A tampered expiry is just an invalid signature: edit the payload
        // (base64-decoded), re-encode, keep the original signature.
        let (p64, s64) = code.split_once('.').unwrap();
        let plain = String::from_utf8(B64.decode(p64).unwrap()).unwrap();
        let tampered = format!(
            "{}.{}",
            B64.encode((plain.strip_suffix("|200").unwrap().to_string() + "|9999999999").as_bytes()),
            s64
        );
        assert!(verify(&pk, &tampered, "d", "a").is_err());
    }

    #[test]
    fn pack_only_opens_with_the_code() {
        let (sk, _pk) = keypair();
        let code = issue(&sk, "d", "addon", 1, "n", None).unwrap();
        let other = issue(&sk, "d", "addon", 2, "n2", None).unwrap();
        let blob = seal_pack(&code, b"premium content").unwrap();
        assert_eq!(open_pack(&code, &blob).unwrap(), b"premium content");
        assert!(open_pack(&other, &blob).is_err());
        assert!(open_pack(&code, &blob[..blob.len() - 1]).is_err());
        assert!(open_pack(&code, b"short").is_err());
    }
}
