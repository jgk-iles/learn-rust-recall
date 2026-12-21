//! Chapter 10: Persistence.
//!
//! Cards to and from JSON with serde, then a small SQLite store with
//! migrations. Times are plain Unix seconds (`i64`) here to keep the focus
//! on storage.

#![allow(unused_variables, unused_mut, unused_imports, dead_code)]

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub front: String,
    pub back: String,
    /// Missing in older files: `#[serde(default)]` makes that an empty list.
    #[serde(default)]
    pub tags: Vec<String>,
}

impl Card {
    pub fn new(front: &str, back: &str) -> Card {
        Card {
            front: front.into(),
            back: back.into(),
            tags: vec![],
        }
    }
}

// ---- JSON ---------------------------------------------------------------

pub fn to_json(cards: &[Card]) -> String {
    todo!("serde_json::to_string_pretty (it cannot fail for these types)")
}

pub fn from_json(text: &str) -> Result<Vec<Card>, serde_json::Error> {
    todo!("serde_json::from_str")
}

// ---- SQLite -------------------------------------------------------------

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("no card with id {0}")]
    NoSuchCard(i64),
}

pub type Result<T, E = StoreError> = std::result::Result<T, E>;

/// Migration `i` takes the schema from version `i` to `i + 1`.
pub const MIGRATIONS: &[&str] = &[
    "CREATE TABLE cards (
        id    INTEGER PRIMARY KEY,
        deck  TEXT NOT NULL,
        front TEXT NOT NULL,
        back  TEXT NOT NULL
    );",
    "ALTER TABLE cards ADD COLUMN due INTEGER;",
];

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open_in_memory() -> Result<Store> {
        let mut store = Store {
            conn: Connection::open_in_memory()?,
        };
        store.migrate()?;
        Ok(store)
    }

    pub fn schema_version(&self) -> Result<usize> {
        let v: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        Ok(v as usize)
    }

    /// Apply every migration after the current `user_version`, inside one
    /// transaction, then record the new version.
    pub fn migrate(&mut self) -> Result<()> {
        todo!("transaction(), execute_batch each pending migration, pragma_update, commit")
    }

    /// Insert a card and return its new id.
    pub fn add(&self, deck: &str, card: &Card) -> Result<i64> {
        todo!("execute an INSERT with params![...], then last_insert_rowid")
    }

    pub fn get(&self, id: i64) -> Result<Card> {
        todo!("query_row, .optional()?, then ok_or(StoreError::NoSuchCard(id))")
    }

    /// The ids and cards in a deck, in insertion order.
    pub fn deck(&self, deck: &str) -> Result<Vec<(i64, Card)>> {
        todo!("prepare, query_map, collect")
    }

    pub fn set_due(&self, id: i64, due: i64) -> Result<()> {
        let changed = self
            .conn
            .execute("UPDATE cards SET due = ?2 WHERE id = ?1", [id, due])?;
        if changed == 0 {
            return Err(StoreError::NoSuchCard(id));
        }
        Ok(())
    }

    /// Ids of cards that are new (no due time) or due at or before `now`.
    pub fn due_ids(&self, now: i64) -> Result<Vec<i64>> {
        todo!("WHERE due IS NULL OR due <= ?1")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip() {
        let cards = vec![Card::new("hola", "hello"), Card::new("adiós", "goodbye")];
        let json = to_json(&cards);
        assert!(json.contains("\"front\": \"hola\""));
        assert_eq!(from_json(&json).unwrap(), cards);
    }

    #[test]
    fn json_defaults_and_errors() {
        let cards = from_json(r#"[{"front": "a", "back": "b"}]"#).unwrap();
        assert!(cards[0].tags.is_empty());
        let err = from_json(r#"[{"front": "a"}]"#).unwrap_err();
        assert!(err.to_string().contains("missing field `back`"));
    }

    #[test]
    fn migrates() {
        let store = Store::open_in_memory().unwrap();
        assert_eq!(store.schema_version().unwrap(), 2);
    }

    #[test]
    fn stores_cards() {
        let store = Store::open_in_memory().unwrap();
        let a = store.add("spanish", &Card::new("hola", "hello")).unwrap();
        let b = store
            .add("spanish", &Card::new("adiós", "goodbye"))
            .unwrap();
        store.add("rust", &Card::new("Vec", "growable")).unwrap();
        assert_ne!(a, b);
        assert_eq!(store.get(b).unwrap().front, "adiós");
        assert!(matches!(store.get(99), Err(StoreError::NoSuchCard(99))));
        let deck = store.deck("spanish").unwrap();
        assert_eq!(deck.len(), 2);
        assert_eq!(deck[0], (a, Card::new("hola", "hello")));
    }

    #[test]
    fn due_cards() {
        let store = Store::open_in_memory().unwrap();
        let a = store.add("d", &Card::new("a", "1")).unwrap();
        let b = store.add("d", &Card::new("b", "2")).unwrap();
        store.set_due(a, 1_000).unwrap();
        assert_eq!(store.due_ids(500).unwrap(), [b]);
        assert_eq!(store.due_ids(1_000).unwrap(), [a, b]);
        assert!(store.set_due(42, 0).is_err());
    }
}
