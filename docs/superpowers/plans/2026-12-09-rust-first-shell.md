# Rust-First Kotlin Shell Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> Execution method for this session: native inline (user supplied the task and chose the approach in question tool).

**Goal:** Move every remaining piece of logic out of Kotlin into the Rust core; Kotlin keeps only Android-bound shell (windows, views, services, receivers, SharedPreferences IO, bitmap sampling, sound playback). Update build and README to match; delete `unslop-audit/` from the repo.

**Architecture:** Rust core gains UI-string tables, secret hashes, `tg_worst`/`tg_max`, and one `game_result` FFI that applies per-game stat deltas. Kotlin `I18n`/`Tg`/`Secret` become thin delegates through `RustCore`; duplicate Kotlin decay fallback is deleted (Rust is the single source of truth, `.so` ships in the APK). Build gains a one-command root `build.ps1` and a CI `cargo test` step.

**Tech Stack:** Rust (UniFFI 0.29.5, JNA), Kotlin Android shell (unchanged Gradle), PowerShell build scripts.

**Spec:** `docs/superpowers/specs/2026-12-09-rust-first-shell-design.md`

## Global Constraints

- Android requires JVM classes for manifest components (MainActivity, TamagotchiActivity, PetService, PetNotificationListener, BootReceiver, PetWidgetProvider); those stay as thin Kotlin shell classes. Pure-zero-JVM is impossible on this platform.
- UniFFI 0.29.5 bindgen languages are kotlin/swift/python/ruby only (verified via `--help`); no Java conversion.
- App version stays 1.5.0 (versionCode 16) until the user asks for a release.
- String values RU/EN must be byte-identical to current `I18n.kt` values, except `tg_hint` which is updated to reference the Rust core instead of `Secret.kt`.
- Secret hashes must stay byte-identical (stored user progress depends on them).
- No `!` in UI copy (project unslop rule); sentence case.

## Review Focus

- RU/EN key parity: a key present in RU but missing in EN makes `ti[key] as String` throw NPE in the UI. Test: equal key sets.
- Game reward deltas: a wrong sign/clamp in `game_result` silently corrupts tamagotchi stats. Test: table of all 10 games x won/lost expected stats.
- Secret hash regression: wrong hash breaks the life-revive code for existing users. Test: exact hash constants for lives 2/3/4.
- `ui_entries` ordering/types: list entries (`sizes`, `colors`) must return `List<String>`, string entries `String`; swapped types crash casts in MainActivity.
- Decay fallback removal: if Rust decay returns null the state must stay unchanged (no partial writes). Covered by existing decay tests; Kotlin side must not write on null.

---

### Task 1: Rust core additions (ui_strings, secret, tg_worst, game_result)

**Files:**
- Create: `rust/clawd-core/src/ui_strings.rs`
- Modify: `rust/clawd-core/src/lib.rs` (mod + pub use)
- Modify: `rust/clawd-core/src/ffi.rs` (`ui_entries`, `secret_hash_for`, `tg_worst`, `tg_max`, `game_result`)
- Modify: `rust/clawd-core/src/tg_actions.rs` (`game_result` logic + tests) or tg.rs if that fits better
- Test: inside the Rust files (`#[cfg(test)]`)

**Interfaces:**
- Produces: `UiEntry { key: String, value: String, items: Vec<String> }` (UniFFI record; string entries have empty `items`, list entries have empty `value`)
- Produces: `ui_entries(lang: String) -> Vec<UiEntry>` (unknown lang -> RU table, mirroring Kotlin `t()` fallback)
- Produces: `secret_hash_for(lives: i32) -> String` (lives>=4 -> LIFE4, ==3 -> LIFE3, else LIFE2; same hex constants as Secret.kt)
- Produces: `tg_worst(hunger: i32, mood: i32, energy: i32, health: i32) -> i32`, `tg_max() -> i32` (=10)
- Produces: `game_result(snapshot: TgSnapshot, game: String, won: bool, now_ms: i64) -> TgSnapshot` — games: catch, cups, simon, hold, aim, beat, moment, mirror, jump, pairs. Deltas read from current TamagotchiActivity finish() sites (lines ~365, 449, 511, 614, 692, 772, 850, 953, 1033, 1165) before encoding; clamp 0..=10; preserve sleeping/alive/last_care; set updated_at = now_ms (verify per-site in current code).

- [ ] Step 1: Read each game finish() context in TamagotchiActivity.kt and record exact deltas per game x won/lost (including tgUpdatedAt writes).
- [ ] Step 2: Generate `ui_strings.rs` from I18n.kt by script (122 keys/lang + sizes/colors lists), fix escaping, update `tg_hint` text in both languages.
- [ ] Step 3: Write failing tests: RU/EN key parity, sizes len 4, colors len 9, secret hashes exact, tg_worst basic, game_result table for all games.
- [ ] Step 4: Implement ffi.rs exports + logic; run `cargo test` — all pass.
- [ ] Step 5: Commit.

### Task 2: Rebuild native lib and bindings

**Files:**
- Regenerate: `app/src/main/java/com/clawd/pet/rust/clawd_core.kt`, `app/src/main/jniLibs/*/libclawd_core.so`

- [ ] Step 1: Run `./rust/build-android.ps1`.
- [ ] Step 2: Verify generated bindings contain UiEntry, uiEntries, secretHashFor, tgWorst, tgMax, gameResult.
- [ ] Step 3: Commit with Task 3 (bindings + .so together).

### Task 3: Kotlin slimming

**Files:**
- Modify: `RustCore.kt` (wrappers: uiEntries, secretHashFor, tgWorst, tgMax, gameResult)
- Rewrite: `I18n.kt` (thin delegate; `t()` builds/caches Map from Rust entries; `str`/`list` keep signatures and fallbacks)
- Delete: `Secret.kt`
- Modify: `Tg.kt` (delete applyDecayKotlin fallback and DECAY_MS/SLEEP_REGEN_MS/NEGLECT_MS if unused; keep `MAX` const = RustCore.tgMax() fallback 10; `worst(prefs)` delegates to RustCore.tgWorst)
- Modify: `TamagotchiActivity.kt` (game finish sites call RustCore.gameResult + prefs.batchTg; secret check uses RustCore.secretHashFor; feed button uses RustCore.applyTgAction if it currently hardcodes deltas)
- Modify: `PetService.kt` only if Tg.worst signature changes (keep signature — no change expected)

**Interfaces:**
- Consumes: Task 1/2 FFI signatures above.
- Keeps: `I18n.t(String): Map<String, Any>`, `I18n.str(String,String): String`, `I18n.list(String,String): List<String>`, `Tg.MAX`, `Tg.applyDecay(Prefs)`, `Tg.worst(Prefs)` — all existing call sites unchanged.

- [ ] Step 1: Add RustCore wrappers.
- [ ] Step 2: Rewrite I18n.kt thin; delete Secret.kt; fix the one Secret call site.
- [ ] Step 3: Slim Tg.kt (no fallback decay; null result = no writes).
- [ ] Step 4: Replace game-finish stat deltas with RustCore.gameResult calls.
- [ ] Step 5: `:app:assembleDebug` succeeds; commit.

### Task 4: Build system and repo cleanup

**Files:**
- Create: `build.ps1` (root): cargo test -> build-android.ps1 -> gradle assembleDebug
- Modify: `.github/workflows/build-apk.yml` (add Rust toolchain + `cargo test` step before Gradle build; APK still from committed .so, comment why)
- Modify: `.gitignore` (add `unslop-audit/`)
- Delete: `unslop-audit/` (git rm -r; local folder may stay untracked/ignored)

- [ ] Step 1: Write build.ps1; dry-check syntax by running cargo test portion or full script during verification.
- [ ] Step 2: Patch CI workflow (YAML care: keep existing steps intact, insert one step).
- [ ] Step 3: git rm unslop-audit from index; update .gitignore.
- [ ] Step 4: Commit.

### Task 5: README and handoff

**Files:**
- Modify: `README.md`, `README.ru.md` (architecture = Rust core + thin Kotlin shell required by Android; build commands incl. root build.ps1; current code counts; remove stale claims that Kotlin holds logic)
- Modify: `rust/HANDOFF.md` (counts, version, what moved in this pass)

- [ ] Step 1: Rewrite architecture/build sections in both READMEs (keep download table v1.5.0).
- [ ] Step 2: Measure final Rust/Kotlin production lines; update HANDOFF + README numbers.
- [ ] Step 3: Commit.

### Task 6: Verification and push

- [ ] Step 1: `cargo test` (all pass), `:app:assembleDebug`, `:app:lintDebug`.
- [ ] Step 2: Install debug APK; device smoke: main screen RU, switch EN (strings from Rust), open Pairs and play a move (reward path), check logcat FATAL=0.
- [ ] Step 3: Commit any fixes; push main. Report honestly what was not verified (CI change untested on GitHub, battery not measured).