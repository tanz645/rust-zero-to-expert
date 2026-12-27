# Day 31 · Worksheet: draw the memory

For each program, take a piece of paper and draw two areas: the **stack** on the left, and the **heap** on the right.
Stop at the line with the arrow (`// ← here`), and draw what's in the memory at that moment.

1. Draw one plate for every function that's running. Write the variables on it.
2. For a `String`, write three numbers on the plate: the address, the length and the capacity. Draw an arrow from the address to a shelf on the heap, with the letters.
3. Count: how many bytes do all variables need on the stack? How many bytes of letters are on the heap?

Then write your two numbers into [`src/main.rs`](src/main.rs), for example `(20, 5)` for 20 bytes on the stack and 5 on the heap.

| Type | Bytes on the stack |
|---|---|
| `u8` | 1 |
| `i32`, `char` | 4 |
| `f64`, `usize` | 8 |
| `String` | 24 (three numbers with 8 bytes) |
| an array | the size of one value × how many there are |

## Example

```rust
fn main() {
    let age = 28;
    let name = String::from("Ada");
    println!("{name} is {age}"); // ← here
}
```

```text
STACK                          HEAP

┌ main ──────────────┐
│ age         28     │
│ name: address  40 ─┼──────►  address 40: [A][d][a]
│       length    3  │
│       capacity  3  │
└────────────────────┘

4 + 24 = 28 bytes              3 bytes
```

The answer is `(28, 3)`. The address is made up: your computer picks one.

## Snippet A

```rust
fn main() {
    let seats: u8 = 4;
    let price = 9.5;
    let row = 'C';
    println!("{seats} seats in row {row}: {price}"); // ← here
}
```

## Snippet B

```rust
fn main() {
    let name = String::from("Ferris");
    println!("Hello, {name}!"); // ← here
}
```

## Snippet C

```rust
fn main() {
    let player = String::from("Zoe");
    let scores = [8, 9, 10];
    let city = String::from("Rome");
    println!("{player} from {city}: {scores:?}"); // ← here
}
```

## Snippet D

There are two functions here. How many plates are there at the arrow?

```rust
fn show(number: i32) {
    let word = String::from("Day");
    println!("{word} {number}"); // ← here
}

fn main() {
    let today = 31;
    show(today);
}
```
