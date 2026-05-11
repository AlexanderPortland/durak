use rand::Rng;

use crate::{action::Action, player::Player, rules::Ruleset, state::GameState};

pub struct Game<'r, Rules: Ruleset, Rand: Rng> {
    rng: &'r mut Rand,
    players: Vec<Box<dyn Player<Rules, Rand>>>,
    current_state: GameState<Rules>,
}

impl<'r, Rules: Ruleset, Rand: Rng> Game<'r, Rules, Rand> {
    pub fn new(players: Vec<Box<dyn Player<Rules, Rand>>>, rng: &'r mut Rand) -> Self {
        Game {
            current_state: GameState::new(players.len(), rng),
            rng,
            players,
        }
    }

    pub fn play(mut self) -> (Vec<usize>, usize) {
        loop {
            println!("current state is {:?}", self.current_state);
            match self.current_state.phase {
                crate::state::Phase::GameOver { loser } => {
                    return (self.current_state.finish_order, loser);
                }
                _ => {
                    let next_player = &mut self.players[self.current_state.active_player];
                    let legal_actions = Rules::legal_actions(&self.current_state);
                    let visible_state = self
                        .current_state
                        .as_visible_to(self.current_state.active_player);
                    let chosen_action =
                        next_player.choose_action(&legal_actions, visible_state, &mut self.rng);
                    self.current_state = Rules::apply(&self.current_state, &chosen_action);
                }
            }
        }
    }
}
