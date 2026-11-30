//! ARA for Windows: native Rust desktop app (Slint UI), same core as the phone.
//!
//! Local models run on this PC and nothing leaves it. "ARA Cloud" is online
//! and only runs after the user accepts the warning in this session.
//! Protection: chat history encrypted at rest (AES-256-GCM, key wrapped by
//! Windows DPAPI), SHA-256 verified model downloads, https-only cloud calls
//! with the core's redaction pass, no listening network port.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod accounts;
mod backup;
mod chat_actions;
mod consent;
mod engine;
mod events;
mod terminal_write;
mod voice_input;
mod history;
mod i18n;
mod i18n_desktop;
mod keystore;
mod locale_files;
mod md;
mod providers;
#[allow(dead_code)] // not wired to the UI yet
mod arabic_text;
mod pcfeat;
mod store;
mod security;
mod smarthome;
mod tasks;
mod ui_text;
use ui_text::apply_language;

use ara_core_api::AraResult;
use consent::{ConsentGate, Decision};
use engine::{friendly_error, Engine};
use serde_json::{json, Value};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

slint::include_modules!();

/// The write plan waiting for the user's confirmation. One at a time: the panel
/// shows exactly this argv, and only the confirm button runs it.
static PENDING_WRITE: std::sync::Mutex<Option<terminal_write::Plan>> = std::sync::Mutex::new(None);

/// The microphone, while it is open. Only a tap opens it and only a tap closes
/// it; dropping it closes the device.
#[cfg(all(feature = "voice-input", windows))]
static RECORDING: std::sync::Mutex<Option<ara_voice::capture::Recording>> =
    std::sync::Mutex::new(None);

/// Whether this build can actually record and transcribe.
fn voice_input_ready() -> bool {
    cfg!(all(feature = "voice-input", windows)) && ara_voice::input::engine_available()
}

/// Whether a speech pack is installed. Without one the engine has no model, so
/// the record button says so instead of opening the microphone for nothing.
fn voice_pack_installed() -> bool {
    let path = voice_store().model_path(ara_voice::packs::recommended().id);
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.len() > 0)
        .unwrap_or(false)
}

#[derive(Clone)]
struct Msg {
    role: String,
    content: String,
    failed: bool,
}

struct Chat {
    title: String,
    msgs: Vec<Msg>,
    archived: bool,
    pinned: bool,
    /// Unix seconds of the last message the user sent; 0 for chats saved
    /// before this was recorded.
    updated: u64,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Which sidebar group a chat sits in: 0 pinned, 1 last 24 hours, 2 the 24
/// hours before that, 3 the rest of the last week, 4 earlier (or unknown).
/// Rolling windows, not calendar days: the app has no time-zone data.
fn chat_group(pinned: bool, updated: u64, now: u64) -> i32 {
    if pinned {
        return 0;
    }
    if updated == 0 || updated > now {
        return if updated > now { 1 } else { 4 };
    }
    match now - updated {
        0..=86_399 => 1,
        86_400..=172_799 => 2,
        172_800..=604_799 => 3,
        _ => 4,
    }
}

struct State {
    engine: Arc<Engine>,
    tasks: Arc<tasks::Tasks>,
    step_cancel: Arc<std::sync::Mutex<Option<ara_core_api::CancellationToken>>>,
    history: history::History,
    chats: Vec<Chat>,
    cur: Option<usize>,
    gate: ConsentGate,
    /// A connect request for a third-party account, held until the user
    /// accepts the consent panel that names the host.
    account_gate: accounts::ConsentGate,
    /// The open Home Assistant session (memory only: the token is dropped
    /// with it) and the devices it last reported.
    smarthome: Option<smarthome::Smarthome>,
    sh_devices: Vec<ara_smarthome::EntityState>,
    /// One device change waiting for the user's confirmation.
    sh_pending: Option<(String, bool)>,
    /// Event rules ("when this happens, run that task").
    events: ara_events::EventStore,
    /// A rule waiting for the user's confirmation: kind, goal, steps, minutes.
    ev_pending: Option<(String, String, u32, u32)>,
    busy: bool,
    /// Chat indices currently shown in the sidebar.
    visible: Vec<usize>,
    status: String,
    status_failed: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

static APP: OnceLock<slint::Weak<App>> = OnceLock::new();

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(s.borrow_mut().as_mut().expect("state")))
}

fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("ARA_HOME") {
        return PathBuf::from(d);
    }
    if let Some(d) = std::env::var_os("APPDATA") {
        return PathBuf::from(d).join("ARA");
    }
    if let Some(h) = std::env::var_os("HOME") {
        return PathBuf::from(h).join(".local/share/ara");
    }
    PathBuf::from(".ara")
}

fn load_chats(json: &str) -> Vec<Chat> {
    let v: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|c| Chat {
                    title: c["title"].as_str().unwrap_or("").to_string(),
                    archived: c["archived"].as_bool().unwrap_or(false),
                    pinned: c["pinned"].as_bool().unwrap_or(false),
                    updated: c["updated"].as_u64().unwrap_or(0),
                    msgs: c["messages"]
                        .as_array()
                        .map(|m| {
                            m.iter()
                                .map(|m| Msg {
                                    role: m["role"].as_str().unwrap_or("user").to_string(),
                                    content: m["content"].as_str().unwrap_or("").to_string(),
                                    failed: false,
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save(st: &State) {
    let v: Vec<Value> = st
        .chats
        .iter()
        .map(|c| {
            json!({"title": c.title, "archived": c.archived, "pinned": c.pinned, "updated": c.updated, "messages": c.msgs.iter().filter(|m| !m.failed)
                .map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>()})
        })
        .collect();
    if let Err(e) = st.history.save(&Value::Array(v).to_string()) {
        eprintln!("could not save chats: {e}");
    }
}

/// The reply the read-aloud button should speak: the newest message that is not
/// the user's and did not fail. A failed turn has nothing worth reading.
fn reply_to_read(st: &State) -> Option<String> {
    st.cur
        .and_then(|i| st.chats.get(i))
        .and_then(|c| pick_reply(&c.msgs))
}

/// Newest message that is not the user's and did not fail.
fn pick_reply(msgs: &[Msg]) -> Option<String> {
    msgs.iter()
        .rev()
        .find(|m| m.role != "user" && !m.failed)
        .map(|m| m.content.clone())
}

/// Saved language choice: "system" or a tag from `i18n::LANGS`.
fn read_lang_pref() -> String {
    std::fs::read_to_string(data_dir().join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["lang"].as_str().map(str::to_string))
        .filter(|l| l == "system" || i18n::LANGS.iter().any(|(t, _, _)| t == l))
        .unwrap_or_else(|| "system".into())
}

fn read_settings() -> Value {
    std::fs::read_to_string(data_dir().join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}
fn write_setting(key: &str, value: Value) -> AraResult<()> {
    let mut settings = read_settings();
    settings[key] = value;
    let path = data_dir().join("settings.json");
    std::fs::write(path.with_extension("tmp"), settings.to_string())?;
    std::fs::rename(path.with_extension("tmp"), path)?;
    Ok(())
}
fn audit(event: &str) {
    use std::io::Write;
    let path = data_dir().join("privacy.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 128 * 1024) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
    {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let _ = writeln!(f, "{seconds} {event}");
    }
}
fn privacy_text() -> String {
    std::fs::read_to_string(data_dir().join("privacy.log"))
        .unwrap_or_else(|_| i18n::tr("privacy_log_empty"))
}

fn refresh(app: &App, model_index: Option<usize>) {
    with(|st| {
        // Archived chats stay out of the sidebar unless the user asks for them;
        // `visible` keeps the list index and the chat index in step.
        let include_archived = app.get_show_archived_chats();
        let needle = app.get_chat_filter().to_lowercase();
        let now = now_secs();
        let mut visible: Vec<usize> = st
            .chats
            .iter()
            .enumerate()
            .filter(|(_, c)| include_archived || !c.archived)
            .filter(|(_, c)| needle.is_empty() || c.title.to_lowercase().contains(&needle))
            .map(|(i, _)| i)
            .collect();
        // Pinned first, then by group; inside a group the newest comes first
        // (new chats are inserted at the front, so the index breaks ties).
        visible.sort_by_key(|&i| {
            let c = &st.chats[i];
            (
                chat_group(c.pinned, c.updated, now),
                std::cmp::Reverse(c.updated),
                i,
            )
        });
        let mut last_group = -1;
        let chats: Vec<ChatItem> = visible
            .iter()
            .map(|&i| {
                let c = &st.chats[i];
                let group = chat_group(c.pinned, c.updated, now);
                let first = group != last_group;
                last_group = group;
                ChatItem {
                    title: if c.title.is_empty() {
                        i18n::tr("d_chat_default").into()
                    } else {
                        c.title.as_str().into()
                    },
                    selected: st.cur == Some(i),
                    group,
                    first,
                    pinned: c.pinned,
                }
            })
            .collect();
        st.visible = visible;
        app.set_chat_title(
            st.cur
                .and_then(|i| st.chats.get(i))
                .map(|c| c.title.as_str())
                .unwrap_or("")
                .into(),
        );
        app.set_chat_archived(
            st.cur
                .and_then(|i| st.chats.get(i))
                .is_some_and(|c| c.archived),
        );
        let msgs: Vec<MsgItem> = st
            .cur
            .and_then(|i| st.chats.get(i))
            .map(|c| {
                c.msgs
                    .iter()
                    .map(|m| {
                        let (text, mono) = md::render(&m.content);
                        MsgItem {
                            text: text.as_str().into(),
                            mine: m.role == "user",
                            failed: m.failed,
                            mono,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        app.set_chats(ModelRc::new(VecModel::from(chats)));
        app.set_messages(ModelRc::new(VecModel::from(msgs)));
        app.set_busy(st.busy);
        app.set_status(SharedString::from(st.status.as_str()));
        app.set_failed_status(st.status_failed);
        let models = st.engine.models();
        let idx = model_index
            .unwrap_or(app.get_model_index().max(0) as usize)
            .min(models.len().saturating_sub(1));
        app.set_model_names(ModelRc::new(VecModel::from(
            models
                .iter()
                .map(|m| {
                    SharedString::from(if m.installed || m.cloud {
                        m.name.clone()
                    } else {
                        format!("{} ({:.1} GB)", m.name, m.size_gb)
                    })
                })
                .collect::<Vec<_>>(),
        )));
        app.set_model_index(idx as i32);
        if let Some(m) = models.get(idx) {
            app.set_model_installed(m.installed);
            app.set_model_cloud(m.cloud);
        }
    });
    refresh_hub(app);
    refresh_accounts(app);
    refresh_smarthome(app, false);
    refresh_events(app);
    refresh_voice_packs(app);
    refresh_store(app);
}

/// The store page: catalog rows and the add-on picker for activation.
fn engine_install_id(dir: &std::path::Path) -> String {
    std::fs::read_to_string(dir.join("install_id"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Currency choice saved in settings ("auto", "egp", "usd") and the region of
/// this PC. Both stay on this PC.
/// The clipboard text, read once. In a debug build ARA_TEST_CLIPBOARD stands
/// in for it so the button can be exercised where there is no Windows clipboard.
fn pc_clipboard_text() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Ok(t) = std::env::var("ARA_TEST_CLIPBOARD") {
        return Some(t);
    }
    ara_clipboard::read_text().ok().flatten()
}

fn store_choice() -> Option<store::Currency> {
    store::Currency::from_setting(read_settings()["currency"].as_str().unwrap_or("auto"))
}

fn store_pricing() -> store::Pricing {
    store::Pricing::new(&i18n::system_region(), store_choice())
}

fn refresh_store(app: &App) {
    app.set_store_currency_index(match store_choice() {
        None => 0,
        Some(store::Currency::Egp) => 1,
        Some(store::Currency::Usd) => 2,
    });
    let dir = data_dir();
    let catalog = store::cached(&dir);
    let list = store::licenses(&dir);
    let now = store::trusted_now(&dir);
    let arabic = i18n::current() == "ar";
    let (items, names) = match &catalog {
        Some(m) => {
            let rows = store::rows(m, &list, now, arabic, &store_pricing());
            let items: Vec<StoreItem> = rows
                .iter()
                .map(|r| StoreItem {
                    id: r.id.as_str().into(),
                    label: {
                        let soon = if r.available {
                            String::new()
                        } else {
                            format!(" · {}", i18n::tr("d_store_soon"))
                        };
                        let state = match r.standing {
                            store::Standing::Active(None) => format!(" · {}", i18n::tr("d_store_owned")),
                            store::Standing::Active(Some(t)) => {
                                format!(" · {} {}", i18n::tr("d_store_until"), store::date_text(t))
                            }
                            store::Standing::Expired(t) => {
                                format!(" · {} {}", i18n::tr("d_store_expired"), store::date_text(t))
                            }
                            store::Standing::None => String::new(),
                        };
                        if r.price.is_empty() {
                            format!("{}{}{} — {}", r.name, soon, state, r.desc).as_str().into()
                        } else {
                            format!("{} · {}{}{} — {}", r.name, r.price, soon, state, r.desc)
                                .as_str()
                                .into()
                        }
                    },
                    owned: r.owned,
                })
                .collect();
            let names: Vec<SharedString> = rows.iter().map(|r| SharedString::from(r.name.as_str())).collect();
            (items, names)
        }
        None => (Vec::new(), Vec::new()),
    };
    app.set_store_items(ModelRc::new(VecModel::from(items)));
    app.set_store_addon_names(ModelRc::new(VecModel::from(names)));
    app.set_store_device_id(store_device_id().into());
    let labels: Vec<SharedString> = order_methods().iter().map(|m| method_label(m).into()).collect();
    app.set_store_method_names(ModelRc::new(VecModel::from(labels)));
    app.set_store_order_pending(store::load_order(&data_dir()).is_some());
}

/// The random install id shown to the buyer and sent with an order.
fn store_device_id() -> String {
    engine::install_id(&data_dir()).unwrap_or_default()
}

/// Payment method ids the proxy accepts; the four built-in ones until the
/// store tab fetched the list.
static ORDER_METHODS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn order_methods() -> Vec<String> {
    let mut g = ORDER_METHODS.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_empty() {
        *g = ara_cloud::orders::parse_methods("");
    }
    g.clone()
}

/// Method names are brand names, so only "Other" is translated.
fn method_label(id: &str) -> String {
    match id {
        "vodafone_cash" => "Vodafone Cash".into(),
        "etisalat_cash" => "Etisalat Cash".into(),
        "binance" => "Binance".into(),
        _ => i18n::tr("d_m_other"),
    }
}

fn net_policy(app: &App) -> ara_cloud::NetworkPolicy {
    if app.get_strict_offline() {
        ara_cloud::NetworkPolicy::StrictOffline
    } else {
        ara_cloud::NetworkPolicy::Online
    }
}

fn order_error_text(e: &ara_core_api::AraError) -> String {
    format!("{} ({})", i18n::tr("d_order_err"), friendly_error(e))
}

/// The API Hub list: providers the user added, with whether a key is stored.
fn refresh_hub(app: &App) {
    with(|st| {
        let items: Vec<HubItem> = providers::load(&read_settings())
            .into_iter()
            .map(|p| {
                let key = if st.engine.has_provider_key(&p.id) {
                    " · key saved"
                } else {
                    ""
                };
                HubItem {
                    id: p.id.as_str().into(),
                    label: format!("{} · {}{key}", p.name, p.model).as_str().into(),
                    allowed: p.allowed,
                }
            })
            .collect();
        app.set_hub_providers(ModelRc::new(VecModel::from(items)));
    });
}

/// An account error for the status line: the friendly text without the core's
/// internal "invalid input: " prefix.
fn account_error(e: &ara_core_api::AraError) -> String {
    friendly_error(e).replace("invalid input: ", "")
}

/// Connected accounts: one row per service, showing the handle when connected.
fn refresh_accounts(app: &App) {
    let dir = data_dir();
    let list = accounts::load(&dir);
    let label = |service: &str| -> String {
        list.iter()
            .find(|a| a.service == service)
            .map(|a| {
                let who = if a.display.is_empty() {
                    a.service.clone()
                } else {
                    a.display.clone()
                };
                if a.chat_id.is_empty() {
                    who
                } else {
                    format!("{who} · {}", a.chat_id)
                }
            })
            .unwrap_or_default()
    };
    let github = list.iter().any(|a| a.service == "github");
    let telegram = list.iter().any(|a| a.service == "telegram");
    app.set_account_github_connected(github);
    app.set_account_telegram_connected(telegram);
    app.set_account_github_label(label("github").as_str().into());
    app.set_account_telegram_label(label("telegram").as_str().into());
}

/// The smart-home section: connected state, the hub URL and one row per
/// device. `reload` re-reads the hub (only after connecting or a change);
/// otherwise the last list is reused so a refresh never opens a socket.
fn refresh_smarthome(app: &App, reload: bool) {
    if reload {
        let result = with(|st| st.smarthome.as_ref().map(|s| s.devices()));
        match result {
            Some(Ok(list)) => with(|st| st.sh_devices = list),
            Some(Err(e)) => app.set_sh_status(account_error(&e).into()),
            None => {}
        }
    }
    let connected = with(|st| st.smarthome.is_some());
    let url = with(|st| st.smarthome.as_ref().map(|s| s.base_url().to_string()))
        .or_else(|| smarthome::saved_url(&read_settings()))
        .unwrap_or_default();
    app.set_sh_connected(connected);
    if connected {
        let text = i18n::tr("d_sh_connected_to").replace("%1$s", &url);
        app.set_sh_url_label(text.as_str().into());
    } else {
        app.set_sh_url_label("".into());
    }
    let rows: Vec<ShDevice> = with(|st| {
        st.sh_devices
            .iter()
            .map(|d| {
                let controllable = smarthome::Smarthome::service_for(&d.entity_id, true).is_ok();
                let on = d.state == "on" || d.state == "locked";
                let name = d.friendly_name.clone().unwrap_or_else(|| d.entity_id.clone());
                // A door is locked or unlocked, not turned on or off.
                let action = if d.entity_id.starts_with("lock.") {
                    if on {
                        i18n::tr("d_sh_unlock")
                    } else {
                        i18n::tr("d_sh_lock")
                    }
                } else if on {
                    i18n::tr("d_sh_turn_off")
                } else {
                    i18n::tr("d_sh_turn_on")
                };
                ShDevice {
                    id: d.entity_id.as_str().into(),
                    label: format!("{} · {}", name, d.state).as_str().into(),
                    controllable,
                    on,
                    action: action.as_str().into(),
                }
            })
            .collect()
    });
    app.set_sh_devices(ModelRc::new(VecModel::from(rows)));
}

/// Open the microphone. Only ever reached from the record button's tap.
#[cfg(all(feature = "voice-input", windows))]
fn start_recording(app: &App) {
    match ara_voice::capture::Recording::start() {
        Ok(rec) => {
            if let Ok(mut slot) = RECORDING.lock() {
                *slot = Some(rec);
            }
            app.set_status(i18n::tr("d_voice_recording").into());
            app.set_failed_status(false);
        }
        Err(e) => {
            app.set_voice_is_recording(false);
            app.set_status(SharedString::from(format!("{e}")));
            app.set_failed_status(true);
        }
    }
}

/// Close the microphone, transcribe what it heard, and put the text in the chat
/// input for review. Nothing is sent: the user presses Send.
#[cfg(all(feature = "voice-input", windows))]
fn stop_and_transcribe(app: &App) {
    let recording = RECORDING.lock().ok().and_then(|mut slot| slot.take());
    let Some(recording) = recording else { return };
    let capped = recording.was_capped();
    let samples = recording.finish();
    let pack_path = voice_store().model_path(ara_voice::packs::recommended().id);
    let weak = app.as_weak();
    let existing = app.get_input_text().to_string();
    let language = voice_input::engine_language(&i18n::current());
    std::thread::spawn(move || {
        let heard = ara_voice::input::wav_from_mono_16k(&samples)
            .and_then(|wav| {
                let engine = ara_voice::engine::WhisperTranscriber::load(&pack_path)?;
                ara_voice::input::Transcriber::transcribe(&engine, &wav, &language)
            })
            .unwrap_or_default();
        let text = ara_voice::input::insert_transcript(&existing, &heard);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = weak.upgrade() {
                app.set_input_text(SharedString::from(text));
                app.set_voice_is_recording(false);
                app.set_failed_status(false);
                if capped {
                    app.set_status(i18n::tr("d_voice_capped").into());
                }
            }
        });
    });
}

/// Builds without the engine say so instead of opening a microphone.
#[cfg(not(all(feature = "voice-input", windows)))]
fn start_recording(app: &App) {
    app.set_voice_is_recording(false);
    app.set_status(i18n::tr("d_voice_input_missing").into());
    app.set_failed_status(false);
}

#[cfg(not(all(feature = "voice-input", windows)))]
fn stop_and_transcribe(app: &App) {
    app.set_voice_is_recording(false);
}

/// The terminal's own folder: the only place its commands may read or write.
fn terminal_root() -> PathBuf {
    data_dir().join("workspace")
}

/// Run one terminal line. This is the confined, read-only terminal from
/// ara-tools: ten commands implemented in Rust, no process started, so there is
/// nothing here for a user to approve.
fn run_terminal_line(line: &str) -> String {
    let root = terminal_root();
    if std::fs::create_dir_all(&root).is_err() {
        return i18n::tr("d_voice_failed").to_string();
    }
    let terminal = match ara_tools::sandbox_shell::Terminal::new(&root, Default::default()) {
        Ok(t) => t,
        Err(_) => return i18n::tr("d_voice_failed").to_string(),
    };
    match terminal.run(line) {
        Ok(out) => out,
        Err(e) => format!("{e}"),
    }
}

/// Where downloaded speech packs live: separate from chat models so the two
/// never overwrite each other.
fn voice_store() -> ara_model_manager::ModelStore {
    ara_model_manager::ModelStore::open(data_dir().join("voice"))
        .expect("voice pack folder can be opened")
}

/// The speech-input pack list: name, size, and whether it is already installed.
fn refresh_voice_packs(app: &App) {
    let installed = voice_store().installed_ids().unwrap_or_default();
    let rows: Vec<VoicePackItem> = ara_voice::packs::PACKS
        .iter()
        .map(|p| VoicePackItem {
            id: p.id.into(),
            label: p.display_name_en.into(),
            size: p.size_label().as_str().into(),
            installed: installed.iter().any(|i| i == p.id),
        })
        .collect();
    app.set_voice_packs_items(ModelRc::new(VecModel::from(rows)));
}

/// The event rules list: one row per rule with its trigger, goal and state.
fn refresh_events(app: &App) {
    let rows = with(|st| st.events.list().unwrap_or_default());
    let items: Vec<EvRow> = rows
        .iter()
        .map(|r| EvRow {
            id: r.id.as_str().into(),
            label: format!("{} · {}", i18n::tr(&format!("d_ev_{}", events::kind_id(r.kind))), r.goal)
                .as_str()
                .into(),
            enabled: r.enabled,
        })
        .collect();
    app.set_ev_rows(ModelRc::new(VecModel::from(items)));
    let names: Vec<SharedString> = events::KINDS
        .iter()
        .map(|k| SharedString::from(i18n::tr(&format!("d_ev_{k}"))))
        .collect();
    app.set_ev_kind_names(ModelRc::new(VecModel::from(names)));
}

/// One event happened: every rule that matches and is past its cooldown
/// becomes a real task, and the rule records which task it started.
fn fire_event_rules(kind: ara_events::EventKind) {
    let now = tasks::now();
    let due = with(|st| st.events.due_requests(kind, now));
    let Ok(reqs) = due else { return };
    for req in reqs {
        let minutes = (req.max_duration_ms / 60_000).max(1) as u32;
        let created = with(|st| {
            st.tasks
                .create_now(&req.goal, &req.persona, req.max_steps, minutes)
        });
        if let Ok(id) = created {
            let _ = with(|st| st.events.fire(&req.rule_id, now, &id));
            audit("event_rule_fired");
        }
    }
}

/// Watch this machine while the app is open. One thread, one sample every
/// 30 s: the rules themselves carry a 15-minute cooldown, so a few seconds of
/// latency cannot change what fires.
fn start_event_watcher() {
    std::thread::spawn(|| {
        let mut monitor = events::Monitor::new();
        loop {
            let fired = monitor.observe(events::sample_now());
            if !fired.is_empty() {
                let _ = slint::invoke_from_event_loop(move || {
                    for kind in fired {
                        fire_event_rules(kind);
                    }
                    if let Some(app) = APP.get().and_then(|w| w.upgrade()) {
                        refresh(&app, None);
                    }
                });
            }
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    });
}

fn refresh_tasks(app: &App) {
    let include_archived = app.get_show_archived();
    let result = with(|st| st.tasks.list_visible(include_archived));
    match result {
        Ok(missions) => {
            app.set_tasks(ModelRc::new(VecModel::from(
                missions
                    .iter()
                    .map(|m| TaskItem {
                        id: m.id.clone().into(),
                        title: format!(
                            "{} [{:?} {}/{}]",
                            m.goal.chars().take(45).collect::<String>(),
                            m.status,
                            m.steps_done,
                            m.budget.max_steps
                        )
                        .into(),
                    })
                    .collect::<Vec<_>>(),
            )));
            let i = app.get_selected_task();
            if missions.is_empty() {
                app.set_selected_task(-1);
                app.set_task_final(true);
                app.set_task_archived(false);
                app.set_task_retryable(false);
                app.set_task_detail("".into());
            } else if i >= missions.len() as i32 {
                app.set_selected_task(0);
            }
            let i = app.get_selected_task();
            if i >= 0 {
                if let Some(m) = missions.get(i as usize) {
                    app.set_task_final(m.status.is_final());
                    app.set_task_archived(m.archived);
                    app.set_task_retryable(matches!(
                        m.status,
                        ara_missions::Status::Failed | ara_missions::Status::Cancelled
                    ));
                    app.set_task_detail(
                        with(|st| st.tasks.detail(&m.id))
                            .unwrap_or_else(|e| friendly_error(&e))
                            .into(),
                    );
                }
            }
        }
        Err(e) => app.set_tasks_status(friendly_error(&e).into()),
    }
    match with(|st| st.tasks.schedules()) {
        Ok(list) => {
            let now_ms = tasks::now();
            app.set_schedules(ModelRc::new(VecModel::from(
                list.iter()
                    .map(|t| {
                        let mins = t.next_fire_ms.saturating_sub(now_ms) / 60_000;
                        TaskItem {
                            id: t.id.clone().into(),
                            title: format!(
                                "{} · {}",
                                t.goal.chars().take(40).collect::<String>(),
                                i18n::fmt(&i18n::tr("d_in_minutes"), &[&mins.to_string()])
                            )
                            .into(),
                        }
                    })
                    .collect::<Vec<_>>(),
            )));
        }
        Err(e) => app.set_tasks_status(friendly_error(&e).into()),
    }
}

/// Run `f` on the UI thread.
fn ui(f: impl FnOnce(&App) + Send + 'static) {
    if let Some(w) = APP.get() {
        let _ = w.upgrade_in_event_loop(move |a| f(&a));
    }
}

fn selected_model(app: &App) -> Option<engine::ModelInfo> {
    with(|st| {
        st.engine
            .models()
            .get(app.get_model_index().max(0) as usize)
            .cloned()
    })
}

fn start_send(app: &App, text: String) {
    let text = text.trim().to_string();
    if text.is_empty() {
        return;
    }
    let Some(model) = selected_model(app) else {
        return;
    };
    if with(|st| st.busy) {
        return;
    }
    if model.cloud && read_settings()["strict_offline"].as_bool().unwrap_or(false) {
        audit("cloud_chat_blocked_offline");
        with(|st| {
            st.status = i18n::tr("d_strict");
            st.status_failed = true;
        });
        refresh(app, None);
        return;
    }
    let text = match with(|st| st.gate.request(text, model.cloud)) {
        Decision::Send(t) => t,
        Decision::AskConsent => {
            // Held in the gate, not sent. Nothing leaves the PC before the answer.
            app.set_show_consent(true);
            return;
        }
    };
    audit(if model.cloud {
        "cloud_chat_started"
    } else {
        "local_chat_started"
    });
    let (engine, history_msgs) = with(|st| {
        if st.cur.is_none() {
            st.chats.insert(
                0,
                Chat {
                    title: String::new(),
                    msgs: vec![],
                    archived: false,
                    pinned: false,
                    updated: 0,
                },
            );
            st.cur = Some(0);
        }
        let i = st.cur.unwrap();
        let c = &mut st.chats[i];
        c.updated = now_secs();
        if c.title.is_empty() {
            c.title = text.chars().take(40).collect();
        }
        c.msgs.push(Msg {
            role: "user".into(),
            content: text.clone(),
            failed: false,
        });
        let h: Vec<(String, String)> = c
            .msgs
            .iter()
            .filter(|m| !m.failed)
            .map(|m| (m.role.clone(), m.content.clone()))
            .collect();
        c.msgs.push(Msg {
            role: "assistant".into(),
            content: String::new(),
            failed: false,
        });
        st.busy = true;
        st.status = String::new();
        st.status_failed = false;
        (st.engine.clone(), h)
    });
    refresh(app, None);
    let chat_idx = with(|st| st.cur).unwrap();
    let id = model.id.clone();
    let consent = with(|st| st.gate.granted());
    std::thread::spawn(move || {
        let res = engine.chat(&id, &history_msgs, consent, &mut |chunk| {
            let chunk = chunk.to_string();
            ui(move |app| {
                with(|st| {
                    if let Some(m) = st.chats.get_mut(chat_idx).and_then(|c| c.msgs.last_mut()) {
                        m.content.push_str(&chunk);
                    }
                });
                refresh(app, None);
            });
        });
        ui(move |app| {
            with(|st| {
                if let Some(c) = st.chats.get_mut(chat_idx) {
                    match res {
                        Ok(()) => {}
                        Err(e) => {
                            if let Some(m) = c.msgs.last_mut() {
                                if m.content.is_empty() {
                                    m.failed = true;
                                    m.content = friendly_error(&e);
                                } else {
                                    m.content.push_str(&format!(
                                        "\n[{}: {}]",
                                        i18n::tr("d_stopped"),
                                        friendly_error(&e)
                                    ));
                                }
                            }
                        }
                    }
                }
                st.busy = false;
                save(st);
            });
            refresh(app, None);
        });
    });
}

/// The Skills page text and the persona list, in the language that is chosen now.
fn refresh_skills(app: &App) {
    let skill_text = engine::local_skills()
        .iter()
        .map(|s| {
            format!(
                "{}\n{}\n{}\n",
                if i18n::current().starts_with("ar") { &s.name_ar } else { &s.name_en },
                s.description,
                s.tools.join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    app.set_personas(ModelRc::new(VecModel::from(
        ara_tools::personas::builtin_personas()
            .iter()
            .map(|p| slint::SharedString::from(if i18n::current().starts_with("ar") { p.name_ar.clone() } else { p.name_en.clone() }))
            .collect::<Vec<_>>(),
    )));
    app.set_skills_text(format!("{}\n\n{}", i18n::tr("d_skills_intro"), skill_text).into());
}

fn run() -> AraResult<()> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    let key = keystore::load_or_create(&dir)?;
    let engine = Arc::new(Engine::open(&dir)?);
    engine.set_strict_offline(read_settings()["strict_offline"].as_bool().unwrap_or(false));
    let history = history::History::new(&dir, key);
    let chats = load_chats(&history.load());
    let cur = if chats.is_empty() { None } else { Some(0) };
    let tasks = Arc::new(tasks::Tasks::open(&dir)?);
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            engine,
            tasks,
            step_cancel: Arc::new(std::sync::Mutex::new(None)),
            history,
            chats,
            cur,
            gate: ConsentGate::default(),
            account_gate: accounts::ConsentGate::default(),
            smarthome: None,
            sh_devices: Vec::new(),
            sh_pending: None,
            events: ara_events::EventStore::open(data_dir().join("event_rules"))
                .expect("event rule store"),
            ev_pending: None,
            busy: false,
            visible: Vec::new(),
            status: String::new(),
            status_failed: false,
        })
    });
    let app = App::new().map_err(|e| ara_core_api::AraError::Internal(e.to_string()))?;
    let _ = APP.set(app.as_weak());
    // Prefer an installed local model first.
    let first = with(|st| {
        st.engine
            .models()
            .iter()
            .position(|m| m.installed)
            .unwrap_or(0)
    });
    apply_language(
        &app,
        &read_lang_pref(),
        with(|st| st.engine.cloud_is_local()),
    );
    let dark = read_settings()["theme"].as_str() == Some("dark");
    app.global::<C>().set_dark(dark);
    app.set_theme_index(i32::from(dark));
    refresh(&app, Some(first));
    start_event_watcher();
    app.set_strict_offline(read_settings()["strict_offline"].as_bool().unwrap_or(false));
    app.set_privacy_log(privacy_text().into());
    refresh_tasks(&app);
    let tools = engine::pure_tools()?;
    refresh_skills(&app);
    let w = app.as_weak();
    // Only these three pages can be opened, and only by the user's own click.
    app.on_open_link(|i| {
        let url = match i {
            0 => "https://www.facebook.com/0XJacks",
            1 => "https://www.facebook.com/profile.php?id=61596153127103",
            2 => "https://www.facebook.com/profile.php?id=61596644535428",
            _ => return,
        };
        #[cfg(windows)]
        let r = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
        #[cfg(target_os = "macos")]
        let r = std::process::Command::new("open").arg(url).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let r = std::process::Command::new("xdg-open").arg(url).spawn();
        let _ = r;
    });
    app.on_create_task(move |goal, steps, minutes, delay, repeat, persona_index| {
        let Some(app) = w.upgrade() else { return };
        let result = (|| -> AraResult<()> {
            let steps = steps
                .parse::<u32>()
                .map_err(|_| ara_core_api::AraError::InvalidInput("max steps".into()))?;
            let minutes = minutes
                .parse::<u32>()
                .map_err(|_| ara_core_api::AraError::InvalidInput("max minutes".into()))?;
            let delay = delay
                .parse::<u32>()
                .map_err(|_| ara_core_api::AraError::InvalidInput("delay minutes".into()))?;
            if repeat && delay == 0 {
                return Err(ara_core_api::AraError::InvalidInput(
                    "daily recurrence needs a start delay".into(),
                ));
            }
            let available = selected_model(&app).is_some_and(|m| m.installed && !m.cloud);
            let personas = ara_tools::personas::builtin_personas();
            let persona = personas
                .get(persona_index.max(0) as usize)
                .map(|p| p.id.clone())
                .unwrap_or_else(|| "general".into());
            with(|st| {
                st.tasks
                    .create_in(&goal, &persona, steps, minutes, delay, repeat)?;
                if delay == 0 && !available {
                    if let Some(m) = st.tasks.list()?.first() {
                        st.tasks.set_status(&m.id, ara_missions::Status::Paused)?;
                    }
                }
                Ok(())
            })
        })();
        app.set_selected_task(0);
        app.set_tasks_status(
            result
                .err()
                .map(|e| friendly_error(&e))
                .unwrap_or_default()
                .into(),
        );
        refresh_tasks(&app);
        if !selected_model(&app).is_some_and(|m| m.installed && !m.cloud) {
            app.set_tasks_status("Paused until you select an installed local model, then Resume. / متوقفة حتى تختار نموذجًا محليًا ثم تستأنف".into());
        }
    });
    let w = app.as_weak();
    app.on_select_task(move |_| {
        if let Some(app) = w.upgrade() {
            refresh_tasks(&app);
        }
    });
    let w = app.as_weak();
    app.on_task_action(move |action| {
        let Some(app) = w.upgrade() else { return };
        let index = app.get_selected_task();
        if index < 0 {
            return;
        }
        if !with(|st| st.busy) && (action == 3 || action == 4) {
            // A retry with no local model would sit in Running and lock the panel
            // with nothing able to generate, so it lands Paused like a new task.
            let available = selected_model(&app).is_some_and(|m| m.installed && !m.cloud);
            let result = with(|st| {
                let list = st.tasks.list_visible(app.get_show_archived())?;
                let m = list
                    .get(index as usize)
                    .ok_or_else(|| ara_core_api::AraError::NotFound("task".into()))?;
                if action == 4 {
                    st.tasks.retry(&m.id)?;
                    if !available {
                        st.tasks.set_status(&m.id, ara_missions::Status::Paused)?;
                    }
                    Ok(())
                } else {
                    st.tasks.set_archived(&m.id, !m.archived)
                }
            });
            app.set_tasks_status(
                result
                    .err()
                    .map(|e| friendly_error(&e))
                    .unwrap_or_else(|| {
                        if action == 4 && !available {
                            "Retried and paused: select an installed local model, then Resume. / أعيدت ومتوقفة: اختر نموذجًا محليًا مثبتًا ثم استأنف".to_string()
                        } else {
                            String::new()
                        }
                    })
                    .into(),
            );
            refresh_tasks(&app);
            return;
        }
        if with(|st| st.busy) {
            // Stop/pause reaches the running generation; nothing else is safe mid-step.
            if action == 0 || action == 2 {
                let wanted = if action == 0 {
                    ara_missions::Status::Paused
                } else {
                    ara_missions::Status::Cancelled
                };
                with(|st| {
                    st.tasks.request_stop(wanted);
                    if let Ok(slot) = st.step_cancel.lock() {
                        if let Some(token) = slot.as_ref() {
                            token.cancel();
                        }
                    }
                });
                app.set_tasks_status(i18n::tr("d_stopping").into());
            }
            return;
        }
        if action == 1 && !selected_model(&app).is_some_and(|m| m.installed && !m.cloud) {
            app.set_tasks_status(
                "Select an installed local model first. / اختر نموذجًا محليًا مثبتًا أولًا".into(),
            );
            return;
        }
        let result = with(|st| {
            let list = st.tasks.list_visible(app.get_show_archived())?;
            let m = list
                .get(index as usize)
                .ok_or_else(|| ara_core_api::AraError::NotFound("task".into()))?;
            st.tasks.set_status(
                &m.id,
                match action {
                    0 => ara_missions::Status::Paused,
                    1 => ara_missions::Status::Running,
                    _ => ara_missions::Status::Cancelled,
                },
            )
        });
        app.set_tasks_status(
            result
                .err()
                .map(|e| friendly_error(&e))
                .unwrap_or_default()
                .into(),
        );
        refresh_tasks(&app);
    });
    let w = app.as_weak();
    app.on_select_schedule(|_| {});
    let w = app.as_weak();
    app.on_show_archived_changed(move |_| {
        if let Some(app) = w.upgrade() {
            refresh_tasks(&app);
        }
    });
    let w = app.as_weak();
    app.on_cancel_schedule(move |index| {
        if with(|st| st.busy) || index < 0 {
            return;
        }
        let result = with(|st| {
            let list = st.tasks.schedules()?;
            let t = list
                .get(index as usize)
                .ok_or_else(|| ara_core_api::AraError::NotFound("scheduled task".into()))?;
            st.tasks.cancel_schedule(&t.id)
        });
        if let Some(app) = w.upgrade() {
            app.set_tasks_status(
                result
                    .err()
                    .map(|e| friendly_error(&e))
                    .unwrap_or_default()
                    .into(),
            );
            refresh_tasks(&app);
        }
    });
    let w = app.as_weak();
    app.on_run_tool(move |index, a, b, c| {
        let result = (|| -> AraResult<String> {
            let (id, arguments) = match index {
                0 => ("calculator", json!({"expression": a.as_str()})),
                1 => ("unit_convert", json!({"value": a.parse::<f64>().map_err(|_| ara_core_api::AraError::InvalidInput("Enter a number / أدخل رقمًا".into()))?, "from":b.as_str(), "to": c.as_str()})),
                2 => ("date_calc", json!({"op":"weekday", "date":a.as_str()})),
                3 => ("text_stats", json!({"text":a.as_str()})),
                _ => return Err(ara_core_api::AraError::InvalidInput("tool selection".into())),
            };
            let call = ara_tools::ToolCall { tool: id.into(), arguments };
            let tools = engine::pure_tools()?;
            let dispatch = tools.dispatch(&call, &ara_tools::policy::PermissionStore::default(), false);
            Ok(match dispatch {
                ara_tools::Dispatch::Done { output, .. } => {
                    if let Some(value) = output.get("result") { format!("{}", value.as_str().map(str::to_string).unwrap_or_else(|| value.to_string())) }
                    else { output.as_object().map(|m| m.iter().map(|(k,v)| format!("{k}: {}", v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()))).collect::<Vec<_>>().join("\n")).unwrap_or_else(|| output.to_string()) }
                },
                ara_tools::Dispatch::Denied { reason, .. } => reason,
                _ => "Action is unavailable / الإجراء غير متاح".into(),
            })
        })();
        audit("local_tool_requested");
        if let Some(app) = w.upgrade() {
            app.set_tool_result(result.unwrap_or_else(|e| friendly_error(&e)).into());
            app.set_privacy_log(privacy_text().into());
        }
    });
    let task_timer = slint::Timer::default();
    task_timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(5),
        || {
            let Some(app) = APP.get().and_then(|w| w.upgrade()) else {
                return;
            };
            if with(|st| st.busy) {
                return;
            }
            let Some(model) = selected_model(&app).filter(|m| m.installed && !m.cloud) else {
                let _ = with(|st| st.tasks.pause_without_model());
                refresh_tasks(&app);
                if app.get_tasks_status().is_empty() {
                    app.set_tasks_status(i18n::tr("d_tasks_need_model").into());
                }
                return;
            };
            let has_work = with(|st| {
                st.tasks
                    .list()
                    .is_ok_and(|ms| ms.iter().any(|m| m.status == ara_missions::Status::Running))
                    || st.tasks.scheduled().is_ok_and(|s| !s.is_empty())
            });
            if !has_work {
                return;
            }
            let token = ara_core_api::CancellationToken::new();
            let (tasks, engine, slot) = with(|st| {
                st.busy = true;
                if let Ok(mut slot) = st.step_cancel.lock() {
                    *slot = Some(token.clone());
                }
                (st.tasks.clone(), st.engine.clone(), st.step_cancel.clone())
            });
            refresh(&app, None);
            std::thread::spawn(move || {
                let result = tasks.tick(&engine, &model.id, &token);
                ui(move |app| {
                    with(|st| {
                        st.busy = false;
                        if let Ok(mut slot) = slot.lock() {
                            *slot = None;
                        }
                    });
                    if let Err(e) = result {
                        app.set_tasks_status(friendly_error(&e).into());
                    }
                    refresh_tasks(app);
                    refresh(app, None);
                });
            });
        },
    );

    let w = app.as_weak();
    app.on_strict_changed(move |enabled| {
        let Some(app) = w.upgrade() else { return };
        if with(|st| st.busy) {
            return;
        }
        match write_setting("strict_offline", json!(enabled)) {
            Ok(()) => {
                with(|st| {
                    st.engine.set_strict_offline(enabled);
                    st.gate = ConsentGate::default();
                });
                app.set_strict_offline(enabled);
                audit(if enabled {
                    "strict_offline_enabled"
                } else {
                    "strict_offline_disabled"
                });
                app.set_privacy_log(privacy_text().into());
            }
            Err(e) => app.set_settings_status(friendly_error(&e).into()),
        }
    });
    app.on_scan(move || {
        if with(|st| st.busy) {
            return;
        }
        with(|st| st.busy = true);
        ui(|app| refresh(app, None));
        let ar = i18n::tr("tab_chat") == i18n::tr_in("ar", "tab_chat");
        std::thread::spawn(move || {
            let report = security::scan(&data_dir(), ar).unwrap_or_else(|e| friendly_error(&e));
            audit("security_scan_completed");
            ui(move |app| {
                with(|st| st.busy = false);
                app.set_security_report(report.into());
                app.set_privacy_log(privacy_text().into());
                refresh(app, None);
            });
        });
    });
    app.on_backup(move |restore, path, pass| {
        if with(|st| st.busy) {
            return;
        }
        let path = PathBuf::from(path.as_str());
        if !path.is_absolute() {
            ui(|app| app.set_settings_status("Use an absolute backup path".into()));
            return;
        }
        // Never write an archive over one of ARA's live files.
        let home = std::fs::canonicalize(data_dir()).unwrap_or_else(|_| data_dir());
        let parent = path.parent().and_then(|p| std::fs::canonicalize(p).ok());
        if parent.as_ref().is_none_or(|p| p.starts_with(&home)) {
            ui(|app| {
                app.set_settings_status(
                    "Choose an existing folder outside ARA's data directory".into(),
                )
            });
            return;
        }
        with(|st| {
            save(st);
            st.busy = true;
        });
        ui(|app| refresh(app, None));
        let chats = with(|st| st.history.load());
        let settings = read_settings().to_string();
        let task_data = with(|st| st.tasks.export_json()).unwrap_or_else(|_| "{}".into());
        std::thread::spawn(move || {
            let result = if restore {
                backup::restore(&path, &pass).map(Some)
            } else {
                backup::export(&path, &pass, &chats, &settings, &task_data).map(|_| None)
            };
            ui(move |app| {
                with(|st| st.busy = false);
                match result {
                    Err(e) => app.set_settings_status(friendly_error(&e).into()),
                    Ok(restored) => {
                        if let Some((chats, settings, task_data)) = restored {
                            // Every store the restore replaces is copied first, so a
                            // failure part way through puts the old state back rather
                            // than leaving chats, tasks and settings from different days.
                            let home = data_dir();
                            let guard = backup::Snapshot::take(
                                &[
                                    home.join("chats.enc"),
                                    home.join("settings.json"),
                                    home.join("missions"),
                                    home.join("scheduler"),
                                ],
                                &home.join("restore-recovery"),
                            );
                            let mut guard = match guard {
                                Ok(g) => g,
                                Err(e) => {
                                    app.set_settings_status(
                                        format!("Restore not started: {e}").into(),
                                    );
                                    refresh(app, None);
                                    return;
                                }
                            };
                            let mut failure: Option<String> = None;
                            if let Err(e) = with(|st| st.history.save(&chats)) {
                                failure = Some(friendly_error(&e));
                            }
                            if failure.is_none() {
                                if let Some(json) = task_data.as_deref() {
                                    if let Err(e) = with(|st| st.tasks.import_json(json)) {
                                        failure = Some(friendly_error(&e));
                                    }
                                }
                            }
                            let mut settings: Value =
                                serde_json::from_str(&settings).unwrap_or_else(|_| json!({}));
                            if !settings.is_object() {
                                settings = json!({});
                            }
                            // A backup cannot silently relax the current offline protection.
                            let offline = app.get_strict_offline()
                                || settings["strict_offline"].as_bool().unwrap_or(false);
                            settings["strict_offline"] = json!(offline);
                            if failure.is_none() {
                                if let Err(e) = std::fs::write(
                                    data_dir().join("settings.json"),
                                    settings.to_string(),
                                ) {
                                    failure = Some(format!("settings write failed: {e}"));
                                }
                            }
                            if let Some(why) = failure {
                                let undone = guard.rollback();
                                let now = with(|st| st.history.load());
                                with(|st| {
                                    st.chats = load_chats(&now);
                                    st.cur = if st.chats.is_empty() { None } else { Some(0) };
                                });
                                let status = match undone {
                                    Ok(()) => format!("Restore failed, previous data kept: {why}"),
                                    Err(e) => format!(
                                        "Restore failed and could not be undone ({why} / {e}). The previous data is still in {}",
                                        home.join("restore-recovery").display()
                                    ),
                                };
                                app.set_settings_status(status.into());
                                refresh(app, None);
                                return;
                            }
                            guard.keep();
                            with(|st| {
                                st.chats = load_chats(&chats);
                                st.cur = if st.chats.is_empty() { None } else { Some(0) };
                                st.gate = ConsentGate::default();
                            });
                            with(|st| st.engine.set_strict_offline(offline));
                            app.set_strict_offline(offline);
                            apply_language(
                                app,
                                &read_lang_pref(),
                                with(|st| st.engine.cloud_is_local()),
                            );
                            app.set_settings_status(i18n::tr("d_restore_done").into());
                            audit("backup_restored");
                        } else {
                            audit("backup_exported");
                            app.set_settings_status(i18n::tr("export_done").into());
                        }
                        app.set_privacy_log(privacy_text().into());
                    }
                }
                refresh(app, None);
            });
        });
    });
    let w_store = app.as_weak();
    app.on_store_refresh(move || {
        let Some(app) = w_store.upgrade() else { return };
        let policy = if app.get_strict_offline() {
            ara_cloud::NetworkPolicy::StrictOffline
        } else {
            ara_cloud::NetworkPolicy::Online
        };
        let base = with(|st| st.engine.cloud_base());
        let fetched = ara_cloud::orders::fetch_methods(&base, policy);
        *ORDER_METHODS.lock().unwrap_or_else(|e| e.into_inner()) = fetched;
        match store::refresh(&data_dir(), policy) {
            Ok(m) => {
                app.set_store_status(format!("{}: {}", i18n::tr("d_store_refresh"), m.addons.len()).into());
                audit("store_catalog_refreshed");
            }
            Err(e) if format!("{e}").contains(store::CODE_EXPIRED) => {
                app.set_store_status(i18n::tr("d_store_code_expired").into())
            }
            Err(e) => app.set_store_status(format!("{e}").into()),
        }
        refresh_store(&app);
    });

    let w_clip = app.as_weak();
    app.on_clip_ask(move || {
        let Some(app) = w_clip.upgrade() else { return };
        // One read, only because the button was pressed.
        let raw = pc_clipboard_text();
        match raw.as_deref().map(pcfeat::prepare_clip) {
            None | Some(pcfeat::Clip::Empty) => app.set_status(i18n::tr("d_clip_empty").into()),
            Some(pcfeat::Clip::Text { text, cut, hidden }) => {
                let mut note = String::new();
                if cut > 0 {
                    note.push_str(&i18n::tr("d_clip_cut").replace("{n}", &cut.to_string()));
                }
                if hidden > 0 {
                    if !note.is_empty() {
                        note.push(' ');
                    }
                    note.push_str(&i18n::tr("d_clip_hidden").replace("{n}", &hidden.to_string()));
                }
                let block = pcfeat::clip_block(&i18n::tr("d_clip_heading"), &text);
                let cur = app.get_input_text().to_string();
                let joined = if cur.trim().is_empty() { block } else { format!("{cur}\n{block}") };
                app.set_input_text(joined.as_str().into());
                app.set_status(note.as_str().into());
            }
        }
    });

    let w_cur = app.as_weak();
    app.on_store_currency_changed(move |i| {
        let Some(app) = w_cur.upgrade() else { return };
        let choice = match i {
            1 => Some(store::Currency::Egp),
            2 => Some(store::Currency::Usd),
            _ => None,
        };
        if let Err(e) = write_setting("currency", json!(store::Currency::setting(choice))) {
            app.set_store_status(friendly_error(&e).into());
            return;
        }
        refresh_store(&app);
    });

    let w_copy = app.as_weak();
    app.on_store_copy_id(move || {
        let Some(app) = w_copy.upgrade() else { return };
        match ara_clipboard::copy_text(&store_device_id()) {
            Ok(()) => app.set_store_status(i18n::tr("d_msg_copied").into()),
            Err(e) => app.set_store_status(e.into()),
        }
    });

    let w_submit = app.as_weak();
    app.on_store_submit(move |index, method_index, sent_from, contact, note| {
        let Some(app) = w_submit.upgrade() else { return };
        let dir = data_dir();
        let Some(addon) = store::cached(&dir).and_then(|c| c.addons.get(index.max(0) as usize).cloned()) else {
            app.set_store_status(i18n::tr("d_store_empty").into());
            return;
        };
        let methods = order_methods();
        let Some(method) = methods.get(method_index.max(0) as usize).cloned() else { return };
        let input = ara_cloud::orders::OrderInput {
            device_id: store_device_id(),
            addon_id: addon.id.clone(),
            plan: store::plan_for(&addon),
            payment_method: method,
            sent_from: sent_from.to_string(),
            contact: contact.to_string(),
            note: note.to_string(),
        };
        let policy = net_policy(&app);
        let base = with(|st| {
            st.busy = true;
            st.engine.cloud_base()
        });
        app.set_store_status(i18n::tr("d_order_sending").into());
        std::thread::spawn(move || {
            let cancel = ara_core_api::CancellationToken::new();
            let res = ara_cloud::orders::submit_order(&base, &input, policy, &cancel);
            ui(move |app| {
                with(|st| st.busy = false);
                match res {
                    Ok(text) => {
                        let id = serde_json::from_str::<Value>(&text)
                            .ok()
                            .and_then(|v| v["order_id"].as_str().map(str::to_string));
                        match id {
                            Some(order_id) => {
                                let saved = store::save_order(&data_dir(), &store::PendingOrder { order_id, addon_id: input.addon_id.clone() });
                                audit("store_order_sent");
                                app.set_store_status(match saved {
                                    Ok(()) => i18n::tr("d_order_review"),
                                    Err(e) => order_error_text(&e),
                                }.into());
                            }
                            None => app.set_store_status(i18n::tr("d_order_err").into()),
                        }
                    }
                    Err(e) => app.set_store_status(order_error_text(&e).into()),
                }
                refresh_store(&app);
            });
        });
    });

    let w_check = app.as_weak();
    app.on_store_check(move || {
        let Some(app) = w_check.upgrade() else { return };
        let dir = data_dir();
        let Some(order) = store::load_order(&dir) else {
            refresh_store(&app);
            return;
        };
        let policy = net_policy(&app);
        let base = with(|st| {
            st.busy = true;
            st.engine.cloud_base()
        });
        app.set_store_status(i18n::tr("d_order_sending").into());
        std::thread::spawn(move || {
            let device = store_device_id();
            let res = ara_cloud::orders::order_status(&base, &device, &order.order_id, policy);
            ui(move |app| {
                with(|st| st.busy = false);
                let dir = data_dir();
                let text = match res {
                    Err(e) => order_error_text(&e),
                    Ok(json) => match store::parse_status(&json) {
                        store::OrderState::UnderReview => i18n::tr("d_order_review"),
                        store::OrderState::Rejected => {
                            store::clear_order(&dir);
                            audit("store_order_rejected");
                            i18n::tr("d_order_rejected")
                        }
                        store::OrderState::Approved(code) => match store::activate(&dir, &device, &order.addon_id, &code) {
                            Ok(_) => {
                                store::clear_order(&dir);
                                audit("licence_activated");
                                i18n::tr("d_order_approved")
                            }
                            Err(e) if format!("{e}").contains(store::CODE_EXPIRED) => {
                                i18n::tr("d_store_code_expired")
                            }
                            Err(e) => order_error_text(&e),
                        },
                    },
                };
                app.set_store_status(text.into());
                refresh_store(&app);
            });
        });
    });

    let w_activate = app.as_weak();
    app.on_store_activate(move |index, code| {
        let Some(app) = w_activate.upgrade() else { return };
        let dir = data_dir();
        let Some(catalog) = store::cached(&dir) else {
            app.set_store_status(i18n::tr("d_store_empty").into());
            return;
        };
        let Some(addon) = catalog.addons.get(index.max(0) as usize) else {
            return;
        };
        let device = engine_install_id(&dir);
        match store::activate(&dir, &device, &addon.id, &code) {
            Ok(lic) => {
                let _ = lic;
                app.set_store_status(i18n::tr("d_store_activated").into());
                audit("licence_activated");
            }
            Err(e) => app.set_store_status(format!("{e}").into()),
        }
        refresh_store(&app);
    });

    let w = app.as_weak();
    let w_allow = w.clone();
    let w_remove = w.clone();
    let w_wipe = w.clone();
    app.on_hub_add(move |name, url, model, key| {
        let Some(app) = w.upgrade() else { return };
        let mut settings = read_settings();
        match providers::add(&mut settings, &name, &url, &model) {
            Ok(p) => {
                if let Err(e) = write_setting("providers", settings["providers"].clone()) {
                    app.set_hub_status(format!("{e}").into());
                    return;
                }
                if !key.trim().is_empty() {
                    if let Err(e) = with(|st| st.engine.set_provider_key(&p.id, &key)) {
                        app.set_hub_status(format!("{e}").into());
                        return;
                    }
                }
                audit("hub_provider_added");
                app.set_hub_status(i18n::tr("d_hub_saved").into());
            }
            Err(e) => app.set_hub_status(format!("{e}").into()),
        }
        refresh(&app, None);
    });

    app.on_hub_allow(move |id, allowed| {
        let Some(app) = w_allow.upgrade() else { return };
        let mut settings = read_settings();
        if let Err(e) = providers::set_allowed(&mut settings, &id, allowed) {
            app.set_hub_status(format!("{e}").into());
            return;
        }
        if let Err(e) = write_setting("providers", settings["providers"].clone()) {
            app.set_hub_status(format!("{e}").into());
            return;
        }
        audit(if allowed {
            "hub_provider_allowed"
        } else {
            "hub_provider_disallowed"
        });
        app.set_hub_status(i18n::tr("d_hub_saved").into());
        refresh(&app, None);
    });

    app.on_hub_remove(move |id| {
        let Some(app) = w_remove.upgrade() else { return };
        let mut settings = read_settings();
        if !providers::remove(&mut settings, id.as_str()) {
            return;
        }
        if let Err(e) = write_setting("providers", settings["providers"].clone()) {
            app.set_hub_status(format!("{e}").into());
            return;
        }
        // The sealed key goes with the provider.
        let key = data_dir().join("providers").join(format!("{id}.key"));
        let _ = std::fs::remove_file(key);
        audit("hub_provider_removed");
        app.set_hub_status(i18n::tr("d_hub_saved").into());
        refresh(&app, None);
    });

    let w_acc = app.as_weak();
    app.on_account_connect(move |service, token, chat_id| {
        let Some(app) = w_acc.upgrade() else { return };
        // Nothing is sent yet: the request is held and the consent panel names
        // the host the token would go to.
        let asked = with(|st| st.account_gate.ask(&service, &token, &chat_id));
        match asked {
            Ok(host) => {
                let text = i18n::tr("d_acc_consent").replace("%1$s", host);
                app.set_account_consent(text.as_str().into());
                app.set_account_status("".into());
            }
            Err(e) => {
                app.set_account_consent("".into());
                app.set_account_status(account_error(&e).into());
            }
        }
    });

    let w_acc_ans = app.as_weak();
    app.on_account_consent_answer(move |accepted| {
        let Some(app) = w_acc_ans.upgrade() else { return };
        app.set_account_consent("".into());
        if !accepted {
            with(|st| st.account_gate.cancel());
            app.set_account_status(i18n::tr("d_acc_cancelled").into());
            return;
        }
        let Some(req) = with(|st| st.account_gate.take()) else {
            return;
        };
        let policy = if app.get_strict_offline() {
            ara_cloud::NetworkPolicy::StrictOffline
        } else {
            ara_cloud::NetworkPolicy::Online
        };
        match accounts::connect(&data_dir(), &req.service, &req.token, &req.chat_id, policy) {
            Ok(a) => {
                audit("account_connected");
                let text = i18n::tr("d_acc_connected_as").replace("%1$s", &a.display);
                app.set_account_status(text.as_str().into());
            }
            Err(e) => app.set_account_status(account_error(&e).into()),
        }
        refresh_accounts(&app);
    });

    let w_acc_rm = app.as_weak();
    app.on_account_disconnect(move |service| {
        let Some(app) = w_acc_rm.upgrade() else { return };
        match accounts::remove(&data_dir(), &service) {
            Ok(true) => {
                audit("account_disconnected");
                app.set_account_status(i18n::tr("d_acc_disconnected").into());
            }
            Ok(false) => {}
            Err(e) => app.set_account_status(friendly_error(&e).into()),
        }
        refresh_accounts(&app);
    });

    let w_sh = app.as_weak();
    app.on_sh_connect(move |url, token| {
        let Some(app) = w_sh.upgrade() else { return };
        let mut settings = read_settings();
        match smarthome::connect(&data_dir(), &mut settings, &url, &token) {
            Ok(devices) => {
                if let Err(e) = write_setting("smarthome_url", settings["smarthome_url"].clone()) {
                    app.set_sh_status(account_error(&e).into());
                    return;
                }
                match smarthome::Smarthome::open(&url, &token) {
                    Ok(session) => with(|st| {
                        st.smarthome = Some(session);
                        st.sh_devices = devices.clone();
                    }),
                    Err(e) => {
                        app.set_sh_status(account_error(&e).into());
                        return;
                    }
                }
                audit("smarthome_connected");
                let text = i18n::tr("d_sh_connected_count")
                    .replace("%1$d", &devices.len().to_string());
                app.set_sh_status(text.as_str().into());
            }
            Err(e) => app.set_sh_status(account_error(&e).into()),
        }
        refresh_smarthome(&app, false);
    });

    let w_sh_toggle = app.as_weak();
    app.on_sh_toggle(move |id, on| {
        let Some(app) = w_sh_toggle.upgrade() else { return };
        // A device change is a real-world effect: hold it and ask, naming the
        // device and the change. Nothing is sent until the user says yes.
        let name = with(|st| {
            st.sh_devices
                .iter()
                .find(|d| d.entity_id == id.as_str())
                .and_then(|d| d.friendly_name.clone())
                .unwrap_or_else(|| id.to_string())
        });
        let key = if on { "d_sh_confirm_on" } else { "d_sh_confirm_off" };
        app.set_sh_confirm(i18n::tr(key).replace("%1$s", &name).as_str().into());
        with(|st| st.sh_pending = Some((id.to_string(), on)));
    });

    let w_sh_ans = app.as_weak();
    app.on_sh_confirm_answer(move |go| {
        let Some(app) = w_sh_ans.upgrade() else { return };
        app.set_sh_confirm("".into());
        let pending = with(|st| st.sh_pending.take());
        let Some((id, on)) = pending else { return };
        if !go {
            app.set_sh_status(i18n::tr("d_sh_cancelled").into());
            return;
        }
        let result = with(|st| {
            st.smarthome
                .as_ref()
                .ok_or_else(|| ara_core_api::AraError::InvalidInput("not connected".into()))
                .and_then(|s| s.control(&id, on))
        });
        match result {
            Ok(()) => {
                audit("smarthome_controlled");
                app.set_sh_status(i18n::tr("d_sh_done").into());
                refresh_smarthome(&app, true);
            }
            Err(e) => app.set_sh_status(account_error(&e).into()),
        }
    });

    let w_sh_refresh = app.as_weak();
    app.on_sh_refresh(move || {
        let Some(app) = w_sh_refresh.upgrade() else { return };
        refresh_smarthome(&app, true);
    });

    let w_sh_off = app.as_weak();
    app.on_sh_disconnect(move || {
        let Some(app) = w_sh_off.upgrade() else { return };
        let mut settings = read_settings();
        let _ = smarthome::disconnect(&data_dir(), &mut settings);
        let _ = write_setting("smarthome_url", settings["smarthome_url"].clone());
        with(|st| {
            st.smarthome = None;
            st.sh_devices.clear();
            st.sh_pending = None;
        });
        audit("smarthome_disconnected");
        app.set_sh_confirm("".into());
        app.set_sh_status("".into());
        refresh_smarthome(&app, false);
    });

    let w_ev = app.as_weak();
    app.on_ev_create(move |kind_index, goal, steps, minutes| {
        let Some(app) = w_ev.upgrade() else { return };
        let kind = events::KINDS
            .get(kind_index.max(0) as usize)
            .copied()
            .unwrap_or("battery_low");
        // A rule that fires starts a task on its own, so ask first and name
        // both the trigger and what will run.
        if let Err(e) = events::check_goal(&goal) {
            app.set_ev_status(account_error(&e).into());
            return;
        }
        let steps = steps.trim().parse::<u32>().unwrap_or(10).clamp(1, 50);
        let minutes = minutes.trim().parse::<u32>().unwrap_or(30).clamp(1, 240);
        let text = i18n::tr("d_ev_confirm")
            .replace("%1$s", &i18n::tr(&format!("d_ev_{kind}")));
        app.set_ev_confirm(text.as_str().into());
        with(|st| st.ev_pending = Some((kind.to_string(), goal.to_string(), steps, minutes)));
    });

    let w_ev_ans = app.as_weak();
    app.on_ev_confirm_answer(move |go| {
        let Some(app) = w_ev_ans.upgrade() else { return };
        app.set_ev_confirm("".into());
        let pending = with(|st| st.ev_pending.take());
        let Some((kind, goal, steps, minutes)) = pending else { return };
        if !go {
            app.set_ev_status(i18n::tr("d_sh_cancelled").into());
            return;
        }
        let result = with(|st| {
            events::create_rule(&st.events, &kind, &goal, "general", steps, minutes, tasks::now())
        });
        match result {
            Ok(_) => {
                audit("event_rule_created");
                app.set_ev_status(i18n::tr("d_hub_saved").into());
            }
            Err(e) => app.set_ev_status(account_error(&e).into()),
        }
        refresh_events(&app);
    });

    let w_ev_toggle = app.as_weak();
    app.on_ev_toggle(move |id, enabled| {
        let Some(app) = w_ev_toggle.upgrade() else { return };
        let _ = with(|st| st.events.set_enabled(&id, enabled));
        refresh_events(&app);
    });

    let w_ev_del = app.as_weak();
    app.on_ev_delete(move |id| {
        let Some(app) = w_ev_del.upgrade() else { return };
        let _ = with(|st| st.events.delete(&id));
        audit("event_rule_deleted");
        refresh_events(&app);
    });

    app.on_wipe(move || {
        let Some(app) = w_wipe.upgrade() else { return };
        if with(|st| st.busy) {
            return;
        }
        let result = (|| -> AraResult<()> {
            for name in [
                "chats.enc",
                "tasks.enc",
                "chat.key",
                "install_id",
                "settings.json",
                "privacy.log",
                "integrity-baseline.json",
                "accounts.json",
                "smarthome.key",
            ] {
                let path = data_dir().join(name);
                if path.exists() {
                    std::fs::remove_file(path)?;
                }
            }
            for name in ["missions", "scheduler", "accounts", "event_rules"] {
                let path = data_dir().join(name);
                if path.exists() {
                    std::fs::remove_dir_all(path)?;
                }
            }
            let key = keystore::load_or_create(&data_dir())?;
            let engine = Arc::new(Engine::open(&data_dir())?);
            engine.set_strict_offline(true);
            with(|st| {
                st.tasks = Arc::new(tasks::Tasks::open(&data_dir()).expect("fresh tasks"));
                st.engine = engine;
                st.history = history::History::new(&data_dir(), key);
                st.chats.clear();
                st.cur = None;
                st.gate = ConsentGate::default();
                st.account_gate = accounts::ConsentGate::default();
                st.smarthome = None;
                st.sh_devices.clear();
                st.sh_pending = None;
                st.ev_pending = None;
                st.events = ara_events::EventStore::open(data_dir().join("event_rules"))
                    .expect("fresh event store");
                st.engine.set_strict_offline(true);
            });
            write_setting("strict_offline", json!(true))?;
            Ok(())
        })();
        app.set_strict_offline(true);
        app.set_settings_status(
            match result {
                Ok(()) => i18n::tr("wipe_done_restart"),
                Err(e) => friendly_error(&e),
            }
            .into(),
        );
        app.set_privacy_log(privacy_text().into());
        app.set_security_report("".into());
        refresh(&app, None);
    });

    let w = app.as_weak();
    app.on_theme_changed(move |i| {
        let dark = i == 1;
        if let Err(e) = write_setting("theme", json!(if dark { "dark" } else { "light" })) {
            if let Some(app) = w.upgrade() {
                app.set_settings_status(friendly_error(&e).into());
            }
            return;
        }
        if let Some(app) = w.upgrade() {
            app.global::<C>().set_dark(dark);
        }
    });

    let w = app.as_weak();
    app.on_lang_changed(move |i| {
        if i as usize > i18n::LANGS.len() {
            return;
        }
        let pref = if i <= 0 {
            "system".to_string()
        } else {
            i18n::LANGS[(i - 1) as usize].0.to_string()
        };
        if let Err(e) = write_setting("lang", json!(pref)) {
            if let Some(app) = w.upgrade() {
                app.set_settings_status(friendly_error(&e).into());
            }
            return;
        }
        if let Some(app) = w.upgrade() {
            apply_language(&app, &pref, with(|st| st.engine.cloud_is_local()));
            refresh_skills(&app);
            refresh(&app, None);
        }
    });

    let w = app.as_weak();
    app.on_send(move |t| {
        if let Some(app) = w.upgrade() {
            start_send(&app, t.to_string());
        }
    });
    let w = app.as_weak();
    app.on_retry(move || {
        let Some(app) = w.upgrade() else { return };
        if with(|st| st.busy) {
            return;
        }
        // The last thing the user asked, with its answer dropped so the new one
        // replaces it instead of piling up.
        let last_user = with(|st| {
            st.cur
                .and_then(|i| st.chats.get(i))
                .and_then(|c| c.msgs.iter().rev().find(|m| m.role == "user"))
                .map(|m| m.content.clone())
        });
        if std::env::var_os("ARA_DEBUG_RETRY").is_some() {
            eprintln!("retry: last_user={:?}", last_user);
        }
        let Some(text) = last_user else {
            app.set_status(i18n::tr("d_retry_nothing").into());
            return;
        };
        with(|st| {
            if let Some(c) = st.cur.and_then(|i| st.chats.get_mut(i)) {
                while c.msgs.last().is_some_and(|m| m.role != "user") {
                    c.msgs.pop();
                }
                c.msgs.pop();
                save(st);
            }
        });
        start_send(&app, text);
    });
    let w = app.as_weak();
    app.on_read_aloud(move || {
        let Some(app) = w.upgrade() else { return };
        // Read the newest reply aloud. The text is cleaned first (no code, no
        // markdown, no URLs), and nothing is sent anywhere: the speech engine is
        // the one installed on this machine.
        let last_reply = with(|st| reply_to_read(st));
        let Some(text) = last_reply else {
            app.set_status(i18n::tr("d_voice_nothing").into());
            app.set_failed_status(false);
            return;
        };
        match ara_voice::speak(&text) {
            Ok(()) => {
                app.set_status(i18n::tr("d_voice_reading").into());
                app.set_failed_status(false);
            }
            Err(_) => {
                app.set_status(i18n::tr("d_voice_unsupported").into());
                app.set_failed_status(false);
            }
        }
    });
    let w = app.as_weak();
    app.on_stop_reading(move || {
        let Some(app) = w.upgrade() else { return };
        let _ = ara_voice::stop();
        app.set_status(SharedString::from(""));
        app.set_failed_status(false);
    });
    let w = app.as_weak();
    app.on_voice_install(move |id| {
        let Some(app) = w.upgrade() else { return };
        let Some(pack) = ara_voice::packs::pack(&id) else { return };
        // Nothing is downloaded before this point: the button is the only way
        // here, and the size was shown next to it first. The download runs on a
        // worker thread so the window keeps painting; the status line shows the
        // percentage while it runs.
        app.set_voice_pack_status(SharedString::from("0%"));
        let weak = app.as_weak();
        std::thread::spawn(move || {
            let store = voice_store();
            let policy = ara_model_manager::StoragePolicy::default();
            let cancel = ara_core_api::CancellationToken::new();
            let mut last_pct = -1i64;
            let result = ara_voice::packs::install(pack, &store, &policy, &cancel, &mut |done, total| {
                if total == 0 {
                    return;
                }
                let pct = (done.saturating_mul(100) / total) as i64;
                if pct == last_pct {
                    return;
                }
                last_pct = pct;
                let text = format!("{pct}%");
                let weak = weak.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(app) = weak.upgrade() {
                        app.set_voice_pack_status(SharedString::from(text.as_str()));
                    }
                });
            });
            let ok = result.is_ok();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(app) = weak.upgrade() {
                    let text = i18n::tr(if ok { "d_voice_installed" } else { "d_voice_failed" });
                    app.set_voice_pack_status(SharedString::from(text));
                    refresh_voice_packs(&app);
                }
            });
        });
    });
    let w = app.as_weak();
    app.on_voice_tap(move || {
        let Some(app) = w.upgrade() else { return };
        let state = if app.get_voice_is_recording() {
            voice_input::State::Recording
        } else {
            voice_input::State::Idle
        };
        let (next, action) =
            voice_input::on_tap(state, voice_input_ready(), voice_pack_installed());
        app.set_voice_is_recording(next == voice_input::State::Recording);
        match action {
            voice_input::Action::Unavailable(missing) => {
                let key = match missing {
                    voice_input::Missing::Engine => "d_voice_input_missing",
                    voice_input::Missing::Pack => "d_voice_pack_missing",
                };
                app.set_status(i18n::tr(key).into());
                app.set_failed_status(false);
            }
            voice_input::Action::StartRecording => start_recording(&app),
            voice_input::Action::StopAndTranscribe => stop_and_transcribe(&app),
        }
    });

    let w = app.as_weak();
    app.on_message_action(move |index, kind| {
        if with(|st| st.busy) {
            return;
        }
        let kind = match kind {
            0 => chat_actions::Kind::EditAndResend,
            1 => chat_actions::Kind::Delete,
            3 => chat_actions::Kind::Copy,
            _ => chat_actions::Kind::Regenerate,
        };
        let index = index.max(0) as usize;
        let lines: Vec<chat_actions::Line> = with(|st| {
            st.cur
                .and_then(|i| st.chats.get(i))
                .map(|c| {
                    c.msgs
                        .iter()
                        .map(|m| chat_actions::Line {
                            mine: m.role == "user",
                            text: m.content.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default()
        });
        match chat_actions::plan(&lines, index, kind) {
            chat_actions::Plan::Nothing => {}
            chat_actions::Plan::Copy { text } => {
                if let Some(app) = w.upgrade() {
                    match ara_clipboard::copy_text(&text) {
                        Ok(()) => {
                            app.set_status(i18n::tr("d_msg_copied").into());
                            app.set_failed_status(false);
                        }
                        Err(e) => {
                            app.set_status(SharedString::from(e));
                            app.set_failed_status(true);
                        }
                    }
                }
            }
            chat_actions::Plan::Delete { index } => {
                let removed = with(|st| {
                    let hit = st
                        .cur
                        .and_then(|i| st.chats.get_mut(i))
                        .filter(|c| index < c.msgs.len())
                        .map(|c| {
                            c.msgs.remove(index);
                        });
                    if hit.is_some() {
                        save(st);
                    }
                    hit.is_some()
                });
                if removed {
                    if let Some(app) = w.upgrade() {
                        refresh(&app, None);
                    }
                }
            }
            chat_actions::Plan::PutInInput { text, cut_from } => {
                with(|st| {
                    let cut = st
                        .cur
                        .and_then(|i| st.chats.get_mut(i))
                        .filter(|c| cut_from <= c.msgs.len())
                        .map(|c| c.msgs.truncate(cut_from));
                    if cut.is_some() {
                        save(st);
                    }
                });
                if let Some(app) = w.upgrade() {
                    app.set_input_text(SharedString::from(text));
                    refresh(&app, None);
                }
            }
            chat_actions::Plan::Resend { text, cut_from } => {
                with(|st| {
                    let cut = st
                        .cur
                        .and_then(|i| st.chats.get_mut(i))
                        .filter(|c| cut_from <= c.msgs.len())
                        .map(|c| c.msgs.truncate(cut_from));
                    if cut.is_some() {
                        save(st);
                    }
                });
                if let Some(app) = w.upgrade() {
                    refresh(&app, None);
                    start_send(&app, text);
                }
            }
        }
    });
    let w = app.as_weak();
    app.on_terminal_run(move || {
        let Some(app) = w.upgrade() else { return };
        let line = app.get_terminal_line().to_string();
        if line.trim().is_empty() {
            return;
        }
        if terminal_write::is_write_command(&line) {
            // Nothing changes on this path: the plan is shown first, and only
            // the confirm button runs it.
            match terminal_write::plan(&line, &terminal_root()) {
                Ok(plan) => {
                    let shown = plan.describe();
                    if let Ok(mut slot) = PENDING_WRITE.lock() {
                        *slot = Some(plan);
                    }
                    app.set_terminal_pending(SharedString::from(shown));
                    app.set_terminal_needs_ok(true);
                }
                Err(e) => app.set_terminal_output(SharedString::from(format!("{e}"))),
            }
            app.set_terminal_line(SharedString::from(""));
            return;
        }
        let out = run_terminal_line(&line);
        app.set_terminal_output(SharedString::from(out));
        app.set_terminal_line(SharedString::from(""));
    });
    let w = app.as_weak();
    app.on_terminal_confirm(move || {
        let Some(app) = w.upgrade() else { return };
        let plan = PENDING_WRITE.lock().ok().and_then(|mut slot| slot.take());
        let Some(plan) = plan else {
            app.set_terminal_needs_ok(false);
            return;
        };
        let out = match terminal_write::execute(&plan) {
            Ok(done) => done,
            Err(e) => format!("{e}"),
        };
        app.set_terminal_output(SharedString::from(out));
        app.set_terminal_needs_ok(false);
        app.set_terminal_pending(SharedString::from(""));
    });
    let w = app.as_weak();
    app.on_terminal_cancel(move || {
        let Some(app) = w.upgrade() else { return };
        if let Ok(mut slot) = PENDING_WRITE.lock() {
            *slot = None;
        }
        app.set_terminal_needs_ok(false);
        app.set_terminal_pending(SharedString::from(""));
        app.set_terminal_output(SharedString::from(i18n::tr("cancel").to_string()));
    });
    let w = app.as_weak();
    app.on_new_chat(move || {
        if with(|st| st.busy) {
            return;
        }
        with(|st| {
            st.gate.abandon();
            st.cur = None;
        });
        if let Some(app) = w.upgrade() {
            refresh(&app, None);
        }
    });
    let w = app.as_weak();
    app.on_select_chat(move |i| {
        if with(|st| st.busy || i < 0 || i as usize >= st.visible.len()) {
            return;
        }
        with(|st| st.cur = st.visible.get(i as usize).copied());
        if let Some(app) = w.upgrade() {
            refresh(&app, None);
        }
    });
    let w = app.as_weak();
    app.on_pin_chat(move |i| {
        if i < 0 {
            return;
        }
        with(|st| {
            if let Some(&ci) = st.visible.get(i as usize) {
                st.chats[ci].pinned = !st.chats[ci].pinned;
                save(st);
            }
        });
        if let Some(app) = w.upgrade() {
            refresh(&app, None);
        }
    });
    let w = app.as_weak();
    app.on_chat_filter_changed(move |_| {
        if let Some(app) = w.upgrade() {
            refresh(&app, None);
        }
    });
    let w = app.as_weak();
    app.on_archive_chat(move || {
        let Some(app) = w.upgrade() else { return };
        if with(|st| st.busy) {
            return;
        }
        with(|st| {
            if let Some(c) = st.cur.and_then(|i| st.chats.get_mut(i)) {
                c.archived = !c.archived;
                save(st);
            }
        });
        refresh(&app, None);
    });
    let w = app.as_weak();
    app.on_show_archived_chats_changed(move |_| {
        if let Some(app) = w.upgrade() {
            refresh(&app, None);
        }
    });
    let w = app.as_weak();
    app.on_delete_chat(move || {
        if with(|st| st.busy) {
            return;
        }
        with(|st| {
            if let Some(i) = st.cur {
                st.chats.remove(i);
                st.cur = if st.chats.is_empty() { None } else { Some(0) };
                save(st);
            }
        });
        if let Some(app) = w.upgrade() {
            refresh(&app, None);
        }
    });
    let w = app.as_weak();
    app.on_model_changed(move |i| {
        if with(|st| st.busy) {
            return;
        }
        with(|st| st.gate.abandon());
        if let Some(app) = w.upgrade() {
            refresh(&app, Some(i.max(0) as usize));
        }
    });
    let w = app.as_weak();
    app.on_consent_answer(move |yes| {
        let Some(app) = w.upgrade() else { return };
        app.set_show_consent(false);
        // Accepting sends the held text; cancelling sends nothing.
        let held = with(|st| st.gate.answer(yes));
        if let Some(t) = held {
            start_send(&app, t);
        }
    });
    let w = app.as_weak();
    app.on_download(move || {
        let Some(app) = w.upgrade() else { return };
        let Some(model) = selected_model(&app) else {
            return;
        };
        let engine = with(|st| {
            st.busy = true;
            st.status = i18n::tr("d_dl_start");
            st.status_failed = false;
            st.engine.clone()
        });
        refresh(&app, None);
        std::thread::spawn(move || {
            let id = model.id.clone();
            let res = engine.download(&id, &mut |pct| {
                ui(move |app| {
                    with(|st| st.status = format!("{}{pct}%", i18n::tr("d_dl_progress")));
                    refresh(&app, None);
                });
            });
            ui(move |app| {
                with(|st| {
                    st.busy = false;
                    match res {
                        Ok(()) => {
                            st.status = i18n::tr("d_dl_done");
                            st.status_failed = false;
                        }
                        Err(e) => {
                            st.status = format!("{}{}", i18n::tr("d_dl_fail"), friendly_error(&e));
                            st.status_failed = true;
                        }
                    }
                });
                refresh(&app, None);
            });
        });
    });
    app.run()
        .map_err(|e| ara_core_api::AraError::Internal(e.to_string()))
}

fn main() {
    if let Err(e) = run() {
        eprintln!("ARA: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn chat_groups_by_age_and_pin() {
        use super::chat_group;
        let now = 1_000_000;
        assert_eq!(chat_group(true, 0, now), 0);
        assert_eq!(chat_group(false, now - 100, now), 1);
        assert_eq!(chat_group(false, now - 86_400, now), 2);
        assert_eq!(chat_group(false, now - 200_000, now), 3);
        assert_eq!(chat_group(false, now - 700_000, now), 4);
        assert_eq!(chat_group(false, 0, now), 4);
    }

    #[test]
    fn old_chat_files_load_without_new_fields() {
        let c = super::load_chats(r#"[{"title":"a","archived":false,"messages":[]}]"#);
        assert!(!c[0].pinned);
        assert_eq!(c[0].updated, 0);
    }

    use super::*;

    fn msg(role: &str, content: &str, failed: bool) -> Msg {
        Msg { role: role.into(), content: content.into(), failed }
    }

    #[test]
    fn reads_the_newest_reply() {
        let msgs = vec![
            msg("user", "first question", false),
            msg("assistant", "first answer", false),
            msg("user", "second question", false),
            msg("assistant", "second answer", false),
        ];
        assert_eq!(pick_reply(&msgs).as_deref(), Some("second answer"));
    }

    #[test]
    fn skips_a_failed_turn() {
        let msgs = vec![
            msg("user", "question", false),
            msg("assistant", "real answer", false),
            msg("user", "another", false),
            msg("assistant", "Something went wrong", true),
        ];
        assert_eq!(pick_reply(&msgs).as_deref(), Some("real answer"));
    }

    #[test]
    fn nothing_to_read_before_a_reply() {
        assert_eq!(pick_reply(&[msg("user", "only a question", false)]), None);
        assert_eq!(pick_reply(&[]), None);
    }
}
