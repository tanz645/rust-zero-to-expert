# Day 32 · Puzzles: be the compiler

Here are six small programs. Which of them compile?

1. Put your finger on the first `String`. Its variable has the key.
2. Go down line by line, and ask after every line: who has the key now?
3. Does somebody use a variable without a key? Then it doesn't compile.

Write your answers into [`src/main.rs`](src/main.rs): `true` when it compiles, and `false` when it doesn't. Decide first, and only then try them on [play.rust-lang.org](https://play.rust-lang.org).

## Program A

```rust
fn main() {
    let a = 7;
    let b = a;
    println!("{a} and {b}");
}
```

## Program B

The number is 1, so the block after the `if` never runs. Is that good enough for the compiler?

```rust
fn main() {
    let number = 1;
    let a = String::from("tea");
    if number > 3 {
        let b = a;
        println!("{b}");
    }
    println!("{a}");
}
```

## Program C

```rust
fn main() {
    let a = String::from("tea");
    let b = a;
    let c = b;
    println!("{c}");
}
```

## Program D

```rust
fn main() {
    let ticket = String::from("A7");
    for day in 1..=2 {
        let mine = ticket;
        println!("day {day}: {mine}");
    }
}
```

## Program E

```rust
fn main() {
    let mut a = String::from("tea");
    let b = a;
    a = String::from("milk");
    println!("{a} and {b}");
}
```

## Program F

```rust
fn main() {
    let a = String::from("tea");
    let b = String::from("milk");
    let c = a;
    println!("{b} and {c}");
}
```
