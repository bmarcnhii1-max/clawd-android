//! «Повтори»: симон на трёх кнопках, ряды длиной 1, 2, 3 и 4.
//!
//! Источник: TamagotchiActivity.kt gameSimon (строки 442–564).
//! Фазы показа (watch) в ядре нет: вьюха играет sequence() по константам
//! PLAYBACK_* и сама держит кнопки выключенными (Kotlin: isEnabled, строки 472,
//! 535–541, 549–550), а сюда форвардит только готовые к вводу тапы.

use crate::rng::Rng;

/// Число кнопок-пэдов (Kotlin: 0 until 3 и Random.nextInt(3), строки 465, 533).
pub const PAD_COUNT: u8 = 3;
/// Длина ряда, с которой игра выиграна (Kotlin: if seq.size >= 4 win, строки 529–531).
pub const WIN_SEQ_LEN: usize = 4;
/// Пауза перед первым показом, мс (Kotlin: postDelayed(step, 600L), строка 525).
pub const PLAYBACK_START_MS: i64 = 600;
/// Сколько горит пэд, мс (Kotlin: postDelayed(off, 380L), строка 521).
pub const PAD_ON_MS: i64 = 380;
/// Пауза между пэдами, мс (Kotlin: postDelayed(this, 200L) в off, строка 518).
pub const PAD_GAP_MS: i64 = 200;
/// Период одного шага показа, мс: PAD_ON_MS + PAD_GAP_MS (строки 518, 521).
pub const PLAYBACK_STEP_MS: i64 = PAD_ON_MS + PAD_GAP_MS;
/// Пауза между раундами, мс (Kotlin: postDelayed(go, 700L), строка 554).
pub const ROUND_GAP_MS: i64 = 700;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SimonState {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SimonOutcome {
    Progress,
    RoundWon,
    Lost,
}

pub struct SimonGame {
    seq: Vec<u8>,
    pos: usize,
    state: SimonState,
    rng: Rng,
}

impl SimonGame {
    /// Как Kotlin nextRound() при открытии (строки 527–533, 563): ряд сразу
    /// длины 1 — один пэд тянется из seed формой Random.nextInt(3).
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let first = Self::draw(&mut rng);
        Self {
            seq: vec![first],
            pos: 0,
            state: SimonState::Playing,
            rng,
        }
    }

    /// Ожидаемая последовательность текущего раунда (Kotlin seq, строка 477).
    pub fn sequence(&self) -> &[u8] {
        &self.seq
    }

    /// Длина текущего ряда (Kotlin seq.size).
    pub fn round_len(&self) -> usize {
        self.seq.len()
    }

    /// Сколько пэдов уже верно введено в этом раунде (Kotlin pos, строка 478).
    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn state(&self) -> SimonState {
        self.state
    }

    /// Следующий ожидаемый пэд, None после победы/поражения.
    pub fn expected(&self) -> Option<u8> {
        if self.state == SimonState::Playing {
            self.seq.get(self.pos).copied()
        } else {
            None
        }
    }

    /// Ввод пэда (Kotlin клик по кнопке, строки 543–560).
    /// Верный пэд не последний — Progress (строка 546). Последний пэд раунда —
    /// RoundWon (строки 548–554): ряд сразу растёт на 1 (строка 533), pos сброс;
    /// для ряда WIN_SEQ_LEN игра при этом Won (строки 529–531 при следующем ходе).
    /// Любой другой пэд, включая номер вне 0..PAD_COUNT, — Lost (строки 556–558;
    /// в UI кнопок вне диапазона нет, здесь это определено как проигрыш).
    /// Ввод после конца игры — Lost без изменений.
    pub fn input(&mut self, pad: u8) -> SimonOutcome {
        if self.state != SimonState::Playing {
            return SimonOutcome::Lost;
        }
        if self.seq.get(self.pos) != Some(&pad) {
            self.state = SimonState::Lost;
            return SimonOutcome::Lost;
        }
        self.pos += 1;
        if self.pos < self.seq.len() {
            return SimonOutcome::Progress;
        }
        // Раунд пройден целиком.
        if self.seq.len() >= WIN_SEQ_LEN {
            self.state = SimonState::Won;
        } else {
            let next = Self::draw(&mut self.rng);
            self.seq.push(next);
            self.pos = 0;
        }
        SimonOutcome::RoundWon
    }

    fn draw(rng: &mut Rng) -> u8 {
        // Та же форма, что Random.nextInt(3) (строка 533): ниже(3).
        rng.below(PAD_COUNT as u64) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ввести весь текущий ряд верно; вернуть исходы по пэдам.
    fn play_round(g: &mut SimonGame) -> Vec<SimonOutcome> {
        let seq: Vec<u8> = g.sequence().to_vec();
        seq.iter().map(|&p| g.input(p)).collect()
    }

    fn play_to_win(seed: u64) -> SimonGame {
        let mut g = SimonGame::new(seed);
        for _ in 0..WIN_SEQ_LEN {
            play_round(&mut g);
        }
        g
    }

    #[test]
    fn constants_match_kotlin() {
        assert_eq!(PAD_COUNT, 3);
        assert_eq!(WIN_SEQ_LEN, 4);
        assert_eq!(PLAYBACK_START_MS, 600);
        assert_eq!(PAD_ON_MS, 380);
        assert_eq!(PAD_GAP_MS, 200);
        assert_eq!(PLAYBACK_STEP_MS, PAD_ON_MS + PAD_GAP_MS);
        assert_eq!(ROUND_GAP_MS, 700);
    }

    #[test]
    fn starts_with_round_of_one() {
        let g = SimonGame::new(1);
        assert_eq!(g.round_len(), 1);
        assert_eq!(g.sequence().len(), 1);
        assert!(g.sequence()[0] < PAD_COUNT);
        assert_eq!(g.position(), 0);
        assert_eq!(g.state(), SimonState::Playing);
        assert_eq!(g.expected(), Some(g.sequence()[0]));
    }

    #[test]
    fn win_path_rounds_1_to_4() {
        let mut g = SimonGame::new(11);
        for len in 1..=WIN_SEQ_LEN {
            assert_eq!(g.round_len(), len);
            let outcomes = play_round(&mut g);
            // Все пэды, кроме последнего раунда, — Progress, последний — RoundWon.
            for (i, o) in outcomes.iter().enumerate() {
                let want = if i + 1 == len {
                    SimonOutcome::RoundWon
                } else {
                    SimonOutcome::Progress
                };
                assert_eq!(*o, want, "round {len} step {i}");
            }
            if len < WIN_SEQ_LEN {
                assert_eq!(g.state(), SimonState::Playing);
                assert_eq!(g.round_len(), len + 1);
                assert_eq!(g.position(), 0);
            }
        }
        assert_eq!(g.state(), SimonState::Won);
        assert_eq!(g.round_len(), WIN_SEQ_LEN);
        assert_eq!(g.expected(), None);
    }

    #[test]
    fn progress_within_round() {
        let mut g = SimonGame::new(2);
        play_round(&mut g); // ряд 1 пройден, теперь длина 2
        assert_eq!(g.round_len(), 2);
        let first = g.sequence()[0];
        assert_eq!(g.input(first), SimonOutcome::Progress);
        assert_eq!(g.position(), 1);
        assert_eq!(g.expected(), Some(g.sequence()[1]));
    }

    #[test]
    fn lose_path_wrong_pad() {
        let mut g = SimonGame::new(4);
        let wrong = (g.sequence()[0] + 1) % PAD_COUNT;
        assert_eq!(g.input(wrong), SimonOutcome::Lost);
        assert_eq!(g.state(), SimonState::Lost);
        // После поражения ввод ничего не меняет.
        let right = g.sequence()[0];
        assert_eq!(g.input(right), SimonOutcome::Lost);
        assert_eq!(g.state(), SimonState::Lost);
    }

    #[test]
    fn lose_mid_round_keeps_sequence() {
        let mut g = SimonGame::new(6);
        play_round(&mut g);
        let seq_before: Vec<u8> = g.sequence().to_vec();
        g.input(seq_before[0]); // Progress
        let wrong = (seq_before[1] + 1) % PAD_COUNT;
        assert_eq!(g.input(wrong), SimonOutcome::Lost);
        assert_eq!(g.sequence(), seq_before.as_slice());
        assert_eq!(g.state(), SimonState::Lost);
    }

    #[test]
    fn invalid_pad_loses() {
        for bad in [PAD_COUNT, 99, u8::MAX] {
            let mut g = SimonGame::new(8);
            assert_eq!(g.input(bad), SimonOutcome::Lost, "pad {bad}");
            assert_eq!(g.state(), SimonState::Lost);
        }
    }

    #[test]
    fn input_after_win_is_lost_noop() {
        let mut g = play_to_win(13);
        assert_eq!(g.state(), SimonState::Won);
        let seq_before: Vec<u8> = g.sequence().to_vec();
        assert_eq!(g.input(seq_before[0]), SimonOutcome::Lost);
        assert_eq!(g.state(), SimonState::Won);
        assert_eq!(g.sequence(), seq_before.as_slice());
    }

    #[test]
    fn same_seed_same_sequence() {
        let a = play_to_win(42);
        let b = play_to_win(42);
        assert_eq!(a.sequence(), b.sequence());
        // И по одному раунду за раз — та же траектория роста.
        let mut x = SimonGame::new(42);
        let mut y = SimonGame::new(42);
        for _ in 0..WIN_SEQ_LEN {
            assert_eq!(x.sequence(), y.sequence());
            play_round(&mut x);
            play_round(&mut y);
        }
    }

    #[test]
    fn different_seeds_differ_somewhere() {
        let first = play_to_win(0).sequence().to_vec();
        assert!((0..50_u64).any(|s| play_to_win(s).sequence() != first.as_slice()));
    }

    #[test]
    fn all_pads_in_range() {
        for seed in 0..50_u64 {
            let g = play_to_win(seed);
            assert!(g.sequence().iter().all(|&p| p < PAD_COUNT), "seed {seed}");
            assert_eq!(g.round_len(), WIN_SEQ_LEN);
        }
    }
}
