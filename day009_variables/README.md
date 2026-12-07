# Day 9 · Variables & mutability

▶ Video: [Day 9 on YouTube](https://www.youtube.com/watch?v=-miNR1zDcB0) · 📖 Rust by Example: [Variable Bindings](https://doc.rust-lang.org/rust-by-example/variable_bindings.html) and [Mutability](https://doc.rust-lang.org/rust-by-example/variable_bindings/mut.html)

A day at the arcade. [`src/main.rs`](src/main.rs) has some variables that should change and some that shouldn't.
Make the right ones `mut`, change them with `+=` and `-=`, and fix every warning.
The tests in [`tests/variables.rs`](tests/variables.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day009_variables` | It doesn't compile: *cannot assign twice to immutable variable*. Read the help line and fix it |
| ● ● ○ Practice | `cargo run -p day009_variables` | Play two games: each costs 3 coins (`-=`) and wins 15 tickets (`+=`). Make the variables that change `mut` |
| ● ● ○ Practice | | `cargo run` shows a warning: *variable does not need to be mutable*. Fix it, so there are no warnings |
| ● ● ● Challenge | `cargo test -p day009_variables` | The queue moves: the first in line goes to the back. Use a fourth variable called `temp`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`, and `cargo run` shows no warnings:

```bash
cargo test -p day009_variables
```

When it's all done, `cargo run -p day009_variables` prints:

```text
Ferris scored 250.
Coins left: 4, tickets: 30
Ferris trades 30 tickets for a sticker.
queue: Ferris, Cargo, Rust
```

## Variables in one table

| Code | Meaning |
|---|---|
| `let speed = 100;` | A name for a value. **Immutable** by default: it can't change |
| `let mut score = 0;` | **Mutable**: the value can change |
| `score = 20;` | Give a `mut` variable a new value |
| `score += 10;` | Short for `score = score + 10;` (`-=` takes away) |

- Change a variable without `mut` and you get *E0384: cannot assign twice to immutable variable*. The help shows where `mut` goes.
- `mut` changes the **value**, never the **type**: `let mut lives = 3;` then `lives = "three";` is *E0308: mismatched types*. A new type for the same name is shadowing: Day 10.
- *variable does not need to be mutable*: you wrote `mut`, but the value never changes. Remove the `mut`.
- *unused variable*: nothing reads it. Delete it, or put `_` in front of the name (`_speed`) if you'll use it later.

Solutions are published on the `solutions` branch 7 days after the video.
