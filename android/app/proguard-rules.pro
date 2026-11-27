# R8 keep rules for the release build (build.gradle.kts enables minify).
# Everything reflectively accessed must be listed here; libraries that ship
# their own consumer rules (Compose, androidx, Kotlin coroutines, WorkManager)
# are already covered by those.

# UniFFI generates Kotlin bindings whose methods are called through JNA.
-keep class uniffi.** { *; }

# JNA discovers its own runtime classes reflectively.
-keep class com.sun.jna.** { *; }

# Native methods must keep their names for the native side to find them.
-keepclasseswithmembernames class * {
    native <methods>;
}
