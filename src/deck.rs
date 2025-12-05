use std::fmt;

use crate::game::{Character, Status};


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Card {
    Strike,
    Defend,
    Bash,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Card::Bash => write!(f, "{}", "Bash"),
            Card::Defend => write!(f, "{}", "Defend"),
            Card::Strike => write!(f, "{}", "Strike"),
        }
    }
}

impl Card {
    pub fn play(&self, user: &mut Character, target: &mut Character) {
        match self {
            Card::Strike => {
                let damage_value = 6u8;

                let vuln_mult = if target.effects.contains_key(&Status::Vulnerable) {
                    2
                } else {
                    1
                };

                target.health -= damage_value * vuln_mult;
            }
            Card::Defend => {
                let defense_value = 5u8;
                let armor = user
                    .effects
                    .entry(Status::Armor)
                    .and_modify(|armor| *armor += defense_value)
                    .or_insert(0);
            }
            Card::Bash => {
                let damage_value = 10u8;
                let vuln_value = 3u8;

                target.health -= damage_value;

                target
                    .effects
                    .entry(Status::Vulnerable)
                    .and_modify(|vuln| *vuln += vuln_value)
                    .or_insert(vuln_value);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Deck {
    pub draw: Vec<Card>,
    pub hand: Vec<Card>,
    pub discard: Vec<Card>,
    pub exhaust: Vec<Card>,
}

impl Default for Deck {
    fn default() -> Self {
        Self {
            draw: vec![
                vec![Card::Strike; 5],
                vec![Card::Defend; 5],
                vec![Card::Bash],
            ]
            .concat(),
            discard: vec![],
            exhaust: vec![],
            hand: vec![],
        }
    }
}

impl Deck {
    pub fn new(cards: Vec<Card>) -> Self {
        Self {
            draw: cards,
            hand: vec![],
            discard: vec![],
            exhaust: vec![],
        }
    }

    pub fn draw(&mut self, count: usize) {
        for _ in 0..count {
            if let Some(card) = self.draw.pop() {
                self.hand.push(card);
            }
        }
    }

    pub fn shuffle_discard(&mut self) {
        self.draw.extend(&self.discard);

        let mut rng = rand::rng();
        rand::prelude::SliceRandom::shuffle(&mut self.draw[..], &mut rng);
    }

    pub fn discard(&mut self, hand_idx: usize) {
        let card = self.hand.remove(hand_idx);
        self.discard.push(card);
    }
}

#[test]
fn shuffling_deck() {
    let mut deck = Deck::default();

    let unshuffled = deck.clone();
    println!("{deck:?}");

    deck.shuffle_discard();

    println!("{deck:?}");
    assert_ne!(unshuffled, deck);
}

#[test]
fn drawing_cards() {
    let cards_total = 11;
    let drawn_count = 3;
    let mut deck = Deck::default();

    deck.shuffle_discard();

    deck.draw(drawn_count);

    assert!(
        deck.draw.len() == cards_total - drawn_count
            && deck.hand.len() == drawn_count
            && deck.discard.is_empty()
            && deck.exhaust.is_empty(),
        "cards drawn"
    );
}
