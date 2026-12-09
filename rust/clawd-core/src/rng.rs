//! Маленький детерминированный xorshift: игры воспроизводимы по seed.

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // xorshift не выходит из нуля: нулевой seed заменяем константой.
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn below(&mut self, n: u64) -> u64 {
        // n == 0: return 0 instead of panicking on modulo by zero (FFI hardening).
        if n == 0 {
            0
        } else {
            self.next_u64() % n
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_zero_returns_zero_instead_of_panicking() {
        let mut rng = Rng::new(42);
        assert_eq!(rng.below(0), 0);
    }

    #[test]
    fn below_stays_in_range() {
        let mut rng = Rng::new(7);
        for _ in 0..100 {
            assert!(rng.below(5) < 5);
        }
    }
}
