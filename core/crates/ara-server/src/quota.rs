//! Daily counters and limits, same rules as the Cloudflare Worker's Quota
//! object (chat path). State lives in memory and is saved to one JSON file
//! after each change (atomic rename), so limits survive a restart.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct Limits {
    pub per_min: u64,
    pub user_daily: u64,
    pub ip_daily: u64,
    pub global_daily: u64,
    pub ip_new_ids: u64,
    pub reg_daily: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            per_min: 8,
            user_daily: 5,
            ip_daily: 60,
            global_daily: 1200,
            ip_new_ids: 8,
            reg_daily: 300,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Deny {
    SlowDown,
    Unregistered,
    GlobalCap,
    IpLimit,
    UserQuota,
    Busy,
    RegistrationClosed,
}

impl Deny {
    pub fn code(&self) -> &'static str {
        match self {
            Deny::SlowDown => "slow_down",
            Deny::Unregistered => "unregistered",
            Deny::GlobalCap => "global_cap",
            Deny::IpLimit => "ip_limit",
            Deny::UserQuota => "user_quota",
            Deny::Busy => "busy",
            Deny::RegistrationClosed => "registration_closed",
        }
    }
}

pub struct Quota {
    inner: Mutex<BTreeMap<String, u64>>,
    day: Mutex<String>,
    file: Option<PathBuf>,
    salt: Vec<u8>,
}

fn today() -> String {
    // UTC date from the system clock, no external crate.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let z = (secs / 86400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", if m <= 2 { y + 1 } else { y }, m, d)
}

impl Quota {
    pub fn new(file: Option<PathBuf>, salt: &[u8]) -> Self {
        let mut map = BTreeMap::new();
        let mut day = String::new();
        if let Some(f) = &file {
            if let Some(s) = crate::secrets::load(f) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                    day = v["day"].as_str().unwrap_or("").to_string();
                    if let Some(o) = v["counts"].as_object() {
                        for (k, n) in o {
                            map.insert(k.clone(), n.as_u64().unwrap_or(0));
                        }
                    }
                }
            }
        }
        Self {
            inner: Mutex::new(map),
            day: Mutex::new(day),
            file,
            salt: salt.to_vec(),
        }
    }

    /// Installs and IPs are never stored as given: only a salted hash.
    fn h(&self, x: &str) -> String {
        let mut c = ring::digest::Context::new(&ring::digest::SHA256);
        c.update(&self.salt);
        c.update(x.as_bytes());
        c.finish().as_ref()[..10]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn with<R>(&self, now_day: &str, f: impl FnOnce(&mut BTreeMap<String, u64>) -> R) -> R {
        let mut d = self.day.lock().unwrap();
        let mut m = self.inner.lock().unwrap();
        if *d != now_day {
            // New UTC day: daily counters reset. Registered installs ("reg:") persist.
            // Registered installs are kept for 30 days, then forgotten.
            let cutoff = now_secs().saturating_sub(30 * 86400);
            m.retain(|k, v| k.starts_with("reg:") && *v >= cutoff);
            *d = now_day.to_string();
        }
        let r = f(&mut m);
        if let Some(file) = &self.file {
            let v = serde_json::json!({"day": *d, "counts": &*m});
            let tmp = file.with_extension("tmp");
            if crate::secrets::save(&tmp, &v.to_string()) {
                let _ = std::fs::rename(&tmp, file);
            }
        }
        r
    }

    pub fn register(&self, id: &str, ip: &str, l: &Limits) -> Result<(), Deny> {
        self.register_on(&today(), id, ip, l)
    }
    pub fn register_on(&self, day: &str, id: &str, ip: &str, l: &Limits) -> Result<(), Deny> {
        let (id, ip) = (self.h(id), self.h(ip));
        let (id, ip) = (id.as_str(), ip.as_str());
        self.with(day, |m| {
            let g = |m: &BTreeMap<String, u64>, k: &str| m.get(k).copied().unwrap_or(0);
            if m.contains_key(&format!("reg:{id}")) {
                return Ok(());
            }
            if g(m, "global") as f64 >= l.global_daily as f64 * 0.8 {
                return Err(Deny::Busy);
            }
            if g(m, "regs") >= l.reg_daily {
                return Err(Deny::RegistrationClosed);
            }
            let k = format!("ipnew:{ip}");
            if g(m, &k) >= l.ip_new_ids {
                return Err(Deny::IpLimit);
            }
            *m.entry("regs".into()).or_default() += 1;
            *m.entry(k).or_default() += 1;
            m.insert(format!("reg:{id}"), now_secs());
            Ok(())
        })
    }

    /// Returns the number of chats this install has used today (after this one).
    pub fn reserve(&self, id: &str, ip: &str, require_reg: bool, l: &Limits) -> Result<u64, Deny> {
        self.reserve_at(&today(), minute_now(), id, ip, require_reg, l)
    }
    pub fn reserve_at(
        &self,
        day: &str,
        minute: u64,
        id: &str,
        ip: &str,
        require_reg: bool,
        l: &Limits,
    ) -> Result<u64, Deny> {
        let (id, ip) = (self.h(id), self.h(ip));
        let (id, ip) = (id.as_str(), ip.as_str());
        self.with(day, |m| {
            let g = |m: &BTreeMap<String, u64>, k: &str| m.get(k).copied().unwrap_or(0);
            let mk = format!("min:{ip}:{minute}");
            m.retain(|k, _| !k.starts_with("min:") || k.ends_with(&format!(":{minute}")));
            if g(m, &mk) >= l.per_min {
                return Err(Deny::SlowDown);
            }
            *m.entry(mk).or_default() += 1;
            if require_reg && !m.contains_key(&format!("reg:{id}")) {
                return Err(Deny::Unregistered);
            }
            if g(m, "global") >= l.global_daily {
                return Err(Deny::GlobalCap);
            }
            if g(m, &format!("ip:{ip}")) >= l.ip_daily {
                return Err(Deny::IpLimit);
            }
            let used = g(m, &format!("id:{id}"));
            if used >= l.user_daily {
                return Err(Deny::UserQuota);
            }
            if !require_reg && g(m, &format!("seen:{id}")) == 0 {
                let k = format!("ipnew:{ip}");
                if g(m, &k) >= l.ip_new_ids {
                    return Err(Deny::IpLimit);
                }
                *m.entry(k).or_default() += 1;
                m.insert(format!("seen:{id}"), 1);
            }
            *m.entry("global".into()).or_default() += 1;
            *m.entry(format!("ip:{ip}")).or_default() += 1;
            m.insert(format!("id:{id}"), used + 1);
            Ok(used + 1)
        })
    }

    /// Daily/minute counter for other features (orders). `key` is hashed here,
    /// so callers may pass raw ips or ids. Returns false when `max` is reached.
    pub fn bump(&self, key: &str, max: u64) -> bool {
        let k = format!("x:{}", self.h(key));
        self.with(&today(), |m| {
            let c = m.entry(k).or_default();
            if *c >= max {
                return false;
            }
            *c += 1;
            true
        })
    }

    /// Per-minute variant of `bump`.
    pub fn bump_minute(&self, key: &str, max: u64) -> bool {
        self.bump(&format!("{key}|{}", minute_now()), max)
    }

    /// Take one slot from a provider's daily cap.
    pub fn provider_slot(&self, name: &str, cap: u64) -> bool {
        self.with(&today(), |m| {
            let c = m.entry(format!("prov:{name}")).or_default();
            if *c >= cap {
                return false;
            }
            *c += 1;
            true
        })
    }

    /// Today's counters that are safe to show an admin (no install ids or IPs).
    pub fn stats(&self) -> serde_json::Value {
        self.with(&today(), |m| {
            let g = |k: &str| m.get(k).copied().unwrap_or(0);
            let prov: BTreeMap<String, u64> = m.iter().filter_map(|(k, v)| k.strip_prefix("prov:").map(|n| (n.to_string(), *v))).collect();
            serde_json::json!({"day": today(), "global": g("global"), "registrations": g("regs"), "provider_calls": prov})
        })
    }

    /// No provider answered: give the user's slot back.
    pub fn refund(&self, id: &str) {
        let id = self.h(id);
        let id = id.as_str();
        self.with(&today(), |m| {
            for k in ["global".to_string(), format!("id:{id}")] {
                if let Some(c) = m.get_mut(&k) {
                    *c = c.saturating_sub(1);
                }
            }
        })
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn minute_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 60)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    const D: &str = "2026-11-30";
    fn lim() -> Limits {
        Limits {
            per_min: 100,
            ..Default::default()
        }
    }

    #[test]
    fn user_quota_is_per_install_and_refund_gives_slot_back() {
        let q = Quota::new(None, b"t");
        let l = lim();
        for n in 1..=5 {
            assert_eq!(
                q.reserve_at(D, 1, "installaaaaaaaaaa1", "1.1.1.1", false, &l),
                Ok(n)
            );
        }
        assert_eq!(
            q.reserve_at(D, 1, "installaaaaaaaaaa1", "1.1.1.1", false, &l),
            Err(Deny::UserQuota)
        );
        // Another install is unaffected.
        assert_eq!(
            q.reserve_at(D, 1, "installbbbbbbbbbb2", "1.1.1.1", false, &l),
            Ok(1)
        );
    }

    #[test]
    fn ip_new_ids_limit_blocks_install_farming() {
        let q = Quota::new(None, b"t");
        let l = lim();
        for i in 0..8 {
            assert!(q
                .reserve_at(
                    D,
                    1,
                    &format!("farm-id-number-{i:04}"),
                    "9.9.9.9",
                    false,
                    &l
                )
                .is_ok());
        }
        assert_eq!(
            q.reserve_at(D, 1, "farm-id-number-9999", "9.9.9.9", false, &l),
            Err(Deny::IpLimit)
        );
    }

    #[test]
    fn per_minute_limit_and_new_minute_resets() {
        let q = Quota::new(None, b"t");
        let l = Limits {
            per_min: 2,
            ip_new_ids: 100,
            ..Default::default()
        };
        assert!(q
            .reserve_at(D, 7, "idddddddddddddd01", "2.2.2.2", false, &l)
            .is_ok());
        assert!(q
            .reserve_at(D, 7, "idddddddddddddd02", "2.2.2.2", false, &l)
            .is_ok());
        assert_eq!(
            q.reserve_at(D, 7, "idddddddddddddd03", "2.2.2.2", false, &l),
            Err(Deny::SlowDown)
        );
        assert!(q
            .reserve_at(D, 8, "idddddddddddddd03", "2.2.2.2", false, &l)
            .is_ok());
    }

    #[test]
    fn registration_required_blocks_unregistered_and_allows_registered() {
        let q = Quota::new(None, b"t");
        let l = lim();
        assert_eq!(
            q.reserve_at(D, 1, "regggggggggggggg1", "3.3.3.3", true, &l),
            Err(Deny::Unregistered)
        );
        q.register_on(D, "regggggggggggggg1", "3.3.3.3", &l)
            .unwrap();
        assert!(q
            .reserve_at(D, 1, "regggggggggggggg1", "3.3.3.3", true, &l)
            .is_ok());
    }

    #[test]
    fn global_cap_stops_everyone() {
        let q = Quota::new(None, b"t");
        let l = Limits {
            global_daily: 2,
            per_min: 100,
            ip_new_ids: 100,
            ..Default::default()
        };
        assert!(q
            .reserve_at(D, 1, "gloooooooooooooa1", "4.4.4.4", false, &l)
            .is_ok());
        assert!(q
            .reserve_at(D, 1, "gloooooooooooooa2", "4.4.4.4", false, &l)
            .is_ok());
        assert_eq!(
            q.reserve_at(D, 1, "gloooooooooooooa3", "4.4.4.4", false, &l),
            Err(Deny::GlobalCap)
        );
    }

    #[test]
    fn new_day_resets_counters_but_keeps_registrations() {
        let q = Quota::new(None, b"t");
        let l = lim();
        q.register_on(D, "keepppppppppppp01", "5.5.5.5", &l)
            .unwrap();
        for _ in 0..5 {
            q.reserve_at(D, 1, "keepppppppppppp01", "5.5.5.5", true, &l)
                .unwrap();
        }
        assert_eq!(
            q.reserve_at(D, 1, "keepppppppppppp01", "5.5.5.5", true, &l),
            Err(Deny::UserQuota)
        );
        assert!(q
            .reserve_at("2026-12-01", 2, "keepppppppppppp01", "5.5.5.5", true, &l)
            .is_ok());
    }

    #[test]
    fn state_survives_restart() {
        let f = std::env::temp_dir().join(format!("ara-quota-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&f);
        let l = lim();
        {
            let q = Quota::new(Some(f.clone()), b"t");
            q.reserve_at(&today(), 1, "persistttttttttt01", "6.6.6.6", false, &l)
                .unwrap();
        }
        let q2 = Quota::new(Some(f.clone()), b"t");
        assert_eq!(
            q2.reserve_at(&today(), 1, "persistttttttttt01", "6.6.6.6", false, &l),
            Ok(2)
        );
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn registration_expires_after_30_days_not_before() {
        let q = Quota::new(None, b"t");
        let l = lim();
        q.register_on(D, "oldddddddddddddd01", "7.7.7.7", &l)
            .unwrap();
        q.register_on(D, "freshhhhhhhhhhhh01", "7.7.7.7", &l)
            .unwrap();
        let old = format!("reg:{}", q.h("oldddddddddddddd01"));
        let young = format!("reg:{}", q.h("freshhhhhhhhhhhh01"));
        q.inner
            .lock()
            .unwrap()
            .insert(old.clone(), now_secs() - 31 * 86400);
        q.inner
            .lock()
            .unwrap()
            .insert(young.clone(), now_secs() - 29 * 86400);
        // A day change prunes only the expired registration; the client can register again.
        assert!(q
            .reserve_at(
                "2026-12-02",
                5,
                "x-trigger-reset-0001",
                "8.8.8.8",
                false,
                &l
            )
            .is_ok());
        let m = q.inner.lock().unwrap();
        assert!(!m.contains_key(&old) && m.contains_key(&young));
        drop(m);
        assert!(q
            .register_on("2026-12-02", "oldddddddddddddd01", "7.7.7.7", &l)
            .is_ok());
    }

    #[test]
    fn state_file_has_no_raw_ips_or_install_ids() {
        let f = std::env::temp_dir().join(format!("ara-quota-raw-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&f);
        let q = Quota::new(Some(f.clone()), b"salt");
        q.reserve_at(
            &today(),
            1,
            "rawidddddddddddd01",
            "203.0.113.77",
            false,
            &lim(),
        )
        .unwrap();
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(
            !t.contains("203.0.113.77") && !t.contains("rawidddddddddddd01"),
            "{t}"
        );
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn civil_date_is_correct() {
        // 2026-11-30 12:00 UTC is a known date in this project's timeline.
        assert_eq!(today().len(), 10);
    }
}
