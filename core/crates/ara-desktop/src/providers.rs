//! Providers the user brings their own API key for (API Hub).
//!
//! Only metadata lives here: a name, an https base URL, a model id and whether
//! the user allowed this provider to be used. The key itself never enters this
//! file; it is sealed by `keystore::save_secret` into its own file.
//!
//! Sending to a provider needs the per-provider consent flag, the same shape as
//! the ARA Cloud consent, and strict offline blocks the whole section.

use ara_core_api::{AraError, AraResult};
use serde_json::{json, Value};

/// One provider as stored in settings.json.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub model: String,
    /// The user allowed sending to this provider. Off until they say so.
    pub allowed: bool,
}

impl Provider {
    fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "base_url": self.base_url,
            "model": self.model,
            "allowed": self.allowed,
        })
    }

    fn from_json(v: &Value) -> Option<Self> {
        Some(Self {
            id: v["id"].as_str()?.to_string(),
            name: v["name"].as_str()?.to_string(),
            base_url: v["base_url"].as_str()?.to_string(),
            model: v["model"].as_str()?.to_string(),
            allowed: v["allowed"].as_bool().unwrap_or(false),
        })
    }
}

/// A base URL is https, or http only for a loopback address with a port (a
/// provider you run yourself). Anything else is refused before it is stored.
pub fn check_base_url(url: &str) -> AraResult<String> {
    let u = url.trim().trim_end_matches('/');
    if u.is_empty() {
        return Err(AraError::InvalidInput("a provider needs a base URL".into()));
    }
    if let Some(rest) = u.strip_prefix("https://") {
        if rest.is_empty() || rest.contains(' ') || rest.contains('@') {
            return Err(AraError::InvalidInput("that https URL is not usable".into()));
        }
        return Ok(u.to_string());
    }
    if let Some(rest) = u.strip_prefix("http://") {
        // The loopback check takes host:port, so the path is split off first.
        let (authority, path) = match rest.split_once('/') {
            Some((a, p)) => (a, Some(p)),
            None => (rest, None),
        };
        let checked = ara_cloud::validate_loopback_url(&format!("http://{authority}"))?;
        return Ok(match path {
            Some(p) => format!("{checked}/{p}"),
            None => checked,
        });
    }
    Err(AraError::InvalidInput(
        "a provider base URL must start with https://".into(),
    ))
}

/// A model id is required; a provider without one cannot be sent to.
pub fn check_model(model: &str) -> AraResult<String> {
    let m = model.trim();
    if m.is_empty() {
        return Err(AraError::InvalidInput("a provider needs a model id".into()));
    }
    if m.len() > 120 || m.chars().any(|c| c.is_control() || c == ' ') {
        return Err(AraError::InvalidInput("that model id is not usable".into()));
    }
    Ok(m.to_string())
}

/// Providers saved in `settings`, in the order the user added them.
pub fn load(settings: &Value) -> Vec<Provider> {
    settings["providers"]
        .as_array()
        .map(|a| a.iter().filter_map(Provider::from_json).collect())
        .unwrap_or_default()
}

pub fn store(settings: &mut Value, list: &[Provider]) {
    settings["providers"] = Value::Array(list.iter().map(Provider::to_json).collect());
}

/// Add a provider after checking its URL and model. A duplicate URL+model is
/// refused so the list cannot fill with the same entry twice.
pub fn add(settings: &mut Value, name: &str, base_url: &str, model: &str) -> AraResult<Provider> {
    let base_url = check_base_url(base_url)?;
    let model = check_model(model)?;
    let mut list = load(settings);
    if list
        .iter()
        .any(|p| p.base_url == base_url && p.model == model)
    {
        return Err(AraError::InvalidInput("that provider is already added".into()));
    }
    let name = name.trim();
    let provider = Provider {
        id: format!("p{}", list.len() + 1),
        name: if name.is_empty() {
            base_url
                .trim_start_matches("https://")
                .split('/')
                .next()
                .unwrap_or("provider")
                .to_string()
        } else {
            name.to_string()
        },
        base_url,
        model,
        allowed: false,
    };
    list.push(provider.clone());
    store(settings, &list);
    Ok(provider)
}

/// Remove one provider and say whether it was there.
pub fn remove(settings: &mut Value, id: &str) -> bool {
    let mut list = load(settings);
    let before = list.len();
    list.retain(|p| p.id != id);
    let removed = list.len() != before;
    if removed {
        store(settings, &list);
    }
    removed
}

/// Record the user's consent for one provider.
pub fn set_allowed(settings: &mut Value, id: &str, allowed: bool) -> AraResult<()> {
    let mut list = load(settings);
    let p = list
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| AraError::NotFound("no such provider".into()))?;
    p.allowed = allowed;
    store(settings, &list);
    Ok(())
}

/// The provider a request may go to: present and allowed.
pub fn usable(settings: &Value, id: &str) -> Option<Provider> {
    load(settings).into_iter().find(|p| p.id == id && p.allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_is_required_but_a_local_provider_may_use_http() {
        assert!(check_base_url("https://api.example.com/v1").is_ok());
        assert!(check_base_url("http://api.example.com/v1").is_err());
        assert!(check_base_url("ftp://api.example.com").is_err());
        assert!(check_base_url("https://").is_err());
        assert!(check_base_url("https://user:pw@api.example.com").is_err());
        assert!(check_base_url("http://127.0.0.1:8080/v1").is_ok());
        assert!(check_base_url("http://example.com:8080").is_err());
    }

    #[test]
    fn adding_removing_and_allowing() {
        let mut s = json!({});
        let p = add(&mut s, "DeepSeek", "https://api.deepseek.com/v1", "deepseek-chat").unwrap();
        assert_eq!(p.name, "DeepSeek");
        assert!(!p.allowed);
        assert_eq!(load(&s).len(), 1);
        // The same URL and model again is refused.
        assert!(add(&mut s, "", "https://api.deepseek.com/v1", "deepseek-chat").is_err());
        // A provider that is not allowed yet cannot be used.
        assert!(usable(&s, &p.id).is_none());
        set_allowed(&mut s, &p.id, true).unwrap();
        assert_eq!(usable(&s, &p.id).unwrap().model, "deepseek-chat");
        assert!(remove(&mut s, &p.id));
        assert!(!remove(&mut s, &p.id));
        assert!(load(&s).is_empty());
    }

    #[test]
    fn the_stored_entry_never_holds_a_key() {
        let mut s = json!({});
        add(&mut s, "Kimi", "https://api.moonshot.ai/v1", "kimi-k2").unwrap();
        let text = s.to_string();
        assert!(!text.contains("key"));
        assert!(!text.contains("secret"));
    }

    #[test]
    fn a_bad_model_id_is_refused() {
        assert!(check_model("").is_err());
        assert!(check_model("has space").is_err());
        assert!(check_model("gpt-4o-mini").is_ok());
    }
}
