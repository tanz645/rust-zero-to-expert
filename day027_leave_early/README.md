# Day 27 · Leave early

▶ Video: [Day 27 on YouTube](https://www.youtube.com/watch?v=zGcwsiv6l_w) · 📖 Rust by Example: [Diverging functions](https://doc.rust-lang.org/rust-by-example/fn/diverging.html) and [Documentation](https://doc.rust-lang.org/rust-by-example/meta/doc.html) · 📘 The Book: [The never type](https://doc.rust-lang.org/book/ch20-03-advanced-types.html#the-never-type-that-never-returns)

Ask what's wrong first, and leave the function early. Then the last line just does the job.
A function with `-> !` never comes back, and three slashes tell people how to use your function.
[`src/main.rs`](src/main.rs) has one function with a mistake, and work for you in four more.
The tests in [`tests/leave_early.rs`](tests/leave_early.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day027_leave_early` | It doesn't compile: *expected `!`, found `()`*. Make `no_such_day` panic |
| ● ● ○ Practice | `cargo run -p day027_leave_early` | `half`: leave early with `return;` when the number is odd |
| ● ● ○ Practice | | `ticket`: turn an `if` inside an `if` into a flat function with no `else` |
| ● ● ○ Practice | | Write a doc comment, `///`, right above `ticket` |
| ● ● ○ Practice | | `real_time`: is it a real time? Leave with `return false;` |
| ● ● ● Challenge | `cargo test -p day027_leave_early` | `smallest_divisor`: `return` inside a loop. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day027_leave_early
```

When it's all done, `cargo run -p day027_leave_early` prints:

```text
Monday: open 9 hours
Saturday: open 4 hours
8: half is 4
7: can't be halved
age 30, 5 seats: 12
age 3, 5 seats: 0
age 30, 0 seats: -1
time 23:59? true
time 24:00? false
time 12:60? false
time -1:30? false
13 is divided by 13
14 is divided by 2
15 is divided by 3
16 is divided by 2
17 is divided by 17
49 is divided by 7
```

Then look at your own documentation page. Your sentence is under `ticket`:

```bash
cargo doc --open -p day027_leave_early
```

## Four ways to end a function

| Code | What it does |
|---|---|
| the last line, with no semicolon | Gives back that value |
| `return;` | Leaves right there. For a function that gives nothing back |
| `return false;` | Leaves right there, with that answer. Inside a loop, it leaves the loop too |
| `panic!("There is no day 9")` | Stops the program with a message. It's for mistakes in the program |

`-> !` says that a function never comes back. That's why a panic fits in every `match` arm, whatever type the other arms have.

## If you get stuck

- *mismatched types … expected `!`, found `()`* (E0308): the function says that it never comes back, but it gets to its end. Use `panic!`.
- *`match` arms have incompatible types* (E0308): you took the `!` away. Put it back, and panic inside.
- *mismatched types … expected `()`, found integer* on `return 0;` (E0308): `half` gives nothing back, so write `return;`.
- *mismatched types … expected `()`, found integer* inside an `if` (E0308): a value in the middle isn't the answer. Write `return` in front of it.
- *mismatched types … expected `i32`, found `()`* on the challenge (E0308): after the loop, the last line still has to give back `n`.
- *attempt to calculate the remainder with a divisor of zero*: start your loop at 2, not at 0.

Solutions are published on the `solutions` branch 7 days after the video.
