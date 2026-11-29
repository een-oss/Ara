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
        Ok(Self { url, install_id: id.to_string(), policy, info })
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

fn proxy_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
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
        let resp = proxy_agent()
            .post(&self.url)
            .header("x-install-id", &self.install_id)
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
        let status = resp.status().as_u16();
        let text = resp
            .into_body()
            .read_to_string()
            .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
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
    fn strict_offline_never_opens_a_socket() {
        let info = Arc::new(Mutex::new(ProxyInfo::default()));
        let mut m = ProxyModel::new("https://x.invalid", "0123456789abcdef", NetworkPolicy::StrictOffline, info).unwrap();
        let tok = CancellationToken::default();
        let r = m.generate_chat(&[], &GenerationParams::default(), &tok, &mut |_| {});
        assert!(r.is_err());
    }
}
