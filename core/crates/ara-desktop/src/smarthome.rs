//! Smart home through the user's own Home Assistant hub.
//!
//! ARA never speaks a device vendor's protocol: it talks to the hub the user
//! already runs, over that hub's documented local REST API (crate
//! `ara-smarthome`, the same code the phone uses).
//!
//! Two rules, taken from the phone and tightened here:
//!  * only the base URL is persisted (`settings.json`). The long-lived access
//!    token is sealed by `keystore` under its own purpose label into
//!    `smarthome.key`, owner-only, and never enters settings, a log or the
//!    backup. The live session is memory-only, so a restart starts
//!    disconnected and reconnects from the saved URL plus the sealed token.
//!  * reading the device list is not an action; every control is a real
//!    physical effect and the caller must have the user's per-action consent
//!    before it reaches [`Smarthome::control`]. Only the device types the
//!    phone exposes can be controlled at all — that check lives here, not in
//!    the UI, so no path can drive anything else.

use crate::keystore;
use ara_core_api::{AraError, AraResult};
use ara_smarthome::{EntityState, HomeAssistant};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Entropy label for the hub token, separate from the chat key, a provider
/// key and an account token.
const SMARTHOME_ENTROPY: &[u8] = b"ara-desktop/smarthome-token/v1";

/// Where the sealed token lives, next to the app's other private files.
pub fn token_path(dir: &Path) -> PathBuf {
    dir.join("smarthome.key")
}

/// The hub URL remembered from last time, if any.
pub fn saved_url(settings: &Value) -> Option<String> {
    settings["smarthome_url"]
        .as_str()
        .map(str::to_string)
        .filter(|s| !s.is_empty())
}

/// Remember a hub URL (checked first) or forget it with an empty value.
pub fn set_url(settings: &mut Value, url: &str) -> AraResult<()> {
    let url = url.trim();
    if url.is_empty() {
        settings["smarthome_url"] = Value::Null;
        return Ok(());
    }
    settings["smarthome_url"] = json!(ara_smarthome::validate_base_url(url)?);
    Ok(())
}

/// Seal the token for next time.
pub fn save_token(dir: &Path, token: &str) -> AraResult<()> {
    let t = token.trim();
    if t.is_empty() {
        return Err(AraError::InvalidInput(
            "a long-lived access token is required".into(),
        ));
    }
    keystore::save_secret_for(&token_path(dir), t, SMARTHOME_ENTROPY)
}

/// The token saved for this device, or None.
pub fn load_token(dir: &Path) -> AraResult<Option<String>> {
    keystore::load_secret_for(&token_path(dir), SMARTHOME_ENTROPY)
}

/// Forget the token (disconnect, or wipe).
pub fn forget_token(dir: &Path) -> AraResult<()> {
    match std::fs::remove_file(token_path(dir)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// An open hub session. Memory only: dropping it forgets the token.
pub struct Smarthome {
    base_url: String,
    ha: HomeAssistant,
}

impl Smarthome {
    /// Open a session. The URL is validated by `ara-smarthome`: https for
    /// anything reachable from the internet, http only for a hub that is by
    /// construction on the user's own network.
    pub fn open(base_url: &str, token: &str) -> AraResult<Self> {
        Ok(Self {
            base_url: ara_smarthome::validate_base_url(base_url)?,
            ha: HomeAssistant::new(base_url, token)?,
        })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Every entity's state. Read-only.
    pub fn devices(&self) -> AraResult<Vec<EntityState>> {
        self.ha.states()
    }

    /// What turning `entity_id` on or off would call, or a refusal for a
    /// device type this build does not control.
    pub fn service_for(entity_id: &str, on: bool) -> AraResult<(&'static str, &'static str)> {
        let domain = entity_id.split('.').next().unwrap_or("");
        let (dom, svc) = match (domain, on) {
            ("light", true) => ("light", "turn_on"),
            ("light", false) => ("light", "turn_off"),
            ("switch", true) => ("switch", "turn_on"),
            ("switch", false) => ("switch", "turn_off"),
            ("fan", true) => ("fan", "turn_on"),
            ("fan", false) => ("fan", "turn_off"),
            ("input_boolean", true) => ("input_boolean", "turn_on"),
            ("input_boolean", false) => ("input_boolean", "turn_off"),
            ("lock", true) => ("lock", "lock"),
            ("lock", false) => ("lock", "unlock"),
            _ => {
                return Err(AraError::InvalidInput(
                    "this device type is read-only in ARA".into(),
                ))
            }
        };
        Ok((dom, svc))
    }

    /// Control one device. A real-world effect: the caller must have the
    /// user's confirmation for this exact change before calling it.
    pub fn control(&self, entity_id: &str, on: bool) -> AraResult<()> {
        let (domain, service) = Self::service_for(entity_id, on)?;
        self.ha.call_service(domain, service, entity_id)
    }
}

/// Connect: check the URL, really reach the hub and read its states (that
/// doubles as the "test connection"), then remember the URL and seal the
/// token. Returns the devices the hub reported, so the caller does not have
/// to ask a second time.
pub fn connect(
    dir: &Path,
    settings: &mut Value,
    base_url: &str,
    token: &str,
) -> AraResult<Vec<EntityState>> {
    let url = ara_smarthome::validate_base_url(base_url)?;
    let ha = HomeAssistant::new(&url, token)?;
    let devices = ha.states()?;
    set_url(settings, &url)?;
    save_token(dir, token)?;
    Ok(devices)
}

/// Disconnect: forget the URL and the sealed token.
pub fn disconnect(dir: &Path, settings: &mut Value) -> AraResult<()> {
    set_url(settings, "")?;
    forget_token(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    fn dir() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "ara-smarthome-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// One-shot stub hub: answers `reply` to any request and records the raw
    /// request it saw.
    fn stub(reply: String) -> (String, Arc<Mutex<String>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(String::new()));
        let seen2 = seen.clone();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            // Headers and body can arrive in separate reads, so keep reading
            // until the body the headers announced is complete.
            let mut got = Vec::new();
            let mut buf = vec![0u8; 8192];
            loop {
                let n = match s.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => n,
                };
                got.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&got).to_string();
                if let Some(split) = text.find("\r\n\r\n") {
                    let len: usize = text[..split]
                        .lines()
                        .find_map(|l| {
                            let l = l.to_ascii_lowercase();
                            l.strip_prefix("content-length:")
                                .map(|v| v.trim().parse().unwrap_or(0))
                        })
                        .unwrap_or(0);
                    if got.len() >= split + 4 + len {
                        break;
                    }
                }
            }
            *seen2.lock().unwrap() = String::from_utf8_lossy(&got).to_string();
            s.write_all(reply.as_bytes()).unwrap();
        });
        (url, seen)
    }

    fn ok_json(body: &str) -> String {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        )
    }

    const STATES: &str = r#"[
        {"entity_id":"light.kitchen","state":"off","attributes":{"friendly_name":"Kitchen light"}},
        {"entity_id":"sensor.temp","state":"21.5","attributes":{"friendly_name":"Temperature"}}
    ]"#;

    #[test]
    fn a_public_hub_over_plain_http_is_refused() {
        assert!(Smarthome::open("http://home.example.com:8123", "tok").is_err());
        assert!(Smarthome::open("http://8.8.8.8:8123", "tok").is_err());
        // A hub on the user's own network may use http; the LAN address and
        // the mDNS name are both fine.
        assert!(Smarthome::open("http://127.0.0.1:8123", "tok").is_ok());
        assert!(Smarthome::open("http://homeassistant.local:8123", "tok").is_ok());
        assert!(Smarthome::open("http://homeassistant:8123", "tok").is_ok());
        // No credentials in the URL, no query, and a token is required.
        assert!(Smarthome::open("http://user:pw@127.0.0.1:8123", "tok").is_err());
        assert!(Smarthome::open("http://127.0.0.1:8123/?a=1", "tok").is_err());
        assert!(Smarthome::open("http://127.0.0.1:8123", "  ").is_err());
    }

    #[test]
    fn the_token_is_sealed_and_never_in_settings() {
        let d = dir();
        let mut s = json!({});
        set_url(&mut s, "http://127.0.0.1:8123/").unwrap();
        assert_eq!(saved_url(&s).as_deref(), Some("http://127.0.0.1:8123"));
        save_token(&d, "long-lived-token-value").unwrap();
        let text = s.to_string();
        assert!(!text.contains("long-lived-token-value"));
        assert_eq!(
            load_token(&d).unwrap().as_deref(),
            Some("long-lived-token-value")
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(token_path(&d)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        forget_token(&d).unwrap();
        assert!(load_token(&d).unwrap().is_none());
        // Forgetting twice is fine.
        forget_token(&d).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn connecting_reads_the_hub_then_remembers_url_and_token() {
        let d = dir();
        let (url, seen) = stub(ok_json(STATES));
        let mut s = json!({});
        let devices = connect(&d, &mut s, &url, "secret-token").unwrap();
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0].entity_id, "light.kitchen");
        assert_eq!(devices[0].friendly_name.as_deref(), Some("Kitchen light"));
        let request = seen.lock().unwrap().clone();
        assert!(request.starts_with("GET /api/states"));
        assert!(request.contains("Bearer secret-token"));
        assert_eq!(saved_url(&s).as_deref(), Some(url.as_str()));
        assert!(!s.to_string().contains("secret-token"));
        assert_eq!(load_token(&d).unwrap().as_deref(), Some("secret-token"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_control_asks_the_hub_for_exactly_one_service() {
        let (url, seen) = stub(ok_json("[]"));
        let ha = Smarthome::open(&url, "tok").unwrap();
        ha.control("light.kitchen", true).unwrap();
        let request = seen.lock().unwrap().clone();
        assert!(request.starts_with("POST /api/services/light/turn_on"), "{request}");
        assert!(request.contains("light.kitchen"));
        assert!(request.contains("Bearer tok"));
        // The same entity off, and a lock.
        assert_eq!(Smarthome::service_for("light.kitchen", false).unwrap(), ("light", "turn_off"));
        assert_eq!(Smarthome::service_for("lock.front_door", true).unwrap(), ("lock", "lock"));
        assert_eq!(Smarthome::service_for("lock.front_door", false).unwrap(), ("lock", "unlock"));
        assert_eq!(Smarthome::service_for("input_boolean.guest", true).unwrap(), ("input_boolean", "turn_on"));
    }

    #[test]
    fn other_device_types_cannot_be_driven_at_all() {
        // Refused before any request is formed, whatever the UI offers.
        for entity in [
            "shell_command.reboot",
            "script.everything_off",
            "camera.front",
            "sensor.temp",
            "homeassistant.restart",
            "",
        ] {
            let e = Smarthome::service_for(entity, true).unwrap_err();
            assert!(matches!(e, AraError::InvalidInput(_)), "{entity}");
        }
        let (url, seen) = stub(ok_json("[]"));
        let ha = Smarthome::open(&url, "tok").unwrap();
        assert!(ha.control("script.everything_off", true).is_err());
        // Nothing was sent: the stub was never asked.
        assert!(seen.lock().unwrap().is_empty());
    }

    #[test]
    fn disconnecting_forgets_both_parts() {
        let d = dir();
        let mut s = json!({});
        set_url(&mut s, "http://127.0.0.1:8123").unwrap();
        save_token(&d, "tok").unwrap();
        disconnect(&d, &mut s).unwrap();
        assert!(saved_url(&s).is_none());
        assert!(load_token(&d).unwrap().is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
