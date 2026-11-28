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


// ---------------------------------------------------------------- manifest

/// One add-on in the store catalog (addons/manifest.json in the repo,
/// fetched over HTTPS). Prices are per tier so the owner can edit them
/// without an app update; `duration_days` absent = lifetime license.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddonEntry {
    pub id: String,
    pub kind: String, // "roles" | "knowledge" | "business" | "model"
    pub name_ar: String,
    pub name_en: String,
    pub desc_ar: String,
    pub desc_en: String,
    pub version: u32,
    /// "available" | "coming_soon" - coming_soon packs are listed but not
    /// purchasable yet (no pack URL).
    pub status: String,
    #[serde(default)]
    pub duration_days: Option<u32>,
    pub price_egp_eg: u32,
    pub price_usd_low: String,
    pub price_usd_mid: String,
    pub price_usd_high: String,
    #[serde(default)]
    pub pack_url: Option<String>,
    #[serde(default)]
    pub pack_bytes: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub addons: Vec<AddonEntry>,
}

/// Manifest schema versions this build can read. Newer manifests only ever
/// ADD optional fields (serde ignores the unknown ones), so every version up
/// to the newest one we know stays readable; anything higher is genuinely
/// unknown and refused rather than silently misread.
///
/// History: 1 = first store catalog, 2 = 16 add-ons with device tiers
/// (min_ram_gb/min_free_mb), 3 = catalog cut to 10 add-ons with `order`.
pub const MAX_SUPPORTED_MANIFEST_VERSION: u32 = 3;

pub fn parse_manifest(json: &str) -> AraResult<Manifest> {
    let m: Manifest = serde_json::from_str(json)
        .map_err(|_| AraError::InvalidInput("bad add-ons manifest".into()))?;
    // 2026-11-28 bug: this used to require exactly version 1 while main
    // already served version 3, so every refresh failed and the store fell
    // back to an empty cache - the store looked empty on every device.
    if m.version == 0 || m.version > MAX_SUPPORTED_MANIFEST_VERSION {
        return Err(AraError::InvalidInput("unsupported manifest version".into()));
    }
    for a in &m.addons {
        if a.id.is_empty()
            || !a.id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(AraError::InvalidInput("bad add-on id in manifest".into()));
        }
    }
    Ok(m)
}

/// Fetches the catalog. Refused before any socket under strict offline,
/// exactly like account validation.
pub fn fetch_manifest(
    url: &str,
    policy: ara_cloud::NetworkPolicy,
    public_key: &[u8],
) -> AraResult<Manifest> {
    if matches!(policy, ara_cloud::NetworkPolicy::StrictOffline) {
        return Err(AraError::Unsupported(
            "strict offline mode is on: no network request was attempted".into(),
        ));
    }
    if !url.starts_with("https://") {
        return Err(AraError::InvalidInput("manifest URL must be https".into()));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(8)))
        .timeout_recv_response(Some(std::time::Duration::from_secs(10)))
        .user_agent("ARA/0.1")
        .build()
        .into();
    let body = agent
        .get(url)
        .call()
        .map_err(|_| AraError::Io("could not fetch the add-ons catalog".into()))?
        .into_body()
        .read_to_string()
        .map_err(|_| AraError::Io("could not read the add-ons catalog".into()))?;
    verify_manifest_signature(&agent, &body, url, public_key)?;
    parse_manifest(&body)
}

/// Store spec A3: conditional refresh. Sends If-None-Match with the last
/// ETag; on 304 returns None and the caller keeps its cached catalog.
/// Ok(Some((manifest, etag))) on a fresh, verified catalog.
pub fn fetch_manifest_if_changed(
    url: &str,
    policy: ara_cloud::NetworkPolicy,
    public_key: &[u8],
    etag: Option<&str>,
) -> AraResult<Option<(Manifest, String)>> {
    if matches!(policy, ara_cloud::NetworkPolicy::StrictOffline) {
        return Err(AraError::Unsupported(
            "strict offline mode is on: no network request was attempted".into(),
        ));
    }
    if !url.starts_with("https://") {
        return Err(AraError::InvalidInput("manifest URL must be https".into()));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(8)))
        .timeout_recv_response(Some(std::time::Duration::from_secs(10)))
        .user_agent("ARA/0.1")
        .build()
        .into();
    let mut req = agent.get(url);
    if let Some(tag) = etag {
        if !tag.is_empty() {
            req = req.header("If-None-Match", tag);
        }
    }
    let resp = match req.call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(304)) => return Ok(None),
        Err(_) => return Err(AraError::Io("could not fetch the add-ons catalog".into())),
    };
    let new_etag = resp
        .headers()
        .get("ETag")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let body = resp
        .into_body()
        .read_to_string()
        .map_err(|_| AraError::Io("could not read the add-ons catalog".into()))?;
    verify_manifest_signature(&agent, &body, url, public_key)?;
    Ok(Some((parse_manifest(&body)?, new_etag)))
}

/// Store spec A2: the catalog is verified against a detached Ed25519
/// signature (`<url>.sig`, hex) with the owner's pinned public key before
/// it is parsed. An INVALID signature is refused outright (callers keep
/// the last valid cached catalog). Until the owner publishes a signature
/// the catalog is accepted unverified - payment details may only ever
/// come from a verified manifest, and none exist yet (owner decision).
fn verify_manifest_signature(
    agent: &ureq::Agent,
    body: &str,
    url: &str,
    public_key: &[u8],
) -> AraResult<()> {
    let sig_url = format!("{url}.sig");
    let sig_hex = match agent.get(&sig_url).call() {
        Ok(resp) => resp
            .into_body()
            .read_to_string()
            .map_err(|_| AraError::Io("could not read the catalog signature".into()))?,
        Err(_) => return Ok(()), // unsigned catalog: tolerated until signing ships
    };
    let sig_hex = sig_hex.trim();
    let sig: Result<Vec<u8>, _> = (0..sig_hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&sig_hex[i..i + 2], 16))
        .collect();
    let sig = sig.map_err(|_| AraError::InvalidInput("catalog signature is not hex".into()))?;
    if !ara_crypto::verify_signature(public_key, body.as_bytes(), &sig) {
        return Err(AraError::InvalidInput(
            "catalog could not be verified".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keypair() -> (Vec<u8>, Vec<u8>) {
        ara_crypto::generate_keypair().unwrap()
    }

    #[test]
    fn manifest_versions_1_to_3_parse_and_newer_is_refused() {
        let entry = r#"{"id":"a","kind":"roles","name_ar":"أ","name_en":"a","desc_ar":"ب","desc_en":"b","version":1,"status":"coming_soon","price_egp_eg":50,"price_usd_low":"2.99","price_usd_mid":"4.99","price_usd_high":"7.99"}"#;
        for v in 1..=MAX_SUPPORTED_MANIFEST_VERSION {
            let json = format!(r#"{{"version":{v},"addons":[{entry}]}}"#);
            let m = parse_manifest(&json).unwrap_or_else(|_| panic!("version {v} must parse"));
            assert_eq!(m.addons.len(), 1);
        }
        // Unknown future schema: refuse, never guess.
        let future = format!(
            r#"{{"version":{},"addons":[{entry}]}}"#,
            MAX_SUPPORTED_MANIFEST_VERSION + 1
        );
        assert!(parse_manifest(&future).is_err());
        assert!(parse_manifest(r#"{"version":0,"addons":[]}"#).is_err());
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
