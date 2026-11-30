//! Renders the real UI to PNG files with the software renderer (no window),
//! for visual checks: `cargo run -p ara-desktop --example shot --no-default-features -- /tmp/out`
#[path = "../src/md.rs"]
#[allow(dead_code)]
mod md;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ModelRc, Rgb8Pixel, VecModel};
use std::rc::Rc;

slint::include_modules!();

#[path = "../src/i18n.rs"]
mod i18n;
#[path = "../src/i18n_desktop.rs"]
#[allow(dead_code)]
mod i18n_desktop;
#[path = "../src/locale_files.rs"]
mod locale_files;
#[path = "../src/ui_text.rs"]
mod ui_text;

struct P(Rc<MinimalSoftwareWindow>);
impl Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

const W: u32 = 1100;
const H: u32 = 700;

fn snap(win: &MinimalSoftwareWindow, path: &str) {
    let mut buf = vec![Rgb8Pixel::default(); (W * H) as usize];
    win.request_redraw();
    win.draw_if_needed(|r| {
        r.render(&mut buf, W as usize);
    });
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(f, W, H);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let raw: Vec<u8> = buf.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
    enc.write_header().unwrap().write_image_data(&raw).unwrap();
}

fn msgs(v: &[(&str, bool, bool)]) -> ModelRc<MsgItem> {
    ModelRc::new(VecModel::from(
        v.iter()
            .map(|(t, m, f)| {
                let (text, mono) = md::render(t);
                MsgItem {
                    text: text.as_str().into(),
                    mine: *m,
                    failed: *f,
                    mono,
                }
            })
            .collect::<Vec<_>>(),
    ))
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "/tmp".into());
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(win.clone()))).unwrap();
    let app = App::new().unwrap();
    ui_text::apply_language(&app, "ar", false);
    app.show().unwrap();
    win.set_size(slint::PhysicalSize::new(W, H));
    app.set_chats(ModelRc::new(VecModel::from(vec![
        ChatItem {
            title: "ما هي عاصمة مصر؟".into(),
            selected: true,
            group: 1,
            first: true,
            pinned: false,
        },
        ChatItem {
            title: "اقتراح اسم للمشروع".into(),
            selected: false,
            group: 1,
            first: false,
            pinned: false,
        },
        ChatItem {
            title: "Explain Rust lifetimes".into(),
            selected: false,
            group: 1,
            first: false,
            pinned: false,
        },
    ])));
    app.set_model_names(ModelRc::new(VecModel::from(vec![
        "IBM Granite 3.3 2B".into(),
        "ARA Cloud (أونلاين)".into(),
    ])));
    app.set_model_installed(true);

    // 1. populated chat
    app.set_messages(msgs(&[
        ("ما هي عاصمة مصر؟", true, false),
        ("عاصمة مصر هي القاهرة، وهي أكبر مدينة في العالم العربي. Cairo is also the largest city in Africa by metro population.", false, false),
        ("اشرح لي ownership في Rust ببساطة", true, false),
    ]));
    snap(&win, &format!("{out}/1-populated.png"));

    // 2. loading (empty assistant bubble, busy), with download status
    app.set_messages(msgs(&[
        ("اشرح لي ownership في Rust ببساطة", true, false),
        ("", false, false),
    ]));
    app.set_busy(true);
    snap(&win, &format!("{out}/2-loading.png"));

    // 3. error bubble + failed status
    app.set_busy(false);
    app.set_messages(msgs(&[
        ("مرحبا", true, false),
        (
            "استخدمت إجابات اليوم عبر الإنترنت. جرّب غدًا أو استخدم نموذجًا على جهازك.",
            false,
            true,
        ),
    ]));
    app.set_status("فشل التنزيل: لا يوجد اتصال بالإنترنت".into());
    app.set_failed_status(true);
    snap(&win, &format!("{out}/3-error.png"));

    // 4. not installed model + cloud warning + consent dialog
    app.set_failed_status(false);
    app.set_status("تنزيل... 42%".into());
    app.set_model_installed(false);
    snap(&win, &format!("{out}/4-download.png"));
    app.set_model_installed(true);
    app.set_model_index(1);
    app.set_model_cloud(true);
    app.set_status("".into());
    app.set_show_consent(true);
    snap(&win, &format!("{out}/5-consent.png"));

    // 6. empty state
    app.set_show_consent(false);
    app.set_model_index(0);
    app.set_model_cloud(false);
    app.set_messages(msgs(&[]));
    snap(&win, &format!("{out}/6-empty.png"));

    // 7. other languages: main screen with the consent dialog open.
    app.set_messages(msgs(&[]));
    app.set_model_index(1);
    app.set_model_cloud(true);
    app.set_show_consent(true);
    for tag in ["en", "fr", "ru", "hi", "ja", "fa", "es"] {
        ui_text::apply_language(&app, tag, false);
        snap(&win, &format!("{out}/lang-{tag}.png"));
    }
    ui_text::apply_language(&app, "en", true);
    snap(&win, &format!("{out}/lang-en-local.png"));
    app.set_show_consent(false);
    for tag in ["en", "ar"] {
        ui_text::apply_language(&app, tag, false);
        app.set_page(2);
        snap(&win, &format!("{out}/settings-{tag}.png"));
        app.set_page(1);
        app.set_security_report("Score: 88 / 100\nChecks run: model file integrity, build/debugger posture\nMedium: Debuggable build\ndebuggable=true\nLimited heuristic, not a security guarantee.".into());
        snap(&win, &format!("{out}/security-{tag}.png"));
    }
    app.set_page(3);
    app.set_tasks(ModelRc::new(VecModel::from(vec![TaskItem {
        id: "fixture".into(),
        title: "Summarize notes [Paused 1/20]".into(),
    }])));
    app.set_task_detail("Fixture: paused task. No model was run.".into());
    snap(&win, &format!("{out}/tasks-ar.png"));
    ui_text::apply_language(&app, "en", false);
    app.set_page(4);
    app.set_skills_text("Local pure tools only: calculator, unit_convert, date_calc, text_stats. Host and service tools are not yet supported.".into());
    snap(&win, &format!("{out}/skills-en.png"));
}
