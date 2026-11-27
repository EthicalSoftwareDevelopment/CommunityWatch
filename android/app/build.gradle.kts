plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.ksp)
    alias(libs.plugins.hilt)
}

android {
    namespace = "com.communitywatch.app"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.communitywatch.app"
        minSdk = 26          // Android 8.0 — see REQUIREMENTS.md §NFR-7
        targetSdk = 34
        versionCode = 1
        versionName = "0.1.0"

        // Populated by the UniFFI bindgen step (Phase 0, task 0.4).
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

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
    }

    packaging {
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
}

// ---------------------------------------------------------------------------
// Rust/UniFFI wiring (Phase 0, tasks 0.4–0.5).
//
// Uncomment once the Gradle wrapper and NDK are installed. The task compiles the
// Rust core for each ABI and drops the resulting .so files into jniLibs; Kotlin
// bindings are generated into the ignored `uniffi/` package.
// ---------------------------------------------------------------------------
// val rustTargets = mapOf("arm64-v8a" to "aarch64-linux-android", "x86_64" to "x86_64-linux-android")
// tasks.register("buildRustCore") {
//     doLast {
//         rustTargets.forEach { (abi, target) ->
//             exec {
//                 workingDir = rootProject.file("../rust")
//                 commandLine("cargo", "ndk", "-t", abi, "-o",
//                     "app/src/main/jniLibs", "build", "--release", "-p", "communitywatch-core")
//             }
//         }
//     }
// }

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

    // UniFFI-generated bindings depend on JNA.
    implementation(libs.jna)

    testImplementation(libs.junit)
}
