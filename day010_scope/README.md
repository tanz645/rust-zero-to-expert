# Day 10 · Scope & shadowing

▶ Video: [Day 10 on YouTube](https://www.youtube.com/watch?v=FcG-lCekr98) · 📖 Rust by Example: [Scope and Shadowing](https://doc.rust-lang.org/rust-by-example/variable_bindings/scope.html), [Declare first](https://doc.rust-lang.org/rust-by-example/variable_bindings/declare.html) and [Freezing](https://doc.rust-lang.org/rust-by-example/variable_bindings/freeze.html)

Predict, then run. [`src/main.rs`](src/main.rs) has a warm-up, one shadowing task and six small puzzles.
Don't change the puzzles: read them, predict what each one prints, and write your answers in [`predictions.txt`](predictions.txt).
The tests in [`tests/scope.rs`](tests/scope.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day010_scope` | It doesn't compile: *cannot find value `bonus` in this scope*. A variable is used outside its block. Fix it, so line 2 prints `score: 15` |
| ● ● ○ Practice | `cargo run -p day010_scope` | Shadow `word` with its length, so it prints `letters: 6` |
| ● ● ○ Practice | | Six puzzles. **Don't run them yet!** Replace each `?` in `predictions.txt` with what you think that line prints |
| ● ● ● Challenge | `cargo test -p day010_scope` | Get all six predictions right, and explain your two trickiest puzzles on `#` lines below `# Challenge`. All 6 tests pass |

Predict first, then run. No peeking! You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day010_scope
```

When it's all done, `cargo run -p day010_scope` starts with these lines, then prints the six puzzles:

```text
bonus: 5
score: 15
letters: 6
puzzle 1: …
```

## Scope & shadowing in one table

| Code | Meaning |
|---|---|
| `{ let inner = 2; }` | A block. `inner` lives from its `let` to the closing `}`. After that, it's gone |
| `let x = 5;` then `let x = x + 1;` | **Shadowing**: a new variable with the same name. The old value is still there, just hidden |
| `let spaces = "   ";` then `let spaces = spaces.len();` | Shadowing can change the **type**: text, then a number |
| `{ let x = x * 2; }` | Shadowing inside a block ends at the `}`: the outer `x` is back |
| `let answer;` … `answer = 42;` | Declare first, set later. Reading it before it has a value is an error |

- *E0425: cannot find value `inner` in this scope*: you used a variable outside its block. The help line shows where it lives.
- *E0308: mismatched types* after `let mut spaces = "   "; spaces = spaces.len();`: `mut` changes the value, never the type. For a new type, shadow with `let`.
- *E0381: used binding `answer` isn't initialized on any path leading to this point*: give it a value before you read it. Usually, just write `let answer = 42;`.
- *E0384: cannot assign twice to immutable variable*: `let level = level;` inside a block makes an immutable copy. The outer `mut level` is **frozen** until that block ends.

Solutions are published on the `solutions` branch 7 days after the video.
