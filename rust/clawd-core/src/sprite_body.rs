//! Порт геометрии тела спрайта: PetOverlay.kt drawSprite (1461),
//! drawSleepPile (1417), cellHash (818) и blend (1611).
//!
//! Координаты — клетки сетки 18x13 (как ox + x * u в Kotlin, без самого
//! смещения окна/поворота). Порядок rect-ов и перекрытия сохранены как в
//! Kotlin: сначала ноги, потом руки, тело, глаза/румянец по сторонам, рот.
//! При dissolve <= 0 rect-ы слитые (ровно вызовы px(...) в Kotlin),
//! при dissolve > 0 каждый px(...) раскрывается в клетки 1x1, где
//! cell_hash(cx, cy) < dissolve пропускается (как continue в Kotlin).

use crate::sprite_data;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum EyesKind {
    Normal,
    Blink,
    Happy,
    Surprised,
    Dizzy,
    Sleep,
    Angry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ArmsKind {
    Normal,
    Up,
    Tuck,
    Wave1,
    Wave2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LegsKind {
    Stand,
    Walk1,
    Walk2,
    Dangle,
    Dangle1,
    Dangle2,
    Tuck,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct CellRect {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub color: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BodyParams {
    pub eyes: EyesKind,
    pub arms: ArmsKind,
    pub legs: LegsKind,
    pub squash: i32,
    pub blush: bool,
    pub mouth_open: bool,
    pub look: i32,
    pub dissolve: f32,
    pub palette_index: i32,
}

/// Точный порт Kotlin cellHash (PetOverlay.kt:818-823).
///
/// Kotlin Int переполняется с wrap, shr — арифметический сдвиг i32,
/// поэтому здесь wrapping_mul/wrapping_add и >> на i32.
pub fn cell_hash(cx: i32, cy: i32) -> f32 {
    let mut h = cx
        .wrapping_mul(374761393)
        .wrapping_add(cy.wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0x7FFF_FFFF) as f32 / 0x7FFF_FFFF as f32
}

/// Порт Kotlin blend (PetOverlay.kt:1611): поканально
/// (a + (b - a) * t).toInt() (truncate к нулю), альфа всегда 0xFF.
fn blend(a: u32, b: u32, t: f32) -> u32 {
    let ar = ((a >> 16) & 0xFF) as f32;
    let ag = ((a >> 8) & 0xFF) as f32;
    let ab = (a & 0xFF) as f32;
    let br = ((b >> 16) & 0xFF) as f32;
    let bg = ((b >> 8) & 0xFF) as f32;
    let bb = (b & 0xFF) as f32;
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bl = (ab + (bb - ab) * t) as u32;
    0xFF00_0000 | (r << 16) | (g << 8) | bl
}

/// Порт вложенного px(...) из drawSprite (PetOverlay.kt:1477-1496).
fn push_rect(
    out: &mut Vec<CellRect>,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: u32,
    dissolve: f32,
) {
    if dissolve <= 0.0 {
        out.push(CellRect {
            x0,
            y0,
            x1,
            y1,
            color,
        });
        return;
    }
    for cy in y0..y1 {
        for cx in x0..x1 {
            if cell_hash(cx, cy) < dissolve {
                continue;
            }
            out.push(CellRect {
                x0: cx,
                y0: cy,
                x1: cx + 1,
                y1: cy + 1,
                color,
            });
        }
    }
}

/// Порт вложенной arm(side, style) (PetOverlay.kt:1528-1550).
/// Wave1/Wave2 сюда не попадают — вызывающий разрешает их как в Kotlin.
fn push_arm(
    out: &mut Vec<CellRect>,
    dissolve: f32,
    side: i32,
    style: ArmsKind,
    left: i32,
    right: i32,
    top: i32,
    color: u32,
) {
    match style {
        ArmsKind::Up => {
            if side < 0 {
                push_rect(out, left - 2, top - 1, left - 1, top + 3, color, dissolve);
                push_rect(out, left - 1, top + 2, left, top + 3, color, dissolve);
            } else {
                push_rect(out, right + 1, top - 1, right + 2, top + 3, color, dissolve);
                push_rect(out, right, top + 2, right + 1, top + 3, color, dissolve);
            }
        }
        ArmsKind::Tuck => {
            if side < 0 {
                push_rect(out, left - 1, top + 3, left, top + 5, color, dissolve);
            } else {
                push_rect(out, right, top + 3, right + 1, top + 5, color, dissolve);
            }
        }
        _ => {
            if side < 0 {
                push_rect(out, left - 2, top + 3, left, top + 5, color, dissolve);
            } else {
                push_rect(out, right, top + 3, right + 2, top + 5, color, dissolve);
            }
        }
    }
}

/// Порт drawSprite (PetOverlay.kt:1461-1609) в клеточных координатах.
///
/// Рот: в приложении drawPetBody присваивает только mouth = "open"
/// (PetOverlay.kt:1384) или оставляет null, поэтому ветка
/// else (PetOverlay.kt:1605-1607) недостижима в рабочем потоке и
/// здесь не воспроизводится: mouth_open == false — без rect-а рта.
pub fn body_cells(p: &BodyParams) -> Vec<CellRect> {
    let body_color = sprite_data::body_color(p.palette_index);
    let eye_color = sprite_data::eye_color(p.palette_index);
    let blush_color = blend(body_color, 0xFFFF4F79, 0.5);

    let mut left = 3;
    let mut right = 15;
    let mut top = 3;
    let mut bottom = 10;
    if p.squash > 0 {
        left = 2;
        right = 16;
        top = 5;
    } else if p.squash < 0 {
        left = 4;
        right = 14;
        top = 2;
    }
    if p.legs == LegsKind::Tuck {
        top += 1;
        bottom += 1;
    }

    let heights: [i32; 4] = match p.legs {
        LegsKind::Walk1 => [1, 2, 1, 2],
        LegsKind::Walk2 => [2, 1, 2, 1],
        LegsKind::Dangle => [3, 3, 3, 3],
        LegsKind::Dangle1 => [3, 2, 3, 2],
        LegsKind::Dangle2 => [2, 3, 2, 3],
        LegsKind::Tuck => [1, 1, 1, 1],
        LegsKind::Stand => [2, 2, 2, 2],
    };
    let cols = [left + 1, left + 3, right - 4, right - 2];

    let mut out = Vec::new();

    for i in 0..4 {
        push_rect(
            &mut out,
            cols[i],
            bottom,
            cols[i] + 1,
            bottom + heights[i],
            body_color,
            p.dissolve,
        );
    }

    let (left_arm, right_arm) = match p.arms {
        ArmsKind::Wave1 => (ArmsKind::Up, ArmsKind::Normal),
        ArmsKind::Wave2 => (ArmsKind::Normal, ArmsKind::Up),
        other => (other, other),
    };
    push_arm(
        &mut out, p.dissolve, -1, left_arm, left, right, top, body_color,
    );
    push_arm(
        &mut out, p.dissolve, 1, right_arm, left, right, top, body_color,
    );

    push_rect(&mut out, left, top, right, bottom, body_color, p.dissolve);

    let ey = top + 2;
    for side in [-1, 1] {
        let cx = if side < 0 {
            left + 3 + p.look
        } else {
            right - 4 + p.look
        };
        match p.eyes {
            EyesKind::Blink => {
                push_rect(&mut out, cx, ey + 1, cx + 1, ey + 2, eye_color, p.dissolve)
            }
            EyesKind::Happy => {
                push_rect(&mut out, cx - 1, ey + 1, cx, ey + 2, eye_color, p.dissolve);
                push_rect(&mut out, cx, ey, cx + 1, ey + 1, eye_color, p.dissolve);
                push_rect(
                    &mut out,
                    cx + 1,
                    ey + 1,
                    cx + 2,
                    ey + 2,
                    eye_color,
                    p.dissolve,
                );
            }
            EyesKind::Surprised => {
                push_rect(&mut out, cx, ey - 1, cx + 1, ey + 2, eye_color, p.dissolve)
            }
            EyesKind::Dizzy => {
                push_rect(&mut out, cx - 1, ey - 1, cx, ey, eye_color, p.dissolve);
                push_rect(&mut out, cx + 1, ey - 1, cx + 2, ey, eye_color, p.dissolve);
                push_rect(&mut out, cx, ey, cx + 1, ey + 1, eye_color, p.dissolve);
                push_rect(&mut out, cx - 1, ey + 1, cx, ey + 2, eye_color, p.dissolve);
                push_rect(
                    &mut out,
                    cx + 1,
                    ey + 1,
                    cx + 2,
                    ey + 2,
                    eye_color,
                    p.dissolve,
                );
            }
            EyesKind::Sleep => push_rect(
                &mut out,
                cx - 1,
                ey + 1,
                cx + 2,
                ey + 2,
                eye_color,
                p.dissolve,
            ),
            EyesKind::Angry => {
                push_rect(&mut out, cx, ey, cx + 1, ey + 2, eye_color, p.dissolve);
                let brow = if side < 0 { cx - 1 } else { cx + 1 };
                push_rect(&mut out, brow, ey - 1, brow + 1, ey, eye_color, p.dissolve);
            }
            EyesKind::Normal => push_rect(&mut out, cx, ey, cx + 1, ey + 2, eye_color, p.dissolve),
        }
        if p.blush {
            if side < 0 {
                push_rect(
                    &mut out,
                    cx - 2,
                    ey + 2,
                    cx,
                    ey + 3,
                    blush_color,
                    p.dissolve,
                );
            } else {
                push_rect(
                    &mut out,
                    cx + 1,
                    ey + 2,
                    cx + 3,
                    ey + 3,
                    blush_color,
                    p.dissolve,
                );
            }
        }
    }

    if p.mouth_open {
        let mx = (left + right) / 2;
        let my = ey + 2;
        let y1 = (my + 1).max((my + 2).min(bottom));
        push_rect(&mut out, mx - 1, my, mx + 1, y1, eye_color, p.dissolve);
    }

    out
}

/// Порт drawSleepPile (PetOverlay.kt:1417-1435) в клеточных координатах.
///
/// Kotlin добавляет базовое смещение (ox, baseY = oy + bodyH * 0.78);
/// здесь возвращаются сырые (cx, cy) относительно базовой строки.
/// Как и в Kotlin, клетки глаз рисуются поверх клеток тела в том же
/// порядке (дубли координат с цветом глаза идут после тел).
pub fn sleep_pile_cells(palette_index: i32) -> Vec<CellRect> {
    let body_color = sprite_data::body_color(palette_index);
    let eye_color = sprite_data::eye_color(palette_index);
    let mut out = Vec::with_capacity(26);
    for cx in 4..=13 {
        out.push(CellRect {
            x0: cx,
            y0: 0,
            x1: cx + 1,
            y1: 1,
            color: body_color,
        });
    }
    for cx in 5..=12 {
        out.push(CellRect {
            x0: cx,
            y0: -1,
            x1: cx + 1,
            y1: 0,
            color: body_color,
        });
    }
    for cx in 7..=10 {
        out.push(CellRect {
            x0: cx,
            y0: -2,
            x1: cx + 1,
            y1: -1,
            color: body_color,
        });
    }
    for (cx, cy) in [(7, -1), (10, -1), (6, 0), (11, 0)] {
        out.push(CellRect {
            x0: cx,
            y0: cy,
            x1: cx + 1,
            y1: cy + 1,
            color: eye_color,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> BodyParams {
        BodyParams {
            eyes: EyesKind::Normal,
            arms: ArmsKind::Normal,
            legs: LegsKind::Stand,
            squash: 0,
            blush: false,
            mouth_open: false,
            look: 0,
            dissolve: 0.0,
            palette_index: 0,
        }
    }

    fn rect(x0: i32, y0: i32, x1: i32, y1: i32, color: u32) -> CellRect {
        CellRect {
            x0,
            y0,
            x1,
            y1,
            color,
        }
    }

    #[test]
    fn normal_params_contain_body_rect() {
        let cells = body_cells(&params());
        assert!(cells.contains(&rect(3, 3, 15, 10, sprite_data::body_color(0))));
    }

    #[test]
    fn squash_adjusts_body_rect() {
        let mut p = params();
        p.squash = 1;
        assert!(body_cells(&p).contains(&rect(2, 5, 16, 10, sprite_data::body_color(0))));

        let mut p = params();
        p.squash = -1;
        assert!(body_cells(&p).contains(&rect(4, 2, 14, 10, sprite_data::body_color(0))));
    }

    #[test]
    fn tuck_legs_shift_body_down() {
        let mut p = params();
        p.legs = LegsKind::Tuck;
        assert!(body_cells(&p).contains(&rect(3, 4, 15, 11, sprite_data::body_color(0))));
    }

    #[test]
    fn walk1_leg_heights() {
        let mut p = params();
        p.legs = LegsKind::Walk1;
        let cells = body_cells(&p);
        let mut legs: Vec<&CellRect> = cells.iter().filter(|r| r.y0 == 10).collect();
        legs.sort_by_key(|r| r.x0);
        let heights: Vec<i32> = legs.iter().map(|r| r.y1 - r.y0).collect();
        assert_eq!(heights, vec![1, 2, 1, 2]);
    }

    #[test]
    fn happy_eyes_three_rects_per_side() {
        let mut p = params();
        p.eyes = EyesKind::Happy;
        let cells = body_cells(&p);
        let eye = sprite_data::eye_color(0);
        let eye_rects: Vec<&CellRect> = cells.iter().filter(|r| r.color == eye).collect();
        assert_eq!(eye_rects.len(), 6);
        assert!(eye_rects.contains(&&rect(5, 6, 6, 7, eye)));
        assert!(eye_rects.contains(&&rect(6, 5, 7, 6, eye)));
        assert!(eye_rects.contains(&&rect(7, 6, 8, 7, eye)));
    }

    #[test]
    fn dissolve_half_only_keeps_cells_with_hash_at_least_half() {
        let mut p = params();
        p.dissolve = 0.5;
        let cells = body_cells(&p);
        assert!(!cells.is_empty());
        for r in &cells {
            assert_eq!((r.x1 - r.x0, r.y1 - r.y0), (1, 1));
            assert!(cell_hash(r.x0, r.y0) >= 0.5);
        }
    }

    #[test]
    fn dissolve_zero_has_merged_rects() {
        let cells = body_cells(&params());
        assert!(cells.iter().any(|r| (r.x1 - r.x0) * (r.y1 - r.y0) > 1));
    }

    #[test]
    fn sleep_pile_contains_eye_rects_at_listed_coords() {
        let cells = sleep_pile_cells(0);
        let eye = sprite_data::eye_color(0);
        for (x, y) in [(7, -1), (10, -1), (6, 0), (11, 0)] {
            assert!(cells.contains(&rect(x, y, x + 1, y + 1, eye)));
        }
        let body = sprite_data::body_color(0);
        assert!(cells.contains(&rect(4, 0, 5, 1, body)));
        assert!(cells.contains(&rect(7, -2, 8, -1, body)));
        assert_eq!(cells.len(), 26);
    }

    #[test]
    fn cell_hash_deterministic_and_in_range_over_grid() {
        for cy in 0..13 {
            for cx in 0..18 {
                let h = cell_hash(cx, cy);
                assert_eq!(h, cell_hash(cx, cy));
                assert!((0.0..=1.0).contains(&h));
            }
        }
        for cy in -2..=0 {
            for cx in 0..18 {
                let h = cell_hash(cx, cy);
                assert_eq!(h, cell_hash(cx, cy));
                assert!((0.0..=1.0).contains(&h));
            }
        }
        assert_eq!(cell_hash(0, 0), 0.0);
    }

    #[test]
    fn mouth_open_rect_and_blush_color() {
        let mut p = params();
        p.mouth_open = true;
        p.blush = true;
        let cells = body_cells(&p);
        let eye = sprite_data::eye_color(0);
        assert!(cells.contains(&rect(8, 7, 10, 9, eye)));
        assert!(cells.iter().any(|r| r.color == 0xFFEC_6368));

        let p = params();
        let cells = body_cells(&p);
        assert!(!cells.contains(&rect(8, 7, 10, 9, eye)));
    }
}
