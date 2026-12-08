//! «Пары»: 12 карт, 6 пар, открывай по две.

use crate::rng::Rng;

pub const KINDS: usize = 6;
pub const CARDS: usize = KINDS * 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Card {
    pub kind: u8,
    pub open: bool,
    pub matched: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FlipOutcome {
    First,
    Match,
    Mismatch,
    Win,
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PairsState {
    Playing,
    Won,
}

pub struct PairsGame {
    cards: Vec<Card>,
    open: Option<usize>,
    moves: u32,
    state: PairsState,
}

impl PairsGame {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut kinds: Vec<u8> = (0..KINDS as u8).flat_map(|k| [k, k]).collect();
        for i in (1..kinds.len()).rev() {
            let j = rng.below(i as u64 + 1) as usize;
            kinds.swap(i, j);
        }
        Self {
            cards: kinds
                .into_iter()
                .map(|kind| Card { kind, open: false, matched: false })
                .collect(),
            open: None,
            moves: 0,
            state: PairsState::Playing,
        }
    }

    pub fn card(&self, index: usize) -> Option<Card> {
        self.cards.get(index).copied()
    }

    pub fn moves(&self) -> u32 {
        self.moves
    }

    pub fn state(&self) -> PairsState {
        self.state
    }

    pub fn flip(&mut self, index: usize) -> FlipOutcome {
        if index >= self.cards.len() || self.cards[index].matched || self.cards[index].open {
            return FlipOutcome::Invalid;
        }
        self.moves += 1;
        self.cards[index].open = true;
        match self.open {
            None => {
                self.open = Some(index);
                FlipOutcome::First
            }
            Some(first) => {
                self.open = None;
                if self.cards[first].kind == self.cards[index].kind {
                    self.cards[first].matched = true;
                    self.cards[index].matched = true;
                    if self.cards.iter().all(|c| c.matched) {
                        self.state = PairsState::Won;
                        FlipOutcome::Win
                    } else {
                        FlipOutcome::Match
                    }
                } else {
                    self.cards[first].open = false;
                    self.cards[index].open = false;
                    FlipOutcome::Mismatch
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs() -> PairsGame {
        PairsGame::new(1)
    }

    // Тестовый помощник: две карты одного вида.
    impl PairsGame {
        fn find_pair(&self, kind: u8) -> (usize, usize) {
            let idx: Vec<usize> = (0..CARDS).filter(|&i| self.cards[i].kind == kind).collect();
            (idx[0], idx[1])
        }
    }

    #[test]
    fn deck_has_each_pair_twice() {
        let g = pairs();
        assert_eq!(g.cards.len(), CARDS);
        for kind in 0..KINDS as u8 {
            assert_eq!(g.cards.iter().filter(|c| c.kind == kind).count(), 2, "kind {kind}");
        }
    }

    #[test]
    fn same_seed_same_shuffle() {
        let a = pairs();
        let b = pairs();
        let ka: Vec<u8> = a.cards.iter().map(|c| c.kind).collect();
        let kb: Vec<u8> = b.cards.iter().map(|c| c.kind).collect();
        assert_eq!(ka, kb);
    }

    #[test]
    fn different_seeds_differ() {
        let a = pairs();
        let b = PairsGame::new(2);
        let ka: Vec<u8> = a.cards.iter().map(|c| c.kind).collect();
        let kb: Vec<u8> = b.cards.iter().map(|c| c.kind).collect();
        assert_ne!(ka, kb);
    }

    #[test]
    fn first_flip_opens_card() {
        let mut g = pairs();
        assert_eq!(g.flip(0), FlipOutcome::First);
        assert!(g.cards[0].open);
    }

    #[test]
    fn matching_flip_marks_pair() {
        let mut g = pairs();
        let (a, b) = g.find_pair(0);
        assert_eq!(g.flip(a), FlipOutcome::First);
        assert_eq!(g.flip(b), FlipOutcome::Match);
        assert!(g.cards[a].matched && g.cards[b].matched);
    }

    #[test]
    fn mismatch_closes_cards() {
        let mut g = pairs();
        let a = 0;
        let b = (1..CARDS).find(|&i| g.cards[i].kind != g.cards[a].kind).unwrap();
        assert_eq!(g.flip(a), FlipOutcome::First);
        assert_eq!(g.flip(b), FlipOutcome::Mismatch);
        assert!(!g.cards[a].open && !g.cards[b].open);
    }

    #[test]
    fn flipping_open_card_is_invalid() {
        let mut g = pairs();
        g.flip(0);
        assert_eq!(g.flip(0), FlipOutcome::Invalid);
    }

    #[test]
    fn flipping_matched_card_is_invalid() {
        let mut g = pairs();
        let (a, b) = g.find_pair(0);
        g.flip(a);
        g.flip(b);
        assert_eq!(g.flip(a), FlipOutcome::Invalid);
    }

    #[test]
    fn win_after_all_pairs() {
        let mut g = pairs();
        let mut last = FlipOutcome::First;
        for kind in 0..KINDS as u8 {
            let (a, b) = g.find_pair(kind);
            g.flip(a);
            last = g.flip(b);
        }
        assert_eq!(last, FlipOutcome::Win);
        assert_eq!(g.state, PairsState::Won);
    }

    #[test]
    fn moves_count_every_flip() {
        let mut g = pairs();
        g.flip(0);
        let b = (1..CARDS).find(|&i| g.cards[i].kind != g.cards[0].kind).unwrap();
        g.flip(b);
        assert_eq!(g.moves, 2);
    }
}
