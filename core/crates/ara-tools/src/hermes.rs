//! `hermes_delegate`: hand one task to a Hermes Agent instance on the user's own
//! machine and bring the result back **with its evidence**.
//!
//! Design (reviewed with GPT, direction followed):
//! * a Hermes answer is an untrusted claim, not evidence — the tool demands a
//!   structured reply (task id, commands run, exit code, raw stdout) and refuses
//!   to call anything verified without it;
//! * transport is loopback or private-LAN only. The bearer key travels in clear
//!   on http, so a public host is refused outright rather than attempted;
//! * no new crate dependencies: plain `std::net`, same as the rest of the core.
//!
//! Settings come from the app through [`configure`]; nothing is read from the
//! environment on a phone.

use ara_core_api::{AraError, AraResult};
use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Minimum settings surface the review asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct HermesSettings {
    pub enabled: bool,
    /// "https" for the LAN proxy, "http" only for loopback on the same machine.
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub api_key: String,
    pub model: String,
    pub timeout: Duration,
    pub max_response_bytes: usize,
    /// PEM of the CA to trust for a self-signed LAN proxy (None = public roots).
    pub ca_pem: Option<String>,
}

impl Default for HermesSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            scheme: "https".into(),
            host: "127.0.0.1".into(),
            port: 8642,
            api_key: String::new(),
            model: "hermes-agent".into(),
            timeout: Duration::from_secs(120),
            max_response_bytes: 256 * 1024,
            ca_pem: None,
        }
    }
}

impl HermesSettings {
    /// Loopback, RFC1918 and link-local only. Everything else is refused: the
    /// key would otherwise cross a network in clear text.
    pub fn host_allowed(&self) -> bool {
        let h = self.host.as_str();
        h == "localhost"
            || h.starts_with("127.")
            || h.starts_with("10.")
            || h.starts_with("192.168.")
            || h.starts_with("169.254.")
            || (h.starts_with("172.")
                && h.split('.')
                    .nth(1)
                    .and_then(|o| o.parse::<u8>().ok())
                    .map(|o| (16..=31).contains(&o))
                    .unwrap_or(false))
    }

    fn check(&self) -> AraResult<()> {
        if !self.enabled {
            return Err(AraError::InvalidInput("Hermes delegation is turned off".into()));
        }
        if self.api_key.trim().is_empty() {
            return Err(AraError::InvalidInput("no Hermes API key configured".into()));
        }
        if self.scheme != "https" && self.scheme != "http" {
            return Err(AraError::InvalidInput("scheme must be http or https".into()));
        }
        if self.scheme == "http" && self.host != "localhost" && !self.host.starts_with("127.") {
            return Err(AraError::InvalidInput(
                "plain http is allowed only on the loopback address; use https through the proxy".into(),
            ));
        }
        if !self.host_allowed() {
            return Err(AraError::InvalidInput(format!(
                "refusing host {}: only the loopback or a private LAN address is allowed",
                self.host
            )));
        }
        Ok(())
    }
}

static SETTINGS: OnceLock<Mutex<HermesSettings>> = OnceLock::new();

fn store() -> &'static Mutex<HermesSettings> {
    SETTINGS.get_or_init(|| Mutex::new(HermesSettings::default()))
}

/// Called from the app (FFI) when the user saves the Hermes settings.
pub fn configure(s: HermesSettings) {
    if let Ok(mut g) = store().lock() {
        *g = s;
    }
}

pub fn settings() -> HermesSettings {
    store().lock().map(|g| g.clone()).unwrap_or_default()
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

/// The prompt that makes the answer checkable: Hermes must report what it ran.
fn task_prompt(task_id: &str, task: &str) -> String {
    format!(
        "{task}\n\nReply with ONE JSON object and nothing else, no prose around it:\n\
{{\"task_id\":\"{task_id}\",\"result\":\"<the answer in one or two sentences>\",\
\"commands\":[\"<each shell command you actually ran, in order>\"],\
\"exit_code\":<0 if every command succeeded, otherwise the failing code>,\
\"stdout\":\"<the raw output you based the answer on, first 1500 characters>\"}}\n\
If you ran no command, use an empty commands array and exit_code 0."
    )
}

/// Pull the first balanced JSON object out of a reply that may be wrapped in
/// prose or a code fence.
pub fn extract_json(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    let bytes = text.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    for i in start..bytes.len() {
        let c = bytes[i] as char;
        if in_str {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return serde_json::from_str(&text[start..=i]).ok();
                }
            }
            _ => {}
        }
    }
    None
}

/// Decide what the app may call this result. `verified` is never returned just
/// because the call succeeded: the evidence has to be present and consistent.
pub fn judge(sent_task_id: &str, reply_text: &str) -> Value {
    let Some(claim) = extract_json(reply_text) else {
        return json!({
            "status": "unverified",
            "task_id": sent_task_id,
            "result": reply_text.trim(),
            "reason": "the reply carried no structured evidence (task id, commands, exit code)",
        });
    };
    let got_id = claim.get("task_id").and_then(Value::as_str).unwrap_or("");
    let commands = claim.get("commands").and_then(Value::as_array).cloned().unwrap_or_default();
    let exit_code = claim.get("exit_code").and_then(Value::as_i64);
    let result = claim.get("result").and_then(Value::as_str).unwrap_or("").to_string();
    let stdout = claim.get("stdout").and_then(Value::as_str).unwrap_or("");

    let mut reasons: Vec<&str> = Vec::new();
    if got_id != sent_task_id {
        reasons.push("task id does not match the one ARA sent");
    }
    if result.trim().is_empty() {
        reasons.push("empty result");
    }
    if exit_code != Some(0) {
        reasons.push("a command exited non-zero");
    }
    if commands.is_empty() && stdout.trim().is_empty() {
        reasons.push("no command and no raw output: nothing to check the answer against");
    }

    let status = if exit_code.is_some_and(|c| c != 0) {
        "failed"
    } else if reasons.is_empty() {
        "verified"
    } else {
        "unverified"
    };
    json!({
        "status": status,
        "task_id": sent_task_id,
        "result": result,
        "commands": commands,
        "exit_code": exit_code,
        "stdout_excerpt": stdout.chars().take(600).collect::<String>(),
        "reasons": reasons,
        "note": "verified means the evidence is complete and self-consistent; ARA cannot re-run the command on the Hermes host, so it is not an independent reproduction",
    })
}

fn agent(cfg: &HermesSettings) -> ureq::Agent {
    let mut b = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(cfg.timeout))
        .user_agent("ARA/0.1 hermes_delegate");
    if let Some(pem) = cfg.ca_pem.as_deref() {
        let certs: Vec<ureq::tls::Certificate<'static>> = ureq::tls::parse_pem(pem.as_bytes())
            .filter_map(|i| match i {
                Ok(ureq::tls::PemItem::Certificate(c)) => Some(c),
                _ => None,
            })
            .collect();
        if !certs.is_empty() {
            b = b.tls_config(
                ureq::tls::TlsConfig::builder()
                    .root_certs(ureq::tls::RootCerts::new_with_certs(&certs))
                    .build(),
            );
        }
    }
    b.build().into()
}

fn endpoint(cfg: &HermesSettings) -> String {
    format!("{}://{}:{}/v1/chat/completions", cfg.scheme, cfg.host, cfg.port)
}

/// One POST to the delegation endpoint, reusing the HTTPS client the API Hub
/// already ships (ara-cloud's ureq+rustls), so ARA needs no second TLS stack.
fn post(cfg: &HermesSettings, body: &str) -> AraResult<String> {
    let resp = agent(cfg)
        .post(&endpoint(cfg))
        .header("Authorization", &format!("Bearer {}", cfg.api_key))
        .header("Content-Type", "application/json")
        .send(body)
        .map_err(|e| AraError::InvalidInput(format!("Hermes call failed: {e}")))?;
    let text = resp
        .into_body()
        .read_to_string()
        .map_err(|e| AraError::InvalidInput(format!("Hermes reply unreadable: {e}")))?;
    if text.len() > cfg.max_response_bytes {
        return Err(AraError::InvalidInput("Hermes reply too large".into()));
    }
    Ok(text)
}

/// The tool entry point. Returns the judged result, never the raw claim alone.
pub fn delegate(task_id: &str, task: &str) -> AraResult<Value> {
    let cfg = settings();
    cfg.check()?;
    let prompt = task_prompt(task_id, task);
    let body = format!(
        "{{\"model\":\"{}\",\"messages\":[{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
        escape(&cfg.model),
        escape(&prompt)
    );
    let payload = post(&cfg, &body)?;
    let answer = extract_answer(&payload)
        .ok_or_else(|| AraError::InvalidInput("Hermes reply had no message content".into()))?;
    Ok(judge(task_id, &answer))
}

/// Read `choices[0].message.content` out of a chat-completion body.
pub fn extract_answer(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    v.get("choices")?
        .get(0)?
        .get("message")?
        .get("content")?
        .as_str()
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_hosts_are_refused() {
        let mut s = HermesSettings::default();
        s.enabled = true;
        s.api_key = "k".into();
        s.host = "example.com".into();
        assert!(s.check().is_err());
        s.host = "192.168.1.20".into();
        assert!(s.check().is_ok());
        s.host = "172.20.0.5".into();
        assert!(s.check().is_ok());
        s.host = "172.40.0.5".into();
        assert!(s.check().is_err());
    }

    #[test]
    fn a_clean_evidence_reply_is_verified() {
        let reply = r#"{"task_id":"t-1","result":"51 files","commands":["find . -name '*.kt' | wc -l"],"exit_code":0,"stdout":"51"}"#;
        let j = judge("t-1", reply);
        assert_eq!(j["status"], "verified");
        assert_eq!(j["result"], "51 files");
    }

    #[test]
    fn a_bare_answer_is_only_unverified() {
        let j = judge("t-1", "There are 50 Kotlin files.");
        assert_eq!(j["status"], "unverified");
        assert!(j["reason"].as_str().unwrap().contains("structured evidence"));
    }

    #[test]
    fn a_mismatched_task_id_is_unverified() {
        let reply = r#"{"task_id":"other","result":"51","commands":["x"],"exit_code":0,"stdout":"51"}"#;
        assert_eq!(judge("t-1", reply)["status"], "unverified");
    }

    #[test]
    fn a_nonzero_exit_is_failed() {
        let reply = r#"{"task_id":"t-1","result":"could not read","commands":["cat x"],"exit_code":2,"stdout":""}"#;
        assert_eq!(judge("t-1", reply)["status"], "failed");
    }

    #[test]
    fn json_inside_a_fence_is_found() {
        let reply = "Here you go:\n```json\n{\"task_id\":\"t-1\",\"result\":\"ok\",\"commands\":[\"ls\"],\"exit_code\":0,\"stdout\":\"a\"}\n```";
        assert_eq!(judge("t-1", reply)["status"], "verified");
    }

    #[test]
    fn extracts_content_from_a_completion_body() {
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"hi"}}]}"#;
        assert_eq!(extract_answer(body).as_deref(), Some("hi"));
    }
}
