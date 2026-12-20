//! UniFFI-граница: Kotlin видит только эти типы и функции.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::games_jump::{JumpFrame, JumpGame};
use crate::games_aim::{AimGame, AimOutcome, AimState, AimTarget};
use crate::games_beat::{BeatGame, BeatOutcome, BeatState};
use crate::games_catch::{CatchGame, CatchOutcome, CatchState};
use crate::games_cups::{CupSwap, CupsGame, CupsState};
use crate::games_hold::{HoldGame, HoldState};
use crate::games_mirror::{LeanSide, MirrorGame, MirrorOutcome};
use crate::games_moment::{MomentGame, MomentOutcome, MomentState};
use crate::games_pairs::{Card, FlipOutcome, PairsGame, PairsState};
use crate::games_simon::{SimonGame, SimonOutcome, SimonState};
use crate::sounds::{NoiseBurst, PurrSpec, SweepTone};
use crate::tg_actions::TgAction;
use crate::anim::{Animator, Clip, FrameCommand};
use crate::overlay_brain::{
    BrainCommand, BrainConfig, BrainSnapshot, Metrics, OverlayBrain,
};
use crate::preview::{PreviewFrame, PreviewHandle as CorePreview, PreviewMode};
use crate::reactions::{ReactionEvent, ReactionState};
use crate::sprite_body::BodyParams;
use crate::tg::{self, TgState};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TgSnapshot {
    pub hunger: i32,
    pub mood: i32,
    pub energy: i32,
    pub health: i32,
    pub sleeping: bool,
    pub alive: bool,
    pub updated_at: i64,
    pub last_care: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TgDecay {
    pub state: TgSnapshot,
    /// true, если decay что-то изменил: Kotlin решает, писать ли prefs.
    pub changed: bool,
}

fn to_state(s: &TgSnapshot) -> TgState {
    TgState {
        hunger: s.hunger,
        mood: s.mood,
        energy: s.energy,
        health: s.health,
        sleeping: s.sleeping,
        alive: s.alive,
        updated_at: s.updated_at,
        last_care: s.last_care,
    }
}

fn from_state(s: &TgState) -> TgSnapshot {
    TgSnapshot {
        hunger: s.hunger,
        mood: s.mood,
        energy: s.energy,
        health: s.health,
        sleeping: s.sleeping,
        alive: s.alive,
        updated_at: s.updated_at,
        last_care: s.last_care,
    }
}

#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[uniffi::export]
pub fn ui_entries(lang: String) -> Vec<crate::ui_strings::UiEntry> {
    crate::ui_strings::entries(&lang)
}

#[uniffi::export]
pub fn secret_hash_for(lives: i32) -> String {
    crate::secret::hash_for(lives).to_string()
}

#[uniffi::export]
pub fn tg_worst(hunger: i32, mood: i32, energy: i32, health: i32) -> i32 {
    hunger.min(mood).min(energy).min(health)
}

#[uniffi::export]
pub fn tg_max() -> i32 {
    crate::tg::MAX
}

#[uniffi::export]
pub fn game_result(snapshot: TgSnapshot, game: String, won: bool) -> TgSnapshot {
    let mut state = to_state(&snapshot);
    crate::tg_actions::game_result(&mut state, &game, won);
    from_state(&state)
}

#[uniffi::export]
pub fn apply_decay(snapshot: TgSnapshot, now_ms: i64) -> TgDecay {
    let mut state = to_state(&snapshot);
    let before = state.clone();
    tg::apply_decay(&mut state, now_ms);
    TgDecay { state: from_state(&state), changed: state != before }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // Отравленный мьютекс не повод падать: состояние всё равно валидно.
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(uniffi::Object)]
pub struct JumpHandle {
    inner: Mutex<JumpGame>,
}

#[uniffi::export]
impl JumpHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(JumpGame::new(seed as u64)) })
    }

    pub fn step(&self, jump: bool) -> JumpFrame {
        lock(&self.inner).step(jump)
    }
}

#[derive(uniffi::Object)]
pub struct PairsHandle {
    inner: Mutex<PairsGame>,
}

#[uniffi::export]
impl PairsHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(PairsGame::new(seed as u64)) })
    }

    pub fn flip(&self, index: u32) -> FlipOutcome {
        lock(&self.inner).flip(index as usize)
    }

    pub fn card(&self, index: u32) -> Option<Card> {
        lock(&self.inner).card(index as usize)
    }

    pub fn moves(&self) -> u32 {
        lock(&self.inner).moves()
    }

    pub fn state(&self) -> PairsState {
        lock(&self.inner).state()
    }
}

#[uniffi::export]
pub fn apply_tg_action(snapshot: TgSnapshot, action: TgAction, now_ms: i64) -> TgSnapshot {
    let mut state = to_state(&snapshot);
    crate::tg_actions::apply_action(&mut state, action, now_ms);
    from_state(&state)
}

#[uniffi::export]
pub fn pick_phrase(lang: String, category: String, seed: i64) -> Option<String> {
    crate::phrases::pick_phrase(&lang, &category, seed as u64).map(|s| s.to_string())
}

#[uniffi::export]
pub fn care_phrase(lang: String, worst: i32, alive: bool, seed: i64) -> Option<String> {
    crate::phrases::care_phrase(&lang, worst, alive, seed as u64).map(|s| s.to_string())
}

#[uniffi::export]
pub fn remind_phrase(lang: String, seed: i64) -> Option<String> {
    crate::phrases::remind_phrase(&lang, seed as u64).map(|s| s.to_string())
}

#[derive(uniffi::Object)]
pub struct MomentHandle {
    inner: Mutex<MomentGame>,
}

#[uniffi::export]
impl MomentHandle {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(MomentGame::new()) })
    }

    pub fn state(&self) -> MomentState {
        lock(&self.inner).state()
    }

    pub fn attempts_left(&self) -> i32 {
        lock(&self.inner).attempts_left()
    }

    pub fn position_at(&self, elapsed_ms: i64) -> i32 {
        lock(&self.inner).position_at(elapsed_ms)
    }

    pub fn tap(&self, elapsed_ms: i64) -> MomentOutcome {
        lock(&self.inner).tap(elapsed_ms)
    }
}

#[derive(uniffi::Object)]
pub struct MirrorHandle {
    inner: Mutex<MirrorGame>,
}

#[uniffi::export]
impl MirrorHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(MirrorGame::new(seed as u64)) })
    }

    pub fn current_side(&self) -> LeanSide {
        lock(&self.inner).current_side()
    }

    pub fn streak(&self) -> i32 {
        lock(&self.inner).streak()
    }

    pub fn pick(&self, side: LeanSide) -> MirrorOutcome {
        lock(&self.inner).pick(side)
    }
}

#[derive(uniffi::Object)]
pub struct CatchHandle {
    inner: Mutex<CatchGame>,
}

#[uniffi::export]
impl CatchHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(CatchGame::new(seed as u64)) })
    }

    pub fn tick(&self, now_ms: i64) -> CatchState {
        lock(&self.inner).tick(now_ms)
    }

    pub fn tap(
        &self,
        now_ms: i64,
        dx_px: i32,
        dy_px: i32,
        half_w_px: i32,
        half_h_px: i32,
    ) -> CatchOutcome {
        lock(&self.inner).tap(now_ms, dx_px, dy_px, half_w_px, half_h_px)
    }

    pub fn side(&self) -> i32 {
        lock(&self.inner).side()
    }

    pub fn caught(&self) -> u32 {
        lock(&self.inner).caught()
    }

    pub fn state(&self) -> CatchState {
        lock(&self.inner).state()
    }
}

#[derive(uniffi::Object)]
pub struct CupsHandle {
    inner: Mutex<CupsGame>,
}

#[uniffi::export]
impl CupsHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(CupsGame::new(seed as u64)) })
    }

    pub fn swaps(&self) -> Vec<CupSwap> {
        lock(&self.inner).swaps().to_vec()
    }

    pub fn pet_cup(&self) -> u8 {
        lock(&self.inner).pet_cup()
    }

    pub fn pick(&self, cup: u8) -> bool {
        lock(&self.inner).pick(cup)
    }

    pub fn is_won(&self) -> bool {
        lock(&self.inner).is_won()
    }

    pub fn state(&self) -> CupsState {
        lock(&self.inner).state()
    }
}

#[derive(uniffi::Object)]
pub struct SimonHandle {
    inner: Mutex<SimonGame>,
}

#[uniffi::export]
impl SimonHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(SimonGame::new(seed as u64)) })
    }

    pub fn sequence(&self) -> Vec<u8> {
        lock(&self.inner).sequence().to_vec()
    }

    pub fn round_len(&self) -> u32 {
        lock(&self.inner).round_len() as u32
    }

    pub fn position(&self) -> u32 {
        lock(&self.inner).position() as u32
    }

    pub fn expected(&self) -> Option<u8> {
        lock(&self.inner).expected()
    }

    pub fn input(&self, pad: u8) -> SimonOutcome {
        lock(&self.inner).input(pad)
    }

    pub fn state(&self) -> SimonState {
        lock(&self.inner).state()
    }
}

#[derive(uniffi::Object)]
pub struct HoldHandle {
    inner: Mutex<HoldGame>,
}

#[uniffi::export]
impl HoldHandle {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(HoldGame::new()) })
    }

    pub fn update(&self, now_ms: i64, holding: bool) -> HoldState {
        lock(&self.inner).update(now_ms, holding)
    }

    pub fn state(&self) -> HoldState {
        lock(&self.inner).state()
    }

    pub fn is_won(&self) -> bool {
        lock(&self.inner).is_won()
    }
}

#[derive(uniffi::Object)]
pub struct AimHandle {
    inner: Mutex<AimGame>,
}

#[uniffi::export]
impl AimHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(AimGame::new(seed as u64)) })
    }

    pub fn target(&self) -> AimTarget {
        lock(&self.inner).target()
    }

    pub fn hits(&self) -> i32 {
        lock(&self.inner).hits()
    }

    pub fn state(&self) -> AimState {
        lock(&self.inner).state()
    }

    pub fn update(&self, now_ms: i64) -> AimState {
        lock(&self.inner).update(now_ms)
    }

    pub fn tap(&self, x: i32, y: i32, now_ms: i64) -> AimOutcome {
        lock(&self.inner).tap(x, y, now_ms)
    }
}

#[derive(uniffi::Object)]
pub struct BeatHandle {
    inner: Mutex<BeatGame>,
}

#[uniffi::export]
impl BeatHandle {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(BeatGame::new()) })
    }

    pub fn scale_at(&self, elapsed_ms: i64) -> f32 {
        lock(&self.inner).scale_at(elapsed_ms)
    }

    pub fn hits(&self) -> i32 {
        lock(&self.inner).hits()
    }

    pub fn state(&self) -> BeatState {
        lock(&self.inner).state()
    }

    pub fn update(&self, now_ms: i64) -> BeatState {
        lock(&self.inner).update(now_ms)
    }

    pub fn tap(&self, now_ms: i64) -> BeatOutcome {
        lock(&self.inner).tap(now_ms)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[uniffi::export]
pub fn dominant_color_from_bytes(
    pixels: Vec<u8>,
    width: u32,
    height: u32,
    channels: u32,
) -> Option<RgbColor> {
    crate::wallpaper::try_dominant_color(&pixels, width, height, channels)
        .map(|(r, g, b)| RgbColor { r, g, b })
}

#[uniffi::export]
pub fn nearest_palette_index(r: u8, g: u8, b: u8) -> i32 {
    crate::wallpaper::nearest_palette(r, g, b) as i32
}

#[uniffi::export]
pub fn chirp_sweeps() -> Vec<SweepTone> {
    crate::sounds::chirp_sweeps()
}

#[uniffi::export]
pub fn purr_spec() -> PurrSpec {
    crate::sounds::purr_spec()
}

#[uniffi::export]
pub fn munch_noises() -> Vec<NoiseBurst> {
    crate::sounds::munch_noises()
}
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FrameDecision {
    pub draw: bool,
    pub clip: Clip,
    pub frame: u32,
    pub next_at_ms: i64,
}

#[derive(uniffi::Object)]
pub struct AnimatorHandle {
    inner: Mutex<Animator>,
}

#[uniffi::export]
impl AnimatorHandle {
    #[uniffi::constructor]
    pub fn new(now_ms: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(Animator::new(now_ms)) })
    }

    pub fn set_sleeping(&self, sleeping: bool, now_ms: i64) {
        lock(&self.inner).set_sleeping(sleeping, now_ms);
    }

    pub fn set_screen_on(&self, on: bool, now_ms: i64) {
        lock(&self.inner).set_screen_on(on, now_ms);
    }

    pub fn set_power_save(&self, on: bool) {
        lock(&self.inner).set_power_save(on);
    }

    pub fn play(&self, clip: Clip, now_ms: i64) {
        lock(&self.inner).play(clip, now_ms);
    }

    pub fn tick(&self, now_ms: i64) -> FrameDecision {
        match lock(&self.inner).tick(now_ms) {
            FrameCommand::Draw { clip, frame } => FrameDecision {
                draw: true,
                clip,
                frame,
                next_at_ms: now_ms,
            },
            FrameCommand::NextAt(at) => FrameDecision {
                draw: false,
                clip: Clip::Idle,
                frame: 0,
                next_at_ms: at,
            },
            FrameCommand::Static => FrameDecision {
                draw: false,
                clip: Clip::Idle,
                frame: 0,
                next_at_ms: i64::MAX,
            },
        }
    }
}

#[derive(uniffi::Object)]
pub struct ReactionHandle {
    inner: Mutex<ReactionState>,
}

#[uniffi::export]
impl ReactionHandle {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(ReactionState::new()) })
    }

    pub fn set_sleeping(&self, sleeping: bool) {
        lock(&self.inner).sleeping = sleeping;
    }

    pub fn set_alive(&self, alive: bool) {
        lock(&self.inner).alive = alive;
    }

    pub fn react(&self, event: ReactionEvent, now_ms: i64) -> Option<Clip> {
        crate::reactions::react(event, &mut lock(&self.inner), now_ms)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BodyCell {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub color: u32,
}

fn to_body_cell(c: &crate::sprite_body::CellRect) -> BodyCell {
    BodyCell { x0: c.x0, y0: c.y0, x1: c.x1, y1: c.y1, color: c.color }
}

#[uniffi::export]
pub fn body_cells(params: BodyParams) -> Vec<BodyCell> {
    crate::sprite_body::body_cells(&params).iter().map(to_body_cell).collect()
}

#[uniffi::export]
pub fn sleep_pile_cells(palette_index: i32) -> Vec<BodyCell> {
    crate::sprite_body::sleep_pile_cells(palette_index).iter().map(to_body_cell).collect()
}

#[uniffi::export]
pub fn cell_hash(cx: i32, cy: i32) -> f32 {
    crate::sprite_body::cell_hash(cx, cy)
}

#[derive(uniffi::Object)]
pub struct PreviewHandle {
    inner: Mutex<CorePreview>,
}

#[uniffi::export]
impl PreviewHandle {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(CorePreview::new()) })
    }

    pub fn set_mode(&self, mode: PreviewMode) {
        lock(&self.inner).set_mode(mode);
    }

    pub fn set_vigor(&self, vigor: f32) {
        lock(&self.inner).set_vigor(vigor);
    }

    pub fn burst(&self, kind: u32, view_w_units: f32, view_h_units: f32, seed: i64) {
        lock(&self.inner).burst(kind, view_w_units, view_h_units, seed as u64);
    }

    pub fn frame(
        &self,
        running: bool,
        visible: bool,
        color_index: i32,
        dt_ms: i64,
    ) -> PreviewFrame {
        lock(&self.inner).frame(running, visible, color_index, dt_ms)
    }
}
#[uniffi::export]
pub fn sprite_count() -> i32 {
    crate::sprite_data::count() as i32
}

#[uniffi::export]
pub fn sprite_sizes() -> i32 {
    crate::sprite_data::sizes() as i32
}

#[uniffi::export]
pub fn sprite_name(index: i32) -> String {
    crate::sprite_data::name(index).to_string()
}

#[uniffi::export]
pub fn sprite_body_color(index: i32) -> i32 {
    crate::sprite_data::body_color(index) as i32
}

#[uniffi::export]
pub fn sprite_eye_color(index: i32) -> i32 {
    crate::sprite_data::eye_color(index) as i32
}

#[uniffi::export]
pub fn sprite_unit_dp(size_index: i32) -> i32 {
    crate::sprite_data::unit_dp(size_index)
}

#[uniffi::export]
pub fn sprite_grid_w() -> i32 {
    crate::sprite_data::GRID_W
}

#[uniffi::export]
pub fn sprite_grid_h() -> i32 {
    crate::sprite_data::GRID_H
}

#[uniffi::export]
pub fn sprite_particle_rows(kind: String) -> Vec<String> {
    match crate::sprite_data::particle_rows(&kind) {
        Some(rows) => rows.iter().map(|r| r.to_string()).collect(),
        None => Vec::new(),
    }
}

#[uniffi::export]
pub fn sprite_particle_scale(kind: String, unit: f32) -> i32 {
    crate::sprite_data::particle_scale(&kind, unit)
}

/// Цвет частицы по кодпоинту символа; -1, если символа в паттерне нет.
#[uniffi::export]
pub fn sprite_particle_color(kind: String, code: i32) -> i32 {
    let ch = char::from_u32(code as u32).unwrap_or('\0');
    crate::sprite_data::particle_color(&kind, ch).map(|c| c as i32).unwrap_or(-1)
}

/// Ячейки паттерна частицы в клетках сетки (1x1) — для карточек «Пар» и эффектов.
#[uniffi::export]
pub fn pattern_cells(kind: String) -> Vec<BodyCell> {
    let mut out = Vec::new();
    if let Some(rows) = crate::sprite_data::particle_rows(&kind) {
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                if let Some(color) = crate::sprite_data::particle_color(&kind, ch) {
                    out.push(BodyCell {
                        x0: c as i32,
                        y0: r as i32,
                        x1: c as i32 + 1,
                        y1: r as i32 + 1,
                        color,
                    });
                }
            }
        }
    }
    out
}
#[derive(uniffi::Object)]
pub struct BrainHandle {
    inner: Mutex<OverlayBrain>,
}

#[uniffi::export]
impl BrainHandle {
    #[uniffi::constructor]
    pub fn new(seed: i64) -> Arc<Self> {
        Arc::new(Self { inner: Mutex::new(OverlayBrain::new(seed as u64)) })
    }

    pub fn reset(
        &self,
        now_ms: i64,
        condense: bool,
        saved_x: Option<f32>,
        saved_y: Option<f32>,
        m: Metrics,
    ) {
        let saved = match (saved_x, saved_y) {
            (Some(x), Some(y)) => Some((x, y)),
            _ => None,
        };
        lock(&self.inner).reset(now_ms, condense, saved, &m);
    }

    pub fn hide(&self) {
        lock(&self.inner).hide();
    }

    pub fn apply_config(&self, m: Metrics) {
        lock(&self.inner).apply_config(&m);
    }

    pub fn clamp_bounds(&self, m: Metrics) {
        lock(&self.inner).clamp_bounds(&m);
    }

    pub fn reset_position(&self, now_ms: i64, m: Metrics) -> Vec<BrainCommand> {
        lock(&self.inner).reset_position(now_ms, &m)
    }

    pub fn step(&self, now_ms: i64, dt_s: f32, m: Metrics, cfg: BrainConfig) -> Vec<BrainCommand> {
        lock(&self.inner).step(now_ms, dt_s, &m, &cfg)
    }

    pub fn on_down(
        &self,
        now_ms: i64,
        raw_x: f32,
        raw_y: f32,
        m: Metrics,
        cfg: BrainConfig,
    ) -> Vec<BrainCommand> {
        lock(&self.inner).on_down(now_ms, raw_x, raw_y, &m, &cfg)
    }

    pub fn on_move(
        &self,
        now_ms: i64,
        raw_x: f32,
        raw_y: f32,
        m: Metrics,
        cfg: BrainConfig,
    ) -> Vec<BrainCommand> {
        lock(&self.inner).on_move(now_ms, raw_x, raw_y, &m, &cfg)
    }

    pub fn on_up(
        &self,
        now_ms: i64,
        cancelled: bool,
        m: Metrics,
        cfg: BrainConfig,
    ) -> Vec<BrainCommand> {
        lock(&self.inner).on_up(now_ms, cancelled, &m, &cfg)
    }

    pub fn on_pet_hold(
        &self,
        now_ms: i64,
        m: Metrics,
        cfg: BrainConfig,
    ) -> Vec<BrainCommand> {
        lock(&self.inner).on_pet_hold(now_ms, &m, &cfg)
    }

    pub fn greeting(
        &self,
        now_ms: i64,
        m: Metrics,
        cfg: BrainConfig,
    ) -> Vec<BrainCommand> {
        lock(&self.inner).greeting(now_ms, &m, &cfg)
    }

    pub fn react_clip(
        &self,
        clip: Clip,
        event: ReactionEvent,
        now_ms: i64,
        m: Metrics,
        cfg: BrainConfig,
    ) -> Vec<BrainCommand> {
        lock(&self.inner).react_clip(clip, event, now_ms, &m, &cfg)
    }

    pub fn set_dance(
        &self,
        active: bool,
        now_ms: i64,
        m: Metrics,
        cfg: BrainConfig,
    ) -> Vec<BrainCommand> {
        lock(&self.inner).set_dance(active, now_ms, &m, &cfg)
    }

    pub fn snapshot(&self, now_ms: i64, m: Metrics) -> BrainSnapshot {
        lock(&self.inner).snapshot(now_ms, &m)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay_brain::BrainState;
    use crate::sprite_body::{ArmsKind, EyesKind, LegsKind};

    fn snapshot() -> TgSnapshot {
        TgSnapshot {
            hunger: 10, mood: 10, energy: 10, health: 10,
            sleeping: false, alive: true, updated_at: 1_000_000, last_care: 1_000_000,
        }
    }

    #[test]
    fn game_result_matches_kotlin_deltas() {
        let base = snapshot();
        let play = |game: &str, won: bool| game_result(base.clone(), game.to_string(), won);
        let r = play("catch", true);
        assert_eq!((r.energy, r.mood), (9, 10));
        let r = play("catch", false);
        assert_eq!((r.energy, r.mood), (9, 10));
        let r = play("cups", true);
        assert_eq!(r.hunger, 10);
        let r = play("cups", false);
        assert_eq!(r.mood, 9);
        let r = play("simon", true);
        assert_eq!((r.mood, r.energy), (10, 10));
        let r = play("simon", false);
        assert_eq!((r.mood, r.energy, r.hunger), (10, 10, 10));
        let r = play("hold", true);
        assert_eq!(r.energy, 10);
        let r = play("aim", true);
        assert_eq!(r.mood, 10);
        let r = play("beat", true);
        assert_eq!((r.mood, r.energy), (10, 10));
        let r = play("moment", true);
        assert_eq!(r.hunger, 10);
        let r = play("mirror", true);
        assert_eq!(r.mood, 10);
        let r = play("jump", false);
        assert_eq!((r.energy, r.mood), (9, 10));
        let r = play("pairs", true);
        assert_eq!((r.energy, r.mood), (9, 10));
        let r = play("unknown", true);
        assert_eq!(r, base);
    }

    #[test]
    fn game_result_preserves_updated_at_and_flags() {
        let mut s = snapshot();
        s.updated_at = 777;
        s.sleeping = true;
        let r = game_result(s, "pairs".to_string(), true);
        assert_eq!(r.updated_at, 777);
        assert!(r.sleeping);
    }

    #[test]
    fn ui_and_secret_exports_work() {
        let es = ui_entries("en".to_string());
        assert!(es.iter().any(|e| e.key == "subtitle" && e.value.starts_with("1.5.0")));
        assert_eq!(secret_hash_for(3), crate::secret::LIFE3_HASH);
        assert_eq!(tg_worst(5, 2, 9, 4), 2);
        assert_eq!(tg_max(), 10);
    }
    #[test]
    fn core_version_is_semver() {
        assert_eq!(core_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn decay_forwards_and_reports_change() {
        let r = apply_decay(snapshot(), 1_000_000 + crate::tg::DECAY_MS);
        assert!(r.changed);
        assert_eq!(r.state.hunger, 9);
    }

    #[test]
    fn tg_action_feed_applies_effects() {
        let mut s = snapshot();
        s.hunger = 0;
        s.energy = 5;
        let r = apply_tg_action(s, crate::tg_actions::TgAction::Feed, 2_000_000);
        assert_eq!(r.hunger, 3);
        assert_eq!(r.energy, 4);
        assert_eq!(r.last_care, 2_000_000);
    }

    #[test]
    fn moment_handle_zone_tap_wins() {
        let h = MomentHandle::new();
        assert_eq!(h.position_at(1050), 700);
        assert_eq!(h.tap(1050), crate::games_moment::MomentOutcome::Win);
    }

    #[test]
    fn mirror_handle_tracks_streak() {
        let h = MirrorHandle::new(1);
        assert_eq!(
            h.pick(h.current_side()),
            crate::games_mirror::MirrorOutcome::Streak { n: 1 }
        );
    }

    #[test]
    fn phrase_exports_behave() {
        assert_eq!(pick_phrase("ru".into(), "no_such_category".into(), 1), None);
        assert!(remind_phrase("ru".into(), 7).is_some());
        assert_eq!(care_phrase("ru".into(), 10, true, 7), None);
    }

    #[test]
    fn catch_handle_flips_and_times_out() {
        let h = CatchHandle::new(1);
        let a = h.side();
        h.tick(0);
        assert_eq!(h.side(), -a);
        h.tick(379);
        assert_eq!(h.side(), -a);
        h.tick(380);
        assert_eq!(h.side(), a);
        assert_eq!(h.tick(12_000), crate::games_catch::CatchState::Lost);
    }

    #[test]
    fn cups_handle_pick_wins() {
        let h = CupsHandle::new(3);
        let p = h.pet_cup();
        assert!(p < 3);
        assert!(h.pick(p));
        assert!(h.is_won());
    }

    #[test]
    fn simon_handle_round_progresses() {
        let h = SimonHandle::new(5);
        assert_eq!(h.round_len(), 1);
        let e = h.expected().expect("pad");
        assert_eq!(h.input(e), crate::games_simon::SimonOutcome::RoundWon);
        assert_eq!(h.round_len(), 2);
    }

    #[test]
    fn hold_handle_wins_at_2880() {
        let h = HoldHandle::new();
        assert!(!h.update(0, true).won);
        assert!(h.update(2880, true).won);
    }

    #[test]
    fn aim_handle_miss_then_hit() {
        let h = AimHandle::new(2);
        assert_eq!(h.tap(0, 0, 0), crate::games_aim::AimOutcome::Miss);
        let t = h.target();
        assert_eq!(h.tap(t.x, t.y, 0), crate::games_aim::AimOutcome::Hit);
        assert_eq!(h.hits(), 1);
    }

    #[test]
    fn beat_handle_peak_hit() {
        let h = BeatHandle::new();
        assert!((h.scale_at(600) - 1.4).abs() < 0.001);
        assert_eq!(h.tap(600), crate::games_beat::BeatOutcome::Hit);
        assert_eq!(h.hits(), 1);
    }

    #[test]
    fn wallpaper_and_sounds_exports() {
        let px = vec![255u8, 0, 0, 255, 0, 255, 0, 0];
        assert_eq!(
            dominant_color_from_bytes(px, 2, 1, 4),
            Some(RgbColor { r: 255, g: 0, b: 0 })
        );
        assert_eq!(nearest_palette_index(217, 119, 87), 0);
        assert_eq!(chirp_sweeps().len(), 2);
        assert!(purr_spec().carrier_hz > 0.0);
        assert_eq!(munch_noises().len(), 3);
    }

    #[test]
    fn animator_handle_static_when_screen_off() {
        let h = AnimatorHandle::new(0);
        h.set_screen_on(false, 0);
        let d = h.tick(1000);
        assert!(!d.draw);
    }

    #[test]
    fn animator_handle_burst_draws() {
        let h = AnimatorHandle::new(0);
        h.play(Clip::Happy, 0);
        let d = h.tick(0);
        assert!(d.draw);
        assert_eq!(d.clip, Clip::Happy);
        assert_eq!(d.frame, 1);
    }

    #[test]
    fn reaction_handle_cooldown() {
        let h = ReactionHandle::new();
        assert_eq!(h.react(ReactionEvent::TouchTap, 0), Some(Clip::Happy));
        assert_eq!(h.react(ReactionEvent::TouchTap, 1000), None);
    }

    #[test]
    fn preview_handle_alive_frame_has_body() {
        let h = PreviewHandle::new();
        let f = h.frame(true, true, 0, 16);
        assert!(f.cells.iter().any(|c| c.x0 == 3 && c.y0 == 3 && c.x1 == 15 && c.y1 == 10));
        assert_eq!(f.step_delay_ms, 16);
    }

    #[test]
    fn body_cells_export_contains_body() {
        let cells = body_cells(BodyParams {
            eyes: EyesKind::Normal,
            arms: ArmsKind::Normal,
            legs: LegsKind::Stand,
            squash: 0,
            blush: false,
            mouth_open: false,
            look: 0,
            dissolve: 0.0,
            palette_index: 0,
        });
        assert!(cells.iter().any(|c| c.x0 == 3 && c.y0 == 3 && c.x1 == 15 && c.y1 == 10));
    }

    #[test]
    fn sprite_exports_match_data() {
        assert_eq!(sprite_count(), 9);
        assert_eq!(sprite_sizes(), 4);
        assert_eq!(sprite_name(0), "Оранжевый");
        assert_eq!(sprite_unit_dp(-1), 9);
        assert_eq!(sprite_body_color(0), 0xFFD97757u32 as i32);
        assert_eq!(sprite_grid_w(), 18);
        assert_eq!(sprite_grid_h(), 13);
        assert!(sprite_particle_rows("star".into()).len() >= 5);
        assert_eq!(
            sprite_particle_color("heart".into(), 'X' as i32),
            crate::sprite_data::HEART_COLOR as i32
        );
        assert_eq!(sprite_particle_color("heart".into(), '.' as i32), -1);
    }

    #[test]
    fn pattern_cells_expand_rows() {
        let cells = pattern_cells("heart".into());
        assert!(!cells.is_empty());
        assert!(cells.iter().all(|c| c.x1 == c.x0 + 1 && c.y1 == c.y0 + 1));
        assert!(cells.iter().all(|c| c.color == crate::sprite_data::HEART_COLOR));
    }

    fn test_metrics() -> Metrics {
        Metrics {
            unit: 10.0,
            margin: 30.0,
            body_w: 180.0,
            body_h: 130.0,
            bubble_h: 60.0,
            view_w: 240.0,
            view_h: 250.0,
            disp_w: 1080,
            disp_h: 2400,
            nav_bar_h: 100,
            density: 3.0,
        }
    }

    fn test_cfg() -> BrainConfig {
        BrainConfig {
            wander: true,
            gravity: true,
            dance_pref: true,
            phrases: true,
            screen_active: true,
            sleep_seconds: 180,
        }
    }

    #[test]
    fn brain_handle_reset_snapshot_idle() {
        let h = BrainHandle::new(1);
        let m = test_metrics();
        h.reset(0, false, None, None, m);
        let s = h.snapshot(0, m);
        assert_eq!(s.state, BrainState::Idle);
        assert!(s.x >= 0.0);
    }

    #[test]
    fn brain_handle_greeting_says_hello() {
        let h = BrainHandle::new(1);
        let m = test_metrics();
        h.reset(0, false, None, None, m);
        let cmds = h.greeting(0, m, test_cfg());
        assert!(cmds
            .iter()
            .any(|c| matches!(c, BrainCommand::Say { category, .. } if category == "hello")));
    }

    #[test]
    fn jump_handle_keeps_state_between_calls() {
        let h = JumpHandle::new(1);
        let first = h.step(false);
        let second = h.step(false);
        assert_eq!(first.state, second.state);
        assert!(second.obstacles.len() >= first.obstacles.len());
    }

    #[test]
    fn pairs_handle_keeps_state_between_calls() {
        let h = PairsHandle::new(1);
        assert_eq!(h.flip(0), crate::games_pairs::FlipOutcome::First);
        assert_eq!(h.flip(0), crate::games_pairs::FlipOutcome::Invalid);
        assert_eq!(h.moves(), 1);
    }

    #[test]
    fn dead_pet_is_not_reported_changed() {
        let mut s = snapshot();
        s.alive = false;
        let r = apply_decay(s, 9_999_999);
        assert!(!r.changed);
        assert_eq!(r.state.updated_at, 1_000_000);
    }
}
