# Day 24 · if let, let else and while let

▶ Video: [Day 24 on YouTube](https://www.youtube.com/watch?v=Vf0xxZhACgs) · 📖 Rust by Example: [if let](https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html), [let-else](https://doc.rust-lang.org/rust-by-example/flow_control/let_else.html), [while let](https://doc.rust-lang.org/rust-by-example/flow_control/while_let.html) · 📘 The Book: [Concise control flow with if let and let else](https://doc.rust-lang.org/book/ch06-03-if-let.html)

`Some(30)` is a box with a 30 inside. A pattern like `Some(left)` opens the box, and `left` keeps the 30.
[`src/main.rs`](src/main.rs) has a `let` that doesn't compile, two loops to finish, and a number that grows until it doesn't fit.
The tests in [`tests/if_let.rs`](tests/if_let.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day024_if_let` | It doesn't compile: *refutable pattern*. Add an `else` that prints a message and leaves with `return;` |
| ● ● ○ Practice | `cargo run -p day024_if_let` | Can you pay for it? Use `if let` with an `else` for three prices |
| ● ● ○ Practice | | Does the group fit at the table? Use `let … else` with `continue` |
| ● ● ● Challenge | `cargo test -p day024_if_let` | How often can you multiply a `u8` by 3? Use `while let`, and count the steps. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day024_if_let
```

When it's all done, `cargo run -p day024_if_let` prints:

```text
7 coins left
price 20: 30 left
price 40: 10 left
price 60: too expensive
group of 2, free seats: 2
group of 3, free seats: 1
group of 4, free seats: 0
times 3: 3
times 3: 9
times 3: 27
times 3: 81
times 3: 243
243 after 5 steps
```

## Which one, when?

| Tool | Use it when |
|---|---|
| `match` | There's something to do in every case |
| `if let Some(left) = value { … }` | Only one case matters. Add an `else` if you need one |
| `let Some(left) = value else { … };` | The rest of your code needs `left`. The `else` has to leave, with `return`, `break` or `continue` |
| `while let Some(left) = value { … }` | You want to repeat, for as long as the pattern fits |

`return` in `main` ends the program. Day 26 has more about it.

## How while let works

`money` starts at 50, and `while let Some(left) = money.checked_sub(20)` runs with `money = left;` in its block:

| Round | `money` | `money.checked_sub(20)` | Fits `Some(left)`? |
|---|---|---|---|
| 1 | 50 | `Some(30)` | yes: `money` is now 30 |
| 2 | 30 | `Some(10)` | yes: `money` is now 10 |
| 3 | 10 | `None` | no: the loop ends |

## If you get stuck

- *refutable pattern in local binding* (E0005): the pattern might not fit, so the `let` needs an `else { … };`.
- *`else` clause of `let...else` does not diverge* (E0308): the `else` has to leave. End it with `return;` or `continue;`.
- *expected `;`, found …*: `let … else { … };` is still a `let`, so it needs a `;` after the closing brace.
- *expected `=`, found `==`*: `if let` tries a pattern, so it has only one equals sign.
- *`Option<u32>` doesn't implement `std::fmt::Display`* (E0277): you still have the box. Open it with `Some(left)`, and use `left`.
- *The program never stopped*: in a `while let`, save the new number in every round, like `n = next;`.
- *cannot assign twice to immutable variable* (E0384): `n` and `steps` change, so they need `mut`.

Solutions are published on the `solutions` branch 7 days after the video.
