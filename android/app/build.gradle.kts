import java.io.File
import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.ksp)
    alias(libs.plugins.hilt)
}

android {
    namespace = "com.communitywatch.app"
    compileSdk = 37

    defaultConfig {
        applicationId = "com.communitywatch.app"
        minSdk = 26          // Android 8.0 - see REQUIREMENTS.md section NFR-7
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"

        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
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

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }

    packaging {
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

// ---------------------------------------------------------------------------
// Rust/UniFFI wiring (NEXT_STEPS.md section 9). Gated behind -PbuildRust so the
// UI-only app builds without the Android NDK / Rust Android targets:
//   gradlew :app:assembleDebug -PbuildRust=false
// Requires: rustup targets aarch64-linux-android + x86_64-linux-android,
// `cargo install cargo-ndk`, and an Android NDK (env ANDROID_NDK_HOME or under
// <sdk>/ndk). The UniFFI Kotlin bindings must exist once (scripts/gen-bindings.ps1).
// ---------------------------------------------------------------------------
val buildRust = (findProperty("buildRust") as String? ?: "true").toBoolean()

if (buildRust) {
    val repoRoot = rootProject.projectDir.parentFile

    val localProps = Properties().apply {
        val f = rootProject.file("local.properties")
        if (f.exists()) f.inputStream().use { load(it) }
    }
    val sdkDir: String? = localProps.getProperty("sdk.dir")
        ?: System.getenv("ANDROID_HOME")
        ?: System.getenv("ANDROID_SDK_ROOT")

    val ndkDir: File? = run {
        val envNdk = System.getenv("ANDROID_NDK_HOME") ?: System.getenv("ANDROID_NDK_ROOT")
        when {
            envNdk != null -> File(envNdk)
            sdkDir != null -> File(sdkDir, "ndk").listFiles()
                ?.filter { it.isDirectory }?.maxByOrNull { it.name }
            else -> null
        }
    }

    val buildRustCore = tasks.register<Exec>("buildRustCore") {
        group = "build"
        description = "Cross-compiles the Rust UniFFI cdylib for Android (arm64-v8a + x86_64)."
        workingDir = repoRoot
        if (ndkDir != null) {
            environment("ANDROID_NDK_HOME", ndkDir.absolutePath)
            environment("ANDROID_NDK_ROOT", ndkDir.absolutePath)
        }
        commandLine(
            "cargo", "ndk",
            "-t", "arm64-v8a", "-t", "x86_64",
            "-o", file("src/main/jniLibs").absolutePath,
            "build", "--release", "-p", "communitywatch-ffi",
        )
    }
    tasks.matching { it.name == "preBuild" }.configureEach {
        dependsOn(buildRustCore)
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.activity.compose)
    implementation(libs.kotlinx.coroutines.android)

    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.ui.graphics)
    implementation(libs.compose.ui.tooling.preview)
    implementation(libs.compose.material3)
    implementation(libs.compose.material.icons.extended)
    debugImplementation(libs.compose.ui.tooling)

    implementation(libs.hilt.android)
    ksp(libs.hilt.compiler)
    implementation(libs.hilt.navigation.compose)

    implementation(libs.room.runtime)
    implementation(libs.room.ktx)
    ksp(libs.room.compiler)

    implementation(libs.datastore.preferences)
    implementation(libs.maplibre)

    // JNA AAR bundles libjnidispatch.so for Android ABIs (the plain JAR does not).
    implementation("net.java.dev.jna:jna:${libs.versions.jna.get()}@aar")

    testImplementation(libs.junit)

    androidTestImplementation(libs.androidx.test.ext.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(platform(libs.compose.bom))
    androidTestImplementation(libs.compose.ui.test.junit4)
    debugImplementation(libs.compose.ui.test.manifest)
}