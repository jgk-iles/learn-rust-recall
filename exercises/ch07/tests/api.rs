//! Integration tests see your crate from the outside, exactly like a user
//! would. Only `pub` items reachable from the crate root are visible here.

use ch07::card::Card;
use ch07::deck::Deck;
use ch07::parse::parse_deck;

#[test]
fn modules_are_public() {
    let mut deck = Deck::new("spanish");
    deck.add(Card::new("hola", "hello"));
    assert_eq!(deck.len(), 1);
    assert_eq!(deck.cards()[0].back, "hello");
}

#[test]
fn root_re_exports() {
    // `pub use` makes these available at the crate root too.
    let card: ch07::Card = ch07::Card::new("a", "b");
    let deck: ch07::Deck = ch07::Deck::new("x");
    assert_eq!(card.front, "a");
    assert!(deck.is_empty());
}

#[test]
fn parsing() {
    let cards = parse_deck("# c\nhola\thello\n\nadiós\tgoodbye").unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(parse_deck("ok\tfine\nbroken"), Err(2));
}
