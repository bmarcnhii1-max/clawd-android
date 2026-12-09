//! Реакции питомца на события телефона с антиспамом.

use crate::anim::Clip;

/// Одно событие одного типа не чаще раза в 30 секунд.
pub const COOLDOWN_MS: i64 = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ReactionEvent {
    TouchTap,
    Shake,
    MusicStarted,
    MusicPaused,
    PowerConnected,
    BatteryLow,
    BatteryFull,
    HeadsetPlug,
    UserUnlock,
    Morning,
    Night,
    NotificationPosted,
    CallIncoming,
    BluetoothConnected,
}

impl ReactionEvent {
    pub const COUNT: usize = 14;

    fn index(self) -> usize {
        self as usize
    }
}

pub struct ReactionState {
    pub sleeping: bool,
    pub alive: bool,
    last: [i64; ReactionEvent::COUNT],
}

impl ReactionState {
    pub fn new() -> Self {
        Self { sleeping: false, alive: true, last: [i64::MIN; ReactionEvent::COUNT] }
    }
}

impl Default for ReactionState {
    fn default() -> Self {
        Self::new()
    }
}

fn clip_for(event: ReactionEvent) -> Clip {
    match event {
        ReactionEvent::TouchTap
        | ReactionEvent::PowerConnected
        | ReactionEvent::BatteryFull
        | ReactionEvent::UserUnlock
        | ReactionEvent::Morning => Clip::Happy,
        ReactionEvent::MusicStarted => Clip::Dance,
        ReactionEvent::BatteryLow | ReactionEvent::CallIncoming => Clip::Flee,
        ReactionEvent::Shake
        | ReactionEvent::MusicPaused
        | ReactionEvent::HeadsetPlug
        | ReactionEvent::Night
        | ReactionEvent::NotificationPosted
        | ReactionEvent::BluetoothConnected => Clip::Surprised,
    }
}

/// Сонный питомец просыпается только от тактильных событий и звонка.
fn wakes_sleeper(event: ReactionEvent) -> bool {
    matches!(event, ReactionEvent::TouchTap | ReactionEvent::Shake | ReactionEvent::CallIncoming)
}

pub fn react(event: ReactionEvent, state: &mut ReactionState, now: i64) -> Option<Clip> {
    if !state.alive {
        return None;
    }
    if state.sleeping && !wakes_sleeper(event) {
        return None;
    }
    let Some(slot) = state.last.get_mut(event.index()) else {
        return None;
    };
    if *slot != i64::MIN && now - *slot < COOLDOWN_MS {
        return None;
    }
    *slot = now;
    Some(clip_for(event))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn awake() -> ReactionState {
        ReactionState::new()
    }

    #[test]
    fn tap_reacts_with_happy() {
        let mut s = awake();
        assert_eq!(react(ReactionEvent::TouchTap, &mut s, 0), Some(Clip::Happy));
    }

    #[test]
    fn same_event_is_on_cooldown_for_30s() {
        let mut s = awake();
        assert_eq!(react(ReactionEvent::TouchTap, &mut s, 0), Some(Clip::Happy));
        assert_eq!(react(ReactionEvent::TouchTap, &mut s, 29_999), None);
        assert_eq!(react(ReactionEvent::TouchTap, &mut s, 30_000), Some(Clip::Happy));
    }

    #[test]
    fn different_events_have_separate_cooldowns() {
        let mut s = awake();
        assert_eq!(react(ReactionEvent::TouchTap, &mut s, 0), Some(Clip::Happy));
        assert_eq!(react(ReactionEvent::MusicStarted, &mut s, 0), Some(Clip::Dance));
    }

    #[test]
    fn sleeping_pet_ignores_minor_events_without_burning_cooldown() {
        let mut s = awake();
        s.sleeping = true;
        assert_eq!(react(ReactionEvent::MusicStarted, &mut s, 0), None);
        s.sleeping = false;
        assert_eq!(react(ReactionEvent::MusicStarted, &mut s, 0), Some(Clip::Dance));
    }

    #[test]
    fn sleeping_pet_still_reacts_to_touch() {
        let mut s = awake();
        s.sleeping = true;
        assert_eq!(react(ReactionEvent::TouchTap, &mut s, 0), Some(Clip::Happy));
    }

    #[test]
    fn dead_pet_does_not_react() {
        let mut s = awake();
        s.alive = false;
        assert_eq!(react(ReactionEvent::TouchTap, &mut s, 0), None);
    }

    #[test]
    fn event_clip_mapping() {
        let mut s = awake();
        let cases = [
            (ReactionEvent::Shake, Clip::Surprised),
            (ReactionEvent::MusicStarted, Clip::Dance),
            (ReactionEvent::MusicPaused, Clip::Surprised),
            (ReactionEvent::PowerConnected, Clip::Happy),
            (ReactionEvent::BatteryLow, Clip::Flee),
            (ReactionEvent::BatteryFull, Clip::Happy),
            (ReactionEvent::HeadsetPlug, Clip::Surprised),
            (ReactionEvent::UserUnlock, Clip::Happy),
            (ReactionEvent::Morning, Clip::Happy),
            (ReactionEvent::Night, Clip::Surprised),
            (ReactionEvent::NotificationPosted, Clip::Surprised),
            (ReactionEvent::CallIncoming, Clip::Flee),
            (ReactionEvent::BluetoothConnected, Clip::Surprised),
        ];
        for (i, (event, clip)) in cases.iter().enumerate() {
            assert_eq!(react(*event, &mut s, i as i64), Some(*clip), "{event:?}");
        }
    }
}
