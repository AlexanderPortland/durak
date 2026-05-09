use crate::card::{Card, Rank, Suit};
use rand::Rng;
use rand::seq::SliceRandom;

const RANKS: [Rank; 9] = [
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
];

const SUITS: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

pub fn new_shuffled(rng: &mut impl Rng) -> Vec<Card> {
    let mut cards: Vec<Card> = SUITS
        .iter()
        .flat_map(|&suit| RANKS.iter().map(move |&rank| Card { rank, suit }))
        .collect();
    cards.shuffle(rng);
    cards
}
