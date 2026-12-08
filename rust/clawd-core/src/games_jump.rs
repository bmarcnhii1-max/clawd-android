//! «Прыжок»: питомец скачет через препятствия. Победа — 6 пройденных.

use crate::rng::Rng;

pub const WORLD_W: i32 = 320;
pub const PET_X: i32 = 40;
pub const PET_W: i32 = 24;
pub const GRAVITY: i32 = -2;
pub const JUMP_VEL: i32 = 18;
pub const OBSTACLE_W: i32 = 14;
pub const OBSTACLE_H: i32 = 18;
pub const OBSTACLE_SPEED: i32 = 4;
pub const WIN_SCORE: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum JumpState {
    Running,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Obstacle {
    pub x: i32,
    pub scored: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ObstacleView {
    pub x: i32,
    pub width: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct JumpFrame {
    pub pet_y: i32,
    pub obstacles: Vec<ObstacleView>,
    pub score: i32,
    pub state: JumpState,
}

pub struct JumpGame {
    pet_y: i32,
    vel: i32,
    obstacles: Vec<Obstacle>,
    spawn_cooldown: i32,
    score: i32,
    state: JumpState,
    rng: Rng,
}

impl JumpGame {
    pub fn new(seed: u64) -> Self {
        Self {
            pet_y: 0,
            vel: 0,
            obstacles: Vec::new(),
            spawn_cooldown: 30,
            score: 0,
            state: JumpState::Running,
            rng: Rng::new(seed),
        }
    }

    /// Один тик фиксированной длины (30 FPS): физика, спавн, счёт, столкновения.
    pub fn step(&mut self, jump: bool) -> JumpFrame {
        if self.state == JumpState::Running {
            if jump && self.pet_y == 0 {
                self.vel = JUMP_VEL;
            }
            self.vel += GRAVITY;
            self.pet_y += self.vel;
            if self.pet_y <= 0 {
                self.pet_y = 0;
                self.vel = 0;
            }
            for o in &mut self.obstacles {
                o.x -= OBSTACLE_SPEED;
            }
            self.obstacles.retain(|o| o.x + OBSTACLE_W > 0);
            self.spawn_cooldown -= 1;
            if self.spawn_cooldown <= 0 {
                self.obstacles.push(Obstacle { x: WORLD_W, scored: false });
                self.spawn_cooldown = 60 + self.rng.below(60) as i32;
            }
            let mut scored_now = 0;
            for o in &mut self.obstacles {
                if !o.scored && o.x + OBSTACLE_W < PET_X {
                    o.scored = true;
                    scored_now += 1;
                }
            }
            self.score += scored_now;
            if self.score >= WIN_SCORE {
                self.state = JumpState::Won;
            }
            let hit = self.obstacles.iter().any(|o| {
                o.x < PET_X + PET_W && o.x + OBSTACLE_W > PET_X && self.pet_y < OBSTACLE_H
            });
            if hit {
                self.state = JumpState::Lost;
            }
        }
        self.frame()
    }

    fn frame(&self) -> JumpFrame {
        JumpFrame {
            pet_y: self.pet_y,
            obstacles: self
                .obstacles
                .iter()
                .map(|o| ObstacleView { x: o.x, width: OBSTACLE_W })
                .collect(),
            score: self.score,
            state: self.state,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Чистая арена: без случайных препятствий, чтобы тесты были детерминированы.
    fn arena() -> JumpGame {
        let mut g = JumpGame::new(1);
        g.obstacles.clear();
        g.spawn_cooldown = i32::MAX;
        g
    }

    #[test]
    fn stays_on_ground_without_jump() {
        let mut g = arena();
        let f = g.step(false);
        assert_eq!(f.pet_y, 0);
        assert_eq!(f.state, JumpState::Running);
    }

    #[test]
    fn jump_lifts_pet_then_gravity_brings_it_back() {
        let mut g = arena();
        let up = g.step(true);
        assert!(up.pet_y > 0);
        let mut landed = false;
        for _ in 0..100 {
            let f = g.step(false);
            if f.pet_y == 0 {
                landed = true;
                break;
            }
        }
        assert!(landed);
        assert_eq!(g.vel, 0);
    }

    #[test]
    fn no_double_jump_in_air() {
        let mut g = arena();
        g.step(true);
        let vel_before = g.vel;
        g.step(true);
        assert_eq!(g.vel, vel_before + GRAVITY);
    }

    #[test]
    fn collision_with_obstacle_loses() {
        let mut g = arena();
        g.obstacles.push(Obstacle { x: PET_X, scored: false });
        let f = g.step(false);
        assert_eq!(f.state, JumpState::Lost);
    }

    #[test]
    fn pet_above_obstacle_survives() {
        let mut g = arena();
        g.pet_y = OBSTACLE_H + 10;
        g.obstacles.push(Obstacle { x: PET_X, scored: false });
        let f = g.step(false);
        assert_eq!(f.state, JumpState::Running);
    }

    #[test]
    fn passed_obstacle_scores() {
        let mut g = arena();
        g.obstacles.push(Obstacle { x: PET_X - OBSTACLE_W - 5, scored: false });
        let f = g.step(false);
        assert_eq!(f.score, 1);
    }

    #[test]
    fn six_passed_obstacles_win() {
        let mut g = arena();
        for _ in 0..WIN_SCORE {
            g.obstacles.push(Obstacle { x: PET_X - OBSTACLE_W - 5, scored: false });
        }
        let f = g.step(false);
        assert_eq!(f.state, JumpState::Won);
    }

    #[test]
    fn same_seed_same_run() {
        let mut a = JumpGame::new(7);
        let mut b = JumpGame::new(7);
        for i in 0..200 {
            let jump = i % 7 == 0;
            assert_eq!(a.step(jump), b.step(jump));
            if a.state != JumpState::Running {
                break;
            }
        }
    }

    #[test]
    fn obstacles_spawn_over_time() {
        let mut g = JumpGame::new(3);
        for _ in 0..400 {
            g.step(false);
            if !g.obstacles.is_empty() {
                break;
            }
        }
        assert!(!g.obstacles.is_empty());
    }
}
