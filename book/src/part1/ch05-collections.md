# Collections and iterators

<div class="goal">

**In this chapter**

- `Vec<T>`, the growable list, and slices of it.
- The three ways to loop over a collection, and which owns what.
- Closures and iterator chains: `map`, `filter`, `collect` and friends.
- `HashMap` and its entry API.
- Recall gets a `Deck` you can search and summarise.

</div>

## `Vec<T>`

A `Vec` is a growable array on the heap. The `<T>` says what it holds; `Vec<Card>` is a list of cards.

```rust
fn main() {
    let mut fronts: Vec<String> = Vec::new();
    fronts.push(String::from("hola"));
    fronts.push(String::from("adiós"));

    let ratings = vec![3, 3, 1, 4]; // the vec! macro builds one from values

    println!("{} fronts, first is {}", fronts.len(), fronts[0]);
    println!("last rating: {:?}", ratings.last());
}
```

`fronts[0]` panics if the index is out of range. `fronts.get(0)` returns an `Option` instead, which is safer when the index came from outside.

The `Vec` owns its elements. Push a `String` in and it moves into the vector.

### Slices of a `Vec`

Just as `&str` borrows part of a `String`, `&[T]` borrows part (or all) of a `Vec<T>`. Functions that only read a list should take a slice:

```rust
fn average(ratings: &[u32]) -> f64 {
    if ratings.is_empty() {
        return 0.0;
    }
    ratings.iter().sum::<u32>() as f64 / ratings.len() as f64
}

fn main() {
    let ratings = vec![3, 3, 1, 4];
    println!("{}", average(&ratings));       // the whole Vec
    println!("{}", average(&ratings[1..3])); // a range of it
}
```

## Three ways to loop

How you loop decides who owns the elements:

```rust
fn main() {
    let mut fronts = vec![String::from("hola"), String::from("adiós")];

    for f in &fronts {          // borrow each: f is &String
        println!("{f}");
    }

    for f in &mut fronts {      // borrow each mutably: f is &mut String
        f.push('!');
    }

    for f in fronts {           // take ownership: f is String, fronts is gone afterwards
        println!("{f}");
    }
}
```

`&fronts` is short for `fronts.iter()`, `&mut fronts` for `fronts.iter_mut()`, and plain `fronts` for `fronts.into_iter()`. You will use the first one most.

## Closures

A **closure** is an anonymous function you can store or pass around. Parameters go between pipes:

```rust
fn main() {
    let double = |x: u32| x * 2;
    println!("{}", double(21));

    let min_len = 3;
    let long_enough = |s: &str| s.len() >= min_len; // captures min_len from around it
    println!("{}", long_enough("hola"));
}
```

Closures can **capture** variables from their surroundings, which is what makes them so useful with iterators.

## Iterator chains

An **iterator** produces values one at a time. Adapter methods transform it, and a final method consumes it:

```rust
fn main() {
    let ratings = vec![3, 3, 1, 4, 3, 1];

    let passed = ratings.iter().filter(|r| **r > 1).count();
    let total: u32 = ratings.iter().sum();
    let labels: Vec<String> = ratings.iter().map(|r| format!("r{r}")).collect();

    println!("{passed} passed, total {total}, {labels:?}");
}
```

- `filter` keeps items where the closure returns `true`. Its closure receives a reference to each item, and since `.iter()` already yields references, `r` is `&&u32`; hence `**r`. You can also write the pattern `|&&r| r > 1`.
- `map` transforms each item.
- `collect` gathers the results into a collection. It can build many types, so tell it which one, either with a type annotation on the variable or the "turbofish" `collect::<Vec<_>>()`.
- `count`, `sum`, `max`, `min`, `any`, `all` and `find` are other consumers.

Iterators are **lazy**: nothing happens until something consumes them. And chains compile down to the same machine code as a hand-written loop, so there is no performance reason to avoid them.

`enumerate` pairs each item with its index, which you will use constantly:

```rust
fn main() {
    let fronts = ["hola", "adiós", "gracias"];
    for (i, f) in fronts.iter().enumerate() {
        println!("{}. {f}", i + 1);
    }
}
```

## `HashMap`

A `HashMap<K, V>` maps keys to values. Counting things is the classic use:

```rust
use std::collections::HashMap;

fn main() {
    let tags = ["spanish", "rust", "spanish", "greetings", "spanish"];

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for tag in tags {
        *counts.entry(tag).or_insert(0) += 1;
    }

    println!("spanish: {}", counts["spanish"]);
    println!("french: {:?}", counts.get("french"));
}
```

`entry(key).or_insert(0)` returns a mutable reference to the value for `key`, inserting `0` first if it was missing. The `*` dereferences it so `+= 1` changes the stored number. It reads oddly the first time and becomes second nature quickly.

`HashMap` iterates in no particular order. When order matters, `BTreeMap` keeps keys sorted.

`use std::collections::HashMap;` brings the type into scope. `Vec`, `String` and `Option` are used so often they are in scope automatically (the "prelude"); most other things need a `use`.

<div class="exercise">

**Exercise: ch05**

A `Deck` with `add`, `fronts`, a case-insensitive `search`, `tag_counts`, and `SessionStats::from_ratings`.

```console
cargo test -p ch05
```

Hint for `search`: lower-case the query once, outside the closure.

</div>

<div class="recall-step">

**Recall: a Deck**

Give `Card` a `tags: Vec<String>` field and add a `Deck` that owns a `Vec<Card>`:

```rust
# #[derive(Debug, Clone)]
# struct Card { front: String, back: String, tags: Vec<String> }
#[derive(Debug, Default)]
struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    fn add(&mut self, card: Card) {
        self.cards.push(card);
    }

    fn search(&self, query: &str) -> Vec<&Card> {
        let q = query.to_lowercase();
        self.cards
            .iter()
            .filter(|c| c.front.to_lowercase().contains(&q) || c.back.to_lowercase().contains(&q))
            .collect()
    }
}
# fn main() {
#     let mut d = Deck::default();
#     d.add(Card { front: "Vec".into(), back: "a growable array".into(), tags: vec![] });
#     assert_eq!(d.search("ARRAY").len(), 1);
# }
```

Notice that `search` returns `Vec<&Card>`: references into the deck, not copies. The borrow checker guarantees the deck outlives the results.

`#[derive(Default)]` gives `Deck::default()`, an empty deck. Build a deck of five cards in `main`, search it, and print a session summary with a `SessionStats` built from a list of `Rating`s.

</div>

## Recap

- `Vec<T>` grows; `&[T]` borrows a run of it. Take slices as parameters.
- `for x in &v` borrows, `for x in &mut v` borrows mutably, `for x in v` consumes.
- Closures are inline functions that can capture their surroundings.
- Iterator chains (`filter`, `map`, `enumerate`, `collect`, `count`, `sum`) are lazy and as fast as loops.
- `HashMap` with `entry().or_insert()` counts and groups; `BTreeMap` keeps keys sorted.

Flashcards for this chapter: `cards/ch05.tsv`.
