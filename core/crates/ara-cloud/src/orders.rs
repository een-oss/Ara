//! Store order client: a buyer who has paid by hand tells the server which
//! add-on and which payment they made, then polls until the admin approves
//! (the approved order carries the activation code) or rejects it.
//!
//! Contract: see the proxy's README (POST /order with proof of work bound to
//! the device id, GET /order/status). This module sends no chat content and
//! no keys: only the order fields the buyer typed, the device id and the
//! add-on id. Errors carry `orders:<code>`; the app maps the code to a
//! friendly translated message.

use super::{short, NetworkPolicy};
use crate::proxy::{proxy_agent, solve_pow};
use ara_core_api::{AraError, AraResult, CancellationToken};

pub const ERR_PREFIX: &str = "orders:";

const METHODS: [&str; 4] = ["vodafone_cash", "etisalat_cash", "binance", "other"];

/// What the buyer fills in on the buy sheet.
#[derive(Debug, Clone)]
pub struct OrderInput {
    pub device_id: String,
    pub addon_id: String,
    pub plan: String,
    pub payment_method: String,
    pub sent_from: String,
    pub contact: String,
    pub note: String,
}

/// The proxy address: https, or plain http on this same machine (127.0.0.1
/// or [::1] with a port) for a self-hosted ara-server and for tests.
fn order_base(url: &str) -> AraResult<String> {
    if url.trim().starts_with("http://") {
        crate::validate_loopback_url(url)
    } else {
        crate::validate_base_url(url)
    }
}

fn bad(code: &str) -> AraError {
    AraError::InvalidInput(format!("{ERR_PREFIX}{code}"))
}

fn device_ok(d: &str) -> bool {
    d.len() == 32 && d.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// Client-side checks that mirror the server's limits, so the buyer gets a
/// clear message before anything is sent.
pub fn validate(i: &OrderInput) -> AraResult<()> {
    if !device_ok(&i.device_id) {
        return Err(bad("bad_device_id"));
    }
    let a = &i.addon_id;
    if a.is_empty()
        || a.chars().count() > 48
        || !a.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
    {
        return Err(bad("bad_addon_id"));
    }
    let p = &i.plan;
    if p.is_empty()
        || p.chars().count() > 24
        || !p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '_' | '-'))
    {
        return Err(bad("bad_plan"));
    }
    if !METHODS.contains(&i.payment_method.as_str()) {
        return Err(bad("bad_method"));
    }
    let n = i.sent_from.trim().chars().count();
    if n == 0 || n > 80 {
        return Err(bad("bad_sent_from"));
    }
    if i.contact.trim().chars().count() > 120 {
        return Err(bad("bad_contact"));
    }
    if i.note.trim().chars().count() > 200 {
        return Err(bad("bad_note"));
    }
    Ok(())
}

fn server_error(status: u16, body: &str) -> AraError {
    let code = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["error"].as_str().map(str::to_string))
        .filter(|c| c.len() <= 32 && c.chars().all(|x| x.is_ascii_lowercase() || x == '_'))
        .unwrap_or_else(|| match status {
            404 => "not_found".into(),
            429 => "slow_down".into(),
            503 => "busy".into(),
            _ => "unavailable".into(),
        });
    let d = format!("{ERR_PREFIX}{code}");
    if status == 400 || status == 413 || status == 415 {
        AraError::InvalidInput(d)
    } else if status == 429 {
        AraError::InsufficientResources(d)
    } else {
        AraError::Io(d)
    }
}

/// True when the proxy says this challenge cannot be used again: it expired,
/// or its solved answer was already used. A new challenge fixes both.
fn challenge_is_spent(err: &AraError) -> bool {
    let d = format!("{err}");
    d.ends_with("orders:bad_challenge") || d.ends_with("orders:pow_reused")
}

fn net(e: impl std::fmt::Display) -> AraError {
    AraError::Io(format!("network error: {}", short(&e.to_string())))
}

fn get_challenge(base: &str) -> AraResult<(String, u32)> {
    let resp = proxy_agent(false).get(&format!("{base}/challenge")).call().map_err(net)?;
    let status = resp.status().as_u16();
    let text = resp.into_body().read_to_string().map_err(net)?;
    if status != 200 {
        return Err(server_error(status, &text));
    }
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| AraError::Io(format!("{ERR_PREFIX}unavailable")))?;
    let c = v["c"].as_str().ok_or_else(|| AraError::Io(format!("{ERR_PREFIX}unavailable")))?;
    Ok((c.to_string(), v["d"].as_u64().unwrap_or(0).min(32) as u32))
}

/// Sends the order. Returns the proxy's JSON (`order_id`, `status`).
/// Retries once with a fresh challenge when the first one has expired.
pub fn submit_order(
    base_url: &str,
    input: &OrderInput,
    policy: NetworkPolicy,
    cancel: &CancellationToken,
) -> AraResult<String> {
    policy.allow()?;
    validate(input)?;
    let base = order_base(base_url)?;
    for attempt in 0..2 {
        let (c, d) = get_challenge(&base)?;
        let nonce = solve_pow(&c, &input.device_id, d, cancel)?;
        let body = serde_json::json!({
            "device_id": input.device_id,
            "addon_id": input.addon_id,
            "plan": input.plan,
            "payment_method": input.payment_method,
            "sent_from": input.sent_from.trim(),
            "contact": input.contact.trim(),
            "note": input.note.trim(),
            "c": c,
            "nonce": nonce,
        });
        let resp = proxy_agent(false)
            .post(&format!("{base}/order"))
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(net)?;
        let status = resp.status().as_u16();
        let text = resp.into_body().read_to_string().map_err(net)?;
        if status == 200 {
            return Ok(text);
        }
        let err = server_error(status, &text);
        if challenge_is_spent(&err) && attempt == 0 {
            continue;
        }
        return Err(err);
    }
    Err(AraError::Io(format!("{ERR_PREFIX}unavailable")))
}

/// The payment methods the proxy accepts. `GET /order/methods` returns ids
/// only (`{"methods":[...]}`); labels are the app's own, translated text.
/// Unknown ids are dropped so a server change cannot show a method the app
/// has no label for. Any failure falls back to the four built-in ids.
pub fn parse_methods(body: &str) -> Vec<String> {
    let listed: Vec<String> = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["methods"].as_array().cloned())
        .map(|a| {
            a.iter()
                .filter_map(|m| m.as_str())
                .filter(|m| METHODS.contains(m))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if listed.is_empty() {
        METHODS.iter().map(|m| m.to_string()).collect()
    } else {
        listed
    }
}

/// Fetches the method list. Never fails: offline or on any error the
/// built-in list is returned.
pub fn fetch_methods(base_url: &str, policy: NetworkPolicy) -> Vec<String> {
    let fallback = || parse_methods("");
    if policy.allow().is_err() {
        return fallback();
    }
    let Ok(base) = order_base(base_url) else {
        return fallback();
    };
    let Ok(resp) = proxy_agent(false).get(&format!("{base}/order/methods")).call() else {
        return fallback();
    };
    if resp.status().as_u16() != 200 {
        return fallback();
    }
    match resp.into_body().read_to_string() {
        Ok(t) => parse_methods(&t),
        Err(_) => fallback(),
    }
}

/// Asks for an order's state. Returns the proxy's JSON:
/// `{"status":"pending"|"rejected"|"approved","code":"..."}`.
pub fn order_status(
    base_url: &str,
    device_id: &str,
    order_id: &str,
    policy: NetworkPolicy,
) -> AraResult<String> {
    policy.allow()?;
    if !device_ok(device_id) {
        return Err(bad("bad_device_id"));
    }
    if order_id.is_empty() || order_id.len() > 24 || !order_id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(bad("bad_request"));
    }
    let base = order_base(base_url)?;
    let resp = proxy_agent(false)
        .get(&format!("{base}/order/status?device_id={device_id}&order_id={order_id}"))
        .call()
        .map_err(net)?;
    let status = resp.status().as_u16();
    let text = resp.into_body().read_to_string().map_err(net)?;
    if status == 200 {
        Ok(text)
    } else {
        Err(server_error(status, &text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> OrderInput {
        OrderInput {
            device_id: "0123456789abcdef0123456789abcdef".into(),
            addon_id: "arabic-proofreader".into(),
            plan: "lifetime".into(),
            payment_method: "vodafone_cash".into(),
            sent_from: "01012345678".into(),
            contact: String::new(),
            note: String::new(),
        }
    }

    #[test]
    fn valid_order_passes_and_bad_fields_are_named() {
        assert!(validate(&ok()).is_ok());
        let mut i = ok();
        i.device_id = "ABC".into();
        assert!(validate(&i).is_err());
        let mut i = ok();
        i.payment_method = "paypal".into();
        assert!(format!("{}", validate(&i).unwrap_err()).contains("bad_method"));
        let mut i = ok();
        i.sent_from = "   ".into();
        assert!(format!("{}", validate(&i).unwrap_err()).contains("bad_sent_from"));
        let mut i = ok();
        i.note = "x".repeat(201);
        assert!(validate(&i).is_err());
        let mut i = ok();
        i.addon_id = "Bad Id".into();
        assert!(validate(&i).is_err());
    }

    #[test]
    fn server_errors_map_to_codes() {
        let e = server_error(429, r#"{"error":"device_limit"}"#);
        assert!(format!("{e}").contains("orders:device_limit"));
        let e = server_error(404, "not json");
        assert!(format!("{e}").contains("orders:not_found"));
        let e = server_error(503, "");
        assert!(format!("{e}").contains("orders:busy"));
    }

    #[test]
    fn expired_and_reused_challenges_are_retried_with_a_new_one() {
        for code in ["bad_challenge", "pow_reused"] {
            let e = server_error(400, &format!(r#"{{"error":"{code}"}}"#));
            assert!(challenge_is_spent(&e), "{code}");
        }
        for code in ["bad_pow", "device_limit", "bad_sent_from"] {
            let e = server_error(400, &format!(r#"{{"error":"{code}"}}"#));
            assert!(!challenge_is_spent(&e), "{code}");
        }
        assert!(!challenge_is_spent(&server_error(503, "")));
    }

    #[test]
    fn method_list_keeps_known_ids_and_falls_back() {
        let all = parse_methods("");
        assert_eq!(all, ["vodafone_cash", "etisalat_cash", "binance", "other"]);
        assert_eq!(parse_methods(r#"{"methods":["binance","visa","other"]}"#), ["binance", "other"]);
        assert_eq!(parse_methods(r#"{"methods":["visa"]}"#), all);
        assert_eq!(parse_methods("not json"), all);
        assert_eq!(fetch_methods("https://x.invalid", NetworkPolicy::StrictOffline), all);
    }

    /// Local stand-in for the proxy: answers by path, closes every
    /// connection, and records "METHOD path body" for each request.
    fn fake_proxy(order_replies: Vec<(u16, &'static str)>) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let log2 = log.clone();
        std::thread::spawn(move || {
            let mut orders = order_replies.into_iter();
            let mut challenges = 0;
            for conn in l.incoming() {
                let Ok(mut c) = conn else { return };
                let mut req = Vec::new();
                let mut buf = [0u8; 4096];
                loop {
                    let n = c.read(&mut buf).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                    let t = String::from_utf8_lossy(&req).to_string();
                    if let Some(h) = t.find("\r\n\r\n") {
                        let len = t
                            .lines()
                            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                            .unwrap_or(0);
                        if req.len() >= h + 4 + len {
                            break;
                        }
                    }
                }
                let text = String::from_utf8_lossy(&req).to_string();
                let first = text.lines().next().unwrap_or("").to_string();
                let body = text.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                log2.lock().unwrap().push(format!("{first} {body}"));
                let (status, reply) = if first.starts_with("GET /challenge") {
                    challenges += 1;
                    (200, format!(r#"{{"c":"chal{challenges}","d":4}}"#))
                } else if first.starts_with("POST /order") {
                    let (s, r) = orders.next().unwrap_or((503, "{}"));
                    (s, r.to_string())
                } else if first.starts_with("GET /order/status") {
                    (200, r#"{"status":"approved","code":"CODE-1"}"#.to_string())
                } else {
                    (404, "{}".to_string())
                };
                let _ = c.write_all(
                    format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).as_bytes(),
                );
            }
        });
        (url, log)
    }

    #[test]
    fn order_flow_against_a_fake_proxy_uses_a_new_challenge_per_post() {
        let (url, log) = fake_proxy(vec![
            (400, r#"{"error":"pow_reused"}"#),
            (200, r#"{"order_id":"ord1","status":"pending"}"#),
        ]);
        let tok = CancellationToken::new();
        let out = submit_order(&url, &ok(), NetworkPolicy::Online, &tok).unwrap();
        assert!(out.contains("ord1") && out.contains("pending"));
        let seen = log.lock().unwrap().clone();
        let posts: Vec<&String> = seen.iter().filter(|l| l.starts_with("POST /order")).collect();
        assert_eq!(posts.len(), 2, "{seen:?}");
        assert!(posts[0].contains("\"c\":\"chal1\"") && posts[1].contains("\"c\":\"chal2\""), "{posts:?}");
        assert_eq!(seen.iter().filter(|l| l.starts_with("GET /challenge")).count(), 2);
        let st = order_status(&url, &ok().device_id, "ord1", NetworkPolicy::Online).unwrap();
        assert!(st.contains("approved") && st.contains("CODE-1"));
        assert!(submit_order(&url, &ok(), NetworkPolicy::StrictOffline, &tok).is_err());
    }

    #[test]
    fn strict_offline_refuses_before_any_network() {
        let tok = CancellationToken::new();
        assert!(submit_order("https://x.invalid", &ok(), NetworkPolicy::StrictOffline, &tok).is_err());
        assert!(order_status("https://x.invalid", &ok().device_id, "o1234567890", NetworkPolicy::StrictOffline).is_err());
    }
}
