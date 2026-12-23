# Day 21 · while, for & ranges

▶ Video: [Day 21 on YouTube](https://www.youtube.com/watch?v=TYp21MONfDE) · 📖 Rust by Example: [while](https://doc.rust-lang.org/rust-by-example/flow_control/while.html), [for and range](https://doc.rust-lang.org/rust-by-example/flow_control/for.html) · 📘 The Book: [Conditional loops with while](https://doc.rust-lang.org/book/ch03-05-control-flow.html#conditional-loops-with-while), [Looping through a collection with for](https://doc.rust-lang.org/book/ch03-05-control-flow.html#looping-through-a-collection-with-for)

A `while` loop checks a condition before every round. A `for` loop takes one number from a range in each round.
[`src/main.rs`](src/main.rs) has a countdown that doesn't compile, three jobs for `for`, and a puzzle for `while`.
The tests in [`tests/ranges.rs`](tests/ranges.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day021_for_ranges` | It doesn't compile: the loop changes `fuel`, but `fuel` isn't `mut`. Fix it |
| ● ● ○ Practice | `cargo run -p day021_for_ranges` | Add up 1 to 100 with a `for` loop |
| ● ● ○ Practice | | Count the laps down, 3, 2, 1, with `.rev()` |
| ● ● ○ Practice | | Fill a loading bar from 0% to 100% with `.step_by(25)` |
| ● ● ● Challenge | `cargo test -p day021_for_ranges` | 1 coin on day 1, and your coins double every day. On which day do you have 1000 or more? Use `while`. All 6 tests pass |

For the challenge, `coins *= 2;` doubles `coins`. It works like `+=` from Day 9, but it multiplies.

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day021_for_ranges
```

When it's all done, `cargo run -p day021_for_ranges` prints:

```text
3...
2...
1...
Liftoff!
sum of 1 to 100: 5050
lap 3
lap 2
lap 1
loading: 0%
loading: 25%
loading: 50%
loading: 75%
loading: 100%
day 11: 1024 coins
```

## Ranges in one place

| Code | The numbers |
|---|---|
| `1..5` | 1, 2, 3, 4 (stops **before** 5) |
| `1..=5` | 1, 2, 3, 4, 5 (5 included) |
| `(1..=5).rev()` | 5, 4, 3, 2, 1 |
| `(1..=5).step_by(2)` | 1, 3, 5 |
| `5..=1` | none: a range only counts up |

## How while and for work

Both of these print 1, 2, 3:

| `while n <= 3 { println!("{n}"); n += 1; }` | `for n in 1..=3 { println!("{n}"); }` |
|---|---|
| `n` is 1. Is it 3 or less? Yes: print 1, add 1 | Take 1 from the range: print 1 |
| `n` is 2. Yes: print 2, add 1 | Take 2: print 2 |
| `n` is 3. Yes: print 3, add 1 | Take 3: print 3 |
| `n` is 4. **No: the loop is over** | Nothing left: **the loop is over** |

Use `for` when you know what to walk through. Use `while` when you only know what has to be true to keep going.

## If you get stuck

- *The program never stops*: press **Ctrl+C**. Your `while` loop never changes the variable it checks. The tests stop the program after 5 seconds and tell you.
- *cannot assign twice to immutable variable* (E0384): the variable changes, so it needs `let mut`.
- *The sum is 4950*: `1..100` stops before 100. Use `1..=100`.
- *The laps don't print at all*: `3..=1` is empty, because a range only counts up. Write `(1..=3).rev()`.
- *can't call method `rev` on type `{integer}`* (E0689): put the range in brackets first, `(1..=3).rev()`.
- *The loading bar stops at 75%*: `0..100` stops before 100. Use `0..=100`.
- *It prints a line for every day*: move the `println!` below the loop's closing brace.
- *day 10: 1024 coins*: day 1 already has 1 coin, so `day` starts at 1, not 0.

Solutions are published on the `solutions` branch 7 days after the video.
