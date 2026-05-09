use std::marker::PhantomData;

use serde::{Deserialize, Serialize};

use crate::{
    card::{Card, Rank, Suit},
    rules::Ruleset,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState<R: Ruleset + ?Sized> {
    pub hands: Vec<Vec<Card>>,
    pub deck: Vec<Card>,
    pub trump: Suit,
    pub discard: Vec<Card>,
    /// Attack <-> Defense card pairs
    pub table: Vec<(Card, Option<Card>)>,
    pub attackers: Vec<usize>,
    pub defender: usize,
    pub active_player: usize,
    pub finish_order: Vec<usize>,
    pub phase: Phase,
    _ruleset: PhantomData<R>,
}

impl<R: Ruleset + ?Sized> GameState<R> {
    pub fn table_contains_rank(&self, rank: Rank) -> bool {
        self.table
            .iter()
            .flat_map(|(attack, defense)| std::iter::once(attack).chain(defense))
            .any(|card| card.rank == rank)
    }

    pub fn undefended_attacks(&self) -> usize {
        self.table
            .iter()
            .filter(|(_attack, defence)| defence.is_none())
            .count()
    }

    pub fn table_full(&self) -> bool {
        R::table_full(&self)
    }

    pub fn draw_up_to_size(&mut self) {
        let draw_order = self
            .attackers
            .iter()
            .copied()
            .chain([(self.defender + 1) % self.hands.len(), self.defender].into_iter());

        for player in draw_order {
            let hand = &mut self.hands[player];
            let needed = 6usize.saturating_sub(hand.len());
            let take = needed.min(self.deck.len());
            hand.extend(self.deck.drain(self.deck.len() - take..));

            if hand.is_empty() && !self.finish_order.contains(&player) {
                self.finish_order.push(player);
                if self.finish_order.len() == self.hands.len() - 1 {
                    // find the one player who hasn't finished.
                    let loser = (0..self.hands.len())
                        .find(|player| !self.finish_order.contains(player))
                        .unwrap();
                    self.phase = Phase::GameOver { loser }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Attacking,
    Defending,
    GameOver { loser: usize },
}
