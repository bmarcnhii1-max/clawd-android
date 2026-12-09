//! Движок анимаций: решение «рисовать сейчас или когда следующий кадр».
//! Экономит батарею: в простое кадры редкие, при выключенном экране их нет.

/// Потолок активной анимации: 30 FPS (1000/30 = 33.3 → 34 мс).
pub const FRAME_MS: i64 = 34;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Clip {
    Idle,
    Sleep,
    Happy,
    Surprised,
    Dance,
    Flee,
}

impl Clip {
    /// Период между кадрами клипа.
    pub fn frame_ms(self) -> i64 {
        match self {
            Clip::Idle => 5_000,  // редкое моргание
            Clip::Sleep => 3_000, // редкий zzz
            _ => FRAME_MS,        // всплеск-реакция: 30 FPS
        }
    }

    /// Длительность бурста; 0 у бесконечных клипов.
    pub fn duration_ms(self) -> i64 {
        match self {
            Clip::Idle | Clip::Sleep => 0,
            Clip::Happy => 1_200,
            Clip::Surprised => 800,
            Clip::Dance => 3_000,
            Clip::Flee => 1_500,
        }
    }

    pub fn is_burst(self) -> bool {
        self.duration_ms() > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameCommand {
    Draw { clip: Clip, frame: u32 },
    Static,
    NextAt(i64),
}

pub struct Animator {
    clip: Clip,
    clip_started: i64,
    next_frame: i64,
    frame: u32,
    screen_on: bool,
    power_save: bool,
    sleeping: bool,
}

impl Animator {
    pub fn new(now: i64) -> Self {
        Self {
            clip: Clip::Idle,
            clip_started: now,
            next_frame: now + Clip::Idle.frame_ms(),
            frame: 0,
            screen_on: true,
            power_save: false,
            sleeping: false,
        }
    }

    fn base(&self) -> Clip {
        if self.sleeping {
            Clip::Sleep
        } else {
            Clip::Idle
        }
    }

    fn to_base(&mut self, now: i64) {
        self.clip = self.base();
        self.clip_started = now;
        self.frame = 0;
        self.next_frame = now + self.clip.frame_ms();
    }

    pub fn set_sleeping(&mut self, sleeping: bool, now: i64) {
        self.sleeping = sleeping;
        if !self.clip.is_burst() {
            self.to_base(now);
        }
    }

    pub fn set_screen_on(&mut self, on: bool, now: i64) {
        self.screen_on = on;
        if !on {
            self.to_base(now); // бурст отменяется, кадров не будет
        } else if !self.clip.is_burst() {
            self.next_frame = now + self.clip.frame_ms();
        }
    }

    pub fn set_power_save(&mut self, on: bool) {
        self.power_save = on;
    }

    /// Запустить реакцию. При выключенном экране и Battery Saver игнорируется.
    pub fn play(&mut self, clip: Clip, now: i64) {
        if !self.screen_on || self.power_save {
            return;
        }
        self.clip = clip;
        self.clip_started = now;
        self.frame = 0;
        self.next_frame = now;
    }

    pub fn tick(&mut self, now: i64) -> FrameCommand {
        if !self.screen_on || self.power_save {
            return FrameCommand::Static;
        }
        if self.clip.is_burst() && now - self.clip_started >= self.clip.duration_ms() {
            self.to_base(now);
            return FrameCommand::Draw { clip: self.clip, frame: 0 };
        }
        if now < self.next_frame {
            return FrameCommand::NextAt(self.next_frame);
        }
        self.frame += 1;
        // Следующий кадр от фактического времени: без догоняющего шквала.
        self.next_frame = now + self.clip.frame_ms();
        FrameCommand::Draw { clip: self.clip, frame: self.frame }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_schedules_first_blink_instead_of_drawing() {
        let mut a = Animator::new(0);
        assert_eq!(a.tick(0), FrameCommand::NextAt(Clip::Idle.frame_ms()));
    }

    #[test]
    fn idle_draws_blink_when_due() {
        let mut a = Animator::new(0);
        let due = Clip::Idle.frame_ms();
        assert_eq!(a.tick(due), FrameCommand::Draw { clip: Clip::Idle, frame: 1 });
        assert_eq!(a.tick(due + 1), FrameCommand::NextAt(due * 2));
    }

    #[test]
    fn burst_is_capped_at_30_fps() {
        let mut a = Animator::new(0);
        a.play(Clip::Happy, 100);
        assert_eq!(a.tick(100), FrameCommand::Draw { clip: Clip::Happy, frame: 1 });
        assert_eq!(a.tick(110), FrameCommand::NextAt(100 + FRAME_MS));
        assert_eq!(a.tick(100 + FRAME_MS), FrameCommand::Draw { clip: Clip::Happy, frame: 2 });
    }

    #[test]
    fn burst_returns_to_idle_after_duration() {
        let mut a = Animator::new(0);
        a.play(Clip::Happy, 0);
        assert_eq!(a.tick(Clip::Happy.duration_ms()), FrameCommand::Draw { clip: Clip::Idle, frame: 0 });
    }

    #[test]
    fn burst_returns_to_sleep_when_sleeping() {
        let mut a = Animator::new(0);
        a.set_sleeping(true, 0);
        a.play(Clip::Surprised, 0);
        assert_eq!(a.tick(Clip::Surprised.duration_ms()), FrameCommand::Draw { clip: Clip::Sleep, frame: 0 });
    }

    #[test]
    fn screen_off_stops_all_frames() {
        let mut a = Animator::new(0);
        a.set_screen_on(false, 10);
        assert_eq!(a.tick(999_999), FrameCommand::Static);
    }

    #[test]
    fn power_save_stops_all_frames() {
        let mut a = Animator::new(0);
        a.set_power_save(true);
        assert_eq!(a.tick(999_999), FrameCommand::Static);
    }

    #[test]
    fn play_while_screen_off_is_ignored() {
        let mut a = Animator::new(0);
        a.set_screen_on(false, 0);
        a.play(Clip::Dance, 0);
        a.set_screen_on(true, 0);
        assert_eq!(a.tick(0), FrameCommand::NextAt(Clip::Idle.frame_ms()));
    }

    #[test]
    fn screen_off_ends_a_running_burst() {
        let mut a = Animator::new(0);
        a.play(Clip::Dance, 0);
        assert_eq!(a.tick(0), FrameCommand::Draw { clip: Clip::Dance, frame: 1 });
        a.set_screen_on(false, 10);
        a.set_screen_on(true, 20);
        assert_eq!(a.tick(20), FrameCommand::NextAt(20 + Clip::Idle.frame_ms()));
    }

    #[test]
    fn late_frame_does_not_storm() {
        let mut a = Animator::new(0);
        a.play(Clip::Happy, 0);
        a.tick(0);
        assert_eq!(a.tick(35), FrameCommand::Draw { clip: Clip::Happy, frame: 2 });
        assert_eq!(a.tick(36), FrameCommand::NextAt(35 + FRAME_MS));
    }
}
