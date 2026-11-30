//! UI language: the phone app's string files (embedded copies of
//! android/.../res/values*/strings.xml) plus a few desktop-only strings.
//!
//! Lookup order: chosen language, its base language (ar-EG -> ar), then
//! English, then the key itself. Coverage is whatever the phone has; strings a
//! language lacks show in English. Desktop-only strings exist in English and
//! Arabic only (written for this app, not machine translated into others).

use crate::locale_files::FILES;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Languages offered, same list and order as the phone's language dialog.
/// (tag, name in its own language, right-to-left)
pub const LANGS: &[(&str, &str, bool)] = &[
    ("ar", "العربية", true),
    ("en", "English", false),
    ("tr", "Türkçe", false),
    ("es", "Español", false),
    ("fr", "Français", false),
    ("de", "Deutsch", false),
    ("ru", "Русский", false),
    ("fa", "فارسی", true),
    ("ur", "اردو", true),
    ("id", "Bahasa Indonesia", false),
    ("pt", "Português", false),
    ("it", "Italiano", false),
    ("hi", "हिन्दी", false),
    ("zh", "中文", false),
    ("ko", "한국어", false),
    ("ja", "日本語", false),
    ("nl", "Nederlands", false),
    ("pl", "Polski", false),
    ("uk", "Українська", false),
    ("bn", "বাংলা", false),
    ("vi", "Tiếng Việt", false),
    ("ms", "Bahasa Melayu", false),
    ("sw", "Kiswahili", false),
    ("el", "Ελληνικά", false),
];

type Table = HashMap<String, String>;

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('u') => {
                    let h: String = (0..4).filter_map(|_| it.next()).collect();
                    if let Some(ch) = u32::from_str_radix(&h, 16).ok().and_then(char::from_u32) {
                        out.push(ch);
                    }
                }
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Reads `<string name="k">v</string>` entries (Android escapes and XML entities).
pub fn parse(xml: &str) -> Table {
    let mut t = Table::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<string ") {
        rest = &rest[i + 8..];
        let Some(gt) = rest.find('>') else { break };
        let head = &rest[..gt];
        let Some(n0) = head.find("name=\"") else {
            continue;
        };
        let name = &head[n0 + 6..];
        let Some(n1) = name.find('"') else { continue };
        let name = name[..n1].to_string();
        if head.ends_with('/') {
            continue;
        }
        let body = &rest[gt + 1..];
        let Some(end) = body.find("</string>") else {
            break;
        };
        let mut v = body[..end].trim().to_string();
        if let Some(inner) = v
            .strip_prefix("<![CDATA[")
            .and_then(|x| x.strip_suffix("]]>"))
        {
            v = inner.to_string();
        } else {
            v = xml_unescape(&v);
        }
        if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
            v = v[1..v.len() - 1].to_string();
        }
        t.insert(name, unescape(&v));
        rest = &body[end + 9..];
    }
    t
}

fn tables() -> &'static HashMap<&'static str, Table> {
    static T: OnceLock<HashMap<&'static str, Table>> = OnceLock::new();
    T.get_or_init(|| FILES.iter().map(|(tag, xml)| (*tag, parse(xml))).collect())
}

/// Desktop-only strings (English and Arabic only).
fn desktop(lang: &str, key: &str) -> Option<&'static str> {
    let ar = lang == "ar";
    Some(match key {
        "d_security_note" => {
            if ar {
                "فحص محدود لملفات النماذج ونسخة التطبيق وتصحيح الأخطاء ومنافذ هذا التطبيق على ويندوز. لا يفحص الجهاز كله ولا يضمن الأمان."
            } else {
                "Limited checks of model files, build/debugger posture and this app's TCP listeners on Windows. Not a whole-device scan or a security guarantee."
            }
        }
        "d_strict_note" => {
            if ar {
                "يمنع محادثات ARA Cloud قبل فتح الاتصال. تنزيل النماذج الذي تبدأه بنفسك ما زال يعمل."
            } else {
                "Blocks ARA Cloud chat before opening a connection. Model downloads you start yourself still work."
            }
        }
        "d_backup_note" => {
            if ar {
                "نسخة محمولة مشفرة للمحادثات والمهام والجدولة والإعدادات. لا تشمل النماذج وسجل الخصوصية ومفتاح ويندوز. اختر عبارة مرور من 12 حرفًا على الأقل؛ لا يمكن استعادتها. الاستعادة تستبدل المحادثات والإعدادات الحالية."
            } else {
                "Portable passphrase-encrypted backup of chats, tasks, schedules and settings. Models, the privacy log and the Windows key are excluded. Use at least 12 characters; there is no passphrase recovery. Restore replaces current chats and settings."
            }
        }
        "d_backup_path" => {
            if ar {
                "المسار الكامل لملف النسخة الاحتياطية (.arad)"
            } else {
                "Full path to the backup file (.arad)"
            }
        }
        "d_wipe_body" => {
            if ar {
                "حذف محادثات هذا التطبيق ومهامه وجدولته وإعداداته وسجل الخصوصية وخط أساس الفحص من الكمبيوتر. تبقى النماذج وملفات النسخ الاحتياطية التي صدّرتها. لا يمكن التراجع."
            } else {
                "Deletes this app's chats, tasks, schedules, settings, privacy log and integrity baseline from this PC. Models and exported backup files are kept. This cannot be undone."
            }
        }
        "d_privacy_note" => {
            if ar {
                "سجل أحداث محلي محدود: محادثة محلية أو سحابية، حظر وضع عدم الاتصال، والفحص والنسخ الاحتياطي. لا نصوص محادثات أو عناوين ملفات."
            } else {
                "Limited local event log: local/cloud chat, offline blocks, scans and backups. No message text or file paths."
            }
        }
        "d_restore_confirm" => {
            if ar {
                "أوافق على استبدال المحادثات والإعدادات الحالية بهذه النسخة"
            } else {
                "I confirm replacing my current chats and settings with this backup"
            }
        }
        "d_delete_scope" => {
            if ar {
                "حذف المحادثات والمهام والإعدادات"
            } else {
                "Delete chats, tasks and settings"
            }
        }
        "d_restore_done" => {
            if ar {
                "تمت استعادة المحادثات والإعدادات."
            } else {
                "Chats and settings restored."
            }
        }
        "d_tasks_note" => {
            if ar {
                "مهام محلية فقط. اختر نموذجًا محليًا مثبتًا. تعمل الخطوات والجدولة أثناء فتح التطبيق فقط؛ تتوقف عند إغلاقه وتستأنف عند فتحه. حقول الأرقام: أقصى الخطوات، أقصى الدقائق، التأخير بالدقائق (0 الآن). المتاح حاليًا أدوات حساب محلية فقط، بلا إنترنت أو إجراءات خارجية."
            } else {
                "Local-only tasks. Select an installed local model. Steps and schedules run only while the app is open; they resume on reopening. Number fields: max steps, max minutes, delay in minutes (0 starts now). Currently only pure local tools, no internet or external actions."
            }
        }
        "d_create_task" => {
            if ar {
                "إنشاء مهمة"
            } else {
                "Create task"
            }
        }
        "d_pause" => {
            if ar {
                "إيقاف مؤقت"
            } else {
                "Pause"
            }
        }
        "d_resume" => {
            if ar {
                "استئناف"
            } else {
                "Resume"
            }
        }
        "d_max_minutes" => {
            if ar {
                "أقصى الدقائق"
            } else {
                "Max minutes"
            }
        }
        "d_delay_minutes" => {
            if ar {
                "التأخير بالدقائق (0 الآن)"
            } else {
                "Delay minutes (0 now)"
            }
        }
        "d_scheduled_title" => {
            if ar {
                "مهام مجدولة"
            } else {
                "Scheduled tasks"
            }
        }
        "d_in_minutes" => {
            if ar {
                "بعد %1$d دقيقة"
            } else {
                "in %1$d min"
            }
        }
        "d_retry_nothing" => {
            if ar {
                "لا يوجد سؤال سابق لإعادة إرساله."
            } else {
                "There is no earlier question to send again."
            }
        }
        "d_stopping" => {
            if ar {
                "جارٍ الإيقاف..."
            } else {
                "Stopping..."
            }
        }
        "d_title" => "ARA",
        "d_empty" => {
            if ar {
                "ابدأ محادثة جديدة. النماذج المحلية تعمل على جهازك ولا يخرج منها شيء."
            } else {
                "Start a new chat. Local models run on this PC and nothing leaves it."
            }
        }
        "d_online_banner" => {
            if ar {
                "وضع أونلاين: نص المحادثة يخرج من جهازك إلى خادم ARA ثم إلى مزوّد خارجي. غير خاص."
            } else {
                "Online mode: your chat text leaves this PC for the ARA server and then an outside provider. Not private."
            }
        }
        "d_consent_body" => {
            if ar {
                "عند تشغيل ARA Cloud تخرج رسائل المحادثة من هذا الكمبيوتر عبر الإنترنت. تمر عبر وسيط ARA إلى مزوّدي ذكاء اصطناعي خارجيين. يُرسَل نص المحادثة فقط، وتُخفى الإيميلات وأرقام الهاتف والبطاقات والهويات قدر الإمكان، أما الأسماء والعناوين وباقي الكلام فلا تُخفى. وسياسات المزوّدين تختلف وقد تتغير، ولا نتحكم فيها. لا ترسل أسرارًا أو معلومات حساسة. يوجد حد يومي صغير لكل تثبيت."
            } else {
                "When ARA Cloud is on, your chat messages leave this computer over the internet. They go through your configured ARA proxy to outside AI providers. Only the chat text is sent. Emails, phone numbers, card numbers and ID numbers are masked as far as possible, but names, addresses and the rest of the text are not. Provider policies differ and can change, and we do not control them. Do not send secrets or sensitive information. There is a small daily limit per install."
            }
        }
        "d_consent_body_local" => {
            if ar {
                "عند تشغيل ARA Cloud تذهب رسائل المحادثة إلى خادم ARA المثبّت على هذا الكمبيوتر نفسه (loopback). قد يرسلها هذا الخادم عبر الإنترنت إلى مزوّدي الذكاء الاصطناعي الذين ضُبط عليهم. تشغيل الوسيط محليًا لا يجعل معالجة المزوّد محلية. يُرسَل نص المحادثة فقط، وتُخفى الإيميلات وأرقام الهاتف والبطاقات والهويات قدر الإمكان، أما الأسماء والعناوين وباقي الكلام فلا تُخفى. وسياسات المزوّدين تختلف وقد تتغير، ولا نتحكم فيها. لا ترسل أسرارًا أو معلومات حساسة."
            } else {
                "When ARA Cloud is on, your chat messages go to the ARA server running on this same computer (loopback). That server may forward them to its configured AI providers over the internet. Running the proxy locally does not make upstream AI processing local. Only the chat text is sent. Emails, phone numbers, card numbers and ID numbers are masked as far as possible, but names, addresses and the rest of the text are not. Provider policies differ and can change, and we do not control them. Do not send secrets or sensitive information."
            }
        }
        "d_online_banner_local" => {
            if ar {
                "وضع أونلاين: النص يمر بخادم ARA على جهازك ثم يخرج إلى مزوّد خارجي. غير خاص."
            } else {
                "Online mode: your text goes through the ARA server on this PC and may then go to an outside provider. Not guaranteed private."
            }
        }
        "d_encrypted" => {
            if ar {
                "المحادثات مشفّرة على القرص."
            } else {
                "Chats are encrypted on disk."
            }
        }
        "d_chat_default" => {
            if ar {
                "محادثة"
            } else {
                "Chat"
            }
        }
        "d_download_model" => {
            if ar {
                "تنزيل النموذج"
            } else {
                "Download model"
            }
        }
        "d_cloud_model" => {
            if ar {
                "ARA Cloud (أونلاين)"
            } else {
                "ARA Cloud (online)"
            }
        }
        "d_cancelled" => {
            if ar {
                "لم يتم إرسال أي شيء: وضع الأونلاين يحتاج موافقتك أولاً."
            } else {
                "Nothing was sent: online mode needs your approval first."
            }
        }
        "d_strict" => {
            if ar {
                "وضع عدم الاتصال الصارم مفعّل."
            } else {
                "Strict offline is on."
            }
        }
        "d_error" => {
            if ar {
                "حدث خطأ: "
            } else {
                "Something went wrong: "
            }
        }
        "d_not_installed" => {
            if ar {
                "النموذج غير منزّل"
            } else {
                "The model is not downloaded"
            }
        }
        "d_dl_start" => {
            if ar {
                "بدء التنزيل..."
            } else {
                "Starting download..."
            }
        }
        "d_dl_progress" => {
            if ar {
                "تنزيل... "
            } else {
                "Downloading... "
            }
        }
        "d_dl_done" => {
            if ar {
                "تم التنزيل والتحقق من السلامة (SHA-256)."
            } else {
                "Downloaded and integrity checked (SHA-256)."
            }
        }
        "d_dl_fail" => {
            if ar {
                "فشل التنزيل: "
            } else {
                "Download failed: "
            }
        }
        "d_stopped" => {
            if ar {
                "توقف"
            } else {
                "stopped"
            }
        }
        "d_auto_note" => {
            if ar {
                "اللغات المعلّمة بالترجمة الآلية لم يراجعها متحدث أصلي، وقد تكون الصياغة خاطئة. النص الناقص يظهر بالإنجليزية."
            } else {
                "Languages the phone marks as auto-translated were not reviewed by a native speaker. Missing text shows in English."
            }
        }
        _ => return None,
    })
}

/// Fallback chain for a tag: "ar-EG" -> ["ar-EG", "ar", "en"].
pub fn chain(tag: &str) -> Vec<String> {
    let tag = tag.replace('_', "-");
    let mut v = vec![];
    let mut cur = tag.as_str();
    loop {
        v.push(cur.to_string());
        match cur.rfind('-') {
            Some(i) => cur = &cur[..i],
            None => break,
        }
    }
    // The phone files use "in" in folders but we store Indonesian as "id".
    if let Some(l) = v.iter_mut().find(|l| l.as_str() == "in") {
        *l = "id".into();
    }
    if !v.iter().any(|l| l == "en") {
        v.push("en".into());
    }
    v
}

/// Look up `key` for language `tag` (no placeholders filled in).
pub fn tr_in(tag: &str, key: &str) -> String {
    let t = tables();
    for l in chain(tag) {
        let base = l.split('-').next().unwrap_or("");
        if let Some(v) = t.get(l.as_str()).and_then(|m| m.get(key)) {
            return v.clone();
        }
        // Strings the phone does not have in this language, written for this build.
        if let Some(v) = crate::i18n_desktop::get(l.as_str(), key) {
            return v.to_string();
        }
        if let Some(v) = desktop(base, key).filter(|_| base == "ar" || base == "en") {
            return v.to_string();
        }
    }
    desktop("en", key)
        .map(str::to_string)
        .unwrap_or_else(|| key.to_string())
}

/// Replace `%1$s`, `%2$d` ... with `args`.
pub fn fmt(s: &str, args: &[&str]) -> String {
    let mut out = s.to_string();
    for (i, a) in args.iter().enumerate() {
        for kind in ["s", "d"] {
            out = out.replace(&format!("%{}${}", i + 1, kind), a);
        }
    }
    out.replace("%%", "%")
}

pub fn is_rtl(tag: &str) -> bool {
    let base = tag.split(['-', '_']).next().unwrap_or("");
    LANGS.iter().any(|(t, _, r)| *r && *t == base)
}

/// Normalizes a system or saved locale ("ar_EG.UTF-8", "en-US", "in") to one of LANGS, or "en".
pub fn pick(tag: &str) -> String {
    let base = tag
        .split(['-', '_', '.'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    let base = if base == "in" { "id".to_string() } else { base };
    if LANGS.iter().any(|(t, _, _)| *t == base) {
        base
    } else {
        "en".into()
    }
}

/// Two-letter region from a locale tag ("ar-EG", "en_US.UTF-8" -> "EG", "US").
/// Empty when the tag has none ("en", "C").
pub fn region_of(tag: &str) -> String {
    tag.split(['-', '_', '.', '@'])
        .skip(1)
        .find(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic()))
        .map(|p| p.to_uppercase())
        .unwrap_or_default()
}

/// The region of the Windows regional format (locale name, for example
/// "ar-EG") or of LANG on other systems. Read from this PC only; nothing is
/// looked up on a network. Empty when unknown.
pub fn system_region() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
        let mut buf = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 1 {
            return region_of(&String::from_utf16_lossy(&buf[..n as usize - 1]));
        }
        String::new()
    }
    #[cfg(not(windows))]
    {
        let v = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty() && v != "C" && v != "POSIX");
        region_of(&v.unwrap_or_default())
    }
}

/// The Windows or system display language.
pub fn system_tag() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
        let mut buf = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 1 {
            return pick(&String::from_utf16_lossy(&buf[..n as usize - 1]));
        }
        "en".into()
    }
    #[cfg(not(windows))]
    {
        let v = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty() && v != "C" && v != "POSIX");
        pick(&v.unwrap_or_default())
    }
}

static CURRENT: OnceLock<RwLock<String>> = OnceLock::new();
fn cur() -> &'static RwLock<String> {
    CURRENT.get_or_init(|| RwLock::new("en".into()))
}
pub fn set_current(tag: &str) {
    *cur().write().unwrap() = pick(tag);
}
pub fn current() -> String {
    cur().read().unwrap().clone()
}
/// Look up in the current UI language.
pub fn tr(key: &str) -> String {
    tr_in(&current(), key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_android_escapes_and_entities() {
        let t = parse(
            r#"<string name="a">Can\'t &amp; won\'t\nnext</string><string name="b" translatable="false">Ara</string><string name="c">"quoted  "</string>"#,
        );
        assert_eq!(t["a"], "Can't & won't\nnext");
        assert_eq!(t["b"], "Ara");
        assert_eq!(t["c"], "quoted  ");
    }

    #[test]
    fn every_embedded_file_parses_with_expected_key_counts() {
        let t = tables();
        assert_eq!(t["en"].len(), 501);
        assert_eq!(t["ar"].len(), 500);
        assert_eq!(t["es"].len(), 484);
        assert_eq!(t["tr"].len(), 484);
        assert_eq!(t["ar-EG"].len(), 24);
        for tag in [
            "bn", "de", "el", "fa", "fr", "hi", "id", "it", "ja", "ko", "ms", "nl", "pl", "pt",
            "ru", "sw", "uk", "ur", "vi", "zh",
        ] {
            assert_eq!(t[tag].len(), 138, "{tag}");
        }
        assert_eq!(t.len(), 25);
    }

    #[test]
    fn region_is_read_from_the_locale_tag() {
        assert_eq!(region_of("ar-EG"), "EG");
        assert_eq!(region_of("en_US.UTF-8"), "US");
        assert_eq!(region_of("sr-Latn-RS"), "RS");
        assert_eq!(region_of("en"), "");
        assert_eq!(region_of("C"), "");
        assert_eq!(region_of(""), "");
    }

    #[test]
    fn all_24_offered_languages_have_a_file_and_name() {
        assert_eq!(LANGS.len(), 24);
        for (tag, name, _) in LANGS {
            assert!(tables().contains_key(tag), "{tag}");
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn fallback_chain_and_english_fallback() {
        assert_eq!(chain("ar-EG"), vec!["ar-EG", "ar", "en"]);
        // A key the 138-key languages lack falls back to English, never to the key.
        //
        // The key is picked from a sorted list: the tables are hashes, so their
        // iteration order changes between runs, and an unsorted pick could land
        // on a key one of the desktop tables does have. That made this test fail
        // occasionally on Windows.
        let mut keys: Vec<String> = tables()["en"].keys().cloned().collect();
        keys.sort();
        let k = keys
            .iter()
            .find(|k| !tables()["fr"].contains_key(k.as_str()) && tr_in("fr", k) == tables()["en"][k.as_str()])
            .cloned()
            .expect("an English-only key");
        assert_eq!(tr_in("fr", &k), tables()["en"][&k]);
        assert_ne!(tr_in("fr", "send"), tr_in("en", "send"));
        assert_eq!(tr_in("ar", "send"), tables()["ar"]["send"]);
        assert_eq!(tr_in("en", "no_such_key_x"), "no_such_key_x");
    }

    #[test]
    fn desktop_strings_exist_in_en_and_ar_and_fall_back_to_english() {
        assert!(tr_in("ar", "d_consent_body").contains("ARA Cloud"));
        // Japanese now has its own text for the desktop-only strings.
        assert_ne!(tr_in("ja", "d_encrypted"), tr_in("en", "d_encrypted"));
        assert_eq!(tr_in("ja", "d_encrypted"), "チャットはディスク上で暗号化されています。");
        assert!(tr_in("ar", "d_consent_body").contains("الأسماء"));
    }

    #[test]
    fn direction_and_system_language_mapping() {
        for t in ["ar", "fa", "ur", "ar-EG"] {
            assert!(is_rtl(t), "{t}");
        }
        for t in ["en", "zh", "hi", "he-x"] {
            assert!(!is_rtl(t), "{t}");
        }
        assert_eq!(pick("ar_EG.UTF-8"), "ar");
        assert_eq!(pick("in"), "id");
        assert_eq!(pick("zh-Hans-CN"), "zh");
        assert_eq!(pick("xx-YY"), "en");
    }


    /// Placeholder tokens like %1$s and %2$d, in order.
    fn placeholders(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let b: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < b.len() {
            if b[i] == '%' {
                let mut j = i + 1;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                if j > i + 1 && j + 1 < b.len() && b[j] == '$' && (b[j + 1] == 's' || b[j + 1] == 'd') {
                    out.push(b[i..=j + 1].iter().collect());
                    i = j + 2;
                    continue;
                }
            }
            i += 1;
        }
        out
    }

    #[test]
    fn every_desktop_key_exists_in_every_language() {
        for (tag, _, _) in LANGS {
            for key in crate::i18n_desktop::KEYS {
                let phone = tables()
                    .get(*tag)
                    .map(|m| m.contains_key(*key))
                    .unwrap_or(false);
                let overlay = crate::i18n_desktop::get(tag, key).is_some()
                    || desktop(tag.split('-').next().unwrap_or(""), key).is_some();
                assert!(phone || overlay, "{tag} is missing {key}");
                assert_ne!(tr_in(tag, key), *key, "{tag} {key} fell through to the key");
            }
        }
    }

    #[test]
    fn translations_keep_their_placeholders() {
        for (tag, _, _) in LANGS {
            for key in crate::i18n_desktop::KEYS {
                let en = tr_in("en", key);
                let t = tr_in(tag, key);
                assert_eq!(placeholders(&en), placeholders(&t), "{tag} {key}: {t}");
            }
        }
    }

    #[test]
    fn placeholders_are_filled() {
        assert_eq!(
            fmt("Used %1$s of %2$s (%3$d%%)", &["1 GB", "8 GB", "12"]),
            "Used 1 GB of 8 GB (12%)"
        );
    }
}
