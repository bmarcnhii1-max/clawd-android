//! «Удержи питомца»: непрерывное удержание, отпуск сбрасывает прогресс.
//!
//! Kotlin (TamagotchiActivity.gameHold): прогресс-бар max = 180 (стр. 586),
//! тик каждые 16 мс (стр. 622), победа при ticks >= 180 (стр. 618).
//! ACTION_UP/ACTION_CANCEL сбрасывают ticks и бар в 0 (стр. 637-644),
//! повторное нажатие тоже начинает с 0 (стр. 629-633). Здесь те же
//! константы смоделированы в миллисекундах: 180 * 16 = 2880 мс
//! непрерывного удержания. Время — elapsed-ms с начала игры, которое
//! передаёт вызывающий код (без wall-clock).

/// Длительность одного тика в Kotlin (handler.postDelayed на 16 мс).
pub const TICK_MS: i64 = 16;
/// Число тиков до победы в Kotlin (ProgressBar.max и ticks >= 180).
pub const WIN_TICKS: i64 = 180;
/// Победа: 180 тиков по 16 мс непрерывного удержания.
pub const WIN_MS: i64 = WIN_TICKS * TICK_MS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HoldState {
    /// Прогресс 0..=1000 (1000 — только при победе).
    pub progress_per_mille: i32,
    /// true после достижения WIN_MS непрерывного удержания; защелкивается.
    pub won: bool,
}

pub struct HoldGame {
    hold_started_at: Option<i64>,
    progress_per_mille: i32,
    won: bool,
}

impl HoldGame {
    pub fn new() -> Self {
        Self {
            hold_started_at: None,
            progress_per_mille: 0,
            won: false,
        }
    }

    /// Сброс для повторного использования экземпляра (в Kotlin победа
    /// закрывает диалог, поэтому там игра одноразовая).
    pub fn reset(&mut self) {
        self.hold_started_at = None;
        self.progress_per_mille = 0;
        self.won = false;
    }

    pub fn progress_per_mille(&self) -> i32 {
        self.progress_per_mille
    }

    pub fn is_won(&self) -> bool {
        self.won
    }

    pub fn state(&self) -> HoldState {
        HoldState {
            progress_per_mille: self.progress_per_mille,
            won: self.won,
        }
    }

    /// Один вызов на кадр касания. now_ms — elapsed-ms (монотонно).
    /// Первый вызов с holding=true начинает отсчёт с этого момента;
    /// holding=false в любом вызове сбрасывает прогресс в 0 (как ACTION_UP),
    /// и следующее удержание начинается заново. После победы состояние
    /// защелкивается: дальнейшие вызовы возвращают won=true.
    pub fn update(&mut self, now_ms: i64, holding: bool) -> HoldState {
        if self.won {
            return self.state();
        }
        if !holding {
            self.hold_started_at = None;
            self.progress_per_mille = 0;
            return self.state();
        }
        let started_at = *self.hold_started_at.get_or_insert(now_ms);
        let elapsed_ms = now_ms.saturating_sub(started_at).max(0);
        if elapsed_ms >= WIN_MS {
            self.won = true;
            self.hold_started_at = None;
            self.progress_per_mille = 1000;
        } else {
            self.progress_per_mille = (elapsed_ms * 1000 / WIN_MS) as i32;
        }
        self.state()
    }
}

impl Default for HoldGame {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_grows_while_holding() {
        let mut g = HoldGame::new();
        assert_eq!(g.update(0, true).progress_per_mille, 0);
        let s = g.update(1_440, true);
        assert_eq!(s.progress_per_mille, 500);
        assert!(!s.won);
    }

    #[test]
    fn win_exactly_at_win_ms() {
        let mut g = HoldGame::new();
        g.update(0, true);
        let before = g.update(WIN_MS - 1, true);
        assert!(!before.won);
        assert_eq!(before.progress_per_mille, 999);
        let at = g.update(WIN_MS, true);
        assert!(at.won);
        assert_eq!(at.progress_per_mille, 1000);
    }

    #[test]
    fn hold_can_start_at_nonzero_time() {
        let mut g = HoldGame::new();
        assert_eq!(g.update(10_000, true).progress_per_mille, 0);
        assert!(g.update(10_000 + WIN_MS, true).won);
    }

    #[test]
    fn release_resets_progress_to_zero() {
        let mut g = HoldGame::new();
        g.update(0, true);
        assert_eq!(g.update(2_000, true).progress_per_mille, 694);
        let released = g.update(2_000, false);
        assert_eq!(released.progress_per_mille, 0);
        assert!(!released.won);
        assert_eq!(g.update(2_000, true).progress_per_mille, 0);
        assert!(!g.update(2_000 + WIN_MS - 1, true).won);
        assert!(g.update(2_000 + WIN_MS, true).won);
    }

    #[test]
    fn partial_holds_do_not_accumulate_across_releases() {
        let mut g = HoldGame::new();
        g.update(0, true);
        g.update(2_000, true);
        g.update(2_000, false);
        g.update(3_000, true);
        let s = g.update(5_000, true);
        assert!(!s.won);
        assert_eq!(s.progress_per_mille, 694);
    }

    #[test]
    fn repeated_holding_calls_do_not_restart_hold() {
        let mut g = HoldGame::new();
        for t in (0..=WIN_MS).step_by(TICK_MS as usize) {
            g.update(t, true);
        }
        assert!(g.is_won());
    }

    #[test]
    fn not_holding_from_the_start_stays_at_zero() {
        let mut g = HoldGame::new();
        for t in [0, 100, 10_000] {
            let s = g.update(t, false);
            assert_eq!(s.progress_per_mille, 0);
            assert!(!s.won);
        }
    }

    #[test]
    fn win_latches_until_reset() {
        let mut g = HoldGame::new();
        g.update(0, true);
        assert!(g.update(WIN_MS, true).won);
        assert!(g.update(WIN_MS + 16, false).won);
        assert_eq!(g.update(WIN_MS + 32, true).progress_per_mille, 1000);
        g.reset();
        assert!(!g.is_won());
        assert_eq!(g.progress_per_mille(), 0);
        assert!(!g.update(100_000, true).won);
        assert!(g.update(100_000 + WIN_MS, true).won);
    }

    #[test]
    fn backwards_time_clamps_to_zero_elapsed() {
        let mut g = HoldGame::new();
        g.update(1_000, true);
        let s = g.update(500, true);
        assert_eq!(s.progress_per_mille, 0);
        assert!(!s.won);
    }

    #[test]
    fn deterministic_replay() {
        let script = [
            (0, true),
            (500, true),
            (500, false),
            (1_000, true),
            (1_000 + WIN_MS, true),
            (9_999, false),
        ];
        let run = |g: &mut HoldGame| {
            script
                .iter()
                .map(|&(t, h)| g.update(t, h))
                .collect::<Vec<_>>()
        };
        let mut a = HoldGame::new();
        let mut b = HoldGame::new();
        assert_eq!(run(&mut a), run(&mut b));
    }
}
