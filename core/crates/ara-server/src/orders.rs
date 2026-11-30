//! Add-on orders (record only), same public contract as the Worker:
//! POST /order, GET /order/status, plus admin list/decide/delete.
//! Orders hold personal data (a contact and a payment note typed by the buyer).
//! They live in their own file (DPAPI-protected on Windows, 0600 on Unix),
//! and the buyer's text is wiped 90 days after an order closes.

use super::*;
use serde::{Deserialize, Serialize};

const DAY90: u64 = 90 * 86400;
const METHODS: [&str; 4] = ["vodafone_cash", "etisalat_cash", "binance", "other"];

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Order {
    pub id: String,
    pub device_id: String,
    pub addon_id: String,
    pub plan: String,
    pub method: String,
    pub from: String,
    pub contact: String,
    pub note: String,
    pub status: String,
    pub created: u64,
    pub closed: u64,
    pub code: String,
}

pub struct Orders {
    list: Mutex<Vec<Order>>,
    file: Option<std::path::PathBuf>,
    pub pubkey: Mutex<Option<Vec<u8>>>,
}

impl Orders {
    pub fn new(file: Option<std::path::PathBuf>) -> Self {
        let list = file
            .as_ref()
            .and_then(|f| secrets::load(f))
            .and_then(|t| serde_json::from_str::<Vec<Order>>(&t).ok())
            .unwrap_or_default();
        // Public key: ARA_ORDERS_PUBKEY, else the file saved by the admin API.
        let key = env("ARA_ORDERS_PUBKEY")
            .or_else(|| {
                file.as_ref()
                    .and_then(|f| std::fs::read_to_string(f.with_extension("pub")).ok())
            })
            .and_then(|k| parse_pub(&k));
        Self {
            list: Mutex::new(list),
            file,
            pubkey: Mutex::new(key),
        }
    }
    fn save(&self, l: &[Order]) {
        if let Some(f) = &self.file {
            let tmp = f.with_extension("tmp");
            if secrets::save(&tmp, &serde_json::to_string(l).unwrap_or_default()) {
                let _ = std::fs::rename(&tmp, f);
            }
        }
    }
    fn wipe_old(l: &mut [Order]) -> bool {
        let mut ch = false;
        for o in l.iter_mut() {
            if o.closed > 0
                && now_s() - o.closed > DAY90
                && (!o.contact.is_empty() || !o.note.is_empty() || !o.from.is_empty())
            {
                o.contact.clear();
                o.note.clear();
                o.from.clear();
                ch = true;
            }
        }
        ch
    }
    pub fn set_pubkey(&self, k: Option<Vec<u8>>) {
        *self.pubkey.lock().unwrap() = k.clone();
        if let Some(f) = &self.file {
            let p = f.with_extension("pub");
            match k {
                Some(k) => {
                    let _ = std::fs::write(p, hex(&k));
                }
                None => {
                    let _ = std::fs::remove_file(p);
                }
            }
        }
    }
    pub fn with<R>(&self, f: impl FnOnce(&mut Vec<Order>) -> R) -> R {
        let mut l = self.list.lock().unwrap();
        Self::wipe_old(&mut l);
        let r = f(&mut l);
        self.save(&l);
        r
    }
}

fn is_dev(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn is_addon(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 48
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b".-_".contains(c))
}
fn is_plan(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 24
        && b[0].is_ascii_alphanumeric()
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || b" ._-".contains(c))
}
fn is_oid(s: &str) -> bool {
    s.len() == 11
        && s.starts_with('o')
        && s[1..]
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
/// Drop control and bidi-override characters (the admin sees this text).
fn clean(s: &str, n: usize) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_control()
                || ('\u{200b}'..='\u{200f}').contains(&c)
                || ('\u{2028}'..='\u{202e}').contains(&c)
                || ('\u{2066}'..='\u{2069}').contains(&c)
                || c == '\u{feff}'
            {
                ' '
            } else {
                c
            }
        })
        .collect();
    t.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(n)
        .collect()
}
fn rand_id() -> String {
    use ring::rand::SecureRandom;
    let mut b = [0u8; 5];
    ring::rand::SystemRandom::new()
        .fill(&mut b)
        .expect("system randomness");
    format!("o{}", hex(&b))
}

pub fn public(app: &App, mut req: Request, path: &str) {
    let ip = client_ip(app, &req);
    if path == "/order/status" {
        if *req.method() != Method::Get {
            return err(req, 405, "GET only");
        }
        let q = req
            .url()
            .split_once('?')
            .map(|x| x.1.to_string())
            .unwrap_or_default();
        let get = |k: &str| {
            q.split('&')
                .find_map(|p| p.strip_prefix(&format!("{k}=")).map(|v| v.to_string()))
                .unwrap_or_default()
        };
        let (dev, oid) = (get("device_id").to_ascii_lowercase(), get("order_id"));
        if !is_dev(&dev) || !is_oid(&oid) {
            return err(req, 400, "bad_request");
        }
        if app.kill.load(Ordering::Relaxed) {
            return err(req, 503, "disabled");
        }
        if !app
            .quota
            .bump_minute(&format!("ordmin|{ip}"), envn("ORD_PER_MIN", 20))
        {
            return err(req, 429, "slow_down");
        }
        let o = app.orders.with(|l| {
            l.iter()
                .find(|o| o.id == oid && ct_eq(&o.device_id, &dev))
                .cloned()
        });
        return match o {
            None => err(req, 404, "not_found"),
            Some(o) if o.status == "approved" && !o.code.is_empty() => {
                reply(req, 200, json!({"status": "approved", "code": o.code}))
            }
            Some(o) => reply(req, 200, json!({"status": o.status})),
        };
    }
    if *req.method() != Method::Post {
        return err(req, 405, "POST only");
    }
    if !header(&req, "content-type").contains("application/json") {
        return err(req, 415, "bad_json");
    }
    let Some(raw) = read_body(&mut req, 4000) else {
        return err(req, 413, "too_long");
    };
    let Ok(b) = serde_json::from_slice::<Value>(&raw) else {
        return err(req, 400, "bad_json");
    };
    if !b.is_object() {
        return err(req, 400, "bad_json");
    }
    let sv = |k: &str| b[k].as_str().map(|s| s.trim().to_string());
    let dev = sv("device_id").unwrap_or_default().to_ascii_lowercase();
    let addon: String = sv("addon_id")
        .unwrap_or_default()
        .chars()
        .take(60)
        .collect();
    let plan: String = sv("plan").unwrap_or_default().chars().take(30).collect();
    let method = b["payment_method"].as_str().unwrap_or("").to_string();
    if !is_dev(&dev) {
        return err(req, 400, "bad_device_id");
    }
    if !is_addon(&addon) {
        return err(req, 400, "bad_addon_id");
    }
    if !is_plan(&plan) {
        return err(req, 400, "bad_plan");
    }
    if !METHODS.contains(&method.as_str()) {
        return err(req, 400, "bad_method");
    }
    let Some(from_raw) = b["sent_from"].as_str().filter(|s| s.chars().count() <= 80) else {
        return err(req, 400, "bad_sent_from");
    };
    let from = clean(from_raw, 80);
    if from.is_empty() {
        return err(req, 400, "bad_sent_from");
    }
    for k in ["contact", "note"] {
        if !b[k].is_null() && !b[k].is_string() {
            return err(req, 400, &format!("bad_{k}"));
        }
    }
    if b["contact"].as_str().unwrap_or("").chars().count() > 120
        || b["note"].as_str().unwrap_or("").chars().count() > 200
    {
        return err(req, 400, "too_long");
    }
    let (c, nonce) = (
        b["c"].as_str().unwrap_or(""),
        b["nonce"].as_str().unwrap_or(""),
    );
    if c.is_empty() || c.len() > 100 || nonce.is_empty() || nonce.len() > 32 {
        return err(req, 400, "bad_pow");
    }
    if let Err(e) = app.check_pow(c, &dev, nonce) {
        return err(req, 400, e);
    }
    if app.kill.load(Ordering::Relaxed) {
        return err(req, 503, "disabled");
    }
    if !app
        .quota
        .bump_minute(&format!("ordmin|{ip}"), envn("ORD_PER_MIN", 20))
    {
        return err(req, 429, "slow_down");
    }
    let (ip_max, dev_max) = (envn("ORD_IP_DAILY", 10), envn("ORD_DEV_DAILY", 5));
    let (open_max, total_max) = (envn("ORD_OPEN_MAX", 3) as usize, 500usize);
    let existing = app.orders.with(|l| {
        let mine: Vec<&Order> = l
            .iter()
            .filter(|o| o.device_id == dev && o.status == "pending")
            .collect();
        mine.iter()
            .find(|o| o.addon_id == addon && o.plan == plan)
            .map(|o| o.id.clone())
    });
    if let Some(id) = existing {
        return reply(
            req,
            200,
            json!({"ok": true, "order_id": id, "status": "pending"}),
        );
    }
    let (open, total) = app.orders.with(|l| {
        (
            l.iter()
                .filter(|o| o.device_id == dev && o.status == "pending")
                .count(),
            l.len(),
        )
    });
    if open >= open_max {
        return err(req, 429, "too_many_open");
    }
    if total >= total_max {
        return err(req, 503, "busy");
    }
    if !app
        .quota
        .bump(&format!("ordglobal"), envn("ORD_GLOBAL_DAILY", 60))
    {
        return err(req, 429, "global_limit");
    }
    if !app.quota.bump(&format!("ordip|{ip}"), ip_max) {
        return err(req, 429, "ip_limit");
    }
    if !app.quota.bump(&format!("orddev|{dev}"), dev_max) {
        return err(req, 429, "device_limit");
    }
    let id = rand_id();
    let o = Order {
        id: id.clone(),
        device_id: dev,
        addon_id: addon,
        plan,
        method,
        from,
        contact: clean(b["contact"].as_str().unwrap_or(""), 120),
        note: clean(b["note"].as_str().unwrap_or(""), 200),
        status: "pending".into(),
        created: now_s(),
        closed: 0,
        code: String::new(),
    };
    app.orders.with(|l| l.push(o));
    reply(
        req,
        200,
        json!({"ok": true, "order_id": id, "status": "pending"}),
    )
}

fn b64u(s: &str) -> Option<Vec<u8>> {
    let mut out = vec![];
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' => continue,
            _ => return None,
        } as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Activation code: `base64url(payload).base64url(sig)`, payload
/// `ara-license-v1|device|addon|a|b|expiry` (expiry "-" or unix seconds).
pub fn check_code(code: &str, o: &Order, pubkey: Option<&[u8]>) -> Result<(), &'static str> {
    if code.len() > 700 {
        return Err("bad_code_format");
    }
    let p: Vec<&str> = code.trim().split('.').collect();
    if p.len() != 2 {
        return Err("bad_code_format");
    }
    let (payload, sig) = (
        b64u(p[0]).ok_or("bad_code_format")?,
        b64u(p[1]).ok_or("bad_code_format")?,
    );
    let payload = String::from_utf8(payload).map_err(|_| "bad_code_format")?;
    let f: Vec<&str> = payload.split('|').collect();
    if f.len() != 6 || f[0] != "ara-license-v1" || sig.len() != 64 {
        return Err("bad_code_format");
    }
    if f[1] != o.device_id {
        return Err("code_wrong_device");
    }
    if f[2] != o.addon_id {
        return Err("code_wrong_addon");
    }
    if f[5] != "-" && !(f[5].parse::<u64>().map(|e| e > now_s()).unwrap_or(false)) {
        return Err("code_expired");
    }
    if let Some(k) = pubkey {
        ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, k)
            .verify(payload.as_bytes(), &sig)
            .map_err(|_| "bad_signature")?;
    }
    Ok(())
}

fn parse_pub(x: &str) -> Option<Vec<u8>> {
    let x = x.trim();
    let v = if x.len() == 64 && x.bytes().all(|c| c.is_ascii_hexdigit()) {
        (0..64)
            .step_by(2)
            .map(|i| u8::from_str_radix(&x[i..i + 2], 16).ok())
            .collect::<Option<Vec<u8>>>()?
    } else {
        b64u(x)?
    };
    (v.len() == 32).then_some(v)
}

/// Admin routes (the caller already checked the Bearer token).
pub fn admin(app: &App, mut req: Request, path: &str) {
    let m = req.method().clone();
    let body = |req: &mut Request| {
        read_body(req, 4000).and_then(|b| {
            if b.is_empty() {
                Some(json!({}))
            } else {
                serde_json::from_slice::<Value>(&b).ok()
            }
        })
    };
    match (m, path) {
        (Method::Get, "/admin/api/orders") => {
            let l = app.orders.with(|l| l.clone());
            reply(
                req,
                200,
                json!({"orders": l, "pubkey_set": app.orders.pubkey.lock().unwrap().is_some()}),
            )
        }
        (Method::Post, "/admin/api/orders/decide") => {
            let Some(b) = body(&mut req) else {
                return err(req, 400, "bad_json");
            };
            let (id, st) = (
                b["id"].as_str().unwrap_or(""),
                b["status"].as_str().unwrap_or(""),
            );
            if !["approved", "rejected"].contains(&st) {
                return err(req, 400, "bad_status");
            }
            let code = b["code"].as_str().unwrap_or("").trim().to_string();
            let pk = app.orders.pubkey.lock().unwrap().clone();
            let r = app.orders.with(|l| {
                let Some(o) = l.iter_mut().find(|o| o.id == id) else {
                    return Err("not_found");
                };
                if st == "approved" {
                    // Trust boundary: without a public key anyone with the admin token
                    // could mint a "valid" code, so approval is refused unless the
                    // operator opts in explicitly.
                    if pk.is_none() && env("ARA_ALLOW_UNSIGNED_CODES").as_deref() != Some("1") {
                        return Err("no_pubkey");
                    }
                    check_code(&code, o, pk.as_deref())?;
                    o.code = code.clone();
                }
                o.status = st.into();
                o.closed = now_s();
                Ok(())
            });
            match r {
                Ok(()) => {
                    app.audit
                        .append("orders/decide", &format!("id={id} status={st}"));
                    reply(req, 200, json!({"ok": true}))
                }
                Err(e) => err(req, if e == "not_found" { 404 } else { 400 }, e),
            }
        }
        (Method::Post, "/admin/api/orders/delete") => {
            let Some(b) = body(&mut req) else {
                return err(req, 400, "bad_json");
            };
            let (id, dev) = (
                b["id"].as_str().unwrap_or("").to_string(),
                b["device_id"].as_str().unwrap_or("").to_ascii_lowercase(),
            );
            let n = app.orders.with(|l| {
                let before = l.len();
                l.retain(|o| {
                    !((!id.is_empty() && o.id == id) || (!dev.is_empty() && o.device_id == dev))
                });
                before - l.len()
            });
            app.audit.append(
                "orders/delete",
                &format!("id={id} device={dev} deleted={n}"),
            );
            reply(req, 200, json!({"ok": true, "deleted": n}))
        }
        (Method::Post, "/admin/api/orders/pubkey") => {
            let Some(b) = body(&mut req) else {
                return err(req, 400, "bad_json");
            };
            let raw = b["pub"].as_str().unwrap_or("");
            if raw.is_empty() {
                app.orders.set_pubkey(None);
                return reply(req, 200, json!({"ok": true, "pubkey_set": false}));
            }
            match parse_pub(raw) {
                Some(k) => {
                    app.orders.set_pubkey(Some(k));
                    app.audit.append("orders/pubkey", "set");
                    reply(req, 200, json!({"ok": true, "pubkey_set": true}))
                }
                None => err(req, 400, "bad_pubkey"),
            }
        }
        _ => err(req, 404, "not_found"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validators() {
        assert!(is_dev(&"a".repeat(32)) && !is_dev(&"A".repeat(32)) && !is_dev("abc"));
        assert!(is_addon("pack.one-2") && !is_addon("Pack") && !is_addon(".x"));
        assert!(is_plan("Pro 1.0") && !is_plan(" Pro"));
        assert!(is_oid("o0123456789") && !is_oid("0123456789a"));
        assert_eq!(clean("a\u{202e}b\n c", 10), "a b c");
    }
    #[test]
    fn real_ed25519_signatures_are_verified() {
        use ring::signature::{Ed25519KeyPair, KeyPair};
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let kp = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let other =
            Ed25519KeyPair::from_pkcs8(Ed25519KeyPair::generate_pkcs8(&rng).unwrap().as_ref())
                .unwrap();
        let o = Order {
            id: "o0123456789".into(),
            device_id: "d".repeat(32),
            addon_id: "pack".into(),
            plan: "p".into(),
            method: "other".into(),
            from: "x".into(),
            contact: "".into(),
            note: "".into(),
            status: "pending".into(),
            created: 0,
            closed: 0,
            code: "".into(),
        };
        let enc = |s: &[u8]| -> String {
            const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            let mut o = String::new();
            for ch in s.chunks(3) {
                let n = ch
                    .iter()
                    .enumerate()
                    .fold(0u32, |a, (i, x)| a | (*x as u32) << (16 - 8 * i));
                for i in 0..=ch.len() {
                    o.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
                }
            }
            o
        };
        let pay = format!("ara-license-v1|{}|pack|x|y|-", o.device_id);
        let code = |k: &Ed25519KeyPair, p: &str| {
            format!(
                "{}.{}",
                enc(p.as_bytes()),
                enc(k.sign(p.as_bytes()).as_ref())
            )
        };
        let pk = kp.public_key().as_ref().to_vec();
        // Valid signature from the configured key passes.
        assert_eq!(check_code(&code(&kp, &pay), &o, Some(&pk)), Ok(()));
        // Signed by a different key: rejected.
        assert_eq!(
            check_code(&code(&other, &pay), &o, Some(&pk)),
            Err("bad_signature")
        );
        // Payload changed after signing (expiry edited): rejected.
        let signed = code(&kp, &pay);
        let tampered = format!(
            "{}.{}",
            enc(format!("ara-license-v1|{}|pack|x|y|9999999999", o.device_id).as_bytes()),
            signed.split('.').nth(1).unwrap()
        );
        assert_eq!(check_code(&tampered, &o, Some(&pk)), Err("bad_signature"));
        // Correct signature for another device: rejected before the signature check.
        let other_dev = code(
            &kp,
            &format!("ara-license-v1|{}|pack|x|y|-", "e".repeat(32)),
        );
        assert_eq!(
            check_code(&other_dev, &o, Some(&pk)),
            Err("code_wrong_device")
        );
        // Expired code, even correctly signed.
        assert_eq!(
            check_code(
                &code(
                    &kp,
                    &format!("ara-license-v1|{}|pack|x|y|1000", o.device_id)
                ),
                &o,
                Some(&pk)
            ),
            Err("code_expired")
        );
        // Key parsing: hex and base64url forms.
        assert_eq!(parse_pub(&hex(&pk)), Some(pk.clone()));
        assert_eq!(parse_pub(&enc(&pk)), Some(pk));
    }

    #[test]
    fn activation_code_checks() {
        let o = Order {
            id: "o0123456789".into(),
            device_id: "d".repeat(32),
            addon_id: "pack".into(),
            plan: "p".into(),
            method: "other".into(),
            from: "x".into(),
            contact: "".into(),
            note: "".into(),
            status: "pending".into(),
            created: 0,
            closed: 0,
            code: "".into(),
        };
        let b = |s: &[u8]| -> String {
            const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            let mut o = String::new();
            for ch in s.chunks(3) {
                let n = ch
                    .iter()
                    .enumerate()
                    .fold(0u32, |a, (i, x)| a | (*x as u32) << (16 - 8 * i));
                for i in 0..=ch.len() {
                    o.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
                }
            }
            o
        };
        let pay = format!("ara-license-v1|{}|pack|x|y|-", "d".repeat(32));
        let good = format!("{}.{}", b(pay.as_bytes()), b(&[7u8; 64]));
        assert_eq!(check_code(&good, &o, None), Ok(()));
        // With a public key set, a made-up signature is rejected.
        assert_eq!(
            check_code(&good, &o, Some(&[1u8; 32])),
            Err("bad_signature")
        );
        let wrong = format!(
            "{}.{}",
            b(format!("ara-license-v1|{}|other|x|y|-", "d".repeat(32)).as_bytes()),
            b(&[7u8; 64])
        );
        assert_eq!(check_code(&wrong, &o, None), Err("code_wrong_addon"));
        assert_eq!(check_code("nope", &o, None), Err("bad_code_format"));
    }
}
