use crate::{action::Action, rules::Ruleset, state::ObservedState};

pub trait Player<R: Ruleset> {
    fn choose_action(&mut self, legal_actions: &[Action], state: ObservedState<'_, R>) -> Action;
}
