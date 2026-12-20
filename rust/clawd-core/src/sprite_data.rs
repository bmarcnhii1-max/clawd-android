//! Порт Sprite.kt: палитры, сетка и паттерны частиц.

pub const GRID_W: i32 = 18;
pub const GRID_H: i32 = 13;
// Монотонно по индексам: XS < S < M < L.
pub const SIZE_UNITS: [i32; 4] = [3, 5, 7, 9];

pub struct Palette {
    pub name: &'static str,
    pub body: u32,
        pub eye: u32,
}

pub const PALETTES: [Palette; 9] = [
    Palette { name: "Оранжевый", body: 0xFFD97757, eye: 0xFF1A1A1A },
    Palette { name: "Мятный", body: 0xFF4FBF98, eye: 0xFF12241D },
    Palette { name: "Лавандовый", body: 0xFF9B8AEE, eye: 0xFF1B1631 },
    Palette { name: "Небесный", body: 0xFF4FA8E8, eye: 0xFF0E1C29 },
    Palette { name: "Розовый", body: 0xFFEE85AE, eye: 0xFF2A1220 },
    Palette { name: "Графит", body: 0xFF5E6670, eye: 0xFFF2F2F2 },
    Palette { name: "Терракот", body: 0xFFC96F4A, eye: 0xFF2B160D },
    Palette { name: "Морская волна", body: 0xFF26A69A, eye: 0xFF0A2422 },
    Palette { name: "Магма", body: 0xFFFF6D00, eye: 0xFF2B1200 },
];

pub const HEART_COLOR: u32 = 0xFFFF5C7A;
pub const ZZZ_COLOR: u32 = 0xFF8FA3BF;
pub const SPARK_COLOR: u32 = 0xFFFFC94D;
pub const NOTE_COLOR: u32 = 0xFF6FB8FF;
pub const STAR_COLOR: u32 = 0xFFB388FF;

const HEART: [&str; 6] = [".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."];
const ZZZ: [&str; 5] = ["XXXXX", "...X.", "..X..", ".X...", "XXXXX"];
const SPARK: [&str; 5] = ["..X..", "..X..", "XX.XX", "..X..", "..X.."];
const NOTE: [&str; 6] = ["..XXXXX", "..X...X", "..X...X", "..X...X", "XXX.XXX", "XXX.XXX"];
const POOP: [&str; 7] = [
    "....X....", "...XXo...", "..XXXXX..", ".XXXXXXo.", ".XwkXwkX.", "XXXXXXXXo", "XXXXXXXXX",
];
const STAR: [&str; 6] = ["..X..", "..X..", ".XXX.", "XXXXX", ".XXX.", "..X.."];

fn particle_palette(kind: &str) -> Option<u32> {
    match kind {
        "heart" => Some(HEART_COLOR),
        "zzz" => Some(ZZZ_COLOR),
        "spark" => Some(SPARK_COLOR),
        "note" => Some(NOTE_COLOR),
        "star" => Some(STAR_COLOR),
        _ => None,
    }
}

fn poop_color(ch: char) -> Option<u32> {
    match ch {
        'X' => Some(0xFF8A5A33),
        'o' => Some(0xFFB27D4E),
        'w' => Some(0xFFFFFFFF),
        'k' => Some(0xFF1A1A1A),
        _ => None,
    }
}

pub fn count() -> usize {
    PALETTES.len()
}

pub fn sizes() -> usize {
    SIZE_UNITS.len()
}

/// `Math.floorMod`: отрицательный индекс заворачивается, а не паникует.
pub fn palette(index: i32) -> &'static Palette {
    &PALETTES[index.rem_euclid(PALETTES.len() as i32) as usize]
}

pub fn name(index: i32) -> &'static str {
    palette(index).name
}

pub fn body_color(index: i32) -> u32 {
    palette(index).body
}

pub fn eye_color(index: i32) -> u32 {
    palette(index).eye
}

pub fn unit_dp(size_index: i32) -> i32 {
    SIZE_UNITS[size_index.rem_euclid(SIZE_UNITS.len() as i32) as usize]
}

pub fn particle_rows(kind: &str) -> Option<&'static [&'static str]> {
    match kind {
        "heart" => Some(&HEART),
        "zzz" => Some(&ZZZ),
        "spark" => Some(&SPARK),
        "note" => Some(&NOTE),
        "poop" => Some(&POOP),
        "star" => Some(&STAR),
        _ => None,
    }
}

pub fn particle_scale(kind: &str, unit: f32) -> i32 {
    let raw = if kind == "poop" { unit * 0.9 } else { unit * 0.75 };
    raw.trunc().max(2.0) as i32
}

pub fn particle_color(kind: &str, ch: char) -> Option<u32> {
    if kind == "poop" {
        poop_color(ch)
    } else if ch == 'X' {
        particle_palette(kind)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_match_original() {
        assert_eq!(count(), 9);
        assert_eq!(sizes(), 4);
        assert_eq!((GRID_W, GRID_H), (18, 13));
    }

    #[test]
    fn first_palette_is_orange() {
        assert_eq!(PALETTES[0].name, "Оранжевый");
        assert_eq!(PALETTES[0].body, 0xFFD97757);
        assert_eq!(PALETTES[0].eye, 0xFF1A1A1A);
    }

    #[test]
    fn negative_index_wraps_like_floor_mod() {
        assert_eq!(name(-1), "Магма");
        assert_eq!(body_color(-1), 0xFFFF6D00);
        assert_eq!(unit_dp(-1), 9);
        assert_eq!(unit_dp(-2), 7);
    }

    #[test]
    fn particle_rows_are_the_original_patterns() {
        assert_eq!(particle_rows("heart").unwrap()[0], ".XX.XX.");
        assert_eq!(particle_rows("heart").unwrap().len(), 6);
        assert_eq!(particle_rows("poop").unwrap().len(), 7);
        assert!(particle_rows("unknown").is_none());
    }

    #[test]
    fn particle_scale_truncates_and_clamps() {
        assert_eq!(particle_scale("heart", 10.0), 7);
        assert_eq!(particle_scale("poop", 10.0), 9);
        assert_eq!(particle_scale("heart", 1.0), 2);
    }

    #[test]
    fn particle_colors_map_like_original() {
        assert_eq!(particle_color("heart", 'X'), Some(HEART_COLOR));
        assert_eq!(particle_color("heart", '.'), None);
        assert_eq!(particle_color("poop", 'X'), Some(0xFF8A5A33));
        assert_eq!(particle_color("poop", 'o'), Some(0xFFB27D4E));
        assert_eq!(particle_color("poop", 'w'), Some(0xFFFFFFFF));
        assert_eq!(particle_color("poop", 'k'), Some(0xFF1A1A1A));
    }
}
