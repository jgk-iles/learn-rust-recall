# Traits and generics

<div class="goal">

**In this chapter**

- Describe shared behaviour with traits, and implement them for your types.
- The standard traits you have been deriving all along, and a few you implement by hand.
- Generic functions and types, with trait bounds.
- Trait objects: `dyn Trait`, `Box<dyn Trait>`, and when to pick them over generics.
- Recall gets a `Scheduler` trait and its first scheduler, the Leitner system.

</div>

Part 2 turns Recall from a deck viewer into an app that decides *when* you should see each card. There is more than one way to decide that. This chapter builds a simple one, the next builds a much better one, and the rest of Recall should not care which is in use. That "should not care" is what traits are for.

## Defining a trait

A **trait** names a set of methods. Any type can promise to provide them by implementing the trait:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Rating { Again, Hard, Good, Easy }

trait Scheduler {
    fn name(&self) -> &'static str;
    /// Days until the next review, given the previous interval.
    fn next_interval(&self, previous: Option<u32>, rating: Rating) -> u32;
}

struct Fixed(u32);

impl Scheduler for Fixed {
    fn name(&self) -> &'static str {
        "fixed"
    }

    fn next_interval(&self, _previous: Option<u32>, _rating: Rating) -> u32 {
        self.0
    }
}

struct Doubling;

impl Scheduler for Doubling {
    fn name(&self) -> &'static str {
        "doubling"
    }

    fn next_interval(&self, previous: Option<u32>, rating: Rating) -> u32 {
        match (previous, rating) {
            (_, Rating::Again) | (None, _) => 1,
            (Some(days), _) => days * 2,
        }
    }
}

fn main() {
    let d = Doubling;
    let mut days = None;
    for r in [Rating::Good, Rating::Good, Rating::Good, Rating::Again] {
        let next = d.next_interval(days, r);
        println!("{} after {r:?}: {next} days", d.name());
        days = Some(next);
    }
    println!("{} says {}", Fixed(3).name(), Fixed(3).next_interval(None, Rating::Good));
}
```

The trait lists signatures; each `impl Scheduler for ...` block fills them in. A trait is a contract, much like an interface in other languages, with two differences you will notice soon: you can implement your traits for types you did not write, and traits can be used both at compile time (generics) and at run time (trait objects).

`struct Doubling;` is a **unit struct**: a type with no fields. It is free to create and takes no memory, which is perfect for something that is all behaviour.

### Default methods

A trait method can have a body. Implementors get it for free and can still override it:

```rust
trait Scheduler {
    fn next_interval(&self, previous: Option<u32>) -> u32;

    /// A default method, written in terms of the required one.
    fn describe(&self, previous: Option<u32>) -> String {
        format!("see it again in {} days", self.next_interval(previous))
    }
}

struct Weekly;

impl Scheduler for Weekly {
    fn next_interval(&self, _previous: Option<u32>) -> u32 {
        7
    }
}

fn main() {
    println!("{}", Weekly.describe(None));
}
```

## The standard traits

You have been using traits since Chapter 4. `#[derive(Debug, Clone, PartialEq)]` asks the compiler to write `impl Debug for Card`, `impl Clone for Card` and `impl PartialEq for Card`. The ones you will meet most:

| Trait | Gives you | Derive? |
| --- | --- | --- |
| `Debug` | `{:?}` formatting | yes |
| `Clone`, `Copy` | `.clone()`, and implicit copies for small values | yes |
| `PartialEq`, `Eq` | `==` and `!=` | yes |
| `PartialOrd`, `Ord` | `<`, `>`, sorting | yes |
| `Hash` | use as a `HashMap` key | yes |
| `Default` | `Type::default()` | yes |
| `Display` | `{}` formatting and `.to_string()` | **no**: you decide what users see |
| `From`, `TryFrom` | conversions between types | no |

`Display` cannot be derived because there is no obvious "user-facing" text for a struct. You write it:

```rust
use std::fmt;

struct Card {
    front: String,
    back: String,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}  ->  {}", self.front, self.back)
    }
}

fn main() {
    let card = Card { front: "hola".into(), back: "hello".into() };
    println!("{card}");
    let text: String = card.to_string(); // free with Display
    assert_eq!(text, "hola  ->  hello");
}
```

### Conversions: `From` and `TryFrom`

`From<A> for B` says "a `B` can always be made from an `A`". Implementing it also gives you `Into`, and it is how `?` converts one error type into another (which is all `#[from]` in `thiserror` does). When a conversion can fail, implement `TryFrom` instead:

```rust
#[derive(Debug, PartialEq)]
enum Rating { Again, Hard, Good, Easy }

#[derive(Debug, PartialEq)]
struct BadKey(char);

impl TryFrom<char> for Rating {
    type Error = BadKey;

    fn try_from(key: char) -> Result<Rating, BadKey> {
        match key {
            '1' => Ok(Rating::Again),
            '2' => Ok(Rating::Hard),
            '3' => Ok(Rating::Good),
            '4' => Ok(Rating::Easy),
            other => Err(BadKey(other)),
        }
    }
}

fn main() {
    assert_eq!(Rating::try_from('3'), Ok(Rating::Good));
    let r: Result<Rating, _> = 'x'.try_into(); // TryInto comes free
    println!("{r:?}");
}
```

`type Error = BadKey;` is an **associated type**: a type the trait leaves for each implementation to choose.

### The orphan rule

You may implement a trait for a type only if your crate defines the trait *or* the type. You can write `impl Display for Card` (your type) or `impl Scheduler for String` (your trait), but not `impl Display for Vec<u8>` (neither is yours). This keeps two crates from ever providing conflicting implementations.

## Generics

A **generic** function works for many types. The type becomes a parameter, written in angle brackets:

```rust
fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?;
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

fn main() {
    println!("{:?}", largest(&[3, 9, 2]));
    println!("{:?}", largest(&[0.5, 0.25]));
    println!("{:?}", largest::<char>(&[]));
}
```

`T: PartialOrd + Copy` is a **trait bound**: `T` can be any type, as long as it can be compared with `>` and copied out of the slice. Without the bound the compiler refuses `item > best`, because it cannot know every possible `T` supports `>`. Bounds are how generic code tells the compiler what it needs.

When bounds get long, move them into a `where` clause:

```rust
use std::collections::HashMap;
use std::hash::Hash;

fn most_common<T>(items: &[T]) -> Option<T>
where
    T: Eq + Hash + Copy,
{
    let mut counts = HashMap::new();
    for &item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts.into_iter().max_by_key(|&(_, n)| n).map(|(item, _)| item)
}

fn main() {
    println!("{:?}", most_common(&["good", "again", "good"]));
}
```

Structs and enums can be generic too. You have used plenty already: `Vec<T>`, `Option<T>`, `Result<T, E>`, `HashMap<K, V>`.

### `impl Trait`

For a parameter, `impl Trait` is a short way to write a generic:

```rust
use std::fmt::Display;

fn shout(item: impl Display) -> String {   // same as fn shout<T: Display>(item: T)
    item.to_string().to_uppercase()
}

fn main() {
    println!("{}", shout("hola"));
    println!("{}", shout(42));
}
```

That explains the study loop from Chapter 7, which took `input: &mut impl BufRead` and `out: &mut impl Write`. It works with any reader and any writer: standard input in the real program, an in-memory `Cursor` in the tests.

In return position, `fn cards(&self) -> impl Iterator<Item = &Card>` means "some type that implements `Iterator`, which I am not naming". Iterator chains have long, unnameable types, so this is common.

### Generics cost nothing at run time

The compiler makes a separate copy of a generic function for each type it is used with (**monomorphization**). `largest::<i32>` and `largest::<f64>` are two different functions in the binary, each as fast as if you had written it by hand. The price is compile time and binary size, not speed.

## Trait objects

Generics fix the type at compile time. Sometimes you only know it at run time: Recall will let you pick a scheduler with a command-line flag. A **trait object**, written `dyn Trait`, is a value of *some* type implementing the trait, with the method looked up when it is called (**dynamic dispatch**):

```rust
trait Scheduler {
    fn name(&self) -> &'static str;
    fn next_interval(&self, previous: Option<u32>) -> u32;
}

struct Fixed(u32);
struct Doubling;

impl Scheduler for Fixed {
    fn name(&self) -> &'static str { "fixed" }
    fn next_interval(&self, _: Option<u32>) -> u32 { self.0 }
}

impl Scheduler for Doubling {
    fn name(&self) -> &'static str { "doubling" }
    fn next_interval(&self, previous: Option<u32>) -> u32 { previous.map_or(1, |d| d * 2) }
}

fn pick(name: &str) -> Option<Box<dyn Scheduler>> {
    match name {
        "fixed" => Some(Box::new(Fixed(3))),
        "doubling" => Some(Box::new(Doubling)),
        _ => None,
    }
}

fn simulate(s: &dyn Scheduler, reviews: usize) -> Vec<u32> {
    let mut days = None;
    (0..reviews)
        .map(|_| {
            let next = s.next_interval(days);
            days = Some(next);
            next
        })
        .collect()
}

fn main() {
    for name in ["fixed", "doubling"] {
        let s = pick(name).unwrap();
        println!("{}: {:?}", s.name(), simulate(s.as_ref(), 5));
    }
}
```

A `dyn Scheduler` can be any size, so it always lives behind a pointer: `&dyn Scheduler` to borrow one, `Box<dyn Scheduler>` to own one. `Box` puts a value on the heap; Chapter 13 covers it properly. `Vec<Box<dyn Scheduler>>` holds different schedulers in one list, something generics cannot do.

Which to choose?

- **Generics** (`T: Scheduler`, `impl Scheduler`) when the type is known at compile time. Fastest, and the usual choice.
- **Trait objects** (`&dyn Scheduler`, `Box<dyn Scheduler>`) when it is chosen at run time, or when you need a mixed collection.

Not every trait can be a trait object. A trait is **dyn-compatible** only if the compiler can build a table of its methods, which rules out generic methods and methods returning `Self`. The compiler will tell you if you hit this.

### Closures are traits too

Every closure implements one or more of three traits: `Fn` (only reads what it captured), `FnMut` (changes what it captured) and `FnOnce` (consumes it, so can run only once). A function that takes a callback says which it needs:

```rust
fn for_each_rating(ratings: &[u8], mut on_rate: impl FnMut(u8)) {
    for &r in ratings {
        on_rate(r);
    }
}

fn main() {
    let mut total = 0;
    for_each_rating(&[3, 3, 1], |r| total += u32::from(r)); // changes `total`: FnMut
    println!("{total}");
}
```

Recall's study loop will use exactly this shape in Chapter 10 to save each rating as it is made.

<div class="exercise">

**Exercise: ch08**

`Display` for `Card`, `TryFrom<char>` for `Rating`, a Leitner scheduler implementing the `Scheduler` trait, a `simulate` function over `&dyn Scheduler`, and two generic helpers.

```console
cargo test -p ch08
```

The `Fixed` scheduler is written for you: read it first, and notice it does not implement `interval_days` because the trait has a default.

</div>

<div class="recall-step">

**Recall: a scheduler**

The **Leitner system** is a classic paper method: cards live in numbered boxes, and each box is reviewed half as often as the one before it. A card you remember moves up a box; a card you forget goes back to the first. Recall's boxes are 1, 2, 4, 8, 16, 32 and 64 days.

Add a `scheduler` module to `recall-core`, with a trait every scheduler implements:

```rust,ignore
/// What a scheduler remembers about one card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub stability: f64,   // the interval, in days, for Leitner
    pub difficulty: f64,  // unused by Leitner; FSRS needs it next chapter
}

pub trait Scheduler {
    fn name(&self) -> &'static str;
    fn review(&self, memory: Option<Memory>, rating: Rating) -> Memory;
    fn interval_days(&self, memory: Memory) -> u32;
}
```

Every scheduler reads and writes the same `Memory`, so you can switch schedulers on cards you have already studied. Then:

- `pub struct Leitner;` with `impl Scheduler for Leitner`. Work out which box a card is in from its stability, move it, and return the new box's interval as the stability.
- `impl Display for Card` and `impl Display for Rating`, and use them in the CLI's `list` and `search`.
- A `by_name(&str) -> Option<Box<dyn Scheduler>>` function, ready for a command-line flag.

In the study loop, keep a `Memory` per card in a `Vec<Option<Memory>>` and, after each rating, print `next review in N days`. Nothing is saved yet: that needs dates (Chapter 9) and a database (Chapter 10).

The reference is in `recall/recall-core/src/scheduler/`. It already has Chapter 9's version of the trait, with one extra parameter.

</div>

## Recap

- A trait names behaviour; `impl Trait for Type` provides it. Default methods come free.
- Derive the standard traits when you can; write `Display` yourself. `From`/`TryFrom` convert, and give you `into`/`try_into`.
- The orphan rule: you can implement a trait if you own the trait or the type.
- Generics with trait bounds work for any type that meets the bounds, and compile to specialised, fast code.
- `impl Trait` in a parameter is a short generic. `dyn Trait` behind `&` or `Box` picks the implementation at run time.
- Closures implement `Fn`, `FnMut` or `FnOnce`, so functions can take them as `impl FnMut(..)`.

Flashcards for this chapter: `cards/ch08.tsv`.
