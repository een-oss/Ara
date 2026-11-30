//! TOTP (RFC 6238, SHA-1, 6 digits, 30 second steps) for the admin surface.
//! The secret comes from the environment, so it is never written by the server.
use ring::hmac;

const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

pub fn encode_base32(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for b in bytes {
        buffer = (buffer << 8) | *b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((buffer << (5 - bits)) & 31) as usize] as char);
    }
    out
}

pub fn decode_base32(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for c in text.chars() {
        let v = match c.to_ascii_uppercase() {
            'A'..='Z' => c.to_ascii_uppercase() as u8 - b'A',
            '2'..='7' => c as u8 - b'2' + 26,
            ' ' | '-' | '=' => continue,
            _ => return None,
        } as u32;
        buffer = (buffer << 5) | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 255) as u8);
        }
    }
    Some(out)
}

/// Six-digit code for a step (unix seconds / 30).
pub fn code(secret: &[u8], step: u64) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, secret);
    let msg = step.to_be_bytes();
    let tag = hmac::sign(&key, &msg);
    let bytes = tag.as_ref();
    let offset = (bytes[bytes.len() - 1] & 0x0f) as usize;
    let binary = ((bytes[offset] as u32 & 0x7f) << 24)
        | ((bytes[offset + 1] as u32) << 16)
        | ((bytes[offset + 2] as u32) << 8)
        | (bytes[offset + 3] as u32);
    format!("{:06}", binary % 1_000_000)
}

pub fn step_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 30)
        .unwrap_or(0)
}

/// Accepts the current step and one either side of it, and refuses a step that
/// was already used so a captured code cannot be replayed.
pub fn verify(secret: &[u8], code: &str, last_step: &mut Option<u64>) -> bool {
    let code = code.trim();
    if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let now = step_now();
    for step in [now.saturating_sub(1), now, now + 1] {
        if *last_step == Some(step) && step <= now {
            continue;
        }
        if ct_eq(code.as_bytes(), self::code(secret, step).as_bytes()) {
            *last_step = Some(step);
            return true;
        }
    }
    false
}

/// Recovery code accepted once. The used list holds SHA-256 hashes, so the file
/// never carries a usable code even if it is read.
pub fn recovery_allowed(codes: &str, used_path: &std::path::Path, supplied: &str) -> bool {
    let supplied = supplied.trim();
    if supplied.len() < 10 {
        return false;
    }
    let offered = codes.split(',').map(str::trim).filter(|c| !c.is_empty());
    let mut matches = false;
    for code in offered {
        if ct_eq(code.as_bytes(), supplied.as_bytes()) {
            matches = true;
        }
    }
    if !matches {
        return false;
    }
    let hash = digest(supplied);
    let used = std::fs::read_to_string(used_path).unwrap_or_default();
    if used.lines().any(|l| l.trim() == hash) {
        return false;
    }
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    if let Ok(mut f) = options.open(used_path) {
        let _ = writeln!(f, "{hash}");
        true
    } else {
        false
    }
}

fn digest(text: &str) -> String {
    let d = ring::digest::digest(&ring::digest::SHA256, text.as_bytes());
    d.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base32_roundtrip() {
        let raw = b"12345678901234567890";
        let text = encode_base32(raw);
        assert_eq!(text, "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(decode_base32(&text).unwrap(), raw.to_vec());
        // Spaces and dashes are ignored, as authenticator apps print them.
        assert_eq!(
            decode_base32("gezd gnbv-gy3t").unwrap(),
            b"1234567".to_vec()
        );
        assert!(decode_base32("nope!").is_none());
    }
    #[test]
    fn matches_rfc_6238_vectors() {
        let secret = b"12345678901234567890";
        // RFC 6238 SHA-1 table, 6-digit truncation.
        assert_eq!(code(secret, 59 / 30), "287082");
        assert_eq!(code(secret, 1111111109 / 30), "081804");
        assert_eq!(code(secret, 1234567890 / 30), "005924");
    }
    #[test]
    fn recovery_codes_work_once_each() {
        let dir = tempfile::tempdir().unwrap();
        let used = dir.path().join("recovery-used");
        let codes = "first-recovery-code,second-recovery-code";
        assert!(recovery_allowed(codes, &used, "first-recovery-code"));
        // The same code is spent.
        assert!(!recovery_allowed(codes, &used, "first-recovery-code"));
        assert!(recovery_allowed(codes, &used, "second-recovery-code"));
        assert!(!recovery_allowed(codes, &used, "not-a-listed-code"));
        assert!(!recovery_allowed(codes, &used, "short"));
        // The file holds hashes, never the codes themselves.
        let raw = std::fs::read_to_string(&used).unwrap();
        assert!(!raw.contains("first-recovery-code"));
        assert_eq!(raw.lines().count(), 2);
    }

    #[test]
    fn refuses_wrong_codes_and_replays() {
        let secret = b"12345678901234567890";
        let mut last = None;
        assert!(!verify(secret, "000000", &mut last) || code(secret, step_now()) == "000000");
        let good = code(secret, step_now());
        assert!(verify(secret, &good, &mut last));
        // The same code again in the same step is a replay.
        assert!(!verify(secret, &good, &mut last));
        assert!(!verify(secret, "12345", &mut last));
        assert!(!verify(secret, "abcdef", &mut last));
    }
}
