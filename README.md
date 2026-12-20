<p align="center">
  <a href="README.md"><strong>English</strong></a> | <a href="README.ru.md"><strong>Русский</strong></a>
</p>

# Clawd for Android

The same pixel pet as the Windows desktop version — but **without AI and without network**. The manifest does not even request the `INTERNET` permission, so the app physically cannot send anything anywhere.

A tiny pixel creature that lives on top of your Android screen: it walks around, sleeps, dreams, reacts to taps, can be petted, dragged, and flung across the display. It also **dances to your music**, reacts to charging, headphones and incoming notifications, and can be raised as a **tamagotchi** with a life counter and 10 mini-games.

Since v1.5.0 all of the app's logic lives in a **Rust core** (`rust/clawd-core`, UniFFI + JNA): the overlay brain, animator, reactions, phrases, UI strings, sprite data, tamagotchi decay, game rewards and the logic of all 10 mini-games. Kotlin is only the thin Android shell the platform requires — activities, overlay windows, services, receivers and preferences storage. Production code today: **Rust 5 543 lines vs Kotlin shell 4 065 lines** (tests excluded; the generated UniFFI bindings are machine output and are not counted).

## Features

- **Lives on top of every app** — a system overlay window backed by a foreground service.
- **Only the pet itself is touchable.** The interactive window is sized exactly to the sprite body (≈220×151 px); the speech bubble and particles live in a separate window with `FLAG_NOT_TOUCHABLE`. Taps on YouTube, icons, and everything underneath go to that app, never to the pet.
- **Tap** — the pet hops and replies; a quick second tap is a double jump with sparks; 4 quick taps in a row makes it offended.
- **Long press** — you are petting it: hearts appear.
- **8 taps in a row** — the pet gets fed up, **dissolves into pixels right where it stands** (it does not fly away), hides for 20 seconds, then reassembles itself out of pixels.
- **Drag** — move the pet with your finger; a fast swipe flings it across the whole screen, bouncing off walls and floor.
- **Sleep** — after N minutes without attention (configurable: 1 / 3 / 10 minutes, or never) it falls asleep and **evaporates into pixels**. While asleep it emits floating "Z"s and shows dream thoughts ("I dream of a sea of pixels…"). A tap reassembles it.
- **Reacts to the world around it** — joy at the charger and at 100% battery, a hop for incoming notifications, a reaction to wired/wireless headsets, morning/night greetings.
- **Dances to music** — while a track is playing (Spotify, YouTube Music, anything) the pet bounces on the beat, waves its arms and blushes; on pause it stops. Detected via `AudioManager.isMusicActive`, so system sounds and ringtones are ignored. Toggle: "Dances to music", **on by default**.
- **Tamagotchi mode** — a second screen with a full life cycle: mood, food, energy and health meters, feeding, playing, sleeping, death by neglect, and **10 mini-games** (Catch me, Cups, Simon, Still time, Aim, Beat, Moment, Mirror, Jump, Pairs) whose logic and rewards live in the Rust core. Reviving needs a secret code; only its SHA-256 hashes are stored, in Rust.
- **Pixel sprite 1:1 with the desktop version**: paws, arms, eyes, blush, squash-and-stretch — the sprite data and body geometry are Rust tables.
- **2 languages** for phrases and the whole UI: RU / EN (UI strings are a Rust table too).
- **4 sizes and 9 colors** (Orange, Mint, Lavender, Sky, Pink, Graphite, Terracotta, Teal, Magma) with a live animated preview in the settings.
- **Toggles** — "Wanders around" (off by default, saves battery), "Talks", "Gravity", "Dances to music".
- **Position is remembered**; the pet never climbs onto the launcher dock or the navigation bar. The "Reset position" button returns it to the corner.
- **Keeps working with the screen off** (mirroring via `scrcpy`): the pet stays visible in the mirror window but does not waste battery wandering — the Rust brain is event-driven and draws zero frames with the screen off.
- **"Hide" button** removes the pet from the screen without stopping the service; bring it back from the notification.
- **Home-screen widget** with the tamagotchi state and a feed button.
- **Dark interface and dark speech bubbles**, with its own pixel launcher icon and notification icon.
- **Animations 1:1 with the desktop version**: body tilt in flight and while dragging, stretch on jump, pulse while being petted, 7 Hz walk cycle, 5 Hz arm wave — all computed by the Rust animator/preview.

## Architecture

Two layers:

| Layer | Where | Responsibility |
| --- | --- | --- |
| Rust core | `rust/clawd-core` (UniFFI → JNA) | Everything that is logic or data: overlay brain (states, physics, touch), animator, reactions with cooldowns, phrases RU/EN, UI strings RU/EN, sound specs, wallpaper palette math, sprite palettes/geometry/patterns, tamagotchi decay and actions, per-game rewards, all 10 mini-game logics, revival-code hashes |
| Kotlin shell | `app/src/main/java/com/clawd/pet` | Only what Android forces into JVM/Kotlin: activities (settings and tamagotchi views), the two overlay windows and canvas drawing of Rust frames, foreground service, boot/widget/notification receivers, `SharedPreferences` IO, wallpaper bitmap sampling, sound playback |

Kotlin cannot be removed entirely: Android instantiates manifest components (`Activity`, `Service`, `BroadcastReceiver`, `AppWidgetProvider`, `NotificationListenerService`) as JVM classes by name, and UniFFI's Android bindings are Kotlin. The shell therefore stays — but it holds no duplicated logic: if the Rust core is unavailable, features degrade instead of falling back to parallel Kotlin implementations.

The overlay itself is unchanged and still two windows:

| Layer | Window | Flags | Purpose |
| --- | --- | --- | --- |
| Visual | `view` | `NOT_TOUCHABLE`, `NOT_FOCUSABLE`, `NOT_TOUCH_MODAL`, alpha 0.8 | Speech bubble, dream bubbles, particles (hearts, sparks, "Z") |
| Interactive | `hitView` | `NOT_FOCUSABLE`, `NOT_TOUCH_MODAL` | Sprite body, receives touch events |

Both windows are `TYPE_APPLICATION_OVERLAY` with `FLAG_LAYOUT_NO_LIMITS` and `LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS`, so the pet can be positioned across cutouts and the full screen. The hit window is re-sized every frame to the pet's drawn geometry from the Rust brain.

### State machine

The pet brain (`overlay_brain` in Rust) runs: `idle`, `walk`, `sleep`, `fly`, `drag`, `pet`, `flee`. Transitions are driven by touch gestures, timers, and system broadcasts forwarded by the Kotlin service; every state has its own tick rate, and reactions are event-driven with a 30-second per-event cooldown instead of polling.

### Sleep and dissolve

Sleeping is not a hidden sprite — the body is genuinely **dissolved cell by cell**. A deterministic per-cell hash decides the order in which pixels evaporate, so the effect is identical every time. The same hash drives the reassembly when the pet wakes up.

### Music detection

`PetService` polls `AudioManager.isMusicActive` once per second — the only poll in the app, and it runs **only while the dance toggle is on**. When the state flips, the Rust brain is told to start or stop dancing. A dancing pet hops on a 560 ms beat, waves its arms and blushes; the sleep timeout and gravity are suspended while it dances.

### Tamagotchi

State lives in `SharedPreferences`; decay is computed from real time by the Rust core, so the pet keeps aging even while the screen is closed:

- Four stats — mood, food, energy, health — each on a 0..10 scale.
- Every 20 minutes of real time the first three drop by one (mood twice as fast when health is low); health follows hunger/energy.
- While sleeping, energy regenerates instead.
- 24 hours without care resets mood/food/energy — sleeping does not save the pet.
- **Reviving requires a code.** Only SHA-256 hashes are stored (in Rust, `secret_hash_for`), never the codes themselves; the riddle is in the app's own hint.

## Modules

### Rust core (`rust/clawd-core/src`)

| File | Purpose |
| --- | --- |
| `overlay_brain.rs` | Overlay simulation: states, physics, touch/drag/fling, particles, hit geometry |
| `anim.rs` / `preview.rs` | Clip animator and settings-preview animation |
| `reactions.rs` | Event → clip mapping with per-event cooldown |
| `phrases.rs` | Pet dialogue RU/EN: greetings, dreams, reactions, care/remind lines |
| `ui_strings.rs` | UI strings RU/EN (all labels of both screens) |
| `sprite_data.rs` / `sprite_body.rs` | Palettes, sizes, particle patterns; body cell geometry from params |
| `tg.rs` / `tg_actions.rs` | Tamagotchi decay, care actions, per-game rewards (`game_result`) |
| `games_*.rs` | Logic of the 10 mini-games (catch, cups, simon, hold, aim, beat, moment, mirror, jump, pairs) |
| `wallpaper.rs` / `sounds.rs` | Dominant-color bucketing; chirp/purr/munch tone specs |
| `secret.rs` | SHA-256 hashes of the revival codes (no plaintext secrets) |
| `ffi.rs` | UniFFI boundary: handles and functions exposed to Kotlin |

### Kotlin shell (`app/src/main/java/com/clawd/pet`)

| File | Purpose |
| --- | --- |
| `MainActivity.kt` | Settings screen: language, size, color, sleep timer, toggles, permission shortcuts, live preview, start / stop / hide / reset |
| `TamagotchiActivity.kt` | Tamagotchi screen: stat meters, action buttons, 10 game dialogs (logic in Rust handles) |
| `PetService.kt` | Foreground service, notification (acts as a pseudo-tray), screen/battery/headset/music event sources |
| `PetOverlay.kt` | Overlay windows, Choreographer loop, canvas drawing of Rust frames, touch forwarding to the brain |
| `PetPreviewView.kt` | Animated pet preview in the settings and tamagotchi screens |
| `PetWidgetProvider.kt` | Home-screen widget: tamagotchi state + feed button |
| `PetNotificationListener.kt` | Forwards posted notifications to the service as a pet reaction |
| `BootReceiver.kt` | Restores the pet after device reboot when it was not stopped by the user |
| `Prefs.kt` | `SharedPreferences` wrapper for all settings, the saved position, and the tamagotchi state |
| `RustCore.kt` | Facade over the UniFFI bindings with graceful fallbacks |
| `I18n.kt` / `Tg.kt` | Thin delegates: UI strings and tamagotchi accessors backed by Rust |
| `PetSounds.kt` / `WallpaperPalette.kt` | Sound playback of Rust tone specs; wallpaper bitmap sampling for the Rust palette math |

## Tech stack

| Component | Version |
| --- | --- |
| Rust core | UniFFI 0.29.5 bindings over JNA 5.19.1 |
| Kotlin shell | 2.0.20 (Android-required glue only) |
| Android Gradle Plugin | 8.6.1 |
| Gradle | 8.9 |
| JDK | 17 |
| compileSdk / targetSdk | 35 |
| minSdk | 26 (Android 8.0) |
| UI | Android Views + XML layouts, no Compose |
| Rendering | `Canvas` drawing of Rust-computed rects, no game engine, no spritesheets |
| Dependencies | JNA + androidx.annotation only; everything else is hand-written |

## Permissions

| Permission | Why |
| --- | --- |
| `SYSTEM_ALERT_WINDOW` | Draw the pet over other apps |
| `FOREGROUND_SERVICE` + `FOREGROUND_SERVICE_SPECIAL_USE` | Keep the overlay alive; declared as `specialUse` with the subtype "floating desktop pet overlay" |
| `POST_NOTIFICATIONS` | The notification that acts as a pseudo-tray (Android 13+) |
| `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` | Optional white-list entry so OEMs do not kill the service |
| `RECEIVE_BOOT_COMPLETED` | Bring the pet back after reboot |

**`INTERNET` is deliberately absent.** There is no network code in the project.

## Releases

Prebuilt APKs live in [Releases](https://github.com/bmarcnhii1-max/clawd-android/releases).

| Version | Contents |
| --- | --- |
| [v1.5.0](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.5.0) | `app-release.apk` — signed/minified release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.4.2](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.4.2) | `clawd-1.4.2-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.4.1](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.4.1) | `clawd-1.4.1-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.4.0](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.4.0) | `clawd-1.4.0-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.3.7](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.3.7) | `clawd-1.3.7-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.3.6](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.3.6) | `clawd-1.3.6-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.3.4](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.3.4) | `clawd-1.3.4-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.3.3](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.3.3) | `clawd-1.3.3-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.3.5](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.3.5) | `app-debug.apk` — debug build |
| [v1.3.2](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.3.2) | `clawd-1.3.2-release.apk` — signed release build (Clawd Pet key); `app-debug.apk` — debug build |
| [v1.0](https://github.com/bmarcnhii1-max/clawd-android/releases/tag/v1.0) | `app-debug.apk` — debug build (debug signing key) |

Install: download `app-debug.apk`, allow installation from unknown sources, open the file → grant the app the "display over other apps" permission → **"Start pet"**.

## Building

Prerequisites: JDK 17, Android SDK 35 + an NDK, Rust with `aarch64-linux-android` and `x86_64-linux-android` targets and `cargo-ndk` (`rustup target add aarch64-linux-android x86_64-linux-android && cargo install cargo-ndk`).

One command (Windows/PowerShell) — Rust tests, native rebuild, APK:

```powershell
./build.ps1
```

Or step by step:

```powershell
cargo test --manifest-path rust/clawd-core/Cargo.toml   # Rust core tests
./rust/build-android.ps1                                # .so for arm64-v8a + x86_64 and UniFFI Kotlin bindings
./gradlew.bat :app:assembleDebug                        # debug APK (applicationId com.clawd.pet.debug)
./gradlew.bat :app:assembleRelease                      # signed/minified release APK
```

The `.so` libraries in `app/src/main/jniLibs/` are committed to the repo and are the release artifacts CI links against — rebuild and commit them after any Rust change. In Android Studio (Ladybug+, SDK 35) just open the project and use **Build → Build APK(s)**; note the Gradle build uses the committed `.so`, so run `./rust/build-android.ps1` first after touching Rust code.

### Continuous integration

`.github/workflows/build-apk.yml` (JDK 17, Gradle 8.9, SDK 35):

- runs `cargo test` for the Rust core first (fail-fast);
- **any `v*` tag** → builds the APK (signed release when signing secrets are configured, debug otherwise) and publishes it as a GitHub release;
- **Actions → Build APK** → manual run of the same build, with the APK as a downloadable artifact.

## First run

1. In the app: **"Allow display over other apps"** → opens the system permission screen.
2. Tap **"Disable battery optimization"** — otherwise OEMs (Xiaomi, Huawei, etc.) will kill the service.
3. Pick language / size / color / toggles → **"Start pet"**.
4. The notification works as a pseudo-tray: use it to hide or show the pet.
5. Open **"Tamagotchi"** from the settings to start raising the pet.

## Project structure

```
clawd-android/
├── build.ps1                         # one-command build: cargo test + native + gradle
├── rust/
│   ├── build-android.ps1             # rebuild .so (arm64-v8a, x86_64) and UniFFI bindings
│   ├── HANDOFF.md                    # current state of the Rust core
│   └── clawd-core/                   # the Rust core (all logic and data)
│       └── src/                      # overlay brain, games, phrases, ui strings, tg, ffi...
├── settings.gradle.kts / build.gradle.kts / gradle.properties
├── gradle/wrapper/gradle-wrapper.properties
└── app/
    ├── build.gradle.kts              # JNA + annotation deps only
    └── src/main/
        ├── AndroidManifest.xml       # SYSTEM_ALERT_WINDOW + FGS specialUse, no INTERNET
        ├── jniLibs/                  # committed libclawd_core.so (arm64-v8a, x86_64)
        ├── java/com/clawd/pet/       # Kotlin shell: activities, service, overlay, widget
        │   └── rust/                 # generated UniFFI bindings (do not edit by hand)
        └── res/                      # dark layout, drawables, PNG icons, adaptive icon
```

## Possible next steps

- **Live-wallpaper variant** (pet as the wallpaper) — no overlay permission needed.
- **More sprite animations** — the pixel grid makes new poses cheap to add.
- **Per-pet personality** — a small local profile (name, favorite color) stored next to the tamagotchi state.

The desktop version has an optional AI chat layer. **This port deliberately does not**: an offline, zero-network pet is the whole point, and the manifest does not even request `INTERNET`.

## License

Licensed under the ApacheNC License, Version 1.0 (Apache-2.0 + No Anthropic).
See [LICENSE](LICENSE).