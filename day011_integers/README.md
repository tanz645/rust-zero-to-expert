# Day 11 · Integers & overflow

▶ Video: [Day 11 on YouTube](https://www.youtube.com/watch?v=PG5GJ3sq62A) · 📖 Rust by Example: [Literals and operators](https://doc.rust-lang.org/rust-by-example/primitives/literals.html) · 📘 The Book: [Integer Overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow)

Every number has a size. [`src/main.rs`](src/main.rs) has a sum that doesn't fit, some limits to print,
a health bar, an odometer and a bank balance. Pick the right type, or the method that says what you mean.
The tests in [`tests/integers.rs`](tests/integers.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day011_integers` | It doesn't compile: *this arithmetic operation will overflow*. 250 + 10 doesn't fit in a `u8`. Pick a type that fits |
| ● ● ○ Practice | `cargo run -p day011_integers` | Print the smallest and largest `i8`, `u16` and `i64`, with `::MIN` and `::MAX` |
| ● ● ○ Practice | | The health bar: take 30 damage with `saturating_sub`. The odometer: drive 10 more with `wrapping_add` |
| ● ● ● Challenge | `cargo test -p day011_integers` | The bank: withdraw 30 and 150 with `checked_sub`, and print what it gives back with `{:?}`. All 6 tests pass |

Tip: this overflow error shows up when the code is built, with `cargo run` or `cargo build`. `cargo check` doesn't report it.

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day011_integers
```

When it's all done, `cargo run -p day011_integers` prints:

```text
volume: 260
i8: -128 to 127
u16: 0 to 65535
i64: -9223372036854775808 to 9223372036854775807
health: 10, then 0
odometer: 65530, then 4
balance: 100
withdraw 30: Some(70)
withdraw 150: None
```

## Integers in one table

| Bits | Unsigned (`u`): zero and up | Signed (`i`): can be negative |
|---|---|---|
| 8 | `u8`: 0 to 255 | `i8`: -128 to 127 |
| 16 | `u16`: 0 to 65,535 | `i16`: -32,768 to 32,767 |
| 32 | `u32`: 0 to about 4.3 billion | `i32`: about ± 2.1 billion. **The default** |
| 64 | `u64`: 0 to about 18 quintillion | `i64`: about ± 9.2 quintillion |
| 128 | `u128` | `i128` |
| your computer's size | `usize` | `isize` |

| Code | Meaning |
|---|---|
| `let small: u8 = 200;` | Say the type after the name |
| `3_000_000_000u64` | Or after the number. Underscores only make it easier to read |
| `u8::MIN`, `u8::MAX` | The smallest and largest value of a type |
| `x.wrapping_add(1)` | Rolls over, like an odometer: 255 + 1 is 0 |
| `x.saturating_add(1)` | Stops at the edge: 255 + 1 is 255 |
| `x.checked_add(1)` | `Some(answer)` if it fits, `None` if it doesn't. Print it with `{:?}` |

`_sub` works the same way for taking away.

- *this arithmetic operation will overflow*: the compiler worked out that the result doesn't fit. Use a bigger type, or one of the methods above.
- *attempt to add with overflow* (or *subtract*): a **panic** at run time, in a debug build, when the compiler couldn't work it out first.
- A release build (`cargo run --release`) doesn't check: the number quietly wraps around. Don't rely on it. Say what you mean with `wrapping_`, `saturating_` or `checked_`.

Solutions are published on the `solutions` branch 7 days after the video.
