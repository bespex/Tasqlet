// The app and its native core: `ffi/` (Rust, UniFFI) is built with cargo-ndk for the ABIs below,
// and the Kotlin bindings are generated from a host build of the same library (the release
// library is stripped of the UniFFI metadata).

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "run.bespex.tasqlet"
    compileSdk = 36
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "run.bespex.tasqlet"
        minSdk = 33
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }

    // The release key is never in the repository: its path and passwords come from the environment
    // (the secrets of the release workflow, or ~/.config/tasqlet-dev/release.env loaded by hand).
    // Without them the release build stays unsigned.
    val keystore = System.getenv("TASQLET_KEYSTORE")
    signingConfigs {
        if (keystore != null) create("release") {
            storeFile = file(keystore)
            storePassword = System.getenv("TASQLET_KEYSTORE_PASSWORD")
            keyAlias = System.getenv("TASQLET_KEY_ALIAS")
            keyPassword = System.getenv("TASQLET_KEY_PASSWORD")
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            // Production devices are ARM64; x86_64 stays in debug builds for emulators.
            ndk { abiFilters += "arm64-v8a" }
            signingConfig = signingConfigs.findByName("release")
        }
        // A test build says which commit it is from: 0.1.0-a1b2c3d, with a + for changes not committed
        debug {
            val commit = providers.exec {
                commandLine("git", "describe", "--always", "--exclude=*", "--abbrev=7", "--dirty=+")
                isIgnoreExitValue = true
            }.standardOutput.asText.get().trim()
            if (commit.isNotEmpty()) versionNameSuffix = "-$commit"
        }
    }

    buildFeatures { compose = true }

    sourceSets["main"].jniLibs.srcDir(layout.buildDirectory.dir("rust/jniLibs"))
    sourceSets["main"].java.srcDir(layout.buildDirectory.dir("generated/uniffi"))
}

kotlin { jvmToolchain(21) }

dependencies {
    val compose = platform("androidx.compose:compose-bom:2025.10.00")
    implementation(compose)
    implementation("androidx.activity:activity-compose:1.11.0")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-tooling-preview")
    debugImplementation("androidx.compose.ui:ui-tooling")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.9.4")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.9.4")
    // Reading the pairing code (A39): CameraX for the picture, ZXing (open source) to decode.
    val camera = "1.4.2"
    implementation("androidx.camera:camera-camera2:$camera")
    implementation("androidx.camera:camera-lifecycle:$camera")
    implementation("androidx.camera:camera-view:$camera")
    implementation("com.google.zxing:core:3.5.3")
    // UniFFI's Kotlin bindings call the library through JNA.
    implementation("net.java.dev.jna:jna:5.17.0@aar")
}

// ---- native core ---------------------------------------------------------------------------

val ffiDir = rootProject.file("ffi")
val releaseBuild = gradle.startParameter.taskNames.isNotEmpty() &&
    gradle.startParameter.taskNames.all { it.contains("Release", ignoreCase = true) }
val abis = if (releaseBuild) listOf("arm64-v8a") else listOf("arm64-v8a", "x86_64")

fun cargoEnv(task: Exec) {
    task.environment("ANDROID_HOME", android.sdkDirectory.path)
    task.environment("ANDROID_NDK_HOME", android.ndkDirectory.path)
}

// Cargo decides itself what to rebuild, so these tasks always run.
val cargoNdk by tasks.registering(Exec::class) {
    description = "Builds the native core for the app's ABIs"
    workingDir = ffiDir
    cargoEnv(this)
    commandLine(
        listOf("cargo", "ndk") + abis.flatMap { listOf("-t", it) } + listOf(
            "--platform", "33",
            "-o", layout.buildDirectory.dir("rust/jniLibs").get().asFile.path,
            "build", "--release", "--lib",
        ),
    )
    outputs.upToDateWhen { false }
}

val uniffiBindings by tasks.registering(Exec::class) {
    description = "Generates the Kotlin bindings of the native core"
    workingDir = ffiDir
    val out = layout.buildDirectory.dir("generated/uniffi").get().asFile.path
    // Host build for the metadata, then the generator from the same crate.
    commandLine(
        "sh", "-c",
        "cargo build --lib && " +
            "lib=\"\$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*\"target_directory\":\"\\([^\"]*\\)\".*/\\1/p')/debug/libtasqlet_ffi.so\" && " +
            "cargo run --bin uniffi-bindgen -- generate --no-format --library \"\$lib\" --language kotlin --out-dir \"$out\"",
    )
    outputs.upToDateWhen { false }
}

tasks.named("preBuild") { dependsOn(cargoNdk, uniffiBindings) }
