# Day 18 · Expressions & statements

▶ Video: [Day 18 on YouTube](https://www.youtube.com/watch?v=vqyYTQPmZnA) · 📖 Rust by Example: [expressions](https://doc.rust-lang.org/rust-by-example/expression.html) · 📘 The Book: [Statements and expressions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html#statements-and-expressions)

A block gives back its last expression, and one semicolon can throw it away. [`src/main.rs`](src/main.rs) has a semicolon to find,
four small functions to write, and a total to turn into a block.
The tests in [`tests/expressions.rs`](tests/expressions.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day018_expressions` | It doesn't compile: *expected `i32`, found `()`*. Remove the semicolon that throws the value away |
| ● ● ○ Practice | `cargo run -p day018_expressions` | Write `perimeter` and `to_seconds`. Each gives back its last expression |
| ● ● ○ Practice | | Turn `total` into a block, with its three `let` lines inside |
| ● ● ● Challenge | `cargo test -p day018_expressions` | Write `average`, with a `let` in its body, and `split_seconds`, which gives back a tuple. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day018_expressions
```

When it's all done, `cargo run -p day018_expressions` prints:

```text
area: 28
perimeter: 22
5 minutes = 300 seconds
total: 41
average: 7.5
3725 seconds = 1 h 2 min 5 s
```

## Expression or statement?

| Code | What it is | What it gives back |
|---|---|---|
| `4 * 3` | Expression | `12` |
| `b > 10` | Expression | `true` or `false` |
| `area(7, 4)` | Expression | What the function gives back |
| `{ let count = 3; price * count }` | Expression: a block | Its last line, `price * count` |
| `let total = 12;` | Statement | Nothing |
| `4 * 3;` | Statement: an expression and a `;` | Nothing: the 12 is thrown away |

**The rule:** a semicolon goes after every statement, but not after the value you want back.
When a block or a function body ends with a semicolon, it gives back `()`: the empty tuple, also called unit.

- *mismatched types*, *expected `i32`, found `()`* (E0308): the last line of a function has a semicolon. Remove it.
- *`()` doesn't implement `std::fmt::Display`* (E0277): you're printing a block that ended with a semicolon.
- *expected `()`, found `i32`* (E0308): the function gives back a value, but there's no `-> i32` after its parentheses.
- *cannot divide `f64` by `{integer}`* (E0277): write `3.0`, not `3`.
- *function `perimeter` is never used*: a warning, until `main` uses the function. Finish the line that prints it.
- *unneeded `return` statement*: clippy says this one. The last expression is already the value.

Functions get their own lesson on Day 26. For now, copy the shape of `area`.

Solutions are published on the `solutions` branch 7 days after the video.
