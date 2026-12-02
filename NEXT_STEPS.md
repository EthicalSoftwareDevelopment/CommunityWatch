# CommunityWatch — Next Steps

**Status:** the Android app **builds, runs on the emulator, and the Rust UniFFI
core is wired and verified on-device** (node start/listen/stop + crypto round-trip
pass as instrumented tests). Remaining: the Android CI job and the panic-button
caption; UI screens beyond the single home view.

---

## 1. What was done

- Added and committed the **Gradle wrapper** (Gradle **9.9.3**), checksum verified.
- Modernized the build onto the installed **JDK 25**: AGP **9.5.3**, Kotlin
  **2.4.21**, KSP **2.3.14**, Compose BOM **2026.09.00**, Hilt **2.60.1**,
  `compileSdk`/`targetSdk` = **37**, `minSdk` = 26.
- Adopted **AGP 9 built-in Kotlin** (no `org.jetbrains.kotlin.android`); kept the
  **Compose Compiler** plugin.
- **Wired the Rust FFI** (NDK **r27d** `27.3.13750724` + `cargo-ndk` 4.1.2 +
  rust targets `aarch64-linux-android`, `x86_64-linux-android`):
  - `buildRustCore` Gradle task cross-compiles `communitywatch-ffi` for
    `arm64-v8a` + `x86_64` and copies the `.so` into `jniLibs/`.
  - Gated by `-PbuildRust` (default `true`); `-PbuildRust=false` builds the
    UI-only app with no NDK.
  - The NDK is auto-located from `local.properties` `sdk.dir` + `<sdk>/ndk` (or
    `ANDROID_NDK_HOME`).
- Added an **instrumented FFI test** (`SuburbNodeFfiTest`) and switched JNA to the
  **AAR** so Android gets `libjnidispatch.so`.
- Created `android/local.properties` (git-ignored).

## 2. Verified

| Check | Result |
|-------|--------|
| `gradlew :app:assembleDebug` (buildRust default) | **BUILD SUCCESSFUL** (~4 min cold) |
| `gradlew :app:assembleDebug -PbuildRust=false` | **BUILD SUCCESSFUL** (no NDK) |
| APK native libs | `libcommunitywatch_ffi.so`, `libjnidispatch.so`, `libif_watch.so`, ... for `arm64-v8a` + `x86_64` |
| `gradlew :app:connectedDebugAndroidTest` | **2 tests, 0 failures** on `emulator-5554` |
| FFI start/listen/stop | pass |
| Alert sign + verify round-trip | pass |

## 3. Working version matrix (this machine, Dec 2026)

| Component | Version |
|-----------|---------|
| Gradle | 9.9.3 |
| Android Gradle Plugin | 9.5.3 |
| Kotlin (built-in via AGP) | 2.4.21 |
| KSP | 2.3.14 |
| Compose BOM | 2026.09.00 (Compose 1.12.1) |
| Hilt | 2.60.1 |
| coroutines | 1.11.0 |
| core-ktx / lifecycle / activity-compose | 1.19.1 / 2.11.1 / 1.13.0 |
| room / datastore | 2.8.5 / 1.3.0 |
| MapLibre / JNA | 13.8.0 / 5.19.1 (aar) |
| androidx.test ext-junit / runner | 1.3.0 / 1.7.0 |
| JDK | 25 (Temurin) |
| NDK | r27d (27.3.13750724) |
| compileSdk / targetSdk / minSdk | 37 / 37 / 26 |

## 4. Gotchas discovered (so they are not re-hit)

- **AGP 9 has built-in Kotlin.** Applying `org.jetbrains.kotlin.android` fails.
  Keep the **Compose Compiler** plugin or Compose will not compile.
- **Kotlin DSL shadowing.** `java.util.Properties` / `java.io.File` break inside
  the script (`java` is the Java extension); add `import java.util.Properties` /
  `import java.io.File`. `file(a, b)` is not a valid overload — use `File(a, b)`.
- **Hilt 2.60.1 metadata cap.** Kotlin 2.5.0 emits metadata v2.5.0 but Hilt only
  supports v2.4.0 → pin Kotlin **2.4.21**.
- **Compose BOM vs compileSdk.** BOM 2026.12.00 (Compose 1.13.1) wants
  compileSdk 37.1; only platform 37.0 is installed → pin BOM **2026.09.00**.
- **JNA needs the AAR on Android.** `net.java.dev.jna:jna` (JAR) lacks
  `libjnidispatch.so`; use `@aar` or the FFI throws `UnsatisfiedLinkError`.
- **cmd.exe redirection** is needed to capture Gradle output cleanly.

## 5. Remaining work

1. **CI job.** Enable/fix the commented `android` job in `.github/workflows/ci.yml`
   (setup-java 17, setup-android, NDK, cargo-ndk, `gen-bindings`, `assembleDebug`,
   `connectedDebugAndroidTest`).
2. **Honest UI caption.** `res/values/strings.xml` `panic_hint` says "Press and
   hold to alert your suburb", which implies the button works.
3. **UI / design work** (in progress): the home screen is the only view; the
   panic-button action is a no-op. Map / feed / patrol screens are unimplemented.

## 6. How to build & run

```
cd android
gradlew :app:assembleDebug                       # full build incl. Rust .so
gradlew :app:assembleDebug -PbuildRust=false     # UI-only (no NDK)
gradlew :app:installDebug                        # install to running emulator/device
gradlew :app:connectedDebugAndroidTest           # run on-device tests
```

Emulator AVD used here: `Medium_Phone_API_37.0` (x86_64).
---

## 7. UI (current)

Tabbed Material 3 shell (`ui/CommunityWatchApp.kt`) with three tabs:

- **Home** (`ui/HomeScreen.kt`) — `TopAppBar`, demo banner, **P2P node status
  chip** (offline / online / starting / error), strong-red circular **PANIC**
  button (warning icon above the label), honest caption "Demo only — no alert is
  sent yet."
- **Forum** (`ui/ForumScreen.kt`) — suburb chat: post cards + message input.
  In-memory only; real GossipSub wiring comes later.
- **Map** (`ui/MapScreen.kt`) — MapLibre via the OpenFreeMap "liberty" style
  (no API key), centred on Johannesburg; **tap to drop a crime pin** (rendered
  with a GeoJSON source + circle layer).

Screenshots: `android/tab-home.png`, `android/tab-forum.png`, `android/tab-map.png`.

Notes / gotchas:

- MapLibre requires `MapLibre.getInstance(this)` in `Application.onCreate` before
  any `MapView` is created, or it throws `MapLibreConfigurationException`.
- MapLibre demotiles are world-only; use a detailed style (OpenFreeMap) for
  street-level suburb maps.

### Iterating on the UI

```
cd android
gradlew :app:assembleDebug -PbuildRust=false     # fast UI-only build
gradlew :app:installDebug  -PbuildRust=false
adb exec-out screencap -p > shot.png             # capture the current screen
```

Still TODO: wire the panic button to the FFI alert publish; move the forum/map
onto real data; add Compose UI tests.