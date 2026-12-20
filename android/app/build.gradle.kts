import org.gradle.api.tasks.Exec

plugins {
    id("com.android.application")
}

val repoRoot = rootProject.projectDir.parentFile
val appVersionName = repoRoot.resolve("VERSION").readText().trim()

fun semverToAndroidVersionCode(version: String): Int {
    val semverRegex = Regex("""^(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta|rc)\.(\d+))?$""")
    val match = semverRegex.matchEntire(version)
        ?: error("Root VERSION '$version' must match SemVer MAJOR.MINOR.PATCH[-(alpha|beta|rc).N]")
    val major = match.groupValues[1].toInt()
    val minor = match.groupValues[2].toInt()
    val patch = match.groupValues[3].toInt()
    val preChannel = match.groupValues[4]
    val preNumber = match.groupValues[5].toIntOrNull()
    require(major in 0..2099 && minor in 0..99 && patch in 0..99) {
        "Root VERSION '$version' components out of Android versionCode bounds"
    }
    val preOffset = when (preChannel) {
        "" -> 99
        "alpha" -> {
            require(preNumber != null && preNumber in 1..49) { "alpha pre-release must be 1..49" }
            preNumber
        }
        "beta" -> {
            require(preNumber != null && preNumber in 1..30) { "beta pre-release must be 1..30" }
            49 + preNumber
        }
        "rc" -> {
            require(preNumber != null && preNumber in 1..19) { "rc pre-release must be 1..19" }
            79 + preNumber
        }
        else -> error("Unsupported SemVer pre-release channel: $preChannel")
    }
    return major * 1_000_000 + minor * 10_000 + patch * 100 + preOffset
}

val appVersionCode = semverToAndroidVersionCode(appVersionName)

// Production Ed25519 knowledge-pack verifying key (PUBLIC by design — safe to
// commit here; the matching signing seed lives encrypted outside this
// repository and never enters repo history, CI, or agent sessions).
//
// AGENTS.md §4.2 Stop Gate #2: rotating or replacing this key requires an
// explicit human-approved PR plus an app update (docs/threat-model.md TM-02).
// The `sirkaf.kb.verifyingKeyHex` gradle property remains a mechanical hook,
// but the policy is that key changes land HERE through review.
val PRODUCTION_KB_VERIFYING_KEY_HEX =
    "1f5def318779737fa3f72bb2089d0598b6d472c393b6c334a29e5b10187f57cc"

// Configuration-time guard: a malformed pin (typo, wrong length, uppercase)
// must fail every Gradle invocation immediately instead of shipping an APK
// whose signed-pack import is silently broken.
require(PRODUCTION_KB_VERIFYING_KEY_HEX.matches(Regex("^[0-9a-f]{64}$"))) {
    "PRODUCTION_KB_VERIFYING_KEY_HEX must be exactly 64 lowercase hex characters " +
        "(AGENTS.md §4.2 Stop Gate #2)"
}

val kbVerifyingKeyHex = providers.gradleProperty("sirkaf.kb.verifyingKeyHex")
    .orElse(PRODUCTION_KB_VERIFYING_KEY_HEX)
    .get()
    .trim()
    .replace("\\", "\\\\")
    .replace("\"", "\\\"")

val generatedJniLibsOfflineDir = layout.buildDirectory.dir("generated/jniLibsOffline")
val generatedJniLibsStandardDir = layout.buildDirectory.dir("generated/jniLibsStandard")
val generatedAssetsDir = layout.buildDirectory.dir("generated/assets")
val standardRustTargetDir = repoRoot.resolve("target/android-standard")

val rustBuildInputs = listOf(
    fileTree(repoRoot.resolve("crates")) {
        include("**/*.rs", "**/Cargo.toml")
    },
    repoRoot.resolve("Cargo.toml"),
    repoRoot.resolve("Cargo.lock"),
    repoRoot.resolve(".cargo/config.toml"),
)

val buildRustNativeLibsOffline = tasks.register<Exec>("buildRustNativeLibsOffline") {
    group = "sirkaf"
    description = "Build dual-ABI sirkaf-ffi native libraries WITHOUT rag-https (offline flavor, minSdk 26)."
    workingDir = repoRoot
    commandLine(
        "cargo", "ndk",
        "-t", "arm64-v8a",
        "-t", "armeabi-v7a",
        "--platform", "26",
        "build", "--release", "-p", "sirkaf-ffi",
    )
    inputs.files(rustBuildInputs)
    outputs.dir(generatedJniLibsOfflineDir)
    doLast {
        val outRoot = generatedJniLibsOfflineDir.get().asFile
        copy {
            from(repoRoot.resolve("target/aarch64-linux-android/release/libsirkaf_ffi.so"))
            into(outRoot.resolve("arm64-v8a"))
        }
        copy {
            from(repoRoot.resolve("target/armv7-linux-androideabi/release/libsirkaf_ffi.so"))
            into(outRoot.resolve("armeabi-v7a"))
        }
    }
}

val buildRustNativeLibsStandard = tasks.register<Exec>("buildRustNativeLibsStandard") {
    group = "sirkaf"
    description = "Build dual-ABI sirkaf-ffi native libraries WITH rag-https (standard flavor, minSdk 26)."
    workingDir = repoRoot
    commandLine(
        "cargo", "ndk",
        "-t", "arm64-v8a",
        "-t", "armeabi-v7a",
        "--platform", "26",
        "build", "--release",
        "--target-dir", standardRustTargetDir.absolutePath,
        "-p", "sirkaf-ffi",
        "--features", "rag-https",
    )
    inputs.files(rustBuildInputs)
    outputs.dir(generatedJniLibsStandardDir)
    doLast {
        val outRoot = generatedJniLibsStandardDir.get().asFile
        copy {
            from(standardRustTargetDir.resolve("aarch64-linux-android/release/libsirkaf_ffi.so"))
            into(outRoot.resolve("arm64-v8a"))
        }
        copy {
            from(standardRustTargetDir.resolve("armv7-linux-androideabi/release/libsirkaf_ffi.so"))
            into(outRoot.resolve("armeabi-v7a"))
        }
    }
}

val generateSeedPack = tasks.register<Exec>("generateSeedPack") {
    group = "sirkaf"
    description = "Compile the deterministic offline seed knowledge pack into APK assets."
    workingDir = repoRoot
    val outputFile = layout.buildDirectory.file("generated/assets/seed.pack")
    val args = listOf(
        "cargo", "run", "--quiet", "-p", "sirkaf-kb-cli", "--",
        "build",
        "--input", "kb",
        "--output", outputFile.get().asFile.absolutePath,
        "--pack-version", "2",
        "--created-utc", "2026-12-20",
    )
    doFirst {
        outputFile.get().asFile.parentFile.mkdirs()
    }
    commandLine(args)
    inputs.files(
        fileTree(repoRoot.resolve("kb")),
        repoRoot.resolve("Cargo.toml"),
        repoRoot.resolve("Cargo.lock"),
    )
    inputs.files(
        fileTree(repoRoot.resolve("crates/sirkaf-kb")) { include("**/*.rs", "**/Cargo.toml") },
        fileTree(repoRoot.resolve("crates/sirkaf-kb-cli")) { include("**/*.rs", "**/Cargo.toml") },
        fileTree(repoRoot.resolve("crates/sirkaf-safety")) { include("**/*.rs", "**/Cargo.toml") },
    )
    outputs.file(outputFile)
}

tasks.named("preBuild") {
    dependsOn(generateSeedPack)
}

tasks.configureEach {
    if (name.startsWith("mergeOffline") && name.endsWith("JniLibFolders")) {
        dependsOn(buildRustNativeLibsOffline)
    } else if (name.startsWith("mergeStandard") && name.endsWith("JniLibFolders")) {
        dependsOn(buildRustNativeLibsStandard)
    }
}

android {
    namespace = "org.sirkaf.app"
    compileSdk = 36
    buildToolsVersion = "36.0.0"

    defaultConfig {
        applicationId = "org.sirkaf.app"
        minSdk = 26
        targetSdk = 36
        versionCode = appVersionCode
        versionName = appVersionName

        buildConfigField(
            "String",
            "SIRKAF_KB_VERIFYING_KEY_HEX",
            "\"$kbVerifyingKeyHex\"",
        )
    }

    flavorDimensions += "network"
    productFlavors {
        create("offline") {
            dimension = "network"
            // Air-gapped offline flavor: zero network permissions, zero rag-https code.
            buildConfigField("boolean", "RAG_HTTPS_ENABLED", "false")
        }
        create("standard") {
            dimension = "network"
            // Opt-in guarded RAG flavor: INTERNET permission only; AI disabled by default.
            buildConfigField("boolean", "RAG_HTTPS_ENABLED", "true")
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
        }
    }

    buildFeatures {
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "armeabi-v7a")
            isUniversalApk = false
        }
    }

    sourceSets {
        getByName("main") {
            assets.directories.add(generatedAssetsDir.get().asFile.absolutePath)
        }
        getByName("offline") {
            jniLibs.directories.add(generatedJniLibsOfflineDir.get().asFile.absolutePath)
        }
        getByName("standard") {
            jniLibs.directories.add(generatedJniLibsStandardDir.get().asFile.absolutePath)
        }
    }

    testOptions {
        unitTests.isReturnDefaultValues = true
    }
}

dependencies {
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    testImplementation("junit:junit:4.13.2")
}
