//! Chat history, encrypted at rest (AES-256-GCM via ara-crypto). The file is
//! written to a temp name and renamed so a crash never leaves half a file.

use ara_core_api::AraResult;
use ara_crypto::Key;
use std::path::{Path, PathBuf};

pub struct History {
    path: PathBuf,
    key: Key,
}

impl History {
    pub fn new(dir: &Path, key: Key) -> Self {
        Self {
            path: dir.join("chats.enc"),
            key,
        }
    }

    /// Plain JSON text of the saved chats, or `[]` when none / unreadable.
    pub fn load(&self) -> String {
        std::fs::read(&self.path)
            .ok()
            .and_then(|b| ara_crypto::open(&self.key, &b).ok())
            .and_then(|p| String::from_utf8(p).ok())
            .unwrap_or_else(|| "[]".to_string())
    }

    pub fn save(&self, json: &str) -> AraResult<()> {
        let blob = ara_crypto::seal(&self.key, json.as_bytes())?;
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, blob)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_ciphertext_hides_text() {
        let dir = std::env::temp_dir().join(format!("ara-hist-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let h = History::new(&dir, ara_crypto::generate_key().unwrap());
        assert_eq!(h.load(), "[]");
        h.save(r#"[{"t":"سر خاص"}]"#).unwrap();
        assert_eq!(h.load(), r#"[{"t":"سر خاص"}]"#);
        let raw = std::fs::read(dir.join("chats.enc")).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("خاص"));
        // Wrong key reads nothing.
        let other = History::new(&dir, ara_crypto::generate_key().unwrap());
        assert_eq!(other.load(), "[]");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
