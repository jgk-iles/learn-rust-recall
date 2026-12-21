//! Chapter 10: Persistence.
//!
//! Cards to and from JSON with serde, then a small SQLite store with
//! migrations. Times are plain Unix seconds (`i64`) here to keep the focus
//! on storage.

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
    // ✂ serde_json::to_string_pretty (it cannot fail for these types)
    serde_json::to_string_pretty(cards).expect("cards always serialize")
    // ✂ end
}

pub fn from_json(text: &str) -> Result<Vec<Card>, serde_json::Error> {
    // ✂ serde_json::from_str
    serde_json::from_str(text)
    // ✂ end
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
        // ✂ transaction(), execute_batch each pending migration, pragma_update, commit
        let current = self.schema_version()?;
        let tx = self.conn.transaction()?;
        for sql in &MIGRATIONS[current..] {
            tx.execute_batch(sql)?;
        }
        tx.pragma_update(None, "user_version", MIGRATIONS.len() as i64)?;
        tx.commit()?;
        Ok(())
        // ✂ end
    }

    /// Insert a card and return its new id.
    pub fn add(&self, deck: &str, card: &Card) -> Result<i64> {
        // ✂ execute an INSERT with params![...], then last_insert_rowid
        self.conn.execute(
            "INSERT INTO cards (deck, front, back) VALUES (?1, ?2, ?3)",
            params![deck, card.front, card.back],
        )?;
        Ok(self.conn.last_insert_rowid())
        // ✂ end
    }

    pub fn get(&self, id: i64) -> Result<Card> {
        // ✂ query_row, .optional()?, then ok_or(StoreError::NoSuchCard(id))
        self.conn
            .query_row("SELECT front, back FROM cards WHERE id = ?1", [id], |row| {
                Ok(Card {
                    front: row.get(0)?,
                    back: row.get(1)?,
                    tags: vec![],
                })
            })
            .optional()?
            .ok_or(StoreError::NoSuchCard(id))
        // ✂ end
    }

    /// The ids and cards in a deck, in insertion order.
    pub fn deck(&self, deck: &str) -> Result<Vec<(i64, Card)>> {
        // ✂ prepare, query_map, collect
        let mut stmt = self
            .conn
            .prepare("SELECT id, front, back FROM cards WHERE deck = ?1 ORDER BY id")?;
        let rows = stmt.query_map([deck], |row| {
            Ok((
                row.get(0)?,
                Card {
                    front: row.get(1)?,
                    back: row.get(2)?,
                    tags: vec![],
                },
            ))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
        // ✂ end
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
        // ✂ WHERE due IS NULL OR due <= ?1
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM cards WHERE due IS NULL OR due <= ?1 ORDER BY id")?;
        let rows = stmt.query_map([now], |row| row.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
        // ✂ end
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
