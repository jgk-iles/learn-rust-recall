//! A SQLite database of decks, cards, review state and changes.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use thiserror::Error;

use crate::card::{Card, Rating};
use crate::change::{Author, CardId, Change, ChangeSet, StoredCard};
use crate::review::ReviewState;
use crate::scheduler::Memory;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("bad change record: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no card with id {0}")]
    NoSuchCard(CardId),
    #[error("this database is from a newer Recall (schema {found}, this one knows {known})")]
    TooNew { found: usize, known: usize },
}

pub type Result<T, E = StoreError> = std::result::Result<T, E>;

/// Each entry upgrades the schema by one version. Never edit one that has
/// shipped: add a new one instead.
const MIGRATIONS: &[&str] = &[
    // 1: decks and cards (Chapter 10)
    "CREATE TABLE decks (
        id   INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE
    );
    CREATE TABLE cards (
        id          INTEGER PRIMARY KEY,
        deck_id     INTEGER NOT NULL REFERENCES decks(id),
        front       TEXT NOT NULL,
        back        TEXT NOT NULL,
        tags        TEXT NOT NULL DEFAULT '',
        stability   REAL,
        difficulty  REAL,
        last_review INTEGER,
        due         INTEGER,
        reps        INTEGER NOT NULL DEFAULT 0,
        lapses      INTEGER NOT NULL DEFAULT 0,
        UNIQUE (deck_id, front, back)
    );
    CREATE INDEX cards_due ON cards(due);",
    // 2: the change log (Chapter 12)
    "CREATE TABLE change_sets (
        id      INTEGER PRIMARY KEY,
        at      INTEGER NOT NULL,
        author  TEXT NOT NULL,
        message TEXT NOT NULL,
        changes TEXT NOT NULL,
        undone  INTEGER NOT NULL DEFAULT 0
    );",
];

const CARD_COLUMNS: &str = "c.id, d.name, c.front, c.back, c.tags,
     c.stability, c.difficulty, c.last_review, c.due, c.reps, c.lapses";

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        Store::setup(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Store> {
        Store::setup(Connection::open_in_memory()?)
    }

    fn setup(conn: Connection) -> Result<Store> {
        conn.pragma_update(None, "foreign_keys", true)?;
        let mut store = Store { conn };
        store.migrate()?;
        Ok(store)
    }

    pub fn schema_version(&self) -> Result<usize> {
        let v: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))?;
        Ok(v as usize)
    }

    /// Run every migration the database has not seen yet, in one transaction.
    fn migrate(&mut self) -> Result<()> {
        let current = self.schema_version()?;
        if current > MIGRATIONS.len() {
            return Err(StoreError::TooNew {
                found: current,
                known: MIGRATIONS.len(),
            });
        }
        let tx = self.conn.transaction()?;
        for sql in &MIGRATIONS[current..] {
            tx.execute_batch(sql)?;
        }
        tx.pragma_update(None, "user_version", MIGRATIONS.len() as i64)?;
        tx.commit()?;
        Ok(())
    }

    // ---- reading -------------------------------------------------------

    /// Every deck with its number of cards, by name.
    pub fn decks(&self) -> Result<Vec<(String, usize)>> {
        let mut stmt = self.conn.prepare(
            "SELECT d.name, COUNT(c.id) FROM decks d
             LEFT JOIN cards c ON c.deck_id = d.id
             GROUP BY d.id ORDER BY d.name",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as usize)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn card(&self, id: CardId) -> Result<StoredCard> {
        get_card(&self.conn, id)
    }

    /// All cards, or one deck's, in the order they were added.
    pub fn cards(&self, deck: Option<&str>) -> Result<Vec<StoredCard>> {
        let sql = format!(
            "SELECT {CARD_COLUMNS} FROM cards c JOIN decks d ON d.id = c.deck_id
             WHERE (?1 IS NULL OR d.name = ?1) ORDER BY c.id"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([deck], card_from_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Cards to study at `now`: overdue ones first (most overdue first),
    /// then new ones, at most `limit` in all.
    pub fn due(&self, deck: Option<&str>, now: Timestamp, limit: usize) -> Result<Vec<StoredCard>> {
        let sql = format!(
            "SELECT {CARD_COLUMNS} FROM cards c JOIN decks d ON d.id = c.deck_id
             WHERE (?1 IS NULL OR d.name = ?1) AND (c.due IS NULL OR c.due <= ?2)
             ORDER BY c.due IS NULL, c.due, c.id
             LIMIT ?3"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![deck, now.as_second(), limit as i64], card_from_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Cards whose front or back contains `query`, ignoring case.
    pub fn search(&self, query: &str) -> Result<Vec<StoredCard>> {
        let q = query.to_lowercase();
        let mut cards = self.cards(None)?;
        cards.retain(|c| {
            c.card.front.to_lowercase().contains(&q) || c.card.back.to_lowercase().contains(&q)
        });
        Ok(cards)
    }

    pub fn tag_counts(&self) -> Result<BTreeMap<String, usize>> {
        let mut counts = BTreeMap::new();
        for c in self.cards(None)? {
            for tag in c.card.tags {
                *counts.entry(tag).or_insert(0) += 1;
            }
        }
        Ok(counts)
    }

    /// The most recent change sets, newest first.
    pub fn history(&self, limit: usize) -> Result<Vec<ChangeSet>> {
        self.change_sets("", limit)
    }

    fn change_sets(&self, filter: &str, limit: usize) -> Result<Vec<ChangeSet>> {
        let sql = format!(
            "SELECT id, at, author, message, changes, undone FROM change_sets
             {filter} ORDER BY id DESC LIMIT ?1"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([limit as i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, bool>(5)?,
            ))
        })?;
        let mut sets = Vec::new();
        for row in rows {
            let (id, at, author, message, changes, undone) = row?;
            sets.push(ChangeSet {
                id,
                at: timestamp(at)?,
                // Only this module writes the column, so a bad value is a bug.
                author: author.parse().expect("stored authors are valid"),
                message,
                changes: serde_json::from_str(&changes)?,
                undone,
            });
        }
        Ok(sets)
    }

    // ---- writing: every method records one change set -----------------

    /// Run `f` in a transaction and log the changes it returns as one set.
    /// If `f` fails, nothing is written. Returns the set's id, or `None` if
    /// nothing changed.
    fn write(
        &mut self,
        author: &Author,
        at: Timestamp,
        message: &str,
        f: impl FnOnce(&Transaction) -> Result<Vec<Change>>,
    ) -> Result<Option<i64>> {
        let tx = self.conn.transaction()?;
        let changes = f(&tx)?;
        if changes.is_empty() {
            return Ok(None);
        }
        tx.execute(
            "INSERT INTO change_sets (at, author, message, changes) VALUES (?1, ?2, ?3, ?4)",
            params![
                at.as_second(),
                author.to_string(),
                message,
                serde_json::to_string(&changes)?
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(Some(id))
    }

    /// Add cards to a deck, skipping any it already has. Returns how many
    /// were added.
    pub fn import(
        &mut self,
        deck: &str,
        cards: &[Card],
        author: &Author,
        at: Timestamp,
    ) -> Result<usize> {
        let message = format!("import into {deck}");
        let mut added = 0;
        self.write(author, at, &message, |tx| {
            let deck_id = deck_id(tx, deck)?;
            let mut changes = Vec::new();
            for card in cards {
                if let Some(id) = insert_card(tx, deck_id, None, card)? {
                    changes.push(Change::Add(StoredCard {
                        id,
                        deck: deck.to_string(),
                        card: card.clone(),
                        state: None,
                    }));
                }
            }
            added = changes.len();
            Ok(changes)
        })?;
        Ok(added)
    }

    pub fn add_card(
        &mut self,
        deck: &str,
        card: &Card,
        author: &Author,
        at: Timestamp,
    ) -> Result<Option<CardId>> {
        let mut new_id = None;
        self.write(author, at, &format!("add a card to {deck}"), |tx| {
            let deck_id = deck_id(tx, deck)?;
            new_id = insert_card(tx, deck_id, None, card)?;
            Ok(new_id
                .map(|id| {
                    Change::Add(StoredCard {
                        id,
                        deck: deck.to_string(),
                        card: card.clone(),
                        state: None,
                    })
                })
                .into_iter()
                .collect())
        })?;
        Ok(new_id)
    }

    pub fn edit_card(
        &mut self,
        id: CardId,
        card: &Card,
        author: &Author,
        at: Timestamp,
    ) -> Result<()> {
        self.write(author, at, &format!("edit #{id}"), |tx| {
            let before = get_card(tx, id)?.card;
            if before == *card {
                return Ok(vec![]);
            }
            set_content(tx, id, card)?;
            Ok(vec![Change::Edit {
                id,
                before,
                after: card.clone(),
            }])
        })?;
        Ok(())
    }

    pub fn delete_card(&mut self, id: CardId, author: &Author, at: Timestamp) -> Result<()> {
        self.write(author, at, &format!("delete #{id}"), |tx| {
            let card = get_card(tx, id)?;
            tx.execute("DELETE FROM cards WHERE id = ?1", [id])?;
            Ok(vec![Change::Delete(card)])
        })?;
        Ok(())
    }

    /// Save the result of a review. `after` comes from [`crate::review::review`].
    pub fn record_review(
        &mut self,
        id: CardId,
        rating: Rating,
        after: ReviewState,
        author: &Author,
    ) -> Result<()> {
        self.write(author, after.last_review, &format!("review #{id}"), |tx| {
            let before = get_card(tx, id)?.state;
            set_state(tx, id, Some(&after))?;
            Ok(vec![Change::Review {
                id,
                rating,
                before,
                after,
            }])
        })?;
        Ok(())
    }

    /// Revert the most recent change set that is not undone yet, and return
    /// it. `None` if there is nothing to undo.
    pub fn undo(&mut self) -> Result<Option<ChangeSet>> {
        let Some(set) = self.change_sets("WHERE undone = 0", 1)?.pop() else {
            return Ok(None);
        };
        let tx = self.conn.transaction()?;
        for change in set.changes.iter().rev() {
            revert(&tx, change)?;
        }
        tx.execute("UPDATE change_sets SET undone = 1 WHERE id = ?1", [set.id])?;
        tx.commit()?;
        Ok(Some(set))
    }
}

/// Put back what `change` replaced.
fn revert(conn: &Connection, change: &Change) -> Result<()> {
    match change {
        Change::Add(c) => {
            conn.execute("DELETE FROM cards WHERE id = ?1", [c.id])?;
        }
        Change::Delete(c) => {
            let deck_id = deck_id(conn, &c.deck)?;
            insert_card(conn, deck_id, Some(c.id), &c.card)?;
            set_state(conn, c.id, c.state.as_ref())?;
        }
        Change::Edit { id, before, .. } => set_content(conn, *id, before)?,
        Change::Review { id, before, .. } => set_state(conn, *id, before.as_ref())?,
    }
    Ok(())
}

// ---- helpers that work on a connection or a transaction ----------------
//
// A `Transaction` derefs to a `Connection`, so these take `&Connection` and
// work inside or outside one.

fn deck_id(conn: &Connection, name: &str) -> Result<i64> {
    conn.execute("INSERT OR IGNORE INTO decks (name) VALUES (?1)", [name])?;
    Ok(conn.query_row("SELECT id FROM decks WHERE name = ?1", [name], |r| r.get(0))?)
}

/// Insert a card unless its deck already has one with the same front and
/// back. Returns the new id, or `None` for a duplicate.
fn insert_card(
    conn: &Connection,
    deck_id: i64,
    id: Option<CardId>,
    card: &Card,
) -> Result<Option<CardId>> {
    let inserted = conn.execute(
        "INSERT OR IGNORE INTO cards (id, deck_id, front, back, tags) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, deck_id, card.front, card.back, card.tags.join(" ")],
    )?;
    Ok((inserted == 1).then(|| conn.last_insert_rowid()))
}

fn get_card(conn: &Connection, id: CardId) -> Result<StoredCard> {
    let sql = format!(
        "SELECT {CARD_COLUMNS} FROM cards c JOIN decks d ON d.id = c.deck_id WHERE c.id = ?1"
    );
    conn.query_row(&sql, [id], card_from_row)
        .optional()?
        .ok_or(StoreError::NoSuchCard(id))
}

fn set_content(conn: &Connection, id: CardId, card: &Card) -> Result<()> {
    conn.execute(
        "UPDATE cards SET front = ?2, back = ?3, tags = ?4 WHERE id = ?1",
        params![id, card.front, card.back, card.tags.join(" ")],
    )?;
    Ok(())
}

fn set_state(conn: &Connection, id: CardId, state: Option<&ReviewState>) -> Result<()> {
    conn.execute(
        "UPDATE cards SET stability = ?2, difficulty = ?3, last_review = ?4, due = ?5,
                          reps = ?6, lapses = ?7
         WHERE id = ?1",
        params![
            id,
            state.map(|s| s.memory.stability),
            state.map(|s| s.memory.difficulty),
            state.map(|s| s.last_review.as_second()),
            state.map(|s| s.due.as_second()),
            state.map_or(0, |s| s.reps),
            state.map_or(0, |s| s.lapses),
        ],
    )?;
    Ok(())
}

fn card_from_row(r: &Row) -> rusqlite::Result<StoredCard> {
    let tags: String = r.get(4)?;
    let state = match (r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?) {
        (Some(stability), Some(difficulty), Some(last), Some(due)) => Some(ReviewState {
            memory: Memory {
                stability,
                difficulty,
            },
            last_review: timestamp(last)?,
            due: timestamp(due)?,
            reps: r.get(9)?,
            lapses: r.get(10)?,
        }),
        _ => None,
    };
    Ok(StoredCard {
        id: r.get(0)?,
        deck: r.get(1)?,
        card: Card {
            front: r.get(2)?,
            back: r.get(3)?,
            tags: tags.split_whitespace().map(String::from).collect(),
        },
        state,
    })
}

fn timestamp(seconds: i64) -> rusqlite::Result<Timestamp> {
    Timestamp::from_second(seconds).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Integer, e.into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{add_days, review};
    use crate::scheduler::Leitner;

    fn t0() -> Timestamp {
        "2026-01-01T09:00:00Z".parse().unwrap()
    }

    fn sample() -> Store {
        let mut store = Store::open_in_memory().unwrap();
        let cards = [
            Card::new("hola", "hello").with_tags(&["spanish"]),
            Card::new("adiós", "goodbye").with_tags(&["spanish"]),
            Card::new("Vec", "a growable array").with_tags(&["rust"]),
        ];
        store.import("mixed", &cards, &Author::User, t0()).unwrap();
        store
    }

    #[test]
    fn migrates_to_the_latest_schema() {
        let store = Store::open_in_memory().unwrap();
        assert_eq!(store.schema_version().unwrap(), MIGRATIONS.len());
    }

    #[test]
    fn reopening_keeps_data() {
        let dir = std::env::temp_dir().join(format!("recall-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");
        let _ = std::fs::remove_file(&path);
        {
            let mut store = Store::open(&path).unwrap();
            store
                .import("d", &[Card::new("a", "b")], &Author::User, t0())
                .unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.cards(Some("d")).unwrap().len(), 1);
    }

    #[test]
    fn imports_once() {
        let mut store = sample();
        let again = store
            .import("mixed", &[Card::new("hola", "hello")], &Author::User, t0())
            .unwrap();
        assert_eq!(again, 0);
        assert_eq!(store.decks().unwrap(), [("mixed".to_string(), 3)]);
        assert_eq!(store.cards(None).unwrap()[0].card.tags, ["spanish"]);
        assert_eq!(store.tag_counts().unwrap()["spanish"], 2);
        assert_eq!(store.search("GROW").unwrap().len(), 1);
    }

    #[test]
    fn reviews_change_what_is_due() {
        let mut store = sample();
        assert_eq!(store.due(None, t0(), 10).unwrap().len(), 3);
        assert_eq!(store.due(None, t0(), 2).unwrap().len(), 2);

        let card = &store.due(None, t0(), 1).unwrap()[0];
        let state = review(&Leitner, None, Rating::Good, t0());
        store
            .record_review(card.id, Rating::Good, state, &Author::User)
            .unwrap();
        assert_eq!(store.card(card.id).unwrap().state, Some(state));
        assert_eq!(store.due(None, t0(), 10).unwrap().len(), 2);

        // A day later it is due again, and comes before the new cards.
        let due = store.due(None, add_days(t0(), 1), 10).unwrap();
        assert_eq!(due.len(), 3);
        assert_eq!(due[0].id, card.id);
    }

    #[test]
    fn logs_every_write() {
        let mut store = sample();
        let id = store.cards(None).unwrap()[0].id;
        let agent = Author::Agent("claude".into());
        store
            .edit_card(id, &Card::new("hola", "hi"), &agent, t0())
            .unwrap();
        let log = store.history(10).unwrap();
        assert_eq!(log.len(), 2);
        assert_eq!(log[0].author, agent);
        assert_eq!(log[0].changes.len(), 1);
        assert_eq!(log[1].message, "import into mixed");
        assert_eq!(log[1].changes.len(), 3);
    }

    #[test]
    fn undo_reverts_in_order() {
        let mut store = sample();
        let id = store.cards(None).unwrap()[1].id;
        let state = review(&Leitner, None, Rating::Easy, t0());
        store
            .record_review(id, Rating::Easy, state, &Author::User)
            .unwrap();
        store.delete_card(id, &Author::User, t0()).unwrap();
        assert!(store.card(id).is_err());

        // Undo the delete: the card comes back with its review state.
        store.undo().unwrap().unwrap();
        assert_eq!(store.card(id).unwrap().state, Some(state));
        // Undo the review: the card is new again.
        store.undo().unwrap().unwrap();
        assert_eq!(store.card(id).unwrap().state, None);
        // Undo the import: nothing left.
        store.undo().unwrap().unwrap();
        assert!(store.cards(None).unwrap().is_empty());
        assert!(store.undo().unwrap().is_none());
    }

    #[test]
    fn a_failed_write_changes_nothing() {
        let mut store = sample();
        assert!(matches!(
            store.edit_card(999, &Card::new("x", "y"), &Author::User, t0()),
            Err(StoreError::NoSuchCard(999))
        ));
        assert_eq!(store.history(10).unwrap().len(), 1);
    }
}
