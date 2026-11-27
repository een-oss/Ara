# CHANGELOG

## [Phase 1] — 2026-11-27

**الهدف:** جعل التطبيق يبني ويفتح على أي ماكينة مطور عادية، مع تقليل الاعتماد على خدمات سحابية.

### تم

- **Toolchain مخفَّض لنسخ متاحة اليوم** (السبب الأول للكراش):
  - AGP: `9.5.1 → 8.7.3`
  - Kotlin: `2.4.21 → 2.1.0`
  - Compose BOM: `2026.09.00 → 2024.12.01`
  - Gradle: `9.8.2 → 8.9`
  - Rust: `1.100.0 → 1.82.0`
  - NDK: `29.0.14206865 → 27.2.12479018`
  - compileSdk/targetSdk: `37/36 → 35`
  - androidx deps: core-ktx `1.19.1 → 1.15.0`, activity-compose `1.12.4 → 1.9.3`, work `2.12.0 → 2.10.0`, jna `5.19.0 → 5.15.0`
- **إزالة الواجهة السحابية (ApiHub)** من `ModelsScreen`. `ApiHubSection.kt` أُعيد تسميته `.disabled` بدل ما يُحذف (الـ Rust crate `ara-cloud` باقٍ لأن حذفه يكسر كود كثير، لكنه غير قابل للوصول من المستخدم).
- **`SettingsScreen` انتقل لملفه الخاص** بدل ما يكون في ذيل `SkillsScreen.kt`.
- **CrashReporter:** uncaught exception handler يكتب stack trace في `filesDir/crash.txt`؛ شاشة البدء تعرضها مع زر "نسخ" و"جرّب تاني".
- **Pre-flight check لـ Rust toolchain:** `checkRustToolchain` task يفحص cargo/rustup/cargo-ndk/NDK ويعطي رسالة خطأ واحدة واضحة بدل فشل غامض لاحق.
- **Fallback build بدون Rust:** `-Para.skipRust=true` يبني APK بـ stub يرمي "Ara core is not built" بوضوح، للتكرار السريع على الـ UI.

### مش موجود (مؤجَّل لمراحل تالية)

- تفعيل `generate_image` + ربطه بـ content_policy (مرحلة 3)
- Vision (فهم الصور) — مؤجل لحين توفر multimodal محلي مناسب
- توسيع السكلز من 9 إلى 50-80 (مرحلة 4)
- MQTT client (مرحلة 5)
- بناء APK release نهائي (يتطلب ماكينة Android حقيقية، لا يمكن من هنا)

### كيفية البناء بعد هذه التغييرات

انظر `README.md` القسم "Build".
