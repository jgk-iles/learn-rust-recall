# Time

<div class="goal">

**In this chapter**

- Durations, instants and wall-clock time in the standard library.
- Timestamps and date arithmetic with the `jiff` crate.
- A `Clock` trait, so code that asks "what time is it?" can be tested.
- Floating-point maths, and comparing floats safely.
- Recall gets due dates and FSRS, the scheduler modern flashcard apps use.

</div>

A scheduler that says "in 4 days" is only half the job. Recall has to remember *when* you last saw each card, work out when it is due, and know how long it has been, because forgetting happens over time. This chapter is about time in Rust, and about the algorithm that makes the most of it.

## Time in the standard library

`std::time` has three types:

- `Duration`: a span of time, like 90 seconds. Never negative.
- `Instant`: a moment from a clock that only moves forward. Use it to measure how long something takes.
- `SystemTime`: the wall clock. It can jump (when the computer syncs its clock), but it relates to real dates.

```rust
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let started = Instant::now();
    let total: u64 = (1..=1_000_000).sum();
    println!("summed to {total} in {:?}", started.elapsed());

    let day = Duration::from_secs(24 * 60 * 60);
    println!("a day is {} seconds, or {:?}", day.as_secs(), day);

    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("Unix time: {}", since_epoch.as_secs());
}
```

**Unix time** counts seconds since midnight UTC on 1 January 1970. It is a single integer, it has no time zone, and it sorts correctly, which makes it the easiest way to store a moment.

What the standard library deliberately leaves out is calendars: "three days from now", "Tuesday", "9am in Madrid". Those involve time zones, daylight saving and leap years, so they live in crates.

## Timestamps with `jiff`

Recall uses [`jiff`](https://docs.rs/jiff), a date and time library by the author of `ripgrep` and `regex`. Two of its types are all Recall needs:

- `Timestamp`: an exact moment, like Unix time, but with nanoseconds and helpful methods.
- `SignedDuration`: like `Duration`, but it can be negative.

```rust,ignore
use jiff::{SignedDuration, Timestamp};

let now = Timestamp::now();
let tomorrow = now + SignedDuration::from_hours(24);
let parsed: Timestamp = "2026-01-01T09:00:00Z".parse()?;

let gap = tomorrow.duration_since(now);             // SignedDuration
let days = gap.as_secs_f64() / 86_400.0;            // 1.0
println!("{now} -> {tomorrow}: {days} days");
println!("{}", parsed.as_second());                 // Unix seconds, for storage
```

A `Timestamp` prints and parses as RFC 3339 (`2026-01-01T09:00:00Z`) and converts to and from Unix seconds. For showing a local date to a person, `jiff` also has `Zoned`, a timestamp in a time zone; Recall keeps to timestamps and shows relative times like "in 3d" instead.

> [!NOTE]
> Why "a day" is 24 hours here: Recall measures how long it has been since a review, and memory does not care about daylight saving. A calendar day can be 23 or 25 hours long; if you need calendar days, use `Zoned` and its `.date()`.

## Testable time: a `Clock` trait

Code that calls `Timestamp::now()` directly is hard to test: the answer changes every time you run it. The fix is the trait idea from the last chapter. Say what you need, and let the caller provide it:

```rust
use std::cell::Cell;

trait Clock {
    fn now(&self) -> u64; // Unix seconds, to keep this example std-only
}

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }
}

/// A clock that only moves when told to.
struct FixedClock(Cell<u64>);

impl FixedClock {
    fn advance_days(&self, days: u64) {
        self.0.set(self.0.get() + days * 86_400);
    }
}

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0.get()
    }
}

fn is_due(due: u64, clock: &dyn Clock) -> bool {
    due <= clock.now()
}

fn main() {
    let clock = FixedClock(Cell::new(1_000_000));
    let due = 1_000_000 + 2 * 86_400;
    assert!(!is_due(due, &clock));
    clock.advance_days(2);
    assert!(is_due(due, &clock));
    println!("real time: {}", SystemClock.now());
}
```

Look at `advance_days(&self, ...)`: it changes the clock through a *shared* reference. Normally that is exactly what the borrow checker forbids. `Cell<T>` is the escape hatch for small `Copy` values: `get` copies the value out and `set` replaces it, and since nobody can ever hold a reference *into* a `Cell`, nothing can be left dangling. This is called **interior mutability**, and Chapter 13 covers its bigger siblings.

## Floating-point numbers

The scheduler in this chapter is mostly arithmetic on `f64`, the 64-bit floating-point type. A few things to know:

```rust
fn main() {
    let x: f64 = 2.0;
    println!("{}", x.powf(0.5));          // square root, as a power
    println!("{}", 1.0_f64.exp());        // e
    println!("{}", 12.7_f64.clamp(1.0, 10.0));
    println!("{}", 2.5_f64.round());      // rounds half away from zero: 3
    println!("{}", 7.9_f64.floor() as u32);

    // Floats round. Never compare them with == after arithmetic:
    let sum: f64 = 0.1 + 0.2;
    println!("{sum}, equal? {}", sum == 0.3);
    println!("close? {}", (sum - 0.3).abs() < 1e-9);

    // Mixing types needs explicit conversion:
    let days: u32 = 4;
    println!("{}", f64::from(days) * 1.5);
}
```

- Methods like `powf`, `exp`, `ln`, `clamp`, `round` and `floor` are called on the number.
- `as` converts between numeric types, truncating or saturating where needed. Prefer `f64::from(n)` when it exists, because it can never lose information.
- Compare results with a **tolerance**, as in the tests for this chapter.

## FSRS

Leitner is easy to understand but crude. Every card in box 3 gets 4 days, whether it is a word you have known for years or one that only just stuck. **FSRS** (the Free Spaced Repetition Scheduler) is a modern, open-source algorithm, offered by Anki since 2023. It models each card's memory with three numbers:

- **Retrievability** (R): the chance you can recall the card right now. It starts at 1 just after a review and decays over time.
- **Stability** (S): how many days it takes for R to fall to 90%. A card with S = 30 is still 90% likely to be remembered a month later.
- **Difficulty** (D): from 1 to 10, how hard the card is to make stick. Hard cards gain stability more slowly.

The forgetting curve is a power law:

```text
R(t, S) = (1 + 19/81 · t / S) ^ -0.5        t = days since the last review
```

At `t = S` that is exactly 0.9. If you want to be 90% likely to remember each card when you see it (the "desired retention"), you schedule the next review `S` days later. So the interval *is* the stability, and the whole job is updating S and D after each review:

| Rating | Stability | Difficulty |
| --- | --- | --- |
| Again | drops sharply, never above what it was | goes up |
| Hard | grows a little | goes up a little |
| Good | grows | barely changes |
| Easy | grows a lot | goes down |

How much stability grows depends on all three numbers. It grows *more* when difficulty is low, when stability is still small, and when retrievability was low, that is, when you remembered a card you were likely to have forgotten. That last effect is why reviewing late is not wasted: a hard-won recall strengthens memory more than an easy one.

The exact formulas use 19 weights, fitted to a large dataset of real Anki reviews. Here is the first-review case and the difficulty update; the exercise has the rest, written out:

```rust
const W: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925,
    1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];

/// Grades: Again 1, Hard 2, Good 3, Easy 4.
fn initial_stability(grade: f64) -> f64 {
    W[grade as usize - 1].max(0.1)
}

fn initial_difficulty(grade: f64) -> f64 {
    (W[4] - (W[5] * (grade - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
}

fn next_difficulty(d: f64, grade: f64) -> f64 {
    let delta = -W[6] * (grade - 3.0);
    let damped = d + delta * (10.0 - d) / 9.0;    // smaller steps near 10
    let reverted = W[7] * initial_difficulty(4.0) + (1.0 - W[7]) * damped;
    reverted.clamp(1.0, 10.0)
}

fn main() {
    for (name, g) in [("Again", 1.0), ("Hard", 2.0), ("Good", 3.0), ("Easy", 4.0)] {
        println!(
            "{name:<5}  first interval {:>5.2} days, difficulty {:.2}",
            initial_stability(g),
            initial_difficulty(g)
        );
    }
    println!("Good on a D=5 card: D becomes {:.3}", next_difficulty(5.0, 3.0));
}
```

Recall's FSRS matches the reference Python implementation, `py-fsrs`, to the day. Its tests replay a few review histories and compare intervals: Good, Good, Good, Good gives 3, 11, 35 and 101 days.

### `let ... else`

The FSRS review function starts by handling a card's first review, when there is no memory yet. `let ... else` unpacks a pattern or leaves the function:

```rust
fn describe(memory: Option<f64>) -> String {
    let Some(stability) = memory else {
        return "new card".to_string();
    };
    format!("stability {stability:.1} days")
}

fn main() {
    println!("{}", describe(None));
    println!("{}", describe(Some(3.17)));
}
```

The `else` block must leave (with `return`, `break`, `continue` or a panic), so after the statement `stability` is always there. It keeps the main path of a function unindented.

<div class="exercise">

**Exercise: ch09**

Time helpers (`days_between`, `add_days`, `FixedClock::advance_days`), the FSRS formulas you just read plus `retrievability`, the full `fsrs_review`, and a `review` function that ties them to timestamps.

```console
cargo test -p ch09
```

The last test replays review histories against numbers from the reference implementation. If it fails, the message shows which intervals differ; the formula tests will usually point at the culprit first.

</div>

<div class="recall-step">

**Recall: due dates and FSRS**

FSRS needs to know how long it has been since the last review, so the `Scheduler` trait gains a parameter. Leitner ignores it (the leading underscore in `_elapsed_days` tells the compiler that is deliberate):

```rust,ignore
pub trait Scheduler {
    fn name(&self) -> &'static str;
    fn review(&self, memory: Option<Memory>, elapsed_days: f64, rating: Rating) -> Memory;
    fn interval_days(&self, memory: Memory) -> u32;
}
```

Then, in `recall-core`:

1. `cargo add jiff` to the core crate.
2. `scheduler/fsrs.rs`: an `Fsrs` struct holding the weights and desired retention, with `impl Default` and `impl Scheduler`.
3. `review.rs`: the `Clock` trait with `SystemClock` and `FixedClock`, and a `ReviewState` that adds times to a memory:

   ```rust,ignore
   pub struct ReviewState {
       pub memory: Memory,
       pub last_review: Timestamp,
       pub due: Timestamp,
       pub reps: u32,
       pub lapses: u32,     // times you pressed Again on a card you had learned
   }

   pub fn review(scheduler: &dyn Scheduler, previous: Option<&ReviewState>,
                 rating: Rating, now: Timestamp) -> ReviewState
   ```

   `review` works out the elapsed days, asks the scheduler for the new memory and interval, and sets `due`.
4. `describe_due`, which turns a state into `new`, `now`, `in 5h` or `in 3d`.

Schedulers stay pure arithmetic on days; only `review` knows about timestamps. That split keeps both easy to test.

Recall still forgets everything when it exits. Next chapter, it gets a database.

</div>

## Recap

- `Duration` is a span, `Instant` measures, `SystemTime` is the wall clock. Unix seconds are an easy, sortable way to store a moment.
- `jiff` adds `Timestamp`, `SignedDuration` and time-zone-aware `Zoned`.
- Pass a `&dyn Clock` instead of calling `now()` directly; tests use a `FixedClock`. `Cell` lets `&self` methods change a `Copy` value.
- `f64` maths uses methods (`powf`, `exp`, `clamp`, `round`); compare results with a tolerance.
- FSRS tracks stability, difficulty and retrievability, and schedules each card for when you are 90% likely to remember it.
- `let Some(x) = ... else { return ... };` handles the odd case first and keeps the main path flat.

Flashcards for this chapter: `cards/ch09.tsv`.
