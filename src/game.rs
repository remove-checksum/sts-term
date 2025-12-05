use std::collections::BTreeMap;
use crate::deck::Deck;

#[derive(PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Status {
    Vulnerable,
    Armor,
    Damage,
}

pub enum Initiative {
    Enemy(usize),
    Player,
}

#[derive(Debug)]
pub struct Character {
    pub health: u8,
    pub effects: BTreeMap<Status, u8>,
}

impl Character {
    const DEFAULT_RESOURCE: u8 = 3;

    fn new(health: u8) -> Self {
        Self {
            health: health,
            effects: BTreeMap::new(),
        }
    }

    fn apply_status(&mut self, (status, val): (Status, u8)) {
        *(self.effects.entry(status).or_default()) += val;
    }
}

pub struct Game {
    pub char: Character,
    pub enemies: Vec<Character>,
    pub resource: u8,
    pub initiative: Initiative,
    pub deck: Deck,
}

impl Game {
    pub fn new() -> Self {
        Self {
            char: Character::new(80),
            enemies: vec![Character::new(20), Character::new(20)],
            initiative: Initiative::Player,
            deck: Deck::default(),
            resource: Character::DEFAULT_RESOURCE,
        }
    }

    fn step(&mut self, card_idx: usize, target_idx: usize) {
        if let Initiative::Player = self.initiative {
            let card = self.deck.hand[card_idx];
            card.play(&mut self.char, &mut self.enemies[target_idx]);
            self.deck.discard(card_idx);

            let random_enemy_idx = rand::random_range(0..self.enemies.len());
            self.initiative = Initiative::Enemy(random_enemy_idx);
        } else {
            self.char.health -= 5;
            self.initiative = Initiative::Player;
        }
    }
}

#[test]
fn status_application() {
    let mut game = Game::new();

    println!("{:?}", game.char);

    game.char.apply_status((Status::Vulnerable, 10));
    assert_eq!(*game.char.effects.get(&Status::Vulnerable).unwrap(), 10u8);

    game.char.apply_status((Status::Vulnerable, 10));
    assert_eq!(*game.char.effects.get(&Status::Vulnerable).unwrap(), 20u8);
}
