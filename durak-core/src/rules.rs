use std::fmt::Debug;

use crate::{action::Action, card::Card, state::GameState};
pub use brown::BrownDurakRules;

pub trait Ruleset: Debug {
    /// The legal actions that `state`'s active player can take.
    fn legal_actions(state: &GameState<Self>) -> Vec<Action>;

    /// Will panic if the provided action is illegal.
    fn apply(state: &GameState<Self>, action: &Action) -> GameState<Self>;

    /// Whether the table is full with attacks according to this ruleset.
    fn table_full(state: &GameState<Self>) -> bool;
}

mod brown {
    use crate::state::Phase;

    use super::*;

    /// The Durak ruleset me and my friends typically play with.
    ///
    /// - only one player on the other side of the defender can attack
    /// - for your first attack you can pass on if you have a matching rank
    #[derive(Debug, Clone, Copy)]
    pub struct BrownDurakRules;

    impl Ruleset for BrownDurakRules {
        fn table_full(state: &GameState<Self>) -> bool {
            let max_attacks = if state.discard.is_empty() { 5 } else { 6 };
            state.table.len() >= max_attacks
        }

        fn legal_actions(state: &GameState<Self>) -> Vec<Action> {
            match state.phase {
                crate::state::Phase::Attacking => offensive_options(state),
                crate::state::Phase::Defending => defensive_options(state),
                _ => todo!(),
            }
        }

        fn apply(state: &GameState<Self>, action: &Action) -> GameState<Self> {
            let mut new_state = state.clone();

            debug_assert!(Self::legal_actions(state).contains(action));

            match *action {
                Action::Attack(attack) => {
                    debug_assert_eq!(state.phase, Phase::Attacking);
                    // Add this attack to the table
                    new_state.table.push((attack, None));
                    new_state.hands[state.active_player].retain(|&c| c != attack);
                    // Give initiative to the defender
                    new_state.active_player = state.defender;
                    new_state.phase = Phase::Defending;
                }
                Action::Defend { attack_no, with } => {
                    debug_assert_eq!(state.phase, Phase::Defending);
                    let (attack, defence) = &mut new_state.table[attack_no];
                    debug_assert!(with.beats(attack, new_state.trump));
                    // Play this card to defend
                    *defence = Some(with);
                    new_state.hands[state.active_player].retain(|&c| c != with);

                    // If all attacks are defended, return initiative to the last attacker
                    if new_state.table.iter().all(|(_, d)| d.is_some()) {
                        new_state.active_player = *new_state.attackers.last().unwrap();
                        new_state.phase = Phase::Attacking;
                    }
                }
                Action::PassOn(with_new_attack) => {
                    debug_assert_eq!(state.phase, Phase::Defending);
                    // Add the new attack
                    new_state.table.push((with_new_attack, None));
                    new_state.hands[state.active_player].retain(|&c| c != with_new_attack);
                    // Increment the defender & add the old defender to the attackers
                    new_state.attackers.push(state.defender);
                    new_state.defender = new_state.get_next_active(state.defender);
                    // Give the new defender initiative
                    new_state.active_player = new_state.defender;

                    // Remove the new defender if they used to be an attacker.
                    match new_state.attackers.first() {
                        Some(a) if *a == new_state.defender => {
                            new_state.attackers.remove(0);
                        }
                        _ => debug_assert!(!new_state.attackers.contains(&new_state.defender)),
                    }
                }
                Action::Done => {
                    debug_assert_eq!(state.phase, Phase::Attacking);
                    // If the attacker is before the defender, and there's not only two players
                    if state.active_player == *state.attackers.last().unwrap()
                        && state.active_player != state.get_next_active(state.defender)
                    {
                        // If we're the one directly attacking the defender,
                        // let the player on the other side of the defender tap in.
                        new_state.active_player = state.get_next_active(state.defender);
                    } else {
                        // Otherwise, they're good!
                        debug_assert_eq!(
                            state.active_player,
                            state.get_next_active(state.defender)
                        );

                        // Throw all cards into discards
                        new_state.discard.extend(
                            new_state
                                .table
                                .drain(..)
                                .flat_map(|(a, d)| std::iter::once(a).chain(d)),
                        );

                        new_state.draw_up_to_size();
                        if !matches!(new_state.phase, Phase::GameOver { .. }) {
                            new_state.active_player = state.defender;
                            new_state.attackers = vec![state.defender];
                            new_state.defender = state.get_next_active(state.defender);
                            new_state.phase = Phase::Attacking;
                        }
                    }
                }
                Action::TakeCards => {
                    debug_assert_eq!(state.phase, Phase::Defending);
                    // Have the old defender take all the cards on the table
                    new_state.hands[state.defender].extend(
                        new_state
                            .table
                            .drain(..)
                            .flat_map(|(a, d)| std::iter::once(a).chain(d)),
                    );

                    new_state.draw_up_to_size();
                    if !matches!(new_state.phase, Phase::GameOver { .. }) {
                        new_state.active_player = state.get_next_active(state.defender);
                        new_state.attackers = vec![new_state.active_player];
                        new_state.defender = state.get_next_active(new_state.active_player);
                        new_state.phase = Phase::Attacking;
                    }
                }
            }

            new_state
        }
    }

    fn offensive_options(state: &GameState<BrownDurakRules>) -> Vec<Action> {
        // if the table is full, all you can do is pass
        if state.table_full() || state.undefended_attacks() > state.hands[state.defender].len() {
            return vec![Action::Done];
        }

        // if there are no attacks, you can play anything
        let new_attacks = state.hands[state.active_player]
            .iter()
            .filter(|card: &&Card| state.table.is_empty() || state.table_contains_rank(card.rank))
            // An attack is only allowed if it's the first one, or if the table already contains its rank
            .map(|card_in_hand| Action::Attack(*card_in_hand));

        // Attackers can also always pass...
        new_attacks.chain(std::iter::once(Action::Done)).collect()
    }

    fn defensive_options(state: &GameState<BrownDurakRules>) -> Vec<Action> {
        // you can defend any of your undefended attacks with better cards
        let hand = &state.hands[state.active_player];
        state
            .table
            .iter()
            .enumerate()
            .filter(|(_, (_, defence))| defence.is_none())
            .map(|(attack_no, (attack, _))| (attack_no, *attack))
            // You can defend each attack...
            .flat_map(|attack| defences(attack, hand, state))
            // or pass on...
            .chain(passes(hand, state))
            // or pick up the cards!
            .chain(std::iter::once(Action::TakeCards))
            .collect()
    }

    fn defences(
        (attack_no, attack): (usize, Card),
        hand: &[Card],
        state: &GameState<BrownDurakRules>,
    ) -> impl Iterator<Item = Action> {
        hand.iter()
            .filter(move |potential_defence| potential_defence.beats(&attack, state.trump))
            .map(move |defence| Action::Defend {
                attack_no,
                with: *defence,
            })
    }

    fn passes(hand: &[Card], state: &GameState<BrownDurakRules>) -> impl Iterator<Item = Action> {
        hand.iter()
            .filter(move |card| {
                // It's only legal to pass if all of the cards are the same rank, none are defended, and you
                // have a card of that rank.
                if let Some((first, None)) = state.table.first() {
                    state
                        .table
                        .iter()
                        .all(|(attack, defence)| attack.rank == first.rank && defence.is_none())
                        && card.rank == first.rank
                } else {
                    false
                }
            })
            .map(|pass_card| Action::PassOn(*pass_card))
    }
}
