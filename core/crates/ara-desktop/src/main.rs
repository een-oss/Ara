//! ARA for Windows: native Rust desktop app (Slint UI), same core as the phone.
//!
//! Local models run on this PC and nothing leaves it. "ARA Cloud" is online
//! and only runs after the user accepts the warning in this session.
//! Protection: chat history encrypted at rest (AES-256-GCM, key wrapped by
//! Windows DPAPI), SHA-256 verified model downloads, https-only cloud calls
//! with the core's redaction pass, no listening network port.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod consent;
mod engine;
mod history;
mod i18n;
mod keystore;
mod locale_files;
mod ui_text;
use ui_text::apply_language;

use ara_core_api::AraResult;
use consent::{ConsentGate, Decision};
use engine::{friendly_error, Engine};
use serde_json::{json, Value};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

slint::include_modules!();

#[derive(Clone)]
struct Msg {
    role: String,
    content: String,
    failed: bool,
}

struct Chat {
    title: String,
    msgs: Vec<Msg>,
}

struct State {
    engine: Arc<Engine>,
    history: history::History,
    chats: Vec<Chat>,
    cur: Option<usize>,
    gate: ConsentGate,
    busy: bool,
    status: String,
    status_failed: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    static APP: RefCell<Option<slint::Weak<App>>> = const { RefCell::new(None) };
}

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
            json!({"title": c.title, "messages": c.msgs.iter().filter(|m| !m.failed)
                .map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>()})
        })
        .collect();
    if let Err(e) = st.history.save(&Value::Array(v).to_string()) {
        eprintln!("could not save chats: {e}");
    }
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

fn write_lang_pref(pref: &str) {
    let d = data_dir();
    let _ = std::fs::create_dir_all(&d);
    let _ = std::fs::write(d.join("settings.json"), json!({"lang": pref}).to_string());
}

fn refresh(app: &App, model_index: Option<usize>) {
    with(|st| {
        let chats: Vec<ChatItem> = st
            .chats
            .iter()
            .enumerate()
            .map(|(i, c)| ChatItem {
                title: if c.title.is_empty() {
                    i18n::tr("d_chat_default").into()
                } else {
                    c.title.as_str().into()
                },
                selected: st.cur == Some(i),
            })
            .collect();
        let msgs: Vec<MsgItem> = st
            .cur
            .and_then(|i| st.chats.get(i))
            .map(|c| {
                c.msgs
                    .iter()
                    .map(|m| MsgItem {
                        text: m.content.as_str().into(),
                        mine: m.role == "user",
                        failed: m.failed,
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
}

/// Run `f` on the UI thread.
fn ui(f: impl FnOnce(&App) + Send + 'static) {
    let weak = APP.with(|a| a.borrow().clone());
    if let Some(w) = weak {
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
    let text = match with(|st| st.gate.request(text, model.cloud)) {
        Decision::Send(t) => t,
        Decision::AskConsent => {
            // Held in the gate, not sent. Nothing leaves the PC before the answer.
            app.set_show_consent(true);
            return;
        }
    };
    let (engine, history_msgs) = with(|st| {
        if st.cur.is_none() {
            st.chats.insert(
                0,
                Chat {
                    title: String::new(),
                    msgs: vec![],
                },
            );
            st.cur = Some(0);
        }
        let i = st.cur.unwrap();
        let c = &mut st.chats[i];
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

fn run() -> AraResult<()> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    let key = keystore::load_or_create(&dir)?;
    let engine = Arc::new(Engine::open(&dir)?);
    let history = history::History::new(&dir, key);
    let chats = load_chats(&history.load());
    let cur = if chats.is_empty() { None } else { Some(0) };
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            engine,
            history,
            chats,
            cur,
            gate: ConsentGate::default(),
            busy: false,
            status: String::new(),
            status_failed: false,
        })
    });
    let app = App::new().map_err(|e| ara_core_api::AraError::Internal(e.to_string()))?;
    APP.with(|a| *a.borrow_mut() = Some(app.as_weak()));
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
    refresh(&app, Some(first));

    let w = app.as_weak();
    app.on_lang_changed(move |i| {
        let pref = if i <= 0 {
            "system".to_string()
        } else {
            i18n::LANGS[(i - 1) as usize].0.to_string()
        };
        write_lang_pref(&pref);
        if let Some(app) = w.upgrade() {
            apply_language(&app, &pref, with(|st| st.engine.cloud_is_local()));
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
    app.on_new_chat(move || {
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
        with(|st| st.cur = Some(i as usize));
        if let Some(app) = w.upgrade() {
            refresh(&app, None);
        }
    });
    let w = app.as_weak();
    app.on_delete_chat(move || {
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
