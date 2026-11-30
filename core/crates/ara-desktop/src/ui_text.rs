//! Fills the UI's text and direction from the language files (shared by the app and the screenshot example).

use crate::{i18n, App, Tr};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

/// Switches the UI language: text, direction and the language list.
pub fn apply_language(app: &App, pref: &str, local_server: bool) {
    let tag = if pref == "system" {
        i18n::system_tag()
    } else {
        i18n::pick(pref)
    };
    i18n::set_current(&tag);
    use i18n::tr;
    let t = app.global::<Tr>();
    t.set_rtl(i18n::is_rtl(&tag));
    t.set_window_title(if tag == "ar" { "ARA آرا" } else { "ARA" }.into());
    t.set_new_chat(tr("new_chat").into());
    t.set_send(tr("send").into());
    t.set_delete_chat(tr("delete").into());
    t.set_download_model(tr("download").into());
    t.set_hint(tr("message_hint").into());
    t.set_empty(tr("d_empty").into());
    t.set_online_banner(
        tr(if local_server {
            "d_online_banner_local"
        } else {
            "d_online_banner"
        })
        .into(),
    );
    t.set_encrypted(tr("d_encrypted").into());
    t.set_consent_title(tr("online_consent_title").into());
    t.set_consent_body(
        tr(if local_server {
            "d_consent_body_local"
        } else {
            "d_consent_body"
        })
        .into(),
    );
    t.set_consent_accept(tr("online_consent_accept").into());
    t.set_consent_cancel(tr("online_consent_cancel").into());
    t.set_language_title(tr("language_title").into());
    let mut names = vec![SharedString::from(tr("language_system"))];
    names.extend(i18n::LANGS.iter().map(|(_, n, _)| SharedString::from(*n)));
    app.set_lang_names(ModelRc::new(VecModel::from(names)));
    let idx = if pref == "system" {
        0
    } else {
        1 + i18n::LANGS
            .iter()
            .position(|(t, _, _)| *t == tag)
            .unwrap_or(1)
    };
    app.set_lang_index(idx as i32);
}
