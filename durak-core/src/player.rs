use std::io::stdin;

use rand::Rng;

use crate::{
    action::Action,
    rules::{BrownDurakRules, Ruleset},
    state::ObservedState,
};

/// A player that needs access to seeded randomness.
pub trait Player<Rules: Ruleset, Rand: Rng> {
    fn choose_action(
        &mut self,
        legal_actions: &[Action],
        state: ObservedState<'_, Rules>,
        rng: &mut Rand,
    ) -> Action;
}

impl<T, Rules: Ruleset, Rand: Rng> Player<Rules, Rand> for T
where
    T: DeterministicPlayer<Rules>,
{
    fn choose_action(
        &mut self,
        legal_actions: &[Action],
        state: ObservedState<'_, Rules>,
        _rng: &mut Rand,
    ) -> Action {
        self.choose_action(legal_actions, state)
    }
}

/// A player that doesn't need access to any seeded randomness.
pub trait DeterministicPlayer<R: Ruleset> {
    fn choose_action(&mut self, legal_actions: &[Action], state: ObservedState<'_, R>) -> Action;
}

pub struct RandomPlayer;
impl<Rand: Rng> Player<BrownDurakRules, Rand> for RandomPlayer {
    fn choose_action(
        &mut self,
        legal_actions: &[Action],
        _state: ObservedState<'_, BrownDurakRules>,
        rng: &mut Rand,
    ) -> Action {
        eprintln!(
            "[*] as player {:?} in {:?}, i can do {:?}",
            _state.my_player_no, _state, legal_actions
        );
        // Just choose a random legal action
        legal_actions[rng.random_range(0..legal_actions.len())]
    }
}

pub struct InputPlayer;
impl<R: Ruleset> DeterministicPlayer<R> for InputPlayer {
    fn choose_action(&mut self, legal_actions: &[Action], state: ObservedState<'_, R>) -> Action {
        eprintln!(
            "[!] as player {:?} in {:?}, you can do {:?}",
            state.my_player_no, state, legal_actions
        );

        let max_action_no = legal_actions.len() - 1;
        loop {
            eprintln!("what would you like to do? (input 0-{max_action_no})",);
            let mut input = String::new();
            stdin().read_line(&mut input).unwrap();
            let input = input.replace("\n", "");
            if let Ok(val) = input.parse::<usize>() {
                if val <= max_action_no {
                    return legal_actions[val];
                }
            }
        }
    }
}
