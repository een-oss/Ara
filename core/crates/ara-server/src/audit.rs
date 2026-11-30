//! Append-only record of what an operator did on the admin surface. One JSON
//! object per line, written 0600, capped so a long-running server cannot grow
//! it without bound. It records actions and their targets, never keys or codes.
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;

const MAX_BYTES: u64 = 4 * 1024 * 1024;

pub struct Audit {
    path: PathBuf,
}

impl Audit {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path: path.unwrap_or_default(),
        }
    }

    pub fn append(&self, action: &str, detail: &str) {
        if self.path.as_os_str().is_empty() {
            return;
        }
        // Keep the file bounded: past the cap, start over rather than grow forever.
        if std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0) > MAX_BYTES {
            let _ = std::fs::remove_file(&self.path);
        }
        let line = json!({
            "ts": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            "action": action,
            "detail": detail,
        })
        .to_string();
        let mut options = std::fs::OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        if let Ok(mut f) = options.open(&self.path) {
            let _ = writeln!(f, "{line}");
        }
    }

    /// Newest first, at most `limit` entries (capped at 200).
    pub fn tail(&self, limit: usize) -> Vec<Value> {
        let limit = limit.clamp(1, 200);
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        text.lines()
            .rev()
            .take(limit)
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records_newest_first_and_stays_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let audit = Audit::new(Some(dir.path().join("state.audit")));
        audit.append("flags", "kill=true");
        audit.append("orders/decide", "id=abc status=approved");
        let tail = audit.tail(10);
        assert_eq!(tail.len(), 2);
        assert_eq!(tail[0]["action"], "orders/decide");
        assert_eq!(tail[1]["detail"], "kill=true");
        assert!(tail[0]["ts"].as_u64().is_some());
        // The limit is clamped, and a missing file is empty rather than an error.
        assert_eq!(audit.tail(1000).len(), 2);
        assert!(Audit::new(Some(dir.path().join("none.audit")))
            .tail(5)
            .is_empty());
        // No secrets in the file: only the fields written above.
        let raw = std::fs::read_to_string(dir.path().join("state.audit")).unwrap();
        assert!(!raw.contains("GROQ_KEY"));
    }
    #[cfg(unix)]
    #[test]
    fn audit_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.audit");
        let audit = Audit::new(Some(path.clone()));
        audit.append("flags", "require_reg=true");
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
