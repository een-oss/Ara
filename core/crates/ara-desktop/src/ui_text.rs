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
    t.set_voice_title(tr("d_voice_title").into());
    t.set_voice_note(tr("d_voice_note").into());
    t.set_voice_read(tr("d_voice_read").into());
    t.set_voice_speak(tr("d_voice_speak").into());
    t.set_voice_recording(tr("d_voice_recording").into());
    t.set_msg_edit(tr("d_msg_edit").into());
    t.set_msg_regenerate(tr("d_msg_regenerate").into());
    t.set_msg_retry(tr("retry").into());
    t.set_msg_archive(tr("d_msg_archive").into());
    t.set_msg_unarchive(tr("d_msg_unarchive").into());
    t.set_show_archived(tr("d_show_archived").into());
    t.set_chat_search(tr("d_chat_search").into());
    t.set_buy_title(tr("d_buy_title").into());
    t.set_device_id_label(tr("d_device_id").into());
    t.set_copy_id(tr("d_copy_id").into());
    t.set_method(tr("d_method").into());
    t.set_m_other(tr("d_m_other").into());
    t.set_sent_from(tr("d_sent_from").into());
    t.set_contact_opt(tr("d_contact_opt").into());
    t.set_note_opt(tr("d_note_opt").into());
    t.set_submit_order(tr("d_submit_order").into());
    t.set_order_confirm(tr("d_order_confirm").into());
    t.set_order_send_now(tr("d_order_send_now").into());
    t.set_check_status(tr("d_check_status").into());
    t.set_order_review(tr("d_order_review").into());
    t.set_order_approved(tr("d_order_approved").into());
    t.set_order_rejected(tr("d_order_rejected").into());
    t.set_order_sending(tr("d_order_sending").into());
    t.set_order_err(tr("d_order_err").into());
    t.set_about_title(tr("d_about_title").into());
    t.set_about_tagline(tr("d_about_tagline").into());
    t.set_about_version(tr("d_about_version").replace("{v}", env!("CARGO_PKG_VERSION")).into());
    t.set_about_privacy(tr("d_about_privacy").into());
    t.set_about_ceos(tr("d_about_ceos").into());
    t.set_about_ceo1(tr("d_about_ceo1").into());
    t.set_about_ceo2(tr("d_about_ceo2").into());
    t.set_about_licenses(tr("d_about_licenses").into());
    t.set_clip_chip(tr("d_clip_chip").into());
    t.set_currency_label(tr("d_currency_label").into());
    t.set_currency_auto(tr("d_currency_auto").into());
    t.set_theme_title(tr("d_theme_title").into());
    t.set_theme_light(tr("d_theme_light").into());
    t.set_theme_dark(tr("d_theme_dark").into());
    t.set_grp_pinned(tr("d_grp_pinned").into());
    t.set_grp_today(tr("d_grp_today").into());
    t.set_grp_yesterday(tr("d_grp_yesterday").into());
    t.set_grp_week(tr("d_grp_week").into());
    t.set_grp_earlier(tr("d_grp_earlier").into());
    t.set_tools_title(tr("d_tools_title").into());
    t.set_tool_calc(tr("d_tool_calc").into());
    t.set_tool_units(tr("d_tool_units").into());
    t.set_tool_date(tr("d_tool_date").into());
    t.set_tool_text(tr("d_tool_text").into());
    t.set_tool_expr(tr("d_tool_expr").into());
    t.set_tool_value(tr("d_tool_value").into());
    t.set_tool_date_field(tr("d_tool_date_field").into());
    t.set_tool_text_field(tr("d_tool_text_field").into());
    t.set_tool_from_unit(tr("d_tool_from_unit").into());
    t.set_tool_to_unit(tr("d_tool_to_unit").into());
    t.set_tool_date_hint(tr("d_tool_date_hint").into());
    t.set_tool_run(tr("d_tool_run").into());

    t.set_msg_delete(tr("delete").into());
    t.set_msg_copy(tr("copy").into());
    t.set_term_title(tr("d_term_title").into());
    t.set_term_note(tr("d_term_note").into());
    t.set_term_run(tr("d_term_run").into());
    t.set_term_hint(tr("d_term_hint").into());
    t.set_term_confirm_title(tr("d_term_confirm_title").into());
    t.set_term_no_undo(tr("d_term_no_undo").into());
    t.set_voice_packs(tr("d_voice_packs").into());
    t.set_voice_packs_note(tr("d_voice_packs_note").into());
    t.set_voice_install(tr("d_voice_install").into());
    t.set_voice_installed(tr("d_voice_installed").into());
    t.set_voice_failed(tr("d_voice_failed").into());
    t.set_voice_stop(tr("d_voice_stop").into());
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
    t.set_tab_chat(tr("tab_chat").into());
    t.set_tab_security(tr("tab_security").into());
    t.set_tab_settings(tr("tab_settings").into());
    t.set_security_title(tr("security_title").into());
    t.set_security_note(tr("d_security_note").into());
    t.set_run_scan(tr("run_scan").into());
    t.set_strict_title(tr("strict_offline_title").into());
    t.set_strict_note(tr("d_strict_note").into());
    t.set_backup_title(tr("backup_passphrase_title").into());
    t.set_backup_note(tr("d_backup_note").into());
    t.set_backup_path(tr("d_backup_path").into());
    t.set_export_data(tr("export_data").into());
    t.set_import_data(tr("import_data").into());
    t.set_delete_data(tr("d_delete_scope").into());
    t.set_wipe_title(tr("d_delete_scope").into());
    t.set_wipe_body(tr("d_wipe_body").into());
    t.set_wipe_cancel(tr("cancel").into());
    t.set_wipe_accept(tr("d_delete_scope").into());
    t.set_store_title(tr("d_store_title").into());
    t.set_store_note(tr("d_store_note").into());
    t.set_store_refresh(tr("d_store_refresh").into());
    t.set_store_activate(tr("d_store_activate").into());
    t.set_store_code(tr("d_store_code").into());
    t.set_store_addon(tr("d_store_addon").into());
    t.set_store_owned(tr("d_store_owned").into());
    t.set_store_empty(tr("d_store_empty").into());
    t.set_hub_title(tr("d_hub_title").into());
    t.set_hub_note(tr("d_hub_note").into());
    t.set_hub_name(tr("d_hub_name").into());
    t.set_hub_url(tr("d_hub_url").into());
    t.set_hub_model(tr("d_hub_model").into());
    t.set_hub_key(tr("d_hub_key").into());
    t.set_hub_add(tr("d_hub_add").into());
    t.set_hub_allow(tr("d_hub_allow").into());
    t.set_hub_remove(tr("d_hub_remove").into());
    t.set_acc_title(tr("d_acc_title").into());
    t.set_acc_note(tr("d_acc_note").into());
    t.set_acc_github_token(tr("d_acc_github_token").into());
    t.set_acc_telegram_token(tr("d_acc_telegram_token").into());
    t.set_acc_chat_id(tr("d_acc_chat_id").into());
    t.set_acc_connect(tr("d_acc_connect").into());
    t.set_acc_disconnect(tr("d_acc_disconnect").into());
    t.set_acc_allow(tr("d_acc_allow").into());
    t.set_acc_cancel(tr("d_acc_cancel").into());
    t.set_sh_title(tr("d_sh_title").into());
    t.set_sh_note(tr("d_sh_note").into());
    t.set_sh_url(tr("d_sh_url").into());
    t.set_sh_token(tr("d_sh_token").into());
    t.set_sh_http(tr("d_sh_http").into());
    t.set_sh_connect(tr("d_sh_connect").into());
    t.set_sh_disconnect(tr("d_sh_disconnect").into());
    t.set_sh_refresh(tr("d_sh_refresh").into());
    t.set_sh_turn_on(tr("d_sh_turn_on").into());
    t.set_sh_turn_off(tr("d_sh_turn_off").into());
    t.set_sh_confirm_yes(tr("d_sh_confirm").into());
    t.set_sh_cancel(tr("cancel").into());
    t.set_ev_title(tr("d_ev_title").into());
    t.set_ev_note(tr("d_ev_note").into());
    t.set_ev_on(tr("d_ev_enabled").into());
    t.set_privacy_title(tr("privacy_log_title").into());
    t.set_privacy_note(tr("d_privacy_note").into());
    t.set_restore_confirm(tr("d_restore_confirm").into());
    t.set_max_steps(tr("mission_max_steps").into());
    t.set_max_minutes(tr("d_max_minutes").into());
    t.set_delay_minutes(tr("d_delay_minutes").into());
    t.set_daily_repeat(tr("mission_schedule_repeat_daily").into());
    t.set_tab_tasks(tr("tab_missions").into());
    t.set_tab_skills(tr("skills_title").into());
    t.set_tasks_note(tr("d_tasks_note").into());
    t.set_goal_hint(tr("mission_goal_hint").into());
    t.set_create_task(tr("d_create_task").into());
    t.set_pause_task(tr("d_pause").into());
    t.set_resume_task(tr("d_resume").into());
    t.set_cancel_task(tr("cancel").into());
    app.set_scheduled_title(tr("d_scheduled_title").into());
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
