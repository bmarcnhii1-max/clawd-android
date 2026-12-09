//! Порт `PetSounds.kt`: спецификации синтезированных звуков, без PCM и без `AudioTrack`.
//!
//! Kotlin синтезировал сэмплы на лету при 22050 Гц (`PetSounds.kt:16`).
//! Здесь — только данные: частоты, тайминги и параметры огибающих 1-в-1.
//! Шум `munch` смоделирован seeded-спецификацией (см. [`NoiseBurst`]),
//! сэмплы не генерируются. Разрешения/Executor из Kotlin в чистую логику не входят.

/// Частота дискретизации: `RATE = 22050` (`PetSounds.kt:16`).
pub const SAMPLE_RATE: u32 = 22050;

/// Усиление синуса: `sin(phase) * Short.MAX_VALUE * 0.3` (`PetSounds.kt:71-72`).
pub const SINE_GAIN: f32 = 0.3;

// --- chirp: две восходящие ноты (`PetSounds.kt:87-99`) ---

/// Пары (стартовая, конечная) частоты нот chirp (`PetSounds.kt:88`).
pub const CHIRP_NOTES_HZ: [(f32, f32); 2] = [(700.0, 1050.0), (900.0, 1400.0)];
/// Сэмплов на ноту: `RATE * 18 / 100` (`PetSounds.kt:89`) = 3969.
pub const CHIRP_PER_SAMPLES: u32 = SAMPLE_RATE * 18 / 100;
/// Одна нота — 18/100 секунды (`PetSounds.kt:89`), в мс.
pub const CHIRP_NOTE_MS: u32 = 180;
/// Суммарно две ноты: 360 мс.
pub const CHIRP_TOTAL_MS: u32 = CHIRP_NOTE_MS * 2;

// --- purr: ~1 с, рокот 48 Гц с модуляцией 23 Гц (`PetSounds.kt:74-84`) ---

/// Несущая частота мурчания (`PetSounds.kt:81`).
pub const PURR_CARRIER_HZ: f32 = 48.0;
/// Частота амплитудной модуляции (`PetSounds.kt:80`).
pub const PURR_MOD_HZ: f32 = 23.0;
/// Базовая часть модулятора: `mod = 0.6 + 0.4 * sin(...)` (`PetSounds.kt:80`).
pub const PURR_MOD_BASE: f32 = 0.6;
/// Глубина модуляции (`PetSounds.kt:80`); пик огибающей = base + depth = 1.0.
pub const PURR_MOD_DEPTH: f32 = 0.4;
/// Длительность: `n = RATE` сэмплов (`PetSounds.kt:76`) = 1000 мс.
pub const PURR_DURATION_MS: u32 = 1000;

// --- munch: три коротких хруста шумом с затуханием (`PetSounds.kt:101-115`) ---

/// Сэмплов в одном хрусте: `RATE * 9 / 100` (`PetSounds.kt:104`) = 1984 (целочисленно).
pub const MUNCH_PER_SAMPLES: u32 = SAMPLE_RATE * 9 / 100;
/// Пауза между хрустами: `RATE * 5 / 100` (`PetSounds.kt:105`) = 1102 (целочисленно).
pub const MUNCH_GAP_SAMPLES: u32 = SAMPLE_RATE * 5 / 100;
/// Длительность хруста в мс: 9/100 секунды (`PetSounds.kt:104`).
pub const MUNCH_BURST_MS: u32 = 90;
/// Пауза между хрустами в мс: 5/100 секунды (`PetSounds.kt:105`).
pub const MUNCH_GAP_MS: u32 = 50;
/// Пиковое усиление шума: `Short.MAX_VALUE * 0.25 * decay` (`PetSounds.kt:111`).
pub const MUNCH_GAIN: f32 = 0.25;
/// Seed спецификации шума. В Kotlin — несидированный `Random.Default`
/// (`PetSounds.kt:103`); константа ниже — детерминированный Rust-эквивалент
/// для воспроизводимого рендера, не число из Kotlin. Хрусты получают
/// последовательные seeds (seed, seed+1, seed+2), чтобы не повторять шум.
pub const MUNCH_SEED: u64 = 0x1234_5678_9ABC_DEF0;

/// Один тон спецификации. Плоская проекция звука для FFI: у chirp поле
/// `freq_hz` = стартовая частота свипа (полная пара — в [`SweepTone`]),
/// у purr — несущая, у munch `freq_hz == 0.0` маркирует беспичевой шум
/// (у шума в Kotlin частоты нет). Огибающие шире плоской проекции
/// живут в [`SweepTone`] / [`PurrSpec`] / [`NoiseBurst`].
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Tone {
    pub freq_hz: f32,
    pub start_ms: u32,
    pub dur_ms: u32,
    pub gain: f32,
}

/// Тон с линейным свипом частоты: `f = f0 + (f1 - f0) * i / per`
/// (`PetSounds.kt:94`), постоянным усилением ([`SINE_GAIN`]).
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct SweepTone {
    pub start_hz: f32,
    pub end_hz: f32,
    pub start_ms: u32,
    pub dur_ms: u32,
    pub gain: f32,
}

/// Мурчание целиком: несущая синусоида с AM-огибающей
/// `gain * (mod_base + mod_depth * sin(2*pi*mod_hz*t))`
/// (`PetSounds.kt:80-81`), фаза синуса сбрасывается не нужна — одна нота.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct PurrSpec {
    pub carrier_hz: f32,
    pub mod_hz: f32,
    pub mod_base: f32,
    pub mod_depth: f32,
    pub start_ms: u32,
    pub dur_ms: u32,
    pub gain: f32,
}

/// Один шумовой хруст: равномерный шум `[-1, 1)` (`rnd.nextFloat() * 2 - 1`,
/// `PetSounds.kt:111`) с линейным затуханием усиления от `gain` к
/// `end_gain` == 0 (`decay = 1.0 - i / per`, `PetSounds.kt:110`).
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct NoiseBurst {
    pub seed: u64,
    pub start_ms: u32,
    pub dur_ms: u32,
    pub gain: f32,
    pub end_gain: f32,
}

/// Полная спецификация chirp со свипами (`PetSounds.kt:88-96`).
pub fn chirp_sweeps() -> Vec<SweepTone> {
    CHIRP_NOTES_HZ
        .iter()
        .enumerate()
        .map(|(k, &(f0, f1))| SweepTone {
            start_hz: f0,
            end_hz: f1,
            start_ms: (k as u32) * CHIRP_NOTE_MS,
            dur_ms: CHIRP_NOTE_MS,
            gain: SINE_GAIN,
        })
        .collect()
}

/// Chirp плоскими тонами: 700->1050 Гц и 900->1400 Гц, по 180 мс,
/// суммарно 360 мс (`PetSounds.kt:87-99`). `freq_hz` = старт свипа.
pub fn chirp() -> Vec<Tone> {
    chirp_sweeps()
        .iter()
        .map(|s| Tone {
            freq_hz: s.start_hz,
            start_ms: s.start_ms,
            dur_ms: s.dur_ms,
            gain: s.gain,
        })
        .collect()
}

/// Полная спецификация мурчания (`PetSounds.kt:76-82`).
pub fn purr_spec() -> PurrSpec {
    PurrSpec {
        carrier_hz: PURR_CARRIER_HZ,
        mod_hz: PURR_MOD_HZ,
        mod_base: PURR_MOD_BASE,
        mod_depth: PURR_MOD_DEPTH,
        start_ms: 0,
        dur_ms: PURR_DURATION_MS,
        gain: SINE_GAIN,
    }
}

/// Мурчание плоским тоном: несущая 48 Гц на 1000 мс с усилением 0.3;
/// AM-модуляция 23 Гц (0.6 +/- 0.4) — в [`purr_spec`].
pub fn purr() -> Vec<Tone> {
    let spec = purr_spec();
    vec![Tone {
        freq_hz: spec.carrier_hz,
        start_ms: spec.start_ms,
        dur_ms: spec.dur_ms,
        gain: spec.gain,
    }]
}

/// Шумовые хрусты munch: 3 всплеска по 90 мс через паузы по 50 мс
/// (старты 0/140/280 мс), линейное затухание 0.25 -> 0 (`PetSounds.kt:104-112`).
pub fn munch_noises() -> Vec<NoiseBurst> {
    (0..3u32)
        .map(|k| NoiseBurst {
            seed: MUNCH_SEED.wrapping_add(u64::from(k)),
            start_ms: k * (MUNCH_BURST_MS + MUNCH_GAP_MS),
            dur_ms: MUNCH_BURST_MS,
            gain: MUNCH_GAIN,
            end_gain: 0.0,
        })
        .collect()
}

/// Munch плоскими тонами: те же тайминги/усиления, `freq_hz == 0.0`
/// (беспичевой шум; полная seeded-спецификация — в [`munch_noises`]).
pub fn munch() -> Vec<Tone> {
    munch_noises()
        .iter()
        .map(|n| Tone {
            freq_hz: 0.0,
            start_ms: n.start_ms,
            dur_ms: n.dur_ms,
            gain: n.gain,
        })
        .collect()
}

/// Конец последнего тона в мс (0 для пустого списка): max(start + dur).
pub fn total_duration_ms(tones: &[Tone]) -> u32 {
    tones
        .iter()
        .map(|t| t.start_ms + t.dur_ms)
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_rate_and_base_gains_match_kotlin() {
        assert_eq!(SAMPLE_RATE, 22050);
        assert_eq!(SINE_GAIN, 0.3);
        assert_eq!(MUNCH_GAIN, 0.25);
    }

    #[test]
    fn chirp_is_nonempty_with_sane_tones() {
        let tones = chirp();
        assert_eq!(tones.len(), 2);
        for t in &tones {
            assert!(t.freq_hz > 0.0);
            assert!(t.dur_ms > 0);
            assert!(t.gain > 0.0);
        }
        assert_eq!(tones[0].start_ms, 0);
        assert_eq!(tones[1].start_ms, CHIRP_NOTE_MS);
    }

    #[test]
    fn chirp_total_duration_matches_kotlin() {
        // per = RATE*18/100 сэмплов на ноту, две ноты подряд: 360 мс.
        assert_eq!(CHIRP_PER_SAMPLES, 3969);
        let tones = chirp();
        let sum: u32 = tones.iter().map(|t| t.dur_ms).sum();
        assert_eq!(sum, 360);
        assert_eq!(sum, CHIRP_TOTAL_MS);
        assert_eq!(total_duration_ms(&tones), 360);
    }

    #[test]
    fn chirp_sweeps_carry_exact_kotlin_frequencies() {
        let sweeps = chirp_sweeps();
        assert_eq!(sweeps.len(), 2);
        assert_eq!((sweeps[0].start_hz, sweeps[0].end_hz), (700.0, 1050.0));
        assert_eq!((sweeps[1].start_hz, sweeps[1].end_hz), (900.0, 1400.0));
        assert!(sweeps
            .iter()
            .all(|s| s.dur_ms == 180 && s.gain == SINE_GAIN));
        // Плоская проекция chirp() берёт стартовую частоту свипа.
        assert_eq!(chirp()[0].freq_hz, 700.0);
        assert_eq!(chirp()[1].freq_hz, 900.0);
    }

    #[test]
    fn purr_is_one_sane_carrier_tone_with_am_spec() {
        let tones = purr();
        assert_eq!(tones.len(), 1);
        assert!(tones[0].freq_hz > 0.0 && tones[0].dur_ms > 0 && tones[0].gain > 0.0);
        assert_eq!(tones[0].freq_hz, 48.0);
        assert_eq!(tones[0].dur_ms, 1000);
        assert_eq!(total_duration_ms(&tones), 1000);

        let spec = purr_spec();
        assert_eq!(spec.carrier_hz, 48.0);
        assert_eq!(spec.mod_hz, 23.0);
        assert_eq!((spec.mod_base, spec.mod_depth), (0.6, 0.4));
        // Пик AM-огибающей: (0.6 + 0.4) * 0.3 не превышает gain синуса.
        assert_eq!(spec.mod_base + spec.mod_depth, 1.0);
        assert_eq!(spec.gain, SINE_GAIN);
    }

    #[test]
    fn munch_is_three_seeded_noise_bursts() {
        // Целочисленная арифметика Kotlin: 22050*9/100 и 22050*5/100.
        assert_eq!(MUNCH_PER_SAMPLES, 1984);
        assert_eq!(MUNCH_GAP_SAMPLES, 1102);

        let noises = munch_noises();
        assert_eq!(noises.len(), 3);
        let starts: Vec<u32> = noises.iter().map(|n| n.start_ms).collect();
        assert_eq!(starts, vec![0, 140, 280]);
        for n in &noises {
            assert!(n.dur_ms > 0);
            assert_eq!(n.dur_ms, 90);
            assert_eq!(n.gain, 0.25);
            assert_eq!(n.end_gain, 0.0);
        }
        // Последовательные seeds: хрусты не повторяют один и тот же шум.
        assert_eq!(noises[0].seed, MUNCH_SEED);
        assert_eq!(noises[1].seed, MUNCH_SEED + 1);
        assert_eq!(noises[2].seed, MUNCH_SEED + 2);

        let tones = munch();
        assert_eq!(tones.len(), 3);
        assert!(tones
            .iter()
            .all(|t| t.freq_hz == 0.0 && t.dur_ms > 0 && t.gain > 0.0));
        assert_eq!(total_duration_ms(&tones), 280 + 90);
    }

    #[test]
    fn total_duration_of_empty_is_zero() {
        assert_eq!(total_duration_ms(&[]), 0);
    }
}
