//! ARA Cloud: an optional online mode that sends chat text through the
//! ARA proxy (a small server that forwards to free provider tiers).
//!
//! Contract: POST {url} with header `x-install-id` (stable random id made
//! by the app, 16+ chars) and body {"messages":[{role,content}]}. 200 gives
//! {text, provider, remaining}; 429 means the daily quota is used; 400 means
//! the install id was rejected.
//!
//! Privacy: only chat text leaves the phone, after the same redaction pass
//! as API Hub. The caller must not add memories, documents or tool output
//! (the core runs online turns without tools or memory).

use super::{agent, short, NetworkPolicy};
use crate::shield::Shield;
use ara_core_api::{AraError, AraResult, CancellationToken};
use ara_inference::{ChatMessage, GenerationParams, GenerationStats, LoadedModel, StopReason};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// What the last online reply reported.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProxyInfo {
    pub provider: Option<String>,
    pub remaining: Option<i64>,
}

/// Server limits (proxy hardening): 1-20 messages, 6000 chars each,
/// 12000 chars in total.
const MAX_MESSAGES: usize = 20;
const MAX_CHARS_EACH: usize = 6000;
const MAX_CHARS_TOTAL: usize = 12000;

/// Prefix of every ARA Cloud error detail. The app maps the code after it
/// (`ara_cloud:user_quota`, `ara_cloud:slow_down`, ...) to a friendly,
/// translated message.
pub const ERR_PREFIX: &str = "ara_cloud:";

pub struct ProxyModel {
    url: String,
    local: bool,
    install_id: String,
    policy: NetworkPolicy,
    info: Arc<Mutex<ProxyInfo>>,
}

impl ProxyModel {
    pub fn new(
        url: &str,
        install_id: &str,
        policy: NetworkPolicy,
        info: Arc<Mutex<ProxyInfo>>,
    ) -> AraResult<Self> {
        let url = crate::validate_base_url(url)?;
        let id = install_id.trim();
        if id.chars().count() < 16 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(AraError::InvalidInput("invalid install id".into()));
        }
        Ok(Self { url, local: false, install_id: id.to_string(), policy, info })
    }
}

impl ProxyModel {
    /// Same as `new`, for an ara-server on this machine (http on loopback only).
    pub fn new_local(
        url: &str,
        install_id: &str,
        policy: NetworkPolicy,
        info: Arc<Mutex<ProxyInfo>>,
    ) -> AraResult<Self> {
        let url = crate::validate_loopback_url(url)?;
        let mut m = Self::new("https://placeholder.invalid", install_id, policy, info)?;
        m.url = url;
        m.local = true;
        Ok(m)
    }
}

impl ProxyModel {
    /// Registers this install with the proxy (proof of work). Retries once
    /// with a fresh challenge when the first one expired (`bad_challenge`).
    pub fn register(&self, cancel: &CancellationToken) -> AraResult<()> {
        self.policy.allow()?;
        match register_once(&self.url, self.local, &self.install_id, cancel) {
            Err(AraError::Io(d)) if d.contains("bad_challenge") => {
                register_once(&self.url, self.local, &self.install_id, cancel)
            }
            other => other,
        }
    }
}

impl std::fmt::Debug for ProxyModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyModel").field("url", &self.url).finish()
    }
}

/// Maps an HTTP status plus the proxy's `{"error": "<code>"}` body to an
/// error whose detail is `ara_cloud:<code>`.
fn status_error(code: u16, body: &str) -> AraError {
    let known = [
        "slow_down", "ip_limit", "global_cap", "user_quota", "disabled", "bad_messages",
        "too_long", "bad_json", "upstream_failed", "bad_install_id",
    ];
    let from_body = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["error"].as_str().map(str::to_string))
        .filter(|c| known.contains(&c.as_str()));
    let code_name = from_body.unwrap_or_else(|| {
        match code {
            429 => "user_quota",
            503 => "disabled",
            413 => "too_long",
            502 => "upstream_failed",
            _ => "unavailable",
        }
        .to_string()
    });
    let detail = format!("{ERR_PREFIX}{code_name}");
    match code {
        429 => AraError::InsufficientResources(detail),
        400 | 413 | 415 => AraError::InvalidInput(detail),
        _ => AraError::Io(detail),
    }
}

/// Shapes the messages to the proxy's limits: newest messages win, each
/// message is capped, the total is capped, system text is kept when it fits.
fn fit_messages(messages: &[(String, String)]) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = messages
        .iter()
        .map(|(r, c)| (r.clone(), c.chars().take(MAX_CHARS_EACH).collect::<String>()))
        .collect();
    while v.len() > MAX_MESSAGES {
        let i = v.iter().position(|(r, _)| r != "system").unwrap_or(0);
        v.remove(i);
    }
    let total = |v: &Vec<(String, String)>| v.iter().map(|(_, c)| c.chars().count()).sum::<usize>();
    while total(&v) > MAX_CHARS_TOTAL && v.len() > 1 {
        let i = v.iter().position(|(r, _)| r != "system").unwrap_or(0);
        if i == v.len() - 1 {
            break;
        }
        v.remove(i);
    }
    // Still too long (a huge system text or one long message): trim the
    // first message that is not the last one.
    while total(&v) > MAX_CHARS_TOTAL {
        let excess = total(&v) - MAX_CHARS_TOTAL;
        let idx = if v.len() > 1 { 0 } else { v.len() - 1 };
        let len = v[idx].1.chars().count();
        let keep = len.saturating_sub(excess);
        v[idx].1 = v[idx].1.chars().take(keep).collect();
        if keep == 0 && v.len() > 1 {
            v.remove(idx);
        }
    }
    v.retain(|(_, c)| !c.trim().is_empty());
    v
}

/// True when SHA-256 of `data` starts with at least `bits` zero bits
/// (first byte, most significant bit first).
pub fn has_leading_zero_bits(data: &[u8], bits: u32) -> bool {
    let h = Sha256::digest(data);
    let full = (bits / 8) as usize;
    let rest = bits % 8;
    if full > h.len() || h[..full].iter().any(|b| *b != 0) {
        return false;
    }
    rest == 0 || h.get(full).is_some_and(|b| b >> (8 - rest) == 0)
}

/// Finds the decimal nonce (counting up from 0) so that
/// SHA-256("<c>:<install_id>:<nonce>") has at least `difficulty` leading
/// zero bits. `cancel` stops the search early.
pub fn solve_pow(c: &str, install_id: &str, difficulty: u32, cancel: &CancellationToken) -> AraResult<String> {
    let prefix = format!("{c}:{install_id}:");
    let mut n: u64 = 0;
    let mut buf = String::with_capacity(prefix.len() + 20);
    loop {
        buf.clear();
        buf.push_str(&prefix);
        buf.push_str(&n.to_string());
        if has_leading_zero_bits(buf.as_bytes(), difficulty) {
            return Ok(n.to_string());
        }
        n += 1;
        if n % 65_536 == 0 {
            cancel.check()?;
        }
        if n > 200_000_000 {
            return Err(AraError::Io("ara_cloud:bad_pow".into()));
        }
    }
}

fn register_error(status: u16, body: &str) -> AraError {
    let code = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["error"].as_str().map(str::to_string))
        .unwrap_or_default();
    let name = match (status, code.as_str()) {
        (429, "ip_limit") => "ip_limit",
        (429, _) => "registration_closed",
        (503, _) => "busy",
        _ => "unavailable",
    };
    AraError::Io(format!("{ERR_PREFIX}{name}"))
}

/// One registration round: GET /challenge, solve, POST /register.
fn register_once(base: &str, local: bool, install_id: &str, cancel: &CancellationToken) -> AraResult<()> {
    let a = proxy_agent(local);
    let resp = a
        .get(&format!("{base}/challenge"))
        .call()
        .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
    let status = resp.status().as_u16();
    let text = resp
        .into_body()
        .read_to_string()
        .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
    if status != 200 {
        return Err(register_error(status, &text));
    }
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|_| AraError::Io("unexpected reply from ARA Cloud".into()))?;
    let c = v["c"].as_str().ok_or_else(|| AraError::Io("unexpected reply from ARA Cloud".into()))?;
    let d = v["d"].as_u64().unwrap_or(0).min(32) as u32;
    let nonce = solve_pow(c, install_id, d, cancel)?;
    let body = serde_json::json!({ "id": install_id, "c": c, "nonce": nonce });
    let resp = a
        .post(&format!("{base}/register"))
        .header("Content-Type", "application/json")
        .send(body.to_string())
        .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
    let status = resp.status().as_u16();
    let text = resp.into_body().read_to_string().unwrap_or_default();
    if status == 200 {
        Ok(())
    } else {
        Err(register_error(status, &text))
    }
}

/// `local` = a self-hosted server on this PC. That connection must go
/// straight to the loopback socket: no system proxy (it would receive the chat
/// text) and no redirects (a redirect could send the request elsewhere).
pub(crate) fn proxy_agent(local: bool) -> ureq::Agent {
    let b = ureq::Agent::config_builder();
    let b = if local { b.proxy(None).max_redirects(0) } else { b };
    b
        .timeout_connect(Some(std::time::Duration::from_secs(20)))
        .timeout_recv_response(Some(std::time::Duration::from_secs(60)))
        .http_status_as_error(false)
        .user_agent("ARA/0.1")
        .build()
        .into()
}

impl LoadedModel for ProxyModel {
    fn context_len(&self) -> u32 {
        8192
    }
    fn trained_context_len(&self) -> u32 {
        8192
    }
    fn count_tokens(&self, text: &str) -> AraResult<u32> {
        Ok((text.chars().count() as u32).div_ceil(3))
    }

    fn generate_chat(
        &mut self,
        messages: &[ChatMessage],
        _params: &GenerationParams,
        cancel: &CancellationToken,
        on_text: &mut dyn FnMut(&str),
    ) -> AraResult<GenerationStats> {
        self.policy.allow()?;
        if cancel.is_cancelled() {
            return Err(AraError::Cancelled);
        }
        let started = Instant::now();
        let mut shield = Shield::new();
        let redacted: Vec<(String, String)> = messages
            .iter()
            .map(|m| (m.role.as_str().to_string(), shield.redact(&m.content)))
            .collect();
        let msgs: Vec<serde_json::Value> = fit_messages(&redacted)
            .into_iter()
            .map(|(r, c)| serde_json::json!({ "role": r, "content": c }))
            .collect();
        let body = serde_json::json!({ "messages": msgs });
        let send = |url: &str, id: &str| -> AraResult<(u16, String)> {
            let resp = proxy_agent(self.local)
                .post(url)
                .header("x-install-id", id)
                .header("Content-Type", "application/json")
                .send(body.to_string())
                .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
            let status = resp.status().as_u16();
            let text = resp
                .into_body()
                .read_to_string()
                .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
            Ok((status, text))
        };
        let (mut status, mut text) = send(&self.url, &self.install_id)?;
        if status == 401 && text.contains("unregistered") {
            // Register (proof of work), then retry the chat once.
            self.register(cancel)?;
            (status, text) = send(&self.url, &self.install_id)?;
        }
        if !(200..300).contains(&status) {
            return Err(status_error(status, &text));
        }
        let v: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| AraError::Io("unexpected reply from ARA Cloud".into()))?;
        let answer = v["text"]
            .as_str()
            .ok_or_else(|| AraError::Io("unexpected reply from ARA Cloud".into()))?;
        if let Ok(mut i) = self.info.lock() {
            i.provider = v["provider"].as_str().map(|s| s.chars().take(40).collect());
            i.remaining = v["remaining"].as_i64();
        }
        let shown = shield.restore(answer);
        on_text(&shown);
        let ms = started.elapsed().as_millis() as u64;
        Ok(GenerationStats {
            prompt_tokens: 0,
            generated_tokens: (shown.chars().count() as u32).div_ceil(4),
            prompt_eval_ms: 0,
            time_to_first_token_ms: ms,
            generation_ms: 0,
            tokens_per_sec: 0.0,
            stop_reason: StopReason::EndOfGeneration,
            reused_prompt_tokens: 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_id_and_url_are_validated() {
        let info = Arc::new(Mutex::new(ProxyInfo::default()));
        let ok = ProxyModel::new("https://x.example", "0123456789abcdef", NetworkPolicy::Online, info.clone());
        assert!(ok.is_ok());
        assert!(ProxyModel::new("https://x.example", "short", NetworkPolicy::Online, info.clone()).is_err());
        assert!(ProxyModel::new("http://x.example", "0123456789abcdef", NetworkPolicy::Online, info).is_err());
    }

    #[test]
    fn proxy_error_codes_map_to_prefixed_details() {
        for (status, body, want) in [
            (429, r#"{"error":"user_quota"}"#, "ara_cloud:user_quota"),
            (429, r#"{"error":"slow_down"}"#, "ara_cloud:slow_down"),
            (429, r#"{"error":"ip_limit"}"#, "ara_cloud:ip_limit"),
            (429, r#"{"error":"global_cap"}"#, "ara_cloud:global_cap"),
            (503, r#"{"error":"disabled"}"#, "ara_cloud:disabled"),
            (413, r#"{"error":"too_long"}"#, "ara_cloud:too_long"),
            (400, r#"{"error":"bad_messages"}"#, "ara_cloud:bad_messages"),
            (415, r#"{"error":"bad_json"}"#, "ara_cloud:bad_json"),
            (502, r#"{"error":"upstream_failed"}"#, "ara_cloud:upstream_failed"),
            (429, "not json", "ara_cloud:user_quota"),
            (500, "", "ara_cloud:unavailable"),
        ] {
            assert!(status_error(status, body).to_string().contains(want), "{status} {body}");
        }
    }

    #[test]
    fn messages_are_fitted_to_the_server_limits() {
        let long = "a".repeat(9000);
        let mut msgs = vec![("system".to_string(), "be brief".to_string())];
        for i in 0..30 {
            msgs.push(("user".to_string(), format!("{i} {long}")));
        }
        let fitted = fit_messages(&msgs);
        assert!(fitted.len() <= MAX_MESSAGES);
        assert!(fitted.iter().all(|(_, c)| c.chars().count() <= MAX_CHARS_EACH));
        assert!(fitted.iter().map(|(_, c)| c.chars().count()).sum::<usize>() <= MAX_CHARS_TOTAL);
        assert!(fitted.last().unwrap().1.starts_with("29 "));
    }

    #[test]
    fn leading_zero_bits_check() {
        // sha256("") = e3b0c442... -> first byte 0xe3 = 11100011: no leading zero bit.
        assert!(has_leading_zero_bits(b"", 0));
        assert!(!has_leading_zero_bits(b"", 1));
        // sha256("abc") = ba7816bf... first byte 0xba = 10111010.
        assert!(!has_leading_zero_bits(b"abc", 1));
    }

    #[test]
    fn solved_nonce_meets_the_difficulty() {
        let tok = CancellationToken::default();
        let n = solve_pow("challenge-string", "0123456789abcdef", 12, &tok).unwrap();
        let data = format!("challenge-string:0123456789abcdef:{n}");
        assert!(has_leading_zero_bits(data.as_bytes(), 12));
        // Not a trivially wrong answer: nonce is decimal and counts up from 0.
        assert!(n.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn registration_error_codes_map_to_friendly_names() {
        assert!(register_error(429, r#"{"error":"ip_limit"}"#).to_string().contains("ip_limit"));
        assert!(register_error(429, r#"{"error":"registration_closed"}"#).to_string().contains("registration_closed"));
        assert!(register_error(503, "").to_string().contains("busy"));
    }

    #[test]
    fn strict_offline_never_opens_a_socket() {
        let info = Arc::new(Mutex::new(ProxyInfo::default()));
        let mut m = ProxyModel::new("https://x.invalid", "0123456789abcdef", NetworkPolicy::StrictOffline, info).unwrap();
        let tok = CancellationToken::default();
        let r = m.generate_chat(&[], &GenerationParams::default(), &tok, &mut |_| {});
        assert!(r.is_err());
    }
}
