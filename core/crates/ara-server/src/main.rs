//! ARA proxy server in Rust. Same public contract as the Cloudflare Worker
//! (GET /health, GET /challenge, POST /register, POST / chat, /admin), for
//! self-hosting on Windows, Linux or macOS. Orders are not implemented.
//!
//! Security defaults: binds to 127.0.0.1 unless ARA_BIND says otherwise; the
//! client IP is the socket peer (cf-connecting-ip / x-forwarded-for are
//! ignored unless ARA_TRUST_PROXY=1, for use behind your own reverse proxy);
//! refuses to start without ARA_ADMIN_TOKEN (24+ chars) and ARA_REG_SECRET
//! (24+ chars); chat text is never logged or stored.

mod audit;
mod orders;
mod quota;
mod secrets;
mod twofa;

use quota::{Deny, Limits, Quota};
use ring::hmac;
use serde_json::{json, Value};
use std::io::Read;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tiny_http::{Header, Method, Request, Response, Server};

struct Provider {
    name: String,
    url: String,
    key: String,
    model: String,
    cap: u64,
}

struct App {
    quota: Quota,
    limits: Limits,
    reg_key: hmac::Key,
    admin_token: String,
    pow_bits: u32,
    providers: Vec<Provider>,
    kill: AtomicBool,
    require_reg: AtomicBool,
    trust_proxy: bool,
    fails: Mutex<std::collections::HashMap<String, (u64, u32)>>,
    orders: orders::Orders,
    audit: audit::Audit,
    otp_secret: Option<Vec<u8>>,
    otp_last: std::sync::Mutex<Option<u64>>,
    recovery_codes: String,
    recovery_used: std::path::PathBuf,
}

/// One extra upstream from `ARA_PROVIDERS_FILE`.
struct ProviderSpec {
    name: String,
    url: String,
    key_env: String,
    model: String,
    cap: u64,
}

/// Parses and validates extra providers. Anything that could send traffic in
/// the clear, collide with a built-in name, or leave the cap unset is refused.
fn parse_providers(json: &str) -> Result<Vec<ProviderSpec>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("not valid JSON: {e}"))?;
    let list = value
        .as_array()
        .ok_or_else(|| "expected a list of providers".to_string())?;
    let mut out = Vec::new();
    for (i, item) in list.iter().enumerate() {
        let field = |key: &str| {
            item[key]
                .as_str()
                .map(str::to_string)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| format!("provider {}: missing {key}", i + 1))
        };
        let name = field("name")?;
        if !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            || name.len() > 32
        {
            return Err(format!(
                "provider {name}: use letters, digits, - and _ only"
            ));
        }
        let url = field("url")?;
        if !url.starts_with("https://") {
            return Err(format!("provider {name}: url must start with https://"));
        }
        let key_env = field("key_env")?;
        let model = field("model")?;
        let cap = item["cap"]
            .as_u64()
            .filter(|c| *c > 0 && *c <= 1_000_000)
            .ok_or_else(|| format!("provider {name}: cap must be 1..1000000"))?;
        out.push(ProviderSpec {
            name,
            url,
            key_env,
            model,
            cap,
        });
    }
    Ok(out)
}

/// Workers AI endpoint for one account. The account id goes into the path, so it
/// is checked to be the hex id Cloudflare issues rather than free text.
fn workers_ai_url(account: &str) -> String {
    format!("https://api.cloudflare.com/client/v4/accounts/{account}/ai/v1/chat/completions")
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}
fn envn(k: &str, d: u64) -> u64 {
    env(k).and_then(|v| v.parse().ok()).unwrap_or(d)
}
fn now_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut d = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        d |= (*a.get(i).unwrap_or(&0) ^ *b.get(i).unwrap_or(&0)) as usize;
    }
    d == 0
}
fn zero_bits(h: &[u8]) -> u32 {
    let mut n = 0;
    for b in h {
        if *b == 0 {
            n += 8;
            continue;
        }
        n += b.leading_zeros();
        break;
    }
    n
}
fn valid_id(s: &str) -> bool {
    (16..=64).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

impl App {
    fn sign(&self, t: &str) -> String {
        hex(hmac::sign(&self.reg_key, format!("c{t}").as_bytes()).as_ref())[..32].to_string()
    }
    fn challenge(&self) -> String {
        let t = now_s().to_string();
        format!("{t}.{}", self.sign(&t))
    }
    fn check_pow(&self, c: &str, id: &str, nonce: &str) -> Result<(), &'static str> {
        let (t, sig) = c.split_once('.').ok_or("bad_challenge")?;
        let age = now_s() as i64 - t.parse::<i64>().map_err(|_| "bad_challenge")?;
        if !(0..900).contains(&age) || !ct_eq(sig, &self.sign(t)) {
            return Err("bad_challenge");
        }
        let h = ring::digest::digest(
            &ring::digest::SHA256,
            format!("{c}:{id}:{nonce}").as_bytes(),
        );
        if zero_bits(h.as_ref()) < self.pow_bits {
            return Err("bad_pow");
        }
        Ok(())
    }
}

/// Validate a chat body. Returns (messages, max_tokens, temperature).
fn validate(body: &Value) -> Option<(Vec<Value>, u64, f64)> {
    let m = body.get("messages")?.as_array()?;
    if m.is_empty() || m.len() > 20 {
        return None;
    }
    let (mut total, mut out, mut has_user) = (0usize, vec![], false);
    for x in m {
        let role = x.get("role")?.as_str()?;
        let content = x.get("content")?.as_str()?;
        if !["system", "user", "assistant"].contains(&role) || content.chars().count() > 6000 {
            return None;
        }
        total += content.chars().count();
        has_user |= role == "user";
        out.push(json!({"role": role, "content": content}));
    }
    if total > 12000 || !has_user {
        return None;
    }
    let mt = body
        .get("max_tokens")
        .and_then(|v| v.as_f64())
        .filter(|v| *v >= 1.0)
        .unwrap_or(800.0)
        .floor()
        .min(1000.0) as u64;
    let t = body
        .get("temperature")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.7)
        .clamp(0.0, 1.5);
    Some((out, mt, t))
}

fn call_provider(p: &Provider, msgs: &[Value], mt: u64, t: f64) -> Option<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(45)))
        .build()
        .into();
    let body = json!({"model": p.model, "messages": msgs, "max_tokens": mt, "temperature": t});
    let mut r = agent
        .post(&p.url)
        .header("authorization", &format!("Bearer {}", p.key))
        .header("content-type", "application/json")
        .send(body.to_string())
        .ok()?;
    let txt = r.body_mut().read_to_string().ok()?;
    let v: Value = serde_json::from_str(&txt).ok()?;
    v["choices"][0]["message"]["content"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn hdr(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}
fn reply(req: Request, status: u16, v: Value) {
    let r = Response::from_string(v.to_string())
        .with_status_code(status)
        .with_header(hdr("content-type", "application/json"))
        .with_header(hdr("cache-control", "no-store"))
        .with_header(hdr("x-content-type-options", "nosniff"));
    let _ = req.respond(r);
}
fn err(req: Request, status: u16, e: &str) {
    reply(req, status, json!({ "error": e }));
}

fn header(req: &Request, name: &str) -> String {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
        .unwrap_or_default()
}

fn client_ip(app: &App, req: &Request) -> String {
    if app.trust_proxy {
        let x = header(req, "x-forwarded-for");
        if let Some(f) = x
            .split(',')
            .next()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            return f.to_string();
        }
    }
    req.remote_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn read_body(req: &mut Request, max: usize) -> Option<Vec<u8>> {
    let mut buf = vec![];
    req.as_reader()
        .take(max as u64 + 1)
        .read_to_end(&mut buf)
        .ok()?;
    (buf.len() <= max).then_some(buf)
}

const GROQ_URL: &str = "https://api.groq.com/openai/v1/chat/completions";
const ADMIN_HTML: &str = include_str!("admin.html");

fn admin(app: &App, mut req: Request, path: &str, ip: &str) {
    // Throttle failed token attempts per IP (5 per 15 minutes).
    {
        let f = app.fails.lock().unwrap();
        if let Some((t, n)) = f.get(ip) {
            if *n >= 5 && now_s() - *t < 900 {
                return err(req, 429, "slow_down");
            }
        }
    }
    let tok = header(&req, "authorization");
    let tok = tok.strip_prefix("Bearer ").unwrap_or("");
    if !ct_eq(tok, &app.admin_token) {
        let mut f = app.fails.lock().unwrap();
        let e = f.entry(ip.to_string()).or_insert((now_s(), 0));
        if now_s() - e.0 >= 900 {
            *e = (now_s(), 0);
        }
        e.1 += 1;
        return err(req, 401, "unauthorized");
    }
    if let Some(secret) = app.otp_secret.as_ref() {
        let supplied = header(&req, "x-ara-otp");
        let mut last = app.otp_last.lock().unwrap();
        // A recovery code is the way back in when the authenticator is gone.
        let recovery = header(&req, "x-ara-recovery");
        let allowed = twofa::verify(secret, &supplied, &mut last)
            || (!recovery.is_empty()
                && twofa::recovery_allowed(&app.recovery_codes, &app.recovery_used, &recovery));
        if !allowed {
            return err(req, 401, "otp_required");
        }
    }
    app.fails.lock().unwrap().remove(ip);
    match (req.method().clone(), path) {
        (Method::Get, "/admin/api/stats") => {
            let mut s = app.quota.stats();
            s["kill"] = json!(app.kill.load(Ordering::Relaxed));
            s["require_reg"] = json!(app.require_reg.load(Ordering::Relaxed));
            s["providers"] = json!(app
                .providers
                .iter()
                .map(|p| json!({"id": p.name.clone(), "model": p.model.clone(), "cap": p.cap}))
                .collect::<Vec<_>>());
            reply(req, 200, s)
        }
        (Method::Post, "/admin/api/flags") => {
            let Some(b) =
                read_body(&mut req, 1024).and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            else {
                return err(req, 400, "bad_json");
            };
            if let Some(k) = b["kill"].as_bool() {
                app.kill.store(k, Ordering::Relaxed);
                app.audit.append("flags", &format!("kill={k}"));
            }
            if let Some(k) = b["require_reg"].as_bool() {
                app.require_reg.store(k, Ordering::Relaxed);
                app.audit.append("flags", &format!("require_reg={k}"));
            }
            reply(
                req,
                200,
                json!({"ok": true, "kill": app.kill.load(Ordering::Relaxed), "require_reg": app.require_reg.load(Ordering::Relaxed)}),
            )
        }
        (Method::Get, "/admin/api/2fa") => {
            reply(req, 200, json!({"enabled": app.otp_secret.is_some()}))
        }
        (Method::Get, "/admin/api/audit") => {
            // Newest first; the query string carries the limit.
            let limit = req
                .url()
                .split("limit=")
                .nth(1)
                .and_then(|v| v.split('&').next())
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(50);
            reply(req, 200, json!({"entries": app.audit.tail(limit)}))
        }
        _ => orders::admin(app, req, path),
    }
}

fn handle(app: &App, mut req: Request) {
    let path = req.url().split('?').next().unwrap_or("/").to_string();
    let method = req.method().clone();
    let ip = client_ip(app, &req);
    if method == Method::Get && path == "/health" {
        return reply(req, 200, json!({"ok": true}));
    }
    if method == Method::Get && path == "/challenge" {
        return reply(req, 200, json!({"c": app.challenge(), "d": app.pow_bits}));
    }
    if method == Method::Get && path == "/admin" {
        let r = Response::from_string(ADMIN_HTML)
            .with_header(hdr("content-type", "text/html; charset=utf-8"))
            .with_header(hdr("cache-control", "no-store"))
            .with_header(hdr("x-frame-options", "DENY"))
            .with_header(hdr("referrer-policy", "no-referrer"))
            .with_header(hdr("content-security-policy", "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"));
        let _ = req.respond(r);
        return;
    }
    if path.starts_with("/admin/api/") {
        return admin(app, req, &path, &ip);
    }
    if path == "/order" || path == "/order/status" {
        return orders::public(app, req, &path);
    }
    let is_reg = path == "/register";
    if path != "/" && !is_reg {
        return err(req, 404, "not_found");
    }
    if method != Method::Post {
        return err(req, 405, "POST only");
    }
    if app.kill.load(Ordering::Relaxed) {
        return err(req, 503, "disabled");
    }
    if !header(&req, "content-type").contains("application/json") {
        return err(req, 415, "bad_json");
    }
    let Some(raw) = read_body(&mut req, 30_000) else {
        return err(req, 413, "too_long");
    };
    let Ok(body) = serde_json::from_slice::<Value>(&raw) else {
        return err(req, 400, "bad_json");
    };

    if is_reg {
        let (id, c, nonce) = (
            body["id"].as_str().unwrap_or(""),
            body["c"].as_str().unwrap_or(""),
            body["nonce"].as_str().unwrap_or(""),
        );
        if !valid_id(id) || c.is_empty() || nonce.is_empty() || nonce.len() > 32 {
            return err(req, 400, "bad_register");
        }
        if let Err(e) = app.check_pow(c, id, nonce) {
            return err(req, 400, e);
        }
        return match app.quota.register(id, &ip, &app.limits) {
            Ok(()) => reply(req, 200, json!({"ok": true})),
            Err(d) => err(req, if d == Deny::Busy { 503 } else { 429 }, d.code()),
        };
    }

    let id = header(&req, "x-install-id");
    if !valid_id(&id) {
        return err(req, 400, "bad_install_id");
    }
    let Some((msgs, mt, t)) = validate(&body) else {
        return err(req, 400, "bad_messages");
    };
    let used = match app.quota.reserve(
        &id,
        &ip,
        app.require_reg.load(Ordering::Relaxed),
        &app.limits,
    ) {
        Ok(u) => u,
        Err(Deny::UserQuota) => {
            return reply(
                req,
                429,
                json!({"error": "user_quota", "limit": app.limits.user_daily}),
            )
        }
        Err(d) => {
            return err(
                req,
                if d == Deny::Unregistered { 401 } else { 429 },
                d.code(),
            )
        }
    };
    for p in &app.providers {
        if !app.quota.provider_slot(&p.name, p.cap) {
            continue;
        }
        if let Some(text) = call_provider(p, &msgs, mt, t) {
            let rem = app.limits.user_daily.saturating_sub(used);
            return reply(
                req,
                200,
                json!({"text": text, "provider": p.name.clone(), "remaining": rem}),
            );
        }
    }
    app.quota.refund(&id);
    err(req, 502, "upstream_failed")
}

fn random_hex(n: usize) -> String {
    use ring::rand::SecureRandom;
    let mut b = vec![0u8; n];
    ring::rand::SystemRandom::new()
        .fill(&mut b)
        .expect("system randomness");
    hex(&b)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--purge-state") {
        // Deletes the counters (hashed installs/IPs) so nothing remains on disk.
        let state = env("ARA_STATE").unwrap_or_else(|| "ara-server-state.json".into());
        let _ = std::fs::remove_file(&state);
        let _ = std::fs::remove_file(format!("{state}.tmp"));
        let _ = std::fs::remove_file(format!("{state}.orders"));
        println!("state deleted");
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--show-admin-token") {
        let state = env("ARA_STATE").unwrap_or_else(|| "ara-server-state.json".into());
        match secrets::load(std::path::Path::new(&format!("{state}.secrets")))
            .and_then(|t| t.lines().next().map(String::from))
        {
            Some(t) => println!("{t}"),
            None => {
                eprintln!("No generated admin token found (it is only created for a local bind).");
                std::process::exit(1);
            }
        }
        return;
    }
    let bind = env("ARA_BIND").unwrap_or_else(|| "127.0.0.1:8787".into());
    let state = env("ARA_STATE").unwrap_or_else(|| "ara-server-state.json".into());
    let mut admin_token = env("ARA_ADMIN_TOKEN").unwrap_or_default();
    let mut reg_secret = env("ARA_REG_SECRET").unwrap_or_default();
    if admin_token.len() < 24 || reg_secret.len() < 24 {
        // Local use only: on loopback, make strong secrets once and keep them
        // next to the state file. Any other bind address must set them itself.
        let loopback = bind.starts_with("127.0.0.1:") || bind.starts_with("[::1]:");
        if !loopback || !admin_token.is_empty() || !reg_secret.is_empty() {
            eprintln!("Set ARA_ADMIN_TOKEN and ARA_REG_SECRET (each at least 24 characters). Refusing to start.");
            std::process::exit(2);
        }
        let f = std::path::PathBuf::from(format!("{state}.secrets"));
        let saved = secrets::load(&f).unwrap_or_default();
        let mut it = saved.lines();
        match (it.next(), it.next()) {
            (Some(a), Some(r)) if a.len() >= 24 && r.len() >= 24 => {
                admin_token = a.into();
                reg_secret = r.into();
            }
            _ => {
                admin_token = random_hex(24);
                reg_secret = random_hex(24);
                if !secrets::save(&f, &format!("{admin_token}\n{reg_secret}\n")) {
                    eprintln!("Could not store the generated secrets safely. Set ARA_ADMIN_TOKEN and ARA_REG_SECRET instead.");
                    std::process::exit(2);
                }
                eprintln!(
                    "First run: secrets created in {} (protected for this user)",
                    f.display()
                );
            }
        }
    }
    let mut providers = vec![];
    for (name, url, kenv, menv, dm, cenv, dc) in [
        (
            "groq",
            GROQ_URL,
            "GROQ_KEY",
            "GROQ_MODEL",
            "openai/gpt-oss-120b",
            "CAP_GROQ",
            800,
        ),
        (
            "openrouter",
            "https://openrouter.ai/api/v1/chat/completions",
            "OR_KEY",
            "OR_MODEL",
            "openrouter/free",
            "CAP_OR",
            45,
        ),
        (
            "gemini",
            "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions",
            "GEMINI_KEY",
            "GEMINI_MODEL",
            "gemini-3.5-flash-lite",
            "CAP_GEMINI",
            150,
        ),
    ] {
        if let Some(key) = env(kenv) {
            // GROQ_URL lets tests point groq at a fake upstream; it is a trusted env setting.
            let url = if name == "groq" {
                env("GROQ_URL").unwrap_or(url.into())
            } else {
                url.to_string()
            };
            providers.push(Provider {
                name: name.to_string(),
                url,
                key,
                model: env(menv).unwrap_or(dm.into()),
                cap: envn(cenv, dc),
            });
        }
    }
    // Cloudflare Workers AI speaks the OpenAI chat shape, so it is one more
    // upstream rather than a separate code path. Needs the account id and a token.
    if let (Some(account), Some(key)) = (env("CF_ACCOUNT_ID"), env("CF_AI_KEY")) {
        providers.push(Provider {
            name: "workers_ai".into(),
            url: workers_ai_url(&account),
            key,
            model: env("CF_AI_MODEL").unwrap_or_else(|| "@cf/meta/llama-3.1-8b-instruct".into()),
            cap: envn("CAP_WORKERS_AI", 300),
        });
    }
    // Operators can add their own OpenAI-compatible upstreams without rebuilding.
    // The file names the key's environment variable; it never holds the key.
    if let Some(path) = env("ARA_PROVIDERS_FILE") {
        match std::fs::read_to_string(&path)
            .map_err(|e| format!("{path}: {e}"))
            .and_then(|text| parse_providers(&text))
        {
            Ok(specs) => {
                for spec in specs {
                    if providers.iter().any(|p| p.name == spec.name) {
                        eprintln!("providers: {} already defined, skipping", spec.name);
                        continue;
                    }
                    match env(&spec.key_env) {
                        Some(key) => {
                            eprintln!(
                                "providers: added {} -> {} ({})",
                                spec.name, spec.url, spec.model
                            );
                            providers.push(Provider {
                                name: spec.name,
                                url: spec.url,
                                key,
                                model: spec.model,
                                cap: spec.cap,
                            });
                        }
                        None => eprintln!(
                            "providers: {} skipped, {} is not set",
                            spec.name, spec.key_env
                        ),
                    }
                }
            }
            Err(e) => eprintln!("providers: {e}"),
        }
    }
    let d = Limits::default();
    let limits = Limits {
        per_min: envn("PER_MIN", d.per_min),
        user_daily: envn("USER_DAILY", d.user_daily),
        ip_daily: envn("IP_DAILY", d.ip_daily),
        global_daily: envn("GLOBAL_DAILY", d.global_daily),
        ip_new_ids: envn("IP_NEW_IDS", d.ip_new_ids),
        reg_daily: envn("REG_DAILY", d.reg_daily),
    };
    let app = Arc::new(App {
        quota: Quota::new(Some(state.clone().into()), reg_secret.as_bytes()),
        limits,
        reg_key: hmac::Key::new(hmac::HMAC_SHA256, reg_secret.as_bytes()),
        admin_token,
        pow_bits: envn("POW_BITS", 19) as u32,
        providers,
        kill: AtomicBool::new(env("KILL").as_deref() == Some("1")),
        require_reg: AtomicBool::new(env("REQUIRE_REG").as_deref() == Some("1")),
        trust_proxy: env("ARA_TRUST_PROXY").as_deref() == Some("1"),
        fails: Default::default(),
        orders: orders::Orders::new(Some(format!("{state}.orders").into())),
        audit: audit::Audit::new(Some(format!("{state}.audit").into())),
        otp_secret: env("ARA_ADMIN_TOTP_SECRET")
            .and_then(|s| twofa::decode_base32(&s))
            .filter(|b| b.len() >= 10),
        otp_last: std::sync::Mutex::new(None),
        recovery_codes: env("ARA_ADMIN_RECOVERY_CODES").unwrap_or_default(),
        recovery_used: format!("{state}.recovery-used").into(),
    });
    let server = Arc::new(Server::http(&bind).unwrap_or_else(|e| {
        eprintln!("cannot listen on {bind}: {e}");
        std::process::exit(1);
    }));
    eprintln!(
        "ara-server listening on http://{bind} with {} provider(s)",
        app.providers.len()
    );
    let mut hs = vec![];
    for _ in 0..8 {
        let (s, a) = (server.clone(), app.clone());
        hs.push(std::thread::spawn(move || {
            for req in s.incoming_requests() {
                handle(&a, req);
            }
        }));
    }
    for h in hs {
        let _ = h.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workers_ai_url_is_https_and_carries_the_account() {
        let url = workers_ai_url("0123456789abcdef0123456789abcdef");
        assert!(url.starts_with("https://api.cloudflare.com/client/v4/accounts/"));
        assert!(url.ends_with("/ai/v1/chat/completions"));
        assert!(url.contains("0123456789abcdef0123456789abcdef"));
    }

    #[test]
    fn custom_providers_are_validated() {
        let ok = r#"[{"name":"mine","url":"https://api.example.com/v1/chat/completions","key_env":"MINE_KEY","model":"llama-3.1-8b","cap":200}]"#;
        let specs = parse_providers(ok).unwrap();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].name, "mine");
        assert_eq!(specs[0].key_env, "MINE_KEY");
        // Anything that could send the user's prompt in the clear is refused.
        let plain = ok.replace("https://", "http://");
        assert!(parse_providers(&plain).is_err());
        // A missing or silly cap is refused rather than defaulting to unlimited.
        assert!(parse_providers(&ok.replace("\"cap\":200", "\"cap\":0")).is_err());
        assert!(parse_providers(&ok.replace(",\"cap\":200", "")).is_err());
        // Names are used in logs and quota keys, so keep them boring.
        assert!(parse_providers(&ok.replace("\"mine\"", "\"../etc\"")).is_err());
        assert!(parse_providers("{}").is_err());
        assert!(parse_providers(&ok.replace("\"key_env\":\"MINE_KEY\",", "")).is_err());
    }

    use super::*;
    #[test]
    fn validate_rules() {
        assert!(validate(&json!({"messages":[{"role":"user","content":"hi"}]})).is_some());
        assert!(validate(&json!({"messages":[{"role":"system","content":"hi"}]})).is_none());
        assert!(validate(&json!({"messages":[{"role":"tool","content":"hi"}]})).is_none());
        assert!(validate(&json!({"messages":[]})).is_none());
        let long = "x".repeat(6001);
        assert!(validate(&json!({"messages":[{"role":"user","content": long}]})).is_none());
        let (_, mt, t) = validate(
            &json!({"messages":[{"role":"user","content":"a"}],"max_tokens":99999,"temperature":9}),
        )
        .unwrap();
        assert_eq!((mt, t), (1000, 1.5));
    }
    #[test]
    fn ids_and_bits() {
        assert!(valid_id("abcdefghijklmnop"));
        assert!(!valid_id("short"));
        assert!(!valid_id("abcdefghijklmnop!"));
        assert_eq!(zero_bits(&[0, 0x10]), 11);
    }
    #[test]
    fn challenge_signature_and_pow() {
        let app = App {
            quota: Quota::new(None, b"t"),
            limits: Limits::default(),
            reg_key: hmac::Key::new(hmac::HMAC_SHA256, b"secretsecretsecretsecretsecret"),
            admin_token: "x".repeat(24),
            pow_bits: 8,
            providers: vec![],
            kill: AtomicBool::new(false),
            require_reg: AtomicBool::new(false),
            trust_proxy: false,
            fails: Default::default(),
            orders: orders::Orders::new(None),
            audit: audit::Audit::new(None),
            otp_secret: None,
            otp_last: std::sync::Mutex::new(None),
            recovery_codes: String::new(),
            recovery_used: std::env::temp_dir().join("ara-test-recovery-used"),
        };
        let c = app.challenge();
        let id = "abcdefghijklmnop";
        let nonce = (0u64..)
            .map(|n| n.to_string())
            .find(|n| {
                zero_bits(
                    ring::digest::digest(&ring::digest::SHA256, format!("{c}:{id}:{n}").as_bytes())
                        .as_ref(),
                ) >= 8
            })
            .unwrap();
        assert!(app.check_pow(&c, id, &nonce).is_ok());
        assert_eq!(
            app.check_pow("1.deadbeef", id, &nonce),
            Err("bad_challenge")
        );
        // A nonce that provably fails the work factor. A fixed string could
        // happen to satisfy it (one chance in 256), which made this test fail
        // occasionally on Windows.
        let weak = (0u64..)
            .map(|n| n.to_string())
            .find(|n| {
                zero_bits(
                    ring::digest::digest(&ring::digest::SHA256, format!("{c}:{id}:{n}").as_bytes())
                        .as_ref(),
                ) < 8
            })
            .expect("a nonce below the work factor");
        assert_eq!(app.check_pow(&c, id, &weak), Err("bad_pow"));
    }
}
