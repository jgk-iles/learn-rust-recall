# Modules, crates and tests

<div class="goal">

**In this chapter**

- Organise code into modules and files, with `mod`, `pub` and `use`.
- Privacy as a design tool, not just a restriction.
- Library crates, binary crates, and a Cargo workspace that holds both.
- Unit tests, integration tests and doc tests.
- Recall becomes `recall-core` plus `recall-cli`, with a real study session.

</div>

Recall's `main.rs` now holds cards, ratings, a deck, a parser and a summary. It is time to give it structure, the same structure Nexti uses: a **core** library with all the logic, and thin front ends on top. Every later part of this book (the TUI, the HTTP API, the MCP server) is another front end over the same core.

## Modules

A **module** is a named namespace for items: functions, structs, enums, other modules. You can declare one inline:

```rust
mod card {
    #[derive(Debug)]
    pub struct Card {
        pub front: String,
        pub back: String,
    }

    pub fn new(front: &str, back: &str) -> Card {
        Card { front: front.into(), back: back.into() }
    }
}

fn main() {
    let c = card::new("mod", "a namespace");
    println!("{c:?}");
}
```

Everything in a module is **private** by default: visible inside that module (and its children), invisible outside. `pub` makes an item visible to the parent. On a struct, each field needs its own `pub`.

### Modules in files

Inline modules are rare in real code. Instead, `mod card;` (with a semicolon) tells the compiler "the contents of this module are in `card.rs`":

```text
src/
  lib.rs      mod card; mod deck; mod parse;
  card.rs     pub struct Card ...
  deck.rs     pub struct Deck ...
  parse.rs    pub fn parse_deck ...
```

A module can have children of its own: `mod stats;` inside `deck.rs` would look for `deck/stats.rs`.

### Paths and `use`

Items are named by **paths**:

- `crate::card::Card` starts from the root of the current crate.
- `super::Card` starts from the parent module.
- `self::helper` starts from the current module.

`use` brings a path into scope so you can write the short name:

```rust,ignore
// in deck.rs
use crate::card::Card;

pub struct Deck {
    cards: Vec<Card>,
}
```

### Re-exports

`pub use` re-exports an item from somewhere else, so users can reach it by a shorter path. A library's `lib.rs` often does this to present a tidy front door, whatever the internal layout:

```rust,ignore
// lib.rs
pub mod card;
pub mod deck;

pub use card::Card;   // users can write recall_core::Card
pub use deck::Deck;
```

## Privacy as design

Look at this `Deck`:

```rust,ignore
pub struct Deck {
    pub name: String,
    cards: Vec<Card>,   // private
}

impl Deck {
    pub fn add(&mut self, card: Card) { self.cards.push(card); }
    pub fn cards(&self) -> &[Card] { &self.cards }
}
```

Code outside the module can read the cards through `cards()` and add through `add()`, but cannot reach in and reorder, remove or replace them. If Recall later needs to record every change (it will, in Chapter 12), there is exactly one place to do it. Private fields keep your options open.

## Crates and packages

A **crate** is one unit of compilation: either a **library** (`src/lib.rs`, code for others to use) or a **binary** (`src/main.rs`, a program you run). A **package** is a `Cargo.toml` with one or more crates.

A **workspace** is a set of packages that share one `Cargo.lock` and one `target/` directory. Recall becomes one:

```text
recall/
  Cargo.toml          [workspace] members = ["recall-core", "recall-cli"]
  recall-core/        library: Card, Rating, Deck, parsing, stats
    Cargo.toml
    src/lib.rs
  recall-cli/         binary: the `recall` command
    Cargo.toml        [dependencies] recall-core = { path = "../recall-core" }
    src/main.rs
```

The workspace `Cargo.toml` is just:

```toml
[workspace]
resolver = "3"
members = ["recall-core", "recall-cli"]
```

and `recall-cli` depends on the core by path. Inside the CLI the library is named with underscores: `use recall_core::Deck;`.

Run a specific package with `-p`:

```console
cargo run -p recall-cli -- list deck.tsv
cargo test -p recall-core
```

Everything after `--` is passed to your program rather than to Cargo.

## Three kinds of tests

**Unit tests** live next to the code in a `#[cfg(test)] mod tests` module. Because it is a child module, it can see private items via `use super::*;`, so you can test helpers directly.

**Integration tests** live in a `tests/` directory beside `src/`. Each file there is compiled as a separate crate that uses your library from the outside, exactly like a user would, so it can only touch the public API. They are the best check that your `pub` choices make sense.

**Doc tests** are code blocks in `///` documentation comments. `cargo test` compiles and runs them, so your examples can never go stale:

```rust,ignore
/// Parse a TSV deck.
///
/// ```
/// let cards = recall_core::parse_deck("hola\thello").unwrap();
/// assert_eq!(cards[0].back, "hello");
/// ```
pub fn parse_deck(text: &str) -> Result<Vec<Card>, DeckError> { /* ... */ }
```

`cargo doc --open` builds HTML documentation for your crate and every dependency. It is worth running once just to see your own types documented.

<div class="exercise">

**Exercise: ch07**

This one is different: there are no `todo!()`s. `exercises/ch07/src/lib.rs` contains working code, all in one file. `tests/api.rs` expects it split into `card`, `deck` and `parse` modules, with `Card` and `Deck` re-exported at the root and the `is_skippable` helper kept private.

```console
cargo test -p ch07
```

At first it will not even compile: the integration test imports paths that do not exist. Create the files, move the code, add `mod`, `use` and `pub use` lines, and follow the compiler until it is green. Then move each module's unit tests into its own file.

</div>

<div class="recall-step">

**Recall: core and CLI**

Restructure your Recall into a workspace with `recall-core` and `recall-cli`, as above. The core gets one module per concept:

```text
recall-core/src/
  lib.rs     modules + re-exports
  card.rs    Card, Rating
  deck.rs    Deck with search and tag_counts
  parse.rs   LineError, DeckError, parse_line, parse_deck
  stats.rs   SessionStats
```

The CLI gets subcommands, parsed by hand with a slice pattern for now (Chapter 11 brings in `clap`):

```rust,ignore
fn run(args: &[String]) -> Result<(), String> {
    let (command, path) = match args {
        [command, path, ..] => (command.as_str(), Path::new(path)),
        _ => return Err(USAGE.to_string()),
    };
    let deck = load(path)?;
    match command {
        "list" => { /* print every card */ }
        "search" => { /* deck.search(query) */ }
        "tags" => { /* deck.tag_counts() */ }
        "study" => { /* the study loop */ }
        other => return Err(format!("unknown command `{other}`")),
    }
    Ok(())
}
```

And the first real study session. Read a line from stdin to reveal the answer, then read a rating:

```rust,ignore
use std::io::{self, BufRead, Write};

let stdin = io::stdin();
let mut input = stdin.lock();
let mut line = String::new();

for card in deck.cards() {
    println!("\n{}", card.front);
    print!("  (Enter to reveal) ");
    io::stdout().flush()?;           // print! does not flush on its own
    line.clear();
    input.read_line(&mut line)?;
    println!("  {}", card.back);
    // ...then loop until Rating::from_key gives Some(rating), and record it
}
```

The reference version in `recall/` writes the loop against any reader and writer so a unit test can feed it a scripted session. Compare it with yours, then study this chapter's cards with your own tool:

```console
cargo run -p recall-cli -- study cards/ch07.tsv
```

(The reference in `recall/` has since moved on to the end of Part 2 and keeps cards in a database. To study with it, run `cargo run -p recall-cli -- import cards/ch07.tsv` once, then `cargo run -p recall-cli -- study ch07`.)

That is the end of Part 1. You have a working, tested Rust program with a library, a binary, a file format and an interactive loop.

</div>

## Recap

- `mod` declares modules (inline or in files); items are private until marked `pub`.
- Paths start at `crate::`, `super::` or `self::`; `use` shortens them; `pub use` re-exports.
- Private fields protect invariants and keep one place to change behaviour.
- A workspace holds several packages: here a core library and a CLI binary.
- Unit tests see private items, integration tests see only the public API, doc tests keep examples honest.

Flashcards for this chapter: `cards/ch07.tsv`.

## What's next

Part 2 turns Recall into an app you would actually use: a scheduler behind a trait (first a simple Leitner system, then real FSRS), due dates, a SQLite database, a keyboard-driven terminal UI, and a change log with undo.
