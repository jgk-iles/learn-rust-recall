# Structs, enums and match

<div class="goal">

**In this chapter**

- Group data with structs and give them behaviour with `impl`.
- Model choices with enums, including enums that carry data.
- `Option` instead of null, and `match` to handle every case.
- Recall gets a `Card` type and a `Rating` enum.

</div>

## Structs

A **struct** names a group of fields:

```rust
#[derive(Debug)]
struct Card {
    front: String,
    back: String,
}

fn main() {
    let card = Card {
        front: String::from("hola"),
        back: String::from("hello"),
    };
    println!("{} -> {}", card.front, card.back);
    println!("{card:?}");
}
```

`#[derive(Debug)]` asks the compiler to write the code that prints a struct for debugging, used by `{:?}` (or `{:#?}` for pretty output). Derives are how Rust gives types common abilities without boilerplate. You will often see `Debug, Clone, PartialEq` together: printable, cloneable, comparable with `==`.

The struct owns its fields. When `card` is dropped, both strings are dropped with it.

### Methods

Behaviour goes in an `impl` block:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Card {
    front: String,
    back: String,
}

impl Card {
    // An associated function: no `self`, called as Card::new(...)
    fn new(front: &str, back: &str) -> Card {
        Card { front: front.to_string(), back: back.to_string() }
    }

    // A method that borrows the card
    fn reversed(&self) -> Card {
        Card { front: self.back.clone(), back: self.front.clone() }
    }

    // A method that changes the card
    fn add_hint(&mut self, hint: &str) {
        self.back.push_str(&format!(" ({hint})"));
    }
}

fn main() {
    let mut card = Card::new("hola", "hello");
    card.add_hint("informal");
    println!("{:?}", card.reversed());
}
```

The first parameter decides how a method treats the value, and it follows Chapter 3 exactly:

| Receiver | Meaning | Call site |
| --- | --- | --- |
| `&self` | borrow to read | `card.reversed()` |
| `&mut self` | borrow to change | `card.add_hint(..)` (card must be `mut`) |
| `self` | take ownership, consuming it | `card.into_parts()` |

`Self` (capital S) inside an `impl` is shorthand for the type itself, so `fn new(..) -> Self` is common.

## Enums

An **enum** is a type that is exactly one of several variants. A rating is the perfect example:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Rating {
    Again,
    Hard,
    Good,
    Easy,
}

fn main() {
    let r = Rating::Good;
    println!("{r:?}");
}
```

Compare this to the integer ratings from Chapter 2: now a rating of 9 cannot exist. Making invalid states impossible to represent is one of the main habits of Rust code.

Variants can carry data, and different variants can carry different data:

```rust
#[derive(Debug)]
enum CardState {
    New,
    Learning { step: u8 },
    Review { interval_days: u32 },
}

fn main() {
    let states = [CardState::New, CardState::Learning { step: 1 }, CardState::Review { interval_days: 12 }];
    println!("{states:?}");
}
```

A `Review` card always has an interval and a `New` card never does. There is no field that is "only meaningful when state is Review".

## `match`

`match` compares a value against patterns and runs the first arm that fits:

```rust
# #[derive(Debug)]
# enum CardState { New, Learning { step: u8 }, Review { interval_days: u32 } }
fn describe(state: &CardState) -> String {
    match state {
        CardState::New => String::from("new"),
        CardState::Learning { step } => format!("learning (step {step})"),
        CardState::Review { interval_days: 1 } => String::from("review in 1 day"),
        CardState::Review { interval_days } => format!("review in {interval_days} days"),
    }
}

fn main() {
    println!("{}", describe(&CardState::Review { interval_days: 1 }));
    println!("{}", describe(&CardState::Learning { step: 2 }));
}
```

Patterns can pull data out of variants (`{ step }`) and match specific values (`interval_days: 1`). Order matters: the specific arm comes before the general one.

Most importantly, `match` is **exhaustive**. Delete the `New` arm and the program does not compile. When you add a variant to an enum later, the compiler lists every `match` you need to update. That turns a whole class of "forgot to handle the new case" bugs into compile errors.

`_` matches anything, for when you really do want a catch-all:

```rust
# #[derive(Debug)] enum Rating { Again, Hard, Good, Easy }
fn from_key(key: char) -> Option<Rating> {
    match key {
        '1' => Some(Rating::Again),
        '2' => Some(Rating::Hard),
        '3' => Some(Rating::Good),
        '4' => Some(Rating::Easy),
        _ => None,
    }
}
# fn main() { println!("{:?}", from_key('3')); }
```

## `Option`: no null

Rust has no null. A value that might be missing has the type `Option<T>`, a standard enum:

```rust
enum Option<T> {
    Some(T),
    None,
}
# fn main() {}
```

`from_key` above returns `Option<Rating>` because not every key is a rating. To use the rating you must deal with the `None` case; the compiler will not let you forget. Common ways:

```rust
# #[derive(Debug)] enum Rating { Again, Good }
# fn from_key(k: char) -> Option<Rating> { if k == '3' { Some(Rating::Good) } else { None } }
fn main() {
    // match: handle both
    match from_key('3') {
        Some(r) => println!("rated {r:?}"),
        None => println!("not a rating key"),
    }

    // if let: only care about one case
    if let Some(r) = from_key('3') {
        println!("rated {r:?}");
    }

    // a default
    let shown = from_key('x').map(|r| format!("{r:?}")).unwrap_or(String::from("?"));
    println!("{shown}");
}
```

`.map(|r| ...)` transforms the value inside a `Some` and leaves `None` alone. The `|r| ...` syntax is a closure, a small inline function; Chapter 5 uses them heavily.

For yes/no checks against a pattern there is `matches!`:

```rust
# #[derive(Clone, Copy)] enum Rating { Again, Hard, Good, Easy }
fn is_pass(r: Rating) -> bool {
    !matches!(r, Rating::Again)
}
# fn main() { assert!(is_pass(Rating::Good)); }
```

<div class="exercise">

**Exercise: ch04**

Build `Card::new` and `Card::reversed`, `Rating::from_key` and `Rating::is_pass`, and `CardState::describe`.

```console
cargo test -p ch04
```

</div>

<div class="recall-step">

**Recall: Card and Rating**

Replace Recall's loose strings and numbers with types. Add the `Card` struct (with `new`) and the `Rating` enum (with `from_key` and `is_pass`) to `main.rs`, then:

```rust
# #[derive(Debug, Clone, Copy, PartialEq)] enum Rating { Again, Hard, Good, Easy }
# impl Rating {
#     fn from_key(key: char) -> Option<Rating> { match key { '1' => Some(Rating::Again), '2' => Some(Rating::Hard), '3' => Some(Rating::Good), '4' => Some(Rating::Easy), _ => None } }
#     fn is_pass(self) -> bool { !matches!(self, Rating::Again) }
# }
# struct Card { front: String, back: String }
# impl Card { fn new(f: &str, b: &str) -> Card { Card { front: f.into(), back: b.into() } } }
fn main() {
    let card = Card::new("enum", "a type that is one of several variants");
    let keys = ['3', '1', 'x', '4'];

    println!("{} -> {}", card.front, card.back);
    for key in keys {
        match Rating::from_key(key) {
            Some(r) if r.is_pass() => println!("{key}: {r:?}, passed"),
            Some(r) => println!("{key}: {r:?}, see it again soon"),
            None => println!("{key}: not a rating"),
        }
    }
}
```

That `Some(r) if r.is_pass()` is a **match guard**, an extra condition on an arm.

</div>

## Recap

- Structs group named fields; `impl` adds associated functions and methods.
- `&self`, `&mut self` and `self` decide whether a method reads, changes or consumes.
- Enums model "one of these", and variants can carry data.
- `match` is exhaustive, so adding a variant shows you every place to update.
- `Option<T>` replaces null; handle it with `match`, `if let`, `map` and `unwrap_or`.

Flashcards for this chapter: `cards/ch04.tsv`.
