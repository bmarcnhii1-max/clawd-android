//! «Зеркало»: куда он наклонился? Угадай сторону 5 раз подряд.

use crate::rng::Rng;

/// Сколько верных ответов подряд нужно для победы (Kotlin: combo >= 5).
pub const WIN_STREAK: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LeanSide {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MirrorState {
    Playing,
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MirrorOutcome {
    Streak { n: i32 },
    Win,
    Reset,
}

pub struct MirrorGame {
    rng: Rng,
    current: LeanSide,
    streak: i32,
    state: MirrorState,
}

impl MirrorGame {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let current = Self::draw(&mut rng);
        Self {
            rng,
            current,
            streak: 0,
            state: MirrorState::Playing,
        }
    }

    fn draw(rng: &mut Rng) -> LeanSide {
        // Kotlin тянет следующую сторону на каждый вопрос (Random.nextBoolean);
        // здесь сторону тянет детерминированный Rng по seed.
        if rng.below(2) == 0 {
            LeanSide::Left
        } else {
            LeanSide::Right
        }
    }

    pub fn current_side(&self) -> LeanSide {
        self.current
    }

    pub fn streak(&self) -> i32 {
        self.streak
    }

    pub fn state(&self) -> MirrorState {
        self.state
    }

    /// Ответ игрока на текущий наклон.
    ///
    /// Верно: серия растёт и тянется следующая сторона; пятое верное подряд —
    /// победа. Неверно: серия сгорает до нуля и тянется следующая сторона
    /// (в Kotlin паузы 700 мс перед первым и 600 мс между вопросами — это
    /// расписание UI, чистая логика отдаёт следующую сторону сразу).
    /// После победы ответы ничего не меняют.
    pub fn pick(&mut self, side: LeanSide) -> MirrorOutcome {
        if self.state == MirrorState::Won {
            return MirrorOutcome::Win;
        }
        if side == self.current {
            self.streak += 1;
            if self.streak >= WIN_STREAK {
                self.state = MirrorState::Won;
                return MirrorOutcome::Win;
            }
            let n = self.streak;
            self.current = Self::draw(&mut self.rng);
            MirrorOutcome::Streak { n }
        } else {
            self.streak = 0;
            self.current = Self::draw(&mut self.rng);
            MirrorOutcome::Reset
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opposite(side: LeanSide) -> LeanSide {
        match side {
            LeanSide::Left => LeanSide::Right,
            LeanSide::Right => LeanSide::Left,
        }
    }

    #[test]
    fn new_game_is_playing_with_no_streak() {
        let g = MirrorGame::new(1);
        assert_eq!(g.state(), MirrorState::Playing);
        assert_eq!(g.streak(), 0);
    }

    #[test]
    fn correct_pick_grows_streak() {
        let mut g = MirrorGame::new(1);
        assert_eq!(g.pick(g.current_side()), MirrorOutcome::Streak { n: 1 });
        assert_eq!(g.streak(), 1);
        assert_eq!(g.state(), MirrorState::Playing);
        assert_eq!(g.pick(g.current_side()), MirrorOutcome::Streak { n: 2 });
        assert_eq!(g.streak(), 2);
    }

    #[test]
    fn five_in_a_row_wins() {
        let mut g = MirrorGame::new(7);
        for n in 1..WIN_STREAK {
            assert_eq!(g.pick(g.current_side()), MirrorOutcome::Streak { n });
            assert_eq!(g.state(), MirrorState::Playing);
        }
        assert_eq!(g.pick(g.current_side()), MirrorOutcome::Win);
        assert_eq!(g.streak(), WIN_STREAK);
        assert_eq!(g.state(), MirrorState::Won);
    }

    #[test]
    fn wrong_pick_resets_streak() {
        let mut g = MirrorGame::new(3);
        g.pick(g.current_side());
        g.pick(g.current_side());
        assert_eq!(g.streak(), 2);
        assert_eq!(g.pick(opposite(g.current_side())), MirrorOutcome::Reset);
        assert_eq!(g.streak(), 0);
        assert_eq!(g.state(), MirrorState::Playing);
        // С нуля серию снова начинают с единицы.
        assert_eq!(g.pick(g.current_side()), MirrorOutcome::Streak { n: 1 });
    }

    #[test]
    fn wrong_pick_at_zero_streak_stays_zero() {
        let mut g = MirrorGame::new(5);
        assert_eq!(g.pick(opposite(g.current_side())), MirrorOutcome::Reset);
        assert_eq!(g.streak(), 0);
        assert_eq!(g.state(), MirrorState::Playing);
    }

    #[test]
    fn after_reset_win_needs_five_again() {
        let mut g = MirrorGame::new(11);
        for _ in 0..3 {
            g.pick(g.current_side());
        }
        assert_eq!(g.pick(opposite(g.current_side())), MirrorOutcome::Reset);
        for n in 1..WIN_STREAK {
            assert_eq!(g.pick(g.current_side()), MirrorOutcome::Streak { n });
            assert_eq!(g.state(), MirrorState::Playing);
        }
        assert_eq!(g.pick(g.current_side()), MirrorOutcome::Win);
        assert_eq!(g.state(), MirrorState::Won);
    }

    #[test]
    fn pick_after_win_changes_nothing() {
        let mut g = MirrorGame::new(2);
        for _ in 0..WIN_STREAK {
            g.pick(g.current_side());
        }
        assert_eq!(g.state(), MirrorState::Won);
        assert_eq!(g.pick(opposite(g.current_side())), MirrorOutcome::Win);
        assert_eq!(g.streak(), WIN_STREAK);
        assert_eq!(g.state(), MirrorState::Won);
    }

    /// Вопросы, которые задаёт игра при паттерне «верно, верно, неверно»:
    /// серия никогда не доходит до победы, стороны тянутся дальше.
    fn side_sequence(seed: u64, questions: usize) -> Vec<LeanSide> {
        let mut g = MirrorGame::new(seed);
        let mut sides = Vec::with_capacity(questions);
        for i in 0..questions {
            sides.push(g.current_side());
            if i % 3 == 2 {
                g.pick(opposite(g.current_side()));
            } else {
                g.pick(g.current_side());
            }
        }
        sides
    }

    #[test]
    fn same_seed_same_side_sequence() {
        assert_eq!(side_sequence(42, 60), side_sequence(42, 60));
    }

    #[test]
    fn different_seeds_differ() {
        assert_ne!(side_sequence(1, 12), side_sequence(2, 12));
    }

    #[test]
    fn both_sides_occur() {
        let sides = side_sequence(1, 40);
        assert!(sides.contains(&LeanSide::Left));
        assert!(sides.contains(&LeanSide::Right));
    }
}
