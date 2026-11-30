//! Store catalog and licences.
//!
//! Read-only in this build: it shows the signed add-ons catalog, lets the user
//! activate a licence code the owner issued for this device, and lists what is
//! owned. There is no purchase path here and nothing in this module spends
//! money; a purchase happens outside the app and arrives as a code.

use ara_core_api::{AraError, AraResult};
use ara_licenses::{AddonEntry, License, Manifest};
use std::path::Path;

/// The catalog lives in the public repo and is fetched over https.
pub const MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/een-oss/Ara/main/addons/manifest.json";

/// The owner's licence signing key (same one the phone build uses). A code is
/// only accepted when its signature verifies against this key and it names
/// this device and add-on.
const LICENSE_PUBLIC_KEY: [u8; 32] = [
    209, 16, 47, 28, 189, 35, 166, 147, 161, 51, 72, 172, 53, 247, 23, 225, 148, 51, 215, 1, 36,
    237, 117, 204, 6, 245, 137, 136, 242, 123, 31, 241,
];

/// The catalog as last fetched, if it was ever fetched.
pub fn cached(dir: &Path) -> Option<Manifest> {
    let text = std::fs::read_to_string(dir.join("addons.json")).ok()?;
    ara_licenses::parse_manifest(&text).ok()
}

/// Fetch the catalog and keep a copy. Strict offline refuses before any socket
/// is opened, inside the licences crate.
pub fn refresh(dir: &Path, policy: ara_cloud::NetworkPolicy) -> AraResult<Manifest> {
    let m = ara_licenses::fetch_manifest(MANIFEST_URL, policy, &LICENSE_PUBLIC_KEY)?;
    let path = dir.join("addons.json");
    std::fs::write(path.with_extension("tmp"), serde_json::to_string(&m).map_err(|e| AraError::Internal(e.to_string()))?)?;
    std::fs::rename(path.with_extension("tmp"), path)?;
    Ok(m)
}

/// Licences saved on this device.
pub fn licenses(dir: &Path) -> Vec<License> {
    std::fs::read_to_string(dir.join("licenses.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<License>>(&t).ok())
        .unwrap_or_default()
}

fn save_licenses(dir: &Path, list: &[License]) -> AraResult<()> {
    let path = dir.join("licenses.json");
    std::fs::write(path.with_extension("tmp"), serde_json::to_string(list).map_err(|e| AraError::Internal(e.to_string()))?)?;
    std::fs::rename(path.with_extension("tmp"), path)?;
    Ok(())
}

/// True when a licence for this add-on is present and not expired.
pub fn owned(list: &[License], addon_id: &str, now_unix: u64) -> bool {
    list.iter()
        .any(|l| l.addon_id == addon_id && !l.expired(now_unix))
}

/// Where a licence stands for one add-on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    None,
    /// Active; `None` is a lifetime licence, `Some(t)` the end time.
    Active(Option<u64>),
    Expired(u64),
}

pub fn standing(list: &[License], addon_id: &str, now_unix: u64) -> Standing {
    let mut best = Standing::None;
    for l in list.iter().filter(|l| l.addon_id == addon_id) {
        match (l.expired(now_unix), l.expires_unix) {
            (false, e) => return Standing::Active(e),
            (true, Some(e)) => best = Standing::Expired(e),
            _ => {}
        }
    }
    best
}

/// UTC date "YYYY-MM-DD" of a unix time.
pub fn date_text(unix: u64) -> String {
    let z = (unix / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// "Now" for licence checks: the system clock, but never earlier than the
/// latest time this app has seen. Winding the clock back therefore does not
/// bring an expired add-on back. This is a soft guard: the marker is a plain
/// file the user can edit, so it stops casual rollback, not a determined one.
pub fn trusted_now(dir: &Path) -> u64 {
    let sys = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    trusted_now_at(dir, sys)
}

pub fn trusted_now_at(dir: &Path, sys: u64) -> u64 {
    let path = dir.join("clock.json");
    let seen = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["seen"].as_u64())
        .unwrap_or(0);
    if sys > seen {
        // Write only on a real step forward, not on every refresh.
        if sys > seen + 3600 {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(&path, format!("{{\"seen\":{sys}}}"));
        }
        sys
    } else {
        seen
    }
}

/// Activate a code with the build's own key. A code that has already expired
/// is refused (the caller shows the translated reason).
pub fn activate(dir: &Path, device_id: &str, addon_id: &str, code: &str) -> AraResult<License> {
    activate_with(dir, &LICENSE_PUBLIC_KEY, device_id, addon_id, code)
}

pub const CODE_EXPIRED: &str = "licence code expired";

/// The same, with an explicit key (used by the tests).
pub fn activate_with(
    dir: &Path,
    public_key: &[u8],
    device_id: &str,
    addon_id: &str,
    code: &str,
) -> AraResult<License> {
    let code = code.trim();
    if code.is_empty() {
        return Err(AraError::InvalidInput("invalid license code".into()));
    }
    let lic = ara_licenses::verify(public_key, code, device_id, addon_id)?;
    if lic.expired(trusted_now(dir)) {
        return Err(AraError::InvalidInput(CODE_EXPIRED.into()));
    }
    let mut list = licenses(dir);
    list.retain(|l| l.addon_id != addon_id);
    list.push(lic.clone());
    save_licenses(dir, &list)?;
    // The code is the pack key material, so it is sealed like other secrets and
    // never kept in licenses.json.
    let secrets = dir.join("licenses");
    std::fs::create_dir_all(&secrets)?;
    crate::keystore::save_secret(&secrets.join(format!("{addon_id}.key")), code)?;
    Ok(lic)
}

/// The stored code for an add-on, when the user activated it here.
pub fn code_for(dir: &Path, addon_id: &str) -> AraResult<Option<String>> {
    crate::keystore::load_secret(&dir.join("licenses").join(format!("{addon_id}.key")))
}

/// One row for the store list.
#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub price: String,
    pub available: bool,
    pub owned: bool,
    pub standing: Standing,
}

/// The catalog as rows in the user's language, cheapest first as the manifest
/// orders them.
pub fn rows(m: &Manifest, list: &[License], now_unix: u64, arabic: bool, pricing: &Pricing) -> Vec<Row> {
    m.addons
        .iter()
        .map(|a: &AddonEntry| Row {
            id: a.id.clone(),
            name: if arabic { a.name_ar.clone() } else { a.name_en.clone() },
            desc: if arabic { a.desc_ar.clone() } else { a.desc_en.clone() },
            price: pricing.text(a),
            available: a.status == "available" && a.pack_url.is_some(),
            owned: owned(list, &a.id, now_unix),
            standing: standing(list, &a.id, now_unix),
        })
        .collect()
}

/// Prices from the catalog only. The region comes from the Windows regional
/// setting on this PC and the choice never leaves it: no IP lookup, no
/// network call, nothing about it is sent anywhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pricing {
    /// Two-letter region such as "EG", or empty when unknown.
    pub region: String,
    /// The user's override: None means automatic.
    pub choice: Option<Currency>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Egp,
    Usd,
}

impl Currency {
    /// Saved setting value: "auto", "egp" or "usd".
    pub fn from_setting(s: &str) -> Option<Currency> {
        match s {
            "egp" => Some(Currency::Egp),
            "usd" => Some(Currency::Usd),
            _ => None,
        }
    }
    pub fn setting(c: Option<Currency>) -> &'static str {
        match c {
            None => "auto",
            Some(Currency::Egp) => "egp",
            Some(Currency::Usd) => "usd",
        }
    }
}

// Same regional tiers as the phone app (StoreScreen.kt), so a code costs the
// same on both.
const HIGH_INCOME: &[&str] = &[
    "US", "CA", "GB", "IE", "FR", "DE", "NL", "BE", "LU", "CH", "AT", "IT", "ES", "PT", "SE", "NO",
    "DK", "FI", "IS", "JP", "KR", "AU", "NZ", "SG", "IL", "TW", "HK",
];
const MID_INCOME: &[&str] = &[
    "SA", "AE", "KW", "QA", "BH", "OM", "PL", "CZ", "SK", "HU", "RO", "BG", "HR", "GR", "TR", "RU",
    "BR", "MX", "AR", "CL", "CO", "PE", "CN", "MY", "TH", "ZA",
];

impl Pricing {
    pub fn new(region: &str, choice: Option<Currency>) -> Pricing {
        Pricing { region: region.trim().to_uppercase(), choice }
    }

    /// The currency actually shown.
    pub fn currency(&self) -> Currency {
        self.choice.unwrap_or(if self.region == "EG" { Currency::Egp } else { Currency::Usd })
    }

    /// Which catalog dollar price applies: the tier of the region; the low
    /// tier for a region in no list (Egypt included, when the user picks
    /// USD); the high tier when the region is unknown.
    pub fn usd_tier<'a>(&self, a: &'a AddonEntry) -> &'a str {
        let r = self.region.as_str();
        if HIGH_INCOME.contains(&r) {
            &a.price_usd_high
        } else if MID_INCOME.contains(&r) {
            &a.price_usd_mid
        } else if r.is_empty() {
            &a.price_usd_high
        } else {
            &a.price_usd_low
        }
    }

    pub fn text(&self, a: &AddonEntry) -> String {
        match self.currency() {
            Currency::Egp if a.price_egp_eg > 0 => format!("{} EGP", a.price_egp_eg),
            Currency::Egp => String::new(),
            Currency::Usd => {
                let v = self.usd_tier(a);
                if v.is_empty() {
                    String::new()
                } else {
                    format!("${v}")
                }
            }
        }
    }
}

/// An order the user sent and has not seen settled yet. Kept on disk so a
/// restart still knows which order to ask about.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PendingOrder {
    pub order_id: String,
    pub addon_id: String,
}

pub fn load_order(dir: &Path) -> Option<PendingOrder> {
    serde_json::from_str(&std::fs::read_to_string(dir.join("order.json")).ok()?).ok()
}

pub fn save_order(dir: &Path, o: &PendingOrder) -> AraResult<()> {
    let path = dir.join("order.json");
    std::fs::write(path.with_extension("tmp"), serde_json::to_string(o).map_err(|e| AraError::Internal(e.to_string()))?)?;
    std::fs::rename(path.with_extension("tmp"), path)?;
    Ok(())
}

pub fn clear_order(dir: &Path) {
    let _ = std::fs::remove_file(dir.join("order.json"));
}

/// What the proxy said about an order.
#[derive(Debug, PartialEq, Eq)]
pub enum OrderState {
    UnderReview,
    Approved(String),
    Rejected,
}

/// Reads `{"status":..,"code":..}`. Anything unknown counts as still under
/// review, and "approved" without a code does too, so nothing is activated
/// from a half answer.
pub fn parse_status(json: &str) -> OrderState {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    match (v["status"].as_str(), v["code"].as_str()) {
        (Some("approved"), Some(code)) if !code.trim().is_empty() => OrderState::Approved(code.trim().to_string()),
        (Some("rejected"), _) => OrderState::Rejected,
        _ => OrderState::UnderReview,
    }
}

/// Plan text sent with an order: the licence length, or "once".
pub fn plan_for(a: &AddonEntry) -> String {
    a.duration_days.map(|d| format!("{d}d")).unwrap_or_else(|| "once".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ara-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_code_for_this_device_and_addon_activates_and_is_kept_sealed() {
        let dir = temp("activate");
        let (sk, pk) = ara_crypto::generate_keypair().unwrap();
        let code = ara_licenses::issue(&sk, "dev-1", "study-assistant", 1_700_000_000, "n1", None)
            .unwrap();
        let lic = activate_with(&dir, &pk, "dev-1", "study-assistant", &code).unwrap();
        assert_eq!(lic.addon_id, "study-assistant");
        assert!(owned(&licenses(&dir), "study-assistant", 1_700_000_001));
        // The code itself is not in licenses.json, only the licence facts.
        let text = std::fs::read_to_string(dir.join("licenses.json")).unwrap();
        assert!(!text.contains(&code));
        assert_eq!(code_for(&dir, "study-assistant").unwrap().as_deref(), Some(code.as_str()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_code_for_another_device_or_addon_is_refused() {
        let dir = temp("refuse");
        let (sk, pk) = ara_crypto::generate_keypair().unwrap();
        let code = ara_licenses::issue(&sk, "dev-1", "study-assistant", 1, "n", None).unwrap();
        assert!(activate_with(&dir, &pk, "dev-2", "study-assistant", &code).is_err());
        assert!(activate_with(&dir, &pk, "dev-1", "pro-model", &code).is_err());
        assert!(activate_with(&dir, &pk, "dev-1", "study-assistant", "not-a-code").is_err());
        assert!(licenses(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_expired_licence_is_not_owned() {
        let dir = temp("expired");
        let (sk, pk) = ara_crypto::generate_keypair().unwrap();
        let t = trusted_now(&dir);
        let code =
            ara_licenses::issue(&sk, "dev-1", "study-assistant", t, "n", Some(t + 100)).unwrap();
        activate_with(&dir, &pk, "dev-1", "study-assistant", &code).unwrap();
        let list = licenses(&dir);
        assert!(owned(&list, "study-assistant", t + 50));
        assert!(!owned(&list, "study-assistant", t + 100));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn standing_dates_rollback_and_an_expired_code_is_refused() {
        let dir = temp("standing");
        let (sk, pk) = ara_crypto::generate_keypair().unwrap();
        let now = trusted_now(&dir);
        // An already-expired code is refused, and nothing is stored.
        let old = ara_licenses::issue(&sk, "dev-1", "study-assistant", 100, "n", Some(200)).unwrap();
        let e = activate_with(&dir, &pk, "dev-1", "study-assistant", &old).unwrap_err();
        assert!(format!("{e}").contains(CODE_EXPIRED));
        assert!(licenses(&dir).is_empty());
        // A live monthly code activates and reports its end date.
        let end = now + 30 * 86_400;
        let code = ara_licenses::issue(&sk, "dev-1", "study-assistant", now, "n2", Some(end)).unwrap();
        activate_with(&dir, &pk, "dev-1", "study-assistant", &code).unwrap();
        let list = licenses(&dir);
        assert_eq!(standing(&list, "study-assistant", now), Standing::Active(Some(end)));
        assert_eq!(standing(&list, "study-assistant", end), Standing::Expired(end));
        assert_eq!(standing(&list, "other", now), Standing::None);
        // A lifetime licence has no end.
        let life = ara_licenses::issue(&sk, "dev-1", "pro", 1, "n3", None).unwrap();
        activate_with(&dir, &pk, "dev-1", "pro", &life).unwrap();
        assert_eq!(standing(&licenses(&dir), "pro", now), Standing::Active(None));
        assert_eq!(date_text(0), "1970-01-01");
        assert_eq!(date_text(1_700_000_000), "2023-11-14");
        assert_eq!(date_text(1_782_864_000), "2026-07-01");
        // Clock rollback: the latest time seen wins over an earlier system clock.
        let d2 = temp("clock");
        assert_eq!(trusted_now_at(&d2, 10_000_000), 10_000_000);
        assert_eq!(trusted_now_at(&d2, 5_000_000), 10_000_000);
        assert_eq!(trusted_now_at(&d2, 10_000_000 + 7200), 10_000_000 + 7200);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&d2);
    }

    #[test]
    fn the_builds_own_key_rejects_a_code_signed_by_someone_else() {
        let dir = temp("wrongkey");
        let (sk, _pk) = ara_crypto::generate_keypair().unwrap();
        let code = ara_licenses::issue(&sk, "dev-1", "study-assistant", 1, "n", None).unwrap();
        assert!(activate(&dir, "dev-1", "study-assistant", &code).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rows_carry_price_and_owned_state() {
        let json = r#"{"version":3,"addons":[
            {"id":"a1","kind":"roles","name_ar":"دور","name_en":"Role","desc_ar":"و","desc_en":"D",
             "version":1,"status":"available","price_egp_eg":199,"price_usd_low":"5",
             "price_usd_mid":"9","price_usd_high":"19","pack_url":"https://x/y.pack"},
            {"id":"a2","kind":"roles","name_ar":"ب","name_en":"B","desc_ar":"و","desc_en":"D",
             "version":1,"status":"coming_soon","price_egp_eg":99,"price_usd_low":"3",
             "price_usd_mid":"5","price_usd_high":"9"}]}"#;
        let m = ara_licenses::parse_manifest(json).unwrap();
        let eg = Pricing::new("EG", None);
        let list = rows(&m, &[], 0, false, &eg);
        assert_eq!(list[0].name, "Role");
        assert_eq!(list[0].price, "199 EGP");
        assert!(list[0].available);
        assert!(!list[1].available);
        // A coming-soon add-on still shows its price.
        assert_eq!(list[1].price, "99 EGP");
        let ar = rows(&m, &[], 0, true, &eg);
        assert_eq!(ar[0].name, "دور");
    }

    #[test]
    fn currency_follows_the_region_with_an_override_and_the_phones_tiers() {
        let m = ara_licenses::parse_manifest(
            r#"{"version":3,"addons":[{"id":"a1","kind":"roles","name_ar":"د","name_en":"R","desc_ar":"و","desc_en":"D",
            "version":1,"status":"available","price_egp_eg":199,"price_usd_low":"5","price_usd_mid":"9","price_usd_high":"19"}]}"#,
        )
        .unwrap();
        let a = &m.addons[0];
        let t = |region: &str, c: Option<Currency>| Pricing::new(region, c).text(a);
        assert_eq!(t("EG", None), "199 EGP");
        assert_eq!(t("eg", None), "199 EGP");
        assert_eq!(t("US", None), "$19");
        assert_eq!(t("SA", None), "$9");
        assert_eq!(t("PK", None), "$5");
        assert_eq!(t("", None), "$19");
        // Override wins both ways; USD in Egypt uses the low tier.
        assert_eq!(t("EG", Some(Currency::Usd)), "$5");
        assert_eq!(t("US", Some(Currency::Egp)), "199 EGP");
        assert_eq!(Currency::from_setting("usd"), Some(Currency::Usd));
        assert_eq!(Currency::from_setting("auto"), None);
        assert_eq!(Currency::from_setting("junk"), None);
        assert_eq!(Currency::setting(Some(Currency::Egp)), "egp");
    }

    #[test]
    fn order_status_is_read_conservatively_and_the_pending_order_survives_a_restart() {
        assert_eq!(parse_status(r#"{"status":"pending"}"#), OrderState::UnderReview);
        assert_eq!(parse_status("garbage"), OrderState::UnderReview);
        assert_eq!(parse_status(r#"{"status":"approved"}"#), OrderState::UnderReview);
        assert_eq!(parse_status(r#"{"status":"approved","code":" abc "}"#), OrderState::Approved("abc".into()));
        assert_eq!(parse_status(r#"{"status":"rejected"}"#), OrderState::Rejected);
        let d = temp("order");
        assert!(load_order(&d).is_none());
        let o = PendingOrder { order_id: "o1".into(), addon_id: "a1".into() };
        save_order(&d, &o).unwrap();
        assert_eq!(load_order(&d), Some(o));
        clear_order(&d);
        assert!(load_order(&d).is_none());
    }
}
