//! Порт PetPreviewView.kt: анимация предпросмотра питомца в единицах сетки (u = 1).
//!
//! Кадр отдаётся клетками ([PreviewCell]) и частицами ([PuffRect]) в координатах
//! сетки 18x13, поэтому вызывающий код на Kotlin только рисует готовые прямоугольники.

use crate::rng::Rng;
use crate::sprite_data::{body_color, eye_color, GRID_H, GRID_W};

const PHASE_CYCLE: f32 = 60.0;
const DEAD_DARK: u32 = 0xFF26282E;
const BLUSH_TINT: u32 = 0xFFFF4F79;
const PUFF_PLAY_COLOR: u32 = 0xFFD97757;
const PUFF_FEED_COLOR: u32 = 0xFF7BC996;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PreviewMode {
    Alive,
    Sleep,
    Dead,
    Sad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PreviewCell {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub color: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct PuffRect {
    pub cx: f32,
    pub cy: f32,
    pub half: f32,
    pub color: u32,
    pub alpha_fraction: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct ZzzPos {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PreviewFrame {
    pub cells: Vec<PreviewCell>,
    pub puffs: Vec<PuffRect>,
    pub bounce_units: f32,
    pub zzz: Option<ZzzPos>,
    pub step_delay_ms: i64,
}

struct Puff {
    px: f32,
    py: f32,
    vx: f32,
    vy: f32,
    age_ms: f32,
    ttl_ms: i64,
    side: bool,
    color: u32,
}

pub struct PreviewHandle {
    phase: f32,
    vigor: f32,
    mode: PreviewMode,
    puffs: Vec<Puff>,
    // Зеркалит Kotlin `lastPuffStep == 0L`: false до первого кадра с частицами,
    // когда dtF берётся равным 1f вместо клампнутого dt/50.
    has_last_puff_step: bool,
}

impl PreviewHandle {
    pub fn new() -> Self {
        Self {
            phase: 0.0,
            vigor: 1.0,
            mode: PreviewMode::Alive,
            puffs: Vec::new(),
            has_last_puff_step: false,
        }
    }

    pub fn set_mode(&mut self, mode: PreviewMode) {
        self.mode = mode;
    }

    pub fn set_vigor(&mut self, vigor: f32) {
        self.vigor = vigor.clamp(0.0, 1.0);
    }

    /// Спавн 7 частиц как в Kotlin burst(): kind 0 — игра (сверху), иначе корм.
    /// Размеры вьюхи — в единицах сетки; неположительный размер откатывается к 18x13,
    /// как Kotlin-фолбэк при width/height == 0 до layout.
    pub fn burst(&mut self, kind: u32, view_w_units: f32, view_h_units: f32, seed: u64) {
        let from_top = kind == 0;
        let w = if view_w_units > 0.0 {
            view_w_units
        } else {
            GRID_W as f32
        };
        let h = if view_h_units > 0.0 {
            view_h_units
        } else {
            GRID_H as f32
        };
        let mut rng = Rng::new(seed);
        for _ in 0..7 {
            // Порядок розыгрышей повторяет порядок аргументов конструктора Puff в Kotlin.
            let x = w * (0.25 + next_f32(&mut rng) * 0.5);
            let y = h * (if from_top { 0.30 } else { 0.62 }) + (next_f32(&mut rng) - 0.5);
            let vx = (next_f32(&mut rng) - 0.5) * 3.2;
            let vy = if from_top {
                -(1.6 + next_f32(&mut rng) * 2.0)
            } else {
                -(0.6 + next_f32(&mut rng) * 1.2)
            };
            let ttl_ms = 900 + rng.below(500) as i64;
            self.puffs.push(Puff {
                px: x,
                py: y,
                vx,
                vy,
                age_ms: 0.0,
                ttl_ms,
                side: from_top,
                color: if from_top {
                    PUFF_PLAY_COLOR
                } else {
                    PUFF_FEED_COLOR
                },
            });
        }
    }

    pub fn frame(
        &mut self,
        running: bool,
        visible: bool,
        color_index: i32,
        dt_ms: i64,
    ) -> PreviewFrame {
        // Kotlin: alive включает SAD; фаза крутится у Alive/Sad/Sleep.
        let alive = matches!(self.mode, PreviewMode::Alive | PreviewMode::Sad);
        let sleeping = self.mode == PreviewMode::Sleep;
        if (alive || sleeping) && running && visible {
            // 1/3 за кадр на 60 fps == dt/50 при dt в миллисекундах.
            self.phase = (self.phase + dt_ms as f32 / 50.0).rem_euclid(PHASE_CYCLE);
        }
        let step_delay_ms = match self.mode {
            PreviewMode::Alive => 16,
            PreviewMode::Sleep => 40,
            PreviewMode::Sad => 200,
            PreviewMode::Dead => 0,
        };

        let dead = self.mode == PreviewMode::Dead;
        let raw_body = body_color(color_index);
        let raw_eye = eye_color(color_index);
        // Blush в Kotlin считается от исходного bodyColor до dead-смещения (и при dead не рисуется).
        let blush_color = blend(raw_body, BLUSH_TINT, 0.5);
        let (body_col, eye_col) = if dead {
            (
                blend(raw_body, DEAD_DARK, 0.68),
                blend(raw_eye, DEAD_DARK, 0.68),
            )
        } else {
            (raw_body, raw_eye)
        };

        let animating = alive && self.mode == PreviewMode::Alive;
        let bounce_units = if animating {
            -(self.phase / PHASE_CYCLE * std::f32::consts::TAU)
                .sin()
                .abs()
                * (0.25 + 0.35 * self.vigor)
        } else {
            0.0
        };
        let blink = animating && (30.0..=33.0).contains(&self.phase);
        let walk = animating && self.phase < 30.0;

        let left = 3;
        let right = 15;
        let top = 3;
        let bottom = 10;

        let mut cells: Vec<PreviewCell> = Vec::new();
        macro_rules! px {
            ($x0:expr, $y0:expr, $x1:expr, $y1:expr, $c:expr) => {
                cells.push(PreviewCell {
                    x0: $x0,
                    y0: $y0,
                    x1: $x1,
                    y1: $y1,
                    color: $c,
                })
            };
        }

        let heights: [i32; 4] = if walk {
            if self.phase < 15.0 {
                [1, 2, 1, 2]
            } else {
                [2, 1, 2, 1]
            }
        } else {
            [2, 2, 2, 2]
        };
        let cols = [left + 1, left + 3, right - 4, right - 2];
        for i in 0..4 {
            px!(cols[i], bottom, cols[i] + 1, bottom + heights[i], body_col);
        }
        px!(left - 2, top + 3, left, top + 5, body_col);
        px!(right, top + 3, right + 2, top + 5, body_col);
        px!(left, top, right, bottom, body_col);

        let ey = top + 2;
        for side in [-1, 1] {
            let cx = if side < 0 { left + 3 } else { right - 4 };
            if dead {
                px!(cx, ey, cx + 1, ey + 1, eye_col);
                px!(cx + 1, ey + 1, cx + 2, ey + 2, eye_col);
                px!(cx + 1, ey, cx + 2, ey + 1, eye_col);
                px!(cx, ey + 1, cx + 1, ey + 2, eye_col);
            } else if blink || sleeping {
                px!(cx, ey + 1, cx + 1, ey + 2, eye_col);
            } else {
                px!(cx, ey, cx + 1, ey + 2, eye_col);
            }
            if !dead {
                if side < 0 {
                    px!(cx - 2, ey + 2, cx, ey + 3, blush_color);
                } else {
                    px!(cx + 1, ey + 2, cx + 3, ey + 3, blush_color);
                }
            }
        }

        // У dead mouthColor считается уже от приглушённого eyeColor (как переменная в Kotlin).
        let mouth_color = if dead {
            blend(eye_col, DEAD_DARK, 0.4)
        } else {
            eye_col
        };
        if dead {
            px!(8, top + 6, 10, top + 7, mouth_color);
        } else if self.mode == PreviewMode::Sad {
            px!(7, top + 6, 8, top + 7, mouth_color);
            px!(8, top + 7, 10, top + 8, eye_col);
        } else {
            px!(7, top + 6, 11, top + 7, mouth_color);
        }

        let zzz = if sleeping && running && visible {
            // drawText в Kotlin: "Z" от (right*u - 1.2u, top*u + 1.2u), "z" от (right*u + 1.4u, top*u - 0.2u),
            // оба с + bounce + bob*0.8u; bounce во сне равен нулю.
            let bob = (self.phase / PHASE_CYCLE * std::f32::consts::TAU).sin();
            Some(ZzzPos {
                x1: right as f32 - 1.2,
                y1: top as f32 + 1.2 + bounce_units + bob * 0.8,
                x2: right as f32 + 1.4,
                y2: top as f32 - 0.2 + bounce_units + bob * 0.8,
            })
        } else {
            None
        };

        let puffs = self.update_puffs(dt_ms);

        PreviewFrame {
            cells,
            puffs,
            bounce_units,
            zzz,
            step_delay_ms,
        }
    }

    fn update_puffs(&mut self, dt_ms: i64) -> Vec<PuffRect> {
        if self.puffs.is_empty() {
            return Vec::new();
        }
        // Kotlin: первый кадр с частицами идёт с dtF = 1f, дальше — dt, клампнутый в [1, 100] мс, / 50.
        let dt_f = if !self.has_last_puff_step {
            1.0
        } else {
            dt_ms.clamp(1, 100) as f32 / 50.0
        };
        self.has_last_puff_step = true;
        let step_ms = dt_ms.max(0) as f32;

        let old = std::mem::take(&mut self.puffs);
        let mut alive_puffs = Vec::with_capacity(old.len());
        let mut out = Vec::with_capacity(old.len());
        for mut p in old {
            p.age_ms += step_ms;
            if p.age_ms > p.ttl_ms as f32 {
                continue;
            }
            // t ограничен сверху: без клампа скорость растёт как age^2.
            let t = (p.age_ms / 20.0).min(4.0);
            p.px += (p.vx / 60.0) * t * dt_f;
            p.py += (p.vy / 60.0) * t * dt_f;
            p.vy += (if p.side { 0.18 * t } else { -0.06 * t }) * dt_f;
            p.vy = p.vy.clamp(-8.0, 8.0);
            out.push(PuffRect {
                cx: p.px,
                cy: p.py,
                half: 0.7,
                color: p.color,
                alpha_fraction: (1.0 - p.age_ms / p.ttl_ms as f32).clamp(0.0, 1.0),
            });
            alive_puffs.push(p);
        }
        self.puffs = alive_puffs;
        out
    }
}

fn blend(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| -> u32 {
        let av = ((a >> shift) & 0xFF) as f32;
        let bv = ((b >> shift) & 0xFF) as f32;
        (av + (bv - av) * t) as u32
    };
    0xFF00_0000 | ((channel(16) & 0xFF) << 16) | ((channel(8) & 0xFF) << 8) | (channel(0) & 0xFF)
}

fn next_f32(rng: &mut Rng) -> f32 {
    // Старшие 24 бита: равномерно в [0, 1).
    (rng.next_u64() >> 40) as f32 * (1.0 / 16_777_216.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_cell(frame: &PreviewFrame, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) -> bool {
        frame
            .cells
            .iter()
            .any(|c| c.x0 == x0 && c.y0 == y0 && c.x1 == x1 && c.y1 == y1 && c.color == color)
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn alive_body_cell_delay_and_tall_eyes() {
        let mut h = PreviewHandle::new();
        let f = h.frame(true, true, 0, 16);
        assert_eq!(f.step_delay_ms, 16);
        assert!(has_cell(&f, 3, 3, 15, 10, body_color(0)));
        assert!(has_cell(&f, 6, 5, 7, 7, eye_color(0)));
        assert!(has_cell(&f, 11, 5, 12, 7, eye_color(0)));
        assert!(f.zzz.is_none());
    }

    #[test]
    fn dead_uses_blended_colors_and_zero_delay() {
        let mut h = PreviewHandle::new();
        h.set_mode(PreviewMode::Dead);
        let f = h.frame(true, true, 0, 16);
        let body = blend(body_color(0), DEAD_DARK, 0.68);
        let eye = blend(eye_color(0), DEAD_DARK, 0.68);
        let mouth = blend(eye, DEAD_DARK, 0.4);
        assert_eq!(f.step_delay_ms, 0);
        assert!(approx(f.bounce_units, 0.0));
        assert!(f.zzz.is_none());
        assert!(has_cell(&f, 3, 3, 15, 10, body));
        assert!(has_cell(&f, 8, 9, 10, 10, mouth));
        assert!(has_cell(&f, 6, 5, 7, 6, eye));
        assert!(has_cell(&f, 7, 6, 8, 7, eye));
        assert!(has_cell(&f, 7, 5, 8, 6, eye));
        assert!(has_cell(&f, 6, 6, 7, 7, eye));
        let blush = blend(body_color(0), BLUSH_TINT, 0.5);
        assert!(f.cells.iter().all(|c| c.color != blush));
    }

    #[test]
    fn sleep_has_zzz_delay_40_and_short_eyes() {
        let mut h = PreviewHandle::new();
        h.set_mode(PreviewMode::Sleep);
        let f = h.frame(true, true, 0, 750);
        assert_eq!(f.step_delay_ms, 40);
        let zzz = f.zzz.expect("zzz во сне при running && visible");
        assert!(approx(zzz.x1, 13.8));
        assert!(approx(zzz.y1, 5.0));
        assert!(approx(zzz.x2, 16.4));
        assert!(approx(zzz.y2, 3.6));
        assert!(has_cell(&f, 6, 6, 7, 7, eye_color(0)));
        assert!(has_cell(&f, 11, 6, 12, 7, eye_color(0)));
        assert!(h.frame(true, false, 0, 16).zzz.is_none());
    }

    #[test]
    fn blink_window_has_short_eyes_and_frames_differ() {
        let mut h = PreviewHandle::new();
        let first = h.frame(true, true, 0, 50);
        let mut blink_frame = first.clone();
        for _ in 0..29 {
            blink_frame = h.frame(true, true, 0, 50);
        }
        assert_ne!(first, blink_frame);
        assert!(has_cell(&blink_frame, 6, 6, 7, 7, eye_color(0)));
        assert!(has_cell(&blink_frame, 11, 6, 12, 7, eye_color(0)));
        assert!(!has_cell(&blink_frame, 6, 5, 7, 7, eye_color(0)));
    }

    #[test]
    fn walk_leg_heights_swap_at_phase_15() {
        let mut h = PreviewHandle::new();
        let early = h.frame(true, true, 0, 50);
        assert!(has_cell(&early, 4, 10, 5, 11, body_color(0)));
        assert!(has_cell(&early, 6, 10, 7, 12, body_color(0)));
        let mut h2 = PreviewHandle::new();
        let mid = h2.frame(true, true, 0, 750);
        assert!(has_cell(&mid, 4, 10, 5, 12, body_color(0)));
        assert!(has_cell(&mid, 6, 10, 7, 11, body_color(0)));
    }

    #[test]
    fn sad_delay_200_and_sad_mouth() {
        let mut h = PreviewHandle::new();
        h.set_mode(PreviewMode::Sad);
        let f = h.frame(true, true, 0, 16);
        assert_eq!(f.step_delay_ms, 200);
        assert!(approx(f.bounce_units, 0.0));
        assert!(has_cell(&f, 7, 9, 8, 10, eye_color(0)));
        assert!(has_cell(&f, 8, 10, 10, 11, eye_color(0)));
        assert!(has_cell(&f, 6, 5, 7, 7, eye_color(0)));
        let blush = blend(body_color(0), BLUSH_TINT, 0.5);
        assert!(has_cell(&f, 4, 7, 6, 8, blush));
        assert!(has_cell(&f, 12, 7, 14, 8, blush));
    }

    #[test]
    fn burst_spawns_seven_then_large_dt_kills_them() {
        let mut h = PreviewHandle::new();
        h.burst(0, GRID_W as f32, GRID_H as f32, 42);
        let f = h.frame(true, true, 0, 16);
        assert_eq!(f.puffs.len(), 7);
        assert!(f.puffs.iter().all(|p| p.color == PUFF_PLAY_COLOR));
        assert!(f.puffs.iter().all(|p| approx(p.half, 0.7)));
        assert!(f
            .puffs
            .iter()
            .all(|p| (0.0..=1.0).contains(&p.alpha_fraction)));
        let gone = h.frame(true, true, 0, 5_000);
        assert!(gone.puffs.is_empty());
    }

    #[test]
    fn feed_burst_uses_feed_color_and_is_seed_deterministic() {
        let mut a = PreviewHandle::new();
        a.burst(1, GRID_W as f32, GRID_H as f32, 7);
        let fa = a.frame(true, true, 0, 16);
        assert_eq!(fa.puffs.len(), 7);
        assert!(fa.puffs.iter().all(|p| p.color == PUFF_FEED_COLOR));
        let mut b = PreviewHandle::new();
        b.burst(1, GRID_W as f32, GRID_H as f32, 7);
        let fb = b.frame(true, true, 0, 16);
        assert_eq!(fa.puffs, fb.puffs);
    }

    #[test]
    fn vigor_zero_bounce_not_larger_than_vigor_one_and_clamps() {
        let bounce_for = |vigor: f32| {
            let mut h = PreviewHandle::new();
            h.set_vigor(vigor);
            h.frame(true, true, 0, 750).bounce_units
        };
        let low = bounce_for(0.0);
        let high = bounce_for(1.0);
        assert!(approx(low, -0.25));
        assert!(approx(high, -0.6));
        assert!(low.abs() <= high.abs());
        assert!(approx(bounce_for(5.0), high));
        assert!(approx(bounce_for(-2.0), low));
    }
}
