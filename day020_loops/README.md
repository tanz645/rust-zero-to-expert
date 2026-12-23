# Day 20 · loop, labels & break

▶ Video: [Day 20 on YouTube](https://www.youtube.com/watch?v=KhhDeaPqnV0) · 📖 Rust by Example: [loop](https://doc.rust-lang.org/rust-by-example/flow_control/loop.html), [nesting and labels](https://doc.rust-lang.org/rust-by-example/flow_control/loop/nested.html), [returning from loops](https://doc.rust-lang.org/rust-by-example/flow_control/loop/return.html) · 📘 The Book: [Repeating Code with loop](https://doc.rust-lang.org/book/ch03-05-control-flow.html#repeating-code-with-loop)

A `loop` runs until a `break`, and that `break` can hand back a value. [`src/main.rs`](src/main.rs) has a
misspelled label, a sum that should skip some numbers, a number to search for, and a puzzle for two loops.
The tests in [`tests/loops.rs`](tests/loops.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day020_loops` | It doesn't compile: *use of undeclared label*. Fix the spelling |
| ● ● ○ Practice | `cargo run -p day020_loops` | Add up 1 to 10, but skip the multiples of 3 with `continue` |
| ● ● ○ Practice | | Find the first number that both 7 and 13 divide, with `let first = loop { … }` and `break n` |
| ● ● ● Challenge | `cargo test -p day020_loops` | Two numbers from 1 to 9: multiplied they make 24, added they make 10. Leave both loops with a label. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day020_loops
```

When it's all done, `cargo run -p day020_loops` prints:

```text
key: floor 3, room 2
sum without threes: 37
7 and 13 divide 91
24 and 10: 4 and 6
```

## Loops in one place

| Code | What it does |
|---|---|
| `loop { … }` | Runs again and again, until a `break` |
| `break;` | Leaves the loop it's in |
| `continue;` | Skips the rest of this round, and jumps back to the top for the next one |
| `'search: loop { … }` | Gives the loop a name, a label |
| `break 'search;` | Leaves the loop with that label, even from a loop inside it |
| `let n = loop { … break 5; … };` | The whole loop is a value: 5 |
| `break 'search (a, b);` | Leaves the labelled loop, and hands back a value |

## How continue works

Counting from 1 to 10, with a `continue` when `n` is 5:

| In each round | Round 4 | Round 5 | Round 6 |
|---|---|---|---|
| `n += 1;` | `n` is 4 | `n` is 5 | `n` is 6 |
| `if n > 10 { break; }` | no | no | no |
| `if n == 5 { continue; }` | no | **yes: back to the top** | no |
| `println!("{n}");` | prints 4 | never reached | prints 6 |

It prints 1, 2, 3, 4, 6, 7, 8, 9, 10. With `break` in the same place, it prints only 1, 2, 3, 4: the loop is over.

## If you get stuck

- *The program never stops*: press **Ctrl+C**. One of your loops never reaches its `break`. Is there an `n += 1`, and does `continue` jump over it? The tests stop the program after 5 seconds and tell you.
- *It prints `7 and 13 divide 0`*: every number divides 0, so do `n += 1` before you check.
- *use of undeclared label* (E0426): the label after `break` has to be spelled exactly like the one before `loop`.
- *expected `()`, found `({integer}, {integer})`* (E0308): this `break` only leaves the inner loop. Add the label: `break 'search (a, b);`
- *cannot find function `search`* (E0425): the label needs its single quote, `'search`.
- *expected `;`, found `println`*: `let first = loop { … };` needs a `;` after the closing brace.
- *`()` doesn't implement `std::fmt::Display`* (E0277): you wrote `break;` without a value, so the loop hands back `()`.
- *attempt to multiply with overflow*: `b` has to go back to 0 for each new `a`, and stop at 9.

Solutions are published on the `solutions` branch 7 days after the video.
