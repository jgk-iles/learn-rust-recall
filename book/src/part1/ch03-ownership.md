# Ownership and borrowing

<div class="goal">

**In this chapter**

- The three ownership rules, and what "move" means.
- Borrowing with `&` and `&mut`, and the one rule the borrow checker enforces.
- Slices, and the real difference between `String` and `&str`.
- Recall passes cards around without copying them.

</div>

This is the chapter that makes Rust Rust. Other languages manage memory with a garbage collector (Python, Java, Go, JavaScript) or leave it to you (C, C++). Rust does neither: the compiler tracks who owns each piece of data and frees it at exactly the right moment, and it refuses to compile code that could misuse memory. The cost is a few rules. Take this chapter slowly.

## Where data lives

Simple values like `u32` or `bool` have a fixed size and live on the **stack**, a fast scratch area that grows and shrinks as functions are called and return.

A `String` can grow, so its text lives on the **heap**, a larger area for data whose size is decided at runtime. The `String` value itself is a small fixed-size handle (a pointer, a length and a capacity) that sits on the stack and points at the heap text.

Someone has to free that heap text when it is no longer needed. Ownership decides who.

## The three rules

1. Every value has exactly one **owner**, a variable.
2. When the owner goes out of scope, the value is **dropped** (freed).
3. Ownership can be **moved** to another owner, after which the old one cannot be used.

```rust
fn main() {
    {
        let front = String::from("hola"); // `front` owns the text
        println!("{front}");
    } // scope ends: `front` is dropped, the heap text is freed
}
```

Rule 3 is the surprising one:

```rust,compile_fail
fn main() {
    let a = String::from("hola");
    let b = a;            // ownership moves from a to b
    println!("{a}");      // ✗ borrow of moved value: `a`
}
```

`let b = a` does not copy the text. It copies the small handle and declares `b` the new owner. If `a` were still usable, both would try to free the same text when they went out of scope. So Rust simply forbids using `a` after the move. Run it and read the error: it points at both the move and the use.

### Moves into functions

Passing a value to a function moves it too:

```rust,compile_fail
fn print_card(front: String) {
    println!("{front}");
} // `front` dropped here

fn main() {
    let front = String::from("hola");
    print_card(front);
    print_card(front); // ✗ use of moved value
}
```

You could return the value to give ownership back, and sometimes that is right:

```rust
fn measure(front: String) -> (String, usize) {
    let len = front.chars().count();
    (front, len) // ownership goes back to the caller
}

fn main() {
    let (front, len) = measure(String::from("café"));
    println!("{front} has {len} characters");
}
```

But passing things back and forth is tedious. That is what borrowing is for.

### Copy and Clone

Numbers, `bool`, `char` and tuples of those are `Copy`: assigning them duplicates the bits, and both variables stay usable. There is no heap data to fight over.

When you really do want a second, independent `String`, ask for one with `.clone()`. It is explicit because it costs an allocation:

```rust
fn main() {
    let a = String::from("hola");
    let b = a.clone();
    println!("{a} {b}");
}
```

## Borrowing

A **reference** lets you use a value without taking ownership. Write `&value` to borrow it, and `&Type` in a signature to accept a borrow:

```rust
fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let front = String::from("hola");
    let loud = shout(&front);  // lend it
    println!("{loud}, and I still own {front}");
}
```

A plain `&` reference is read-only. To let a function change something, lend it mutably with `&mut`, and the variable itself must be `mut`:

```rust
fn add_hint(back: &mut String, hint: &str) {
    back.push_str(" (hint: ");
    back.push_str(hint);
    back.push(')');
}

fn main() {
    let mut back = String::from("hello");
    add_hint(&mut back, "a greeting");
    println!("{back}");
}
```

### The borrowing rule

At any moment, a value can have **either** any number of `&` references **or** exactly one `&mut` reference, never both.

```rust,compile_fail
fn main() {
    let mut back = String::from("hello");
    let r1 = &back;
    let r2 = &mut back; // ✗ cannot borrow as mutable because it is also borrowed as immutable
    println!("{r1} {r2}");
}
```

Many readers or one writer. This single rule prevents a whole family of bugs: changing a list while iterating over it, one part of a program modifying data another part is reading, and (in Chapter 14) data races between threads.

The compiler is smart about when a borrow ends: it is the last place the reference is used, not the end of the block. This compiles fine:

```rust
fn main() {
    let mut back = String::from("hello");
    let r1 = &back;
    println!("{r1}");     // last use of r1
    let r2 = &mut back;   // fine: r1 is done
    r2.push('!');
    println!("{back}");
}
```

### No dangling references

A reference can never outlive the value it points to:

```rust,compile_fail
fn make_front() -> &String {  // ✗ missing lifetime specifier
    let s = String::from("hola");
    &s // s is dropped when the function returns
}
# fn main() {}
```

The fix is to return the owned `String` itself, moving it out to the caller.

## Slices, `String` and `&str`

A **slice** is a reference to part of a collection. A string slice, `&str`, points at some UTF-8 text owned by something else:

```rust
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    let sentence = String::from("el gato negro");
    let word = first_word(&sentence); // borrows part of `sentence`
    println!("{word}");
}
```

So the difference between the two text types is ownership:

| | `String` | `&str` |
| --- | --- | --- |
| Owns its text? | Yes | No, it borrows |
| Can grow? | Yes (`push_str`) | No |
| Typical use | Struct fields, building text | Function parameters, literals |

String literals like `"hola"` are `&str` too: they point at text baked into your program binary. A `&String` converts to `&str` automatically, so **taking `&str` as a parameter accepts both**. Prefer it.

### A first look at lifetimes

When a function returns a reference built from its inputs, the compiler needs to know which input it borrows from:

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.chars().count() > a.chars().count() { b } else { a }
}

fn main() {
    println!("{}", longer("perro", "gato"));
}
```

`'a` is a **lifetime parameter**. It says: the result lives no longer than both inputs. You are not choosing how long anything lives; you are describing a relationship so the compiler can check callers. In most functions, like `first_word`, the compiler infers this for you. Chapter 13 covers lifetimes properly.

<div class="exercise">

**Exercise: ch03**

Five functions, each with a signature that tells you who owns what. Read the signature before you write the body.

```console
cargo test -p ch03
```

If you hit a borrow error, read it twice before changing anything. The message almost always names the move or borrow that conflicts.

</div>

<div class="recall-step">

**Recall: lending cards**

Store fronts and backs as owned `String`s, and write display helpers that only borrow:

```rust
fn show(front: &str, back: &str) {
    println!("{front}\n  -> {back}");
}

fn main() {
    let front = String::from("ownership");
    let mut back = String::from("every value has exactly one owner");
    show(&front, &back);

    back.push_str(", and is dropped with it");
    show(&front, &back);
}
```

Recall now owns its data in one place and lends it out. Next chapter, the pair becomes a proper `Card` type.

</div>

## Recap

- One owner per value; it is dropped when the owner's scope ends.
- Assignment and function calls **move** non-`Copy` values. Use `.clone()` when you need a real copy.
- `&T` borrows to read, `&mut T` borrows to change. Many readers or one writer.
- `String` owns text, `&str` borrows it. Take `&str` parameters.
- Lifetimes describe how long references are valid; the compiler usually infers them.

Flashcards for this chapter: `cards/ch03.tsv`.
