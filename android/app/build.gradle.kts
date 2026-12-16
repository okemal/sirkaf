import org.gradle.api.tasks.Exec

plugins {
    id("com.android.application")
}

val repoRoot = rootProject.projectDir.parentFile
val kbVerifyingKeyHex = providers.gradleProperty("sirkaf.kb.verifyingKeyHex")
    .orElse("")
    .get()
    .trim()
    .replace("\\", "\\\\")
    .replace("\"", "\\\"")

val generatedJniLibsDir = layout.buildDirectory.dir("generated/jniLibs")
val generatedAssetsDir = layout.buildDirectory.dir("generated/assets")

val buildRustNativeLibs = tasks.register<Exec>("buildRustNativeLibs") {
    group = "sirkaf"
    description = "Build dual-ABI sirkaf-ffi native libraries with the offline feature set (minSdk 26)."
    workingDir = repoRoot
    commandLine(
        "cargo", "ndk",
        "-t", "arm64-v8a",
        "-t", "armeabi-v7a",
        "--platform", "26",
        "build", "--release", "-p", "sirkaf-ffi",
    )
    inputs.files(
        fileTree(repoRoot.resolve("crates")) {
            include("**/*.rs", "**/Cargo.toml")
        },
        repoRoot.resolve("Cargo.toml"),
        repoRoot.resolve("Cargo.lock"),
        repoRoot.resolve(".cargo/config.toml"),
    )
    outputs.dir(generatedJniLibsDir)
    doLast {
        val outRoot = generatedJniLibsDir.get().asFile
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
        "--pack-version", "1",
        "--created-utc", "2026-12-16",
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
    dependsOn(buildRustNativeLibs, generateSeedPack)
}

android {
    namespace = "org.sirkaf.app"
    compileSdk = 36
    buildToolsVersion = "36.0.0"

    defaultConfig {
        applicationId = "org.sirkaf.app"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0-alpha"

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
            // Phase 3 offline MVP intentionally declares zero network permissions.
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
            jniLibs.directories.add(generatedJniLibsDir.get().asFile.absolutePath)
            assets.directories.add(generatedAssetsDir.get().asFile.absolutePath)
        }
    }

    testOptions {
        unitTests.isReturnDefaultValues = true
    }
}

dependencies {
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
    testImplementation("junit:junit:4.13.2")
}
