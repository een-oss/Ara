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

/// Error detail the app maps to a friendly, translated quota message.
pub const QUOTA_DETAIL: &str = "ara_cloud_quota";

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

fn status_error(code: u16) -> AraError {
    match code {
        429 => AraError::InsufficientResources(QUOTA_DETAIL.into()),
        400 => AraError::InvalidInput("ARA Cloud rejected the install id".into()),
        c => AraError::Io(format!("ARA Cloud is unavailable right now (HTTP {c})")),
    }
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
        let msgs: Vec<serde_json::Value> = messages
            .iter()
            .map(|m| serde_json::json!({ "role": m.role.as_str(), "content": shield.redact(&m.content) }))
            .collect();
        let body = serde_json::json!({ "messages": msgs });
        let resp = agent()
            .post(&self.url)
            .header("x-install-id", &self.install_id)
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|e| match e {
                ureq::Error::StatusCode(c) => status_error(c),
                other => AraError::Io(format!("network error: {}", short(&other.to_string()))),
            })?;
        let text = resp
            .into_body()
            .read_to_string()
            .map_err(|e| AraError::Io(format!("network error: {}", short(&e.to_string()))))?;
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
    fn quota_and_bad_id_have_distinct_errors() {
        assert!(status_error(429).to_string().contains(QUOTA_DETAIL));
        assert!(status_error(400).to_string().contains("install id"));
        assert!(status_error(503).to_string().contains("503"));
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
