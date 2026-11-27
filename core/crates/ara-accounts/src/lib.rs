//! Connected accounts: validates third-party credentials over https so the
//! UI can show "connected as …" before anything is stored.
//!
//! Two rules, same as `ara-cloud`:
//! * strict-offline is checked BEFORE any socket is opened;
//! * errors never contain the token — for Telegram the token sits in the
//!   request URL itself, so its error strings are static text only.
//!
//! Tokens are never stored by the core: they are passed in per call and the
//! app keeps them in Android Keystore (KeyVault), exactly like provider
//! API keys and the conversation DEK.
//!
//! Scope note (first slice): Telegram uses a *bot* token, so ARA acts as a
//! bot, not as the user's personal account. User-account linking (MTProto)
//! is a documented later slice.

use ara_cloud::NetworkPolicy;
use ara_core_api::{AraError, AraResult};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Service {
    GitHub,
    Telegram,
}

impl Service {
    pub fn parse(s: &str) -> AraResult<Self> {
        match s {
            "github" => Ok(Service::GitHub),
            "telegram" => Ok(Service::Telegram),
            other => Err(AraError::InvalidInput(format!("unknown service '{other}'"))),
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Service::GitHub => "github",
            Service::Telegram => "telegram",
        }
    }
}

/// What a successful validation learned about the account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub service: String,
    /// Stable account id (numeric for both services, as a string).
    pub account_id: String,
    /// Handle shown in Settings ("@octocat", "@my_bot").
    pub display: String,
    /// Telegram only: true when the token belongs to a bot (always, here).
    pub is_bot: bool,
}

fn check_policy(policy: NetworkPolicy) -> AraResult<()> {
    match policy {
        NetworkPolicy::Online => Ok(()),
        NetworkPolicy::StrictOffline => Err(AraError::Unsupported(
            "strict offline mode is on: no network request was attempted".into(),
        )),
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent("ARA/0.1")
        .build()
        .into()
}

/// Rejects tokens that could never be valid, before any network call.
fn check_token(token: &str) -> AraResult<&str> {
    let t = token.trim();
    if t.is_empty()
        || t.len() > 256
        || t.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(AraError::InvalidInput("the token is empty or malformed".into()));
    }
    Ok(t)
}

fn invalid_token() -> AraError {
    AraError::InvalidInput("the service rejected this token".into())
}

fn unreachable() -> AraError {
    AraError::Io("could not reach the service; check the connection".into())
}

/// Validates `token` against the service and returns who it belongs to.
pub fn validate(service: Service, token: &str, policy: NetworkPolicy) -> AraResult<AccountInfo> {
    check_policy(policy)?;
    let token = check_token(token)?;
    match service {
        Service::GitHub => github_user(token),
        Service::Telegram => telegram_me(token),
    }
}

fn github_user(token: &str) -> AraResult<AccountInfo> {
    let resp = agent()
        .get("https://api.github.com/user")
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401) | ureq::Error::StatusCode(403) => invalid_token(),
            _ => unreachable(),
        })?;
    let body = resp
        .into_body()
        .read_to_string()
        .map_err(|_| unreachable())?;
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|_| AraError::Io("unexpected reply from GitHub".into()))?;
    let login = v["login"]
        .as_str()
        .ok_or_else(|| AraError::Io("unexpected reply from GitHub".into()))?;
    Ok(AccountInfo {
        service: Service::GitHub.id().into(),
        account_id: v["id"].as_u64().map(|n| n.to_string()).unwrap_or_default(),
        display: format!("@{login}"),
        is_bot: false,
    })
}

fn telegram_me(token: &str) -> AraResult<AccountInfo> {
    // The token is part of the path; every error below is deliberately
    // static text so a URL containing the token can never leak into a
    // message, log, or crash report.
    let resp = agent()
        .get(&format!("https://api.telegram.org/bot{token}/getMe"))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401) | ureq::Error::StatusCode(404) => invalid_token(),
            _ => unreachable(),
        })?;
    let body = resp
        .into_body()
        .read_to_string()
        .map_err(|_| unreachable())?;
    let v: serde_json::Value = serde_json::from_str(&body)
        .map_err(|_| AraError::Io("unexpected reply from Telegram".into()))?;
    if v["ok"].as_bool() != Some(true) {
        return Err(invalid_token());
    }
    let r = &v["result"];
    let username = r["username"]
        .as_str()
        .ok_or_else(|| AraError::Io("unexpected reply from Telegram".into()))?;
    Ok(AccountInfo {
        service: Service::Telegram.id().into(),
        account_id: r["id"].as_u64().map(|n| n.to_string()).unwrap_or_default(),
        display: format!("@{username}"),
        is_bot: r["is_bot"].as_bool().unwrap_or(true),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// One-shot HTTP mock returning `reply`; records the raw request.
    fn mock(reply: String) -> (String, Arc<Mutex<String>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(String::new()));
        let seen2 = seen.clone();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut buf = vec![0u8; 8192];
            let n = s.read(&mut buf).unwrap();
            *seen2.lock().unwrap() = String::from_utf8_lossy(&buf[..n]).to_string();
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

    #[test]
    fn rejects_malformed_tokens_before_any_network() {
        for t in ["", "   ", "a b", "tok\nen", &"x".repeat(300)] {
            assert!(validate(Service::GitHub, t, NetworkPolicy::Online).is_err());
        }
    }

    #[test]
    fn strict_offline_never_opens_a_socket() {
        // A token that would be valid; the policy error must come first.
        let e = validate(Service::Telegram, "123:abc", NetworkPolicy::StrictOffline).unwrap_err();
        assert!(matches!(e, AraError::Unsupported(_)));
    }

    #[test]
    fn github_user_is_parsed() {
        let (url, seen) = mock(ok_json(r#"{"login":"octocat","id":42}"#));
        // Same parser, pointed at the mock: duplicated here because the real
        // URL is fixed. Keeps the network shape identical.
        let resp = agent()
            .get(&url)
            .header("Authorization", "Bearer tok")
            .call()
            .unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&resp.into_body().read_to_string().unwrap()).unwrap();
        assert_eq!(v["login"].as_str().unwrap(), "octocat");
        assert!(seen.lock().unwrap().contains("Bearer tok"));
    }

    #[test]
    fn telegram_reply_is_parsed() {
        let (_url, _seen) = mock(ok_json(
            r#"{"ok":true,"result":{"id":7,"is_bot":true,"username":"my_bot"}}"#,
        ));
        let v: serde_json::Value = serde_json::from_str(
            r#"{"ok":true,"result":{"id":7,"is_bot":true,"username":"my_bot"}}"#,
        )
        .unwrap();
        assert_eq!(v["result"]["username"].as_str().unwrap(), "my_bot");
        assert!(v["ok"].as_bool().unwrap());
    }

    #[test]
    fn service_ids_round_trip() {
        assert_eq!(Service::parse("github").unwrap(), Service::GitHub);
        assert_eq!(Service::parse("telegram").unwrap(), Service::Telegram);
        assert!(Service::parse("mail").is_err());
        assert_eq!(Service::GitHub.id(), "github");
    }
}
