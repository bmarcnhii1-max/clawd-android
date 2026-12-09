//! Порт `WallpaperPalette.kt`: доминирующий цвет обоев и подбор палитры питомца.
//!
//! Kotlin-сторона даунскейлит битмап до 24x24 (`WallpaperPalette.kt:77-78`)
//! и передаёт сюда сырые sampled RGB/RGBA байты. Ниже повторяется только
//! подсчёт по квантованным бакетам и усреднение из `dominantColor`
//! (`WallpaperPalette.kt:80-103`): пропуск alpha < 128, ключ бакета
//! `((r >> 4) << 8) | ((g >> 4) << 4) | (b >> 4)`, крупнейший бакет,
//! целочисленное среднее его пикселей. Ни таймеров, ни часов: чистая функция.

use crate::sprite_data::PALETTES;

/// Сторона sampled-битмапа в Kotlin: 24x24 (`WallpaperPalette.kt:77-78`).
/// Каллер передаёт уже даунскейленые байты, поэтому размер здесь — документация контракта.
pub const SAMPLE_SIZE: u32 = 24;

/// Пиксели с прозрачностью ниже порога пропускаются: `alpha < 128`
/// (`WallpaperPalette.kt:84`), то есть alpha == 128 ещё учитывается.
pub const ALPHA_THRESHOLD: u8 = 128;

/// Детерминированный фолбэк вместо Kotlin-`null`: у `dominantColor` null
/// возвращался при пустых бакетах / пустом изображении
/// (`WallpaperPalette.kt:96-99`), а в Rust сигнатура возвращает кортеж.
/// Пустой/вырожденный ввод всегда даёт `(0, 0, 0)`; семантику null для
/// вызывающего сохраняет [`try_dominant_color`] (`None` в тех же случаях).
pub const FALLBACK_COLOR: (u8, u8, u8) = (0, 0, 0);

#[derive(Clone, Copy, Debug, Default)]
struct Acc {
    r: u64,
    g: u64,
    b: u64,
    n: u64,
}

/// Доминирующий цвет sampled RGB/RGBA пикселей — версия с `Option`
/// (Kotlin-`null` при пустых бакетах, `WallpaperPalette.kt:96-99`).
///
/// - `channels == 3`: RGB, alpha считается 255;
/// - `channels == 4`: RGBA, пиксели с alpha < 128 пропускаются;
/// - любой другой `channels`, нулевые размеры или укороченный буфер —
///   `None` (не частичный подсчёт: вырожденный ввод не угадываем).
///
/// Ничьи между бакетами: Kotlin перебирал `HashMap` (порядок не задан),
/// здесь детерминированно побеждает бакет с меньшим ключом (скан по
/// возрастанию ключа, замена только при строго большем `n`).
pub fn try_dominant_color(
    pixels: &[u8],
    width: u32,
    height: u32,
    channels: u32,
) -> Option<(u8, u8, u8)> {
    if width == 0 || height == 0 {
        return None;
    }
    if channels != 3 && channels != 4 {
        return None;
    }
    let pixel_count = (width as usize).checked_mul(height as usize)?;
    let needed = pixel_count.checked_mul(channels as usize)?;
    if pixels.len() < needed {
        return None;
    }
    let stride = channels as usize;

    // 4 бита на канал: 16^3 = 4096 бакетов, ключ из `WallpaperPalette.kt:88`.
    let mut buckets = [Acc::default(); 4096];
    for i in 0..pixel_count {
        let base = i * stride;
        let (r, g, b) = if channels == 4 {
            if pixels[base + 3] < ALPHA_THRESHOLD {
                continue;
            }
            (pixels[base], pixels[base + 1], pixels[base + 2])
        } else {
            (pixels[base], pixels[base + 1], pixels[base + 2])
        };
        let key = (((r >> 4) as usize) << 8) | (((g >> 4) as usize) << 4) | ((b >> 4) as usize);
        let acc = &mut buckets[key];
        acc.r += u64::from(r);
        acc.g += u64::from(g);
        acc.b += u64::from(b);
        acc.n += 1;
    }

    // Крупнейший бакет -> средний цвет (`WallpaperPalette.kt:98-103`):
    // целочисленное деление сумм на n, без округления.
    let mut best: Option<Acc> = None;
    for acc in buckets.iter() {
        if acc.n == 0 {
            continue;
        }
        let replace = match best {
            None => true,
            Some(current) => acc.n > current.n,
        };
        if replace {
            best = Some(*acc);
        }
    }
    let best = best?;
    if best.n == 0 {
        return None;
    }
    Some((
        (best.r / best.n) as u8,
        (best.g / best.n) as u8,
        (best.b / best.n) as u8,
    ))
}

/// Доминирующий цвет sampled RGB/RGBA пикселей (`WallpaperPalette.kt:74-103`).
/// На вырожденном входе возвращает [`FALLBACK_COLOR`], см. [`try_dominant_color`].
pub fn dominant_color(pixels: &[u8], width: u32, height: u32, channels: u32) -> (u8, u8, u8) {
    try_dominant_color(pixels, width, height, channels).unwrap_or(FALLBACK_COLOR)
}

/// Индекс ближайшей палитры `Sprite` к цвету по манхэттенскому расстоянию
/// `|dr| + |dg| + |db|` по body-цветам (`WallpaperPalette.kt:24-33`).
/// Строгое `<` при замене: при равной дистанции побеждает ранний индекс.
pub fn nearest_palette(r: u8, g: u8, b: u8) -> usize {
    let mut best = 0usize;
    let mut best_dist = u32::MAX;
    for (i, palette) in PALETTES.iter().enumerate() {
        let pr = ((palette.body >> 16) & 0xFF) as u8;
        let pg = ((palette.body >> 8) & 0xFF) as u8;
        let pb = (palette.body & 0xFF) as u8;
        let d = u32::from(pr.abs_diff(r)) + u32::from(pg.abs_diff(g)) + u32::from(pb.abs_diff(b));
        if d < best_dist {
            best_dist = d;
            best = i;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgba(pixels: &[(u8, u8, u8, u8)]) -> Vec<u8> {
        pixels.iter().flat_map(|p| [p.0, p.1, p.2, p.3]).collect()
    }

    #[test]
    fn solid_color_image_gives_that_color() {
        let px = rgba(&[(10, 20, 30, 255); 16]);
        assert_eq!(dominant_color(&px, 4, 4, 4), (10, 20, 30));
    }

    #[test]
    fn solid_rgb_image_gives_that_color() {
        let mut px = Vec::new();
        for _ in 0..6 {
            px.extend_from_slice(&[200, 30, 30]);
        }
        assert_eq!(dominant_color(&px, 3, 2, 3), (200, 30, 30));
    }

    #[test]
    fn majority_color_wins() {
        // 7 красных против 3 синих в разных бакетах: крупнейший бакет - красный.
        let mut px = Vec::new();
        for _ in 0..3 {
            px.extend_from_slice(&[30, 30, 200, 255]);
        }
        for _ in 0..7 {
            px.extend_from_slice(&[200, 30, 30, 255]);
        }
        assert_eq!(dominant_color(&px, 5, 2, 4), (200, 30, 30));
    }

    #[test]
    fn bucket_members_are_averaged_with_integer_division() {
        // Оба пикселя в одном бакете (r>>4 == 1): среднее (16+31)/2 = 23.
        let px = rgba(&[(16, 0, 0, 255), (31, 0, 0, 255)]);
        assert_eq!(dominant_color(&px, 2, 1, 4), (23, 0, 0));
    }

    #[test]
    fn transparent_pixels_are_skipped_and_alpha_128_counts() {
        // alpha 127 пропускается (как в Kotlin: `< 128`), alpha 128 - нет.
        let px = rgba(&[
            (255, 0, 0, 127),
            (255, 0, 0, 127),
            (255, 0, 0, 127),
            (0, 0, 255, 128),
        ]);
        assert_eq!(dominant_color(&px, 4, 1, 4), (0, 0, 255));
        assert_eq!(try_dominant_color(&px, 4, 1, 4), Some((0, 0, 255)));
    }

    #[test]
    fn empty_and_degenerate_input_falls_back() {
        assert_eq!(dominant_color(&[], 0, 0, 4), FALLBACK_COLOR);
        assert_eq!(try_dominant_color(&[], 0, 0, 4), None);
        // Неподдерживаемое число каналов.
        assert_eq!(dominant_color(&[1, 2], 1, 1, 2), FALLBACK_COLOR);
        // Укороченный буфер: пикселей меньше, чем width*height.
        assert_eq!(dominant_color(&[1, 2, 3], 2, 2, 3), FALLBACK_COLOR);
        // Все пиксели прозрачные: бакеты пусты (Kotlin-null ветка).
        let px = rgba(&[(9, 9, 9, 0); 4]);
        assert_eq!(dominant_color(&px, 2, 2, 4), FALLBACK_COLOR);
        assert_eq!(try_dominant_color(&px, 2, 2, 4), None);
    }

    #[test]
    fn bucket_tie_breaks_to_smallest_key() {
        // По одному пикселю: (0,16,0) ключ (1<<4)=16 против (16,0,0) ключа 256.
        let px = rgba(&[(16, 0, 0, 255), (0, 16, 0, 255)]);
        assert_eq!(dominant_color(&px, 2, 1, 4), (0, 16, 0));
    }

    #[test]
    fn nearest_palette_picks_exact_palette_color() {
        for (i, palette) in PALETTES.iter().enumerate() {
            let r = ((palette.body >> 16) & 0xFF) as u8;
            let g = ((palette.body >> 8) & 0xFF) as u8;
            let b = (palette.body & 0xFF) as u8;
            assert_eq!(nearest_palette(r, g, b), i);
        }
        // Первый индекс палитры: Claude 0xD97757.
        assert_eq!(nearest_palette(0xD9, 0x77, 0x57), 0);
    }
}
