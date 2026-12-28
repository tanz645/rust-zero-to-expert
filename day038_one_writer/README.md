# Day 38 · `&mut`: many readers, or one writer

▶ Video: [Day 38 on YouTube](https://www.youtube.com/watch?v=SMqE9WuvuAg) · 📗 Rust by Example: [Mutability](https://doc.rust-lang.org/rust-by-example/scope/borrow/mut.html) and [Aliasing](https://doc.rust-lang.org/rust-by-example/scope/borrow/alias.html)

Here are five small programs, and all of them break a rule of borrowing. Fix them, without a single clone.
Each one is in [`src/bin`](src/bin), and its first comment tells you what it should print.

| Level | Program | Command (run it from the repo folder) | What's wrong? |
|---|---|---|---|
| ● ○ ○ Warm-up | [`fix1.rs`](src/bin/fix1.rs) | `cargo run -p day038_one_writer --bin fix1` | A reader reads too late |
| ● ● ○ Practice | [`fix2.rs`](src/bin/fix2.rs) | `cargo run -p day038_one_writer --bin fix2` | Ada and Bob both write at the same time |
| ● ● ○ Practice | [`fix3.rs`](src/bin/fix3.rs) | `cargo run -p day038_one_writer --bin fix3` | A cup that can't be filled: `mut` is missing in three places |
| ● ● ○ Practice | [`fix4.rs`](src/bin/fix4.rs) | `cargo run -p day038_one_writer --bin fix4` | An old number that you still need |
| ● ● ● Challenge | [`fix5.rs`](src/bin/fix5.rs) | `cargo run -p day038_one_writer --bin fix5` | A small bank: Ada sends money to Bob, and three things are wrong |

Fix them one by one. When all five compile, run the tests. You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day038_one_writer
```

As long as one program has an error, `cargo test` can't start. So use the commands in the table first.

## The one rule

| At the same time | OK? |
|---|---|
| Many readers: `&notes`, `&notes`, `&notes` | ✅ |
| One writer: `&mut notes` | ✅ |
| A reader and a writer | ❌ E0502 |
| Two writers | ❌ E0499 |

A loan is over after its **last use**. So very often, you only have to change the order of the lines.

To change a value that you lend, you need `mut` three times: `let mut cup`, `refill(&mut cup)` and `fn refill(cup: &mut Cup)`.

## If you get stuck

- **Number 1:** the reader still wants to read after the text has changed. What if it reads first?
- **Number 2:** let Ada write before Bob even gets the board.
- **Number 3:** *cannot assign to `cup.0`, which is behind a `&` reference* (E0594) is the first one. Fix it, and the compiler shows you the next one.
- **Number 4:** a reference always shows you the number as it is **now**. But a number can simply be copied (Day 33): `let old = points;`.
- **Number 5:** start with the first line of `send`. Then look at `let ada` and `let bob`. And at the end, one line has to move up.

Solutions are published on the `solutions` branch 7 days after the video.
