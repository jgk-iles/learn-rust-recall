# Errors

<div class="goal">

**In this chapter**

- The two kinds of failure: panics and `Result`.
- Handling `Result` with `match`, and passing it up with `?`.
- Your own error types, with and without the `thiserror` crate.
- Your first dependency from crates.io.
- Recall loads a deck from a file and explains exactly what is wrong with a bad one.

</div>

## Panics are for bugs

A **panic** stops the program (strictly, the current thread) with a message. You have already met a few: `todo!()`, indexing past the end of a `Vec`, `.unwrap()` on `None`, integer overflow in debug builds.

```rust,should_panic
fn main() {
    let ratings = vec![3, 1];
    println!("{}", ratings[5]); // panics: index out of bounds
}
```

Panics are for situations that should be impossible if the code is correct. They are not for things that can reasonably go wrong at runtime, like a missing file or a typo in a deck. Those are **expected errors**, and Rust represents them as values.

## `Result`

`Result<T, E>` is an enum, just like `Option`:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
# fn main() {}
```

A function that can fail returns `Result`, and the caller has to look inside to get the value. Parsing text into a number is a good example:

```rust
fn main() {
    let inputs = ["42", "forty-two"];
    for input in inputs {
        match input.parse::<u32>() {
            Ok(n) => println!("{input} -> {n}"),
            Err(e) => println!("{input} -> error: {e}"),
        }
    }
}
```

The error is a value you can print, inspect, wrap or pass on. Nothing is thrown, and nothing is hidden: the signature tells you a function can fail.

`Result` has the same helpers as `Option`: `map`, `unwrap_or`, `is_ok`, and `ok()` to turn it into an `Option`. `.expect("why this cannot fail")` is `unwrap` with a message, for cases where an error really would be a bug.

## The `?` operator

Matching on every `Result` gets long. Inside a function that itself returns `Result`, `?` means "if this is an error, return it now; otherwise give me the value":

```rust
use std::num::ParseIntError;

fn total_reviews(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let a: u32 = a.parse()?;
    let b: u32 = b.parse()?;
    Ok(a + b)
}

fn main() {
    println!("{:?}", total_reviews("3", "4"));
    println!("{:?}", total_reviews("3", "four"));
}
```

`?` also works on `Option` inside functions that return `Option`. It is the single most common character in real Rust code.

`.ok_or(err)` turns an `Option` into a `Result`, which combines nicely with `?`:

```rust
fn back_of(line: &str) -> Result<&str, String> {
    let (_, back) = line.split_once('\t').ok_or(String::from("no tab"))?;
    Ok(back)
}
# fn main() { println!("{:?} {:?}", back_of("a\tb"), back_of("ab")); }
```

## Your own error types

When a function can fail in several distinct ways, describe them with an enum. Here is a deck line parser:

```rust
use std::fmt;

#[derive(Debug, PartialEq)]
enum LineError {
    MissingBack,
    EmptyFront,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LineError::MissingBack => write!(f, "missing a tab between front and back"),
            LineError::EmptyFront => write!(f, "the front is empty"),
        }
    }
}

impl std::error::Error for LineError {}

fn parse_line(line: &str) -> Result<(String, String), LineError> {
    let (front, back) = line.split_once('\t').ok_or(LineError::MissingBack)?;
    if front.trim().is_empty() {
        return Err(LineError::EmptyFront);
    }
    Ok((front.trim().to_string(), back.trim().to_string()))
}

fn main() {
    for line in ["hola\thello", "oops", "\tbare"] {
        match parse_line(line) {
            Ok((f, b)) => println!("{f} -> {b}"),
            Err(e) => println!("error: {e}"),
        }
    }
}
```

`Display` is how a type prints with `{}`; `Error` marks it as an error type so it works with the rest of the ecosystem. (Those `impl X for Y` blocks are trait implementations. Chapter 8 explains traits; for now, read them as "LineError can be displayed".)

### Less typing with `thiserror`

Writing `Display` by hand for every error gets repetitive, so almost everyone uses the [`thiserror`](https://docs.rs/thiserror) crate to generate it. Add it to a project with:

```console
cargo add thiserror
```

That adds a line to `Cargo.toml`, and Cargo downloads and builds it on the next build. The same error then becomes:

```rust,ignore
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
enum LineError {
    #[error("missing a tab between front and back")]
    MissingBack,
    #[error("the front is empty")]
    EmptyFront,
}
```

Errors can wrap other errors. A deck error says which line went wrong and why:

```rust,ignore
#[derive(Debug, Error, PartialEq)]
#[error("line {line}: {source}")]
struct DeckError {
    line: usize,
    source: LineError,
}
```

`.map_err(|source| DeckError { line, source })` converts one error into the other on the way up.

### When there are many error types

Reading a deck file can fail with an I/O error **or** a parse error. One option is a boxed trait object, `Box<dyn std::error::Error>`, which can hold any error type. `?` converts into it automatically:

```rust,ignore
fn load_deck(path: &Path) -> Result<Vec<Card>, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?; // io::Error
    Ok(parse_deck(&text)?)                    // DeckError
}
```

Applications often use the [`anyhow`](https://docs.rs/anyhow) crate, whose `anyhow::Result<T>` is the same idea with nicer messages and context. A rule of thumb: libraries define precise error enums (with `thiserror`) so callers can react to each case; applications collect them with `anyhow` or `Box<dyn Error>` and print them.

## Errors at the top

`main` can return a `Result` too. If it returns `Err`, the program prints the error's debug form and exits with a failure code:

```rust,no_run
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string("deck.tsv")?;
    println!("{} lines", text.lines().count());
    Ok(())
}
```

<div class="exercise">

**Exercise: ch06**

Parse the TSV deck format (`front<TAB>back<TAB>optional tags`), with `LineError` for single lines, `DeckError` that names the line number, and `load_deck` that reads a file.

```console
cargo test -p ch06
```

</div>

<div class="recall-step">

**Recall: load a deck from a file**

Recall finally reads real data. Run `cargo add thiserror` in your Recall project, add `parse_line` and `parse_deck`, and read the file named on the command line:

```rust,ignore
fn main() {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: recall <deck.tsv>");
            std::process::exit(2);
        }
    };

    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("recall: {path}: {e}");
            std::process::exit(1);
        }
    };

    match parse_deck(&text) {
        Ok(cards) => {
            for card in &cards {
                println!("{} -> {}", card.front, card.back);
            }
            println!("{} cards", cards.len());
        }
        Err(e) => eprintln!("recall: {path}: {e}"),
    }
}
```

`std::env::args()` iterates over the command-line arguments; the first is the program's own name, so `nth(1)` is the first real one. `eprintln!` prints to stderr. Try it on `cards/ch05.tsv` from this repository:

```console
cargo run -- ../learn-rust-recall/cards/ch05.tsv
```

Then break the file on purpose (delete a tab) and check the error names the right line.

</div>

## Recap

- Panic for bugs; return `Result` for things that can go wrong.
- `?` returns early with the error; `ok_or` and `map_err` adapt errors to fit.
- Define error enums for libraries, usually with `thiserror`; collect them with `Box<dyn Error>` or `anyhow` in applications.
- `cargo add` adds a dependency from crates.io.
- `main` can return `Result`.

Flashcards for this chapter: `cards/ch06.tsv`.
