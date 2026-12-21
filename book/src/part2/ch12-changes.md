# Changes with an author

<div class="goal">

**In this chapter**

- Represent every edit as a value: the command pattern, with Rust enums.
- Inverses, and why a change has to remember what it replaced.
- Change sets that apply completely or not at all, in memory and in SQLite.
- Undo and redo stacks.
- Recall records who changed what, shows a log, and can undo anything.

</div>

Right now a review, an import or an edit happens, and then it is gone: the database holds the result, not how it got there. That is fine until you press the wrong key, or until (in Part 4) an AI agent starts editing your decks and you want to see what it did, and take it back.

This chapter makes every change a value with an author. It is the last piece of Part 2, and the foundation for everything agents do in Parts 4 and 5.

## Changes as values

The **command pattern** represents each operation as data instead of performing it directly. In Rust that is an enum:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Card { front: String, back: String }

#[derive(Debug, Clone, PartialEq)]
enum Change {
    Add { id: u32, card: Card },
    Delete { id: u32, card: Card },
    Edit { id: u32, before: Card, after: Card },
}

impl Change {
    fn inverse(&self) -> Change {
        match self {
            Change::Add { id, card } => Change::Delete { id: *id, card: card.clone() },
            Change::Delete { id, card } => Change::Add { id: *id, card: card.clone() },
            Change::Edit { id, before, after } => Change::Edit {
                id: *id,
                before: after.clone(),
                after: before.clone(),
            },
        }
    }
}

fn main() {
    let edit = Change::Edit {
        id: 1,
        before: Card { front: "hola".into(), back: "hi".into() },
        after: Card { front: "hola".into(), back: "hello".into() },
    };
    println!("{:?}", edit.inverse());
    assert_eq!(edit.inverse().inverse(), edit);
}
```

Notice what each variant stores. `Delete` keeps the whole card, not just its id, and `Edit` keeps the card from before. A change that only says "delete card 1" cannot be undone, because the information is gone. **A change must carry enough to reverse itself.**

Once changes are values, they can be logged, shown to a person, sent over a network, checked before they are applied, and inverted. The rest of this chapter does all of those.

## Who made it

An author is either you or a named agent. It needs a text form, for the database and for display, and parsing that text back must give the same value. `Display` and `FromStr` are the pair of traits for that:

```rust
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq)]
enum Author {
    User,
    Agent(String),
}

impl fmt::Display for Author {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Author::User => f.write_str("user"),
            Author::Agent(name) => write!(f, "agent:{name}"),
        }
    }
}

impl FromStr for Author {
    type Err = String;

    fn from_str(s: &str) -> Result<Author, String> {
        match s.split_once(':') {
            None if s == "user" => Ok(Author::User),
            Some(("agent", name)) if !name.is_empty() => Ok(Author::Agent(name.to_string())),
            _ => Err(format!("unknown author `{s}`")),
        }
    }
}

fn main() {
    let a = Author::Agent("claude".into());
    let text = a.to_string();
    let back: Author = text.parse().unwrap();   // parse() calls FromStr
    assert_eq!(a, back);
    println!("{text}, {:?}", "agent:".parse::<Author>());
}
```

`str::parse` works for any type that implements `FromStr`, which is why you could write `"42".parse::<u32>()` back in Chapter 6. Matching on `split_once` with **guards** handles every shape of input in four lines. A round-trip test (`to_string` then `parse` gives back the original) is the standard check for a pair like this.

## Change sets

One action can make many changes: an import adds dozens of cards. Undo should treat them as one. A **change set** groups changes with an author and a message:

```rust,ignore
pub struct ChangeSet {
    pub author: Author,
    pub message: String,
    pub changes: Vec<Change>,
}
```

Two properties matter.

**Inverting a set reverses the order.** If a set adds card 3 and then edits it, undoing it must undo the edit first, then the add. Undoing in the original order would try to edit a card that no longer exists:

```rust,ignore
impl ChangeSet {
    pub fn inverse(&self) -> ChangeSet {
        ChangeSet {
            author: self.author.clone(),
            message: format!("undo: {}", self.message),
            changes: self.changes.iter().rev().map(Change::inverse).collect(),
        }
    }
}
```

`.map(Change::inverse)` passes a method as if it were a closure: `Change::inverse` is a function taking `&Change`, which is exactly what `iter()` yields.

**A set applies completely or not at all.** Applying a change can fail: adding an id that already exists, or editing a card whose current text is not what the change expected (a **conflict**, more on those in Part 4). If the third change of five fails, the first two must be taken back. In memory you do that yourself, by applying the inverses of what already succeeded, in reverse. In SQLite a transaction does it for you.

## Undo and redo

Undo and redo are two stacks of change sets:

```text
commit A, commit B, commit C     done: [A, B, C]   undone: []
undo                             done: [A, B]      undone: [C]    (C's inverse applied)
undo                             done: [A]         undone: [C, B]
redo                             done: [A, B]      undone: [C]    (B applied again)
commit D                         done: [A, B, D]   undone: []     <- redo is gone
```

That last line is the only subtle rule. C was made on top of B; once D exists, the world C was made in is gone, and replaying C might conflict or make no sense. So a new commit clears the redo stack, as every editor you have used does.

A `Vec` is a perfectly good stack: `push` to add, `pop` to take the latest, which returns an `Option` so the empty case is handled by the types.

## Change sets in the database

Recall's store logs every write as one row in a new table. That calls for a second migration, and this is where Chapter 10's migration list pays off: existing databases get the table the next time they are opened.

```rust,ignore
const MIGRATIONS: &[&str] = &[
    "CREATE TABLE decks (...); CREATE TABLE cards (...);",
    // 2: the change log
    "CREATE TABLE change_sets (
        id      INTEGER PRIMARY KEY,
        at      INTEGER NOT NULL,
        author  TEXT NOT NULL,
        message TEXT NOT NULL,
        changes TEXT NOT NULL,          -- JSON: Vec<Change>
        undone  INTEGER NOT NULL DEFAULT 0
    );",
];
```

The changes go in as JSON. They are only ever read and written as a whole, and `serde` already knows how to turn a `Vec<Change>` into text. In the database the `Change` enum holds whole stored cards, including review state, so undoing a review or a deletion restores everything.

Every write method goes through one private helper. It opens a transaction, runs a closure that makes the changes and reports them, logs them as a set, and commits:

```rust,ignore
fn write(
    &mut self,
    author: &Author,
    at: Timestamp,
    message: &str,
    f: impl FnOnce(&Transaction) -> Result<Vec<Change>>,
) -> Result<Option<i64>> {
    let tx = self.conn.transaction()?;
    let changes = f(&tx)?;                 // an error here drops tx: rolled back
    if changes.is_empty() {
        return Ok(None);
    }
    tx.execute(
        "INSERT INTO change_sets (at, author, message, changes) VALUES (?1, ?2, ?3, ?4)",
        params![at.as_second(), author.to_string(), message, serde_json::to_string(&changes)?],
    )?;
    let id = tx.last_insert_rowid();
    tx.commit()?;
    Ok(Some(id))
}
```

The closure is `FnOnce` because it runs exactly once, which lets it move values it captured. Each public method is now short and cannot forget to log:

```rust,ignore
pub fn delete_card(&mut self, id: CardId, author: &Author, at: Timestamp) -> Result<()> {
    self.write(author, at, &format!("delete #{id}"), |tx| {
        let card = get_card(tx, id)?;                    // remember it first
        tx.execute("DELETE FROM cards WHERE id = ?1", [id])?;
        Ok(vec![Change::Delete(card)])
    })?;
    Ok(())
}
```

Undo finds the newest set that is not undone, reverts its changes in reverse order in one transaction, and marks it undone. The undone rows stay in the log, so `recall log` shows the full story, including what was taken back.

<div class="exercise">

**Exercise: ch12**

All in memory: `Display` and `FromStr` for `Author`, `Change::inverse`, `Collection::apply` with its three kinds of failure, atomic `ChangeSet::apply`, and a `History` with `commit`, `undo` and `redo`.

```console
cargo test -p ch12
```

`Collection::apply` is the heart of it. Check the current state against what the change expects *before* modifying anything, so a failed change leaves the collection untouched.

</div>

<div class="recall-step">

**Recall: a change log and undo**

In `recall-core`, add `change.rs` with `Author`, `Change`, `StoredCard` and `ChangeSet`, deriving `Serialize` and `Deserialize` on `Change` (and on the types inside it). Then, in the store:

- Add the second migration.
- Give every write method an `author` and a time, and route it through `write`. A review is a change too: `Change::Review { id, rating, before, after }`, where `before` is the previous `Option<ReviewState>`.
- Add `history(limit)` and `undo()`.

In the CLI, add two commands:

```console
cargo run -p recall-cli -- log
cargo run -p recall-cli -- undo
```

and make the TUI's `u` key call `store.undo()`. The `App` already steps back a card; now the database steps back too, and the card's review state is exactly what it was.

```text
#5 2026-12-21T18:09:23Z by user: review #10
    review #10: Good
#4 2026-12-21T18:09:22Z by user: review #2  (undone)
    review #2: Again
#2 2026-12-21T18:09:22Z by user: import into ch06
    add #10 to ch06: Panic vs Result
    ...and 8 more
```

Everything is `by user` for now. In Part 4 an agent will connect over HTTP with its own token, and its edits will arrive as change sets with `Author::Agent`, waiting for you to accept them.

That is the end of Part 2. Recall schedules with FSRS, remembers your progress in SQLite, has a command line with help and a full-screen study screen, and can undo any change.

</div>

## Recap

- The command pattern: each change is an enum value that carries enough to reverse itself.
- `Display` plus `FromStr` gives a type a text form that round-trips through `to_string` and `parse`.
- Change sets group changes under one author and message; inverting a set reverses the order.
- A set applies completely or not at all: roll back by hand in memory, with a transaction in SQLite.
- Undo and redo are two `Vec` stacks; a new commit clears redo.
- Recall stores each set as a row with its changes as JSON, written through one helper that takes an `FnOnce` closure.

Flashcards for this chapter: `cards/ch12.tsv`.

## What's next

Part 3 goes under the hood: lifetimes and smart pointers, threads and channels, child processes and byte streams, async Rust, and a look at performance and `unsafe`. Recall gains background work and the stdio plumbing that its MCP server and agent will need in Part 5.
