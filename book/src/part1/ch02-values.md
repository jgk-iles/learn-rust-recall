# Values, types and functions

<div class="goal">

**In this chapter**

- Variables, mutability and shadowing.
- Rust's basic types: integers, floats, booleans, characters, tuples, arrays.
- `if`, `loop`, `while` and `for`, and why `if` returns a value.
- Recall prints a session summary.

</div>

## Variables are immutable by default

```rust
fn main() {
    let due = 12;
    println!("{due} cards due");
}
```

`let` binds a name to a value. Try to change it and the compiler stops you:

```rust,compile_fail
fn main() {
    let due = 12;
    due = 11; // ✗ cannot assign twice to immutable variable
    println!("{due}");
}
```

This is deliberate. Most values never change once made, and when everything is immutable by default the few things that do change stand out. Ask for mutability with `mut`:

```rust
fn main() {
    let mut due = 12;
    due -= 1;
    println!("{due} cards due");
}
```

### Shadowing

You can also declare a new variable with the same name. The new one **shadows** the old:

```rust
fn main() {
    let input = "42";
    let input: u32 = input.parse().unwrap();
    println!("{}", input + 1);
}
```

This is not mutation: the second `input` is a brand new variable that happens to reuse the name, and it can even have a different type. It is handy when you transform a value step by step and the old form is no longer useful. (`.unwrap()` means "I am sure this worked, crash if it did not"; Chapter 6 does this properly.)

## Types

Rust is statically typed: every value has a type known at compile time. Usually the compiler **infers** it, and you add an annotation only when it cannot tell or when you want to be explicit:

```rust
fn main() {
    let reviews = 30;          // i32, the default integer
    let interval: u64 = 7;     // explicitly unsigned 64-bit
    let retention = 0.9;       // f64, the default float
    let suspended = false;     // bool
    let key = '3';             // char: one Unicode scalar, in single quotes
    println!("{reviews} {interval} {retention} {suspended} {key}");
}
```

The integer types are named by sign and size: `i8 i16 i32 i64 i128` and `u8 u16 u32 u64 u128`, plus `isize` and `usize`, which match your machine's pointer size and are used for lengths and indexes.

Rust never converts between number types silently. To divide two integers as floats you convert them with `as`:

```rust
fn percent_correct(correct: u32, total: u32) -> f64 {
    correct as f64 / total as f64 * 100.0
}

fn main() {
    println!("{:.1}%", percent_correct(7, 9));
}
```

`{:.1}` prints one decimal place. Integer division, on the other hand, rounds toward zero: `7 / 2` is `3`.

> [!WARNING]
> In debug builds, integer overflow panics: `let x: u8 = 255; x + 1` crashes rather than wrapping to 0. That catches bugs early. If you really want wrapping, say so with `x.wrapping_add(1)`.

### Tuples and arrays

A **tuple** groups a fixed number of values that can have different types. A card's front and back make a natural pair:

```rust
fn main() {
    let card = ("hola", "hello");
    let (front, back) = card; // destructuring
    println!("{front} means {back}");
    println!("or by position: {}", card.0);
}
```

An **array** holds a fixed number of values of the **same** type:

```rust
fn main() {
    let ratings = [3, 3, 1, 4, 3];
    println!("first: {}, count: {}", ratings[0], ratings.len());
}
```

Arrays have a fixed length known at compile time. For a list that grows, you want a `Vec`, coming in Chapter 5.

## Control flow

### `if` is an expression

`if` works as you would expect, with no parentheses around the condition:

```rust
fn main() {
    let due = 0;
    if due == 0 {
        println!("All done for today");
    } else if due < 10 {
        println!("A quick session");
    } else {
        println!("Make a cup of tea");
    }
}
```

But `if` is also an **expression**: it produces a value, so you can assign it.

```rust
fn main() {
    let days = 5;
    let label = if days == 1 { "day" } else { "days" };
    println!("{days} {label}");
}
```

Both branches must have the same type. In fact any block `{ ... }` is an expression whose value is its last line, which is exactly why a function's last expression is its return value.

### Loops

`for` loops over anything iterable, most often a **range**:

```rust
fn main() {
    let mut total = 0;
    for day in 1..=7 {     // 1 to 7 inclusive; 1..7 would stop at 6
        total += day * 2;
    }
    println!("{total} reviews this week");
}
```

`while` runs while a condition holds, and `loop` runs until you `break`. A `loop` can even return a value through `break`:

```rust
fn main() {
    let mut interval = 1;
    let weeks = loop {
        interval *= 2;
        if interval > 30 {
            break interval / 7;
        }
    };
    println!("about {weeks} weeks");
}
```

## Functions, again

Functions can live in any order in a file; Rust does not care whether you define them before or after use. Parameters always need types; return types are needed unless the function returns nothing. A function that returns nothing actually returns `()`, the empty tuple, called "unit".

Use `return` to leave early, typically for an edge case at the top:

```rust
fn percent_correct(correct: u32, total: u32) -> f64 {
    if total == 0 {
        return 0.0;
    }
    correct as f64 / total as f64 * 100.0
}

fn main() {
    println!("{}", percent_correct(0, 0));
}
```

<div class="exercise">

**Exercise: ch02**

Five functions in `exercises/ch02/src/lib.rs`: a percentage, a streak label built with `if`/`else if`, integer minutes, a loop that sums reviews, and flipping a card tuple.

```console
cargo test -p ch02
```

</div>

<div class="recall-step">

**Recall: a session summary**

Give Recall some fake session data and print a summary. In `main.rs`:

```rust
fn percent_correct(correct: u32, total: u32) -> f64 {
    if total == 0 {
        return 0.0;
    }
    correct as f64 / total as f64 * 100.0
}

fn main() {
    let ratings = [3, 3, 1, 4, 3, 1, 3];
    let mut passed = 0;
    for r in ratings {
        if r > 1 {
            passed += 1;
        }
    }
    let total = ratings.len() as u32;
    println!(
        "Reviewed {total}, passed {passed} ({:.0}%)",
        percent_correct(passed, total)
    );
}
```

Ratings here are numbers 1 to 4 (Again, Hard, Good, Easy). That is a little fragile: nothing stops a rating of 9. Chapter 4 fixes it with an enum.

</div>

## Recap

- `let` is immutable; add `mut` to change a value; shadowing reuses a name for a new value.
- Number types never convert implicitly. Use `as`.
- Tuples group mixed types, arrays repeat one type; both have fixed sizes.
- `if` and blocks are expressions, which is why the last line of a function is its result.
- `for x in a..=b` is the everyday loop.

Flashcards for this chapter: `cards/ch02.tsv`.
