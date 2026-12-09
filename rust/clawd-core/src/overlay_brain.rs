//! Порт симуляции PetOverlay.kt ("мозг"): состояния, физика полёта/прыжка,
//! растворение, частицы, касания, реакции, поза и геометрия hit-окна.
//!
//! Чистый симулятор без окон и часов: время приходит от вызывающего
//! (now_ms), dt — в секундах, случайность — crate::rng::Rng по seed.
//! Команды BrainCommand вызывающий исполняет сам (фраза, звук, позиция,
//! показ/скрытие окон, отложенный pet hold).

use crate::anim::Clip;
use crate::reactions::ReactionEvent;
use crate::rng::Rng;
use crate::sprite_body::{cell_hash, ArmsKind, BodyParams, EyesKind, LegsKind};
use crate::sprite_data;

const WALK_SPEED: f32 = 8.0;
const TOUCH_SLOP: f32 = 14.0;
const BUBBLE_MS: i64 = 2600;
const DRAG_MS: i64 = 1800;
const DREAM_MS: i64 = 5000;
const TAP_WINDOW_MS: i64 = 2500;
const ANNOYED_TAPS: usize = 4;
const FLEE_TAPS: usize = 8;
const DISSOLVE_SPEED: f32 = 1.7;
const CONDENSE_SPEED: f32 = 2.4;
const DANCE_BEAT_MS: i64 = 560;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BrainState {
    Idle,
    Walk,
    Sleep,
    Fly,
    Drag,
    Pet,
    Flee,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Metrics {
    pub unit: f32,
    pub margin: f32,
    pub body_w: f32,
    pub body_h: f32,
    pub bubble_h: f32,
    pub view_w: f32,
    pub view_h: f32,
    pub disp_w: i32,
    pub disp_h: i32,
    pub nav_bar_h: i32,
    pub density: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BrainConfig {
    pub wander: bool,
    pub gravity: bool,
    pub dance_pref: bool,
    pub phrases: bool,
    pub screen_active: bool,
    pub sleep_seconds: i32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BrainCommand {
    Say { category: String, duration_ms: i64 },
    Purr,
    SavePos,
    HideForFlee,
    SchedulePetHold,
    CancelPetHold,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ParticleView {
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub alpha_fraction: f32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BrainSnapshot {
    pub x: f32,
    pub y: f32,
    pub state: BrainState,
    pub pose: BodyParams,
    pub particles: Vec<ParticleView>,
    pub hit_w: f32,
    pub hit_h: f32,
    pub hit_ox: f32,
    pub hit_oy: f32,
    pub rise: f32,
    pub hop_active: bool,
    pub dancing: bool,
    pub dissolve: f32,
    pub dissolve_target: f32,
    pub tilt: f32,
}

struct Particle {
    kind: String,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    born: i64,
    ttl: i64,
    w: f32,
    h: f32,
}

#[derive(Clone, Copy)]
struct Sample {
    t: i64,
    x: f32,
    y: f32,
}

fn min_x(m: &Metrics) -> f32 {
    -m.margin
}

fn min_y(m: &Metrics) -> f32 {
    -m.margin
}

fn max_x(m: &Metrics) -> f32 {
    m.disp_w as f32 - m.view_w + m.margin
}

fn max_y(m: &Metrics) -> f32 {
    min_y(m).max(m.disp_h as f32 - m.nav_bar_h as f32 - m.view_h + m.margin)
}

fn body_top(m: &Metrics) -> f32 {
    m.margin + m.bubble_h
}

fn eyes_kind(expr: &str) -> EyesKind {
    match expr {
        "blink" => EyesKind::Blink,
        "happy" => EyesKind::Happy,
        "surprised" => EyesKind::Surprised,
        "dizzy" => EyesKind::Dizzy,
        "sleep" => EyesKind::Sleep,
        "angry" => EyesKind::Angry,
        _ => EyesKind::Normal,
    }
}

pub struct OverlayBrain {
    rng: Rng,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    hop_active: bool,
    hop_off: f32,
    hop_vy: f32,
    state: BrainState,
    look: i32,
    blink_until: i64,
    next_blink: i64,
    next_action: i64,
    next_z: i64,
    next_dream: i64,
    expr: String,
    expr_until: i64,
    squash_until: i64,
    wave_until: i64,
    heart_next: i64,
    pet_until: i64,
    walk_target: f32,
    last_interaction: i64,
    last_tap: i64,
    dissolve: f32,
    dissolve_target: f32,
    block_next: i64,
    flee_rise: f32,
    dancing: bool,
    dance_next: i64,
    bubble_until: i64,
    particles: Vec<Particle>,
    tap_times: Vec<i64>,
    touch_hist: Vec<Sample>,
    down_raw_x: f32,
    down_raw_y: f32,
    down_t: i64,
    prev_raw_x: f32,
    prev_raw_y: f32,
    moved: bool,
    petted: bool,
    drag_said: bool,
    drag_vx: f32,
    last_move_at: i64,
    next_drag_spark: i64,
    tilt: f32,
    pre_down_state: BrainState,
    pre_down_vx: f32,
    pre_down_vy: f32,
    hide_for_flee_sent: bool,
    last_now_ms: i64,
}

impl OverlayBrain {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            hop_active: false,
            hop_off: 0.0,
            hop_vy: 0.0,
            state: BrainState::Idle,
            look: 0,
            blink_until: 0,
            next_blink: 0,
            next_action: 0,
            next_z: 0,
            next_dream: 0,
            expr: String::new(),
            expr_until: 0,
            squash_until: 0,
            wave_until: 0,
            heart_next: 0,
            pet_until: 0,
            walk_target: 0.0,
            last_interaction: 0,
            last_tap: 0,
            dissolve: 0.0,
            dissolve_target: 0.0,
            block_next: 0,
            flee_rise: 0.0,
            dancing: false,
            dance_next: 0,
            bubble_until: 0,
            particles: Vec::new(),
            tap_times: Vec::new(),
            touch_hist: Vec::new(),
            down_raw_x: 0.0,
            down_raw_y: 0.0,
            down_t: 0,
            prev_raw_x: 0.0,
            prev_raw_y: 0.0,
            moved: false,
            petted: false,
            drag_said: false,
            drag_vx: 0.0,
            last_move_at: 0,
            next_drag_spark: 0,
            tilt: 0.0,
            pre_down_state: BrainState::Idle,
            pre_down_vx: 0.0,
            pre_down_vy: 0.0,
            hide_for_flee_sent: false,
            last_now_ms: 0,
        }
    }

    fn next_float(&mut self) -> f32 {
        self.rng.below(1 << 24) as f32 / (1 << 24) as f32
    }

    fn next_long(&mut self, n: i64) -> i64 {
        if n <= 0 {
            0
        } else {
            self.rng.below(n as u64) as i64
        }
    }

    fn next_int(&mut self, n: i64) -> i64 {
        if n <= 0 {
            0
        } else {
            self.rng.below(n as u64) as i64
        }
    }

    fn next_bool(&mut self) -> bool {
        self.rng.below(2) == 1
    }

    fn body_rise(&self) -> f32 {
        self.hop_off - self.flee_rise
    }

    fn max_rise(m: &Metrics) -> f32 {
        (m.unit * 9.0).min(m.margin + m.bubble_h + m.unit * 2.0)
    }

    fn clamp_xy(&mut self, m: &Metrics) {
        self.x = self.x.clamp(min_x(m), min_x(m).max(max_x(m)));
        self.y = self.y.clamp(min_y(m), min_y(m).max(max_y(m)));
    }

    fn restore_pos(&mut self, saved: Option<(f32, f32)>, m: &Metrics) {
        self.clamp_xy(m);
        match saved {
            Some((sx, sy)) => {
                self.x = sx.clamp(min_x(m), min_x(m).max(max_x(m)));
                self.y = sy.clamp(min_y(m), min_y(m).max(max_y(m)));
            }
            None => {
                self.x = min_x(m).max(max_x(m) - m.unit * 3.0);
                self.y = min_y(m).max(max_y(m));
            }
        }
    }

    fn cancel_flee(&mut self) {
        if self.state == BrainState::Flee {
            self.state = BrainState::Idle;
            self.flee_rise = 0.0;
            self.dissolve = 0.0;
            self.dissolve_target = 0.0;
            self.hide_for_flee_sent = false;
        }
    }

    fn set_expr(&mut self, value: &str, duration_ms: i64, now_ms: i64) {
        self.expr = value.to_string();
        self.expr_until = now_ms + duration_ms;
    }

    fn say(
        &mut self,
        category: &str,
        duration_ms: i64,
        now_ms: i64,
        cfg: &BrainConfig,
        cmds: &mut Vec<BrainCommand>,
    ) {
        if !cfg.phrases {
            return;
        }
        self.bubble_until = now_ms + duration_ms;
        cmds.push(BrainCommand::Say {
            category: category.to_string(),
            duration_ms,
        });
    }

    fn hop(&mut self, strength: f32, m: &Metrics) {
        if self.state != BrainState::Idle && self.state != BrainState::Walk {
            return;
        }
        let max_rise = Self::max_rise(m);
        let mut v = m.unit * strength;
        if self.hop_active {
            let allowed = max_rise + self.hop_off;
            if allowed <= 0.0 {
                return;
            }
            let cap = (2.0 * (400.0 * m.unit) * allowed).sqrt();
            if v > cap {
                v = cap;
            }
        }
        self.hop_active = true;
        self.hop_vy = -v;
    }

    fn start_fall(&mut self, vx0: f32) {
        self.state = BrainState::Fly;
        self.vx = vx0;
        self.vy = 0.0;
    }

    fn wake(&mut self, now_ms: i64, cfg: &BrainConfig, cmds: &mut Vec<BrainCommand>) {
        self.state = BrainState::Idle;
        self.look = 0;
        self.bubble_until = 0;
        self.next_dream = now_ms + 20000 + self.next_long(20000);
        self.set_expr("surprised", 900, now_ms);
        self.say("wake", BUBBLE_MS, now_ms, cfg, cmds);
        self.last_interaction = now_ms;
        self.dissolve_target = 0.0;
    }

    fn flee(&mut self, now_ms: i64, cfg: &BrainConfig, cmds: &mut Vec<BrainCommand>) {
        self.say("flee", BUBBLE_MS, now_ms, cfg, cmds);
        self.set_expr("angry", 2000, now_ms);
        self.state = BrainState::Flee;
        self.hop_active = false;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.flee_rise = 0.0;
        self.dissolve = 0.0;
        self.dissolve_target = 1.0;
        self.tap_times.clear();
        self.last_tap = 0;
        self.hide_for_flee_sent = false;
    }

    fn tap(&mut self, now_ms: i64, m: &Metrics, cfg: &BrainConfig, cmds: &mut Vec<BrainCommand>) {
        self.last_interaction = now_ms;
        let double_tap = now_ms - self.last_tap < 320;
        self.last_tap = now_ms;
        self.tap_times.retain(|&t| now_ms - t <= TAP_WINDOW_MS);
        self.tap_times.push(now_ms);
        if self.tap_times.len() >= FLEE_TAPS {
            self.tap_times.clear();
            self.flee(now_ms, cfg, cmds);
            return;
        }
        if self.tap_times.len() >= ANNOYED_TAPS {
            self.say("annoyed", BUBBLE_MS, now_ms, cfg, cmds);
            self.squash_until = now_ms + 150;
            self.set_expr("angry", 2500, now_ms);
            return;
        }
        if double_tap {
            self.hop(80.0, m);
            self.set_expr("happy", 1300, now_ms);
            for _ in 0..3 {
                self.spawn_particle("spark", now_ms, m);
            }
            if self.next_float() < 0.4 {
                self.say("jump", BUBBLE_MS, now_ms, cfg, cmds);
            }
            return;
        }
        self.say("tap", BUBBLE_MS, now_ms, cfg, cmds);
        self.squash_until = now_ms + 120;
        self.set_expr("surprised", 450, now_ms);
        self.hop(40.0, m);
    }

    fn land(&mut self, now_ms: i64, cfg: &BrainConfig, cmds: &mut Vec<BrainCommand>) {
        self.state = BrainState::Idle;
        self.vx = 0.0;
        self.vy = 0.0;
        self.tilt = 0.0;
        self.squash_until = now_ms + 140;
        self.next_action = now_ms + 2000 + self.next_long(3000);
        self.last_interaction = now_ms;
        cmds.push(BrainCommand::SavePos);
        if self.next_float() < 0.12 {
            self.set_expr("dizzy", 1400, now_ms);
            self.say("dizzy", BUBBLE_MS, now_ms, cfg, cmds);
        }
    }

    fn spawn_particle(&mut self, kind: &str, now_ms: i64, m: &Metrics) {
        if kind == "block" {
            let px = m.margin + self.next_float() * m.body_w;
            let py = body_top(m) + self.body_rise() + m.body_h * 0.6;
            let pvx = (self.next_float() * 0.6 - 0.3) * m.unit;
            let pvy = -(self.next_float() * 30.0 + 25.0) * m.unit / 8.0;
            self.particles.push(Particle {
                kind: "block".to_string(),
                x: px,
                y: py,
                vx: pvx,
                vy: pvy,
                born: now_ms,
                ttl: 900,
                w: m.unit * 0.8,
                h: m.unit * 0.8,
            });
            if self.particles.len() > 90 {
                let excess = self.particles.len() - 90;
                self.particles.drain(..excess);
            }
            return;
        }
        let rows = match sprite_data::particle_rows(kind) {
            Some(r) if !r.is_empty() => r,
            _ => return,
        };
        let scale = sprite_data::particle_scale(kind, m.unit) as f32;
        let pw = rows[0].len() as f32 * scale;
        let ph = rows.len() as f32 * scale;
        let ttl: i64 = if kind == "zzz" { 1600 } else { 1100 };
        let (sx, sy, drift) = if kind == "zzz" {
            (
                m.margin + m.body_w * 0.72,
                body_top(m) + self.body_rise() + m.unit * 2.0,
                m.unit * 3.0,
            )
        } else {
            let sx = m.margin + m.body_w / 2.0 - pw / 2.0 + self.next_float() * m.body_w * 0.5
                - m.body_w * 0.25;
            let sy = body_top(m) + self.body_rise() + m.unit * 2.0 - ph;
            let drift = (self.next_float() * 4.0 - 2.0) * m.unit;
            (sx, sy, drift)
        };
        let pvy = -(self.next_float() * 20.0 + 40.0) * m.unit / 8.0;
        self.particles.push(Particle {
            kind: kind.to_string(),
            x: sx,
            y: sy,
            vx: drift * 1000.0 / ttl as f32,
            vy: pvy,
            born: now_ms,
            ttl,
            w: pw,
            h: ph,
        });
        if self.particles.len() > 18 {
            self.particles.remove(0);
        }
    }

    fn spawn_dissolve_blocks(&mut self, from: f32, to: f32, now_ms: i64, m: &Metrics) {
        for cy in 1..=12 {
            for cx in 2..=16 {
                let h = cell_hash(cx, cy);
                if h < from || h >= to {
                    continue;
                }
                let px = m.margin + cx as f32 * m.unit;
                let py = body_top(m) + self.body_rise() + cy as f32 * m.unit;
                let pvx = (self.next_float() * 0.6 - 0.3) * m.unit;
                let pvy = -(self.next_float() * 30.0 + 25.0) * m.unit / 8.0;
                self.particles.push(Particle {
                    kind: "block".to_string(),
                    x: px,
                    y: py,
                    vx: pvx,
                    vy: pvy,
                    born: now_ms,
                    ttl: 900,
                    w: m.unit * 0.8,
                    h: m.unit * 0.8,
                });
            }
        }
        if self.particles.len() > 90 {
            let excess = self.particles.len() - 90;
            self.particles.drain(..excess);
        }
    }

    fn step_ground(
        &mut self,
        now_ms: i64,
        dt: f32,
        m: &Metrics,
        cfg: &BrainConfig,
        cmds: &mut Vec<BrainCommand>,
    ) {
        if self.state == BrainState::Walk {
            let dir: i32 = if self.walk_target > self.x { 1 } else { -1 };
            self.look = dir;
            self.x += dir as f32 * m.unit * WALK_SPEED * dt;
            let reached =
                (dir > 0 && self.x >= self.walk_target) || (dir < 0 && self.x <= self.walk_target);
            let hit_edge = (dir < 0 && self.x <= 0.0) || (dir > 0 && self.x >= max_x(m));
            if reached || hit_edge {
                self.x = self.x.clamp(0.0, max_x(m));
                self.state = BrainState::Idle;
                self.next_action = now_ms + 2500 + self.next_long(3500);
                cmds.push(BrainCommand::SavePos);
            }
            return;
        }

        if self.state == BrainState::Sleep {
            if now_ms >= self.next_z {
                self.next_z = now_ms + 1600;
                self.spawn_particle("zzz", now_ms, m);
            }
            if now_ms >= self.next_dream {
                self.next_dream = now_ms + 24000 + self.next_long(18000);
                self.say("dream", DREAM_MS, now_ms, cfg, cmds);
            }
            return;
        }

        if now_ms >= self.next_blink {
            self.blink_until = now_ms + 130;
            self.next_blink = now_ms
                + if self.next_float() < 0.15 {
                    350
                } else {
                    2000 + self.next_long(3500)
                };
        }

        if self.state == BrainState::Pet {
            if now_ms >= self.pet_until {
                self.state = BrainState::Idle;
                self.last_interaction = now_ms;
                self.set_expr("happy", 2200, now_ms);
                self.next_action = now_ms + 3000 + self.next_long(3000);
            } else if now_ms >= self.heart_next {
                self.heart_next = now_ms + 450;
                self.spawn_particle("heart", now_ms, m);
            }
            return;
        }

        if self.state == BrainState::Drag {
            return;
        }

        if cfg.sleep_seconds > 0
            && now_ms - self.last_interaction > cfg.sleep_seconds as i64 * 1000
            && !self.hop_active
            && !self.dancing
        {
            self.state = BrainState::Sleep;
            self.look = 0;
            self.next_z = now_ms + 600;
            self.next_dream = now_ms + 10000 + self.next_long(8000);
            self.bubble_until = 0;
            self.dissolve_target = 1.0;
            self.say("sleep", 2000, now_ms, cfg, cmds);
            return;
        }

        if cfg.gravity && self.y < max_y(m) - 0.5 && !self.hop_active && !self.dancing {
            self.start_fall(0.0);
            return;
        }

        if self.dancing {
            if !self.hop_active
                && now_ms >= self.dance_next
                && (self.state == BrainState::Idle || self.state == BrainState::Walk)
            {
                self.dance_next = now_ms + DANCE_BEAT_MS;
                self.hop(45.0, m);
                if self.next_float() < 0.2 {
                    self.spawn_particle("spark", now_ms, m);
                }
            }
            return;
        }

        if now_ms < self.next_action || self.hop_active {
            return;
        }
        self.next_action = now_ms + 3500 + self.next_long(5500);

        if !cfg.screen_active {
            return;
        }

        if !cfg.wander {
            self.look = self.next_int(3) as i32 - 1;
            return;
        }

        let r = self.next_float();
        if r < 0.45 {
            let distance = (m.unit * 10.0 + self.next_float() * m.unit * 25.0)
                * (if self.next_bool() { 1.0 } else { -1.0 });
            let target = (self.x + distance).clamp(0.0, max_x(m));
            if (target - self.x).abs() > m.unit * 2.0 {
                self.walk_target = target;
                self.state = BrainState::Walk;
            }
        } else if r < 0.65 {
            self.look = self.next_int(3) as i32 - 1;
        } else if r < 0.8 {
            self.say("idle", BUBBLE_MS, now_ms, cfg, cmds);
        } else if r < 0.92 {
            self.hop(50.0, m);
        } else {
            self.wave_until = now_ms + 1600;
            if self.next_float() < 0.5 {
                self.say("wave", 2000, now_ms, cfg, cmds);
            }
        }
    }

    fn step_fly(
        &mut self,
        now_ms: i64,
        dt: f32,
        m: &Metrics,
        cfg: &BrainConfig,
        cmds: &mut Vec<BrainCommand>,
    ) {
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        if cfg.gravity {
            self.vy += (325.0 * m.unit) * dt;
            self.vx *= (-0.4f32 * dt).exp();
        } else {
            let friction = (-2.0f32 * dt).exp();
            self.vx *= friction;
            self.vy *= friction;
        }
        if self.x < min_x(m) {
            self.x = min_x(m);
            self.vx = self.vx.abs() * 0.55;
            self.squash_until = now_ms + 80;
        } else if self.x > max_x(m) {
            self.x = max_x(m);
            self.vx = -self.vx.abs() * 0.55;
            self.squash_until = now_ms + 80;
        }
        if self.y < min_y(m) {
            self.y = min_y(m);
            self.vy = self.vy.abs() * 0.55;
        }
        let bottom = max_y(m);
        if self.y > bottom {
            self.y = bottom;
            if cfg.gravity && self.vy < 87.5 * m.unit {
                self.land(now_ms, cfg, cmds);
            } else {
                self.vy = -self.vy.abs() * 0.45;
                self.vx *= 0.8;
                self.squash_until = now_ms + 100;
            }
        }
        if !cfg.gravity && self.vx.hypot(self.vy) < m.unit * 7.5 {
            self.land(now_ms, cfg, cmds);
        }
    }

    fn step_flee(&mut self, now_ms: i64, dt: f32, m: &Metrics, cmds: &mut Vec<BrainCommand>) {
        self.flee_rise += 2.0 * m.unit * dt;
        self.x += ((now_ms as f32 / 260.0).sin()) * m.unit * 1.5 * dt;
        self.x = self.x.clamp(0.0, max_x(m).max(0.0));
        if self.next_float() < 0.35 {
            self.spawn_particle("block", now_ms, m);
        }
        if self.dissolve >= 1.0 && self.flee_rise > m.unit * 1.2 && !self.hide_for_flee_sent {
            self.hide_for_flee_sent = true;
            cmds.push(BrainCommand::HideForFlee);
        }
    }

    fn step_hop(&mut self, now_ms: i64, dt: f32, m: &Metrics) {
        if !self.hop_active {
            return;
        }
        self.hop_off += self.hop_vy * dt;
        self.hop_vy += (400.0 * m.unit) * dt;
        let max_rise = Self::max_rise(m);
        if self.hop_off < -max_rise {
            self.hop_off = -max_rise;
            if self.hop_vy < 0.0 {
                self.hop_vy = 0.0;
            }
        }
        if self.hop_off >= 0.0 {
            self.hop_off = 0.0;
            self.hop_vy = 0.0;
            self.hop_active = false;
            self.squash_until = now_ms + 100;
        }
    }

    fn step_dissolve(&mut self, now_ms: i64, dt: f32, m: &Metrics) {
        if self.dissolve == self.dissolve_target {
            return;
        }
        let prev = self.dissolve;
        let speed = if self.dissolve_target > self.dissolve {
            DISSOLVE_SPEED
        } else {
            CONDENSE_SPEED
        };
        self.dissolve = if self.dissolve < self.dissolve_target {
            self.dissolve_target.min(self.dissolve + speed * dt)
        } else {
            self.dissolve_target.max(self.dissolve - speed * dt)
        };
        if self.dissolve > prev && now_ms >= self.block_next {
            self.block_next = now_ms + 40;
            self.spawn_dissolve_blocks(prev, self.dissolve, now_ms, m);
        }
    }

    fn step_particles(&mut self, now_ms: i64, dt: f32) {
        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy *= (-1.5f32 * dt).exp();
        }
        self.particles.retain(|p| now_ms - p.born <= p.ttl);
    }

    fn step_tilt(&mut self, now_ms: i64, dt: f32, m: &Metrics) {
        if m.unit < 0.01 || !m.unit.is_finite() {
            self.tilt = 0.0;
            return;
        }
        let target: f32 = if self.state == BrainState::Flee {
            0.0
        } else if self.state == BrainState::Fly {
            (self.vx / m.unit / 5.6).clamp(-25.0, 25.0)
        } else if self.state == BrainState::Drag {
            if now_ms - self.last_move_at <= 90 {
                (self.drag_vx / m.unit / 5.6).clamp(-20.0, 20.0)
            } else {
                0.0
            }
        } else if self.expr == "dizzy" && now_ms < self.expr_until {
            ((now_ms as f32 / 1000.0) * 10.0).sin() * 7.0
        } else {
            0.0
        };
        self.tilt += (target - self.tilt) * (1.0 - (-14.0f32 * dt).exp());
        if !self.tilt.is_finite() {
            self.tilt = 0.0;
        }
        if self.tilt.abs() < 0.05 && target == 0.0 {
            self.tilt = 0.0;
        }
    }

    pub fn reset(&mut self, now_ms: i64, condense: bool, saved: Option<(f32, f32)>, m: &Metrics) {
        self.last_now_ms = now_ms;
        self.state = BrainState::Idle;
        self.look = 0;
        self.dissolve = if condense { 1.0 } else { 0.0 };
        self.dissolve_target = 0.0;
        self.hop_active = false;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        self.flee_rise = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.tap_times.clear();
        self.last_tap = 0;
        self.hide_for_flee_sent = false;
        self.restore_pos(saved, m);
        self.last_interaction = now_ms;
        self.next_blink = now_ms + 2000;
        self.next_action = now_ms + 4000;
    }

    pub fn hide(&mut self) {
        self.state = BrainState::Idle;
        self.flee_rise = 0.0;
        self.dissolve = 0.0;
        self.dissolve_target = 0.0;
        self.hop_active = false;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.tap_times.clear();
        self.last_tap = 0;
        self.dancing = false;
        self.dance_next = 0;
        self.hide_for_flee_sent = false;
    }

    pub fn apply_config(&mut self, m: &Metrics) {
        self.cancel_flee();
        let cx = self.x + m.view_w / 2.0;
        let cy = self.y + m.view_h / 2.0;
        self.x = cx - m.view_w / 2.0;
        self.y = cy - m.view_h / 2.0;
        self.clamp_xy(m);
        let now_ms = self.last_now_ms;
        for _ in 0..3 {
            self.spawn_particle("spark", now_ms, m);
        }
    }

    pub fn clamp_bounds(&mut self, m: &Metrics) {
        self.clamp_xy(m);
    }

    pub fn reset_position(&mut self, now_ms: i64, m: &Metrics) -> Vec<BrainCommand> {
        self.last_now_ms = now_ms;
        self.cancel_flee();
        self.state = BrainState::Idle;
        self.look = 0;
        self.dissolve = 0.0;
        self.dissolve_target = 0.0;
        self.bubble_until = 0;
        self.hop_active = false;
        self.hop_off = 0.0;
        self.hop_vy = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.tap_times.clear();
        self.last_tap = 0;
        self.last_interaction = now_ms;
        self.next_blink = now_ms + 2000;
        self.next_action = now_ms + 4000;
        self.restore_pos(None, m);
        vec![BrainCommand::SavePos]
    }

    pub fn step(
        &mut self,
        now_ms: i64,
        dt_s: f32,
        m: &Metrics,
        cfg: &BrainConfig,
    ) -> Vec<BrainCommand> {
        self.last_now_ms = now_ms;
        let dt = dt_s.clamp(0.0, 0.15);
        let mut cmds = Vec::new();
        match self.state {
            BrainState::Fly => self.step_fly(now_ms, dt, m, cfg, &mut cmds),
            BrainState::Flee => self.step_flee(now_ms, dt, m, &mut cmds),
            _ => self.step_ground(now_ms, dt, m, cfg, &mut cmds),
        }
        self.step_hop(now_ms, dt, m);
        self.step_dissolve(now_ms, dt, m);
        self.step_particles(now_ms, dt);
        self.step_tilt(now_ms, dt, m);
        cmds
    }

    pub fn on_down(
        &mut self,
        now_ms: i64,
        raw_x: f32,
        raw_y: f32,
        m: &Metrics,
        cfg: &BrainConfig,
    ) -> Vec<BrainCommand> {
        let mut cmds = Vec::new();
        if self.state == BrainState::Flee {
            return cmds;
        }
        self.last_now_ms = now_ms;
        self.down_t = now_ms;
        self.prev_raw_x = raw_x;
        self.prev_raw_y = raw_y;
        self.down_raw_x = raw_x;
        self.down_raw_y = raw_y;
        self.moved = false;
        self.petted = false;
        self.drag_said = false;
        self.drag_vx = 0.0;
        self.last_move_at = 0;
        self.next_drag_spark = 0;
        self.touch_hist.clear();
        self.touch_hist.push(Sample {
            t: now_ms,
            x: raw_x,
            y: raw_y,
        });
        self.last_interaction = now_ms;
        self.pre_down_state = self.state;
        self.pre_down_vx = self.vx;
        self.pre_down_vy = self.vy;
        if self.state == BrainState::Sleep {
            self.wake(now_ms, cfg, &mut cmds);
        }
        cmds.push(BrainCommand::SchedulePetHold);
        let _ = m;
        cmds
    }

    pub fn on_move(
        &mut self,
        now_ms: i64,
        raw_x: f32,
        raw_y: f32,
        m: &Metrics,
        cfg: &BrainConfig,
    ) -> Vec<BrainCommand> {
        let mut cmds = Vec::new();
        if self.state == BrainState::Flee {
            return cmds;
        }
        self.last_now_ms = now_ms;
        let dx = raw_x - self.prev_raw_x;
        let dy = raw_y - self.prev_raw_y;
        if !self.moved
            && ((raw_x - self.down_raw_x).abs() > TOUCH_SLOP * m.density
                || (raw_y - self.down_raw_y).abs() > TOUCH_SLOP * m.density)
        {
            self.moved = true;
            cmds.push(BrainCommand::CancelPetHold);
            self.state = BrainState::Drag;
            self.squash_until = now_ms + 140;
            if !self.drag_said {
                self.drag_said = true;
                self.say("drag", DRAG_MS, now_ms, cfg, &mut cmds);
            }
        }
        if self.moved {
            self.x += dx;
            self.y += dy;
            self.clamp_xy(m);
            self.last_interaction = now_ms;
            self.last_move_at = now_ms;
            self.touch_hist.push(Sample {
                t: now_ms,
                x: raw_x,
                y: raw_y,
            });
            while self.touch_hist.len() > 2 && now_ms - self.touch_hist[0].t > 160 {
                self.touch_hist.remove(0);
            }
            if self.touch_hist.len() >= 2 {
                let n = self.touch_hist.len();
                let a = self.touch_hist[n - 2];
                let b = self.touch_hist[n - 1];
                let dt = (b.t - a.t) as f32 / 1000.0;
                if dt > 0.005 {
                    self.drag_vx = (b.x - a.x) / dt;
                    let speed = self.drag_vx.hypot((b.y - a.y) / dt);
                    if now_ms >= self.next_drag_spark && speed > m.unit * 26.0 {
                        self.next_drag_spark = now_ms + 140;
                        self.spawn_particle("spark", now_ms, m);
                    }
                }
            }
        }
        self.prev_raw_x = raw_x;
        self.prev_raw_y = raw_y;
        cmds
    }

    pub fn on_up(
        &mut self,
        now_ms: i64,
        cancelled: bool,
        m: &Metrics,
        cfg: &BrainConfig,
    ) -> Vec<BrainCommand> {
        let mut cmds = Vec::new();
        if self.state == BrainState::Flee {
            return cmds;
        }
        self.last_now_ms = now_ms;
        cmds.push(BrainCommand::CancelPetHold);
        let dt_sec = (now_ms - self.down_t) as f32 / 1000.0;
        if cancelled {
            if matches!(
                self.pre_down_state,
                BrainState::Fly | BrainState::Walk | BrainState::Pet | BrainState::Sleep
            ) {
                self.state = self.pre_down_state;
                self.vx = self.pre_down_vx;
                self.vy = self.pre_down_vy;
            } else {
                self.state = BrainState::Idle;
                self.vx = 0.0;
                self.vy = 0.0;
            }
            self.last_interaction = now_ms;
            cmds.push(BrainCommand::SavePos);
        } else if self.petted {
            self.state = BrainState::Idle;
            self.last_interaction = now_ms;
            self.set_expr("happy", 2200, now_ms);
            self.hop(40.0, m);
        } else if !self.moved && dt_sec < 0.35 {
            self.tap(now_ms, m, cfg, &mut cmds);
        } else if self.moved {
            let mut rvx = 0.0f32;
            let mut rvy = 0.0f32;
            if self.touch_hist.len() >= 2 {
                let a = self.touch_hist[0];
                let b = self.touch_hist[self.touch_hist.len() - 1];
                let dt = (b.t - a.t) as f32 / 1000.0;
                if dt > 0.005 && now_ms - b.t < 120 {
                    rvx = (b.x - a.x) / dt;
                    rvy = (b.y - a.y) / dt;
                }
            }
            let fly_limit = 750.0 * m.unit;
            rvx = rvx.clamp(-fly_limit, fly_limit);
            rvy = rvy.clamp(-fly_limit, fly_limit);
            let speed = rvx.hypot(rvy);
            if speed > 87.5 * m.unit {
                self.state = BrainState::Fly;
                self.vx = rvx;
                self.vy = rvy;
                if speed > 312.0 * m.unit {
                    self.say("throw", DRAG_MS, now_ms, cfg, &mut cmds);
                }
            } else if cfg.gravity && self.y < max_y(m) - 2.0 * m.density {
                self.state = BrainState::Fly;
                self.vx = rvx;
                self.vy = rvy;
            } else {
                self.state = BrainState::Idle;
                self.last_interaction = now_ms;
                cmds.push(BrainCommand::SavePos);
            }
        }
        cmds
    }

    pub fn on_pet_hold(
        &mut self,
        now_ms: i64,
        m: &Metrics,
        cfg: &BrainConfig,
    ) -> Vec<BrainCommand> {
        let mut cmds = Vec::new();
        if self.state == BrainState::Flee {
            return cmds;
        }
        self.last_now_ms = now_ms;
        self.petted = true;
        self.state = BrainState::Pet;
        self.last_interaction = now_ms;
        self.pet_until = now_ms + 12000;
        cmds.push(BrainCommand::Purr);
        self.say("pet", BUBBLE_MS, now_ms, cfg, &mut cmds);
        let _ = m;
        cmds
    }

    pub fn greeting(&mut self, now_ms: i64, m: &Metrics, cfg: &BrainConfig) -> Vec<BrainCommand> {
        let mut cmds = Vec::new();
        self.last_now_ms = now_ms;
        self.hop(55.0, m);
        self.wave_until = now_ms + 1600;
        self.say("hello", BUBBLE_MS, now_ms, cfg, &mut cmds);
        cmds
    }

    pub fn react_clip(
        &mut self,
        clip: Clip,
        event: ReactionEvent,
        now_ms: i64,
        m: &Metrics,
        cfg: &BrainConfig,
    ) -> Vec<BrainCommand> {
        let mut cmds = Vec::new();
        if self.state == BrainState::Flee {
            return cmds;
        }
        self.last_now_ms = now_ms;
        match clip {
            Clip::Happy => {
                if self.state == BrainState::Sleep {
                    self.wake(now_ms, cfg, &mut cmds);
                }
                self.set_expr("happy", 1500, now_ms);
                self.hop(45.0, m);
            }
            Clip::Surprised => {
                if self.state == BrainState::Sleep {
                    self.wake(now_ms, cfg, &mut cmds);
                }
                self.set_expr("surprised", 1000, now_ms);
                self.squash_until = now_ms + 120;
                if event == ReactionEvent::Shake {
                    self.say("shake", BUBBLE_MS, now_ms, cfg, &mut cmds);
                }
            }
            Clip::Dance => {
                cmds.extend(self.set_dance(true, now_ms, m, cfg));
            }
            Clip::Flee => {
                self.set_expr("angry", 1500, now_ms);
            }
            _ => {}
        }
        cmds
    }

    pub fn set_dance(
        &mut self,
        active: bool,
        now_ms: i64,
        m: &Metrics,
        cfg: &BrainConfig,
    ) -> Vec<BrainCommand> {
        let mut cmds = Vec::new();
        let want = active && cfg.dance_pref;
        if self.dancing == want {
            return cmds;
        }
        self.last_now_ms = now_ms;
        self.dancing = want;
        if want {
            if self.state == BrainState::Sleep {
                self.state = BrainState::Idle;
            }
            if self.dissolve != 0.0 || self.dissolve_target != 0.0 {
                self.dissolve = 0.0;
                self.dissolve_target = 0.0;
            }
            self.last_interaction = now_ms;
            self.dance_next = now_ms + DANCE_BEAT_MS / 2;
            self.say("dance", BUBBLE_MS, now_ms, cfg, &mut cmds);
        }
        let _ = m;
        cmds
    }

    pub fn snapshot(&self, now_ms: i64, m: &Metrics) -> BrainSnapshot {
        let mut eyes = EyesKind::Normal;
        let mut arms = ArmsKind::Normal;
        let mut legs = LegsKind::Stand;
        let mut squash: i32 = 0;
        let mut blush = false;
        let mut effective_look = self.look;

        match self.state {
            BrainState::Drag => {
                eyes = EyesKind::Surprised;
                let beat = (now_ms / 170) % 2 == 0;
                arms = if beat {
                    ArmsKind::Wave1
                } else {
                    ArmsKind::Wave2
                };
                legs = if beat {
                    LegsKind::Dangle1
                } else {
                    LegsKind::Dangle2
                };
            }
            BrainState::Fly | BrainState::Flee => {
                eyes = EyesKind::Surprised;
                arms = ArmsKind::Up;
                legs = LegsKind::Dangle;
            }
            BrainState::Pet => {
                eyes = EyesKind::Happy;
                blush = true;
                squash = if (now_ms / 333) % 2 == 0 { 1 } else { 0 };
                effective_look = 0;
            }
            BrainState::Sleep => {
                eyes = EyesKind::Sleep;
                arms = ArmsKind::Tuck;
                legs = LegsKind::Tuck;
                effective_look = 0;
            }
            BrainState::Walk => {
                legs = if (now_ms / 143) % 2 == 0 {
                    LegsKind::Walk1
                } else {
                    LegsKind::Walk2
                };
            }
            BrainState::Idle => {}
        }

        if (self.state == BrainState::Idle || self.state == BrainState::Walk)
            && now_ms < self.wave_until
        {
            arms = if (now_ms / 200) % 2 == 0 {
                ArmsKind::Wave1
            } else {
                ArmsKind::Wave2
            };
        }

        if self.dancing && (self.state == BrainState::Idle || self.state == BrainState::Walk) {
            eyes = EyesKind::Happy;
            blush = true;
            effective_look = 0;
            let beat = (now_ms / (DANCE_BEAT_MS / 2)) % 2 == 0;
            squash = if beat { 1 } else { 0 };
            arms = if beat {
                ArmsKind::Wave1
            } else {
                ArmsKind::Wave2
            };
            legs = if beat {
                LegsKind::Dangle
            } else {
                LegsKind::Stand
            };
        }

        if self.hop_active && (self.state == BrainState::Idle || self.state == BrainState::Walk) {
            legs = LegsKind::Dangle;
            if self.hop_vy < 0.0 {
                squash = -1;
                arms = ArmsKind::Up;
            }
        }

        if !self.expr.is_empty() && now_ms < self.expr_until && self.state != BrainState::Sleep {
            eyes = eyes_kind(&self.expr);
            if self.expr == "happy" {
                blush = true;
            }
        }
        if now_ms < self.squash_until && squash == 0 {
            squash = 1;
        }
        if eyes == EyesKind::Normal
            && (self.state == BrainState::Idle || self.state == BrainState::Walk)
            && now_ms < self.blink_until
        {
            eyes = EyesKind::Blink;
        }
        if legs == LegsKind::Tuck && squash != 0 {
            squash = 0;
        }
        let mouth_open = self.state != BrainState::Sleep && self.bubble_until > now_ms;

        let pose = BodyParams {
            eyes,
            arms,
            legs,
            squash,
            blush,
            mouth_open,
            look: effective_look,
            dissolve: self.dissolve,
            palette_index: 0,
        };

        let rot = if self.state == BrainState::Flee {
            0.0
        } else {
            self.tilt
        };
        let (cx0, cy0, cw, ch): (f32, f32, f32, f32) =
            if self.dissolve >= 1.0 && self.state != BrainState::Flee {
                (4.0, 8.0, 10.0, 3.0)
            } else {
                (1.0, 2.0, 16.0, 11.0)
            };
        let geo_rot = if self.state == BrainState::Drag || self.state == BrainState::Fly {
            25.0
        } else {
            rot
        };
        let rad = geo_rot.to_radians();
        let cos_abs = rad.cos().abs();
        let sin_abs = rad.sin().abs();
        let w_cells = cw * cos_abs + ch * sin_abs;
        let h_cells = cw * sin_abs + ch * cos_abs;
        let pad_x = (w_cells - cw) / 2.0 * m.unit;
        let pad_y = (h_cells - ch) / 2.0 * m.unit;
        let hit_w = w_cells * m.unit;
        let hit_h = h_cells * m.unit;
        let hit_ox = cx0 * m.unit - pad_x;
        let hit_oy = cy0 * m.unit - pad_y;

        let particles = self
            .particles
            .iter()
            .map(|p| {
                let age = (now_ms - p.born) as f32 / p.ttl as f32;
                ParticleView {
                    kind: p.kind.clone(),
                    x: p.x,
                    y: p.y,
                    w: p.w,
                    h: p.h,
                    alpha_fraction: (1.0 - age).clamp(0.0, 1.0),
                }
            })
            .collect();

        BrainSnapshot {
            x: self.x,
            y: self.y,
            state: self.state,
            pose,
            particles,
            hit_w,
            hit_h,
            hit_ox,
            hit_oy,
            rise: self.body_rise(),
            hop_active: self.hop_active,
            dancing: self.dancing,
            dissolve: self.dissolve,
            dissolve_target: self.dissolve_target,
            tilt: if self.state == BrainState::Flee { 0.0 } else { self.tilt },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::Clip;
    use crate::reactions::ReactionEvent;
    use crate::sprite_body::{ArmsKind, EyesKind};

    fn metrics() -> Metrics {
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

    fn cfg() -> BrainConfig {
        BrainConfig {
            wander: true,
            gravity: true,
            dance_pref: true,
            phrases: true,
            screen_active: true,
            sleep_seconds: 180,
        }
    }

    fn fresh(seed: u64) -> OverlayBrain {
        let m = metrics();
        let mut b = OverlayBrain::new(seed);
        b.reset(0, false, None, &m);
        b
    }

    fn do_tap(
        b: &mut OverlayBrain,
        down_ms: i64,
        m: &Metrics,
        c: &BrainConfig,
    ) -> Vec<BrainCommand> {
        let _ = b.on_down(down_ms, 100.0, 100.0, m, c);
        b.on_up(down_ms + 50, false, m, c)
    }

    #[test]
    fn walk_reaches_target_idle_and_save_pos() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(7);
        let start = b.snapshot(0, &m);
        b.state = BrainState::Walk;
        b.walk_target = start.x + 20.0;
        let mut saw_save_pos = false;
        let mut now = 16;
        for _ in 0..100 {
            let cmds = b.step(now, 0.016, &m, &c);
            if cmds.contains(&BrainCommand::SavePos) {
                saw_save_pos = true;
            }
            now += 16;
            if b.snapshot(now, &m).state == BrainState::Idle {
                break;
            }
        }
        assert!(saw_save_pos);
        assert_eq!(b.snapshot(now, &m).state, BrainState::Idle);
    }

    #[test]
    fn sleep_timeout_enters_sleep_and_dissolves() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(11);
        let cmds = b.step(181_000, 0.016, &m, &c);
        let snap = b.snapshot(181_000, &m);
        assert_eq!(snap.state, BrainState::Sleep);
        assert_eq!(snap.dissolve_target, 1.0);
        assert!(cmds.iter().any(|cmd| matches!(cmd, BrainCommand::Say { category, duration_ms: 2000 } if category == "sleep")));
    }

    #[test]
    fn blink_scheduling_returns_to_normal_after_blink_until() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(13);
        let _ = b.step(2000, 0.016, &m, &c);
        assert_eq!(b.snapshot(2100, &m).pose.eyes, EyesKind::Blink);
        assert_eq!(b.snapshot(2130, &m).pose.eyes, EyesKind::Normal);
    }

    #[test]
    fn single_tap_hops() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(17);
        let _ = do_tap(&mut b, 1000, &m, &c);
        assert!(b.snapshot(1050, &m).hop_active);
    }

    #[test]
    fn double_tap_happy_expr() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(19);
        let _ = do_tap(&mut b, 1000, &m, &c);
        let _ = do_tap(&mut b, 1200, &m, &c);
        assert_eq!(b.snapshot(1250, &m).pose.eyes, EyesKind::Happy);
    }

    #[test]
    fn four_taps_angry_expr() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(23);
        for t in [1000i64, 1400, 1800, 2200] {
            let _ = do_tap(&mut b, t, &m, &c);
        }
        assert_eq!(b.snapshot(2250, &m).pose.eyes, EyesKind::Angry);
    }

    #[test]
    fn eight_taps_flee() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(29);
        for i in 0..8i64 {
            let _ = do_tap(&mut b, 1000 + i * 200, &m, &c);
        }
        assert_eq!(b.snapshot(2450, &m).state, BrainState::Flee);
    }

    #[test]
    fn fly_gravity_fling_lands_idle() {
        let m = metrics();
        let c = cfg();
        let mut b = OverlayBrain::new(31);
        b.reset(0, false, Some((400.0, 1000.0)), &m);
        let _ = b.on_down(1000, 500.0, 1000.0, &m, &c);
        let _ = b.on_move(1050, 500.0, 900.0, &m, &c);
        let _ = b.on_move(1100, 500.0, 800.0, &m, &c);
        let _ = b.on_up(1120, false, &m, &c);
        assert_eq!(b.snapshot(1120, &m).state, BrainState::Fly);
        assert!(b.vy < -1900.0);
        let y0 = b.snapshot(1120, &m).y;
        let _ = b.step(1136, 0.016, &m, &c);
        assert!(b.vy > -2000.0);
        assert!(b.snapshot(1136, &m).y < y0);
        let mut landed = false;
        let mut now = 1136;
        for _ in 0..1000 {
            now += 16;
            let _ = b.step(now, 0.016, &m, &c);
            if b.snapshot(now, &m).state == BrainState::Idle {
                landed = true;
                break;
            }
        }
        assert!(landed);
    }

    #[test]
    fn pet_hold_pets_and_purrs() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(37);
        let down_cmds = b.on_down(1000, 100.0, 100.0, &m, &c);
        assert!(down_cmds.contains(&BrainCommand::SchedulePetHold));
        let cmds = b.on_pet_hold(1450, &m, &c);
        assert!(cmds.contains(&BrainCommand::Purr));
        assert_eq!(b.snapshot(1450, &m).state, BrainState::Pet);
    }

    #[test]
    fn greeting_waves_after_hop() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(41);
        let cmds = b.greeting(1000, &m, &c);
        assert!(cmds
            .iter()
            .any(|cmd| matches!(cmd, BrainCommand::Say { category, .. } if category == "hello")));
        let mut now = 1150;
        for _ in 0..10 {
            let _ = b.step(now, 0.15, &m, &c);
            if !b.snapshot(now, &m).hop_active {
                break;
            }
            now += 150;
        }
        let snap = b.snapshot(now, &m);
        assert!(!snap.hop_active);
        assert!(matches!(snap.pose.arms, ArmsKind::Wave1 | ArmsKind::Wave2));
    }

    #[test]
    fn react_happy_wakes_sleeping() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(43);
        let _ = b.step(181_000, 0.016, &m, &c);
        assert_eq!(b.snapshot(181_000, &m).state, BrainState::Sleep);
        let _ = b.react_clip(Clip::Happy, ReactionEvent::TouchTap, 182_000, &m, &c);
        let snap = b.snapshot(182_000, &m);
        assert_eq!(snap.state, BrainState::Idle);
        assert_eq!(snap.pose.eyes, EyesKind::Happy);
    }

    #[test]
    fn set_dance_true_says_dance() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(47);
        let cmds = b.set_dance(true, 1000, &m, &c);
        assert!(b.snapshot(1000, &m).dancing);
        assert!(cmds
            .iter()
            .any(|cmd| matches!(cmd, BrainCommand::Say { category, .. } if category == "dance")));
    }

    #[test]
    fn determinism_same_seed_same_stream() {
        fn scripted(seed: u64) -> (Vec<Vec<BrainCommand>>, Vec<BrainSnapshot>) {
            let m = metrics();
            let c = cfg();
            let mut b = OverlayBrain::new(seed);
            b.reset(0, false, None, &m);
            let mut all_cmds = Vec::new();
            let mut snaps = Vec::new();
            for i in 0..600i64 {
                let now = i * 50;
                let mut cmds = Vec::new();
                if i == 20 {
                    cmds.extend(b.on_down(now, 500.0, 1000.0, &m, &c));
                }
                if i == 21 {
                    cmds.extend(b.on_move(now, 560.0, 900.0, &m, &c));
                }
                if i == 22 {
                    cmds.extend(b.on_move(now, 620.0, 800.0, &m, &c));
                }
                if i == 23 {
                    cmds.extend(b.on_up(now, false, &m, &c));
                }
                if i == 100 {
                    cmds.extend(b.greeting(now, &m, &c));
                }
                if i == 150 {
                    cmds.extend(b.on_down(now, 200.0, 200.0, &m, &c));
                }
                if i == 159 {
                    cmds.extend(b.on_pet_hold(now, &m, &c));
                }
                if i == 160 {
                    cmds.extend(b.on_up(now, false, &m, &c));
                }
                if i == 200 {
                    cmds.extend(b.react_clip(Clip::Surprised, ReactionEvent::Shake, now, &m, &c));
                }
                if i == 250 {
                    cmds.extend(b.set_dance(true, now, &m, &c));
                }
                if i == 260 {
                    cmds.extend(b.set_dance(false, now, &m, &c));
                }
                let dt = 0.016 + ((i % 3) as f32) * 0.002;
                cmds.extend(b.step(now, dt, &m, &c));
                snaps.push(b.snapshot(now, &m));
                all_cmds.push(cmds);
            }
            (all_cmds, snaps)
        }
        let a = scripted(42);
        let b = scripted(42);
        assert_eq!(a.0, b.0);
        assert_eq!(a.1, b.1);
    }

    #[test]
    fn flee_dissolve_spawns_blocks() {
        let m = metrics();
        let c = cfg();
        let mut b = fresh(53);
        for i in 0..8i64 {
            let _ = do_tap(&mut b, 1000 + i * 200, &m, &c);
        }
        assert_eq!(b.snapshot(2450, &m).state, BrainState::Flee);
        let mut now = 2500;
        let mut found = false;
        for _ in 0..20 {
            let _ = b.step(now, 0.05, &m, &c);
            if b.snapshot(now, &m)
                .particles
                .iter()
                .any(|p| p.kind == "block")
            {
                found = true;
                break;
            }
            now += 50;
        }
        assert!(found);
    }
}
