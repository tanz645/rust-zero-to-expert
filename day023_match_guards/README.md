# Day 23 · match guards and @

▶ Video: [Day 23 on YouTube](https://www.youtube.com/watch?v=wygmzd_LA1Y) · 📖 Rust by Example: [guards](https://doc.rust-lang.org/rust-by-example/flow_control/match/guard.html), [binding](https://doc.rust-lang.org/rust-by-example/flow_control/match/binding.html) · 📘 The Book: [Match guards and @ bindings](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html)

A guard is an `if` on an arm, for questions a pattern can't ask. An `@` checks a pattern, and keeps the value under a name.
[`src/main.rs`](src/main.rs) has a match where every arm has a guard, two matches to write, and triangles to sort out.
The tests in [`tests/guards.rs`](tests/guards.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day023_match_guards` | It doesn't compile, because every arm has a guard. Add a last arm without one |
| ● ● ○ Practice | `cargo run -p day023_match_guards` | Say if a battery is empty, low, okay or full, with a guard for low |
| ● ● ○ Practice | | Check the points of a quiz and print them, with an `@`, like `s @ 10..=17` |
| ● ● ● Challenge | `cargo test -p day023_match_guards` | Triangles: match on `(a, b, c)` and say how many sides are equal. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day023_match_guards
```

When it's all done, `cargo run -p day023_match_guards` prints:

```text
0 is zero
battery 0: empty
battery 25: low
battery 50: okay
battery 75: okay
battery 100: full
15 points: passed
sides 3, 3, 3: all sides equal
sides 3, 3, 4: two sides equal
sides 3, 3, 5: two sides equal
sides 3, 3, 6: not a triangle
sides 3, 3, 7: not a triangle
sides 3, 4, 3: two sides equal
sides 3, 4, 4: two sides equal
sides 3, 4, 5: no sides equal
sides 3, 4, 6: no sides equal
sides 3, 4, 7: not a triangle
```

## Three tools in one place

| Arm | What it does |
|---|---|
| `n => …` | A name takes anything, like `_`, and keeps the value |
| `n if n % 2 == 0 => …` | A guard: the pattern has to fit, and then the `if` has to be true |
| `age @ 13..=19 => …` | The value has to fit the range, and `age` keeps it |
| `day @ (6 \| 7) => …` | The same with or. It needs the parentheses |

## How a guard picks an arm

`match n { n if n % 2 == 0 => "even", n => "odd" }`

| Arm | `n` is 12 | `n` is 7 |
|---|---|---|
| `n if n % 2 == 0` | fits, and the guard says yes: **"even"** | fits, but the guard says no: next arm |
| `n` | skipped | **"odd"** |

## If you get stuck

- *match arms with guards don't count towards exhaustivity* (E0004): Rust doesn't work out what your guards mean. End with an arm that has no guard, like `_ => …,`.
- *The right words for the wrong number*: guards are tried in order, and Rust doesn't warn you when an earlier guard takes everything. Put the strictest one first.
- *variable … is not bound in all patterns* (E0408): put parentheses around the or, `s @ (18 | 19 | 20)`.
- *cannot find value `s` in this scope* (E0425): the arm has no name. Write `s @ 10..=17`, not only `10..=17`.
- *Triangles*: check "not a triangle" first, then all three sides, then two. For "two sides equal" there are three pairs to check: `a == b || b == c || a == c`.
- *comparison operators cannot be chained*: write `a == b && b == c`, not `a == b == c`.

Solutions are published on the `solutions` branch 7 days after the video.
