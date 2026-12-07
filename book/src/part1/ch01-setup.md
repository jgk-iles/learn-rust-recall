# Setup and hello, Recall

<div class="goal">

**In this chapter**

- Install Rust and the tools around it on Linux.
- Create, build and run a program with Cargo.
- Write your first functions and see your first tests pass.
- Recall prints its first card.

</div>

## Installing Rust

Rust is installed and updated with **rustup**, which manages compiler versions for you. On CachyOS (or any Arch-based system) it is in the main repositories:

```console
sudo pacman -S rustup
rustup default stable
```

On other systems, follow the one-line installer at [rustup.rs](https://rustup.rs). Either way, check it worked:

```console
rustc --version
cargo --version
```

You now have three main tools:

- `rustc`, the compiler. You will rarely call it directly.
- `cargo`, the build tool and package manager. You will call it constantly.
- `rustup`, which installs and updates the other two.

Add the components you will want every day:

```console
rustup component add rust-analyzer clippy rustfmt
```

**rust-analyzer** gives your editor type hints, completion and inline errors. VS Code, Zed, Helix and Neovim all support it; install your editor's Rust or rust-analyzer extension and it will find the binary. **clippy** is a linter that suggests more idiomatic code, and **rustfmt** formats your code so you never argue about style.

## Your first program

Make a scratch project anywhere:

```console
cargo new hello
cd hello
cargo run
```

Cargo created two files. `Cargo.toml` describes the package (its name, version, dependencies). `src/main.rs` is the code:

```rust
fn main() {
    println!("Hello, world!");
}
```

A few things are already worth noticing:

- `fn` declares a function. `main` is where every program starts.
- The body sits in `{ }`, and statements end with `;`.
- `println!` has an exclamation mark because it is a **macro**, not a function. Macros generate code at compile time; `println!` uses that to check your format string against its arguments before the program ever runs.

Press ▶ on the block above to run it in your browser. Then try this one, which prints a value with `{}`:

```rust
fn main() {
    let cards = 12;
    println!("You have {} cards due", cards);
    println!("Or inline: {cards} cards due");
}
```

## What Cargo just did

`cargo run` is really two steps: `cargo build` compiles your code into `target/debug/hello`, then runs it. Three other commands you will use a lot:

| Command | What it does |
| --- | --- |
| `cargo check` | Type-checks without producing a binary. Much faster than `build`; use it while you work. |
| `cargo test` | Builds and runs the tests. |
| `cargo clippy` | Runs the linter. |
| `cargo fmt` | Formats every file in the project. |

`cargo build --release` produces an optimised binary in `target/release/`. Debug builds compile fast and run slower; release builds are the opposite.

## Functions that return values

Here is a function that takes two numbers and returns their product:

```rust
fn deck_size(rows: u32, per_row: u32) -> u32 {
    rows * per_row
}

fn main() {
    println!("{}", deck_size(3, 4));
}
```

- Every parameter has a type. `u32` is an unsigned 32-bit integer.
- `-> u32` declares the return type.
- The last expression in a function, written **without** a semicolon, is its return value. `rows * per_row;` with a semicolon would be a statement that returns nothing, and the compiler would complain that you promised a `u32`.

That last rule surprises everyone once. Try adding the semicolon and press ▶ to read the error; Rust's errors usually tell you exactly what to do.

Text works much the same. `format!` is like `println!` but hands you the result as a `String` instead of printing it:

```rust
fn card_line(front: &str, back: &str) -> String {
    format!("{front} -> {back}")
}

fn main() {
    let line = card_line("hola", "hello");
    println!("{line}");
}
```

You will see two text types, `&str` and `String`. For now: `&str` is text you are looking at, `String` is text you own. Chapter 3 is all about that difference.

## Tests

Rust has testing built in. A test is a function marked `#[test]` that panics when something is wrong, usually through `assert_eq!`:

```rust
fn deck_size(rows: u32, per_row: u32) -> u32 {
    rows * per_row
}

#[test]
fn counts_cards() {
    assert_eq!(deck_size(3, 4), 12);
}
# fn main() {}
```

`cargo test` finds and runs every `#[test]` function. In real code tests usually sit at the bottom of a file inside a `#[cfg(test)] mod tests { ... }` block, which only compiles when testing. You will see that shape in every exercise.

<div class="exercise">

**Exercise: ch01**

Open `exercises/ch01/src/lib.rs`. Three functions are stubbed with `todo!()`, a macro that compiles anywhere and panics when reached. Replace each one with a real body.

```console
cargo test -p ch01
```

At first all three tests fail with `not yet implemented`. You are done when you see `test result: ok. 3 passed`.

</div>

<div class="recall-step">

**Recall: first card**

Create the project that will grow into Recall over the whole book:

```console
cargo new recall
cd recall
```

Make `main` print one card, using a `card_line` function like the one above:

```rust
fn card_line(front: &str, back: &str) -> String {
    format!("{front} -> {back}")
}

fn main() {
    println!("Recall");
    println!("{}", card_line("ownership", "every value has exactly one owner"));
}
```

`cargo run` it. That is Recall, version 0.0.1.

</div>

## Recap

- rustup installs Rust; Cargo builds, runs, tests, formats and lints it.
- Functions declare parameter and return types; the last expression without `;` is the return value.
- Macros end in `!`. `println!` prints, `format!` builds a `String`, `assert_eq!` checks a test, `todo!` marks unfinished code.
- `cargo check` early and often.

Flashcards for this chapter: `cards/ch01.tsv`.
