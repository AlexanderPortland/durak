mod action;
mod card;
mod deck;
mod engine;
mod player;
mod rules;
mod state;

#[cfg(test)]
mod test {
    use rand::rng;

    use crate::{engine, player};

    #[test]
    fn test() {
        let mut rng = rng();
        let game = engine::Game::new(
            vec![
                Box::new(player::RandomPlayer),
                Box::new(player::InputPlayer),
                Box::new(player::RandomPlayer),
            ],
            &mut rng,
        );
        let res = game.play();
        eprintln!("res {res:?}");
    }
}
