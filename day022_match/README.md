# Day 22 · match

▶ Video: [Day 22 on YouTube](https://www.youtube.com/watch?v=6nAujmpTABI) · 📖 Rust by Example: [match](https://doc.rust-lang.org/rust-by-example/flow_control/match.html), [tuples](https://doc.rust-lang.org/rust-by-example/flow_control/match/destructuring/destructure_tuple.html) · 📘 The Book: [The match control flow construct](https://doc.rust-lang.org/book/ch06-02-match.html)

A `match` looks at one value, and runs the first arm whose pattern fits. It has to cover every case.
[`src/main.rs`](src/main.rs) has a match that forgets some numbers, two matches to write, and a game to finish.
The tests in [`tests/matching.rs`](tests/matching.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day022_match` | It doesn't compile: *non-exhaustive patterns*. Add an arm for all the other numbers |
| ● ● ○ Practice | `cargo run -p day022_match` | Say what an HTTP status code means, with ranges like `500..=599` |
| ● ● ○ Practice | | Turn a small or a capital `y` into `yes`, and `n` into `no`, with a bar |
| ● ● ● Challenge | `cargo test -p day022_match` | Rock, paper, scissors: match on `(you, me)` and say who wins all nine games. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day022_match
```

When it's all done, `cargo run -p day022_match` prints:

```text
place 4: no medal
100: information
200: success
300: redirect
400: client error
500: server error
600: not a status code
Y means yes
you 1, me 1: a draw
you 1, me 2: I win
you 1, me 3: you win
you 2, me 1: you win
you 2, me 2: a draw
you 2, me 3: I win
you 3, me 1: I win
you 3, me 2: you win
you 3, me 3: a draw
```

## Patterns in one place

| Pattern | What it fits |
|---|---|
| `2` | Exactly 2 |
| `6 \| 7` | 6 or 7 |
| `1..=5` | 1 to 5, with both ends |
| `'a'..='z'` | A small letter |
| `(0, _)` | A tuple with 0 first, and anything second |
| `_` | Everything else. It goes last |

## How match picks an arm

`match n { 1 => "one", 2 => "two", 3 => "three", _ => "something else" }`

| Arm | `n` is 2 | `n` is 7 |
|---|---|---|
| `1` | no | no |
| `2` | **yes: "two"** | no |
| `3` | skipped | no |
| `_` | skipped | **yes: "something else"** |

## If you get stuck

- *non-exhaustive patterns* (E0004): some values have no arm. Add a last arm, `_ => …,`.
- *unreachable pattern*: an arm above this one already takes everything it could fit. Is `_` last?
- *expected `;`, found `println`*: `let medal = match place { … };` needs a `;` after the closing brace.
- *`match` arms have incompatible types* (E0308): every arm has to give back the same type. Is one of them a number, or a `println!`?
- *mismatched types … expected `char`, found `&str`* (E0308): a char goes in single quotes, `'y'`, not `"y"`.
- *Rock, paper, scissors has too many arms*: three pairs are a draw, and three pairs are a win for you. Join each three with bars, and let `_` take the rest. You need that `_` even with all nine pairs written out: `you` and `me` are `i32`, so for the compiler they could be any number.

Solutions are published on the `solutions` branch 7 days after the video.
