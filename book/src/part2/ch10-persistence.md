# Persistence

<div class="goal">

**In this chapter**

- Turn Rust values into JSON and back with `serde`.
- Store data in SQLite with `rusqlite`: statements, parameters, queries and transactions.
- Migrations, so a database made by an older Recall keeps working.
- One error type for a whole module, with `#[from]`.
- Recall keeps your cards and your progress in a database, and only shows what is due.

</div>

Recall can now schedule a card, but the schedule vanishes when the program exits. Tomorrow it would show you every card again, as new. This chapter gives Recall a memory of its own.

## Where to keep data

Three common choices, in order of ambition:

- **Plain text** you parse yourself, like Recall's TSV decks. Great for things people edit by hand.
- **A serialization format** like JSON or TOML, with `serde` doing the parsing. Good for settings and for sending data between programs.
- **A database.** SQLite is a whole SQL database in one file, with no server to run. Good when the data changes in small pieces, needs queries ("which cards are due?"), and must never be half-written.

Recall uses all three: TSV for decks you write, SQLite for the collection and your progress, and JSON inside the database for the change log in Chapter 12.

## `serde`

[`serde`](https://serde.rs) (SERialize/DEserialize) separates *what* your data looks like from *which format* it is written in. You derive two traits on your types, and any format crate (`serde_json`, `toml`, and dozens more) can then read and write them:

```console
cargo add serde --features derive
cargo add serde_json
```

```rust,ignore
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Card {
    front: String,
    back: String,
    #[serde(default)]          // a missing "tags" becomes an empty Vec
    tags: Vec<String>,
}

let card = Card { front: "hola".into(), back: "hello".into(), tags: vec![] };
let json = serde_json::to_string(&card)?;
// {"front":"hola","back":"hello","tags":[]}

let back: Card = serde_json::from_str(r#"{"front": "adiós", "back": "goodbye"}"#)?;
let many: Vec<Card> = serde_json::from_str("[]")?;
```

Notice that `from_str` is told what to produce by the type annotation, just like `parse` and `collect`. If the JSON does not fit the type, you get an error that says why: ``missing field `back` at line 1 column 23``.

Enums serialize too. By default `Rating::Good` becomes `"Good"`, and an enum variant with fields becomes an object keyed by the variant name. Attributes like `#[serde(rename_all = "lowercase")]` change the spelling without changing your Rust code.

`Serialize` and `Deserialize` are ordinary traits, so the derive only works if every field's type implements them too. `String`, numbers, `Vec`, `Option` and `HashMap` all do; `jiff::Timestamp` does when you enable its `serde` feature.

## SQLite with `rusqlite`

[`rusqlite`](https://docs.rs/rusqlite) wraps the SQLite C library. The `bundled` feature compiles SQLite into your program, so there is nothing to install:

```console
cargo add rusqlite --features bundled
```

### Statements and parameters

```rust,ignore
use rusqlite::{Connection, params};

let conn = Connection::open("recall.db")?;       // or Connection::open_in_memory()
conn.execute_batch(
    "CREATE TABLE IF NOT EXISTS cards (
        id    INTEGER PRIMARY KEY,
        front TEXT NOT NULL,
        back  TEXT NOT NULL,
        due   INTEGER              -- Unix seconds; NULL for a new card
    );",
)?;

conn.execute(
    "INSERT INTO cards (front, back) VALUES (?1, ?2)",
    params!["hola", "hello"],
)?;
let id = conn.last_insert_rowid();
```

`?1` and `?2` are **placeholders**. The values travel separately from the SQL text, so a card whose front contains a quote, or something nastier, can never be mistaken for SQL. Never build SQL by pasting values in with `format!`.

`execute` returns how many rows changed, which is a cheap way to notice that an `UPDATE` matched nothing.

### Queries

`query_row` reads one row and `query_map` reads many. Each takes a closure that turns a `Row` into your type; `row.get(i)` converts column `i` into whatever type is asked for:

```rust,ignore
use rusqlite::OptionalExtension;

let front: String = conn.query_row(
    "SELECT front FROM cards WHERE id = ?1",
    [id],
    |row| row.get(0),
)?;

// No row is normally an error. .optional() turns it into Ok(None).
let maybe: Option<String> = conn
    .query_row("SELECT front FROM cards WHERE id = ?1", [999], |row| row.get(0))
    .optional()?;

let mut stmt = conn.prepare("SELECT id, front FROM cards WHERE due IS NULL OR due <= ?1")?;
let due: Vec<(i64, String)> = stmt
    .query_map([now], |row| Ok((row.get(0)?, row.get(1)?)))?
    .collect::<Result<_, _>>()?;
```

That last line is worth a second look. `query_map` yields a `Result` per row, and `collect::<Result<Vec<_>, _>>()` gathers them into one `Result`: all the rows, or the first error. You saw the same trick with `parse_deck` in Chapter 6.

A column that can be `NULL` reads as an `Option`: `row.get::<_, Option<f64>>(5)?`.

### Transactions

A **transaction** groups statements so they happen completely or not at all. If the program crashes halfway, or you return early with `?`, SQLite rolls everything back:

```rust,ignore
let tx = conn.transaction()?;          // needs `mut conn`
tx.execute("UPDATE cards SET due = ?2 WHERE id = ?1", params![1, due])?;
tx.execute("UPDATE cards SET due = ?2 WHERE id = ?1", params![2, due])?;
tx.commit()?;                          // dropped without commit = rolled back
```

That "dropped without commit" is ownership at work: `Transaction` implements `Drop`, the trait whose method runs when a value goes out of scope, and its `drop` rolls back. You cannot forget to clean up.

## Migrations

Recall's database will change shape over time; it gets a new table in Chapter 12. A user who installed an older Recall still has the old shape on disk. **Migrations** handle this: a numbered list of steps, each taking the schema from one version to the next, and a note in the database of how many have run.

SQLite has a spare integer in every database file for exactly this, `PRAGMA user_version`. It starts at 0:

```rust,ignore
const MIGRATIONS: &[&str] = &[
    // 0 -> 1
    "CREATE TABLE cards (id INTEGER PRIMARY KEY, front TEXT NOT NULL, back TEXT NOT NULL);",
    // 1 -> 2
    "ALTER TABLE cards ADD COLUMN due INTEGER;",
];

fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let current: usize = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let tx = conn.transaction()?;
    for sql in &MIGRATIONS[current..] {
        tx.execute_batch(sql)?;
    }
    tx.pragma_update(None, "user_version", MIGRATIONS.len())?;
    tx.commit()
}
```

The rules that keep this safe: run migrations every time the database opens, never edit a migration that has shipped (add a new one instead), and refuse to open a database whose version is *higher* than you know about, because a newer Recall made it.

## One error type for the module

A store method can fail with a SQLite error, a JSON error, or a problem of its own like a missing card. An enum with `thiserror`'s `#[from]` covers all of them, and `?` converts automatically:

```rust,ignore
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("bad change record: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no card with id {0}")]
    NoSuchCard(i64),
}

pub type Result<T, E = StoreError> = std::result::Result<T, E>;
```

The `type` alias with a default (`E = StoreError`) means the module's functions can write `Result<Card>`, while `Result<T, OtherError>` still works when needed.

<div class="exercise">

**Exercise: ch10**

JSON with `serde_json`, then a small `Store`: run migrations, add and fetch cards, list a deck, and find the cards that are due.

```console
cargo test -p ch10
```

Every test uses `Connection::open_in_memory()`, so nothing touches your disk. The first build compiles SQLite itself and takes a little while.

</div>

<div class="recall-step">

**Recall: a database**

Add `store.rs` to `recall-core` with a `Store` that owns a `Connection`. Two tables:

```sql
CREATE TABLE decks (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
CREATE TABLE cards (
    id INTEGER PRIMARY KEY, deck_id INTEGER NOT NULL REFERENCES decks(id),
    front TEXT NOT NULL, back TEXT NOT NULL, tags TEXT NOT NULL DEFAULT '',
    stability REAL, difficulty REAL, last_review INTEGER, due INTEGER,
    reps INTEGER NOT NULL DEFAULT 0, lapses INTEGER NOT NULL DEFAULT 0,
    UNIQUE (deck_id, front, back)
);
```

The review state lives in nullable columns: all `NULL` means a new card. Tags are space-separated text, and times are Unix seconds, so the `due` column sorts correctly and an index on it makes "what is due?" fast.

The store needs:

- `open(path)` and `open_in_memory()`, both running migrations.
- `import(deck, &[Card]) -> usize`, which skips cards the deck already has (`INSERT OR IGNORE` and the `UNIQUE` constraint do the work), so importing a file twice is harmless.
- `cards(deck)`, `card(id)`, `decks()`, `search(query)`, `tag_counts()`.
- `due(deck, now, limit)`: overdue cards first, most overdue first, then new cards.
- `record_review(id, rating, state)`.

Cards come back as a `StoredCard { id, deck, card, state: Option<ReviewState> }`.

Then change the CLI to work on a database file (`recall.db`, or the path in `--db`) instead of a TSV file. `recall import deck.tsv` loads a deck, and `recall study` shows only due cards. The study loop gains a callback, called after each rating, that saves the review straight away, so quitting halfway loses nothing:

```rust,ignore
pub fn run(
    cards: &[StoredCard],
    input: &mut impl BufRead,
    out: &mut impl Write,
    mut on_rate: impl FnMut(&StoredCard, Rating) -> Result<()>,
) -> Result<SessionStats>
```

Chapter 11 replaces the hand-written argument parsing. For now, extend the slice pattern from Chapter 7.

</div>

## Recap

- `#[derive(Serialize, Deserialize)]` once, then any `serde` format reads and writes your types. Field attributes like `#[serde(default)]` adjust the mapping.
- `rusqlite`: `execute` for changes, `query_row` and `query_map` for reads, `?N` placeholders for values, `.optional()` for "maybe one row".
- Transactions make several statements atomic; dropping one without `commit` rolls it back.
- Migrations are numbered, append-only and recorded in `PRAGMA user_version`.
- One error enum per module, with `#[from]` so `?` converts, and a `Result` alias with a default error type.

Flashcards for this chapter: `cards/ch10.tsv`.
