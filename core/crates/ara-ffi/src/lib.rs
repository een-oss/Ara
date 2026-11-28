//! Kotlin/Android bridge (UniFFI).
//!
//! G1 decision: structured data crosses the boundary as JSON strings whose
//! schema is owned by the core crates (serde). This keeps the core crates free
//! of FFI dependencies and avoids mirroring every type. Errors are typed.
//! Streaming (chat tokens, download progress) uses UniFFI callback interfaces;
//! the stateful API is the [`core::AraCore`] object.

pub mod activity_log;
pub mod conversations;
pub mod core;

use ara_core_api::AraError;
use ara_device_profiler::HostHints;
use ara_model_registry::ModelRegistry;
use ara_model_selector::{Benchmark, ModelSelector, SelectionRequest};
use std::path::Path;

uniffi::setup_scaffolding!();

// Field is `detail`, not `message`: a `message` field clashes with
// `Throwable.message` in the generated Kotlin (found by compiling the bindings).
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    #[error("{detail}")]
    InvalidInput { detail: String },
    #[error("{detail}")]
    Unsupported { detail: String },
    #[error("{detail}")]
    Io { detail: String },
    #[error("{detail}")]
    Internal { detail: String },
    #[error("cancelled")]
    Cancelled,
}

impl From<AraError> for FfiError {
    fn from(e: AraError) -> Self {
        let detail = e.to_string();
        match e {
            AraError::InvalidInput(_) | AraError::NotFound(_) => FfiError::InvalidInput { detail },
            AraError::Unsupported(_) | AraError::InsufficientResources(_) => {
                FfiError::Unsupported { detail }
            }
            AraError::Io(_) => FfiError::Io { detail },
            AraError::Cancelled => FfiError::Cancelled,
            AraError::Internal(_) => FfiError::Internal { detail },
        }
    }
}

pub(crate) fn parse<T: serde::de::DeserializeOwned>(what: &str, json: &str) -> Result<T, FfiError> {
    serde_json::from_str(json).map_err(|e| FfiError::InvalidInput {
        detail: format!("{what}: {e}"),
    })
}

pub(crate) fn to_json<T: serde::Serialize>(v: &T) -> Result<String, FfiError> {
    serde_json::to_string(v).map_err(|e| FfiError::Internal {
        detail: e.to_string(),
    })
}

/// Version of the core library, for diagnostics.
#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Returns a `DeviceProfile` JSON. `hints_json` is a `HostHints` JSON
/// (may be `"{}"`), filled by Kotlin from Android APIs.
#[uniffi::export]
pub fn collect_device_profile(model_dir: String, hints_json: String) -> Result<String, FfiError> {
    let hints: HostHints = parse("hints", &hints_json)?;
    let profile = ara_device_profiler::collect(Path::new(&model_dir), hints)?;
    to_json(&profile)
}

/// Owner-side admin (the separate ARA Admin app): generates a fresh
/// licensing keypair as `{"private_hex","public_hex"}` JSON. The customer
/// app never calls this; knowing the function exists is useless without
/// the owner's private key, which is created and kept only on the owner's
/// device.
#[uniffi::export]
pub fn admin_genkey() -> Result<String, FfiError> {
    let (sk, pk) = ara_crypto::generate_keypair()?;
    to_json(&serde_json::json!({
        "private_hex": hex::encode(sk),
        "public_hex": hex::encode(pk),
    }))
}

/// Owner-side admin: issues a device-bound license code. `days` = 0 means
/// a lifetime license (roles/fixed packs); knowledge packs pass e.g. 365.
#[uniffi::export]
pub fn admin_issue(
    private_hex: String,
    device_id: String,
    addon_id: String,
    days: u32,
) -> Result<String, FfiError> {
    let raw = hex::decode(private_hex.trim())
        .map_err(|e| AraError::InvalidInput(format!("private key is not hex: {e}")))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| AraError::Internal(e.to_string()))?
        .as_secs();
    let expires = if days == 0 { None } else { Some(now + days as u64 * 86_400) };
    let nonce_raw = ara_crypto::generate_key()?;
    let nonce = hex::encode(&nonce_raw[..8]);
    Ok(ara_licenses::issue(&raw, &device_id, &addon_id, now, &nonce, expires)?)
}

/// Owner-side admin: seals an add-on pack's plaintext with the license code
/// the owner just issued for a buyer. The same code that activates the
/// add-on on the buyer's device is the pack's key material: no code, no
/// open. Only the admin app calls this, right after `admin_issue`.
#[uniffi::export]
pub fn admin_seal_pack(code: String, plaintext: Vec<u8>) -> Result<Vec<u8>, FfiError> {
    Ok(ara_licenses::seal_pack(&code, &plaintext)?)
}

/// Validates a catalog and returns the number of models in it.
#[uniffi::export]
pub fn validate_catalog(catalog_json: String) -> Result<u32, FfiError> {
    Ok(ModelRegistry::from_json(&catalog_json)?.len() as u32)
}

/// Returns a `SelectionResult` JSON.
#[uniffi::export]
pub fn select_models(
    catalog_json: String,
    device_json: String,
    request_json: String,
    benchmarks_json: String,
) -> Result<String, FfiError> {
    let reg = ModelRegistry::from_json(&catalog_json)?;
    let device = parse("device", &device_json)?;
    let req: SelectionRequest = parse("request", &request_json)?;
    let benches: Vec<Benchmark> = parse("benchmarks", &benchmarks_json)?;
    to_json(&ModelSelector::default().select(reg.iter(), &device, &req, &benches))
}

#[cfg(test)]
mod admin_tests {
    #[test]
    fn admin_seal_pack_roundtrips_with_issued_code() {
        let j: serde_json::Value =
            serde_json::from_str(&super::admin_genkey().unwrap()).unwrap();
        let sk = j["private_hex"].as_str().unwrap().to_string();
        let code = super::admin_issue(sk, "dev1".into(), "study-assistant".into(), 0).unwrap();
        let sealed = super::admin_seal_pack(code.clone(), br#"{"kind":"roles"}"#.to_vec()).unwrap();
        assert!(sealed != br#"{"kind":"roles"}"#.to_vec());
        let plain = ara_licenses::open_pack(&code, &sealed).unwrap();
        assert_eq!(plain, br#"{"kind":"roles"}"#.to_vec());
        // A different code cannot open it.
        let other = super::admin_issue(
            serde_json::from_str::<serde_json::Value>(&super::admin_genkey().unwrap()).unwrap()
                ["private_hex"].as_str().unwrap().to_string(),
            "dev2".into(), "study-assistant".into(), 0,
        ).unwrap();
        assert!(ara_licenses::open_pack(&other, &sealed).is_err());
    }

    #[test]
    fn admin_issue_roundtrip() {
        let kp: serde_json::Value =
            serde_json::from_str(&super::admin_genkey().unwrap()).unwrap();
        let sk = kp["private_hex"].as_str().unwrap().to_string();
        let pk = hex::decode(kp["public_hex"].as_str().unwrap()).unwrap();
        // Lifetime code verifies for the right device + add-on.
        let code = super::admin_issue(sk.clone(), "dev1".into(), "study-assistant".into(), 0).unwrap();
        let lic = ara_licenses::verify(&pk, &code, "dev1", "study-assistant").unwrap();
        assert_eq!(lic.addon_id, "study-assistant");
        assert!(lic.expires_unix.is_none());
        // Wrong device or wrong add-on is rejected.
        assert!(ara_licenses::verify(&pk, &code, "dev2", "study-assistant").is_err());
        assert!(ara_licenses::verify(&pk, &code, "dev1", "pro-model").is_err());
        // Timed code carries the expiry.
        let code2 = super::admin_issue(sk, "dev1".into(), "knowledge-law-eg".into(), 365).unwrap();
        let lic2 = ara_licenses::verify(&pk, &code2, "dev1", "knowledge-law-eg").unwrap();
        assert!(lic2.expires_unix.is_some());
        // Bad key material is rejected.
        assert!(super::admin_issue("zz".into(), "dev1".into(), "x".into(), 0).is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ara_model_registry::fixtures::spec;

    #[test]
    fn end_to_end_through_json_boundary() {
        let mut reg = ModelRegistry::new();
        reg.insert(spec("small", 0.5, 300)).unwrap();
        let catalog = reg.to_json();
        assert_eq!(validate_catalog(catalog.clone()).unwrap(), 1);

        let dir = std::env::temp_dir().to_string_lossy().to_string();
        let device = collect_device_profile(dir, "{}".into()).unwrap();
        let req = r#"{"mode":"automatic","capability":"chat","language":"ar","context":1024}"#;
        let out = select_models(catalog, device, req.into(), "[]".into()).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(v["candidates"].is_array());
        assert_eq!(v["effective_mode"], "automatic");
    }

    #[test]
    fn malformed_json_is_a_typed_error() {
        let err = select_models("{".into(), "{}".into(), "{}".into(), "[]".into()).unwrap_err();
        assert!(matches!(err, FfiError::InvalidInput { .. }));
    }
}
