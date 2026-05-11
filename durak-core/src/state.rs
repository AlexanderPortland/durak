use std::marker::PhantomData;

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::{
    card::{Card, Rank, Suit},
    deck,
    rules::Ruleset,
};

type Table = Vec<(Card, Option<Card>)>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState<R: Ruleset + ?Sized> {
    pub hands: Vec<Vec<Card>>,
    pub deck: Vec<Card>,
    pub trump: Suit,
    pub discard: Vec<Card>,
    /// Attack <-> Defense card pairs
    pub table: Table,
    pub attackers: Vec<usize>,
    pub defender: usize,
    pub active_player: usize,
    pub finish_order: Vec<usize>,
    pub phase: Phase,
    _ruleset: PhantomData<R>,
}

#[derive(Debug)]
pub struct ObservedState<'s, R: Ruleset + ?Sized> {
    pub my_hand: &'s [Card],
    pub my_player_no: usize,
    pub active_player: usize,
    pub attackers: &'s [usize],
    pub defender: usize,
    pub trump: Suit,
    pub table: &'s Table,
    pub discard_len: usize,
    pub deck_len: usize,
    pub deck_last_card: Option<&'s Card>,
    pub hand_sizes: Vec<usize>,
    pub finish_order: &'s [usize],
    pub phase: Phase,
    _ruleset: PhantomData<R>,
}

impl<R: Ruleset + ?Sized> GameState<R> {
    pub fn new(num_players: usize, rng: &mut impl Rng) -> Self {
        let mut deck = deck::new_shuffled(rng);
        let trump = deck.last().unwrap().suit;
        let hands = (0..num_players)
            .map(|_| deck.drain(..6).collect())
            .collect();

        Self {
            hands,
            deck,
            trump,
            discard: vec![],
            table: vec![],
            attackers: vec![0],
            // TODO: right now the game starts with a 0 -> 1 attack,
            // but in reality should be based on who has the lowest trump card.
            active_player: 0,
            defender: 1,
            finish_order: vec![],
            phase: Phase::Attacking,
            _ruleset: PhantomData,
        }
    }

    pub fn as_visible_to(&self, player: usize) -> ObservedState<R> {
        ObservedState {
            my_hand: &self.hands[player],
            my_player_no: player,
            active_player: self.active_player,
            attackers: &self.attackers,
            defender: self.defender,
            trump: self.trump,
            table: &self.table,
            discard_len: self.discard.len(),
            deck_len: self.deck.len(),
            deck_last_card: self.deck.last(),
            hand_sizes: self.hands.iter().map(Vec::len).collect(),
            finish_order: &self.finish_order,
            phase: self.phase,
            _ruleset: self._ruleset,
        }
    }

    pub fn get_next_active(&self, from: usize) -> usize {
        let mut next = (from + 1) % self.hands.len();
        while self.finish_order.contains(&next) {
            next = (next + 1) % self.hands.len();
        }
        next
    }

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
            .chain([self.get_next_active(self.defender), self.defender].into_iter());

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
