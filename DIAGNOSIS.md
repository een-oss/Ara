# تقرير تشخيص المشروع — المرحلة 0

**التاريخ:** 2026-11-27
**المحلّل:** Claude Opus 4.7
**نطاق الفحص:** قراءة فعلية (مش تخمين) لـ:
- Entry points: `MainActivity.kt`, `AraApplication.kt`, `AndroidManifest.xml`
- JNI bridge: `CoreBridge.kt`, `ara-ffi/src/lib.rs`, `ara-ffi/src/core.rs` (2081 سطر)
- Build: `android/app/build.gradle.kts`, `scripts/build-core.sh`, `libs.versions.toml`
- Smarthome: `ara-smarthome`, `SmartHomeSection.kt`
- Content policy: `ara-tools/src/content_policy.rs`
- Skills & tools: `ara-tools/src/skills.rs`, `ara-tools/src/builtin.rs`
- API Hub / BYO key: `ApiHubSection.kt`, `KeyVault.kt`, `ara-cloud`

---

## 1. الخلاصة التنفيذية

**المفاجأة الكبيرة:** الكود مكتوب كويس جداً ودفاعياً. اللي فاكره "كراش في الكود" غالباً **مش في الكود**، ده **مشكلة بناء (build)**.

**ما هو مُنفَّذ فعلاً (ولم تذكره):**
- ✅ BYO API Key بـ 7 providers جاهزين (Moonshot, DeepSeek, OpenAI, **OpenRouter**, **Groq**, Mistral, Together)
- ✅ التحكم في أجهزة البيت الذكي عبر Home Assistant (crate كامل + UI)
- ✅ Content policy لحظر الموسيقى والإباحية (مكتوب بالعربية ومع نصيحة دينية)
- ✅ 20 Rust crate شغالة (من 302 إلى 3005 سطر لكل واحد)
- ✅ Native crash handling في `MainActivity` يلتقط `UnsatisfiedLinkError` ويعرض شاشة "آرا معرفتش تبدأ — جرّب تاني"
- ✅ 7 شاشات: Chat, Files, Models, Missions, Skills, Security, Settings
- ✅ Voice input, Alarm/Timer/Calendar tools, Share intents
- ✅ Scheduler + Missions + Events (أعمال في الخلفية)

**ما هو مفقود/غير مكتمل:**
- ❌ **عدد السكلز المدمجة = 9 فقط** (أنت عايز مئات)
- ❌ `generate_image` tool موجود في الكود لكن **مش مربوط** بـ `ToolRegistry` (معطّل بقرار منتج)
- ❌ معظم الـ IoT crates متوقفة عند Home Assistant فقط (لا MQTT، لا Matter مستقل)
- ❌ مفيش Vision (فهم الصور اللي يرفعها المستخدم)

---

## 2. تحليل "التطبيق بيخرج فور فتحه"

**الكود نفسه ممتاز وليه حمايات:**
```kotlin
// MainActivity.kt سطر 91-97
try { bridge = CoreBridge.getAsync(this@MainActivity) }
catch (t: Throwable) {  // Throwable مش Exception — يلتقط UnsatisfiedLinkError
    startupError = "${t::class.java.simpleName}: ${t.message}"
}
```

يعني **لو الكود نفسه كرّش، المفروض تشوف شاشة "آرا معرفتش تبدأ"**، مش خروج صامت.

### الأسباب المحتملة المرتّبة بالأولوية:

| # | السبب | الاحتمال | الدليل |
|---|-------|----------|--------|
| **A** | البناء فشل في إنتاج `libara_ffi.so` والـ APK مركّب بدون الـ native library | **90%** | `build-core.sh` يحتاج: cargo-ndk + NDK 29.0.14206865 + ANDROID_NDK_HOME + bash. لو أي واحد ناقص، الـ Rust build يفشل لكن Gradle قد يكمل وينتج APK ناقص |
| **B** | إصدارات toolchain مستقبلية غير متوفرة | **70%** | `compileSdk=37` (أحدث من Android 14)، `AGP=9.5.1` (الحالي هو 8.x)، `Kotlin=2.4.21` (الحالي 2.1.x). غالباً المشروع اتبنى على ماكينة فيها نسخ تجريبية غير متاحة لك |
| **C** | NDK version mismatch | **60%** | `araNdkVersion = "29.0.14206865"` — نسخة محدّدة جداً. لو عندك NDK 27 أو 28 المتاحة اليوم، الـ build يفشل |
| **D** | الـ `.so` موجود لكن للمعمارية الغلط | **30%** | الـ `abiFilters` يشمل armeabi-v7a, arm64-v8a, x86_64 — جهازك المفروض واحد منهم. لكن لو الـ build عمل لـ arm64 فقط، وجهازك 32-bit، كراش |
| **E** | AraCore::new يرمي استثناء أثناء init (مثلاً فشل SQLite) | **10%** | محمي بـ try/catch في MainActivity، فحتى لو حصل هيبان كـ error screen |

### التشخيص الأدق يحتاج منك:

شغّل الأمر ده على جهازك المتصل بالكمبيوتر:
```bash
adb logcat -c   # يمسح اللوج
# افتح التطبيق على الموبايل
adb logcat *:E AndroidRuntime:D | grep -i "ara\|runtime\|dlopen\|unsatisfied"
```

لو شفت `UnsatisfiedLinkError` → السبب A أو D.
لو شفت `java.lang.ClassNotFoundException` → السبب B.
لو شفت SIGSEGV أو tombstone → السبب في الـ Rust core.
لو مفيش أي حاجة → التطبيق أصلاً ما فتحش (مشكلة install).

---

## 3. مشاكل حقيقية في الكود (مش كراش، لكن تحتاج إصلاح)

### 3.1 مشكلة: `generate_image` غير مربوط بـ ToolRegistry
**الملف:** `core/crates/ara-tools/src/builtin.rs` سطر 152
**الوصف:** الـ tool مُعرَّف لكن تعليق في الكود يقول "No such tool exists in ARA today".
**الأثر:** المستخدم ما يقدرش يطلب توليد صورة حتى لو ربط مفتاح OpenAI/Together.
**الإصلاح:** ربط `image_gen::generate_image` في `dispatch` + استدعاء `check_media_prompt` قبلها (الـ precheck موجود بالفعل في `content_policy.rs`).

### 3.2 مشكلة: SettingsScreen مدفون في SkillsScreen.kt
**الملف:** `android/app/src/main/kotlin/ai/ara/app/SkillsScreen.kt` سطر 226
**الأثر:** صعوبة الصيانة، تنظيم كود سيء.
**الإصلاح:** نقل `SettingsScreen` لملف خاص `SettingsScreen.kt`.

### 3.3 مشكلة: HA token في الذاكرة فقط (مش مشكلة أمنية، لكن UX)
**الملف:** `SmartHomeSection.kt` سطر 73-80
**الوصف:** الـ token في KeyVault محمي، لكن الاتصال في الـ Rust core نفسه يضيع لما التطبيق يُقفل، فالمستخدم يفتكر إنه قاطع الاتصال.
**الإصلاح:** reconnect تلقائي عند الفتح (موجود جزئياً، محتاج تحسين).

### 3.4 مشكلة: 9 سكلز فقط
**الملف:** `core/crates/ara-tools/src/skills.rs` سطر 150
**القائمة الحالية:** messaging, social, planner, phone_control, documents, memory, math, research + واحد تاني.
**الأثر:** بعيد جداً عن المئات اللي عايزها.
**الإصلاح:** المرحلة 5 في الخطة.

### 3.5 مشكلة: مفيش Vision
**الوصف:** المستخدم ما يقدرش يرفع صورة ويسأل عنها.
**الإصلاح:** إضافة tool `understand_image` يبعت الصورة لـ cloud provider (BYO key، مجاناً مع Gemini free tier).

### 3.6 ملاحظة: `conversations.rs` فيه TODO حقيقي
**الملف:** `core/crates/ara-ffi/src/conversations.rs` سطر 12-15
**النص:** "TODO: `ara-ffi` wires a *real* Keystore-unwrapped key through..."
**الأثر:** تشفير المحادثات مش كامل.

---

## 4. ما يجب فعله في المرحلة 1 (الجلسة الجاية)

**الهدف:** جعل التطبيق يبني ويفتح على أي ماكينة مطور عادية.

1. **تخفيض إصدارات toolchain لنسخ متاحة اليوم:**
   - `compileSdk: 37 → 35` (Android 15 stable)
   - `AGP: 9.5.1 → 8.7.3` (آخر stable)
   - `Kotlin: 2.4.21 → 2.1.0`
   - `composeBom: 2026.09.00 → 2024.12.01`
   - `NDK: 29.0.14206865 → 27.2.12479018` (آخر LTS)
   - `targetSdk: 36 → 35`

2. **إضافة fallback build بدون Rust:**
   أضف `-Para.skipRust=true` option للـ gradle: لو مفعّلة، التطبيق يبني بـ stub `AraCore` يرجّع "Core unavailable" بدل كراش. يسمح للمطور يبني الـ UI بدون toolchain كامل.

3. **إضافة crash reporter محلي:**
   أي uncaught exception يُكتب في `filesDir/crash.txt` قبل الخروج. المستخدم يبعتهولنا بسهولة.

4. **إصلاح 3.2 (نقل SettingsScreen):** 10 دقايق شغل، تنظيف مهم.

5. **تحسين error screen:** إضافة زرار "Copy error" + عرض آخر 20 سطر من crash.txt.

6. **README.md محدّث** بخطوات البناء الدقيقة وأي ماكينة فيها إيه (Windows/Mac/Linux).

---

## 5. ما يجب فعله في المراحل التالية (مش دلوقتي)

| مرحلة | المخرَج |
|-------|---------|
| 2 | توسيع ApiHub + تفعيل فحص الاتصال قبل الحفظ |
| 3 | ربط content_policy بـ generate_image + إضافة لـ tool registry |
| 4 | Vision (فهم صور) |
| 5 | +40 سكل جاهز في 6 مجالات |
| 6 | Reconnect تلقائي لـ HA + MQTT optional |
| 7 | اختبارات نهائية + ZIP + بناء APK release |

---

## 6. ما لا يستحق الوقت (قرارات منتج)

- **توليد موسيقى** — ممنوع بقرار منتج (content_policy)، لا نفعّله.
- **توليد فيديو** — ممنوع بقرار منتج (تكلفة خارجية)، لا نفعّله.
- **Matter stack مستقل** — Home Assistant يوفره، نعتمد عليه.
- **CRM/ERP/محاسبة كاملة** — خطتك نفسها قالت "خارج النطاق".
- **ضمان "أفضل من كل منافس"** — خطتك نفسها قالت "خارج النطاق".

---

## 7. القرار المطلوب منك

**اخترت أي مسار؟**

**أ)** المرحلة 1 بالكامل (تخفيض toolchain + fallback build + crash reporter + README) — جلسة واحدة، تطلع بـ APK يبني على أي ماكينة.

**ب)** تبعتلي `adb logcat` دلوقتي عشان أعرف السبب الحقيقي لكراشك أنت بالتحديد قبل ما نغيّر toolchain.

**ج)** تفتح مرحلة تانية بالتوازي (مثلاً المرحلة 5: السكلز) بينما توجّه فرد تاني للمرحلة 1.

**توصيتي:** ب) أولاً. 30 ثانية شغل منك = ساعات شغل موجّه. بعدها نرجع للمرحلة 1 بسرعة.
