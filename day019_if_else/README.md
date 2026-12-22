# Day 19 · if & else

▶ Video: [Day 19 on YouTube](https://www.youtube.com/watch?v=-m7KWNbZAAM) · 📖 Rust by Example: [if/else](https://doc.rust-lang.org/rust-by-example/flow_control/if_else.html) · 📘 The Book: [if Expressions](https://doc.rust-lang.org/book/ch03-05-control-flow.html#if-expressions)

In Rust, `if` hands back a value. [`src/main.rs`](src/main.rs) has two roads that don't agree on a type,
a grade calculator to finish, a ticket price to work out, and leap years to get right.
The tests in [`tests/if_else.rs`](tests/if_else.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day019_if_else` | It doesn't compile: *`if` and `else` have incompatible types*. Make the second road the text `"leave the umbrella"` |
| ● ● ○ Practice | `cargo run -p day019_if_else` | Finish `grade` with two `else if` roads |
| ● ● ○ Practice | | Work out the ticket price with `let price = if …` |
| ● ● ○ Practice | | Print even or odd, with an `if` right inside `println!` |
| ● ● ● Challenge | `cargo test -p day019_if_else` | Fix `days_in_year`, so 1900 isn't a leap year but 2000 is. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day019_if_else
```

When it's all done, `cargo run -p day019_if_else` prints:

```text
rain: true, take an umbrella
95: A, 85: B, 74: C, 40: F
age 10: ticket 5
7 is odd
1900: 365, 2000: 366, 2023: 365, 2024: 366
```

## The rules for if

| Rule | Right | Wrong |
|---|---|---|
| The condition is a `bool` | `if lives > 0 { … }` | `if lives { … }` |
| Every road hands back the same type | `if c { 'P' } else { 'F' }` | `if c { 'P' } else { 0 }` |
| To keep the value, you need an `else` | `let b = if c { 5 } else { 0 };` | `let b = if c { 5 };` |
| No `;` after a road's value, one after the whole `let` | `let b = if c { 5 } else { 0 };` | `let b = if c { 5; } else { 0 };` |

`else if` adds more roads. Rust checks them from the top, and the first true one wins, so the order matters.

- *`if` and `else` have incompatible types* (E0308): the roads hand back different types. In the warm-up, `&str` is the type of text in quotes.
- *expected `bool`, found integer* (E0308): a number isn't true or false. Compare it: `number % 2 == 0`.
- *expected `bool`, found `()`* (E0308): you wrote `=`, which stores a value. To compare, use `==`.
- *`if` may be missing an `else` clause* (E0317): you're keeping the value, so say what it is when the condition is false.
- *expected `char`, found `&str`* (E0308): a `char` has single quotes, `'B'`. Double quotes make text.

Solutions are published on the `solutions` branch 7 days after the video.
