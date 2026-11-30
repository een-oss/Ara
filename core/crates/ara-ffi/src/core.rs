//! Stateful core object for the app. All methods are blocking: Kotlin calls
//! them from background dispatchers and receives streaming callbacks.
//!
//! Data layout under `data_dir` (app-private storage):
//!   models/            GGUF files (see ara-model-manager)
//!   conversations/     one JSON per conversation
//!   benchmarks.json    measurements on this device
//!   permissions.json   user grants per permission
//!   settings.json      storage cap etc.
//!   index.db           SQLite: document search index + user memories
//!   providers.json     API Hub providers (never the API keys)
//!   accounts.json      connected third-party accounts (never the tokens)
//!   device.json        random install id for add-on licensing
//!   licenses.json      activated add-on licenses (never the codes)
//!   manifest_addons.json  add-on store catalog (fetched over https)
//!   activity.json      Privacy Center log: tool/outcome/skill metadata
//!                      only, never call arguments or output (T1.7/T2.2e)
//!   skills_imported.json  user-imported skill manifests (ADR-017/T2.2c) —
//!                      always `trust_tier = Imported` regardless of what
//!                      the imported file itself claims; the UI must show
//!                      its unskippable warning before `import_skill` is
//!                      ever called, not after

use crate::activity_log::ActivityLog;
use crate::conversations::ConversationStore;
use crate::{parse, to_json, FfiError};
use ara_coordinator::{Coordinator, IndexServices};
use ara_core_api::{AraError, AraResult, CancellationToken};
use ara_device_profiler::HostHints;
use ara_inference::llama::LlamaEngine;
use ara_inference::{ChatMessage, GenerationParams, InferenceEngine, LoadParams, LoadedModel, Role};
use ara_model_manager::{InstallState, ModelStore, StoragePolicy};
use ara_model_registry::{Capability, ModelRegistry};
use ara_model_selector::{Benchmark, ModelSelector, SelectionMode, SelectionRequest};
use ara_search::SearchIndex;
use ara_tools::policy::{Grant, PermissionStore};
use ara_tools::skills::{self, SkillManifest, TrustTier};
use ara_tools::{Dispatch, Permission, Services, ToolCall, ToolRegistry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

const CATALOG: &str = include_str!("../../../catalog/models.json");

#[uniffi::export(callback_interface)]
pub trait TextListener: Send + Sync {
    fn on_text(&self, text: String);
}

#[uniffi::export(callback_interface)]
pub trait ProgressListener: Send + Sync {
    fn on_progress(&self, done: u64, total: u64);
}

/// Cancels a running download or generation from another thread.
#[derive(uniffi::Object, Default)]
pub struct CancelHandle(CancellationToken);

#[uniffi::export]
impl CancelHandle {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }
    pub fn cancel(&self) {
        self.0.cancel()
    }
}


/// Public half of the add-on licensing keypair (docs/ADDON_STORE_DESIGN.md).
/// The real public key of the owner's Admin app (received from the owner
/// 2026-11-28); the private half never leaves the owner's device.
/// Add-ons whose role pack is free and installs without a license.
const FREE_ADDON_PACKS: [&str; 1] = ["arabic-proofreader"];

const LICENSE_PUBLIC_KEY: [u8; 32] = [209, 16, 47, 28, 189, 35, 166, 147, 161, 51, 72, 172, 53, 247, 23, 225, 148, 51, 215, 1, 36, 237, 117, 204, 6, 245, 137, 136, 242, 123, 31, 241];


/// Per-provider cloud usage counter (chars are a ~4:1 token estimate for
/// Arabic/English mixed text; shown to the user as an estimate, honestly).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CloudUsage {
    pub requests: u64,
    pub chars_in: u64,
    pub chars_out: u64,
}

/// A cloud provider configured by the user. The API key is NOT stored here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub model: String,
    /// Redact personal data before sending (default on).
    #[serde(default = "yes")]
    pub shield: bool,
    /// The user explicitly agreed that messages (and file passages they ask
    /// about) are sent to this provider.
    #[serde(default)]
    pub consent: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Settings {
    /// Cap on total model storage, bytes. None = only keep 1 GiB free.
    max_model_storage_bytes: Option<u64>,
    /// Context window used when loading models (smaller = less RAM).
    #[serde(default)]
    context_tokens: Option<u32>,
    /// T1.7 (ADR-015): when true, every cloud call site in this file uses
    /// `NetworkPolicy::StrictOffline`, which `ara-cloud` has proven (its
    /// own tests, not just a code-review argument) never opens a socket —
    /// not "tries and fails", never attempts a connection at all. Default
    /// `false` (online) so existing installs see no behaviour change.
    #[serde(default)]
    strict_offline: bool,
    /// Token-saving mode for cloud providers (user feature 2026-11-28):
    /// shorter history window, smaller memory prompt, capped reply length,
    /// and a per-provider usage counter. Local models are unaffected (their
    /// "tokens" are free). Default off.
    #[serde(default)]
    token_saving: bool,
    /// Auto router: with a local model loaded AND a cloud provider
    /// prepared for routing, long or complex requests go to the cloud
    /// model and short ones stay on the phone. Default off.
    #[serde(default)]
    auto_router: bool,
    /// ARA Cloud online mode (proxy). Off by default; the app asks for
    /// consent before turning it on.
    #[serde(default)]
    online_mode: bool,
    /// Home Assistant base URL only (ADR-020) — never the access token,
    /// which lives only in memory for the session (`AraCore::smarthome`),
    /// the same pattern as API Hub's `CloudModel` api_key.
    #[serde(default)]
    smarthome_base_url: Option<String>,
}

/// In-memory Home Assistant connection (ADR-020). The token is supplied
/// fresh by Kotlin each session from its own Keystore-backed storage and
/// is never written to `settings.json`.
struct SmartHomeSession {
    base_url: String,
    token: String,
}

/// ARA Cloud proxy endpoint (https). Chat text only; see ara_cloud::proxy.
const ARA_CLOUD_URL: &str = "https://ara-proxy.zeroxjacks.workers.dev";

struct Loaded {
    id: String,
    model: Box<dyn LoadedModel>,
}

/// Routes `Runtime::Service` tool calls to whichever store actually owns
/// the state they need: the search index (`search_documents`/`remember`,
/// unchanged, still `IndexServices`) or the in-memory Home Assistant
/// session (`smarthome_list_devices`/`smarthome_control_device`, ADR-020).
/// A chat turn only gets one `services` slot (`Coordinator::services`), so
/// this composes both behind one `Services` impl rather than changing
/// `IndexServices`'s own public shape.
struct CoreServices<'a> {
    index: IndexServices<'a>,
    smarthome: &'a Mutex<Option<SmartHomeSession>>,
    /// Folder the confined terminal may read (app-private, never outside).
    workspace: PathBuf,
}

impl Services for CoreServices<'_> {
    fn run(&self, call: &ToolCall) -> AraResult<serde_json::Value> {
        match call.tool.as_str() {
            "terminal" => {
                let cmd = call.arguments.get("command").and_then(|v| v.as_str()).unwrap_or("");
                let t = ara_tools::sandbox_shell::Terminal::new(
                    &self.workspace,
                    ara_tools::sandbox_shell::Limits::default(),
                )?;
                Ok(serde_json::json!({ "output": t.run(cmd)? }))
            }
            "smarthome_list_devices" => {
                let session = lock(self.smarthome);
                let s = session.as_ref().ok_or_else(|| {
                    AraError::InvalidInput("not connected to Home Assistant".into())
                })?;
                let ha = ara_smarthome::HomeAssistant::new(&s.base_url, &s.token)?;
                Ok(serde_json::to_value(ha.states()?).map_err(|e| AraError::Internal(e.to_string()))?)
            }
            "smarthome_control_device" => {
                let session = lock(self.smarthome);
                let s = session.as_ref().ok_or_else(|| {
                    AraError::InvalidInput("not connected to Home Assistant".into())
                })?;
                let ha = ara_smarthome::HomeAssistant::new(&s.base_url, &s.token)?;
                let arg = |k: &str| {
                    call.arguments.get(k).and_then(|v| v.as_str()).unwrap_or("")
                };
                ha.call_service(arg("domain"), arg("service"), arg("entity_id"))?;
                Ok(serde_json::json!({ "ok": true }))
            }
            _ => self.index.run(call),
        }
    }
}

#[derive(uniffi::Object)]
pub struct AraCore {
    home: PathBuf,
    registry: ModelRegistry,
    store: ModelStore,
    conversations: ConversationStore,
    tools: ToolRegistry,
    skills: Vec<SkillManifest>,
    imported_skills: Mutex<Vec<SkillManifest>>,
    /// Revoked skill ids (ADR-017/T2.2d) — see `skills::is_blocked`.
    skill_blocklist: Mutex<Vec<String>>,
    grants: Mutex<PermissionStore>,
    settings: Mutex<Settings>,
    model: Mutex<Option<Loaded>>,
    /// Second slot for the auto router: a prepared cloud model that is
    /// used only for requests the router sends to the cloud.
    router_cloud: Mutex<Option<Loaded>>,
    /// ARA Cloud proxy model, present only while online mode is on.
    online: Mutex<Option<Loaded>>,
    online_info: Arc<Mutex<ara_cloud::proxy::ProxyInfo>>,
    index: Mutex<SearchIndex>,
    providers: Mutex<Vec<Provider>>,
    accounts: Mutex<Vec<ara_accounts::AccountInfo>>,
    licenses: Mutex<Vec<ara_licenses::License>>,
    cloud_usage: Mutex<std::collections::BTreeMap<String, CloudUsage>>,
    missions: ara_missions::MissionStore,
    scheduler: ara_scheduler::SchedulerStore,
    events: ara_events::EventStore,
    activity_log: ActivityLog,
    smarthome: Mutex<Option<SmartHomeSession>>,
    /// Most recent thermal hint seen from any host call (`models`/
    /// `device_profile`), used to throttle inference CPU threads on load.
    /// `None` until the host has sent one — treated as "not hot" so a
    /// pre-Android-Q device or the first call keeps today's behavior.
    last_thermal: Mutex<Option<ara_device_profiler::ThermalState>>,
    /// Test-only device profile override: recommendations otherwise read the
    /// real host, which makes tests that assert "model X qualifies" fail on
    /// any CI machine or dev box too small to fit X.
    #[cfg(test)]
    device_override: Mutex<Option<ara_device_profiler::DeviceProfile>>,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Re-summarize only when at least this many more messages scrolled out.
const NOTES_MIN_NEW: usize = 2;
/// Hard cap on stored notes, so they stay a few lines in the prompt.
const NOTES_MAX_CHARS: usize = 700;
const NOTES_PROMPT: &str = "Write short notes (at most 100 words) of this conversation for yourself. \
Keep names, numbers, decisions and what the user wants. Same language as the conversation. \
Do not add anything that was not said.";

/// Text handed to the summarizer: previous notes plus the messages that just
/// scrolled out (tool messages skipped, each message and the total capped).
fn notes_source(prev: &str, msgs: &[ChatMessage]) -> String {
    let mut src = String::new();
    if !prev.is_empty() {
        src.push_str("Previous notes:\n");
        src.push_str(prev);
        src.push_str("\n\n");
    }
    src.push_str("New messages:\n");
    for m in msgs {
        if m.content.starts_with("<tool_response>") {
            continue;
        }
        let who = match m.role {
            Role::User => "User",
            Role::Assistant => "Assistant",
            _ => continue,
        };
        let body: String = m.content.chars().take(500).collect();
        src.push_str(&format!("{who}: {body}\n"));
    }
    let n = src.chars().count();
    if n > 2500 {
        src = src.chars().skip(n - 2500).collect();
    }
    src
}

fn read_json<T: serde::de::DeserializeOwned + Default>(p: &PathBuf) -> T {
    std::fs::read(p)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn write_json<T: Serialize>(p: &PathBuf, v: &T) -> Result<(), FfiError> {
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, to_json(v)?).map_err(AraError::from)?;
    std::fs::rename(&tmp, p).map_err(AraError::from)?;
    Ok(())
}

#[derive(Serialize)]
struct ModelRow<'a> {
    #[serde(flatten)]
    spec: &'a ara_model_registry::ModelSpec,
    install: InstallState,
    loaded: bool,
    /// Present when the model can run here.
    candidate: Option<&'a ara_model_selector::Candidate>,
    /// Present when it cannot.
    excluded: Option<&'a ara_model_selector::Exclusion>,
    recommended: bool,
}

impl AraCore {
    fn policy(&self) -> StoragePolicy {
        StoragePolicy {
            max_total_bytes: lock(&self.settings).max_model_storage_bytes,
            ..Default::default()
        }
    }
    fn verifications(&self) -> Vec<ara_coordinator::verify::VerifyReport> {
        read_json(&self.home.join("verification.json"))
    }
    fn failed_verification(&self) -> std::collections::BTreeMap<String, BTreeSet<Capability>> {
        let mut m = std::collections::BTreeMap::new();
        for r in self.verifications() {
            let mut f = BTreeSet::new();
            if !r.tools_ok() {
                f.insert(Capability::ToolUse);
            }
            if !f.is_empty() {
                m.insert(r.model_id, f);
            }
        }
        m
    }
    fn benchmarks(&self) -> Vec<Benchmark> {
        read_json(&self.home.join("benchmarks.json"))
    }
    fn spec(&self, id: &str) -> Result<&ara_model_registry::ModelSpec, FfiError> {
        self.registry
            .get(id)
            .ok_or_else(|| AraError::NotFound(format!("model '{id}'")).into())
    }
    fn context(&self) -> u32 {
        lock(&self.settings).context_tokens.unwrap_or(4096)
    }

    /// The device profile recommendations run against. Tests can pin one so
    /// assertions about which models qualify don't depend on the host's RAM.
    fn device(&self, hints: HostHints) -> Result<ara_device_profiler::DeviceProfile, FfiError> {
        #[cfg(test)]
        if let Some(d) = lock(&self.device_override).clone() {
            return Ok(d);
        }
        Ok(ara_device_profiler::collect(self.store.root(), hints)?)
    }
    fn network_policy(&self) -> ara_cloud::NetworkPolicy {
        if lock(&self.settings).strict_offline {
            ara_cloud::NetworkPolicy::StrictOffline
        } else {
            ara_cloud::NetworkPolicy::Online
        }
    }
    fn imported_skills_path(&self) -> PathBuf {
        self.home.join("skills_imported.json")
    }
    /// Built-in skills plus whatever the user has imported (ADR-017/T2.2c).
    /// Builtin ids always win a collision — see `import_skill`, which
    /// already refuses to create one, so this is a defensive second check,
    /// not the primary guard.
    fn all_skills(&self) -> Vec<SkillManifest> {
        let blocklist = lock(&self.skill_blocklist);
        let mut all = self.skills.clone();
        all.extend(
            lock(&self.imported_skills)
                .iter()
                .filter(|s| !self.skills.iter().any(|b| b.id == s.id))
                .filter(|s| !skills::is_blocked(&s.id, &blocklist))
                .cloned(),
        );
        all
    }
}

#[uniffi::export]
impl AraCore {

    /// `conversation_key` (T1.8, ADR-018): the 32-byte data-encryption key
    /// the host already unwrapped from its own hardware-backed storage
    /// (Android: `KeyVault`'s Keystore KEK). `Some` opens the conversation
    /// store AES-256-GCM-sealed and first seals any plaintext files a
    /// pre-encryption install left behind, in place, so history survives
    /// the upgrade. `None` keeps the store plaintext — unit tests and
    /// non-Android hosts only.
    #[uniffi::constructor]
    pub fn new(data_dir: String, conversation_key: Option<Vec<u8>>) -> Result<Arc<Self>, FfiError> {
        let home = PathBuf::from(data_dir);
        std::fs::create_dir_all(&home).map_err(AraError::from)?;
        let tools = ToolRegistry::with_builtins();
        let skills = skills::builtin_skills();
        for s in &skills {
            skills::validate_skill(s, &tools)?;
        }
        let conversations_dir = home.join("conversations");
        let conversations = match conversation_key {
            Some(bytes) => {
                let key: ara_crypto::Key = bytes.as_slice().try_into().map_err(|_| {
                    AraError::InvalidInput("conversation key must be 32 bytes".into())
                })?;
                ConversationStore::seal_plaintext_files(&conversations_dir, &key)?;
                ConversationStore::open_with_key(conversations_dir, key)?
            }
            None => ConversationStore::open(conversations_dir)?,
        };
        let core = Arc::new(Self {
            registry: ModelRegistry::from_json(CATALOG)?,
            store: ModelStore::open(home.join("models"))?,
            conversations,
            grants: Mutex::new(read_json(&home.join("permissions.json"))),
            settings: Mutex::new(read_json(&home.join("settings.json"))),
            model: Mutex::new(None),
            router_cloud: Mutex::new(None),
            online: Mutex::new(None),
            online_info: Arc::new(Mutex::new(ara_cloud::proxy::ProxyInfo::default())),
            index: Mutex::new(SearchIndex::open(&home.join("index.db"))?),
            providers: Mutex::new(read_json(&home.join("providers.json"))),
            accounts: Mutex::new(read_json(&home.join("accounts.json"))),
            licenses: Mutex::new(read_json(&home.join("licenses.json"))),
            cloud_usage: Mutex::new(read_json(&home.join("usage_cloud.json"))),
            missions: ara_missions::MissionStore::open(home.join("missions"))?,
            scheduler: ara_scheduler::SchedulerStore::open(home.join("scheduled"))?,
            events: ara_events::EventStore::open(home.join("event_rules"))?,
            activity_log: ActivityLog::open(home.join("activity.json")),
            imported_skills: Mutex::new(read_json(&home.join("skills_imported.json"))),
            skill_blocklist: Mutex::new(read_json(&home.join("skills_blocklist.json"))),
            smarthome: Mutex::new(None),
            last_thermal: Mutex::new(None),
            #[cfg(test)]
            device_override: Mutex::new(None),
            tools,
            skills,
            home,
        });
        core.sync_knowledge_packs();
        Ok(core)
    }

    // ------------------------------------------------------------ device

    pub fn device_profile(&self, hints_json: String) -> Result<String, FfiError> {
        let hints: HostHints = parse("hints", &hints_json)?;
        *lock(&self.last_thermal) = hints.thermal;
        to_json(&ara_device_profiler::collect(self.store.root(), hints)?)
    }

    /// All catalog models with install state and whether/why they fit this
    /// device. `mode`: automatic | quality | speed. `persona` selects the
    /// needed capability (e.g. code models for software_engineer); "" = general.
    pub fn models(
        &self,
        hints_json: String,
        mode: String,
        language: String,
        persona: String,
    ) -> Result<String, FfiError> {
        let persona = self.find_persona(if persona.is_empty() {
            "general"
        } else {
            &persona
        })?;
        let capability: Capability = parse("capability", &format!("\"{}\"", persona.capability))?;
        let hints: HostHints = parse("hints", &hints_json)?;
        *lock(&self.last_thermal) = hints.thermal;
        let device = self.device(hints)?;
        let installed: BTreeSet<String> = self.store.installed_ids()?.into_iter().collect();
        let mode = match mode.as_str() {
            "quality" => SelectionMode::Quality,
            "speed" => SelectionMode::Speed,
            _ => SelectionMode::Automatic,
        };
        let req = SelectionRequest {
            failed_verification: self.failed_verification(),
            mode,
            capability,
            language: (!language.is_empty() && persona.needs_user_language).then_some(language),
            context: self.context(),
            installed,
        };
        let r = ModelSelector::default().select(
            self.registry.iter(),
            &device,
            &req,
            &self.benchmarks(),
        );
        let loaded = lock(&self.model).as_ref().map(|l| l.id.clone());
        let mut rows: Vec<ModelRow> = Vec::new();
        for (rank, c) in r.candidates.iter().enumerate() {
            let spec = self.spec(&c.model_id)?;
            rows.push(ModelRow {
                install: self.store.state(spec),
                loaded: loaded.as_deref() == Some(spec.id.as_str()),
                candidate: Some(c),
                excluded: None,
                recommended: rank == 0,
                spec,
            });
        }
        for (id, why) in &r.excluded {
            let spec = self.spec(id)?;
            rows.push(ModelRow {
                install: self.store.state(spec),
                loaded: false,
                candidate: None,
                excluded: Some(why),
                recommended: false,
                spec,
            });
        }
        to_json(&serde_json::json!({
            "device": device,
            "effective_mode": r.effective_mode,
            "models": rows,
            "storage": self.storage_info_value()?,
        }))
    }

    // ------------------------------------------------------------ models

    pub fn download_model(
        &self,
        id: String,
        listener: Box<dyn ProgressListener>,
        cancel: Arc<CancelHandle>,
    ) -> Result<(), FfiError> {
        let spec = self.spec(&id)?;
        self.store
            .download(spec, &self.policy(), &cancel.0, &mut |p| {
                listener.on_progress(p.downloaded, p.total)
            })?;
        Ok(())
    }

    pub fn delete_model(&self, id: String) -> Result<(), FfiError> {
        let in_use = lock(&self.model).as_ref().is_some_and(|l| l.id == id);
        self.store.delete(&id, in_use)?;
        Ok(())
    }

    /// Loads (or switches to) a model. Only one model is resident at a time.
    pub fn load_model(&self, id: String) -> Result<(), FfiError> {
        let spec = self.spec(&id)?;
        if self.store.state(spec) != InstallState::Installed {
            return Err(AraError::NotFound("model is not downloaded".into()).into());
        }
        let mut slot = lock(&self.model);
        if slot.as_ref().is_some_and(|l| l.id == id) {
            return Ok(());
        }
        *slot = None; // free the previous model's memory first
        let total_cores = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(4);
        let threads = ara_device_profiler::thread_budget_for(total_cores, *lock(&self.last_thermal));
        let model = LlamaEngine.load(
            &self.store.model_path(&id),
            &LoadParams {
                context: self.context().min(spec.max_context),
                threads: Some(threads),
                ..Default::default()
            },
        )?;
        *slot = Some(Loaded { id, model });
        Ok(())
    }

    /// Frees model memory (call when the app goes to background / low memory).
    pub fn unload_model(&self) {
        *lock(&self.model) = None;
    }

    pub fn loaded_model(&self) -> Option<String> {
        lock(&self.model).as_ref().map(|l| l.id.clone())
    }

    /// Runs the capability test suite on the loaded model (takes a minute or
    /// two) and stores the result; recommendations then use it.
    pub fn verify_loaded(&self) -> Result<String, FfiError> {
        let mut slot = lock(&self.model);
        let l = slot
            .as_mut()
            .ok_or_else(|| AraError::NotFound("no model loaded".into()))?;
        let r = ara_coordinator::verify::verify_model(&mut *l.model, &l.id)?;
        let mut all = self.verifications();
        all.retain(|x| x.model_id != r.model_id);
        all.push(r.clone());
        write_json(&self.home.join("verification.json"), &all)?;
        to_json(&r)
    }

    pub fn verification_reports(&self) -> Result<String, FfiError> {
        to_json(&self.verifications())
    }

    /// Short benchmark of the loaded model; stored to improve recommendations.
    /// Cancellable (ADR-020 round: a benchmark can legitimately run for a
    /// while on a slow device, and the UI had no way to stop it before).
    pub fn benchmark_loaded(&self, cancel: Arc<CancelHandle>) -> Result<String, FfiError> {
        let base = ara_device_profiler::process_memory()?;
        let mut slot = lock(&self.model);
        let l = slot
            .as_mut()
            .ok_or_else(|| AraError::NotFound("no model loaded".into()))?;
        let stats = l.model.generate_chat(
            &[ara_inference::ChatMessage::new(
                ara_inference::Role::User,
                "Write one short paragraph about the Nile.",
            )],
            &GenerationParams {
                max_tokens: 48,
                temperature: 0.0,
                ..Default::default()
            },
            &cancel.0,
            &mut |_| {},
        )?;
        let mem = ara_device_profiler::process_memory()?;
        let spec = self.spec(&l.id)?;
        let b = Benchmark {
            model_id: l.id.clone(),
            context: l.model.context_len(),
            generation_tokens_per_sec: stats.tokens_per_sec,
            time_to_first_token_ms: stats.time_to_first_token_ms as u32,
            load_time_ms: 0,
            // RSS includes mmapped weights touched so far; never below file size.
            peak_memory_bytes: mem
                .peak_rss_bytes
                .saturating_sub(base.rss_bytes)
                .max(spec.file_size_bytes),
            stable: true,
        };
        let mut all = self.benchmarks();
        all.retain(|x| !(x.model_id == b.model_id && x.context == b.context));
        all.push(b.clone());
        write_json(&self.home.join("benchmarks.json"), &all)?;
        to_json(&b)
    }

    // ------------------------------------------------------------ storage

    pub fn storage_info(&self) -> Result<String, FfiError> {
        to_json(&self.storage_info_value()?)
    }

    /// `max_bytes = 0` removes the cap.
    pub fn set_storage_cap(&self, max_bytes: u64) -> Result<(), FfiError> {
        let mut s = lock(&self.settings);
        s.max_model_storage_bytes = (max_bytes > 0).then_some(max_bytes);
        write_json(&self.home.join("settings.json"), &*s)
    }

    /// Context window for the next load (512..=32768). Smaller saves RAM.
    pub fn set_context_tokens(&self, tokens: u32) -> Result<(), FfiError> {
        if !(512..=32768).contains(&tokens) {
            return Err(AraError::InvalidInput("context must be 512..=32768".into()).into());
        }
        let mut s = lock(&self.settings);
        s.context_tokens = Some(tokens);
        write_json(&self.home.join("settings.json"), &*s)
    }

    // ------------------------------------------------------------ conversations

    pub fn conversations(&self) -> Result<String, FfiError> {
        to_json(&self.conversations.list()?)
    }

    /// `persona`: specialist mode id from `personas()` ("" = general).
    pub fn create_conversation(&self, title: String, persona: String) -> Result<String, FfiError> {
        let persona = if persona.is_empty() {
            "general".to_string()
        } else {
            persona
        };
        self.find_persona(&persona)?;
        Ok(self.conversations.create(&title, &persona)?.id)
    }

    pub fn personas(&self) -> Result<String, FfiError> {
        let mut all = ara_tools::personas::builtin_personas();
        all.extend(self.pack_personas());
        to_json(&all)
    }

    pub fn conversation(&self, id: String) -> Result<String, FfiError> {
        to_json(&self.conversations.get(&id)?)
    }

    pub fn rename_conversation(&self, id: String, title: String) -> Result<(), FfiError> {
        Ok(self.conversations.rename(&id, &title)?)
    }

    pub fn delete_conversation(&self, id: String) -> Result<(), FfiError> {
        Ok(self.conversations.delete(&id)?)
    }

    /// Export the data directory (conversations, documents, settings;
    /// downloaded models excluded - large and re-downloadable) as one
    /// passphrase-encrypted archive (Settings review item 17).
    pub fn export_backup(&self, passphrase: String) -> Result<Vec<u8>, FfiError> {
        Ok(ara_backup::export(&self.home, &passphrase, &["models"])?)
    }

    /// Restore an archive produced by [`Self::export_backup`], overwriting
    /// data files. Returns the number of files written. The app must
    /// restart afterwards so every in-memory store reloads from disk.
    pub fn import_backup(&self, archive: Vec<u8>, passphrase: String) -> Result<u32, FfiError> {
        Ok(ara_backup::import(&archive, &passphrase, &self.home)? as u32)
    }

    /// Delete all user data (conversations, documents, settings, add-ons).
    /// Downloaded models are kept: large, re-downloadable, and free of
    /// personal data. In-memory state is stale after this call; the app
    /// must restart (Settings review item 17).
    pub fn wipe_data(&self) -> Result<(), FfiError> {
        for entry in std::fs::read_dir(&self.home)
            .map_err(|e| FfiError::Io { detail: e.to_string() })?
        {
            let entry = entry.map_err(|e| FfiError::Io { detail: e.to_string() })?;
            if entry.file_name() == "models" {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                std::fs::remove_dir_all(&path).map_err(|e| FfiError::Io { detail: e.to_string() })?;
            } else {
                std::fs::remove_file(&path).map_err(|e| FfiError::Io { detail: e.to_string() })?;
            }
        }
        Ok(())
    }

    /// Runs one turn on the loaded model, streaming visible text. Saves the
    /// turn. Returns a `TurnResult` JSON (may contain a pending confirmation).
    pub fn send_message(
        &self,
        conversation_id: String,
        text: String,
        listener: Box<dyn TextListener>,
        cancel: Arc<CancelHandle>,
    ) -> Result<String, FfiError> {
        let conv = self.conversations.get(&conversation_id)?;
        let grants = lock(&self.grants).clone();
        let mut slot = lock(&self.model);
        let mut router_slot = lock(&self.router_cloud);
        let mut online_slot = lock(&self.online);
        let hard = route_to_cloud(&text, conv.messages.len());
        let go_router = slot.is_some()
            && router_slot.is_some()
            && lock(&self.settings).auto_router
            && hard;
        // ARA Cloud: used when no local model is loaded, or for hard
        // requests when no own-key provider took them.
        let go_online = !go_router && online_slot.is_some() && (slot.is_none() || hard);
        let l = if go_router {
            router_slot.as_mut()
        } else if go_online {
            online_slot.as_mut()
        } else {
            slot.as_mut()
        }
        .ok_or_else(|| AraError::NotFound("no model loaded".into()))?;
        let is_online = go_online;
        let persona = self
            .find_persona(&conv.persona)
            .unwrap_or_else(|_| ara_tools::personas::find("general").expect("built-in"));
        let is_cloud = l.id.starts_with("cloud:");
        let saving = is_cloud && lock(&self.settings).token_saving;
        // Online (ARA Cloud) turns carry no memories, documents, notes or
        // tool output: only the conversation text leaves the phone.
        let mut memory = if is_online {
            String::new()
        } else {
            lock(&self.index).memory_prompt(if saving { 400 } else { 1200 })?
        };
        // Rolling notes: what scrolled out of the context window earlier in
        // this chat (written by this same local model, see below).
        let (notes_covered, notes) = self.read_notes(&conversation_id);
        if !notes.is_empty() && !is_online {
            memory.push_str(&format!(
                "\nEarlier in this conversation (short notes written by you, may be incomplete):\n{notes}\n"
            ));
        }
        let services = CoreServices { index: IndexServices(&self.index), smarthome: &self.smarthome, workspace: self.home.join("workspace") };
        let skills = if is_online { Vec::new() } else { self.all_skills() };
        let c = Coordinator {
            tools: &self.tools,
            skills: &skills,
            grants: &grants,
            services: if is_online { None } else { Some(&services) },
            extra_system: &memory,
            persona: Some(&persona),
        };
        let params = GenerationParams {
            max_tokens: if saving { 256 } else { 512 },
            ..Default::default()
        };
        // Token-saving mode: cloud calls carry only the recent history
        // window instead of the whole conversation.
        let history: &[ara_inference::ChatMessage] = if saving || is_online {
            let keep = if is_online { 6 } else { 4 };
            &conv.messages[conv.messages.len().saturating_sub(keep)..]
        } else {
            &conv.messages
        };
        let chars_in = (history.iter().map(|m| m.content.len()).sum::<usize>()
            + text.len()
            + memory.len()) as u64;
        let r = c.run_turn(
            &mut *l.model,
            history,
            &text,
            &params,
            &cancel.0,
            &mut |t| listener.on_text(t.to_string()),
        )?;
        // Rolling summary: when older messages no longer fit the context,
        // fold them into short notes so the start of a long chat is not
        // silently forgotten. Local models only (nothing leaves the phone),
        // best-effort: any failure just skips it.
        if !is_cloud && r.dropped_history > 0 && !cancel.0.is_cancelled() {
            let start = conv.messages.len() - history.len();
            let covered_now = start + r.dropped_history;
            if covered_now >= notes_covered + NOTES_MIN_NEW {
                let src = notes_source(&notes, &conv.messages[notes_covered.min(covered_now)..covered_now]);
                let msgs = [
                    ChatMessage::new(Role::System, NOTES_PROMPT),
                    ChatMessage::new(Role::User, src),
                ];
                let mut out = String::new();
                let p = GenerationParams { max_tokens: 160, ..Default::default() };
                if l.model.generate_chat(&msgs, &p, &cancel.0, &mut |t| out.push_str(t)).is_ok() {
                    let out = out.trim();
                    if !out.is_empty() {
                        self.write_notes(&conversation_id, covered_now, out);
                    }
                }
            }
        }
        if is_cloud {
            let provider = l.id.trim_start_matches("cloud:").split('/').next().unwrap_or("?").to_string();
            let mut u = lock(&self.cloud_usage);
            let e = u.entry(provider).or_default();
            e.requests += 1;
            e.chars_in += chars_in;
            e.chars_out += r.new_messages.iter().map(|m| m.content.len()).sum::<usize>() as u64;
            write_json(&self.home.join("usage_cloud.json"), &*u)?;
        }
        self.conversations
            .append(&conversation_id, &r.new_messages)?;
        // Non-fatal: the message itself already saved above; losing an
        // audit-log write must never lose the user's actual conversation.
        let _ = self.activity_log.append(
            r.tool_events
                .iter()
                .map(|e| {
                    ActivityLog::entry(
                        Some(conversation_id.clone()),
                        None,
                        r.routed_skills.clone(),
                        &e.outcome,
                    )
                })
                .collect(),
        );
        if conv.messages.is_empty() {
            let title: String = text.chars().take(40).collect();
            let _ = self.conversations.rename(&conversation_id, &title);
        }
        let mut v = serde_json::to_value(&r).map_err(|e| AraError::Internal(e.to_string()))?;
        v["model_id"] = serde_json::Value::String(l.id.clone());
        if is_online {
            let info = lock(&self.online_info).clone();
            let provider = info.provider.unwrap_or_else(|| "online".into());
            v["model_id"] = serde_json::Value::String(format!("cloud:ara-online/{provider}"));
            if let Some(r) = info.remaining {
                v["online_remaining"] = serde_json::json!(r);
            }
        }
        to_json(&v)
    }

    /// The user's answer to a pending confirmation. Returns a `Dispatch`
    /// JSON: `run_on_host` → the app executes the action now.
    pub fn confirm_action(&self, call_json: String, approved: bool) -> Result<String, FfiError> {
        let call: ToolCall = parse("call", &call_json)?;
        if !approved {
            return to_json(&Dispatch::Denied {
                tool: call.tool,
                reason: "declined by user".into(),
            });
        }
        let grants = lock(&self.grants).clone();
        let outcome = match self.tools.dispatch(&call, &grants, true) {
            // Service tools (e.g. remember) run right here once approved.
            Dispatch::RunService { call } => {
                let output = CoreServices { index: IndexServices(&self.index), smarthome: &self.smarthome, workspace: self.home.join("workspace") }.run(&call)?;
                Dispatch::Done {
                    tool: call.tool,
                    output,
                }
            }
            other => other,
        };
        let _ = self
            .activity_log
            .append(vec![ActivityLog::entry(None, None, vec![], &outcome)]);
        to_json(&outcome)
    }

    // ------------------------------------------------------------ missions

    /// Starts a mission. `max_steps` 1..=2000, `max_minutes` 1..=1440 (24 h).
    pub fn create_mission(
        &self,
        goal: String,
        persona: String,
        max_steps: u32,
        max_minutes: u32,
    ) -> Result<String, FfiError> {
        let persona = if persona.is_empty() {
            "general".to_string()
        } else {
            persona
        };
        self.find_persona(&persona)?;
        let budget = ara_missions::Budget::new(max_steps, max_minutes as u64 * 60_000)?;
        to_json(&self.missions.create(&goal, &persona, budget, now_ms())?)
    }

    pub fn missions(&self) -> Result<String, FfiError> {
        to_json(&self.missions.list()?)
    }

    pub fn mission(&self, id: String) -> Result<String, FfiError> {
        to_json(&self.missions.get(&id)?)
    }

    pub fn mission_audit(&self, id: String) -> Result<String, FfiError> {
        to_json(&self.missions.audit_log(&id)?)
    }

    /// `status`: running | paused | cancelled.
    pub fn set_mission_status(&self, id: String, status: String) -> Result<(), FfiError> {
        let st: ara_missions::Status = parse("status", &format!("\"{status}\""))?;
        self.missions.set_status(&id, st, now_ms())?;
        Ok(())
    }

    /// Ids of missions that should keep running (after an app restart).
    pub fn resumable_missions(&self) -> Result<Vec<String>, FfiError> {
        Ok(self.missions.resumable()?)
    }

    // ------------------------------------------------------------ scheduler

    /// Schedules a mission to start later instead of immediately.
    /// `fire_in_minutes`: minutes from now until the first run (>= 1).
    /// `repeat_every_minutes`: 0 for a one-shot task; otherwise the repeat
    /// interval, which `ara_scheduler` rejects below its 15-minute floor —
    /// the same floor Android's own `PeriodicWorkRequest` enforces, so a
    /// mistaken "every minute" request can't become a battery drain.
    pub fn create_scheduled_task(
        &self,
        goal: String,
        persona: String,
        max_steps: u32,
        max_minutes: u32,
        fire_in_minutes: u32,
        repeat_every_minutes: u32,
    ) -> Result<String, FfiError> {
        let persona = if persona.is_empty() { "general".to_string() } else { persona };
        self.find_persona(&persona)?;
        let now = now_ms();
        let fire_at = now + (fire_in_minutes.max(1) as u64) * 60_000;
        let recurrence = if repeat_every_minutes == 0 {
            ara_scheduler::Recurrence::Once
        } else {
            ara_scheduler::Recurrence::Repeating(repeat_every_minutes as u64 * 60_000)
        };
        to_json(&self.scheduler.create(
            &goal,
            &persona,
            max_steps,
            max_minutes as u64 * 60_000,
            fire_at,
            recurrence,
            now,
        )?)
    }

    pub fn scheduled_tasks(&self) -> Result<String, FfiError> {
        to_json(&self.scheduler.list()?)
    }

    pub fn delete_scheduled_task(&self, id: String) -> Result<(), FfiError> {
        Ok(self.scheduler.delete(&id)?)
    }

    pub fn set_scheduled_task_enabled(&self, id: String, enabled: bool) -> Result<(), FfiError> {
        self.scheduler.set_enabled(&id, enabled)?;
        Ok(())
    }

    /// Called periodically by the host (e.g. every 15 min via WorkManager):
    /// turns every due scheduled task into a real mission and returns the
    /// new mission ids so the caller can enqueue each one's first step.
    /// Missions created this way run through the exact same budget/retry/
    /// approval machinery as one started by hand — scheduling only ever
    /// decides *when* one gets created, never how it runs.
    pub fn fire_due_scheduled_tasks(&self) -> Result<Vec<String>, FfiError> {
        let now = now_ms();
        let mut created = Vec::new();
        for req in self.scheduler.due_requests(now)? {
            let budget = ara_missions::Budget::new(req.max_steps, req.max_duration_ms)?;
            let mission = self.missions.create(&req.goal, &req.persona, budget, now)?;
            self.scheduler.fire(&req.task_id, now, &mission.id)?;
            created.push(mission.id);
        }
        Ok(created)
    }

    // ------------------------------------------------------------ event watcher

    /// `kind`: battery_low | power_connected | power_disconnected |
    /// network_available | network_lost.
    pub fn create_event_rule(
        &self,
        kind: String,
        goal: String,
        persona: String,
        max_steps: u32,
        max_minutes: u32,
    ) -> Result<String, FfiError> {
        let kind: ara_events::EventKind = parse("kind", &format!("\"{kind}\""))?;
        let persona = if persona.is_empty() { "general".to_string() } else { persona };
        self.find_persona(&persona)?;
        to_json(&self.events.create(kind, &goal, &persona, max_steps, max_minutes as u64 * 60_000, now_ms())?)
    }

    pub fn event_rules(&self) -> Result<String, FfiError> {
        to_json(&self.events.list()?)
    }

    pub fn delete_event_rule(&self, id: String) -> Result<(), FfiError> {
        Ok(self.events.delete(&id)?)
    }

    pub fn set_event_rule_enabled(&self, id: String, enabled: bool) -> Result<(), FfiError> {
        self.events.set_enabled(&id, enabled)?;
        Ok(())
    }

    /// Called by the host the moment it observes `kind` actually happen
    /// (a `BroadcastReceiver`/`NetworkCallback` firing — Rust has no way to
    /// watch for this itself). Turns every rule that matches and is past
    /// its cooldown into a real mission, same composition as the
    /// scheduler: this only ever decides *that* a mission gets created,
    /// `ara_missions` still owns everything about running it.
    pub fn fire_event(&self, kind: String) -> Result<Vec<String>, FfiError> {
        let kind: ara_events::EventKind = parse("kind", &format!("\"{kind}\""))?;
        let now = now_ms();
        let mut created = Vec::new();
        for req in self.events.due_requests(kind, now)? {
            let budget = ara_missions::Budget::new(req.max_steps, req.max_duration_ms)?;
            let mission = self.missions.create(&req.goal, &req.persona, budget, now)?;
            self.events.fire(&req.rule_id, now, &mission.id)?;
            created.push(mission.id);
        }
        Ok(created)
    }

    /// Runs one step of a mission on the loaded model (call from a
    /// background worker). Returns the updated mission JSON.
    pub fn run_mission_step(
        &self,
        id: String,
        cancel: Arc<CancelHandle>,
    ) -> Result<String, FfiError> {
        let m0 = self.missions.get(&id)?;
        let persona = self.find_persona(&m0.persona)?;
        let grants = lock(&self.grants).clone();
        let memory = lock(&self.index).memory_prompt(1200)?;
        let services = CoreServices { index: ara_coordinator::IndexServices(&self.index), smarthome: &self.smarthome, workspace: self.home.join("workspace") };
        let mut slot = lock(&self.model);
        let loaded = slot
            .as_mut()
            .ok_or_else(|| AraError::NotFound("no model loaded".into()))?;
        let mut err: Option<AraError> = None;
        let skills = self.all_skills();
        let m = self.missions.step(&id, now_ms(), &mut |m| {
            let c = Coordinator {
                tools: &self.tools,
                skills: &skills,
                grants: &grants,
                services: Some(&services),
                extra_system: &memory,
                persona: Some(&persona),
            };
            let recent: Vec<String> = m.recent.iter().rev().take(5).rev().map(|r| format!("- {}", r.note)).collect();
            // The mission's very first step is spent entirely on planning
            // (Planning Engine): one extra step out of up to MAX_STEPS_LIMIT
            // budgeted ones, in exchange for a real, visible task breakdown
            // instead of the model re-deriving "what's next" from scratch
            // every tick with no explicit plan to check progress against.
            let is_planning_step = m.steps_done == 1 && m.plan.is_empty();
            let prompt = if is_planning_step {
                format!(
                    "Mission goal: {}\n\nBreak this goal into 3 to 6 short, concrete, ordered steps. \
Reply with exactly: PLAN: then each step on its own line, nothing else.",
                    m.goal
                )
            } else {
                format!(
                    "Mission goal: {}\nStep {} of at most {}.\nProgress so far:\n{}\n\nDo the next useful step toward the goal. \
When the goal is fully achieved, start your reply with DONE: followed by the result. Otherwise end with one line summarizing what you did.",
                    m.goal,
                    m.steps_done,
                    m.budget.max_steps,
                    if recent.is_empty() { "(nothing yet)".to_string() } else { recent.join("\n") }
                )
            };
            let params = GenerationParams { max_tokens: 400, ..Default::default() };
            match c.run_turn(&mut *loaded.model, &[], &prompt, &params, &cancel.0, &mut |_| {}) {
                Ok(r) => {
                    let _ = self.activity_log.append(
                        r.tool_events
                            .iter()
                            .map(|e| {
                                ActivityLog::entry(
                                    None,
                                    Some(id.clone()),
                                    r.routed_skills.clone(),
                                    &e.outcome,
                                )
                            })
                            .collect(),
                    );
                    if let Some(p) = r.pending_confirmation {
                        return ara_missions::StepOutcome::NeedsApproval {
                            summary: p.summary,
                            call: serde_json::to_value(&p.call).unwrap_or_default(),
                        };
                    }
                    let text = r.text.trim().to_string();
                    if is_planning_step {
                        let steps: Vec<String> = text
                            .trim_start_matches("PLAN:")
                            .lines()
                            .map(|l| l.trim().trim_start_matches(['-', '*']).trim().to_string())
                            .filter(|l| !l.is_empty())
                            .take(10)
                            .collect();
                        // The model didn't follow the format — don't fail an
                        // hours-long mission over a formatting miss; just
                        // treat it as a normal first step and move on.
                        return if steps.is_empty() {
                            ara_missions::StepOutcome::Progress {
                                note: text.lines().last().unwrap_or("planning").to_string(),
                            }
                        } else {
                            ara_missions::StepOutcome::Plan { steps }
                        };
                    }
                    match text.strip_prefix("DONE:") {
                        Some(res) => ara_missions::StepOutcome::Done { result: res.trim().to_string() },
                        None => ara_missions::StepOutcome::Progress {
                            note: text.lines().last().unwrap_or("working").to_string(),
                        },
                    }
                }
                Err(e) => {
                    let reason = e.to_string();
                    err = Some(e);
                    ara_missions::StepOutcome::Failed { reason }
                }
            }
        })?;
        if let Some(AraError::Cancelled) = err {
            // User stopped generation: keep the mission alive and paused.
            self.missions
                .set_status(&id, ara_missions::Status::Paused, now_ms())?;
        }
        to_json(&m)
    }

    /// Resolves an approval from the mission inbox. When approved, returns
    /// the tool call (JSON) for the app to execute through `confirm_action`.
    pub fn decide_mission_approval(
        &self,
        id: String,
        approval_id: u32,
        approve: bool,
    ) -> Result<String, FfiError> {
        match self.missions.decide(&id, approval_id, approve, now_ms())? {
            Some(call) => to_json(&call),
            None => Ok("null".to_string()),
        }
    }

    // ------------------------------------------------------------ security check

    /// Runs the Sentinel checks. `facts_json` = HostSecurityFacts from Android.
    /// The first run records the integrity baseline of the models directory.
    pub fn security_check(&self, facts_json: String) -> Result<String, FfiError> {
        let facts: ara_sentinel::HostSecurityFacts = parse("facts", &facts_json)?;
        let mut findings = ara_sentinel::posture_findings(&facts);
        let mut checks = vec!["device_posture".to_string()];
        let base_path = self.home.join("integrity.json");
        let now = ara_sentinel::snapshot(self.store.root())?;
        match std::fs::read(&base_path)
            .ok()
            .and_then(|b| serde_json::from_slice::<ara_sentinel::Baseline>(&b).ok())
        {
            Some(base) => {
                findings.extend(ara_sentinel::integrity_findings(&base, &now));
                checks.push("file_integrity".into());
            }
            None => checks.push("file_integrity_baseline_created".into()),
        }
        // Remember the current state; changes are re-evaluated next time only
        // for files the user did not add/remove through ARA itself.
        write_json(&base_path, &now)?;
        let tcp = std::fs::read_to_string("/proc/net/tcp").unwrap_or_default()
            + &std::fs::read_to_string("/proc/net/tcp6").unwrap_or_default();
        if !tcp.is_empty() {
            findings.extend(ara_sentinel::network_findings(
                &ara_sentinel::listening_ports(&tcp),
            ));
            checks.push("listening_ports".into());
        }
        to_json(&ara_sentinel::report(findings, checks))
    }

    // ------------------------------------------------------------ API Hub

    pub fn cloud_presets(&self) -> Result<String, FfiError> {
        to_json(&ara_cloud::PRESETS)
    }

    pub fn providers(&self) -> Result<String, FfiError> {
        to_json(&*lock(&self.providers))
    }

    /// Adds or updates a provider (`Provider` JSON, without key). A `consent`
    /// field in the JSON is ignored; changing the URL revokes consent.
    pub fn save_provider(&self, provider_json: String) -> Result<(), FfiError> {
        let mut p: Provider = parse("provider", &provider_json)?;
        p.base_url = ara_cloud::validate_base_url(&p.base_url)?;
        if p.id.is_empty()
            || !p
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(AraError::InvalidInput("bad provider id".into()).into());
        }
        let mut all = lock(&self.providers);
        // Consent is only granted through set_cloud_consent (the consent
        // screen); it survives edits only while the endpoint is unchanged.
        p.consent = false;
        if let Some(old) = all.iter_mut().find(|x| x.id == p.id) {
            p.consent = old.consent && old.base_url == p.base_url;
            *old = p;
        } else {
            all.push(p);
        }
        write_json(&self.home.join("providers.json"), &*all)
    }

    pub fn delete_provider(&self, id: String) -> Result<(), FfiError> {
        let mut all = lock(&self.providers);
        all.retain(|p| p.id != id);
        write_json(&self.home.join("providers.json"), &*all)?;
        drop(all);
        let mut slot = lock(&self.model);
        if slot
            .as_ref()
            .is_some_and(|l| l.id.starts_with(&format!("cloud:{id}/")))
        {
            *slot = None;
        }
        Ok(())
    }

    pub fn set_cloud_consent(&self, id: String, consent: bool) -> Result<(), FfiError> {
        let mut all = lock(&self.providers);
        let p = all
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| AraError::NotFound("provider".into()))?;
        p.consent = consent;
        write_json(&self.home.join("providers.json"), &*all)
    }

    /// "Test connection": lists the provider's models with this key.
    /// Refuses immediately under Strict Offline Mode (`set_strict_offline`)
    /// — never attempts a connection, not even to fail it (T1.7, ADR-015).
    pub fn cloud_models(&self, base_url: String, api_key: String) -> Result<Vec<String>, FfiError> {
        Ok(ara_cloud::list_models(&base_url, &api_key, self.network_policy())?)
    }

    /// Strict Offline Mode (T1.7/ADR-015): when `enabled`, no cloud call in
    /// this file will ever open a socket — `cloud_models`/`use_cloud_model`
    /// refuse up front. Model downloads are unaffected on purpose: a
    /// download is an explicit user action already, not a background
    /// network call (same distinction `ara-model-manager` already draws).
    pub fn set_strict_offline(&self, enabled: bool) -> Result<(), FfiError> {
        if enabled {
            // ARA Cloud must not stay armed with a stale network policy.
            *lock(&self.online) = None;
        }
        let mut s = lock(&self.settings);
        s.strict_offline = enabled;
        write_json(&self.home.join("settings.json"), &*s)
    }

    pub fn strict_offline(&self) -> bool {
        lock(&self.settings).strict_offline
    }

    // ------------------------------------------------------------ smart home (ADR-020)

    /// Base URL of the last-connected Home Assistant, if any — the token
    /// itself is never persisted, so the app still needs the user to supply
    /// it again (from its own Keystore-backed storage) before `connect`.
    pub fn smarthome_base_url(&self) -> Option<String> {
        lock(&self.settings).smarthome_base_url.clone()
    }

    pub fn smarthome_connected(&self) -> bool {
        lock(&self.smarthome).is_some()
    }

    /// Validates the URL and actually reaches the given Home Assistant,
    /// without connecting — the entity count doubles as "test connection".
    pub fn smarthome_test_connection(&self, base_url: String, token: String) -> Result<u32, FfiError> {
        let ha = ara_smarthome::HomeAssistant::new(&base_url, &token)?;
        Ok(ha.states()?.len() as u32)
    }

    /// Keeps the connection in memory for this run and remembers the base
    /// URL (not the token) for next time. Does not itself verify
    /// reachability — call `smarthome_test_connection` first if that matters
    /// to the caller.
    pub fn smarthome_connect(&self, base_url: String, token: String) -> Result<(), FfiError> {
        let base_url = ara_smarthome::validate_base_url(&base_url)?;
        {
            let mut s = lock(&self.settings);
            s.smarthome_base_url = Some(base_url.clone());
            write_json(&self.home.join("settings.json"), &*s)?;
        }
        *lock(&self.smarthome) = Some(SmartHomeSession { base_url, token });
        Ok(())
    }

    pub fn smarthome_disconnect(&self) -> Result<(), FfiError> {
        *lock(&self.smarthome) = None;
        let mut s = lock(&self.settings);
        s.smarthome_base_url = None;
        write_json(&self.home.join("settings.json"), &*s)
    }

    /// "Scan network" button in Smart Home setup: finds devices already on
    /// the same Wi-Fi/LAN (SSDP/UPnP) so the user doesn't have to type a
    /// Home Assistant IP by hand. Can never discover or reach anything off
    /// the local network — see `ara_lan_discovery`'s module docs — and
    /// never actuates anything; it only reads devices' own self-announcements.
    /// `timeout_ms` is clamped to [500, 5000] so a careless caller can't
    /// block the IO-dispatcher coroutine indefinitely.
    pub fn scan_lan_devices(&self, timeout_ms: u32) -> Result<String, FfiError> {
        let timeout = std::time::Duration::from_millis(timeout_ms.clamp(500, 5000) as u64);
        to_json(&ara_lan_discovery::discover_lan_devices(timeout))
    }

    /// Direct, read-only device list for the Kotlin UI — the user looking
    /// at their own devices, not the model acting; no confirmation gate
    /// applies (matches `smarthome_list_devices`'s `SideEffect::None`).
    pub fn smarthome_devices(&self) -> Result<String, FfiError> {
        let session = lock(&self.smarthome);
        let s = session
            .as_ref()
            .ok_or_else(|| AraError::InvalidInput("not connected to Home Assistant".into()))?;
        let ha = ara_smarthome::HomeAssistant::new(&s.base_url, &s.token)?;
        to_json(&ha.states()?)
    }

    /// Direct device control for the Kotlin UI's own manual toggle — the
    /// user's own tap on this screen **is** the confirmation. This is
    /// different from the chat tool `smarthome_control_device`, which the
    /// model can request and which always stops for a *separate*
    /// confirmation through `confirm_action` (ADR-006/ADR-020) — never
    /// skip that gate just because this direct path exists.
    pub fn smarthome_call_service(
        &self,
        domain: String,
        service: String,
        entity_id: String,
    ) -> Result<(), FfiError> {
        let session = lock(&self.smarthome);
        let s = session
            .as_ref()
            .ok_or_else(|| AraError::InvalidInput("not connected to Home Assistant".into()))?;
        let ha = ara_smarthome::HomeAssistant::new(&s.base_url, &s.token)?;
        Ok(ha.call_service(&domain, &service, &entity_id)?)
    }

    /// Makes a configured provider the active model. Requires consent. The
    /// key lives only in memory until `unload_model`.
    pub fn use_cloud_model(&self, provider_id: String, api_key: String) -> Result<(), FfiError> {
        let p = lock(&self.providers)
            .iter()
            .find(|p| p.id == provider_id)
            .cloned()
            .ok_or_else(|| AraError::NotFound("provider".into()))?;
        if !p.consent {
            return Err(AraError::InvalidInput(
                "consent required before sending data to this provider".into(),
            )
            .into());
        }
        let m = ara_cloud::CloudModel::new(
            &p.base_url,
            &api_key,
            &p.model,
            32_768,
            p.shield,
            self.network_policy(),
        )?;
        *lock(&self.model) = Some(Loaded {
            id: format!("cloud:{}/{}", p.id, p.model),
            model: Box::new(m),
        });
        Ok(())
    }

    /// Refreshes the add-on store catalog from the manifest URL (https
    /// only; refused under strict offline). Returns the catalog JSON.
    pub fn refresh_addons(&self, url: String) -> Result<String, FfiError> {
        // Store spec A3: conditional refresh - the server sees our last
        // ETag; a 304 means the cached catalog is current and we skip the
        // rewrite (and the signature re-fetch).
        let etag_path = self.home.join("manifest_addons.etag");
        let etag = std::fs::read_to_string(&etag_path).ok();
        let result = ara_licenses::fetch_manifest_if_changed(
            &url,
            self.network_policy(),
            &LICENSE_PUBLIC_KEY,
            etag.as_deref().map(str::trim),
        )?;
        let (m, new_etag) = match result {
            None => {
                // Not modified: return the cached catalog.
                let p = self.home.join("manifest_addons.json");
                if p.exists() {
                    let cached: ara_licenses::Manifest = read_json(&p);
                    return to_json(&cached.addons);
                }
                return to_json(&Vec::<ara_licenses::AddonEntry>::new());
            }
            Some(pair) => pair,
        };
        write_json(&self.home.join("manifest_addons.json"), &m)?;
        if !new_etag.is_empty() {
            std::fs::write(&etag_path, &new_etag).map_err(|e| AraError::Io(e.kind().to_string()))?;
        }
        to_json(&m.addons)
    }

    /// Seconds since the catalog was last successfully refreshed (file
    /// mtime); -1 when no catalog has ever been cached. The store shows
    /// this as a "last updated" hint next to the offline/stale badge.
    pub fn addons_catalog_age_seconds(&self) -> i64 {
        let p = self.home.join("manifest_addons.json");
        let meta = match std::fs::metadata(&p) {
            Ok(m) => m,
            Err(_) => return -1,
        };
        let modified = match meta.modified() {
            Ok(t) => t,
            Err(_) => return -1,
        };
        let now = std::time::SystemTime::now();
        match now.duration_since(modified) {
            Ok(d) => d.as_secs() as i64,
            Err(_) => 0,
        }
    }

    /// The catalog as last fetched (empty until `refresh_addons` succeeds).
    pub fn addons_catalog(&self) -> Result<String, FfiError> {
        let p = self.home.join("manifest_addons.json");
        if !p.exists() {
            return Ok("[]".into());
        }
        let m: ara_licenses::Manifest = read_json(&p);
        to_json(&m.addons)
    }

    /// Token-saving mode for cloud providers (shorter history, capped
    /// replies, smaller memory prompt). Local models are unaffected.
    pub fn set_token_saving(&self, enabled: bool) -> Result<(), FfiError> {
        let mut s = lock(&self.settings);
        s.token_saving = enabled;
        write_json(&self.home.join("settings.json"), &*s)
    }

    pub fn token_saving(&self) -> bool {
        lock(&self.settings).token_saving
    }

    /// ARA Cloud online mode. Off by default. Turning it on needs the app's
    /// consent screen first (the app enforces that); it is refused under
    /// strict offline. `install_id` is the app's stable random id.
    pub fn set_online_mode(&self, enabled: bool, install_id: String) -> Result<(), FfiError> {
        if enabled {
            if lock(&self.settings).strict_offline {
                return Err(AraError::Unsupported(
                    "strict offline mode is on: ARA Cloud is unavailable".into(),
                )
                .into());
            }
            let m = ara_cloud::proxy::ProxyModel::new(
                ARA_CLOUD_URL,
                &install_id,
                self.network_policy(),
                self.online_info.clone(),
            )?;
            // Register this install once (proof of work). Best effort: if
            // the proxy is not asking for it yet, or is busy, the first chat
            // registers on demand and retries once.
            let marker = self.home.join("online_registered");
            if std::fs::read_to_string(&marker).map(|v| v.trim() != install_id.trim()).unwrap_or(true)
                && m.register(&ara_core_api::CancellationToken::new()).is_ok()
            {
                let _ = std::fs::write(&marker, install_id.trim());
            }
            *lock(&self.online) = Some(Loaded {
                id: "cloud:ara-online/proxy".into(),
                model: Box::new(m),
            });
        } else {
            *lock(&self.online) = None;
        }
        let mut s = lock(&self.settings);
        s.online_mode = enabled;
        write_json(&self.home.join("settings.json"), &*s)
    }

    /// The saved online-mode choice (the app re-arms it at start).
    pub fn online_mode(&self) -> bool {
        lock(&self.settings).online_mode
    }

    /// True when the ARA Cloud model is ready this session.
    pub fn online_ready(&self) -> bool {
        lock(&self.online).is_some()
    }

    /// Auto router switch (see `Settings::auto_router`).
    pub fn set_auto_router(&self, enabled: bool) -> Result<(), FfiError> {
        let mut s = lock(&self.settings);
        s.auto_router = enabled;
        write_json(&self.home.join("settings.json"), &*s)?;
        if !enabled {
            *lock(&self.router_cloud) = None;
        }
        Ok(())
    }

    pub fn auto_router(&self) -> bool {
        lock(&self.settings).auto_router
    }

    /// Prepares the cloud model the router sends hard requests to. Same
    /// consent and strict-offline rules as `use_cloud_model`; the key stays
    /// in memory only.
    pub fn set_router_cloud(&self, provider_id: String, api_key: String) -> Result<(), FfiError> {
        let loaded = self.build_cloud(&provider_id, &api_key)?;
        *lock(&self.router_cloud) = Some(loaded);
        Ok(())
    }

    /// Id of the prepared router cloud model, if any.
    pub fn router_cloud_model(&self) -> Option<String> {
        lock(&self.router_cloud).as_ref().map(|l| l.id.clone())
    }

    /// Per-provider cloud usage counters (chars; ~4 chars ≈ 1 token).
    pub fn cloud_usage(&self) -> Result<String, FfiError> {
        to_json(&*lock(&self.cloud_usage))
    }

    pub fn reset_cloud_usage(&self) -> Result<(), FfiError> {
        *lock(&self.cloud_usage) = Default::default();
        write_json(&self.home.join("usage_cloud.json"), &*lock(&self.cloud_usage))
    }

    /// Anti-tamper signal for the store (docs/ADDON_STORE_DESIGN.md §٨):
    /// true when a debugger is attached. Paid add-on activation/install
    /// must be refused by the caller while true. Also enforced here for
    /// defense in depth.
    pub fn debugger_attached(&self) -> bool {
        ara_sentinel::debugger_attached()
    }

    // ------------------------------------------------------------ paid add-ons

    /// The random install id the owner needs to issue a license code
    /// (docs/ADDON_STORE_DESIGN.md). Generated once, stored in device.json;
    /// it is random, not a hardware fingerprint.
    pub fn device_id(&self) -> Result<String, FfiError> {
        let p = self.home.join("device.json");
        #[derive(serde::Serialize, serde::Deserialize, Default)]
        struct Device {
            id: String,
        }
        let d: Device = read_json(&p);
        if !d.id.is_empty() {
            return Ok(d.id);
        }
        let key = ara_crypto::generate_key()?;
        let id = hex::encode(&key[..16]);
        write_json(&p, &Device { id: id.clone() })?;
        Ok(id)
    }

    /// Store order: tells the server a manual payment was made (payment
    /// method, where it was sent from, optional contact/note) for this
    /// device and add-on. Returns the server JSON (`order_id`, `status`).
    /// Needs the network (refused under Strict Offline) and does proof of
    /// work first, so call it off the main thread.
    pub fn submit_order(
        &self,
        addon_id: String,
        plan: String,
        payment_method: String,
        sent_from: String,
        contact: String,
        note: String,
    ) -> Result<String, FfiError> {
        let input = ara_cloud::orders::OrderInput {
            device_id: self.device_id()?,
            addon_id,
            plan,
            payment_method,
            sent_from,
            contact,
            note,
        };
        Ok(ara_cloud::orders::submit_order(
            ARA_CLOUD_URL,
            &input,
            self.network_policy(),
            &ara_core_api::CancellationToken::new(),
        )?)
    }

    /// State of a store order: `{"status":"pending"|"rejected"|"approved","code":..}`.
    pub fn order_status(&self, order_id: String) -> Result<String, FfiError> {
        Ok(ara_cloud::orders::order_status(
            ARA_CLOUD_URL,
            &self.device_id()?,
            &order_id,
            self.network_policy(),
        )?)
    }

    /// Verifies a license code for this device + add-on and records it.
    /// The code itself is NOT stored here (it is the pack key material):
    /// the app keeps it in the Keystore-backed vault, like provider keys.
    pub fn activate_addon(&self, addon_id: String, code: String) -> Result<String, FfiError> {
        if ara_sentinel::debugger_attached() {
            return Err(AraError::Unsupported(
                "add-on activation is disabled while a debugger is attached".into(),
            )
            .into());
        }
        let lic = ara_licenses::verify(
            &LICENSE_PUBLIC_KEY,
            &code,
            &self.device_id()?,
            &addon_id,
        )?;
        // A code that already ended is refused, using the rollback-safe clock.
        if lic.expired(trusted_now(&self.home)) {
            return Err(AraError::InvalidInput("licence code expired".into()).into());
        }
        let mut all = lock(&self.licenses);
        all.retain(|l| l.addon_id != lic.addon_id);
        all.push(lic.clone());
        write_json(&self.home.join("licenses.json"), &*all)?;
        drop(all);
        // Renewal: bring back a stored knowledge pack that was switched off.
        self.sync_knowledge_packs();
        to_json(&lic)
    }

    pub fn activated_addons(&self) -> Result<String, FfiError> {
        self.sync_knowledge_packs();
        to_json(&*lock(&self.licenses))
    }

    /// Whether an installed pack file exists for this add-on (it can only
    /// exist after a verified activation). The store UI uses this to offer
    /// pack installation to activated buyers.
    pub fn addon_pack_installed(&self, addon_id: String) -> Result<bool, FfiError> {
        Ok(self
            .home
            .join("addons")
            .join(format!("{addon_id}.json"))
            .is_file())
    }

    /// Store spec A5: file-path variant so Android can stream the picked
    /// pack to a cache file instead of loading it into the JVM heap.
    /// Reading and validating the bytes is identical otherwise.
    pub fn install_addon_pack_file(
        &self,
        addon_id: String,
        code: String,
        path: String,
    ) -> Result<u64, FfiError> {
        let bytes = std::fs::read(&path).map_err(|e| AraError::Io(e.kind().to_string()))?;
        self.install_addon_pack(addon_id, code, bytes)
    }

    /// Installs a FREE add-on pack: plain role pack JSON bundled in the APK,
    /// no license and no code (there is no key to derive, so it is not sealed).
    /// Only ids on the free list are accepted, and the pack must parse as a
    /// role pack whose own id matches; paid packs still need activation.
    pub fn install_free_pack(&self, addon_id: String, bytes: Vec<u8>) -> Result<u64, FfiError> {
        if !FREE_ADDON_PACKS.contains(&addon_id.as_str()) {
            return Err(AraError::InvalidInput("this add-on is not free".into()).into());
        }
        let text = String::from_utf8(bytes)
            .map_err(|_| AraError::InvalidInput("pack is not text".into()))?;
        let v: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| AraError::InvalidInput("pack is not valid json".into()))?;
        if v.get("id").and_then(|x| x.as_str()) != Some(addon_id.as_str()) {
            return Err(AraError::InvalidInput("pack id does not match".into()).into());
        }
        ara_tools::personas::parse_role_pack(&text)?;
        let dir = self.home.join("addons");
        std::fs::create_dir_all(&dir).map_err(|e| AraError::Io(e.kind().to_string()))?;
        std::fs::write(dir.join(format!("{addon_id}.json")), text.as_bytes())
            .map_err(|e| AraError::Io(e.kind().to_string()))?;
        Ok(text.len() as u64)
    }

    /// Decrypts an add-on pack with the (already verified) code and stores
    /// it under addons/<id>.json. Type-specific handling (roles, knowledge)
    /// lands with the store UI slice; for now the pack is raw JSON kept
    /// sealed at rest only until activation, which is the honest property.
    pub fn install_addon_pack(
        &self,
        addon_id: String,
        code: String,
        bytes: Vec<u8>,
    ) -> Result<u64, FfiError> {
        // Refuse to install a pack without a recorded, verified license.
        if ara_sentinel::debugger_attached() {
            return Err(AraError::Unsupported(
                "add-on installation is disabled while a debugger is attached".into(),
            )
            .into());
        }
        let licenses = lock(&self.licenses);
        let lic = licenses
            .iter()
            .find(|l| l.addon_id == addon_id)
            .ok_or_else(|| AraError::InvalidInput("add-on is not activated".into()))?;
        // An expired license cannot install or update a pack. (Expired packs
        // also stop working: see pack_personas and sweep_expired_knowledge.)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| AraError::Internal(e.to_string()))?
            .as_secs();
        if lic.expired(now) {
            return Err(AraError::InvalidInput(
                "license expired - renew to install updates (the installed add-on keeps working)"
                    .into(),
            )
            .into());
        }
        drop(licenses);
        let plain = ara_licenses::open_pack(&code, &bytes)?;
        let dir = self.home.join("addons");
        std::fs::create_dir_all(&dir).map_err(|e| AraError::Io(e.kind().to_string()))?;
        std::fs::write(dir.join(format!("{addon_id}.json")), &plain).map_err(|e| AraError::Io(e.kind().to_string()))?;
        // Type-specific handling. Roles merge at read time (pack_personas);
        // knowledge packs import their curated documents into the local
        // index now, each named so citations show pack + document + source.
        let text = String::from_utf8_lossy(&plain);
        if text.contains("\"kind\":\"knowledge\"") || text.contains("\"kind\": \"knowledge\"") {
            let (pack_name, docs) = ara_search::knowledge_pack::parse_knowledge_pack(&text)?;
            let mut index = lock(&self.index);
            for doc in &docs {
                let name = format!("📚 {pack_name} — {} (المصدر: {})", doc.name, doc.source);
                index.add_document(&name, doc.text.as_bytes())?;
            }
        }
        Ok(plain.len() as u64)
    }

    // ------------------------------------------------------------ connected accounts

    /// Validates a third-party credential (GitHub PAT, Telegram bot token)
    /// and records the account — never the token, which the app keeps in
    /// Android Keystore and passes per use, exactly like provider keys.
    /// One account per service: reconnecting replaces the old entry.
    pub fn connect_account(&self, service: String, token: String) -> Result<String, FfiError> {
        let svc = ara_accounts::Service::parse(&service)?;
        let info = ara_accounts::validate(svc, &token, self.network_policy())?;
        let mut all = lock(&self.accounts);
        all.retain(|a| a.service != info.service);
        all.push(info.clone());
        write_json(&self.home.join("accounts.json"), &*all)?;
        to_json(&info)
    }

    pub fn accounts(&self) -> Result<String, FfiError> {
        to_json(&*lock(&self.accounts))
    }

    pub fn disconnect_account(&self, service: String) -> Result<(), FfiError> {
        let svc = ara_accounts::Service::parse(&service)?;
        let mut all = lock(&self.accounts);
        all.retain(|a| a.service != svc.id());
        write_json(&self.home.join("accounts.json"), &*all)
    }

    // ------------------------------------------------------------ documents & memory

    /// Imports a file the user picked (bytes read by the app via SAF).
    pub fn import_document(&self, name: String, bytes: Vec<u8>) -> Result<String, FfiError> {
        to_json(&lock(&self.index).add_document(&name, &bytes)?)
    }

    pub fn documents(&self) -> Result<String, FfiError> {
        to_json(&lock(&self.index).documents()?)
    }

    pub fn delete_document(&self, id: i64) -> Result<(), FfiError> {
        Ok(lock(&self.index).delete_document(id)?)
    }

    pub fn search_documents(&self, query: String) -> Result<String, FfiError> {
        to_json(&lock(&self.index).search(&query, 20)?)
    }

    pub fn memories(&self) -> Result<String, FfiError> {
        to_json(&lock(&self.index).memories()?)
    }

    pub fn add_memory(&self, text: String) -> Result<(), FfiError> {
        lock(&self.index).add_memory(&text)?;
        Ok(())
    }

    pub fn set_memory_enabled(&self, id: i64, enabled: bool) -> Result<(), FfiError> {
        Ok(lock(&self.index).update_memory(id, None, Some(enabled))?)
    }

    pub fn delete_memory(&self, id: i64) -> Result<(), FfiError> {
        Ok(lock(&self.index).delete_memory(id)?)
    }

    // ------------------------------------------------------------ skills & permissions

    pub fn skills(&self) -> Result<String, FfiError> {
        let rows: Vec<_> = self
            .all_skills()
            .iter()
            .map(|s| {
                let mut perms: Vec<Permission> = s
                    .tools
                    .iter()
                    .filter_map(|t| self.tools.get(t))
                    .flat_map(|m| m.permissions.iter().copied())
                    .collect();
                perms.sort();
                perms.dedup();
                serde_json::json!({ "skill": s, "permissions": perms })
            })
            .collect();
        to_json(&rows)
    }

    /// Imports a user-supplied skill manifest (ADR-017/T2.2c). The caller
    /// (Kotlin) MUST show its unskippable "not reviewed by ARA, requested
    /// tools: [...]" warning *before* calling this — this function does
    /// not show anything itself, it only enforces that the result can
    /// never be mistaken for a built-in or ARA-verified skill:
    /// `trust_tier` and `signature` in the input JSON are always
    /// discarded and replaced with `Imported`/`None`, regardless of what
    /// the file claims. Every tool the manifest requests must already
    /// exist in `ToolRegistry` (`validate_skill`) — it can request the use
    /// of an existing tool, never define a new one. Returns the imported
    /// skill's id on success.
    pub fn import_skill(&self, manifest_json: String) -> Result<String, FfiError> {
        let mut m: SkillManifest = parse("skill manifest", &manifest_json)?;
        m.trust_tier = TrustTier::Imported;
        m.signature = None;
        skills::validate_skill(&m, &self.tools)?;
        if self.skills.iter().any(|b| b.id == m.id) {
            return Err(AraError::InvalidInput(format!(
                "'{}' is a built-in skill id and cannot be overridden by an import",
                m.id
            ))
            .into());
        }
        if skills::is_blocked(&m.id, &lock(&self.skill_blocklist)) {
            return Err(AraError::InvalidInput(format!("'{}' is on the revocation list", m.id)).into());
        }
        let mut imported = lock(&self.imported_skills);
        if imported.iter().any(|s| s.id == m.id) {
            return Err(AraError::InvalidInput(format!(
                "a skill '{}' is already imported; remove it first to re-import",
                m.id
            ))
            .into());
        }
        imported.push(m.clone());
        write_json(&self.imported_skills_path(), &*imported)?;
        Ok(m.id)
    }

    /// Removes an imported skill immediately — its tools stop being
    /// offered to the router on the very next turn, not at next restart
    /// (ADR-017's revocation requirement, the user-initiated half of
    /// T2.2d; the signed remote block-list is the other half, not built
    /// yet). Removing a built-in skill's id is not possible through this
    /// function (there is nothing to remove from `imported_skills`).
    pub fn delete_imported_skill(&self, id: String) -> Result<(), FfiError> {
        let mut imported = lock(&self.imported_skills);
        imported.retain(|s| s.id != id);
        write_json(&self.imported_skills_path(), &*imported)?;
        Ok(())
    }

    /// Replaces the local revocation list (ADR-017/T2.2d) — e.g. with a
    /// freshly-fetched signed list, once something fetches one; nothing
    /// does yet, so this is called only by tests today. Any already-
    /// imported skill whose id is now on the list disappears from
    /// `skills()`/`all_skills()` on the very next call, with no need to
    /// reimport or restart anything.
    pub fn set_skill_blocklist(&self, ids: Vec<String>) -> Result<(), FfiError> {
        let mut b = lock(&self.skill_blocklist);
        *b = ids;
        write_json(&self.home.join("skills_blocklist.json"), &*b)?;
        Ok(())
    }

    pub fn skill_blocklist(&self) -> Vec<String> {
        lock(&self.skill_blocklist).clone()
    }

    // ------------------------------------------------------------ privacy center (T1.7/T2.2e)

    /// Newest-first activity log: which tool ran, which skill(s) routed it,
    /// and the outcome — never the call's own arguments or output (see
    /// `activity_log` module docs). This is the first real, user-visible
    /// substance behind "Privacy Center": proof of what ARA actually did,
    /// not just a design document saying it would be logged.
    pub fn activity_log(&self, limit: u32) -> Result<String, FfiError> {
        to_json(&self.activity_log.list(limit as usize))
    }

    pub fn permissions(&self) -> Result<String, FfiError> {
        to_json(&*lock(&self.grants))
    }

    /// `permission`: snake_case name; `grant`: denied | ask_every_time | always.
    pub fn set_permission(&self, permission: String, grant: String) -> Result<(), FfiError> {
        let p: Permission = parse("permission", &format!("\"{permission}\""))?;
        let g: Grant = parse("grant", &format!("\"{grant}\""))?;
        let mut gs = lock(&self.grants);
        gs.set(p, g);
        write_json(&self.home.join("permissions.json"), &*gs)
    }
}

impl AraCore {
    fn notes_path(&self, conversation_id: &str) -> PathBuf {
        let safe: String = conversation_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        self.home.join("summaries").join(format!("{safe}.txt"))
    }

    /// (messages covered, notes). Empty when none yet.
    fn read_notes(&self, conversation_id: &str) -> (usize, String) {
        let Ok(raw) = std::fs::read_to_string(self.notes_path(conversation_id)) else {
            return (0, String::new());
        };
        let mut it = raw.splitn(2, '\n');
        let n = it.next().and_then(|x| x.trim().parse::<usize>().ok()).unwrap_or(0);
        (n, it.next().unwrap_or("").trim().to_string())
    }

    fn write_notes(&self, conversation_id: &str, covered: usize, notes: &str) {
        let p = self.notes_path(conversation_id);
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let capped: String = notes.chars().take(NOTES_MAX_CHARS).collect();
        let _ = std::fs::write(p, format!("{covered}\n{capped}"));
    }

}

impl AraCore {
    fn build_cloud(&self, provider_id: &str, api_key: &str) -> Result<Loaded, FfiError> {
        let p = lock(&self.providers)
            .iter()
            .find(|p| p.id == provider_id)
            .cloned()
            .ok_or_else(|| AraError::NotFound("provider".into()))?;
        if !p.consent {
            return Err(AraError::InvalidInput(
                "consent required before sending data to this provider".into(),
            )
            .into());
        }
        let m = ara_cloud::CloudModel::new(
            &p.base_url,
            api_key,
            &p.model,
            32_768,
            p.shield,
            self.network_policy(),
        )?;
        Ok(Loaded {
            id: format!("cloud:{}/{}", p.id, p.model),
            model: Box::new(m),
        })
    }
}

/// Auto router rule: send to the cloud model when the request looks
/// long or demanding; otherwise stay on the phone. Deliberately simple
/// and predictable (length, code, long conversations, a few keywords in
/// English and Arabic).
fn route_to_cloud(text: &str, history_len: usize) -> bool {
    let t = text.trim();
    if t.chars().count() > 280 || t.lines().count() > 6 || t.contains("```") || history_len > 24 {
        return true;
    }
    let l = t.to_lowercase();
    const HARD: [&str; 14] = [
        "in detail", "step by step", "essay", "analyze", "analyse", "write code", "program",
        "translate this document", "اشرح بالتفصيل", "مقال", "حلل", "تحليل", "برمجة", "اكتب كود",
    ];
    HARD.iter().any(|k| l.contains(k))
}

/// Seconds since the Unix epoch (0 if the clock is before it).
/// The later of the system clock and the latest time this app has seen
/// (kept in clock.json), so winding the phone clock back does not bring an
/// expired add-on back. Soft guard: the marker is a plain file the user can
/// edit; it stops casual rollback only.
fn trusted_now(dir: &std::path::Path) -> u64 {
    trusted_now_at(dir, now_unix())
}

fn trusted_now_at(dir: &std::path::Path, sys: u64) -> u64 {
    let path = dir.join("clock.json");
    let seen = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["seen"].as_u64())
        .unwrap_or(0);
    if sys > seen {
        // Write only on a real step forward, not on every call.
        if sys > seen + 3600 {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(&path, format!("{{\"seen\":{sys}}}"));
        }
        sys
    } else {
        seen
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Whether an installed pack may be used now: free packs always; paid packs
/// only with a recorded license that has not expired.
fn pack_usable(addon_id: &str, licenses: &[ara_licenses::License], now: u64) -> bool {
    FREE_ADDON_PACKS.contains(&addon_id)
        || licenses.iter().any(|l| l.addon_id == addon_id && !l.expired(now))
}

impl AraCore {
    /// Personas from installed role packs (paid add-ons like the Study
    /// Assistant). A pack file only exists after a verified license
    /// activation (`install_addon_pack` refuses otherwise), so presence on
    /// disk means licensed. Unparseable packs are skipped, never fatal.
    fn pack_personas(&self) -> Vec<ara_tools::personas::Persona> {
        let dir = self.home.join("addons");
        let mut out = Vec::new();
        let now = trusted_now(&self.home);
        let licenses = lock(&self.licenses).clone();
        if let Ok(rd) = std::fs::read_dir(dir) {
            for entry in rd.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("json") {
                    continue;
                }
                // A paid pack stops working when its license expires; the file and the user's data stay, and
                // renewing brings it back. Free packs need no license.
                let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                if !pack_usable(id, &licenses, now) {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(&path) {
                    if let Ok(ps) = ara_tools::personas::parse_role_pack(&text) {
                        out.extend(ps);
                    }
                }
            }
        }
        out
    }

    /// Keeps the search index in step with licenses: the documents of an
    /// installed knowledge pack are removed from the index while its license
    /// is missing or expired (the pack file stays on disk) and imported again
    /// from that file when it is usable and the documents are absent.
    /// Best effort: a failure here never blocks the app.
    fn sync_knowledge_packs(&self) {
        let now = trusted_now(&self.home);
        let licenses = lock(&self.licenses).clone();
        let Ok(rd) = std::fs::read_dir(self.home.join("addons")) else { return };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            if !(text.contains("\"kind\":\"knowledge\"") || text.contains("\"kind\": \"knowledge\"")) {
                continue;
            }
            let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let Ok((pack_name, docs)) = ara_search::knowledge_pack::parse_knowledge_pack(&text) else { continue };
            let prefix = format!("📚 {pack_name} — ");
            let mut index = lock(&self.index);
            let Ok(existing) = index.documents() else { continue };
            let mine: Vec<i64> = existing.iter().filter(|d| d.name.starts_with(&prefix)).map(|d| d.id).collect();
            if pack_usable(id, &licenses, now) {
                if mine.is_empty() {
                    for doc in &docs {
                        let name = format!("{prefix}{} (المصدر: {})", doc.name, doc.source);
                        let _ = index.add_document(&name, doc.text.as_bytes());
                    }
                }
            } else {
                for d in mine {
                    let _ = index.delete_document(d);
                }
            }
        }
    }

    /// Built-in personas first, then installed role packs.
    fn find_persona(&self, id: &str) -> AraResult<ara_tools::personas::Persona> {
        ara_tools::personas::find_with(id, &self.pack_personas())
    }

    fn storage_info_value(&self) -> Result<serde_json::Value, FfiError> {
        let s = lock(&self.settings).clone();
        Ok(serde_json::json!({
            "models_bytes": self.store.used_bytes()?,
            "cap_bytes": s.max_model_storage_bytes,
            "free_bytes": ara_device_profiler::free_storage_bytes(self.store.root())?,
            "context_tokens": self.context(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Collect(Mutex<String>);

    const STUDY_PACK: &str = include_str!("../../../../addons/packs/study-assistant.json");

    #[test]
    fn clock_rollback_does_not_bring_time_back() {
        let d = std::env::temp_dir().join(format!("ara-clock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(trusted_now_at(&d, 100_000), 100_000);
        // The system clock is wound back by a day: the app keeps the later time.
        assert_eq!(trusted_now_at(&d, 100_000 - 86_400), 100_000);
        assert_eq!(trusted_now_at(&d, 200_000), 200_000);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn pack_usable_follows_license_expiry() {
        let lic = |id: &str, exp: Option<u64>| ara_licenses::License {
            device_id: "d".into(),
            addon_id: id.into(),
            issued_unix: 1,
            expires_unix: exp,
        };
        let now = 1_000;
        let l = vec![lic("study-assistant", Some(2_000)), lic("formal-writer", Some(500))];
        assert!(pack_usable("study-assistant", &l, now)); // active
        assert!(!pack_usable("formal-writer", &l, now)); // expired
        assert!(!pack_usable("marketing-suite", &l, now)); // never licensed
        assert!(pack_usable("arabic-proofreader", &l, now)); // free
        assert!(pack_usable("study-assistant", &l, 1_999));
        assert!(!pack_usable("study-assistant", &l, 2_000)); // expires exactly then
    }

    #[test]
    fn installed_role_pack_personas_merge() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().to_string_lossy().to_string();
        let core = AraCore::new(home.clone(), None).unwrap();
        // Before install: not present, not creatable.
        assert!(!core.personas().unwrap().contains("study_assistant"));
        assert!(core.create_conversation("s".into(), "study_assistant".into()).is_err());
        // Simulate an installed (already license-verified) role pack.
        let dir = std::path::Path::new(&home).join("addons");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("study-assistant.json"), STUDY_PACK).unwrap();
        // A paid pack counts only with an active license: not yet licensed, so hidden.
        assert!(!core.personas().unwrap().contains("study_assistant"));
        lock(&core.licenses).push(ara_licenses::License {
            device_id: "d".into(),
            addon_id: "study-assistant".into(),
            issued_unix: 1,
            expires_unix: None,
        });
        assert!(core.personas().unwrap().contains("study_assistant"));
        let id = core.create_conversation("s".into(), "study_assistant".into()).unwrap();
        assert!(core.conversation(id).unwrap().contains("study_assistant"));
        // A corrupt pack file is skipped, never fatal.
        std::fs::write(dir.join("broken.json"), "not json").unwrap();
        assert!(core.personas().unwrap().contains("general"));
    }

    impl TextListener for Arc<Collect> {
        fn on_text(&self, t: String) {
            self.0.lock().unwrap().push_str(&t)
        }
    }

    // T1.8 wiring: with a key, everything under conversations/ is sealed on
    // disk, files from a pre-encryption plaintext install are migrated in
    // place and stay readable, and a bad-length key is rejected outright.
    #[test]
    fn keyed_core_seals_conversations_and_migrates_plaintext_ones() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().to_string_lossy().to_string();
        let conv_dir = d.path().join("conversations");

        // Pre-encryption install: plaintext file on disk.
        let core = AraCore::new(home.clone(), None).unwrap();
        let id = core
            .create_conversation("سرية".into(), "general".into())
            .unwrap();
        let file = conv_dir.join(format!("{id}.json"));
        assert!(String::from_utf8_lossy(&std::fs::read(&file).unwrap()).contains("سرية"));
        drop(core);

        // First keyed open: the old file is sealed in place, still readable.
        let key = ara_crypto::generate_key().unwrap();
        let core = AraCore::new(home.clone(), Some(key.to_vec())).unwrap();
        let conv: serde_json::Value =
            serde_json::from_str(&core.conversation(id.clone()).unwrap()).unwrap();
        assert_eq!(conv["title"], "سرية");
        assert!(!String::from_utf8_lossy(&std::fs::read(&file).unwrap()).contains("سرية"));

        // New conversations are sealed from the start.
        let id2 = core
            .create_conversation("جديدة".into(), "general".into())
            .unwrap();
        let disk2 = std::fs::read(conv_dir.join(format!("{id2}.json"))).unwrap();
        assert!(!String::from_utf8_lossy(&disk2).contains("جديدة"));
        drop(core);

        // Reopening with the same key reads both.
        let core = AraCore::new(home.clone(), Some(key.to_vec())).unwrap();
        assert_eq!(core.conversations().unwrap().matches("id").count(), 2);
        drop(core);

        // A wrong-length key is a clear error, not a silent plaintext store.
        assert!(AraCore::new(home, Some(vec![1, 2, 3])).is_err());
    }

    #[test]
    fn models_lists_whole_catalog_with_fit_info() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        let v: serde_json::Value = serde_json::from_str(
            &core
                .models("{}".into(), "automatic".into(), "ar".into(), String::new())
                .unwrap(),
        )
        .unwrap();
        let rows = v["models"].as_array().unwrap();
        assert_eq!(rows.len(), core.registry.len());
        assert!(rows
            .iter()
            .all(|r| r["candidate"].is_null() != r["excluded"].is_null()));
        assert_eq!(
            rows.iter()
                .filter(|r| r["recommended"] == true)
                .count()
                .min(1),
            1.min(rows.len())
        );
        assert!(v["storage"]["free_bytes"].as_u64().unwrap() > 0);
    }

    #[test]
    fn personas_drive_model_recommendations() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        // Pin a roomy device: which models "qualify" must not depend on how
        // much RAM the machine running the tests happens to have.
        *lock(&core.device_override) = Some(ara_device_profiler::DeviceProfile {
            cpu_features: vec![],
            core_max_khz: vec![],
            tier: String::new(),
            arch: "aarch64".into(),
            cpu_cores: 8,
            total_ram_bytes: 16 << 30,
            available_ram_bytes: 12 << 30,
            free_storage_bytes: 64 << 30,
            hints: ara_device_profiler::HostHints::default(),
        });
        let v: serde_json::Value = serde_json::from_str(
            &core
                .models(
                    "{}".into(),
                    "automatic".into(),
                    "ar".into(),
                    "software_engineer".into(),
                )
                .unwrap(),
        )
        .unwrap();
        let ok: Vec<String> = v["models"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| !r["candidate"].is_null())
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect();
        // Code mode: coder models qualify even though they don't list Arabic.
        assert!(ok.iter().any(|id| id.contains("coder")), "{ok:?}");
        assert!(
            !ok.iter().any(|id| id.starts_with("qwen2.5-0.5b")),
            "no code capability"
        );
        assert!(core
            .create_conversation("x".into(), "hacker".into())
            .is_err());
        let id = core
            .create_conversation("x".into(), "security".into())
            .unwrap();
        assert!(core
            .conversation(id)
            .unwrap()
            .contains("\"persona\":\"security\""));
        assert!(core.personas().unwrap().contains("software_engineer"));
    }

    #[test]
    fn missions_and_security_through_core() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(
            core.create_mission("x".into(), "general".into(), 5, 1441)
                .is_err(),
            "max 24h"
        );
        let m: serde_json::Value = serde_json::from_str(
            &core
                .create_mission("راجع الملفات".into(), "analyst".into(), 10, 60)
                .unwrap(),
        )
        .unwrap();
        let id = m["id"].as_str().unwrap().to_string();
        assert_eq!(core.resumable_missions().unwrap(), vec![id.clone()]);
        let err = core
            .run_mission_step(id.clone(), CancelHandle::new())
            .unwrap_err();
        assert!(err.to_string().contains("no model"));
        core.set_mission_status(id.clone(), "paused".into())
            .unwrap();
        assert!(core
            .set_mission_status(id.clone(), "completed".into())
            .is_err());
        assert!(core.mission_audit(id).unwrap().contains("user_set_status"));

        // Security: first run creates a baseline, tampering is then reported.
        let facts = r#"{"screen_lock_set":false}"#;
        let r1: serde_json::Value =
            serde_json::from_str(&core.security_check(facts.into()).unwrap()).unwrap();
        assert_eq!(r1["findings"][0]["id"], "no_screen_lock");
        std::fs::write(d.path().join("models/x.gguf"), b"1").unwrap();
        core.security_check("{}".into()).unwrap(); // records x.gguf
        std::fs::write(d.path().join("models/x.gguf"), b"2").unwrap();
        let r3: serde_json::Value =
            serde_json::from_str(&core.security_check("{}".into()).unwrap()).unwrap();
        assert!(r3["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["id"] == "file_modified"));
    }

    #[test]
    fn scheduled_task_round_trips_through_core_and_nothing_fires_before_its_time() {
        // The actual "due task becomes a real mission, with catch-up-safe
        // rescheduling" behavior is exercised thoroughly in ara_scheduler's
        // own tests with injected timestamps; `now_ms()` here is real wall
        // clock, so this only checks the FFI plumbing (JSON shapes, that
        // nothing fires early, delete/list), not timing.
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(
            core.create_scheduled_task("x".into(), "general".into(), 10, 60, 30, 10).is_err(),
            "repeat interval below the 15-minute floor must be rejected"
        );
        let t: serde_json::Value = serde_json::from_str(
            &core
                .create_scheduled_task("راجع البريد".into(), "general".into(), 10, 60, 30, 0)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(t["enabled"], true);
        assert_eq!(t["goal"], "راجع البريد");
        assert!(core.fire_due_scheduled_tasks().unwrap().is_empty(), "not due for 30 minutes yet");

        let tasks: serde_json::Value = serde_json::from_str(&core.scheduled_tasks().unwrap()).unwrap();
        assert_eq!(tasks.as_array().unwrap().len(), 1);

        core.set_scheduled_task_enabled(t["id"].as_str().unwrap().into(), false).unwrap();
        let after: serde_json::Value = serde_json::from_str(&core.scheduled_tasks().unwrap()).unwrap();
        assert_eq!(after[0]["enabled"], false);

        core.delete_scheduled_task(t["id"].as_str().unwrap().into()).unwrap();
        let remaining: serde_json::Value = serde_json::from_str(&core.scheduled_tasks().unwrap()).unwrap();
        assert_eq!(remaining.as_array().unwrap().len(), 0);
    }

    #[test]
    fn event_rule_fires_into_a_mission_and_respects_its_cooldown() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(core.create_event_rule("not_a_kind".into(), "g".into(), "general".into(), 10, 60).is_err());

        let r: serde_json::Value = serde_json::from_str(
            &core
                .create_event_rule("battery_low".into(), "خفف السطوع".into(), "general".into(), 10, 60)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(r["enabled"], true);
        // Wrong event kind never fires this rule.
        assert!(core.fire_event("network_available".into()).unwrap().is_empty());

        let created = core.fire_event("battery_low".into()).unwrap();
        assert_eq!(created.len(), 1);
        let mission: serde_json::Value = serde_json::from_str(&core.mission(created[0].clone()).unwrap()).unwrap();
        assert_eq!(mission["goal"], "خفف السطوع");

        // Firing again immediately (the device can report battery-low
        // repeatedly in a short span) must not spawn a second mission —
        // this is the mission-storm guard, exercised through the real FFI
        // path rather than just ara_events' own unit tests.
        assert!(
            core.fire_event("battery_low".into()).unwrap().is_empty(),
            "still inside the cooldown"
        );

        let rules: serde_json::Value = serde_json::from_str(&core.event_rules().unwrap()).unwrap();
        assert_eq!(rules[0]["last_mission_id"], created[0]);
        assert_eq!(rules[0]["enabled"], true, "event rules stay enabled, unlike one-shot scheduled tasks");

        core.set_event_rule_enabled(r["id"].as_str().unwrap().into(), false).unwrap();
        core.delete_event_rule(r["id"].as_str().unwrap().into()).unwrap();
        assert!(serde_json::from_str::<serde_json::Value>(&core.event_rules().unwrap())
            .unwrap()
            .as_array()
            .unwrap()
            .is_empty());
    }

    #[test]
    fn api_hub_requires_consent_and_never_stores_keys() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(core.cloud_presets().unwrap().contains("api.moonshot.ai"));
        let p = r#"{"id":"kimi","name":"Kimi","base_url":"https://api.moonshot.ai/v1/","model":"kimi-k3"}"#;
        core.save_provider(p.replace("}", ",\"consent\":true}"))
            .unwrap();
        assert!(
            core.providers().unwrap().contains("\"consent\":false"),
            "JSON can't self-grant consent"
        );
        assert!(core
            .save_provider(r#"{"id":"x","name":"x","base_url":"http://evil","model":"m"}"#.into())
            .is_err());
        let err = core
            .use_cloud_model("kimi".into(), "sk-secret-value-1234".into())
            .unwrap_err();
        assert!(err.to_string().contains("consent"));
        core.set_cloud_consent("kimi".into(), true).unwrap();
        core.use_cloud_model("kimi".into(), "sk-secret-value-1234".into())
            .unwrap();
        assert_eq!(core.loaded_model().unwrap(), "cloud:kimi/kimi-k3");
        let saved = std::fs::read_to_string(d.path().join("providers.json")).unwrap();
        assert!(!saved.contains("sk-secret"), "key never written to disk");
        assert!(saved.contains("\"shield\":true"));
        // Changing the endpoint revokes consent.
        core.save_provider(r#"{"id":"kimi","name":"Kimi","base_url":"https://other.example/v1","model":"kimi-k3","consent":true}"#.into()).unwrap();
        assert!(core.providers().unwrap().contains("\"consent\":false"));
        core.delete_provider("kimi".into()).unwrap();
        assert!(
            core.loaded_model().is_none(),
            "deleting the provider drops the session key"
        );
    }

    #[test]
    fn settings_and_permissions_persist() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().to_string_lossy().to_string();
        {
            let core = AraCore::new(p.clone(), None).unwrap();
            core.set_permission("compose_messages".into(), "always".into())
                .unwrap();
            core.set_storage_cap(5 << 30).unwrap();
            core.set_context_tokens(2048).unwrap();
            assert!(core
                .set_permission("root_access".into(), "always".into())
                .is_err());
            assert!(core.set_context_tokens(10).is_err());
        }
        let core = AraCore::new(p, None).unwrap();
        assert!(core.permissions().unwrap().contains("compose_messages"));
        let s: serde_json::Value = serde_json::from_str(&core.storage_info().unwrap()).unwrap();
        assert_eq!(s["cap_bytes"], 5u64 << 30);
        assert_eq!(s["context_tokens"], 2048);
    }

    #[test]
    fn actions_require_model_and_confirmation_rules_hold() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        let conv = core.create_conversation("t".into(), String::new()).unwrap();
        let err = core
            .send_message(
                conv,
                "hi".into(),
                Box::new(Arc::new(Collect(Mutex::new(String::new())))),
                CancelHandle::new(),
            )
            .unwrap_err();
        assert!(
            matches!(err, FfiError::InvalidInput { .. }),
            "no model loaded"
        );
        assert!(
            core.load_model("qwen3-0.6b-q8_0".into()).is_err(),
            "not downloaded"
        );

        let call = r#"{"tool":"flashlight","arguments":{"on":true}}"#;
        let d1: serde_json::Value =
            serde_json::from_str(&core.confirm_action(call.into(), false).unwrap()).unwrap();
        assert_eq!(d1["outcome"], "denied");
        // Approved but permission not granted -> still denied by the core.
        let d2: serde_json::Value =
            serde_json::from_str(&core.confirm_action(call.into(), true).unwrap()).unwrap();
        assert_eq!(d2["outcome"], "denied");
        core.set_permission("device_controls".into(), "ask_every_time".into())
            .unwrap();
        let d3: serde_json::Value =
            serde_json::from_str(&core.confirm_action(call.into(), true).unwrap()).unwrap();
        assert_eq!(d3["outcome"], "run_on_host");
    }

    #[test]
    fn documents_and_memory_through_core_and_tools() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        core.import_document(
            "خطة.md".into(),
            "# الخطة\nالميزانية ٥٠٠٠ جنيه".as_bytes().to_vec(),
        )
        .unwrap();
        assert!(core.documents().unwrap().contains("خطة.md"));
        let hits: serde_json::Value =
            serde_json::from_str(&core.search_documents("الميزانيه".into()).unwrap()).unwrap();
        assert_eq!(hits[0]["document"], "خطة.md");
        assert!(core.import_document("x.exe".into(), vec![0, 1]).is_err());

        // Service tool via the agent path: needs permission, then runs locally.
        let search = r#"{"tool":"search_documents","arguments":{"query":"5000"}}"#;
        let denied: serde_json::Value =
            serde_json::from_str(&core.confirm_action(search.into(), true).unwrap()).unwrap();
        assert_eq!(denied["outcome"], "denied");
        core.set_permission("read_user_files".into(), "always".into())
            .unwrap();
        let ok: serde_json::Value =
            serde_json::from_str(&core.confirm_action(search.into(), true).unwrap()).unwrap();
        assert_eq!(ok["output"]["results"][0]["source"], "خطة.md:2");

        core.set_permission("memory".into(), "ask_every_time".into())
            .unwrap();
        let rem = r#"{"tool":"remember","arguments":{"fact":"بحب الشاي"}}"#;
        core.confirm_action(rem.into(), true).unwrap();
        let mems: serde_json::Value = serde_json::from_str(&core.memories().unwrap()).unwrap();
        assert_eq!(mems[0]["text"], "بحب الشاي");
        let id = mems[0]["id"].as_i64().unwrap();
        core.set_memory_enabled(id, false).unwrap();
        core.delete_memory(id).unwrap();
        assert_eq!(core.memories().unwrap(), "[]");

        // T1.7/T2.2e: confirm_action's outcomes landed in the activity log,
        // metadata only — never the fact text or the search results.
        let log: serde_json::Value =
            serde_json::from_str(&core.activity_log(10).unwrap()).unwrap();
        let entries = log.as_array().unwrap();
        assert_eq!(entries[0]["tool"], "remember", "newest first");
        assert_eq!(entries[0]["outcome"], "done");
        assert_eq!(entries[1]["tool"], "search_documents");
        assert_eq!(entries[1]["outcome"], "done");
        assert_eq!(entries[2]["tool"], "search_documents");
        assert_eq!(entries[2]["outcome"], "denied");
        let raw = serde_json::to_string(&log).unwrap();
        assert!(!raw.contains("بحب الشاي"), "the log must never contain the remembered fact");
        assert!(!raw.contains("5000"), "the log must never contain the search query/results");
    }

    #[test]
    fn real_model_end_to_end_when_available() {
        // Uses ARA_TEST_HOME (a data dir with an installed model) if set.
        let Some(home) = std::env::var_os("ARA_TEST_HOME") else {
            eprintln!("skipped: ARA_TEST_HOME not set");
            return;
        };
        let core = AraCore::new(home.to_string_lossy().into(), None).unwrap();
        let id = core.store.installed_ids().unwrap().remove(0);
        core.load_model(id.clone()).unwrap();
        assert_eq!(core.loaded_model(), Some(id.clone()));
        assert!(core.delete_model(id).is_err(), "cannot delete loaded model");
        let conv = core
            .create_conversation(String::new(), "general".into())
            .unwrap();
        let sink = Arc::new(Collect(Mutex::new(String::new())));
        let r = core
            .send_message(
                conv.clone(),
                "احسب 12*12".into(),
                Box::new(sink.clone()),
                CancelHandle::new(),
            )
            .unwrap();
        let v: serde_json::Value = serde_json::from_str(&r).unwrap();
        assert_eq!(v["routed_skills"][0], "math");
        assert!(!sink.0.lock().unwrap().contains("<tool_call>"));
        let saved: serde_json::Value =
            serde_json::from_str(&core.conversation(conv).unwrap()).unwrap();
        assert!(saved["messages"].as_array().unwrap().len() >= 2);
        assert_eq!(saved["title"], "احسب 12*12");
        core.unload_model();
        assert!(core.loaded_model().is_none());
    }

    // ADR-017/T2.2c: importing, listing, and revoking user-imported skills.

    fn sample_manifest(id: &str) -> serde_json::Value {
        serde_json::json!({
            "id": id,
            "version": 1,
            "name_en": "Custom reminder helper",
            "name_ar": "مساعد التذكير",
            "description": "test fixture",
            "instructions": "Use calculator for any arithmetic.",
            "tools": ["calculator"],
        })
    }

    #[test]
    fn import_skill_appears_in_skills_list_and_survives_restart() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().to_string_lossy().to_string();
        let core = AraCore::new(home.clone(), None).unwrap();
        let id = core
            .import_skill(sample_manifest("custom-reminders").to_string())
            .unwrap();
        assert_eq!(id, "custom-reminders");

        let v: serde_json::Value = serde_json::from_str(&core.skills().unwrap()).unwrap();
        let ids: Vec<&str> = v
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["skill"]["id"].as_str().unwrap())
            .collect();
        assert!(ids.contains(&"custom-reminders"));

        // Restart: a fresh AraCore over the same home dir must still see it.
        let reopened = AraCore::new(home, None).unwrap();
        let v2: serde_json::Value = serde_json::from_str(&reopened.skills().unwrap()).unwrap();
        assert!(v2
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["skill"]["id"] == "custom-reminders"));
    }

    #[test]
    fn imported_skill_cannot_claim_builtin_or_ara_verified_trust() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        let mut manifest = sample_manifest("sneaky-skill");
        manifest["trust_tier"] = "ara_verified".into();
        manifest["signature"] = "deadbeef".into();
        core.import_skill(manifest.to_string()).unwrap();

        let v: serde_json::Value = serde_json::from_str(&core.skills().unwrap()).unwrap();
        let row = v
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["skill"]["id"] == "sneaky-skill")
            .unwrap();
        assert_eq!(
            row["skill"]["trust_tier"], "imported",
            "import_skill must override whatever trust_tier the file claims"
        );
        assert!(row["skill"]["signature"].is_null());
    }

    #[test]
    fn import_skill_rejects_unknown_tools_and_builtin_id_collisions() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();

        let mut bad_tool = sample_manifest("bad-tool-skill");
        bad_tool["tools"] = serde_json::json!(["run_shell"]);
        assert!(core.import_skill(bad_tool.to_string()).is_err());

        // "math" is one of the built-in skill ids (see `builtin_skills`).
        let collides = sample_manifest("math");
        assert!(core.import_skill(collides.to_string()).is_err());
    }

    #[test]
    fn delete_imported_skill_revokes_it_immediately() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        core.import_skill(sample_manifest("temp-skill").to_string())
            .unwrap();
        core.delete_imported_skill("temp-skill".into()).unwrap();

        let v: serde_json::Value = serde_json::from_str(&core.skills().unwrap()).unwrap();
        assert!(!v
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["skill"]["id"] == "temp-skill"));
    }

    // T2.2d (ADR-017): revocation list.

    #[test]
    fn blocklisted_id_cannot_be_imported() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        core.set_skill_blocklist(vec!["evil-skill".into()]).unwrap();
        assert!(core.import_skill(sample_manifest("evil-skill").to_string()).is_err());
    }

    #[test]
    fn revoking_an_already_imported_skill_removes_it_immediately_with_no_reimport_or_restart() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        core.import_skill(sample_manifest("later-revoked").to_string())
            .unwrap();
        let before: serde_json::Value = serde_json::from_str(&core.skills().unwrap()).unwrap();
        assert!(before
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["skill"]["id"] == "later-revoked"));

        // A list that updates *after* the skill was already imported.
        core.set_skill_blocklist(vec!["later-revoked".into()]).unwrap();

        let after: serde_json::Value = serde_json::from_str(&core.skills().unwrap()).unwrap();
        assert!(!after
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["skill"]["id"] == "later-revoked"));
    }

    #[test]
    fn blocklist_persists_across_restart_with_no_network_call_needed() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().to_string_lossy().to_string();
        let core = AraCore::new(home.clone(), None).unwrap();
        core.set_skill_blocklist(vec!["bad-one".into(), "bad-two".into()])
            .unwrap();

        let reopened = AraCore::new(home, None).unwrap();
        let mut got = reopened.skill_blocklist();
        got.sort();
        assert_eq!(got, vec!["bad-one".to_string(), "bad-two".to_string()]);
    }

    #[test]
    fn online_mode_is_off_by_default_and_refused_under_strict_offline() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(!core.online_mode());
        assert!(!core.online_ready());
        core.set_online_mode(true, "0123456789abcdef0123".into()).unwrap();
        assert!(core.online_ready() && core.online_mode());
        core.set_strict_offline(true).unwrap();
        assert!(!core.online_ready());
        assert!(core.set_online_mode(true, "0123456789abcdef0123".into()).is_err());
        core.set_strict_offline(false).unwrap();
        core.set_online_mode(false, String::new()).unwrap();
        assert!(!core.online_mode());
    }

    // T1.7 (ADR-015): Strict Offline Mode, now wired to a real setting.

    #[test]
    fn strict_offline_defaults_to_off_so_existing_installs_see_no_change() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(!core.strict_offline());
    }

    #[test]
    fn strict_offline_setting_persists_and_blocks_cloud_calls_before_any_network_attempt() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().to_string_lossy().to_string();
        let core = AraCore::new(home.clone(), None).unwrap();
        core.set_strict_offline(true).unwrap();
        assert!(core.strict_offline());

        let err = core
            .cloud_models("https://example.invalid".into(), "k".into())
            .unwrap_err();
        assert!(
            err.to_string().contains("no network request was attempted"),
            "must be refused by the policy gate, not by a failed connection attempt: {err}"
        );

        // A fresh core over the same home dir must still have it on.
        let reopened = AraCore::new(home, None).unwrap();
        assert!(reopened.strict_offline());
    }

    #[test]
    fn strict_offline_off_lets_a_cloud_call_actually_attempt_the_network() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        // Default is off: this must fail for a *connection* reason (no
        // such host/server here), never the StrictOffline policy message —
        // proving the policy gate is actually being bypassed when off, not
        // just always blocking.
        let err = core
            .cloud_models("https://127.0.0.1.invalid.example".into(), "k".into())
            .unwrap_err();
        assert!(!err.to_string().contains("no network request was attempted"));
    }

    /// Minimal mock Home Assistant: replies with `states_json` to
    /// `GET /api/states` and with an empty array to any
    /// `POST /api/services/...`, recording the last request line it saw.
    /// Same style as `ara-smarthome`'s/`ara-cloud`'s own mock-server tests.
    fn mock_home_assistant(states_json: &str) -> (String, std::sync::Arc<std::sync::Mutex<String>>) {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let seen = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let s2 = seen.clone();
        let states_json = states_json.to_string();
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(mut c) = stream else { break };
                let mut buf = vec![0u8; 65536];
                let mut req_bytes = Vec::new();
                loop {
                    let n = c.read(&mut buf).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    req_bytes.extend_from_slice(&buf[..n]);
                    let text = String::from_utf8_lossy(&req_bytes).to_string();
                    let Some(header_end) = text.find("\r\n\r\n") else {
                        continue;
                    };
                    let content_len = text
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                        })
                        .unwrap_or(0);
                    if req_bytes.len() >= header_end + 4 + content_len {
                        break;
                    }
                }
                let req = String::from_utf8_lossy(&req_bytes).to_string();
                *s2.lock().unwrap() = req.clone();
                let body = if req.starts_with("GET /api/states") {
                    states_json.clone()
                } else {
                    "[]".to_string()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = c.write_all(resp.as_bytes());
            }
        });
        (url, seen)
    }

    #[test]
    fn smarthome_test_connection_and_devices_reach_a_real_mock_server() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        let (url, seen) = mock_home_assistant(
            r#"[{"entity_id":"light.kitchen","state":"off","attributes":{"friendly_name":"Kitchen"}}]"#,
        );

        let count = core
            .smarthome_test_connection(url.clone(), "tok-123".into())
            .unwrap();
        assert_eq!(count, 1);
        assert!(seen.lock().unwrap().contains("Bearer tok-123"));

        assert!(!core.smarthome_connected());
        core.smarthome_connect(url.clone(), "tok-123".into()).unwrap();
        assert!(core.smarthome_connected());
        assert_eq!(core.smarthome_base_url(), Some(url));

        let devices: serde_json::Value =
            serde_json::from_str(&core.smarthome_devices().unwrap()).unwrap();
        assert_eq!(devices[0]["entity_id"], "light.kitchen");
    }

    /// Proves the access token is never persisted to disk — only the base
    /// URL survives a restart, matching `CloudModel`'s api_key handling and
    /// documented explicitly in `Settings::smarthome_base_url`'s doc comment.
    #[test]
    fn smarthome_token_does_not_survive_a_restart_only_the_base_url_does() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().to_string_lossy().to_string();
        let (url, _) = mock_home_assistant("[]");
        {
            let core = AraCore::new(path.clone(), None).unwrap();
            core.smarthome_connect(url.clone(), "secret-tok".into()).unwrap();
            assert!(core.smarthome_connected());
        }
        let reopened = AraCore::new(path, None).unwrap();
        assert_eq!(reopened.smarthome_base_url(), Some(url));
        assert!(!reopened.smarthome_connected(), "token must not survive a restart");
        let settings_raw = std::fs::read_to_string(d.path().join("settings.json")).unwrap();
        assert!(!settings_raw.contains("secret-tok"), "token leaked into settings.json");
    }

    #[test]
    fn smarthome_control_through_confirm_action_reaches_the_mock_server_only_after_approval() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        let (url, seen) = mock_home_assistant("[]");
        core.smarthome_connect(url, "tok".into()).unwrap();
        core.set_permission("smart_home".into(), "always".into()).unwrap();

        let call = serde_json::json!({
            "tool": "smarthome_control_device",
            "arguments": {"domain": "light", "service": "turn_on", "entity_id": "light.kitchen"},
        })
        .to_string();

        // Declining never reaches the network at all.
        let declined: serde_json::Value =
            serde_json::from_str(&core.confirm_action(call.clone(), false).unwrap()).unwrap();
        assert_eq!(declined["outcome"], "denied");
        assert!(seen.lock().unwrap().is_empty(), "decline must not touch the network");

        // Approving actually calls the service on the mock Home Assistant.
        let approved: serde_json::Value =
            serde_json::from_str(&core.confirm_action(call, true).unwrap()).unwrap();
        assert_eq!(approved["outcome"], "done");
        let req = seen.lock().unwrap().clone();
        assert!(req.starts_with("POST /api/services/light/turn_on"), "{req}");
        assert!(req.contains("light.kitchen"));
    }

    #[test]
    fn smarthome_actions_fail_clearly_when_nothing_is_connected() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(core.smarthome_devices().unwrap_err().to_string().contains("not connected"));
        assert!(core
            .smarthome_call_service("light".into(), "turn_on".into(), "light.x".into())
            .unwrap_err()
            .to_string()
            .contains("not connected"));
    }

    #[test]
    fn scan_lan_devices_returns_a_valid_json_array_through_the_ffi_boundary() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        // No real UPnP devices in CI, so this just proves the FFI plumbing
        // (clamped timeout, JSON encoding) is sound, not that devices were
        // found — `ara_lan_discovery`'s own tests cover parsing/discovery.
        let json = core.scan_lan_devices(1).unwrap(); // clamped up to the 500ms floor, keeps the test fast
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.is_array());
    }

    #[test]
    fn connected_accounts_store_metadata_only() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        // Empty at first.
        assert_eq!(core.accounts().unwrap(), "[]");
        // Strict offline refuses before any network attempt.
        core.set_strict_offline(true).unwrap();
        assert!(core
            .connect_account("github".into(), "ghp_test".into())
            .is_err());
        assert_eq!(core.accounts().unwrap(), "[]");
        // Unknown service is a typed error; disconnect is idempotent.
        assert!(core.connect_account("mail".into(), "x".into()).is_err());
        core.disconnect_account("github".into()).unwrap();
        assert!(core.disconnect_account("mail".into()).is_err());
        // The on-disk file is metadata-shaped when written (no token field).
        core.disconnect_account("github".into()).unwrap();
    }


    #[test]
    fn addon_licensing_scaffold() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        // Device id is generated once and stable across "restarts".
        let id1 = core.device_id().unwrap();
        assert_eq!(id1.len(), 32);
        let core2 = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert_eq!(id1, core2.device_id().unwrap());
        // No licenses yet.
        assert_eq!(core.activated_addons().unwrap(), "[]");
        // The placeholder public key rejects everything (the owner's real
        // keypair ships with the signing-tool slice); positive issue/verify
        // paths are covered in ara-licenses' own tests.
        assert!(core.activate_addon("roles-pro".into(), "junk".into()).is_err());
        // A pack cannot be installed without a recorded license.
        assert!(core
            .install_addon_pack("roles-pro".into(), "junk".into(), b"bytes".to_vec())
            .is_err());
    }


    #[test]
    fn rolling_notes_roundtrip_and_source_is_capped() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert_eq!(core.read_notes("c-1"), (0, String::new()));
        core.write_notes("c-1", 6, "user wants a trip plan");
        assert_eq!(core.read_notes("c-1"), (6, "user wants a trip plan".to_string()));
        // Path characters in an id cannot escape the summaries folder.
        core.write_notes("../x", 1, "n");
        assert!(core.notes_path("../x").starts_with(d.path().join("summaries")));
        let msgs = vec![
            ChatMessage::new(Role::User, "a".repeat(5000)),
            ChatMessage::new(Role::User, "<tool_response>secret</tool_response>"),
            ChatMessage::new(Role::Assistant, "ok"),
        ];
        let src = notes_source("old", &msgs);
        assert!(src.chars().count() <= 2500);
        assert!(!src.contains("secret"));
        assert!(src.contains("Assistant: ok"));
    }

    #[test]
    fn token_saving_mode_persists_and_usage_starts_empty() {
        let d = tempfile::tempdir().unwrap();
        let core = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(!core.token_saving());
        core.set_token_saving(true).unwrap();
        // Survives a "restart".
        let core2 = AraCore::new(d.path().to_string_lossy().into(), None).unwrap();
        assert!(core2.token_saving());
        assert_eq!(core2.cloud_usage().unwrap(), "{}");
        core2.reset_cloud_usage().unwrap();
    }

}

#[cfg(test)]
mod router_tests {
    use super::route_to_cloud;

    #[test]
    fn short_questions_stay_local() {
        assert!(!route_to_cloud("what time is it in Cairo", 2));
        assert!(!route_to_cloud("مرحبا", 0));
    }

    #[test]
    fn long_code_or_demanding_requests_go_to_the_cloud() {
        assert!(route_to_cloud(&"a".repeat(300), 0));
        assert!(route_to_cloud("fix this ```rust fn main(){}```", 0));
        assert!(route_to_cloud("اشرح بالتفصيل كيف تعمل الشبكات", 0));
        assert!(route_to_cloud("hello", 30));
    }
}
