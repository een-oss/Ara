//! Connected third-party accounts (GitHub and Telegram).
//!
//! Same shape as the phone app: the core checks a token against the service's
//! own API once, then keeps only metadata in `accounts.json` — service,
//! account id, the handle shown in Settings, and (Telegram) the chat id. The
//! token itself never enters that file; it is sealed by `keystore` into its own
//! file, one per service.
//!
//! Two gates before anything leaves the machine:
//!  * the user accepts the consent panel, which names the host the token is
//!    sent to ([`ConsentGate`]); a cancelled or replaced request is dropped,
//!    token included;
//!  * strict offline refuses inside `ara-accounts` before a socket opens.

use crate::keystore;
use ara_cloud::NetworkPolicy;
use ara_core_api::{AraError, AraResult};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Entropy label for an account token, separate from the chat key and from a
/// provider key so one sealed blob can never be opened as another.
const ACCOUNT_ENTROPY: &[u8] = b"ara-desktop/account-token/v1";

/// The host a service's token is sent to. This is what the consent panel shows.
pub fn host(service: &str) -> AraResult<&'static str> {
    Ok(match ara_accounts::Service::parse(service)? {
        ara_accounts::Service::GitHub => "api.github.com",
        ara_accounts::Service::Telegram => "api.telegram.org",
    })
}

/// One connected account as stored in `accounts.json` (never a token).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub service: String,
    pub account_id: String,
    /// Handle shown in Settings, e.g. `@octocat` or `@my_bot`.
    pub display: String,
    /// Telegram only: the token belongs to a bot, not a person.
    pub is_bot: bool,
    /// Telegram only: where ARA sends messages. Empty when not set.
    pub chat_id: String,
}

impl Account {
    fn to_json(&self) -> Value {
        json!({
            "service": self.service,
            "account_id": self.account_id,
            "display": self.display,
            "is_bot": self.is_bot,
            "chat_id": self.chat_id,
        })
    }

    fn from_json(v: &Value) -> Option<Self> {
        Some(Self {
            service: v["service"].as_str()?.to_string(),
            account_id: v["account_id"].as_str().unwrap_or_default().to_string(),
            display: v["display"].as_str()?.to_string(),
            is_bot: v["is_bot"].as_bool().unwrap_or(false),
            chat_id: v["chat_id"].as_str().unwrap_or_default().to_string(),
        })
    }
}

/// Connected accounts on this device, in the order they were connected.
pub fn load(dir: &Path) -> Vec<Account> {
    std::fs::read_to_string(dir.join("accounts.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| {
            v.as_array()
                .map(|a| a.iter().filter_map(Account::from_json).collect())
        })
        .unwrap_or_default()
}

fn store(dir: &Path, list: &[Account]) -> AraResult<()> {
    let path = dir.join("accounts.json");
    let value = Value::Array(list.iter().map(Account::to_json).collect());
    let text = serde_json::to_string(&value).map_err(|e| AraError::Internal(e.to_string()))?;
    std::fs::write(path.with_extension("tmp"), text)?;
    std::fs::rename(path.with_extension("tmp"), path)?;
    Ok(())
}

/// Where one service's sealed token lives. The service id is parsed first, so
/// a name from the UI can never become a path.
pub fn token_path(dir: &Path, service: &str) -> AraResult<PathBuf> {
    let id = ara_accounts::Service::parse(service)?.id();
    let folder = dir.join("accounts");
    std::fs::create_dir_all(&folder)?;
    Ok(folder.join(format!("{id}.key")))
}

/// A Telegram chat id is optional, and only digits and a leading dash are kept
/// (the same rule the phone's field applies as you type).
fn check_chat_id(chat_id: &str) -> AraResult<String> {
    let c = chat_id.trim();
    if c.is_empty() {
        return Ok(String::new());
    }
    if c.len() > 32 || !c.chars().all(|ch| ch.is_ascii_digit() || ch == '-') {
        return Err(AraError::InvalidInput(
            "a chat id is a number, like -1001234567890".into(),
        ));
    }
    Ok(c.to_string())
}

/// Records a validated account: metadata in `accounts.json`, the token sealed
/// in its own file. One account per service; reconnecting replaces the entry.
fn record(
    dir: &Path,
    service: &str,
    token: &str,
    account_id: &str,
    display: &str,
    is_bot: bool,
    chat_id: &str,
) -> AraResult<Account> {
    let id = ara_accounts::Service::parse(service)?.id().to_string();
    let account = Account {
        service: id.clone(),
        account_id: account_id.to_string(),
        display: display.to_string(),
        is_bot,
        chat_id: check_chat_id(chat_id)?,
    };
    keystore::save_secret_for(&token_path(dir, &id)?, token.trim(), ACCOUNT_ENTROPY)?;
    let mut all = load(dir);
    all.retain(|a| a.service != id);
    all.push(account.clone());
    store(dir, &all)?;
    Ok(account)
}

/// Validate a token with the service and record the account. The network call
/// happens here, after the user's consent and only when not strict offline.
pub fn connect(
    dir: &Path,
    service: &str,
    token: &str,
    chat_id: &str,
    policy: NetworkPolicy,
) -> AraResult<Account> {
    let svc = ara_accounts::Service::parse(service)?;
    // Refuse a chat id we cannot store before spending a network call.
    let chat_id = check_chat_id(chat_id)?;
    let info = ara_accounts::validate(svc, token, policy)?;
    record(
        dir,
        &info.service,
        token,
        &info.account_id,
        &info.display,
        info.is_bot,
        &chat_id,
    )
}

/// Forget one account and its sealed token. False when it was not connected.
pub fn remove(dir: &Path, service: &str) -> AraResult<bool> {
    let id = ara_accounts::Service::parse(service)?.id().to_string();
    let mut all = load(dir);
    let before = all.len();
    all.retain(|a| a.service != id);
    let removed = all.len() != before;
    if removed {
        store(dir, &all)?;
        if let Ok(path) = token_path(dir, &id) {
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
    Ok(removed)
}

/// The token stored for a service, or None. Used when ARA actually calls the
/// service; the UI never shows it.
pub fn token(dir: &Path, service: &str) -> AraResult<Option<String>> {
    keystore::load_secret_for(&token_path(dir, service)?, ACCOUNT_ENTROPY)
}

/// A connect request held until the user answers the consent panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub service: String,
    pub token: String,
    pub chat_id: String,
}

/// Holds the pending connect request. Nothing is sent while it is held: the
/// network call only happens when the caller takes it after an explicit yes.
/// Cancelling drops the token with it.
#[derive(Default)]
pub struct ConsentGate {
    pending: Option<Request>,
}

impl ConsentGate {
    /// The user pressed Connect: check the shape of what was typed (so junk is
    /// refused without a dialog), hold the request and return the host the
    /// token would be sent to.
    pub fn ask(&mut self, service: &str, token: &str, chat_id: &str) -> AraResult<&'static str> {
        let svc = ara_accounts::Service::parse(service)?;
        let host = host(service)?;
        let t = token.trim();
        if t.is_empty() {
            return Err(AraError::InvalidInput("paste a token first".into()));
        }
        if t.len() > 256 || t.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err(AraError::InvalidInput("that token is not usable".into()));
        }
        check_chat_id(chat_id)?;
        let _ = svc;
        self.pending = Some(Request {
            service: service.to_string(),
            token: t.to_string(),
            chat_id: chat_id.trim().to_string(),
        });
        Ok(host)
    }

    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// The user accepted: hand the request over (and forget it here).
    pub fn take(&mut self) -> Option<Request> {
        self.pending.take()
    }

    /// The user declined, or something else replaced the request.
    pub fn cancel(&mut self) {
        self.pending = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "ara-accounts-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn metadata_is_stored_and_the_token_is_not_in_it() {
        let d = dir();
        let a = record(&d, "github", "ghp_secret_value", "42", "@octocat", false, "").unwrap();
        assert_eq!(a.display, "@octocat");
        let text = std::fs::read_to_string(d.join("accounts.json")).unwrap();
        assert!(text.contains("@octocat"));
        assert!(!text.contains("ghp_secret_value"));
        assert!(!text.contains("token"));
        // The token is sealed in its own file, owner-only.
        let key = token_path(&d, "github").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&key).unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert_eq!(token(&d, "github").unwrap().as_deref(), Some("ghp_secret_value"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn reconnecting_replaces_and_disconnecting_forgets_both_parts() {
        let d = dir();
        record(&d, "telegram", "123:abc", "7", "@old_bot", true, "-100123").unwrap();
        record(&d, "telegram", "456:def", "8", "@new_bot", true, "").unwrap();
        let all = load(&d);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].display, "@new_bot");
        assert_eq!(token(&d, "telegram").unwrap().as_deref(), Some("456:def"));
        assert!(remove(&d, "telegram").unwrap());
        assert!(load(&d).is_empty());
        assert!(token(&d, "telegram").unwrap().is_none());
        // Disconnecting again is a no-op, not an error.
        assert!(!remove(&d, "telegram").unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn strict_offline_and_bad_input_are_refused_before_any_network() {
        let d = dir();
        let e = connect(&d, "github", "ghp_test", "", NetworkPolicy::StrictOffline).unwrap_err();
        assert!(matches!(e, AraError::Unsupported(_)));
        assert!(load(&d).is_empty());
        // A token that could never be valid never reaches the network either.
        assert!(connect(&d, "github", "a b", "", NetworkPolicy::Online).is_err());
        assert!(connect(&d, "github", "", "", NetworkPolicy::Online).is_err());
        assert!(connect(&d, "mail", "x", "", NetworkPolicy::Online).is_err());
        assert!(connect(&d, "github", "tok", "not-a-number", NetworkPolicy::Online).is_err());
        assert!(load(&d).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_gate_holds_the_request_until_the_user_answers() {
        let mut g = ConsentGate::default();
        let shown_host = g.ask("github", " ghp_abc ", "").unwrap();
        assert_eq!(shown_host, "api.github.com");
        assert!(g.has_pending());
        let r = g.take().unwrap();
        assert_eq!(r.token, "ghp_abc");
        assert_eq!(r.service, "github");
        assert!(!g.has_pending());
        // A cancelled request is gone, token included.
        g.ask("telegram", "123:abc", "-1001").unwrap();
        g.cancel();
        assert!(!g.has_pending());
        assert!(g.take().is_none());
        // Junk is refused without holding anything.
        assert!(g.ask("github", "  ", "").is_err());
        assert!(!g.has_pending());
        assert_eq!(host("telegram").unwrap(), "api.telegram.org");
    }

    #[test]
    fn the_service_name_never_becomes_a_path() {
        let d = dir();
        assert!(token_path(&d, "../../etc/passwd").is_err());
        assert!(token_path(&d, "mail").is_err());
        assert!(token_path(&d, "github").unwrap().ends_with("github.key"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
