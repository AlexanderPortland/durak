use crate::card::Card;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Attack(Card),
    Defend { attack_no: usize, with: Card },
    PassOn(Card),
    TakeCards,
    Done,
}
