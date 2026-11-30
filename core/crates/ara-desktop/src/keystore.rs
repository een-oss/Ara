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

pub fn load_or_create(dir: &Path) -> AraResult<Key> {
    let path = dir.join("chat.key");
    if let Ok(blob) = std::fs::read(&path) {
        let raw = unprotect(&blob)?;
        return raw
            .try_into()
            .map_err(|_| AraError::Internal("stored chat key has the wrong length".into()));
    }
    let key = ara_crypto::generate_key()?;
    let blob = protect(&key)?;
    write_private(&path, &blob)?;
    Ok(key)
}

#[cfg(windows)]
fn protect(data: &[u8]) -> AraResult<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let entropy = CRYPT_INTEGER_BLOB {
            cbData: ENTROPY.len() as u32,
            pbData: ENTROPY.as_ptr() as *mut u8,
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
fn unprotect(blob: &[u8]) -> AraResult<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: blob.len() as u32,
            pbData: blob.as_ptr() as *mut u8,
        };
        let entropy = CRYPT_INTEGER_BLOB {
            cbData: ENTROPY.len() as u32,
            pbData: ENTROPY.as_ptr() as *mut u8,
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
fn protect(data: &[u8]) -> AraResult<Vec<u8>> {
    let _ = ENTROPY;
    Ok(data.to_vec())
}

#[cfg(not(windows))]
fn unprotect(blob: &[u8]) -> AraResult<Vec<u8>> {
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
