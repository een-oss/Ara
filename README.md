# ARA

[![CI](https://github.com/een-oss/Ara/actions/workflows/ci.yml/badge.svg)](https://github.com/een-oss/Ara/actions/workflows/ci.yml)

مساعد ذكاء اصطناعي **محلي بالكامل** لـ Android: واجهة Kotlin/Compose ونواة Rust.
**بدون أي خدمات سحابية**: الموديلات تعمل محلياً على جهاز المستخدم.

جديد على المشروع؟ ابدأ بـ [PROJECT_OVERVIEW.md](PROJECT_OVERVIEW.md).

## البنية

- `core/` — نواة Rust (Cargo workspace، 20 crate)
- `android/` — تطبيق Kotlin/Compose
- `docs/` — الخطة والبنية والأمان
- `DIAGNOSIS.md` — تقرير تشخيص المرحلة 0
- `CHANGELOG.md` — ما تغيّر في كل مرحلة

## البناء

### المتطلبات

| الأداة | النسخة | التثبيت |
|--------|--------|---------|
| JDK | 17 | `brew install openjdk@17` / `apt install openjdk-17-jdk` |
| Android Studio | 2024.2+ (Ladybug) | [developer.android.com](https://developer.android.com/studio) |
| Android SDK | 35 | عبر SDK Manager في Android Studio |
| Android NDK | 27.2.12479018 | SDK Manager → SDK Tools → NDK (Side by side) → ✔ 27.2 |
| Rust | مثبَّتة بـ `core/rust-toolchain.toml` | [rustup.rs](https://rustup.rs) — rustup يلتقط النسخة تلقائيًا |
| cargo-ndk | 4.x (مثبَّتة) | `cargo install cargo-ndk --version ^4` |
| Python 3 + Pillow | 3.10+ | فقط لإعادة توليد الأيقونات، اختياري |

### خطوات البناء

```bash
# 1. Clone (مع الـ submodule الخاص بـ whisper.cpp للتعرف على الصوت دون اتصال)
git clone --recurse-submodules https://github.com/een-oss/Ara.git
cd Ara
# لو نسخت بدون --recurse-submodules:
git submodule update --init --recursive

# 2. أضف Android targets لـ Rust
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

# 3. حدّد مسار Android SDK (أول مرة فقط)
echo "sdk.dir=$HOME/Library/Android/sdk" > android/local.properties  # macOS
# أو على Linux: echo "sdk.dir=$HOME/Android/Sdk" > android/local.properties

# 4. اختبر Rust core
cd core && cargo test
cd ..

# 5. ابنِ APK debug
cd android
./gradlew :app:assembleDebug
# الـ APK في: android/app/build/outputs/apk/debug/app-debug.apk

# 6. ثبّت على جهاز متصل
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### بناء سريع بدون Rust (للـ UI فقط)

إذا كنت تعدّل الـ UI فقط ولا تريد انتظار بناء Rust:

```bash
cd android
./gradlew :app:assembleDebug -Para.skipRust=true
```

APK المُنتَج سيفتح، لكن أي شاشة تلمس الـ core ستُظهر خطأ `Ara core is not built`. هذا متعمَّد ومفيد للتكرار السريع.

## متطلبات التشغيل على الجهاز

- **أندرويد 8.0 (API 26) أو أحدث.** ABIs: arm64-v8a وarmeabi-v7a وx86_64.
- **النماذج:** تطبيق آرا يوصي بالنموذج الأنسب تلقائيًا من معلومات الجهاز. القاعدة العملية: النموذج الصغير (~0.5B) يحتاج نحو 4 جيجابايت RAM و~1 جيجابايت تخزين؛ النماذج الأكبر (7B) تحتاج 8 جيجابايت RAM فأكثر. الشاشة تُظهر لكل نموذج شارة ملاءمة صريحة.
- **حزم الصوت دون اتصال (اختيارية):** ~40-150 ميجابايت لكل حزمة حسب الحجم، تُنزَّل من شاشة النماذج.

## تشغيل الاختبارات

```bash
# Rust
cd core && cargo test

# Kotlin
cd android && ./gradlew :app:testDebugUnitTest
```

## استكشاف الأخطاء

### "التطبيق يفتح ويقفل فوراً"

1. افتحه مرة ثانية — إذا ظهرت شاشة "آرا معرفتش تبدأ" مع stack trace، اضغط **نسخ** وأرسل لنا النص.
2. إذا لا تظهر الشاشة أصلاً، شغّل:
   ```bash
   adb logcat *:E AndroidRuntime:D | grep -i "ara\|runtime\|dlopen\|unsatisfied"
   ```
3. أرسل لنا الناتج.

### "cargo-ndk: command not found"

```bash
cargo install cargo-ndk
```

### "NDK not found at ~/.../ndk/27.2.12479018"

افتح Android Studio → **Settings** → **Appearance & Behavior** → **System Settings** → **Android SDK** → **SDK Tools** → **NDK (Side by side)** → اختر النسخة `27.2.12479018` وثبّتها.

### "BUILD SUCCESSFUL لكن التطبيق يقفل"

غالباً الـ `.so` ناقص. تحقق:
```bash
unzip -l android/app/build/outputs/apk/debug/app-debug.apk | grep libara_ffi.so
```
يجب أن ترى 3 ملفات (arm64-v8a, armeabi-v7a, x86_64). إذا كانت صفر، الـ Rust build فشل بصمت — شغّل `./gradlew :app:buildRustCore --info` لرؤية السبب.

## الرخصة

UNLICENSED (قيد التحديد).
