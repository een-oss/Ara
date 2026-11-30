//! Model catalog, downloads, local generation and ARA Cloud, with no UI.

use ara_core_api::{AraError, AraResult, CancellationToken};
use ara_inference::{ChatMessage, GenerationParams, Role};
use ara_model_manager::{InstallState, ModelStore, StoragePolicy};
use ara_model_registry::ModelRegistry;
use std::path::Path;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

const CATALOG: &str = include_str!("../../../catalog/models.json");

/// Default ARA Cloud endpoint (override with ARA_CLOUD_URL: https, or http://127.0.0.1:PORT for a local ara-server).
const CLOUD_URL: &str = "https://ara-proxy.zeroxjacks.workers.dev";
pub const CLOUD_ID: &str = "ara-cloud";
pub const CONSENT_REQUIRED: &str = "consent_required";
/// Model ids for a provider the user brought a key for: `hub:<provider id>`.
pub const HUB_PREFIX: &str = "hub:";

#[derive(Clone, Debug)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub size_gb: f64,
    pub installed: bool,
    pub cloud: bool,
}

pub struct Engine {
    dir: std::path::PathBuf,
    registry: ModelRegistry,
    store: ModelStore,
    cloud_url: String,
    install_id: String,
    busy: Mutex<()>,
    strict_offline: AtomicBool,
}

impl Engine {
    pub fn open(dir: &Path) -> AraResult<Self> {
        Ok(Self {
            dir: dir.to_path_buf(),
            registry: ModelRegistry::from_json(CATALOG)?,
            store: ModelStore::open(dir.join("models"))?,
            cloud_url: std::env::var("ARA_CLOUD_URL").unwrap_or_else(|_| CLOUD_URL.to_string()),
            install_id: install_id(dir)?,
            busy: Mutex::new(()),
            strict_offline: AtomicBool::new(false),
        })
    }

    /// The ARA proxy address orders and ARA Cloud talk to.
    pub fn cloud_base(&self) -> String {
        self.cloud_url.clone()
    }

    /// True when ARA Cloud points at a server on this PC (http://127.0.0.1).
    pub fn cloud_is_local(&self) -> bool {
        ara_cloud::validate_loopback_url(&self.cloud_url).is_ok()
    }

    fn settings(&self) -> serde_json::Value {
        std::fs::read_to_string(self.dir.join("settings.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| serde_json::json!({}))
    }

    /// Providers the user added and allowed, in the order they added them.
    pub fn hub_providers(&self) -> Vec<crate::providers::Provider> {
        crate::providers::load(&self.settings())
            .into_iter()
            .filter(|p| p.allowed)
            .collect()
    }

    fn provider_key_path(&self, id: &str) -> std::path::PathBuf {
        self.dir.join("providers").join(format!("{id}.key"))
    }

    /// Store the API key for a provider. It is sealed by the OS keystore and
    /// never written into settings.json.
    pub fn set_provider_key(&self, id: &str, key: &str) -> AraResult<()> {
        if !self
            .settings()
            .get("providers")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().any(|p| p["id"].as_str() == Some(id)))
            .unwrap_or(false)
        {
            return Err(AraError::NotFound("no such provider".into()));
        }
        let dir = self.dir.join("providers");
        std::fs::create_dir_all(&dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
        }
        crate::keystore::save_secret(&self.provider_key_path(id), key.trim())
    }

    pub fn has_provider_key(&self, id: &str) -> bool {
        self.provider_key_path(id).exists()
    }

    pub fn set_strict_offline(&self, enabled: bool) {
        self.strict_offline.store(enabled, Ordering::SeqCst);
    }

    pub fn models(&self) -> Vec<ModelInfo> {
        let mut v: Vec<ModelInfo> = self
            .registry
            .iter()
            .map(|m| ModelInfo {
                id: m.id.clone(),
                name: m.display_name.clone(),
                size_gb: m.file_size_bytes as f64 / 1e9,
                installed: self.store.state(m) == InstallState::Installed,
                cloud: false,
            })
            .collect();
        for p in self.hub_providers() {
            v.push(ModelInfo {
                id: format!("{HUB_PREFIX}{}", p.id),
                name: format!("{} · {}", p.name, p.model),
                size_gb: 0.0,
                installed: self.has_provider_key(&p.id),
                cloud: true,
            });
        }
        v.push(ModelInfo {
            id: CLOUD_ID.into(),
            name: crate::i18n::tr("d_cloud_model"),
            size_gb: 0.0,
            installed: true,
            cloud: true,
        });
        v
    }

    pub fn download(&self, id: &str, progress: &mut dyn FnMut(u64)) -> AraResult<()> {
        let spec = self
            .registry
            .get(id)
            .cloned()
            .ok_or_else(|| AraError::NotFound(format!("model {id}")))?;
        let mut last = u64::MAX;
        self.store.download(
            &spec,
            &StoragePolicy::default(),
            &CancellationToken::new(),
            &mut |p| {
                let pct = if p.total > 0 {
                    p.downloaded * 100 / p.total
                } else {
                    0
                };
                if pct != last {
                    last = pct;
                    progress(pct);
                }
            },
        )?;
        Ok(())
    }

    /// Streams the reply through `on_text`. `msgs` are (role, content).
    pub fn chat(
        &self,
        id: &str,
        msgs: &[(String, String)],
        cloud_consent: bool,
        on_text: &mut dyn FnMut(&str),
    ) -> AraResult<()> {
        if id == CLOUD_ID && self.strict_offline.load(Ordering::SeqCst) {
            return Err(AraError::Unsupported("strict offline".into()));
        }
        // Defense in depth: even if the UI is wrong, no online request is
        // built or sent without consent.
        if id == CLOUD_ID && !cloud_consent {
            return Err(AraError::Unsupported(CONSENT_REQUIRED.into()));
        }
        let _one_at_a_time = self
            .busy
            .lock()
            .map_err(|_| AraError::Internal("lock".into()))?;
        let chat: Vec<ChatMessage> = msgs
            .iter()
            .filter_map(|(r, c)| {
                let role = match r.as_str() {
                    "system" => Role::System,
                    "assistant" => Role::Assistant,
                    "user" => Role::User,
                    _ => return None,
                };
                Some(ChatMessage::new(role, c.as_str()))
            })
            .collect();
        if chat.is_empty() {
            return Err(AraError::InvalidInput("no messages".into()));
        }
        if let Some(pid) = id.strip_prefix(HUB_PREFIX) {
            return self.chat_hub(pid, &chat, on_text);
        }
        if id == CLOUD_ID {
            return self.chat_cloud(&chat, on_text);
        }
        let spec = self
            .registry
            .get(id)
            .ok_or_else(|| AraError::NotFound(format!("model {id}")))?;
        if self.store.state(spec) != InstallState::Installed {
            return Err(AraError::NotFound(crate::i18n::tr("d_not_installed")));
        }
        generate_local(&self.store.model_path(&spec.id), &chat, on_text)
    }

    /// Local-only bounded skill/tool turn for missions.
    pub fn agent_turn(&self, id: &str, prompt: &str) -> AraResult<String> {
        self.agent_turn_with(id, prompt, &CancellationToken::new())
    }

    /// Same, but the user's stop button reaches the generation loop.
    pub fn agent_turn_with(
        &self,
        id: &str,
        prompt: &str,
        cancel: &CancellationToken,
    ) -> AraResult<String> {
        self.agent_turn_persona(id, prompt, cancel, "general")
    }

    /// A turn in a specialist mode: the persona's instructions, skills and
    /// temperature apply to the generation.
    pub fn agent_turn_persona(
        &self,
        id: &str,
        prompt: &str,
        cancel: &CancellationToken,
        persona_id: &str,
    ) -> AraResult<String> {
        if id == CLOUD_ID {
            return Err(AraError::Unsupported(
                "Tasks currently require an installed local model".into(),
            ));
        }
        let _one = self
            .busy
            .lock()
            .map_err(|_| AraError::Internal("engine lock".into()))?;
        let spec = self
            .registry
            .get(id)
            .ok_or_else(|| AraError::NotFound("model".into()))?;
        if self.store.state(spec) != InstallState::Installed {
            return Err(AraError::NotFound("local model not installed".into()));
        }
        let persona = ara_tools::personas::find(persona_id)?;
        agent_local(&self.store.model_path(id), prompt, cancel, Some(&persona))
    }

    /// Send to a provider the user brought a key for. The provider's own
    /// consent flag is the gate, strict offline blocks it before any socket,
    /// and the key comes from the sealed file, never from settings.
    fn chat_hub(
        &self,
        pid: &str,
        chat: &[ChatMessage],
        on_text: &mut dyn FnMut(&str),
    ) -> AraResult<()> {
        use ara_inference::LoadedModel;
        if self.strict_offline.load(Ordering::SeqCst) {
            return Err(AraError::Unsupported("strict offline".into()));
        }
        let p = self
            .hub_providers()
            .into_iter()
            .find(|p| p.id == pid)
            .ok_or_else(|| AraError::Unsupported(CONSENT_REQUIRED.into()))?;
        let key = crate::keystore::load_secret(&self.provider_key_path(pid))?
            .ok_or_else(|| AraError::NotFound("no API key for this provider".into()))?;
        let mut m = ara_cloud::CloudModel::new(
            &p.base_url,
            &key,
            &p.model,
            32_768,
            true,
            ara_cloud::NetworkPolicy::Online,
        )?;
        m.generate_chat(
            chat,
            &GenerationParams::default(),
            &CancellationToken::new(),
            on_text,
        )?;
        Ok(())
    }

    fn chat_cloud(&self, chat: &[ChatMessage], on_text: &mut dyn FnMut(&str)) -> AraResult<()> {
        use ara_cloud::{
            proxy::{ProxyInfo, ProxyModel},
            NetworkPolicy,
        };
        use ara_inference::LoadedModel;
        let info = Arc::new(Mutex::new(ProxyInfo::default()));
        let mut m = if self.cloud_url.starts_with("http://") {
            // Self-hosted ara-server on this PC (loopback only, checked by the core).
            ProxyModel::new_local(
                &self.cloud_url,
                &self.install_id,
                NetworkPolicy::Online,
                info,
            )?
        } else {
            ProxyModel::new(
                &self.cloud_url,
                &self.install_id,
                NetworkPolicy::Online,
                info,
            )?
        };
        m.generate_chat(
            chat,
            &GenerationParams::default(),
            &CancellationToken::new(),
            on_text,
        )?;
        Ok(())
    }
}

#[cfg(feature = "llama")]
fn generate_local(
    path: &Path,
    chat: &[ChatMessage],
    on_text: &mut dyn FnMut(&str),
) -> AraResult<()> {
    use ara_inference::{llama::LlamaEngine, InferenceEngine, LoadParams};
    let mut model = LlamaEngine.load(path, &LoadParams::default())?;
    let params = GenerationParams {
        max_tokens: 512,
        ..Default::default()
    };
    model.generate_chat(chat, &params, &CancellationToken::new(), on_text)?;
    Ok(())
}

#[cfg(not(feature = "llama"))]
fn generate_local(_: &Path, _: &[ChatMessage], _: &mut dyn FnMut(&str)) -> AraResult<()> {
    Err(AraError::Internal(
        "this build has no inference engine".into(),
    ))
}

#[cfg(feature = "llama")]
fn agent_local(
    path: &Path,
    prompt: &str,
    cancel: &CancellationToken,
    persona: Option<&ara_tools::personas::Persona>,
) -> AraResult<String> {
    use ara_inference::{llama::LlamaEngine, InferenceEngine, LoadParams};
    let mut model = LlamaEngine.load(path, &LoadParams::default())?;
    run_agent(&mut *model, prompt, cancel, persona)
}
fn run_agent(
    model: &mut dyn ara_inference::LoadedModel,
    prompt: &str,
    cancel: &CancellationToken,
    persona: Option<&ara_tools::personas::Persona>,
) -> AraResult<String> {
    let tools = pure_tools()?;
    let skills = local_skills();
    let grants = ara_tools::policy::PermissionStore::default();
    let c = ara_coordinator::Coordinator { tools: &tools, skills: &skills, grants: &grants, services: None, extra_system: "Only local pure tools are available. Do not claim to have used the internet or taken external actions.", persona };
    let result = c.run_turn(
        model,
        &[],
        prompt,
        &GenerationParams {
            max_tokens: 400,
            ..Default::default()
        },
        cancel,
        &mut |_| {},
    )?;
    // The engine stops its decode loop on cancellation and returns the text it
    // produced so far; a stop must never be reported as ordinary progress.
    cancel.check()?;
    Ok(result.text)
}
#[cfg(not(feature = "llama"))]
fn agent_local(
    _: &Path,
    _: &str,
    _: &CancellationToken,
    _: Option<&ara_tools::personas::Persona>,
) -> AraResult<String> {
    Err(AraError::Unsupported(
        "this build has no inference engine".into(),
    ))
}

pub fn pure_tools() -> AraResult<ara_tools::ToolRegistry> {
    let mut registry = ara_tools::ToolRegistry::empty();
    for m in ara_tools::builtin::core_manifests() {
        registry.register(m)?;
    }
    Ok(registry)
}
pub fn local_skills() -> Vec<ara_tools::skills::SkillManifest> {
    let ids: Vec<_> = ara_tools::builtin::core_manifests()
        .into_iter()
        .map(|m| m.id)
        .collect();
    ara_tools::skills::builtin_skills()
        .into_iter()
        .filter_map(|mut s| {
            s.tools.retain(|id| ids.contains(id));
            if s.tools.is_empty() {
                None
            } else {
                s.description = format!("Desktop local subset: {}", s.tools.join(", "));
                s.instructions.push_str(" On Windows only the tools listed here are available. No posting, alarms, messaging or other external actions.");
                Some(s)
            }
        })
        .collect()
}

/// Stable random id for ARA Cloud quotas. Not linked to a name or account.
pub(crate) fn install_id(dir: &Path) -> AraResult<String> {
    let p = dir.join("install_id");
    if let Ok(s) = std::fs::read_to_string(&p) {
        let s = s.trim().to_string();
        if s.len() >= 16 {
            return Ok(s);
        }
    }
    let k = ara_crypto::generate_key()?;
    let id: String = k.iter().take(16).map(|b| format!("{b:02x}")).collect();
    std::fs::write(&p, &id)?;
    Ok(id)
}

/// Text for an error in the current UI language. ARA Cloud errors reuse the
/// phone app's strings (`online_*`, see OnlineSection.kt).
pub fn friendly_error(e: &AraError) -> String {
    friendly_error_in(&crate::i18n::current(), e)
}

pub fn friendly_error_in(lang: &str, e: &AraError) -> String {
    use crate::i18n::tr_in;
    let raw = e.to_string();
    if raw.contains(CONSENT_REQUIRED) {
        return tr_in(lang, "d_cancelled");
    }
    if let Some(i) = raw.find("ara_cloud:") {
        let code: String = raw[i + "ara_cloud:".len()..]
            .chars()
            .take_while(|c| c.is_alphabetic() || *c == '_')
            .collect();
        let key = match code.as_str() {
            "user_quota" => "online_quota_used",
            "slow_down" | "ip_limit" | "registration_closed" | "busy" => "online_slow_down",
            "global_cap" => "online_global_cap",
            "disabled" => "online_disabled",
            "too_long" => "online_too_long",
            _ => "online_failed",
        };
        return tr_in(lang, key);
    }
    if raw.contains("strict offline") {
        return tr_in(lang, "d_strict");
    }
    format!("{}{raw}", tr_in(lang, "d_error"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> (Engine, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "ara-eng-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        (Engine::open(&dir).unwrap(), dir)
    }

    #[cfg(feature = "llama")]
    #[test]
    #[ignore = "requires a verified downloaded model in ARA_SMOKE_HOME"]
    fn real_local_inference_and_task_coordinator() {
        let home = std::env::var("ARA_SMOKE_HOME").expect("ARA_SMOKE_HOME");
        let engine = Engine::open(Path::new(&home)).unwrap();
        let id = "qwen2.5-0.5b-instruct-q4_k_m";
        let mut response = String::new();
        engine
            .chat(
                id,
                &[("user".into(), "Reply with the word hello.".into())],
                false,
                &mut |s| response.push_str(s),
            )
            .unwrap();
        assert!(!response.trim().is_empty());
        println!("chat response: {response}");
        let result = engine
            .agent_turn(id, "Reply DONE: followed by the word hello.")
            .unwrap();
        assert!(!result.trim().is_empty());
        println!("coordinator response: {result}");
    }

    #[test]
    fn coordinator_runs_with_a_scripted_local_model() {
        struct Fake;
        impl ara_inference::LoadedModel for Fake {
            fn context_len(&self) -> u32 {
                8192
            }
            fn trained_context_len(&self) -> u32 {
                8192
            }
            fn count_tokens(&self, s: &str) -> AraResult<u32> {
                Ok(s.len() as u32 / 4)
            }
            fn generate_chat(
                &mut self,
                _: &[ChatMessage],
                _: &GenerationParams,
                _: &CancellationToken,
                out: &mut dyn FnMut(&str),
            ) -> AraResult<ara_inference::GenerationStats> {
                out("DONE: Local test result");
                Ok(ara_inference::GenerationStats {
                    prompt_tokens: 1,
                    generated_tokens: 5,
                    prompt_eval_ms: 0,
                    time_to_first_token_ms: 0,
                    generation_ms: 1,
                    tokens_per_sec: 5.0,
                    stop_reason: ara_inference::StopReason::EndOfGeneration,
                    reused_prompt_tokens: 0,
                })
            }
        }
        assert!(run_agent(
            &mut Fake,
            "Write a short answer",
            &CancellationToken::new(),
            None
        )
        .unwrap()
        .contains("Local test result"));
    }

    #[test]
    fn pure_registry_cannot_dispatch_host_or_service_actions() {
        let tools = pure_tools().unwrap();
        let grants = ara_tools::policy::PermissionStore::default();
        let calc = ara_tools::ToolCall {
            tool: "calculator".into(),
            arguments: serde_json::json!({"expression":"2+2"}),
        };
        assert!(matches!(
            tools.dispatch(&calc, &grants, false),
            ara_tools::Dispatch::Done { .. }
        ));
        let bad = ara_tools::ToolCall {
            tool: "sms_compose".into(),
            arguments: serde_json::json!({}),
        };
        assert!(matches!(
            tools.dispatch(&bad, &grants, true),
            ara_tools::Dispatch::Denied { .. }
        ));
    }

    #[test]
    fn strict_offline_blocks_even_with_consent() {
        let (e, dir) = engine();
        e.set_strict_offline(true);
        let r = e.chat(CLOUD_ID, &[], true, &mut |_| panic!("must not generate"));
        assert!(r.unwrap_err().to_string().contains("strict offline"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cloud_without_consent_fails_before_any_network_use() {
        let (mut e, dir) = engine();
        // Unroutable on purpose: if a request were attempted the error would
        // be a network error, not the consent error.
        e.cloud_url = "https://127.0.0.1:1".into();
        let mut got = String::new();
        let r = e.chat(CLOUD_ID, &[("user".into(), "hi".into())], false, &mut |t| {
            got.push_str(t)
        });
        let err = r.unwrap_err().to_string();
        assert!(err.contains(CONSENT_REQUIRED), "{err}");
        assert!(got.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cloud_with_consent_reaches_the_network_layer() {
        let (mut e, dir) = engine();
        e.cloud_url = "https://127.0.0.1:1".into();
        let r = e.chat(CLOUD_ID, &[("user".into(), "hi".into())], true, &mut |_| {});
        let err = r.unwrap_err().to_string();
        assert!(!err.contains(CONSENT_REQUIRED), "{err}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn friendly_errors_are_arabic_not_codes() {
        let q = friendly_error_in(
            "ar",
            &AraError::InsufficientResources("ara_cloud:user_quota".into()),
        );
        assert!(q.contains("إجابات اليوم") && !q.contains("ara_cloud"));
        let o = friendly_error_in("ar", &AraError::Io("ara_cloud:upstream_failed".into()));
        assert!(!o.contains("ara_cloud"));
        assert!(
            friendly_error_in("ar", &AraError::Unsupported(CONSENT_REQUIRED.into()))
                .contains("موافقتك")
        );
    }
}

#[cfg(test)]
mod hub_tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ara-engine-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn provider(dir: &std::path::Path, allowed: bool) {
        let settings = serde_json::json!({
            "providers": [{
                "id": "p1",
                "name": "DeepSeek",
                "base_url": "https://api.deepseek.com/v1",
                "model": "deepseek-chat",
                "allowed": allowed,
            }]
        });
        std::fs::write(dir.join("settings.json"), settings.to_string()).unwrap();
    }

    #[test]
    fn a_provider_appears_as_a_model_only_once_it_is_allowed() {
        let dir = temp("allowed");
        let e = Engine::open(&dir).unwrap();
        provider(&dir, false);
        assert!(e.models().iter().all(|m| !m.id.starts_with(HUB_PREFIX)));
        provider(&dir, true);
        let m = e
            .models()
            .into_iter()
            .find(|m| m.id == "hub:p1")
            .expect("the allowed provider is offered");
        assert_eq!(m.name, "DeepSeek · deepseek-chat");
        assert!(!m.installed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_provider_without_consent_is_refused_before_the_key_is_read() {
        let dir = temp("consent");
        let e = Engine::open(&dir).unwrap();
        provider(&dir, false);
        let err = e
            .chat("hub:p1", &[("user".into(), "hi".into())], false, &mut |_| {})
            .unwrap_err();
        assert!(err.to_string().contains(CONSENT_REQUIRED), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strict_offline_blocks_a_provider_before_any_request() {
        let dir = temp("strict");
        let e = Engine::open(&dir).unwrap();
        provider(&dir, true);
        e.set_strict_offline(true);
        let err = e
            .chat("hub:p1", &[("user".into(), "hi".into())], true, &mut |_| {})
            .unwrap_err();
        assert!(err.to_string().contains("strict offline"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_allowed_provider_with_no_key_says_so() {
        let dir = temp("nokey");
        let e = Engine::open(&dir).unwrap();
        provider(&dir, true);
        let err = e
            .chat("hub:p1", &[("user".into(), "hi".into())], false, &mut |_| {})
            .unwrap_err();
        assert!(err.to_string().contains("no API key"), "{err}");
        e.set_provider_key("p1", "sk-test").unwrap();
        assert!(e.has_provider_key("p1"));
        let m = e.models().into_iter().find(|m| m.id == "hub:p1").unwrap();
        assert!(m.installed);
        assert!(e.set_provider_key("p9", "sk-test").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
