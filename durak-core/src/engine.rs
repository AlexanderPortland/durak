use rand::Rng;

use crate::{action::Action, player::Player, rules::Ruleset, state::GameState};

struct Game<R: Ruleset> {
    players: Vec<Box<dyn Player<R>>>,
    current_state: GameState<R>,
}

impl<R: Ruleset> Game<R> {
    pub fn new(players: Vec<Box<dyn Player<R>>>, rng: &mut impl Rng) -> Self {
        Game {
            current_state: GameState::new(players.len(), rng),
            players,
        }
    }

    pub fn play(mut self) -> (Vec<usize>, usize) {
        loop {
            match self.current_state.phase {
                crate::state::Phase::GameOver { loser } => {
                    return (self.current_state.finish_order, loser);
                }
                _ => {
                    let next_player = &mut self.players[self.current_state.active_player];
                    let legal_actions = R::legal_actions(&self.current_state);
                    let visible_state = self
                        .current_state
                        .as_visible_to(self.current_state.active_player);
                    let chosen_action = next_player.choose_action(&legal_actions, visible_state);
                    self.current_state = R::apply(&self.current_state, &chosen_action);
                }
            }
        }
    }
}
