import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

val rustJniLibs = layout.buildDirectory.dir("rust/jniLibs")
val toyboxJniLibs = layout.buildDirectory.dir("toybox/jniLibs")
val rustKotlin = layout.buildDirectory.dir("rust/kotlin")
val rustHostLib = layout.buildDirectory.dir("rust/host")
// Lowered 2026-11-27 from 29.0.14206865 to a widely-available LTS NDK.
// 27.2.x is the default NDK for AGP 8.7 and is what fresh Android Studio
// installs ship — picking a bleeding-edge NDK was the single biggest cause
// of "Rust core silently not built → APK missing libara_ffi.so → crash on
// open without any error screen".
val araNdkVersion = "27.2.12479018"

// SDK location: local.properties `sdk.dir`, else ANDROID_HOME.
val androidSdkDir: String = run {
    val lp = rootProject.file("local.properties")
    val fromLocal = if (lp.exists()) {
        Properties().apply { lp.inputStream().use { load(it) } }.getProperty("sdk.dir")
    } else null
    fromLocal ?: System.getenv("ANDROID_HOME")
        ?: error("Android SDK not found: set sdk.dir in local.properties or ANDROID_HOME")
}

android {
    namespace = "ai.ara.app"
    // compileSdk/targetSdk lowered 2026-11-27 from 37/36 to 35 — Android 15
    // stable, what AGP 8.7 is tested against. compileSdk=37 required a
    // pre-release Android Studio most machines do not have.
    compileSdk = 35
    ndkVersion = araNdkVersion

    defaultConfig {
        applicationId = "ai.ara.app"
        minSdk = 26
        targetSdk = 35
        versionCode = 7
        versionName = "v1"
        // armeabi-v7a: older/budget 32-bit-only devices (e.g. Samsung
        // Galaxy Tab A6, 2016) have no 64-bit ABI at all — without this,
        // the app installs but crashes immediately on launch because the
        // native core library can't be loaded (confirmed 2026-11-26).
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }

    buildTypes {
        release {
            // R8 shrinking + obfuscation (was disabled). The keep rules the
            // app itself needs live in proguard-rules.pro (JNA/UniFFI reach
            // code reflectively); Compose, androidx and Kotlin coroutines
            // ship their own consumer rules inside their AARs.
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }
    // Offline voice engine: whisper.cpp (MIT, submodule at ../native/whisper.cpp)
    // built by the NDK's CMake into libara_voice.so. See docs/VOICE_DESIGN.md.
    externalNativeBuild {
        cmake {
            path = file("../native/CMakeLists.txt")
            version = "3.22.1"
        }
    }
    // Compress native libs inside the APK (much smaller download).
    packaging { jniLibs { useLegacyPackaging = true } }

    sourceSets.getByName("main") {
        jniLibs.srcDir(rustJniLibs.get().asFile.path)
        jniLibs.srcDir(toyboxJniLibs.get().asFile.path)
        java.srcDir(rustKotlin.get().asFile.path)
        // Bundled add-on catalog (see bundleAddonsManifest below).
        assets.srcDir(layout.buildDirectory.dir("bundledAssets").get().asFile.path)
    }
    testOptions {
        unitTests.all {
            it.systemProperty("jna.library.path", rustHostLib.get().asFile.path)
        }
        // Parsers log skipped bad input via android.util.Log; off-device
        // those calls are unmocked and would throw. Return defaults.
        unitTests.isReturnDefaultValues = true
    }
}

kotlin {
    compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) }
}

// Bundles the add-on store catalog into the APK (assets/addons_manifest.json)
// so a fresh install with no network - or a failed catalog refresh - still
// shows the store (user report 2026-11-28: store empty on a working 4G
// connection). The source of truth stays addons/manifest.json at the repo
// root; this copies it into the build at build time, never by hand.
val bundleAddonsManifest = tasks.register<Copy>("bundleAddonsManifest") {
    val manifest = rootProject.file("../addons/manifest.json")
    inputs.file(manifest)
    outputs.dir(layout.buildDirectory.dir("bundledAssets"))
    from(manifest) { rename("manifest.json", "addons_manifest.json") }
    into(layout.buildDirectory.dir("bundledAssets"))
}
// Free add-on packs (plain role packs, no license) ship inside the APK.
val bundleFreePacks = tasks.register<Copy>("bundleFreePacks") {
    val pack = rootProject.file("../addons/packs/arabic-proofreader.json")
    inputs.file(pack)
    outputs.dir(layout.buildDirectory.dir("bundledAssets/packs"))
    from(pack)
    into(layout.buildDirectory.dir("bundledAssets/packs"))
}
tasks.named("preBuild") { dependsOn(bundleAddonsManifest, bundleFreePacks) }

// Pre-flight check: lists every missing piece of the Rust toolchain in
// ONE clear message, instead of the user chasing them one by one through
// opaque shell errors. Added 2026-11-27 after `build-core.sh` turned out
// to be the single biggest cause of "APK missing libara_ffi.so → app
// opens and immediately closes with no visible error".
val checkRustToolchain = tasks.register("checkRustToolchain") {
    group = "verification"
    description = "Verifies cargo, cargo-ndk, rustup, and the NDK before buildRustCore runs."
    doLast {
        val missing = mutableListOf<String>()
        fun hasCommand(cmd: String): Boolean {
            // `which` on Unix, `where` on Windows — Gradle's own runtime
            // provides neither, so shell out via Exec with a null check.
            return try {
                providers.exec {
                    commandLine(if (System.getProperty("os.name").lowercase().contains("win")) "where" else "which", cmd)
                    isIgnoreExitValue = true
                }.result.get().exitValue == 0
            } catch (_: Throwable) { false }
        }
        if (!hasCommand("cargo")) missing += "cargo  (install: https://rustup.rs)"
        if (!hasCommand("rustup")) missing += "rustup (install: https://rustup.rs)"
        if (!hasCommand("cargo-ndk")) missing += "cargo-ndk  (install: `cargo install cargo-ndk`)"
        val ndkDir = file("$androidSdkDir/ndk/$araNdkVersion")
        if (!ndkDir.exists()) {
            missing += "Android NDK $araNdkVersion  (install in Android Studio → SDK Manager → SDK Tools → NDK (Side by side), pick $araNdkVersion)"
        }
        if (missing.isNotEmpty()) {
            val skipHint = "\n\nTo iterate on the UI without the Rust core right now, pass -Para.skipRust=true. The app will still build but any screen touching the core will show a 'Core unavailable' error, which is honest about what's missing — much better than a silent crash."
            throw GradleException(
                "Ara's Rust core cannot be built on this machine. Missing:\n  - " +
                    missing.joinToString("\n  - ") +
                    skipHint,
            )
        }
    }
}

// ARA Terminal: builds toybox (0BSD) for arm64 as libtoybox.so. It ships as a
// native library so Android lets the app run it from nativeLibraryDir.
val buildToybox = tasks.register<Exec>("buildToybox") {
    val script = rootProject.file("../scripts/build-toybox.sh")
    inputs.file(script)
    outputs.dir(toyboxJniLibs)
    environment("ANDROID_NDK_HOME", "$androidSdkDir/ndk/$araNdkVersion")
    commandLine(script.path, toyboxJniLibs.get().asFile.path)
}
tasks.named("preBuild") { dependsOn(buildToybox) }

// Builds the Rust core (all ABIs + host) and generates UniFFI Kotlin bindings.
val buildRustCore = tasks.register<Exec>("buildRustCore") {
    dependsOn(checkRustToolchain)
    val script = rootProject.file("../scripts/build-core.sh")
    inputs.dir(rootProject.file("../core/crates"))
    inputs.file(rootProject.file("../core/Cargo.lock"))
    inputs.file(script)
    outputs.dirs(rustJniLibs, rustKotlin, rustHostLib)
    environment("ANDROID_NDK_HOME", "$androidSdkDir/ndk/$araNdkVersion")
    commandLine(
        script.path,
        rustJniLibs.get().asFile.path,
        rustKotlin.get().asFile.path,
        rustHostLib.get().asFile.path,
        "release",
    )
}

// `-Para.skipRust=true` skips the Rust build entirely. Intended for UI
// iteration on a machine without the full toolchain: the APK will still
// compile and install, but any screen that touches the core will hit the
// MainActivity error surface rather than crashing silently. Only honest
// if the Kotlin bindings dir already exists from a previous build — if
// it does not, we emit a stub so Kotlin still compiles.
val skipRust = (project.findProperty("ara.skipRust") as String?) == "true"
if (skipRust) {
    val emitStub = tasks.register("emitRustStub") {
        description = "Writes a minimal stub so Kotlin compiles without the real UniFFI bindings."
        outputs.dir(rustKotlin)
        doLast {
            val stubDir = rustKotlin.get().asFile.resolve("uniffi/ara_ffi")
            stubDir.mkdirs()
            if (!stubDir.resolve("ara_ffi.kt").exists()) {
                stubDir.resolve("ara_ffi.kt").writeText(
                    """
                    package uniffi.ara_ffi
                    private const val MSG = "Ara core is not built. Rebuild with the full Rust toolchain (see README) — this build was produced with -Para.skipRust=true."
                    class AraCore(@Suppress("UNUSED_PARAMETER") dataDir: String, @Suppress("UNUSED_PARAMETER") conversationKey: ByteArray?) { init { throw UnsatisfiedLinkError(MSG) } }
                    class CancelHandle { fun cancel() = Unit }
                    interface ProgressListener { fun onProgress(done: ULong, total: ULong) }
                    interface TextListener { fun onText(text: String) }
                    fun coreVersion(): String = "stub"
                    """.trimIndent(),
                )
            }
        }
    }
    tasks.named("preBuild") { dependsOn(emitStub) }
} else {
    tasks.named("preBuild") { dependsOn(buildRustCore) }
}

// Regenerates the launcher/notification/splash PNGs in res/ from the master
// logo (android/branding/ara_logo_master.png). NOT part of preBuild on
// purpose: assembleDebug/assembleRelease must keep working on a machine
// without Python/Pillow, using the PNGs this task already committed to
// res/. Run manually after replacing the master logo:
//     ./gradlew regenerateBrandIcons
val regenerateBrandIcons = tasks.register<Exec>("regenerateBrandIcons") {
    group = "ara branding"
    description = "Regenerates mipmap/drawable icon assets from android/branding/ara_logo_master.png (requires python3 + Pillow)."
    val script = rootProject.file("branding/generate_icons.py")
    inputs.file(script)
    inputs.file(rootProject.file("branding/ara_logo_master.png"))
    commandLine("python3", script.path)
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.animation)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.activity.compose)
    // Runs mission steps periodically in the background, surviving app
    // closure (and, via KEEP + reboot re-enqueue in MainActivity, reboots).
    implementation(libs.androidx.work.runtime.ktx)
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.core.splashscreen)
    // UniFFI's Kotlin bindings load the native library through JNA.
    implementation("${libs.jna.get()}@aar")

    testImplementation(libs.junit)
    testImplementation(libs.jna)
    // Real org.json for unit tests (the android.jar class is a stub
    // that throws; on the test classpath this jar wins).
    testImplementation(libs.json)
}
