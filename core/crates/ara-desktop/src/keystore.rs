//! Where the chat-encryption key lives.
//!
//! Windows: the 256-bit key is wrapped with DPAPI (`CryptProtectData`), so the
//! file on disk only opens for the same Windows user on the same machine.
//! Other OS (developer/test builds only): a key file with owner-only
//! permissions. That fallback is NOT a protection claim.

use ara_core_api::{AraError, AraResult};
use ara_crypto::Key;
use std::path::Path;

const ENTROPY: &[u8] = b"ara-desktop/chat-key/v1";

/// Entropy label for a provider API key, separate from the chat key so one blob
/// can never be opened as the other.
const PROVIDER_ENTROPY: &[u8] = b"ara-desktop/provider-key/v1";

/// Seal a secret for this OS user. Windows: DPAPI, so the bytes only open for
/// the same Windows user on the same machine. Other OS (developer builds): the
/// bytes come back unchanged and the caller stores them owner-only; that is
/// NOT a protection claim.
pub fn seal_secret(secret: &str) -> AraResult<Vec<u8>> {
    seal_secret_for(secret, PROVIDER_ENTROPY)
}

pub fn open_secret(blob: &[u8]) -> AraResult<String> {
    open_secret_for(blob, PROVIDER_ENTROPY)
}

/// Seal a secret under a purpose label. A blob sealed for one purpose (a
/// provider key, an account token) cannot be opened as another.
pub fn seal_secret_for(secret: &str, purpose: &[u8]) -> AraResult<Vec<u8>> {
    protect_with(secret.as_bytes(), purpose)
}

pub fn open_secret_for(blob: &[u8], purpose: &[u8]) -> AraResult<String> {
    let raw = unprotect_with(blob, purpose)?;
    String::from_utf8(raw).map_err(|_| AraError::Internal("stored secret is not text".into()))
}

/// Write a sealed secret next to the app's other private files.
pub fn save_secret(path: &Path, secret: &str) -> AraResult<()> {
    save_secret_for(path, secret, PROVIDER_ENTROPY)
}

pub fn save_secret_for(path: &Path, secret: &str, purpose: &[u8]) -> AraResult<()> {
    write_private(path, &seal_secret_for(secret, purpose)?)
}

/// The secret at `path`, or None when nothing is stored there yet.
pub fn load_secret(path: &Path) -> AraResult<Option<String>> {
    load_secret_for(path, PROVIDER_ENTROPY)
}

pub fn load_secret_for(path: &Path, purpose: &[u8]) -> AraResult<Option<String>> {
    match std::fs::read(path) {
        Ok(blob) => Ok(Some(open_secret_for(&blob, purpose)?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn load_or_create(dir: &Path) -> AraResult<Key> {
    let path = dir.join("chat.key");
    if let Ok(blob) = std::fs::read(&path) {
        let raw = unprotect_with(&blob, ENTROPY)?;
        return raw
            .try_into()
            .map_err(|_| AraError::Internal("stored chat key has the wrong length".into()));
    }
    let key = ara_crypto::generate_key()?;
    let blob = protect_with(&key, ENTROPY)?;
    write_private(&path, &blob)?;
    Ok(key)
}

#[cfg(windows)]
fn protect_with(data: &[u8], entropy_label: &[u8]) -> AraResult<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let entropy = CRYPT_INTEGER_BLOB {
            cbData: entropy_label.len() as u32,
            pbData: entropy_label.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        let ok = CryptProtectData(
            &input,
            std::ptr::null(),
            &entropy,
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut out,
        );
        if ok == 0 {
            return Err(AraError::Internal("DPAPI protect failed".into()));
        }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Ok(v)
    }
}

#[cfg(windows)]
fn unprotect_with(blob: &[u8], entropy_label: &[u8]) -> AraResult<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: blob.len() as u32,
            pbData: blob.as_ptr() as *mut u8,
        };
        let entropy = CRYPT_INTEGER_BLOB {
            cbData: entropy_label.len() as u32,
            pbData: entropy_label.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        let ok = CryptUnprotectData(
            &input,
            std::ptr::null_mut(),
            &entropy,
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut out,
        );
        if ok == 0 {
            return Err(AraError::Internal(
                "DPAPI could not open the chat key (different Windows user or machine?)".into(),
            ));
        }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Ok(v)
    }
}

#[cfg(not(windows))]
fn protect_with(data: &[u8], entropy_label: &[u8]) -> AraResult<Vec<u8>> {
    let _ = entropy_label;
    Ok(data.to_vec())
}

#[cfg(not(windows))]
fn unprotect_with(blob: &[u8], entropy_label: &[u8]) -> AraResult<Vec<u8>> {
    let _ = entropy_label;
    Ok(blob.to_vec())
}

fn write_private(path: &Path, data: &[u8]) -> AraResult<()> {
    std::fs::write(path, data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sealed_secret_opens_again_and_is_not_the_plain_text() {
        let blob = seal_secret("sk-test-123").unwrap();
        assert_eq!(open_secret(&blob).unwrap(), "sk-test-123");
        #[cfg(windows)]
        assert_ne!(blob, b"sk-test-123".to_vec());
    }

    #[test]
    fn saved_secret_is_owner_only_and_absent_reads_as_none() {
        let dir = std::env::temp_dir().join(format!("ara-secret-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("provider.key");
        assert!(load_secret(&path).unwrap().is_none());
        save_secret(&path, "sk-live-xyz").unwrap();
        assert_eq!(load_secret(&path).unwrap().as_deref(), Some("sk-live-xyz"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
