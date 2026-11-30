//! Model catalog, downloads, local generation and ARA Cloud, with no UI.

use ara_core_api::{AraError, AraResult, CancellationToken};
use ara_inference::{ChatMessage, GenerationParams, Role};
use ara_model_manager::{InstallState, ModelStore, StoragePolicy};
use ara_model_registry::ModelRegistry;
use std::path::Path;
use std::sync::{Arc, Mutex};

const CATALOG: &str = include_str!("../../../catalog/models.json");

/// Default ARA Cloud endpoint (override with ARA_CLOUD_URL; https only).
const CLOUD_URL: &str = "https://ara-proxy.zeroxjacks.workers.dev";
pub const CLOUD_ID: &str = "ara-cloud";

#[derive(Clone, Debug)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub size_gb: f64,
    pub installed: bool,
    pub cloud: bool,
}

pub struct Engine {
    registry: ModelRegistry,
    store: ModelStore,
    cloud_url: String,
    install_id: String,
    busy: Mutex<()>,
}

impl Engine {
    pub fn open(dir: &Path) -> AraResult<Self> {
        Ok(Self {
            registry: ModelRegistry::from_json(CATALOG)?,
            store: ModelStore::open(dir.join("models"))?,
            cloud_url: std::env::var("ARA_CLOUD_URL").unwrap_or_else(|_| CLOUD_URL.to_string()),
            install_id: install_id(dir)?,
            busy: Mutex::new(()),
        })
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
        v.push(ModelInfo {
            id: CLOUD_ID.into(),
            name: "ARA Cloud (أونلاين)".into(),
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
        self.store.download(&spec, &StoragePolicy::default(), &CancellationToken::new(), &mut |p| {
            let pct = if p.total > 0 { p.downloaded * 100 / p.total } else { 0 };
            if pct != last {
                last = pct;
                progress(pct);
            }
        })?;
        Ok(())
    }

    /// Streams the reply through `on_text`. `msgs` are (role, content).
    pub fn chat(&self, id: &str, msgs: &[(String, String)], on_text: &mut dyn FnMut(&str)) -> AraResult<()> {
        let _one_at_a_time = self.busy.lock().map_err(|_| AraError::Internal("lock".into()))?;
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
        if id == CLOUD_ID {
            return self.chat_cloud(&chat, on_text);
        }
        let spec = self.registry.get(id).ok_or_else(|| AraError::NotFound(format!("model {id}")))?;
        if self.store.state(spec) != InstallState::Installed {
            return Err(AraError::NotFound("النموذج غير منزّل".into()));
        }
        generate_local(&self.store.model_path(&spec.id), &chat, on_text)
    }

    fn chat_cloud(&self, chat: &[ChatMessage], on_text: &mut dyn FnMut(&str)) -> AraResult<()> {
        use ara_cloud::{
            proxy::{ProxyInfo, ProxyModel},
            NetworkPolicy,
        };
        use ara_inference::LoadedModel;
        let info = Arc::new(Mutex::new(ProxyInfo::default()));
        let mut m = ProxyModel::new(&self.cloud_url, &self.install_id, NetworkPolicy::Online, info)?;
        m.generate_chat(chat, &GenerationParams::default(), &CancellationToken::new(), on_text)?;
        Ok(())
    }
}

#[cfg(feature = "llama")]
fn generate_local(path: &Path, chat: &[ChatMessage], on_text: &mut dyn FnMut(&str)) -> AraResult<()> {
    use ara_inference::{llama::LlamaEngine, InferenceEngine, LoadParams};
    let mut model = LlamaEngine.load(path, &LoadParams::default())?;
    let params = GenerationParams { max_tokens: 512, ..Default::default() };
    model.generate_chat(chat, &params, &CancellationToken::new(), on_text)?;
    Ok(())
}

#[cfg(not(feature = "llama"))]
fn generate_local(_: &Path, _: &[ChatMessage], _: &mut dyn FnMut(&str)) -> AraResult<()> {
    Err(AraError::Internal("this build has no inference engine".into()))
}

/// Stable random id for ARA Cloud quotas. Not linked to a name or account.
fn install_id(dir: &Path) -> AraResult<String> {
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
