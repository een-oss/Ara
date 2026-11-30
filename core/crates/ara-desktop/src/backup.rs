//! Portable backups, sealed in memory. Never writes plaintext staging files or
//! exports a machine-bound DPAPI key. Desktop format ARAD1 is distinct from ARAB.
use ara_core_api::{AraError, AraResult};
use std::path::Path;
const MAGIC: &[u8] = b"ARAD1";
const MAX: u64 = 64 * 1024 * 1024;

pub fn export(path: &Path, pass: &str, chats: &str, settings: &str, tasks: &str) -> AraResult<()> {
    if pass.chars().count() < 12 {
        return Err(AraError::InvalidInput(
            "Use a passphrase of at least 12 characters".into(),
        ));
    }
    let payload =
        serde_json::json!({"chats": chats, "settings": settings, "tasks": tasks}).to_string();
    if payload.len() as u64 > MAX - 1024 {
        return Err(AraError::InvalidInput("Backup exceeds 64 MiB".into()));
    }
    let salt = ara_crypto::random_salt()?;
    let key = ara_crypto::derive_key_from_passphrase(pass, &salt);
    let ciphertext = ara_crypto::seal(&key, payload.as_bytes())?;
    use std::io::Write;
    // Never silently overwrite an existing file; owner-only on developer Unix builds.
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(MAGIC)?;
    file.write_all(&salt)?;
    file.write_all(&ciphertext)?;
    file.sync_all()?;
    Ok(())
}

/// What a path held before a restore touched it.
enum Prior {
    Missing,
    File(Vec<u8>),
    Dir(Vec<(String, Vec<u8>)>),
}

/// Copies of ARA's live stores taken before a restore writes anything, so a
/// restore that fails half way puts the previous state back instead of leaving
/// chats, tasks and settings from different points in time.
pub struct Snapshot {
    entries: Vec<(std::path::PathBuf, Prior)>,
    /// On-disk copy of the same state, kept until the restore succeeds, so a
    /// rollback that itself fails still leaves the previous data recoverable.
    recovery: std::path::PathBuf,
}

impl Snapshot {
    pub fn take(paths: &[std::path::PathBuf], recovery: &Path) -> AraResult<Self> {
        let mut entries = Vec::new();
        for path in paths {
            let prior = if path.is_dir() {
                let mut files = Vec::new();
                for entry in std::fs::read_dir(path)? {
                    let entry = entry?;
                    if entry.file_type()?.is_file() {
                        files.push((
                            entry.file_name().to_string_lossy().to_string(),
                            std::fs::read(entry.path())?,
                        ));
                    }
                }
                Prior::Dir(files)
            } else {
                match std::fs::read(path) {
                    Ok(bytes) => Prior::File(bytes),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Prior::Missing,
                    Err(e) => return Err(e.into()),
                }
            };
            entries.push((path.clone(), prior));
        }
        let guard = Self {
            entries,
            recovery: recovery.to_path_buf(),
        };
        guard.write_recovery()?;
        Ok(guard)
    }

    /// Path the user can point at if a restore fails and cannot be undone.
    pub fn recovery_dir(&self) -> &Path {
        &self.recovery
    }

    fn write_recovery(&self) -> AraResult<()> {
        // A copy left behind by an earlier failed rollback is the only way back
        // to that data: never overwrite it silently.
        if self.recovery.exists() {
            let used = std::fs::read_dir(&self.recovery)?.next().is_some();
            if used {
                return Err(AraError::InvalidInput(format!(
                    "an earlier restore left a recovery copy in {}; move or delete it before restoring again",
                    self.recovery.display()
                )));
            }
        }
        std::fs::create_dir_all(&self.recovery)?;
        restrict(&self.recovery, true)?;
        for (path, prior) in &self.entries {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "store".into());
            match prior {
                Prior::Missing => {}
                Prior::File(bytes) => {
                    let copy = self.recovery.join(&name);
                    std::fs::write(&copy, bytes)?;
                    restrict(&copy, false)?;
                }
                Prior::Dir(files) => {
                    let dir = self.recovery.join(&name);
                    std::fs::create_dir_all(&dir)?;
                    restrict(&dir, true)?;
                    for (file, bytes) in files {
                        let copy = dir.join(file);
                        std::fs::write(&copy, bytes)?;
                        restrict(&copy, false)?;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn rollback(self) -> AraResult<()> {
        for (path, prior) in self.entries {
            match prior {
                Prior::Missing => {
                    if path.is_dir() {
                        let _ = std::fs::remove_dir_all(&path);
                    } else {
                        let _ = std::fs::remove_file(&path);
                    }
                }
                Prior::File(bytes) => std::fs::write(&path, bytes)?,
                Prior::Dir(files) => {
                    if path.exists() {
                        std::fs::remove_dir_all(&path)?;
                    }
                    std::fs::create_dir_all(&path)?;
                    for (name, bytes) in files {
                        std::fs::write(path.join(name), bytes)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// The restore succeeded: drop the recovery copy.
    pub fn keep(self) {
        let _ = std::fs::remove_dir_all(&self.recovery);
    }
}

/// Recovery copies hold the same bytes as the live stores (encrypted stores stay
/// encrypted), so they get the same owner-only access on Unix.
#[cfg(unix)]
fn restrict(path: &Path, dir: bool) -> AraResult<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = if dir { 0o700 } else { 0o600 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
    Ok(())
}
#[cfg(not(unix))]
fn restrict(_: &Path, _: bool) -> AraResult<()> {
    // Windows ACLs are not applied here; the desktop build is unverified there.
    Ok(())
}

pub fn restore(path: &Path, pass: &str) -> AraResult<(String, String, Option<String>)> {
    use std::io::Read;
    let file = std::fs::File::open(path)?;
    let mut archive = Vec::new();
    file.take(MAX + 1).read_to_end(&mut archive)?;
    if archive.len() as u64 > MAX {
        return Err(AraError::InvalidInput("Backup exceeds 64 MiB".into()));
    }
    let header = MAGIC.len() + ara_crypto::SALT_LEN;
    if archive.len() <= header || !archive.starts_with(MAGIC) {
        return Err(AraError::InvalidInput("Not an ARA desktop backup".into()));
    }
    let salt = archive[MAGIC.len()..header]
        .try_into()
        .expect("salt length");
    let key = ara_crypto::derive_key_from_passphrase(pass, &salt);
    let payload = ara_crypto::open(&key, &archive[header..])?;
    let data: serde_json::Value =
        serde_json::from_slice(&payload).map_err(|e| AraError::InvalidInput(e.to_string()))?;
    let chats = data["chats"]
        .as_str()
        .ok_or_else(|| AraError::InvalidInput("Missing chats".into()))?;
    let settings = data["settings"]
        .as_str()
        .ok_or_else(|| AraError::InvalidInput("Missing settings".into()))?;
    let v: serde_json::Value =
        serde_json::from_str(chats).map_err(|e| AraError::InvalidInput(e.to_string()))?;
    if !v.is_array() {
        return Err(AraError::InvalidInput("Invalid chat data".into()));
    }
    if !serde_json::from_str::<serde_json::Value>(settings)
        .map_err(|e| AraError::InvalidInput(e.to_string()))?
        .is_object()
    {
        return Err(AraError::InvalidInput("Invalid settings".into()));
    }
    let tasks = data["tasks"].as_str().map(str::to_string);
    Ok((chats.into(), settings.into(), tasks))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_roundtrip_and_wrong_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("archive.arad");
        export(
            &file,
            "test-only passphrase",
            "[]",
            "{\"lang\":\"ar\"}",
            "{\"missions\":\"private task goal\"}",
        )
        .unwrap();
        // The archive is sealed: neither chat text, settings nor task goals sit in it in the clear.
        let raw = std::fs::read(&file).unwrap();
        let text = String::from_utf8_lossy(&raw);
        assert!(!text.contains("private task goal"));
        assert!(!text.contains("lang"));
        let (c, s, t) = restore(&file, "test-only passphrase").unwrap();
        assert!(t.unwrap_or_default().contains("private task goal"));
        assert_eq!(c, "[]");
        assert!(s.contains("ar"));
        assert!(restore(&file, "wrong passphrase").is_err());
        assert!(export(&file, "test-only passphrase", "[]", "{}", "{}").is_err());
    }
    #[test]
    fn snapshot_puts_the_previous_stores_back() {
        let dir = tempfile::tempdir().unwrap();
        let chats = dir.path().join("chats.enc");
        let settings = dir.path().join("settings.json");
        let missions = dir.path().join("missions");
        std::fs::create_dir(&missions).unwrap();
        std::fs::write(&chats, b"old chats").unwrap();
        std::fs::write(&settings, b"{\"lang\":\"ar\"}").unwrap();
        std::fs::write(missions.join("m1.json"), b"old mission").unwrap();
        let recovery = dir.path().join("recovery");
        let guard = Snapshot::take(
            &[chats.clone(), settings.clone(), missions.clone()],
            &recovery,
        )
        .unwrap();
        assert_eq!(
            std::fs::read(recovery.join("chats.enc")).unwrap(),
            b"old chats"
        );
        // A restore that replaced two stores and added a third file.
        std::fs::write(&chats, b"new chats").unwrap();
        std::fs::write(missions.join("m1.json"), b"new mission").unwrap();
        std::fs::write(missions.join("m2.json"), b"half written").unwrap();
        std::fs::remove_file(&settings).unwrap();
        guard.rollback().unwrap();
        assert_eq!(std::fs::read(&chats).unwrap(), b"old chats");
        assert_eq!(
            std::fs::read(&settings).unwrap(),
            b"{\"lang\":\"ar\"}".to_vec()
        );
        let names: Vec<String> = std::fs::read_dir(&missions)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["m1.json".to_string()]);
        assert_eq!(
            std::fs::read(missions.join("m1.json")).unwrap(),
            b"old mission"
        );
    }

    #[test]
    fn recovery_copy_survives_a_failed_rollback() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        std::fs::create_dir(&home).unwrap();
        let chats = home.join("chats.enc");
        std::fs::write(&chats, b"old chats").unwrap();
        let recovery = dir.path().join("recovery");
        let guard = Snapshot::take(&[chats.clone()], &recovery).unwrap();
        // A restore that half wrote, then a store that cannot be written back.
        std::fs::remove_file(&chats).unwrap();
        std::fs::create_dir(&chats).unwrap();
        let rolled_back = guard.rollback();
        assert!(rolled_back.is_err(), "rollback should have failed here");
        // The previous data is still on disk, and the guard did not delete it.
        assert_eq!(
            std::fs::read(recovery.join("chats.enc")).unwrap(),
            b"old chats"
        );
    }

    #[cfg(unix)]
    #[test]
    fn recovery_copy_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let chats = dir.path().join("chats.enc");
        std::fs::write(&chats, b"sealed bytes").unwrap();
        let missions = dir.path().join("missions");
        std::fs::create_dir(&missions).unwrap();
        std::fs::write(missions.join("m1.json"), b"sealed mission").unwrap();
        let recovery = dir.path().join("recovery");
        let _guard = Snapshot::take(&[chats, missions], &recovery).unwrap();
        let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&recovery), 0o700);
        assert_eq!(mode(&recovery.join("chats.enc")), 0o600);
        assert_eq!(mode(&recovery.join("missions")), 0o700);
        assert_eq!(mode(&recovery.join("missions").join("m1.json")), 0o600);
    }

    #[test]
    fn stale_recovery_copy_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let chats = dir.path().join("chats.enc");
        std::fs::write(&chats, b"current").unwrap();
        let recovery = dir.path().join("recovery");
        std::fs::create_dir(&recovery).unwrap();
        std::fs::write(recovery.join("chats.enc"), b"only copy of older data").unwrap();
        let attempt = Snapshot::take(&[chats], &recovery);
        assert!(
            attempt.is_err(),
            "a used recovery copy must block a new restore"
        );
        assert_eq!(
            std::fs::read(recovery.join("chats.enc")).unwrap(),
            b"only copy of older data"
        );
    }

    #[test]
    fn rejects_tamper_and_short_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.arad");
        assert!(export(&file, "short", "[]", "{}", "{}").is_err());
        export(&file, "test-only passphrase", "[]", "{}", "{}").unwrap();
        let mut bytes = std::fs::read(&file).unwrap();
        let i = bytes.len() - 1;
        bytes[i] ^= 1;
        std::fs::write(&file, bytes).unwrap();
        assert!(restore(&file, "test-only passphrase").is_err());
    }
}
