# Day 16 · const vs static vs let

▶ Video: [Day 16 on YouTube](https://www.youtube.com/watch?v=6qr0FpJ-Ms4) · 📖 Rust by Example: [constants](https://doc.rust-lang.org/rust-by-example/custom_types/constants.html) · 📘 The Book: [Constants](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html#constants)

Three ways to give a value a name. [`src/main.rs`](src/main.rs) has a const to fix, a version to make static,
seconds to work out, credits to spend, and a log budget to plan.
The tests in [`tests/constants.rs`](tests/constants.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day016_constants` | It doesn't compile: *missing type for `const` item*. Give `PACK_PRICE` its type, `u32` |
| ● ● ○ Practice | `cargo run -p day016_constants` | Make the version a `static`. Work out the seconds in a day in a `const`: `24 * 60 * 60` |
| ● ● ○ Practice | | Start the credits from a `const`, in a `let mut`, and pay for 2 packs |
| ● ● ● Challenge | `cargo test -p day016_constants` | Log files: a `const` for an array's length, then the budget with `as u64`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day016_constants
```

When it's all done, `cargo run -p day016_constants` prints:

```text
pack price: 5
version: 3
seconds per day: 86400
credits left: 90
4 log files, budget: 1000 MB
```

## const, static and let in one table

| | `const` | `static` | `let` |
|---|---|---|---|
| Example | `const MAX_LIVES: u32 = 3;` | `static VERSION: u32 = 2;` | `let mut lives = MAX_LIVES;` |
| Think of it as | A stamp, copied everywhere it's used | A pin on a map: one fixed spot in memory | A box, made while the program runs |
| Its value is known | When the program is built | When the program is built | While the program runs |
| Where it can go | Anywhere, even above `fn main` | Anywhere, even above `fn main` | Only inside a function |
| Type | Always written | Always written | Rust can work it out |
| Name | `CAPITALS_WITH_UNDERSCORES` | `CAPITALS_WITH_UNDERSCORES` | `small_with_underscores` |
| Can it change? | Never | Leave `static mut` alone: it needs `unsafe` | Yes, with `mut` |
| Use it for | Limits, sizes, conversion factors: your default | One value that must live in one place | Anything that comes from running the program |

- *missing type for `const` item*: a `const` or `static` always needs its type: `const PACK_PRICE: u32 = 5;`
- *attempt to use a non-constant value in a constant* (E0435): a `const`, or an array length, can't be made from a `let`.
  The value must be known when the program is built. Use another `const`, or make it a `let`.
- *invalid left-hand side of assignment* (E0070): a `const` never changes. Copy it into a `let mut` and change that.
- *`let` cannot be used for global variables*: a `let` only lives inside a function. Up top, use `const` or `static`.
- *constant `x` should have an upper case name*: a warning. Write `const` and `static` names in capitals.

Solutions are published on the `solutions` branch 7 days after the video.
